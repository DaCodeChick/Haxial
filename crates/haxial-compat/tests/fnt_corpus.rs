//! `.fnt` corpus cross-validation: parse every font under
//! `refs/fonts/`, decode every glyph row, and require exact agreement
//! with the oracle survey (research doc 21 + `tools/research/
//! fnt_inspect.py`): 11/11 files parse, 19 face blocks, 8530 glyph
//! rows total, every inked row's pixel block in range. Skips silently
//! when the corpus is absent. (The 4 embedded sample fonts live in the
//! original binary, not in `refs/`; the built-in probe covers the
//! container side.)

use haxial_compat::{FontFile, text_width};
use std::fs;
use std::path::{Path, PathBuf};

fn fonts_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../refs/fonts")
}

fn font_files() -> Vec<PathBuf> {
    let dir = fonts_dir();
    if !dir.is_dir() {
        return Vec::new();
    }
    let mut v: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "fnt"))
        .collect();
    v.sort();
    v
}

#[test]
fn all_corpus_fonts_parse_and_every_row_decodes() {
    let files = font_files();
    if files.is_empty() {
        eprintln!("refs/fonts absent — font corpus test skipped");
        return;
    }
    assert_eq!(files.len(), 11, "expected the 11-file font corpus");
    let mut total_faces = 0usize;
    let mut total_rows = 0usize;
    let mut inked_rows = 0usize;
    let mut blank_rows = 0usize;
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let data = fs::read(path).unwrap();
        let ff = FontFile::parse(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
        // Every declared u32 size field must equal the file length (all
        // 15 oracle samples), and every file must expose at least one
        // face block (multi-size fonts exist: Mjolnir declares one face
        // slot with two size-variant blocks).
        assert!(!ff.faces().is_empty(), "{name}: zero face blocks");
        for face in ff.faces() {
            total_faces += 1;
            total_rows += face.rows;
            for i in 0..face.rows {
                let row = face
                    .row_raw(i)
                    .unwrap_or_else(|| panic!("{name}: row {i} outside table"));
                if row.width == 0 || row.height == 0 {
                    blank_rows += 1; // spacer rows: legal, draw nothing
                    continue;
                }
                assert!(
                    face.glyph_at(i).is_some(),
                    "{name}: inked row {i} ({}x{} @pool {:#x}) failed to decode",
                    row.width,
                    row.height,
                    row.pool_off
                );
                inked_rows += 1;
            }
            // Measurement smoke: the recipe must equal an independent
            // manual sum of the same rows' advances.
            let probe = b"Haxial 0123 \xe2\x98\x83";
            let w = text_width(face, probe).expect("valid UTF-8 probe");
            let manual: u32 = std::str::from_utf8(probe)
                .unwrap()
                .chars()
                .map(|c| {
                    face.row_for_render(c as u32)
                        .map_or(0, |r| r.advance as u32)
                })
                .sum();
            assert_eq!(w, manual, "{name}: text_width vs manual sum");
        }
    }
    // Oracle survey totals (fnt_inspect.py, 11 corpus files).
    assert_eq!(total_faces, 19, "face blocks across the corpus");
    assert_eq!(total_rows, 8530, "glyph rows across the corpus");
    assert!(inked_rows > 0 && inked_rows + blank_rows == total_rows);
}

/// Truncations must never panic (bounds-checked reader guarantee).
#[test]
fn truncated_fonts_never_panic() {
    let files = font_files();
    if files.is_empty() {
        return;
    }
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let data = fs::read(path).unwrap();
        for cut in (0..=data.len())
            .step_by(1)
            .take(0x400)
            .chain((0x400..data.len()).step_by(97))
        {
            let r = std::panic::catch_unwind(|| {
                let d = &data[..cut];
                if let Ok(ff) = FontFile::parse(d) {
                    for face in ff.faces() {
                        for i in 0..face.rows {
                            let _ = face.glyph_at(i);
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
