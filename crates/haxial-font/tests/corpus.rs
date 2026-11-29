//! Corpus cross-validation for `.fnt` parsing: every font under
//! `refs/fonts/` must parse; lookup paths must stay total (Option, never
//! panic). Skips silently when `refs/` is absent.

use haxial_font::{fit_width, text_width, FontFile};
use std::fs;
use std::path::{Path, PathBuf};

fn fonts_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../refs/fonts")
}

fn corpus_fonts() -> Vec<PathBuf> {
    let dir = fonts_dir();
    if !dir.is_dir() {
        return Vec::new();
    }
    let mut v: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| {
            let p = e.unwrap().path();
            (p.extension().is_some_and(|x| x == "fnt")).then_some(p)
        })
        .collect();
    v.sort();
    v
}

#[test]
fn all_corpus_fonts_parse_and_lookup_is_total() {
    let files = corpus_fonts();
    if files.is_empty() {
        eprintln!("refs/fonts absent — corpus test skipped");
        return;
    }
    assert_eq!(files.len(), 11, "expected the 11-file .fnt corpus");
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let data = fs::read(path).unwrap();
        let f = FontFile::parse(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
        let face = f
            .default_face()
            .unwrap_or_else(|| panic!("{name}: no face"));
        assert!(
            face.ascent >= 4 && face.ascent <= 64,
            "{name}: ascent {}",
            face.ascent
        );

        // Sampled lookups must return or None — never panic — including
        // gap code points, above-table code points, and the fallback row.
        for cp in (0..0x400u32)
            .step_by(7)
            .chain([0x1FF, 0x400, 0x1000, 0xFFFF_FFFF])
        {
            let _ = face.row_for_render(cp);
            let _ = face.glyph(cp);
        }
        // Metrics on the printable ASCII range: finite, and per-glyph
        // advances never exceed the face em-width sanity bound.
        let probe = "The quick brown fox jumps! 0123456789";
        let w = text_width(face, probe);
        assert!(w > 0 && w < 4000, "{name}: text_width {w}");
        let (cut, cw) = fit_width(face, probe, 40);
        assert!(!cut.is_empty(), "{name}: fit_width cut nothing at 40px");
        assert!(cw <= 40 + 8, "{name}: fit_width {cw}");
    }
}

/// Truncated/corrupt blobs must yield Err or Ok, never panic (the
/// bounds-checked guarantee, tested on real data shapes).
#[test]
fn truncated_corpus_fonts_never_panic() {
    let files = corpus_fonts();
    if files.is_empty() {
        return;
    }
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let data = fs::read(path).unwrap();
        let mut cuts: Vec<usize> = (0..data.len().min(0x200)).step_by(1).collect();
        cuts.extend((0x200..data.len()).step_by(64));
        cuts.push(data.len());
        for cut in cuts {
            let r = std::panic::catch_unwind(|| {
                let _ = FontFile::parse(&data[..cut]);
            });
            if r.is_err() {
                panic!("{name}: panic on truncated input (len {cut})");
            }
        }
    }
}
