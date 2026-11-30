//! `.fnt` v2 bitmap-font blob: storage module ([`blob`]) and text
//! measurement ([`measure`]).
//!
//! Fonts are *format knowledge*, not engine vocabulary: the 1bpp glyph
//! raster layout, blob-absolute pixel-pool addressing, and advance
//! metrics all live here. The renderer (S3.2+) consumes this via
//! [`blob::Face::glyph`] and [`measure::text_width`].

pub mod blob;
pub mod measure;

pub use blob::{Face, FontFile, Glyph, GlyphRow};
pub use measure::text_width;
