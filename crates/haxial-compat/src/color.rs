//! Packed color words.
//!
//! Haxial stores colors as **three-channel** values (see
//! [`haxial_core::Rgb8`]): every color word on disk has a leading
//! `0x00` byte. That byte is *padding*, not an alpha channel, so it does
//! not belong in the type — it belongs in these conversion functions.
//! Two byte orders exist:
//!
//! - `[00][RR][GG][BB]` big-endian words: 9-slice record `clear_color`,
//!   palette entries, glyph clear colors.
//! - `0x00BBGGRR` little-endian GDI words: the D-section color table and
//!   the 12-byte ext blocks' gradient colors.

pub use haxial_core::Rgb8;

/// Decode a big-endian `[00][RR][GG][BB]` word (the leading `00` skipped).
#[inline]
pub const fn from_be00rrggbb(v: u32) -> Rgb8 {
    Rgb8::rgb(
        ((v >> 16) & 0xFF) as u8,
        ((v >> 8) & 0xFF) as u8,
        (v & 0xFF) as u8,
    )
}

/// Inverse of [`from_be00rrggbb`] (re-adds the leading `00`).
#[inline]
pub const fn to_be00rrggbb(c: Rgb8) -> u32 {
    (c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32
}

/// Decode a little-endian GDI `0x00BBGGRR` word.
#[inline]
pub const fn from_le00bbggrr(v: u32) -> Rgb8 {
    Rgb8::rgb(
        (v & 0xFF) as u8,
        ((v >> 8) & 0xFF) as u8,
        ((v >> 16) & 0xFF) as u8,
    )
}

/// Inverse of [`from_le00bbggrr`].
#[inline]
pub const fn to_le00bbggrr(c: Rgb8) -> u32 {
    c.r as u32 | (c.g as u32) << 8 | (c.b as u32) << 16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_words_roundtrip_both_orders() {
        let c = Rgb8::rgb(0x11, 0x22, 0x33);
        assert_eq!(from_be00rrggbb(to_be00rrggbb(c)), c);
        assert_eq!(from_le00bbggrr(to_le00bbggrr(c)), c);
        // Explicit byte order: BE packs R at byte1, LE packs B at byte0.
        assert_eq!(to_be00rrggbb(c), 0x0011_2233);
        assert_eq!(to_le00bbggrr(c), 0x0033_2211);
        // The top byte is always skipped/zero — no alpha to preserve.
        assert_eq!(from_be00rrggbb(0xFF11_2233).b, 0x33);
    }
}
