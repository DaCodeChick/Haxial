//! Opaque 8-bit RGB color.
//!
//! The legacy on-disk solid-color representation is the 4-byte sequence
//! `[00][RR][GG][BB]` (palettes, solid-color fields) — the leading byte is
//! *ignored padding*, **not** alpha. Transparency in the legacy pipeline is
//! expressed structurally (transparent palette index, 1bpp mask bits), never
//! through a color alpha channel, so the engine color type deliberately has
//! three channels. Serializing/parsing those byte forms is a compatibility
//! concern and lives in `haxial-compat`.

/// Opaque 8-bit RGB color (no alpha channel; see module docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct Rgb8 {
    /// Red channel (0x00 = none … 0xFF = full).
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl Rgb8 {
    /// Construct from raw channel bytes (no color-space conversion).
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

impl core::fmt::Display for Rgb8 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

impl From<(u8, u8, u8)> for Rgb8 {
    fn from((r, g, b): (u8, u8, u8)) -> Self {
        Self::rgb(r, g, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_is_hex_triplet() {
        assert_eq!(Rgb8::rgb(0x1A, 0x2B, 0x3C).to_string(), "#1A2B3C");
        assert_eq!(Rgb8::default().to_string(), "#000000");
    }

    #[test]
    fn tuple_conversion() {
        assert_eq!(Rgb8::from((1, 2, 3)), Rgb8::rgb(1, 2, 3));
    }
}
