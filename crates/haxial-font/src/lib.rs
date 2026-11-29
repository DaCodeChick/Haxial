//! Haxial bitmap font model (S3.1, P7–P8).
//!
//! The legacy text stack is a pure bitmap-glyph system (no platform font
//! dependency, see `research/appearance-edit/21-s2-font-and-text-pipeline.md`):
//! `.fnt` v2 blobs carry 24-byte face blocks (ascent/descent), 16-byte glyph
//! row tables indexed by code point, and a 1bpp MSB-first pixel pool with
//! packed strides.
//!
//! This crate models the *data*: file parsing, the exact row-selection
//! algorithm of `inkBlitCore` (direct index < 0x100, binary search above,
//! row-26 missing-glyph fallback), and metric primitives (advance width,
//! fit-width). Rendering/blitting is out of scope (S3.2/S3.3).
//!
//! # Guarantees
//!
//! Parsing is bounds-checked and panic-free; a corrupt blob yields `Err`.
//! Row/glyph *lookup* on a valid file is total: out-of-range or invalid
//! glyphs yield `None` (draw nothing), never panics.

pub mod fnt;
pub mod text;

pub use fnt::{Face, FontFile, Glyph, GlyphRow};
pub use text::{fit_width, text_width};

/// Font-level errors (all "malformed input").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Blob shorter than the mandatory structure.
    Eof { at: usize, need: usize, have: usize },
    /// Magic bytes are not `%FNT`.
    BadMagic,
    /// Header version field is not 2.
    UnsupportedVersion(u16),
    /// Face count field > 1: not present in any sample; rejected until a
    /// second-face layout is independently confirmed.
    UnsupportedFaceCount(u8),
    /// Declared blob size (u32BE @+0x08) disagrees with the input length.
    SizeMismatch { declared: usize, actual: usize },
    /// A face slot / face block / row table / pool block is truncated or
    /// otherwise inconsistent.
    Shape(&'static str),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Eof { at, need, have } => {
                write!(f, "eof at {at:#x}: need {need}, have {have}")
            }
            Error::BadMagic => write!(f, "not a %FNT blob"),
            Error::UnsupportedVersion(v) => write!(f, "font version {v} != 2"),
            Error::UnsupportedFaceCount(n) => write!(f, "face count {n} > 1 unimplemented"),
            Error::SizeMismatch { declared, actual } => {
                write!(f, "declared size {declared:#x} != actual {actual:#x}")
            }
            Error::Shape(s) => write!(f, "font shape: {s}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = core::result::Result<T, Error>;
