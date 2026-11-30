//! Haxial engine-owned foundation types.
//!
//! Layer: engine-owned (`haxial-core` has no platform, renderer, or
//! compatibility-format dependencies). Everything here must stay
//! host-independent and panic-free on malformed input.
//!
//! Scope rule (S3.1.1): this crate owns *format-independent* primitives
//! only. Legacy file-layout knowledge (blob headers, packed pixel layouts,
//! palette byte orders, stride families, section layouts) belongs to
//! `haxial-compat`, so engines here never encode a specific historical
//! serialization.
//!
//! Modules:
//! - [`geometry`]: rect/size/quad/inset types, clip stack, scaling helper.
//!   Coordinate conversions between representations are fallible
//!   ([`TryFrom`] style); space transformations saturate.
//! - [`color`]: the opaque [`Rgb8`] color type (no alpha channel).
//! - [`nine_slice`]: 9-slice destination geometry (format-independent).
//! - [`hash`]: FNV-1a 32-bit with ASCII case-insensitive variants
//!   (string-key groundwork for the widget registry; see module docs).
//!
//! There is deliberately **no** engine-level `Pixel` enum: decoded-pixel
//! access is provided by the concrete format decoders in `haxial-compat`
//! (returning [`Option<Rgb8>`] or mask bits), because no engine-level
//! bitmap representation stores decoded pixel values.

pub mod color;
pub mod geometry;
pub mod hash;
pub mod nine_slice;

pub use color::Rgb8;
pub use geometry::{ClipStack, CoordinateOverflow, Insets, Quad, Rect, Size};
pub use nine_slice::{NineSliceSides, slice_nine};
