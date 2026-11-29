//! Bitmap9 pixel model: the shared 1/2/4/8 bpp + 24bpp palette/RGB image
//! representation used by 9-slice parts, glyph bitmaps, ink records, and
//! system icons.
//!
//! Source grounding (`research/appearance-edit/22-s2-c-blob-rendering-pipeline.md`
//! §2–§4, `14-s1-c-blob-and-9slice.md`, `04-hap-format.md`):
//!
//! - Colors on disk are stored `[00][RR][GG][BB]` (u32 BE) in palettes and
//!   solid-color fields; `[00][BB][GG][RR]` (u32 LE) in the D section. Both
//!   decode to [`Rgba8`].
//! - Indexed formats: pixel value is a *palette index*; index ==
//!   `transparent_index` means "skip draw" (transparency), NOT "draw black".
//! - The palette always precedes the pixel data in every blob layout
//!   (cBlobHeaderDecode: `pixelBase = blob + hdr + paletteSize`).
//! - Two stride families exist and are NOT interchangeable:
//!   - **Bitmap9 images** (9-slice parts, E bitmaps, glyph *images*):
//!     4-byte-aligned stride, masks `{1bpp:7, 2bpp:3, 4bpp:1, 8bpp:0}` —
//!     the table verified against 4243 corpus/built-in blobs (0 errors).
//!   - **Glyph pool bitmaps**: packed stride `(w + 7) >> 3` per row, no
//!     alignment (fnt_inspect oracle, 11/11 files).

pub mod bitmap9;
pub mod nine_slice;

pub use bitmap9::{BitmapImage, Pixel, PixelFormat, StrideRule};
pub use nine_slice::{slice_nine, NineSliceSides};

/// Opaque 8-bit RGBA color. The legacy on-disk `[00RRGGBB]` form carries no
/// alpha; transparency is expressed by [`Pixel::Transparent`], not by `a`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgba8 {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Decode the legacy solid-color representation: big-endian
    /// `[ignored][RR][GG][BB]` (e.g. C-blob `clearColour`, gradient stops).
    pub const fn from_be00rrggbb(v: u32) -> Self {
        Self {
            r: ((v >> 16) & 0xFF) as u8,
            g: ((v >> 8) & 0xFF) as u8,
            b: (v & 0xFF) as u8,
        }
    }

    /// Decode a D-section color word: little-endian `0x00BBGGRR`.
    pub const fn from_le00bbggrr(v: u32) -> Self {
        Self {
            r: (v & 0xFF) as u8,
            g: ((v >> 8) & 0xFF) as u8,
            b: ((v >> 16) & 0xFF) as u8,
        }
    }

    /// Pack as `0x00RRGGBB` (opaque color key form).
    pub const fn to_be00rrggbb(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }
}
