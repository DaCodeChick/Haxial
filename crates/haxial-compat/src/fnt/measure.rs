//! UTF-8 text measurement over a [`crate::fnt::blob::Face`] — the Rust
//! equivalent of the legacy `textWidth` (`0x43B650`).
//!
//! Contract (code-confirmed, doc 21 §11):
//! - Input is **raw UTF-8 bytes**; malformed bytes fail the whole
//!   measurement with an error (the legacy code returned a negative
//!   length for this case).
//! - Control bytes 0x00-0x1F are *skipped without advancing the pen*
//!   (control chars are not drawn); newline (0x0A) is legal input that
//!   contributes zero width.
//! - A code point without a glyph row (and without the row-26 fallback)
//!   contributes **0** — not a substitute-box width. (The S3.1
//!   `substitute_width` helper was a fabricated concept; removed.)
//!
//! `textFitWidth` (truncation) is deliberately **not** implemented: no
//! verified consumer exists yet, and its V1 `lastCpEnd` pen-reset quirk
//! has unproven semantics. It will be specified with its first real
//! consumer (S3.3 text editing), not frozen now.

use crate::Result;
use crate::fnt::blob::Face;

/// Decode the next UTF-8 scalar at `i`, returning `(scalar, byte_length)`.
/// Matches the legacy 4-byte decoder's strictness (overlong forms,
/// surrogates, and lead bytes above 0xF0 rejected).
fn decode_char(s: &[u8], i: usize) -> Option<(u32, usize)> {
    let b0 = s[i];
    match b0 {
        0x00..=0x7F => Some((b0 as u32, 1)),
        0xC2..=0xDF => {
            let b1 = *s.get(i + 1)?;
            if b1 & 0xC0 != 0x80 {
                return None;
            }
            Some((((b0 as u32 & 0x1F) << 6) | (b1 as u32 & 0x3F), 2))
        }
        0xE0..=0xEF => {
            let b1 = *s.get(i + 1)?;
            let b2 = *s.get(i + 2)?;
            let keep1 = if b0 == 0xE0 {
                (0xA0..=0xBF).contains(&b1)
            } else {
                b1 & 0xC0 == 0x80
            };
            let keep2 = if b0 == 0xED {
                b1 < 0xA0
            } else {
                b2 & 0xC0 == 0x80
            };
            if !keep1 || !keep2 {
                return None;
            }
            Some((
                ((b0 as u32 & 0x0F) << 12) | ((b1 as u32 & 0x3F) << 6) | (b2 as u32 & 0x3F),
                3,
            ))
        }
        0xF0 => {
            let b1 = *s.get(i + 1)?;
            let b2 = *s.get(i + 2)?;
            let b3 = *s.get(i + 3)?;
            if !(0x90..=0xBF).contains(&b1) || b2 & 0xC0 != 0x80 || b3 & 0xC0 != 0x80 {
                return None;
            }
            Some((
                ((b0 as u32 & 0x07) << 18)
                    | ((b1 as u32 & 0x3F) << 12)
                    | ((b2 as u32 & 0x3F) << 6)
                    | (b3 as u32 & 0x3F),
                4,
            ))
        }
        _ => None, // 0x80-0xBF, 0xF1-0xFF: invalid lead
    }
}

/// Total advance width of a UTF-8 string, measured glyph by glyph.
///
/// Malformed UTF-8 (including truncated sequences) yields
/// [`crate::Error::InvalidUtf8`] — the legacy contract's "negative
/// length" case, made explicit.
///
/// # Errors
///
/// [`crate::Error::InvalidUtf8`] on any malformed byte sequence;
/// [`crate::Error::MeasureOverflow`] if the sum of advances would
/// exceed `u32::MAX`.
pub fn text_width(face: &Face<'_>, s: &[u8]) -> Result<u32> {
    let mut width = 0u32;
    let mut i = 0usize;
    while i < s.len() {
        let Some((cp, n)) = decode_char(s, i) else {
            return Err(crate::Error::InvalidUtf8(i));
        };
        i += n;
        // Control bytes are skipped without advancing the pen.
        if cp < 0x20 {
            continue;
        }
        // Legacy parity: the pen advances by the *selected row's* advance
        // byte unconditionally (`penX += byte[row+0xC]` in inkBlitCore),
        // including rows with an empty bitmap (e.g. spaces) and the
        // row-26 fallback for missing glyphs. Selection therefore runs
        // through `row_for_render`, NOT `glyph` (a `None` bitmap must
        // still advance the pen).
        let advance = face.row_for_render(cp).map_or(0, |r| u32::from(r.advance));
        width = width
            .checked_add(advance)
            .ok_or(crate::Error::MeasureOverflow {
                at: i - n,
                width: width as i64,
            })?;
    }
    Ok(width)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fnt::blob::{FontFile, synth_font};

    fn face() -> Face<'static> {
        // Leaked fixture: tests only.
        let b: &'static Vec<u8> = Box::leak(Box::new(synth_font(0x120)));
        FontFile::parse(b).unwrap().default_face().copied().unwrap()
    }

    #[test]
    fn width_matches_oracle_recipe() {
        // Fixture: every glyph has advance 4. Oracle (independent Python
        // recipe, tools/research/fnt_inspect.py parity):
        //   tw(s) = sum(4 for cp in s if ord(cp) >= 0x20)
        let face = face();
        let cases: &[&str] = &["", "abc", "Hello, world!", "\n", "a\nb", "日本語", "é☃"];
        for case in cases {
            let oracle: u32 = case
                .chars()
                .filter(|c| *c as u32 >= 0x20)
                .map(|_| 4u32)
                .sum();
            assert_eq!(
                text_width(&face, case.as_bytes()).unwrap(),
                oracle,
                "case {case:?}"
            );
        }
        // 3-byte CJK scalars decode as single scalars; keys >= 0x120
        // fall back to row 26 (advance 4) rather than measuring 0.
        assert_eq!(text_width(&face, "日本語".as_bytes()).unwrap(), 12);
    }

    #[test]
    fn control_bytes_and_newline_advance_nothing() {
        let face = face();
        // 5 visible letters + newline + 1 letter: newline contributes 0.
        assert_eq!(text_width(&face, b"hello\nw").unwrap(), 6 * 4);
        // Bare control run contributes 0.
        assert_eq!(text_width(&face, b"\x00\x01\x1f").unwrap(), 0);
    }

    #[test]
    fn invalid_utf8_is_an_error() {
        let face = face();
        // Lone continuation byte.
        assert!(text_width(&face, b"a\x80b").is_err());
        // Truncated 3-byte sequence.
        assert!(text_width(&face, b"a\xE2\x9C").is_err());
        // Overlong encoding of '/'.
        assert!(text_width(&face, b"\xC0\xAF").is_err());
        // Overlong 3-byte form.
        assert!(text_width(&face, b"\xE0\x80\x80").is_err());
        // Surrogate half.
        assert!(text_width(&face, b"\xED\xA0\x80").is_err());
        // 5-byte form.
        assert!(text_width(&face, b"\xF8\x80\x80\x80\x80").is_err());
        // Truncated at the end.
        assert!(text_width(&face, &"ab☃".as_bytes()[..4]).is_err());
        // Valid 4-byte scalar measures.
        assert_eq!(text_width(&face, "😀".as_bytes()).unwrap(), 4);
    }
}
