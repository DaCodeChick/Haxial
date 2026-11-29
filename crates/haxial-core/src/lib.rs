//! Haxial engine-owned foundation types.
//!
//! Layer: engine-owned (`haxial-core` has no platform, renderer, or
//! compatibility-format dependencies). Everything here must stay
//! host-independent and panic-free on malformed input.
//!
//! Modules:
//! - [`endian`]: bounds-checked byte reader (all legacy formats are
//!   big-endian unless explicitly noted).
//! - [`geometry`]: rect/size/quad/inset types, clip stack, scaling helper.
//! - [`hash`]: FNV-1a 32-bit with ASCII case-insensitive variants.
//! - [`image``: Bitmap9 pixel model (pixel formats, stride formulas,
//!   palette order, transparency) and 9-slice geometry decomposition.

pub mod endian;
pub mod geometry;
pub mod hash;
pub mod image;

pub use endian::ByteReader;
pub use geometry::{ClipStack, Insets, Quad, Rect, Size};
pub use image::{slice_nine, BitmapImage, NineSliceSides, Pixel, PixelFormat, Rgba8, StrideRule};

/// Errors shared by core primitives. All are "input is malformed" conditions;
/// none are recoverable-by-retry states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A read attempted `need` bytes at `at` but only `have` remained.
    Eof { at: usize, need: usize, have: usize },
    /// A `bpl`/format byte was not one of the supported Bitmap9 formats.
    /// Carries the raw byte value.
    UnsupportedPixelFormat(u8),
    /// Secondary-plane mode nibble outside `{0,1,2,4,8}`.
    BadSecondaryMode(u8),
    /// An index into a pixel/palette buffer fell outside the buffer.
    OutOfBounds { region: &'static str, offset: usize },
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Eof { at, need, have } => {
                write!(f, "eof at {at:#x}: need {need} byte(s), have {have}")
            }
            Error::UnsupportedPixelFormat(b) => write!(f, "unsupported pixel format byte {b:#04x}"),
            Error::BadSecondaryMode(m) => write!(f, "bad secondary plane mode {m:#x}"),
            Error::OutOfBounds { region, offset } => {
                write!(f, "out-of-bounds access into {region} at {offset:#x}")
            }
        }
    }
}

impl std::error::Error for Error {}
