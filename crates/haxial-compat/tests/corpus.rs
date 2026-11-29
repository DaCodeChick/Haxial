//! Corpus cross-validation: run the Rust parsers against every `.hap`
//! under `refs/appearances/` and require exact agreement with the
//! Python-oracle findings (see research docs 04/14/22). Skips silently
//! when the corpus is absent (e.g. on a machine without `refs/`).

use haxial_compat::*;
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
/// tile EXACTLY: sorted part records cover `[0x840, len)` with no gaps,
/// no overlap, no sharing (oracle: 38/38 C-bearing files, 4101 parts).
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
        // Corpus-wide survey: all files are version 1.
        assert_eq!(hap.version, HapVersion::V1, "{name}: unexpected version");
        if let Some(c) = &hap.c {
            c_files += 1;
            let sec = c.data();
            let mut entries: Vec<(usize, u32)> = c.populated_slots().collect();
            assert!(!entries.is_empty(), "{name}: C section with zero parts");
            entries.sort_by_key(|&(_, o)| o);
            let mut pos = 0usize; // pool-relative cursor
            for (slot, off) in &entries {
                let start = (*off as usize)
                    .checked_sub(haxial_compat::appearance::POOL_OFFSET)
                    .unwrap_or_else(|| panic!("{name}: slot {slot} offset {off:#x} below pool"));
                assert_eq!(start, pos, "{name}: gap/overlap before slot {slot}");
                let part = c
                    .part(*slot)
                    .unwrap_or_else(|e| panic!("{name}: slot {slot}: {e}"))
                    .expect("populated slot must decode");
                pos += part.record_len;
                total_parts += 1;
            }
            assert_eq!(
                pos,
                sec.len() - haxial_compat::appearance::POOL_OFFSET,
                "{name}: pool not exactly tiled"
            );
        }
    }
    // Oracle totals from the corpus survey (tools/research/cstat.py run).
    assert_eq!(c_files, 38, "files with a C section");
    assert_eq!(total_parts, 4101, "total part blobs across the corpus");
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
        let c = hap.c.as_ref().unwrap();
        assert_eq!(c.populated_slots().count(), 121);
        let (_, off) = c.populated_slots().min_by_key(|&(_, o)| o).unwrap();
        let first = (0..512)
            .find(|s| c.slot_offset(*s) as usize == off as usize)
            .unwrap();
        let p = c.part(first).unwrap().unwrap();
        assert_eq!((p.header.width, p.header.height), (32, 32));
        assert_eq!(p.header.palette_count, 1);
        assert_eq!(p.record_len, 152);
    }

    // iceIKle.hap: 111 slots; first blob 21x21 bpp8, 72 palette entries,
    // record 20+288+504 = 812 bytes. (Also exercises the E-v1 path.)
    let data = load("iceIKle.hap");
    if !data.is_empty() {
        let hap = HapFile::parse(&data).unwrap();
        let c = hap.c.as_ref().unwrap();
        assert_eq!(c.populated_slots().count(), 111);
        assert!(hap.e.is_some(), "iceIKle has an E section");
        let (_, off) = c.populated_slots().min_by_key(|&(_, o)| o).unwrap();
        let first = (0..512)
            .find(|s| c.slot_offset(*s) as usize == off as usize)
            .unwrap();
        let p = c.part(first).unwrap().unwrap();
        assert_eq!((p.header.width, p.header.height), (21, 21));
        assert_eq!(p.header.palette_count, 72);
        assert_eq!(p.record_len, 812);
    }
}

/// Robustness: arbitrary truncations of every corpus file must yield
/// `Err` or `Ok` — never a panic (bounds-checked reader guarantee).
#[test]
fn truncated_corpus_never_panics() {
    let files = corpus_files();
    if files.is_empty() {
        return;
    }
    for path in &files {
        let name = name_of(path);
        let data = fs::read(path).unwrap();
        let mut cuts: Vec<usize> = (0..data.len().min(0x200)).step_by(1).collect();
        cuts.extend((0x200..data.len()).step_by(64));
        cuts.push(data.len());
        for cut in cuts {
            let r = std::panic::catch_unwind(|| {
                let d = &data[..cut];
                let _ = HapFile::parse(d);
            });
            if r.is_err() {
                panic!("{name}: panic on truncated input (len {cut})");
            }
        }
    }
}
