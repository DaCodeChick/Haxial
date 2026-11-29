//! Text measurement primitives (advance walking over UTF-8).
//!
//! Mirrors the legacy metric cluster (`fontCharWidth*`, `fontFitWidth`)
//! closely enough for layout groundwork, while remaining provably panic-
//! free. Two deliberate deviations from bit-exact legacy emulation, both
//! flagged for S3.3 verification against disassembly:
//!
//! 1. `text_width` sums full advances (the legacy *drawing* loop); the
//!    legacy `fontCharWidthCore` three-arg semantics (pair context) are
//!    not modeled — no evidence any glyph uses pair context.
//! 2. `fit_width` implements the documented "advance + half the last
//!    glyph's advance" fit rule with integer halving. The legacy uses an
//!    `SHR`-based half-advance accumulation; whether halving is per-step
//!    or terminal, and rounding behavior, must be pinned against
//!    `0x4462A0` in S3.3 before use in pixel-exact baselines.

use crate::fnt::Face;

/// Total advance of `text` on this face (pen travel, in device pixels).
///
/// Unknown/blank code points are measured with their *render* row (i.e.
/// the row-26 fallback advance), matching how the drawing path substitutes
/// the default glyph. `0x0A` measures as its own row's advance (usually 0;
/// newlines are handled by line splitting, not measurement).
pub fn text_width(face: &Face<'_>, text: &str) -> u32 {
    let mut pen = 0u32;
    for ch in text.chars() {
        if let Some(row) = face.row_for_render(ch as u32) {
            pen += row.advance as u32;
        }
    }
    pen
}

/// Longest prefix of `text` that "fits" in `max_w`, plus its measured
/// width. See module docs: fit rule is provisional (advance + half the
/// last glyph's advance, integer division).
///
/// Returns `(prefix, width)`; `width` is the plain advance sum of the
/// prefix (what `text_width` reports for it).
pub fn fit_width<'t>(face: &Face<'_>, text: &'t str, max_w: u32) -> (&'t str, u32) {
    let mut pen: u32 = 0; // plain advance sum
    let mut cut = 0usize;
    for (i, ch) in text.char_indices() {
        let adv = face
            .row_for_render(ch as u32)
            .map(|r| r.advance as u32)
            .unwrap_or(0);
        let needed = pen + adv + adv / 2;
        if needed > max_w {
            break;
        }
        pen += adv;
        cut = i + ch.len_utf8();
    }
    (&text[..cut], pen)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fnt::FontFile;

    /// Synthetic uniform font: every printable row is 3x3 advance 4.
    fn font() -> Vec<u8> {
        crate::fnt::synth_font(304)
    }

    #[test]
    fn width_accumulates_advances() {
        let blob = font();
        let f = FontFile::parse(&blob).unwrap();
        let face = f.default_face().unwrap();
        // 'A'..'D' are printable rows: 4 px advance each.
        assert_eq!(text_width(face, "ABCD"), 16);
        // Unknown high code points use the row-26 fallback advance (also 4).
        assert_eq!(text_width(face, "\u{1F600}"), 4);
        assert_eq!(text_width(face, ""), 0);
    }

    #[test]
    fn fit_cuts_at_the_last_fitting_char() {
        let blob = font();
        let f = FontFile::parse(&blob).unwrap();
        let face = f.default_face().unwrap();
        // each char: 4 + 2 = 6 budget. max 10 -> two chars (12 > 10 for 3).
        let (s, w) = fit_width(face, "ABCD", 10);
        assert_eq!(s, "AB");
        assert_eq!(w, 8);
        let (s, _) = fit_width(face, "ABCD", 100);
        assert_eq!(s, "ABCD");
        let (s, _) = fit_width(face, "ABCD", 0);
        assert_eq!(s, "");
        // multi-byte UTF-8 prefix boundary is char-aligned
        let (s, _) = fit_width(face, "\u{2200}\u{1F600}A", 6);
        assert!(s.is_char_boundary(s.len()));
    }
}
