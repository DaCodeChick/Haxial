//! Built-in (embedded) font validation — reproducible probe (S3.1.2).
//!
//! The four built-in Myoklonika-family fonts live inside the original
//! binary, not in `refs/`, and cannot be committed here (asset
//! redistribution rights unresolved). Extract them locally and point
//! `HAXIAL_BUILTIN_FONTS=/dir` at a directory of `*.fnt` extracts to
//! run; unset, this test passes vacuously (stated, not silently
//! skipped). This restores the S3.1-era `HAXIAL_BUILTIN_FONTS`
//! convention after the `haxial-font` crate was folded into
//! `haxial-compat::fnt`. Each extract is a raw font blob (starts with
//! `%FNT\x00\x02` + size). Checks: full parse; every row-table index
//! decodes; every resolved glyph's pixel block has exactly
//! `rowBytes × height` bytes inside the blob; `text_width` equals a
//! manual advance sum over the same selection rule.
//!
//! Expected shape of the current extracts (bf0..bf3, measured
//! 2026-11-29): 5 faces / 2236 rows / 0 undecoded rows.

use haxial_compat::{Face, FontFile, text_width};

#[test]
fn builtin_fonts_parse_and_resolve() {
    let Ok(dir) = std::env::var("HAXIAL_BUILTIN_FONTS") else {
        eprintln!("HAXIAL_BUILTIN_FONTS unset — built-in font probe skipped");
        return;
    };
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("cannot read {dir}: {e}"))
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "fnt"))
        .collect();
    paths.sort();
    assert_eq!(paths.len(), 4, "expected the four bf*.fnt extracts");

    let mut faces = 0;
    let mut rows = 0;
    for path in &paths {
        let data = std::fs::read(path).unwrap();
        let font = FontFile::parse(&data).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        assert!(!font.faces().is_empty());
        for face in font.faces() {
            faces += 1;
            rows += face.rows;
            check_face(path.display().to_string(), face);
        }
    }
    // Pin the aggregate shape of the four extracts so a parser
    // regression cannot hide inside "parses fine".
    assert_eq!(
        (faces, rows),
        (5, 2236),
        "built-in extracts changed shape ({faces} faces / {rows} rows)"
    );
}

fn check_face(name: String, face: &Face<'_>) {
    // Row-table totality: every row index decodes.
    for idx in 0..face.rows {
        assert!(face.row_raw(idx).is_some(), "{name}: row {idx} undecodable");
    }
    // Full-table pixel sweep: every resolvable glyph's block is exactly
    // rowBytes × height bytes, both via glyph_at (raw table) and via
    // glyph (selection + fallback), without panicking.
    for idx in 0..face.rows {
        if let Some(g) = face.glyph_at(idx) {
            let need = usize::from(g.row.width).div_ceil(8) * usize::from(g.row.height);
            assert_eq!(g.data.pixel_bytes().len(), need, "{name}: row {idx}");
        }
    }
    for cp in 0..0x4000u32 {
        if let Some(g) = face.glyph(cp) {
            let need = usize::from(g.row.width).div_ceil(8) * usize::from(g.row.height);
            assert_eq!(g.data.pixel_bytes().len(), need, "{name}: cp {cp:#x}");
        }
    }
    // Measurement parity: text_width must equal the manual sum of the
    // selected rows' advances (the pen rule), for ASCII + a few Latin-1
    // and CJK probes. Compare per decoded *character* (text_width
    // decodes UTF-8), measured through row_for_render.
    for probe in [" ", "Hello, World!", "aa", "áéõ", "文件"] {
        let mut manual: u32 = 0;
        let mut ok = true;
        for c in probe.chars() {
            if let Some(r) = face.row_for_render(c as u32) {
                manual += u32::from(r.advance);
            } else {
                ok = false;
            }
        }
        let w = text_width(face, probe.as_bytes()).unwrap();
        if ok {
            assert_eq!(w, manual, "{name}: width mismatch for {probe:?}");
        }
    }
}
