//! Haxial legacy compatibility format parsers.
//!
//! This crate owns **legacy serialization knowledge**: the `.hap`
//! container layout, appearance-part records (C section), the color table
//! (D section), per-widget bitmap stores (E section), `%IKN` icon/mask
//! records (F section and v2 E), `%MSI` system-icon records (G section),
//! and the `.fnt` v2 bitmap-font blob. Engine-independent vocabulary these
//! decoders produce (`Rgb8`, nine-slice geometry) lives in
//! `haxial-core`; everything layout-specific lives here.
//!
//! Ground truth: `research/appearance-edit/04-hap-format.md`,
//! `14-s1-c-blob-and-9slice.md`, `22-s2-c-blob-rendering-pipeline.md`,
//! `21-s2-font-and-text-pipeline.md`, and the Python oracles in
//! `tools/research/` (`hap_inspect.py`, `cstat.py`, `fnt_inspect.py`).
//! Cross-validation tests live in `tests/` and run against `refs/` when
//! the corpus is present (they skip when it is absent).
//!
//! # Guarantees
//!
//! - Read-only, bounds-checked: malformed input yields `Err`, never
//!   panics, and never reads outside the input slice.
//! - Exact consumption at file level: a `.hap` whose declared regions do
//!   not tile the file exactly is rejected ([`Error::RegionGap`] /
//!   [`Error::TrailingBytes`]).
//! - Packed storage access (`pixel_bytes`, raw units) is kept separate
//!   from semantic decoding (`color_at`, palette lookups); no API returns
//!   an untyped "pixel" enum.
//!
//! ```
//! use haxial_compat::HapFile;
//!
//! // Malformed input is an ordinary error, not a panic.
//! assert!(HapFile::parse(&[0u8; 4]).is_err());
//! ```

pub mod appearance;
pub mod bitmap;
pub mod color;
pub mod fnt;
pub mod hap;
pub mod icons;
pub mod system_icons;
pub mod widget_images;

#[cfg(test)]
mod fixtures;

pub use appearance::{AppearancePart, AppearanceParts, PartExt};
pub use bitmap::{BitmapData, BitmapFormat, BitmapHeader, SecondaryPlane, StrideRule};
pub use fnt::{Face, FontFile, Glyph, GlyphRow, text_width};
pub use hap::{AppearanceMetadata, ColorTable, ColorTableEncoding, HapFile, HapVersion};
pub use icons::{Icon, IconImage};
pub use system_icons::{SystemIcon, SystemIconFormat};
pub use widget_images::{WidgetImage, WidgetImageEncoding, WidgetImages};

