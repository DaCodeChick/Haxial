//! Built-in font validation (S3.1 feasibility probe).
//!
//! The four built-in fonts (Myoklonika family) are embedded in the original
//! binary, not shippable here. Set `HAXIAL_BUILTIN_FONTS=/dir` containing
//! `*.fnt` extracts to run; unset, passes vacuously. Each extract is a raw
//! font blob (starts with `%FNT\x00\x02` + size). Checks: full parse; every
//! row index decodes; every glyph reference resolves or yields `None`
//! without panicking; every resolved glyph's pixel block has exactly
//! `rowBytes * height` bytes inside the blob.

use haxial_font::FontFile;

#[test]
fn builtin_fonts_parse_and_resolve() {
    let Ok(dir) = std::env::var("HAXIAL_BUILTIN_FONTS") else {
        eprintln!("HAXIAL_BUILTIN_FONTS unset — built-in font probe skipped");
        return;
    };
    let mut checked = 0;
    for e in std::fs::read_dir(&dir).unwrap() {
        let path = e.unwrap().path();
        if !path.extension().is_some_and(|x| x == "fnt") {
            continue;
        }
        let data = std::fs::read(&path).unwrap();
        let font = FontFile::parse(&data).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        assert!(!font.faces().is_empty());
        for face in font.faces() {
            // Row-table totality: every row index yields a decodable row.
            for idx in 0..face.rows {
                assert!(face.row_raw(idx).is_some(), "row {idx} undecodable");
            }
            // Glyph totality over a wide cp space + exact pixel extents.
            for cp in 0..0x4000u32 {
                if let Some(g) = face.glyph(cp) {
                    let need = (usize::from(g.row.width).div_ceil(8)) * usize::from(g.row.height);
                    assert_eq!(g.image.pixels().len(), need);
                }
            }
        }
        checked += 1;
    }
    assert_eq!(checked, 4, "four built-in font extracts expected");
}
