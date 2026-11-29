//! Haxial legacy compatibility format parsers (S3.1, P5–P6).
//!
//! Decodes the *compatibility* file layouts recovered from the original
//! AppearanceEdit 1.400 tooling and runtime:
//!
//! - `hap`: the `.hap` container (v1 and v2), including the whole-file
//!   region-layout invariant (regions contiguous from 0x88, sum == file size)
//!   that holds for all 111 corpus files and the built-in v2 object.
//! - `appearance`: C section — the 512-entry part directory + 9-slice part
//!   blobs.
//! - `e_section`: E section — per-widget appearance bitmaps (v1 table and
//!   v2 `%IKN` encodings).
//! - `ink`: `%IKN` ink/mask records (F section, v2 E section).
//! - `system_icon`: `%MSI` system icon records (G section).
//!
//! Ground truth: `research/appearance-edit/04-hap-format.md`,
//! `14-s1-c-blob-and-9slice.md`, `22-s2-c-blob-rendering-pipeline.md`, and
//! the Python oracles in `tools/research/` (`hap_inspect.py`, `cstat.py`).
//! Cross-validation tests live in `tests/` and run against `refs/` when the
//! corpus is present.
//!
//! # Guarantees
//!
//! - Read-only, bounds-checked: malformed input yields `Err`, never panics
//!   and never reads outside the input slice.
//! - Exact consumption at file level: a `.hap` whose declared regions do not
//!   tile the file exactly is rejected (`Error::RegionGap`/`TrailingBytes`).

pub mod appearance;
pub mod e_section;
pub mod hap;
pub mod ink;
pub mod system_icon;

#[cfg(test)]
mod testutil;

pub use appearance::{CSection, PartBlob};
pub use e_section::{EEncoding, ESection};
pub use hap::{BlockA, DEncoding, DSection, HapFile, HapVersion};
pub use ink::{IknRecord, IknSub};
pub use system_icon::{MsiFormat, MsiRecord};

/// Errors for all compatibility parsers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A bounds-checked read from `haxial_core::endian`/bitmap decode failed.
    Core(haxial_core::Error),
    /// Magic bytes did not match the expected tag.
    BadMagic { field: &'static str, found: [u8; 4] },
    /// Container version not in `{1, 2}`.
    UnsupportedVersion(u16),
    /// File shorter than the documented minimum header.
    FileTooSmall(usize),
    /// A declared region did not start where the previous one ended
    /// (violates the contiguous-layout invariant).
    RegionGap {
        region: &'static str,
        expected: usize,
        found: usize,
    },
    /// A declared region extended past end-of-file.
    RegionPastEof {
        region: &'static str,
        offset: usize,
        size: usize,
    },
    /// Bytes left over after the last declared region.
    TrailingBytes(usize),
    /// Section-validity flag bytes 0x7C..0x82 not all valid.
    FlagsInvalid([u8; 6]),
    /// A section was present but shorter than its mandatory table.
    SectionTooSmall {
        section: &'static str,
        len: usize,
        min: usize,
    },
    /// A directory/table claimed more entries than the section holds.
    TablePastEof { section: &'static str },
    /// A directory offset pointed outside the pool or at a truncated record.
    BlobOffsetInvalid { entry: usize, offset: usize },
    /// E/F/G encoding flag byte not in `{1, 2}` for a present section.
    BadEncodingFlag { section: &'static str, flag: u8 },
    /// `%IKN` record shorter than its minimum header or with a truncated
    /// sub-record table.
    IknShape(&'static str),
    /// `%IKN` version field != 1.
    IknVersion(u16),
    /// `%IKN` sub-record references data past the record end.
    IknPayloadPastRecord { sub: usize },
    /// `%MSI` shorter than 16 bytes or dimensions/format invalid.
    MsiShape(&'static str),
    /// `%FNT` (font file) shape error (font crate reuses these).
    FontShape(&'static str),
}

impl From<haxial_core::Error> for Error {
    fn from(e: haxial_core::Error) -> Self {
        Error::Core(e)
    }
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Core(e) => write!(f, "core: {e}"),
            Error::BadMagic { field, found } => {
                write!(f, "bad magic in {field}: ")?;
                for b in found {
                    write!(f, "{b:02x}")?;
                }
                Ok(())
            }
            Error::UnsupportedVersion(v) => write!(f, "unsupported version {v}"),
            Error::FileTooSmall(n) => write!(f, "file too small: {n} bytes"),
            Error::RegionGap {
                region,
                expected,
                found,
            } => {
                write!(f, "{region} starts at {found:#x}, expected {expected:#x}")
            }
            Error::RegionPastEof {
                region,
                offset,
                size,
            } => {
                write!(f, "{region} {offset:#x}+{size:#x} passes end of file")
            }
            Error::TrailingBytes(n) => write!(f, "{n} trailing byte(s) after last region"),
            Error::FlagsInvalid(b) => write!(f, "invalid section flags {:02x?}", b),
            Error::SectionTooSmall { section, len, min } => {
                write!(f, "{section} section too small: {len:#x} < {min:#x}")
            }
            Error::TablePastEof { section } => write!(f, "{section} table exceeds section"),
            Error::BlobOffsetInvalid { entry, offset } => {
                write!(f, "entry {entry} offset {offset:#x} invalid")
            }
            Error::BadEncodingFlag { section, flag } => {
                write!(f, "{section} encoding flag {flag:#x} unknown")
            }
            Error::IknShape(s) => write!(f, "%IKN shape: {s}"),
            Error::IknVersion(v) => write!(f, "%IKN version {v} != 1"),
            Error::IknPayloadPastRecord { sub } => {
                write!(f, "%IKN sub {sub} payload past record")
            }
            Error::MsiShape(s) => write!(f, "%MSI shape: {s}"),
            Error::FontShape(s) => write!(f, "font shape: {s}"),
        }
    }
}

impl std::error::Error for Error {}

/// Result alias used across the crate.
pub type Result<T> = core::result::Result<T, Error>;