/// Errors for all compatibility parsers. Every variant describes malformed
/// or unsupported *input*, never a recoverable state; detailed offsets and
/// counts are preserved so tools can locate the corruption.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// A packed format byte (bpp / format field) was not a supported
    /// encoding. Transparent passthrough of the concrete conversion
    /// failure: Display (including the offending byte) comes from
    /// `InvalidFormatByte` itself — no prose wrapper is inserted.
    #[error(transparent)]
    Format(#[from] bitmap::InvalidFormatByte),

    /// Magic bytes did not match the expected tag.
    #[error("bad magic in {field}: {found:02x?}")]
    BadMagic {
        /// Which tag was expected at this position.
        field: &'static str,
        /// The 4 bytes actually found there.
        found: [u8; 4],
    },
    /// Container version not in `{1, 2}`.
    #[error("unsupported container version {0}")]
    UnsupportedVersion(u16),
    /// File shorter than the documented minimum header.
    #[error("file too small: {0} bytes")]
    FileTooSmall(usize),
    /// A declared region did not start where the previous one ended
    /// (violates the contiguous-layout invariant).
    #[error("{region} starts at {found:#x}, expected {expected:#x}")]
    RegionGap {
        /// Region whose start was checked.
        region: &'static str,
        /// End of the previous region (where this one must start).
        expected: usize,
        /// Offset the header table declares.
        found: usize,
    },
    /// A declared region extended past end-of-file.
    #[error("{region} at {offset:#x} + {size:#x} passes end of file")]
    RegionPastEof {
        /// Region whose declared extent overflowed the file.
        region: &'static str,
        /// Declared region start (file-relative).
        offset: usize,
        /// Declared region size.
        size: usize,
    },
    /// Bytes left over after the last declared region.
    #[error("{0} trailing byte(s) after last region")]
    TrailingBytes(usize),
    /// Section-validity flag bytes 0x7C..0x82 not all valid.
    #[error("invalid section flags {0:02x?}")]
    FlagsInvalid([u8; 6]),
    /// A section was present but shorter than its mandatory table.
    #[error("{section} section too small: {len:#x} < {min:#x}")]
    SectionTooSmall {
        /// Section name for diagnostics.
        section: &'static str,
        /// Bytes actually available.
        len: usize,
        /// Mandatory table length for this section kind.
        min: usize,
    },

    // ---- text measurement ----
    /// Input bytes are not valid UTF-8 at byte offset `at` (legacy
    /// contract: the whole measurement fails, like its `len < 0`).
    #[error("invalid UTF-8 at byte {0:#x}")]
    InvalidUtf8(usize),
    /// Sum of glyph advances exceeded `u32::MAX` at byte `at`.
    #[error("text width overflow at byte {at:#x} (pen {width})")]
    MeasureOverflow {
        /// Byte offset where the overflow was detected.
        at: usize,
        /// Running pen width (widened) at that point.
        width: i64,
    },
    /// A directory/table offset pointed at an invalid region: below the
    /// pool (or table) start, or — in the E/F/G tables — at content that
    /// must resolve but fails to decode. Stale out-of-range offsets are
    /// *skipped*, not errors (legacy walker parity). `entry` is the
    /// directory index, `offset` the stored value.
    #[error("entry {entry} offset {offset:#x} invalid")]
    BlobOffsetInvalid {
        /// Directory/table index holding the bad entry.
        entry: usize,
        /// The stored offset value.
        offset: usize,
    },
    /// E/F/G encoding flag byte not in `{1, 2}` for a present section.
    #[error("{section} encoding flag {flag:#x} unknown")]
    BadEncodingFlag {
        /// Section with the unknown flag.
        section: &'static str,
        /// Raw flag byte (valid: 1 or 2).
        flag: u8,
    },

    /// A bitmap record's shape was invalid: zero dimensions, a pixel plane
    /// that does not exactly fill `stride × height`, or a malformed
    /// palette/header length.
    #[error("bitmap shape: {0}")]
    BitmapShape(&'static str),

    // ---- %IKN icon/mask records ----
    /// `%IKN` record shorter than its minimum header or with a truncated
    /// sub-record table.
    #[error("%IKN shape: {0}")]
    IconShape(&'static str),
    /// `%IKN` version field != 1.
    #[error("%IKN version {0} != 1")]
    IconVersion(u16),
    /// `%IKN` sub-record references data past the record end.
    #[error("%IKN sub {sub} payload past record")]
    IconPayloadPastRecord {
        /// Sub-table index whose payload reference left the window.
        sub: usize,
    },

    // ---- %MSI system-icon records ----
    /// `%MSI` shorter than 16 bytes or dimensions/format invalid.
    #[error("%MSI shape: {0}")]
    SystemIconShape(&'static str),

    // ---- .fnt v2 font blobs ----
    /// Font blob shorter than the mandatory structure at `at`.
    #[error("font truncated at {at:#x}: need {need}, have {have}")]
    FontTruncated {
        /// Byte offset where the mandatory structure starts.
        at: usize,
        /// Bytes required.
        need: usize,
        /// Bytes available.
        have: usize,
    },
    /// Font header version field is not 2.
    #[error("font version {0} != 2")]
    FontVersion(u16),
    /// Font face-count field > 1: not present in any sample; rejected
    /// until a second-face layout is independently confirmed.
    #[error("font face count {0} > 1 unsupported")]
    UnsupportedFaceCount(u8),
    /// Declared blob size (u32BE @+0x08) disagrees with the input length.
    #[error("font declared size {declared:#x} != actual {actual:#x}")]
    FontSizeMismatch {
        /// Size declared in the header (+0x08, BE u32).
        declared: usize,
        /// Actual input length.
        actual: usize,
    },
    /// A face slot / face block / row table / pixel pool block is
    /// truncated or otherwise inconsistent.
    #[error("font shape: {0}")]
    FontShape(&'static str),
}

/// Result alias used across the crate.
pub type Result<T> = core::result::Result<T, Error>;
