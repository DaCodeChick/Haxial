//! Corpus cross-validation: run the Rust parsers against every `.hap`
//! under `refs/appearances/` and require exact agreement with the
//! Python-oracle findings (research docs 04/14/22, oracles
//! `tools/research/hap_inspect.py` + `cstat.py`). Skips silently when
//! the corpus is absent (e.g. a machine without `refs/`).
//!
//! Oracle baseline (verified runs, S3.1/S3.1.1): 111 files, all v1;
//! 38 files carry a C section; 4101 part records; every pool tiles
//! exactly from the pool start (0x840) to the section end.

use haxial_compat::appearance::POOL_OFFSET;
use haxial_compat::{HapFile, HapVersion, WidgetImageEncoding};
use std::fs;
use std::path::{Path, PathBuf};

fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../refs/appearances")
}

fn collect_haps(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            collect_haps(&p, out);
        } else if p.extension().is_some_and(|x| x == "hap") {
            out.push(p);
        }
    }
}

fn corpus_files() -> Vec<PathBuf> {
    let dir = corpus_dir();
    if !dir.is_dir() {
        return Vec::new();
    }
    let mut v = Vec::new();
    collect_haps(&dir, &mut v);
    v.sort();
    v
}

fn name_of(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

/// Every corpus file must parse, and every C section's blob pool must
/// tile EXACTLY: directory offsets, sorted, start at the pool start and
/// each record's computed extent ends exactly where the next begins
/// (oracle: 38/38 C-bearing files, 4101 records, zero gaps).
#[test]
fn all_corpus_haps_parse_and_tile() {
    let files = corpus_files();
    if files.is_empty() {
        eprintln!("refs/appearances absent — corpus test skipped");
        return;
    }
    assert_eq!(files.len(), 111, "expected the 111-file corpus");
    let mut total_parts = 0usize;
    let mut c_files = 0usize;
    for path in &files {
        let name = name_of(path);
        let data = fs::read(path).unwrap();
        let hap = HapFile::parse(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
        // Corpus-wide survey: all 111 files are container version 1.
        assert_eq!(hap.version, HapVersion::V1, "{name}: unexpected version");
        if let Some(c) = &hap.parts {
            c_files += 1;
            let mut entries: Vec<(usize, u32)> = c.populated_slots().collect();
            assert!(!entries.is_empty(), "{name}: C section with zero parts");
            entries.sort_by_key(|&(_, o)| o);
            // Absolute-offset cursor: records cover [POOL_OFFSET, len).
            let mut cursor = POOL_OFFSET;
            for (slot, off) in &entries {
                assert_eq!(
                    *off as usize, cursor,
                    "{name}: gap/overlap/share before slot {slot}"
                );
                let part = c
                    .part(*slot)
                    .unwrap_or_else(|e| panic!("{name}: slot {slot}: {e}"))
                    .unwrap_or_else(|| panic!("{name}: slot {slot} skipped, expected record"));
                cursor += part.record_len;
                total_parts += 1;
            }
            assert_eq!(cursor, c.data().len(), "{name}: pool not exactly tiled");
        }
    }
    // Oracle totals from the corpus survey (tools/research/cstat.py run).
    assert_eq!(c_files, 38, "files with a C section");
    assert_eq!(total_parts, 4101, "total part records across the corpus");
}

/// Ground-truth spot checks against `hap_inspect.py` output.
#[test]
fn spot_checks_against_python_oracle() {
    let load = |n: &str| -> Vec<u8> {
        let p = corpus_dir().join(n);
        if p.is_file() {
            fs::read(p).unwrap()
        } else {
            Vec::new()
        }
    };

    // cube.hap: 121 slots; first blob 32x32 bpp1, 1 palette entry,
    // record 20+4+128 = 152 bytes.
    let data = load("cube.hap");
    if !data.is_empty() {
        let hap = HapFile::parse(&data).unwrap();
        let c = hap.parts.as_ref().unwrap();
        assert_eq!(c.populated_slots().count(), 121);
        // "first blob" = the record at the LOWEST directory offset (the
        // oracle walks the pool, not the slot numbers).
        let min_off = c.populated_slots().map(|(_, o)| o).min().unwrap();
        let first = (0..512)
            .find(|s| c.slot_offset(*s) == Some(min_off))
            .unwrap();
        let p = c.part(first).unwrap().unwrap();
        assert_eq!((p.header.width, p.header.height), (32, 32));
        assert_eq!(p.header.palette_count(), 1);
        assert_eq!(p.record_len, 152);
    }

    // iceIKle.hap: 111 slots; first blob 21x21 bpp8, 72 palette
    // entries, record 20+288+504 = 812 bytes. (Also exercises the E-v1
    // path: 21x8bpp rows round to 24-byte strides.)
    let data = load("iceIKle.hap");
    if !data.is_empty() {
        let hap = HapFile::parse(&data).unwrap();
        let c = hap.parts.as_ref().unwrap();
        assert_eq!(c.populated_slots().count(), 111);
        let e = hap
            .widget_images
            .as_ref()
            .expect("iceIKle has an E section");
        assert!(
            matches!(&e.encoding, WidgetImageEncoding::V1(blobs) if !blobs.is_empty()),
            "iceIKle E is a v1 table with blobs"
        );
        let min_off = c.populated_slots().map(|(_, o)| o).min().unwrap();
        let first = (0..512)
            .find(|s| c.slot_offset(*s) == Some(min_off))
            .unwrap();
        let p = c.part(first).unwrap().unwrap();
        assert_eq!((p.header.width, p.header.height), (21, 21));
        assert_eq!(p.header.palette_count(), 72);
        assert_eq!(p.record_len, 812);
    }
}

/// Robustness: arbitrary truncations of every corpus file must yield
/// `Err` or `Ok` — never a panic (bounds-checked reader guarantee).
/// Includes a full slot sweep after each parse.
#[test]
fn truncated_corpus_never_panics() {
    let files = corpus_files();
    if files.is_empty() {
        return;
    }
    for path in &files {
        let name = name_of(path);
        let data = fs::read(path).unwrap();
        let mut cuts: Vec<usize> = (0..data.len().min(0x200)).collect();
        cuts.extend((0x200..data.len()).step_by(64));
        cuts.push(data.len());
        for cut in cuts {
            let r = std::panic::catch_unwind(|| {
                let d = &data[..cut];
                if let Ok(hap) = HapFile::parse(d) {
                    // Sweep every slot decode path too (slice bounds in
                    // part() are part of the no-panic guarantee).
                    if let Some(c) = &hap.parts {
                        for slot in 0..512usize {
                            let _ = c.part(slot);
                        }
                    }
                }
            });
            if r.is_err() {
                panic!("{name}: panic on truncated input (len {cut})");
            }
        }
    }
}
