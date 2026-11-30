//! Shared legacy bitmap storage: format codes, the two row-stride
//! families, secondary-plane modes, and packed pixel access.
//!
//! Two *independent* stride families exist in the legacy data and must
//! never be conflated (research docs 14/21/22, oracles `cstat.py`,
//! `hap_inspect.py`, `fnt_inspect.py`):
//!
//! - [`StrideRule::Aligned4`] — the 9-slice family (C parts, E bitmaps,
//!   `%IKN` images, `%MSI` icons): strides round up to whole 4-byte words.
//! - [`StrideRule::Packed`] — the glyph-pixel-pool family: rows are
//!   exactly `ceil(width * bpp / 8)` bytes, no padding.
//!
//! The same (width, bpp) yields *different* strides in the two families
//! (21×1bpp is 3 bytes packed, 4 aligned), so the rule is part of a
//! record's identity, not an implementation detail.
//!
//! Packed *storage* access ([`BitmapData::pixel_bytes`],
//! [`BitmapData::unit_at`]) is deliberately separated from *semantic*
//! decoding ([`BitmapData::color_at`], [`BitmapData::mask_at`]): the
//! first expose raw encoded units; the second interpret them (palette,
//! transparency, ink). There is intentionally no untyped "pixel" return:
//! color decoding yields `Option<Rgb8>`, glyph masks yield
//! `Option<bool>`, and `None` means "draw nothing / undefined" — use
//! `unit_at` to distinguish which case applies.

use crate::color::{self, Rgb8};

/// A packed format-conversion failure: the on-disk byte does not name a
/// supported encoding. A *value* error, distinct from position/shape
/// errors; forwarded transparently through [`crate::Error::Format`]
/// (Display passthrough — the byte stays visible, no prose wrapper).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("unsupported bitmap format byte {0:#04x}")]
pub struct InvalidFormatByte(pub u8);

/// Indexed bitmap pixel formats. The explicit discriminants **are** the
/// on-disk `bpl`/`bpp` bytes (`1`, `2`, `4`, `8`); [`TryFrom<u8>`] and
/// [`From<BitmapFormat> for u8`] are the decode/encode pair over that
/// byte.
///
/// No byte outside `{1, 2, 4, 8}` has a *verified* palette-indexed
/// meaning — that is the claim, not an assertion that other bytes never
/// occur (opaque raw-blit surfaces carry other bytes; see the 24-bit
/// case). In particular 24-bit BGR blit surfaces (observed in the
/// built-in `default9slices` blob, indices 3..18) are *not* part of
/// this indexed family: they blit raw through `blitStretchDIB`, never
/// through a palette decode, and convert to [`InvalidFormatByte`] here
/// — no fake 24bpp variant is invented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BitmapFormat {
    /// 1 bpp: one pixel per bit, MSB first. Doubles as the glyph/mask
    /// ink-bit layout (palette-less; see [`BitmapData::mask_at`]).
    Bpp1 = 1,
    /// 2 bpp: four pixels per byte, MSB first.
    Bpp2 = 2,
    /// 4 bpp: two pixels per byte, high nibble first.
    Bpp4 = 4,
    /// 8 bpp: one palette index per byte.
    Bpp8 = 8,
}

impl BitmapFormat {
    /// Bits per pixel. Kept as an explicit match on the *semantics*
    /// (the values coincide with the discriminants; the round-trip test
    /// pins that).
    #[inline]
    pub const fn bits_per_pixel(self) -> usize {
        match self {
            BitmapFormat::Bpp1 => 1,
            BitmapFormat::Bpp2 => 2,
            BitmapFormat::Bpp4 => 4,
            BitmapFormat::Bpp8 => 8,
        }
    }

    /// Whether the format samples a palette (all four do; a *record* may
    /// still omit its palette — a shape error caught where the record is
    /// split).
    #[inline]
    pub const fn is_indexed(self) -> bool {
        true
    }
}

/// Conversion on the *encoded byte*, so unsupported codes stay a typed
/// failure rather than a fabricated format (no fake 24bpp variant, unlike
/// the S3.1 `PixelFormat::Bgr24`).
impl TryFrom<u8> for BitmapFormat {
    type Error = InvalidFormatByte;
    fn try_from(b: u8) -> Result<Self, InvalidFormatByte> {
        match b {
            1 => Ok(BitmapFormat::Bpp1),
            2 => Ok(BitmapFormat::Bpp2),
            4 => Ok(BitmapFormat::Bpp4),
            8 => Ok(BitmapFormat::Bpp8),
            other => Err(InvalidFormatByte(other)),
        }
    }
}

/// Re-encode to the on-disk byte. With the explicit `#[repr(u8)]`
/// discriminants this is just the discriminant; the round-trip test
/// pins `try_from(u8::from(f)) == Ok(f)` for all four formats.
impl From<BitmapFormat> for u8 {
    #[inline]
    fn from(f: BitmapFormat) -> u8 {
        f as u8
    }
}

/// Which row-stride family a record uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrideRule {
    /// 9-slice/E-bitmap family: stride rounded up to a whole 4-byte word:
    /// `round_up_4(ceil(w * bpp / 8))`.
    Aligned4,
    /// Glyph-pool family: `ceil(w * bpp / 8)` bytes, no alignment.
    Packed,
}

/// Row stride in bytes for `width` pixels under `rule`.
///
/// ```
/// use haxial_compat::bitmap::{BitmapFormat, StrideRule, stride_bytes};
/// // Aligned family pads each row to a 4-byte word...
/// assert_eq!(stride_bytes(21, BitmapFormat::Bpp1, StrideRule::Aligned4), 4);
/// // ...while the glyph pool does not.
/// assert_eq!(stride_bytes(21, BitmapFormat::Bpp1, StrideRule::Packed), 3);
/// ```
pub fn stride_bytes(width: u16, fmt: BitmapFormat, rule: StrideRule) -> usize {
    let packed = (width as usize * fmt.bits_per_pixel()).div_ceil(8);
    match rule {
        StrideRule::Packed => packed,
        StrideRule::Aligned4 => (packed + 3) & !3,
    }
}

/// Secondary (shadow / alpha) plane kind, encoded in record `flags` bits
/// 0..4. The *validation masks differ by record family*:
///
/// - C parts (oracle `cstat.py`, reader `0x42C544` lineage) validate
///   `flags & 0x0F`;
/// - `%IKN` sub-records validate `flags & 0x1F` (bit 4 is part of the
///   mode field there — `0x12` is corrupt even though `0x02` is valid).
///
/// Either way this is an **encoded mode**, not a set of independent
/// flag bits: the low bits select one of the modes above, the valid
/// range of that field differs per record family, and combinations
/// outside the mode table must be decode *errors*, not representable
/// unions. That is why this is an enum, not a flag set — `bitflags`
/// was considered and deliberately omitted (S3.1.1 decision, reviewed
/// and approved by the owner for the current representations): no
/// verified independent bit-flag field exists in any format, and the
/// flag *bytes* mix encoded mode fields with context-dependent single
/// bits. Bits 5/6/7 have **unidentified meanings** — they are *not*
/// verified to be independent flags; they stay raw on
/// [`BitmapHeader::flags`] and are never interpreted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecondaryPlane {
    /// No secondary plane.
    None,
    /// Mode 1: alpha-mask *marker*. Carries no bytes in any verified
    /// layout (C parts: only modes {2,4,8} reserve a plane; glyph masks
    /// are the *primary* plane). Kept as a distinct mode because it
    /// changes how the renderer draws (`bmpBlitAlpha` path).
    Mask1bpp,
    /// Mode 2: 2bpp plane.
    Bpp2,
    /// Mode 4: 4bpp plane.
    Bpp4,
    /// Mode 8: 8bpp plane.
    Bpp8,
}

impl SecondaryPlane {
    /// Decode with the C-part mask (`0x0F`): bit 4 ignored.
    pub const fn from_c_flags(flags: u8) -> Result<Self, InvalidFormatByte> {
        match flags & 0x0F {
            0 => Ok(SecondaryPlane::None),
            1 => Ok(SecondaryPlane::Mask1bpp),
            2 => Ok(SecondaryPlane::Bpp2),
            4 => Ok(SecondaryPlane::Bpp4),
            8 => Ok(SecondaryPlane::Bpp8),
            other => Err(InvalidFormatByte(other)),
        }
    }

    /// Decode with the `%IKN` mask (`0x1F`): bit 4 keeps the value
    /// significant, so `0x12` decodes to an error.
    pub const fn from_ikn_flags(flags: u8) -> Result<Self, InvalidFormatByte> {
        match flags & 0x1F {
            0 => Ok(SecondaryPlane::None),
            1 => Ok(SecondaryPlane::Mask1bpp),
            2 => Ok(SecondaryPlane::Bpp2),
            4 => Ok(SecondaryPlane::Bpp4),
            8 => Ok(SecondaryPlane::Bpp8),
            other => Err(InvalidFormatByte(other)),
        }
    }

    /// Plane payload size for a `w × h` record under `rule`, or `None`
    /// when the mode carries no bytes (`None`, `Mask1bpp`, and glyph
    /// masks — see the enum docs). Verified against 4101 corpus records +
    /// 142 built-in records (exact tiling); the plane is FULL HEIGHT
    /// (`stride × h`), matching `fnt_inspect.py` and the S3.1 runtime
    /// verification. Note the two Python oracles disagree for the C
    /// family (`cstat.py` counts one row); no real record has modes
    /// {2,4,8}, so the difference is unobservable — full height kept as
    /// the reader-faithful choice.
    #[inline]
    pub const fn plane_bytes(self, width: u16, height: u16, rule: StrideRule) -> Option<usize> {
        match self {
            SecondaryPlane::None | SecondaryPlane::Mask1bpp => None,
            SecondaryPlane::Bpp2 | SecondaryPlane::Bpp4 | SecondaryPlane::Bpp8 => {
                let bpp = match self {
                    SecondaryPlane::Bpp2 => 2,
                    SecondaryPlane::Bpp4 => 4,
                    _ => 8,
                };
                let packed = (width as usize * bpp).div_ceil(8);
                let stride = match rule {
                    StrideRule::Packed => packed,
                    StrideRule::Aligned4 => (packed + 3) & !3,
                };
                Some(stride * height as usize)
            }
        }
    }
}

/// The decoded 20-byte 9-slice record header (C parts; the shape glyph
/// and icon families borrow). **Raw fields stay raw** — unknown bit
/// meanings are *not* invented; semantic readers below cover only what
/// the research docs and oracles confirm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitmapHeader {
    /// Image width in pixels (BE u16 at +0x00).
    pub width: u16,
    /// Image height in pixels (BE u16 at +0x02).
    pub height: u16,
    /// Raw `flags` byte at +0x04. Not a flag *set*: the low nibble is
    /// the encoded secondary-plane mode (see [`SecondaryPlane`]), bit 4
    /// selects the 32-byte ext form in this family, bit 0 doubles as
    /// the transparency enable — and the meanings of bits 5/6/7 are
    /// *unidentified* (not verified to be independent bits). Read via
    /// the helpers below; nothing interprets the raw byte.
    pub flags: u8,
    /// The bpp byte at +0x05 decoded — `Err` for unsupported bytes keeps
    /// the raw byte representable for verbatim comparison instead of
    /// inventing a format; record builders reject the error.
    pub format: Result<BitmapFormat, InvalidFormatByte>,
    /// Raw palette *count minus one* byte at +0x06.
    pub palette_count_m1: u8,
    /// Transparency bytes: +0x07 (active when `flags & 1`) and, in the
    /// 32-byte form, +0x17. Kept raw; interpretation is family-specific.
    pub transparency_bytes: [u8; 2],
    /// Raw solid/fill word at +0x08..+0x0B. On-disk order is
    /// `[00][RR][GG][BB]` (BE); decode with [`color::from_be00rrggbb`].
    /// A renderer treats word 0 as "no solid color" — that is rendering
    /// semantics; the header keeps the raw word.
    pub solid_word: u32,
    /// `[+0x0C..+0x0F]` 9-slice caps {L,T,R,B}, raw.
    pub caps: [u8; 4],
    /// `[+0x10..+0x13]` packed BE u32: margins {L,T,R,B} in the C-part
    /// layout (other record families pack other things here — kept raw;
    /// see [`Self::margins`]).
    pub field2: u32,
}

impl BitmapHeader {
    /// Palette entry count (the byte stores count-minus-one).
    #[inline]
    pub const fn palette_count(&self) -> usize {
        self.palette_count_m1 as usize + 1
    }

    /// Secondary-plane mode decoded with the C-part mask (`0x0F`).
    #[inline]
    pub const fn secondary_mode(&self) -> Result<SecondaryPlane, InvalidFormatByte> {
        SecondaryPlane::from_c_flags(self.flags)
    }

    /// Whether the record uses the 32-byte form (12-byte ext block
    /// follows the header).
    #[inline]
    pub const fn has_ext(&self) -> bool {
        self.flags & 0x10 != 0
    }

    /// `flags` bit 0: transparency mode active — `transparency_bytes[0]`
    /// is then the transparent palette index.
    #[inline]
    pub const fn transparency_active(&self) -> bool {
        self.flags & 1 != 0
    }

    /// Decoded solid color (convenience over the raw [`Self::solid_word`]).
    #[inline]
    pub const fn solid_color(&self) -> Rgb8 {
        color::from_be00rrggbb(self.solid_word)
    }

    /// Caps as per-side sizes (the 9-slice geometry view).
    #[inline]
    pub const fn caps_sides(&self) -> haxial_core::NineSliceSides {
        haxial_core::NineSliceSides::from_ltrb(self.caps)
    }

    /// `field2` unpacked as C-part margins `{L,T,R,B}` (byte 3 = left,
    /// per `0x404534` reading). Other families interpret this word
    /// differently; this helper is explicitly the *C-part* view.
    #[inline]
    pub const fn margins(&self) -> haxial_core::NineSliceSides {
        haxial_core::NineSliceSides::from_ltrb([
            (self.field2 >> 24) as u8,
            (self.field2 >> 16) as u8,
            (self.field2 >> 8) as u8,
            self.field2 as u8,
        ])
    }
}

/// Parse a 20-byte 9-slice header from a record slice. Only the length
/// is validated; `format` keeps a bad byte as `Err(InvalidFormatByte)`
/// for verbatim comparison, and dimensions are checked where an image is
/// actually assembled (see [`BitmapData::new`]).
///
/// ```
/// use haxial_compat::bitmap::{parse_slice20_header, BitmapFormat};
/// let mut h = [0u8; 20];
/// h[..2].copy_from_slice(&8u16.to_be_bytes()); // width 8
/// h[4] = 0x11;                                  // ext form + transparency
/// h[5] = 2;                                     // bpp 2
/// h[7] = 1;                                     // transparent index
/// let hdr = parse_slice20_header(&h).unwrap();
/// assert_eq!(hdr.format.unwrap(), BitmapFormat::Bpp2);
/// assert!(hdr.has_ext() && hdr.transparency_active());
/// assert_eq!(hdr.transparency_bytes[0], 1);
/// ```
pub fn parse_slice20_header(b: &[u8]) -> Result<BitmapHeader, crate::Error> {
    if b.len() < 20 {
        return Err(crate::Error::BitmapShape("9-slice header < 20 bytes"));
    }
    Ok(BitmapHeader {
        width: u16::from_be_bytes([b[0], b[1]]),
        height: u16::from_be_bytes([b[2], b[3]]),
        flags: b[4],
        format: BitmapFormat::try_from(b[5]),
        palette_count_m1: b[6],
        transparency_bytes: [b[7], if b.len() >= 0x18 { b[0x17] } else { 0 }],
        solid_word: u32::from_be_bytes(b[8..12].try_into().unwrap()),
        caps: [b[12], b[13], b[14], b[15]],
        field2: u32::from_be_bytes(b[16..20].try_into().unwrap()),
    })
}

/// A decoded **main pixel plane**: dimensions, palette/pixel byte ranges,
/// stride, transparency. Fields are private — an assembled `BitmapData`
/// always satisfies `pixels.len() == stride × height` and a whole-number
/// palette, and no field can be mutated into violating it. Secondary
/// planes are *not* part of this type (they are separate storage; see
/// [`SecondaryPlane::plane_bytes`]).
///
/// Packed/semantic split: [`pixel_bytes`](Self::pixel_bytes) and
/// [`unit_at`](Self::unit_at) are raw storage; [`color_at`](Self::color_at)
/// and [`mask_at`](Self::mask_at) are semantic.
#[derive(Debug, Clone)]
pub struct BitmapData<'a> {
    width: u16,
    height: u16,
    format: BitmapFormat,
    rule: StrideRule,
    tiled: bool,
    transparent_index: Option<u8>,
    palette: Option<&'a [u8]>,
    pixels: &'a [u8],
    stride: usize,
}

impl<'a> BitmapData<'a> {
    /// Assemble from already-split byte ranges, validating exact
    /// consumption: `pixels.len()` must equal `stride × height`, and the
    /// palette (if any) must hold whole 4-byte entries.
    ///
    /// # Errors
    ///
    /// [`crate::Error::BitmapShape`] for zero dimensions, a pixel plane
    /// that does not exactly fill `stride × height`, a pixel total that
    /// overflows, or a malformed palette length.
    ///
    /// # Examples
    ///
    /// ```
    /// use haxial_compat::bitmap::{BitmapData, BitmapFormat, StrideRule};
    /// // 9x1 packed 1bpp mask, first 8 bits ink, ninth bit clear.
    /// let data = BitmapData::new(9, 1, BitmapFormat::Bpp1, StrideRule::Packed, None, &[0b1111_1111, 0b1000_0000]).unwrap();
    /// assert_eq!(data.mask_at(8, 0), Some(true));
    /// assert_eq!(data.mask_at(0, 1), None); // outside the image
    /// ```
    pub fn new(
        width: u16,
        height: u16,
        format: BitmapFormat,
        rule: StrideRule,
        palette: Option<&'a [u8]>,
        pixels: &'a [u8],
    ) -> Result<Self, crate::Error> {
        if width == 0 || height == 0 {
            return Err(crate::Error::BitmapShape("zero dimensions"));
        }
        let stride = stride_bytes(width, format, rule);
        let need = stride
            .checked_mul(height as usize)
            .ok_or(crate::Error::BitmapShape("pixel size overflows usize"))?;
        if pixels.len() != need {
            return Err(crate::Error::BitmapShape(
                "pixel plane does not fill stride*height",
            ));
        }
        if let Some(p) = palette
            && !p.len().is_multiple_of(4)
        {
            return Err(crate::Error::BitmapShape(
                "palette length not a multiple of 4",
            ));
        }
        Ok(Self {
            width,
            height,
            format,
            rule,
            tiled: false,
            transparent_index: None,
            palette,
            pixels,
            stride,
        })
    }

    /// Mark the record as tiled fill (flags bit 0 in the C path).
    #[inline]
    pub const fn with_tiled(mut self, tiled: bool) -> Self {
        self.tiled = tiled;
        self
    }

    /// Declare the transparent palette index (only meaningful when a
    /// palette exists; a declared index makes `color_at` return `None`
    /// for pixels using it).
    #[inline]
    pub const fn with_transparent_index(mut self, tidx: Option<u8>) -> Self {
        self.transparent_index = tidx;
        self
    }

    /// Image width in pixels (BE u16 at record +0x00).
    #[inline]
    pub const fn width(&self) -> u16 {
        self.width
    }

    /// Image height in pixels (BE u16 at record +0x02).
    #[inline]
    pub const fn height(&self) -> u16 {
        self.height
    }

    /// The decoded pixel format (byte at record +0x05).
    #[inline]
    pub const fn format(&self) -> BitmapFormat {
        self.format
    }

    /// The row-stride family this plane was assembled under.
    #[inline]
    pub const fn stride_rule(&self) -> StrideRule {
        self.rule
    }

    /// Row stride in bytes (`width × format × rule`, see
    /// [`stride_bytes`]).
    #[inline]
    pub const fn stride(&self) -> usize {
        self.stride
    }

    /// Whether the record is flagged as tiled fill (C-path flags bit 0).
    #[inline]
    pub const fn is_tiled(&self) -> bool {
        self.tiled
    }

    /// The declared transparent palette index, if any (see
    /// [`Self::with_transparent_index`]).
    #[inline]
    pub const fn transparent_index(&self) -> Option<u8> {
        self.transparent_index
    }

    /// Whether a palette range was attached (all four formats are
    /// indexed; a record may legitimately omit one only outside the
    /// assembled main-plane paths, e.g. glyph masks).
    #[inline]
    pub fn has_palette(&self) -> bool {
        self.palette.is_some()
    }

    /// **Raw storage access**: the main pixel-plane bytes, `stride ×
    /// height`, row-major, packed. Exists for verbatim comparison and
    /// row-wise blit paths; pixel semantics go through [`unit_at`] or the
    /// semantic decoders.
    ///
    /// [`unit_at`]: Self::unit_at
    #[inline]
    pub const fn pixel_bytes(&self) -> &'a [u8] {
        self.pixels
    }

    /// **Raw storage access**: the packed unit (palette index, or mask
    /// bits) at `(x, y)`, MSB-first within each stride row. `None` when
    /// out of bounds. Not a color — see [`Self::color_at`].
    #[inline]
    pub fn unit_at(&self, x: u16, y: u16) -> Option<u8> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let bpp = self.format.bits_per_pixel();
        let bit = x as usize * bpp;
        let byte_index = y as usize * self.stride + bit / 8;
        let b = *self.pixels.get(byte_index)?;
        let shift = 8 - bpp - (bit % 8);
        Some((b >> shift) & ((1u16 << bpp) - 1) as u8)
    }

    /// Raw palette entry `i` (4 bytes `[00][RR][GG][BB]`). `None` when
    /// there is no palette or the index is out of range. Checked
    /// (`i.checked_mul(4)` + range slice), so a corrupt index decoded
    /// from untrusted input cannot panic — the S3.1 version overflowed
    /// `i * 4 + 4` in debug builds.
    pub fn palette_color(&self, i: usize) -> Option<Rgb8> {
        let p = self.palette?;
        let off = i.checked_mul(4)?;
        let entry = p.get(off..off + 4)?;
        Some(color::from_be00rrggbb(u32::from_be_bytes(
            entry.try_into().unwrap(),
        )))
    }

    /// Semantic decode: the palette color at `(x, y)`.
    ///
    /// `None` means "draw nothing / no defined color": out of bounds, the
    /// transparent index, a palette-less bitmap (use [`Self::mask_at`]),
    /// or an index past the palette end. Use [`Self::unit_at`] to tell
    /// those apart.
    pub fn color_at(&self, x: u16, y: u16) -> Option<Rgb8> {
        let idx = self.unit_at(x, y)?;
        if self.transparent_index == Some(idx) {
            return None;
        }
        self.palette_color(idx as usize)
    }

    /// Semantic decode for **palette-less 1bpp masks** (glyph rasters):
    /// `Some(true)` where a bit is set (draw with the current text
    /// color), `Some(false)` where clear, `None` out of bounds or when
    /// the format is not a mask.
    #[inline]
    pub fn mask_at(&self, x: u16, y: u16) -> Option<bool> {
        if self.format != BitmapFormat::Bpp1 || self.has_palette() {
            return None;
        }
        Some(self.unit_at(x, y)? != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_try_from_roundtrip_and_rejects() {
        for (b, f) in [
            (1u8, BitmapFormat::Bpp1),
            (2, BitmapFormat::Bpp2),
            (4, BitmapFormat::Bpp4),
            (8, BitmapFormat::Bpp8),
        ] {
            let f2 = BitmapFormat::try_from(b).unwrap();
            assert_eq!(f2, f);
            assert_eq!(u8::from(f2), b);
            assert!(f2.is_indexed());
        }
        for b in [0u8, 3, 5, 6, 7, 16, 24, 0x80, 0xFF] {
            assert_eq!(BitmapFormat::try_from(b), Err(InvalidFormatByte(b)));
        }
    }

    #[test]
    fn discriminants_are_the_on_disk_bytes() {
        // The explicit #[repr(u8)] discriminants must stay pinned to the
        // on-disk bpl/bpp byte values (serialization contract, not an
        // accident of declaration order).
        assert_eq!(BitmapFormat::Bpp1 as u8, 1);
        assert_eq!(BitmapFormat::Bpp2 as u8, 2);
        assert_eq!(BitmapFormat::Bpp4 as u8, 4);
        assert_eq!(BitmapFormat::Bpp8 as u8, 8);
        for (b, f) in [
            (1u8, BitmapFormat::Bpp1),
            (2, BitmapFormat::Bpp2),
            (4, BitmapFormat::Bpp4),
            (8, BitmapFormat::Bpp8),
        ] {
            // encode == discriminant == bits_per_pixel, and decode
            // round-trips both ways.
            assert_eq!(f as u8, b);
            assert_eq!(u8::from(f), b);
            assert_eq!(BitmapFormat::try_from(u8::from(f)).unwrap(), f);
            assert_eq!(f.bits_per_pixel(), b as usize);
        }
    }

    #[test]
    fn format_error_passthrough_into_compat_error() {
        let e: crate::Error = BitmapFormat::try_from(24u8).unwrap_err().into();
        assert!(matches!(e, crate::Error::Format(InvalidFormatByte(24))));
        // Transparent pass-through: Display comes from the inner error,
        // byte included. `source()` is None because thiserror's
        // transparent forwarding asks the *inner* error for its source
        // (thiserror-impl `Error::source(transparent.as_dyn_error())`)
        // and InvalidFormatByte itself has none — the wrapper adds no
        // prose layer, which is the point.
        assert_eq!(format!("{e}"), "unsupported bitmap format byte 0x18");
        assert!(<crate::Error as std::error::Error>::source(&e).is_none());
    }

    #[test]
    fn stride_families_differ() {
        // The confusion this prevents is real: 21x1bpp differs per family.
        assert_eq!(stride_bytes(21, BitmapFormat::Bpp1, StrideRule::Packed), 3);
        assert_eq!(
            stride_bytes(21, BitmapFormat::Bpp1, StrideRule::Aligned4),
            4
        );
        // Oracle formulas (cstat/hap_inspect rowbytes; fnt_inspect packed)
        // checked digit-by-digit:
        assert_eq!(stride_bytes(9, BitmapFormat::Bpp1, StrideRule::Aligned4), 4);
        assert_eq!(
            stride_bytes(32, BitmapFormat::Bpp1, StrideRule::Aligned4),
            4
        );
        assert_eq!(
            stride_bytes(33, BitmapFormat::Bpp1, StrideRule::Aligned4),
            8
        );
        assert_eq!(stride_bytes(5, BitmapFormat::Bpp2, StrideRule::Aligned4), 4);
        // 32x2bpp: packed 8 bytes, already word-aligned. (The %MSI
        // formula `((w+15)&~15)>>2` yields 8 here too — see the parity
        // test below; the old hand-written "12" was simply wrong.)
        assert_eq!(
            stride_bytes(32, BitmapFormat::Bpp2, StrideRule::Aligned4),
            8
        );
        assert_eq!(stride_bytes(3, BitmapFormat::Bpp4, StrideRule::Aligned4), 4);
        assert_eq!(
            stride_bytes(17, BitmapFormat::Bpp8, StrideRule::Aligned4),
            20
        );
        // Packed family per fnt_inspect.py (glyph rows).
        assert_eq!(stride_bytes(3, BitmapFormat::Bpp1, StrideRule::Packed), 1);
        assert_eq!(stride_bytes(8, BitmapFormat::Bpp1, StrideRule::Packed), 1);
        assert_eq!(stride_bytes(9, BitmapFormat::Bpp1, StrideRule::Packed), 2);
        assert_eq!(stride_bytes(17, BitmapFormat::Bpp2, StrideRule::Packed), 5);
        assert_eq!(stride_bytes(4, BitmapFormat::Bpp4, StrideRule::Packed), 2);
        assert_eq!(stride_bytes(5, BitmapFormat::Bpp8, StrideRule::Packed), 5);
    }

    #[test]
    fn unified_rule_matches_legacy_per_format_formulas() {
        // The %MSI strides were specified per format in the legacy
        // reader: 2bpp `((w+15)&~15)>>2`, 8bpp `(w+3)&~3`, 1bpp
        // `((w+31)&~31)>>3`. They are *equal* to round4(ceil(w*bpp/8))
        // for every width, which is why one formula replaces three.
        for w in 1u16..=64 {
            assert_eq!(
                stride_bytes(w, BitmapFormat::Bpp1, StrideRule::Aligned4),
                ((w as usize + 31) & !31) >> 3,
                "1bpp w={w}"
            );
            assert_eq!(
                stride_bytes(w, BitmapFormat::Bpp2, StrideRule::Aligned4),
                ((w as usize + 15) & !15) >> 2,
                "2bpp w={w}"
            );
            assert_eq!(
                stride_bytes(w, BitmapFormat::Bpp8, StrideRule::Aligned4),
                (w as usize + 3) & !3,
                "8bpp w={w}"
            );
        }
    }

    #[test]
    fn secondary_plane_masks_and_sizes() {
        // C-family mask 0x0F: bit 4 ignored.
        assert_eq!(SecondaryPlane::from_c_flags(0x12), Ok(SecondaryPlane::Bpp2));
        // %IKN mask 0x1F: bit 4 keeps the value significant -> invalid
        // (0x10 and 0x12 are corrupt there, though 0x12 is a legal
        // "bit-4-ignored" C-part encoding of mode 2).
        assert!(SecondaryPlane::from_ikn_flags(0x12).is_err());
        assert!(SecondaryPlane::from_ikn_flags(0x10).is_err());
        assert_eq!(
            SecondaryPlane::from_ikn_flags(0x02),
            Ok(SecondaryPlane::Bpp2)
        );
        assert!(SecondaryPlane::from_c_flags(0x03).is_err());
        // Mode 1 carries no bytes; 2/4/8 are FULL HEIGHT (aligned).
        assert_eq!(
            SecondaryPlane::Mask1bpp.plane_bytes(10, 4, StrideRule::Aligned4),
            None
        );
        // 10px 4bpp = 5 packed bytes -> 8 aligned; x 4 rows = 32.
        assert_eq!(
            SecondaryPlane::Bpp4.plane_bytes(10, 4, StrideRule::Aligned4),
            Some(32)
        );
        assert_eq!(
            SecondaryPlane::Bpp4.plane_bytes(10, 4, StrideRule::Packed),
            Some(20)
        );
        assert_eq!(
            SecondaryPlane::None.plane_bytes(10, 4, StrideRule::Aligned4),
            None
        );
    }

    #[test]
    fn packed_vs_semantic_access() {
        // 4x2 4bpp aligned: stride 4 (2 unit bytes + 2 pad per row —
        // 4bpp packs TWO units per byte, high nibble = left pixel).
        let palette = vec![0x00, 0x11, 0x22, 0x33, 0x00, 0xAA, 0xBB, 0xCC];
        // row0 units 0,1,2,3 -> bytes 0x01 (u0=0 hi, u1=1 lo), 0x23;
        // row1 units 3,2,1,0 -> 0x32, 0x10. Pad bytes keep the stride at 4.
        let pixels = vec![0x01u8, 0x23, 0, 0, 0x32, 0x10, 0, 0];
        let img = BitmapData::new(
            4,
            2,
            BitmapFormat::Bpp4,
            StrideRule::Aligned4,
            Some(&palette),
            &pixels,
        )
        .unwrap();
        assert_eq!(img.stride(), 4);
        assert_eq!(img.unit_at(0, 0), Some(0));
        assert_eq!(img.unit_at(1, 0), Some(1));
        assert_eq!(img.unit_at(2, 0), Some(2));
        assert_eq!(img.unit_at(3, 0), Some(3));
        assert_eq!(img.unit_at(0, 1), Some(3));
        assert_eq!(img.unit_at(4, 0), None); // out of bounds (stride pads don't count)
        assert_eq!(img.color_at(0, 0), Some(Rgb8::rgb(0x11, 0x22, 0x33))); // entry 0
        assert_eq!(img.color_at(1, 0), Some(Rgb8::rgb(0xAA, 0xBB, 0xCC))); // entry 1
        // Index past the palette: no color, but the raw unit exists —
        // the two-level API distinguishes "no entry" from "no pixel".
        assert!(img.color_at(3, 0).is_none());
        assert_eq!(img.unit_at(3, 0), Some(3));
        // mask_at only for palette-less 1bpp.
        assert!(img.mask_at(0, 0).is_none());
        // Raw plane access is exact: stride*height bytes, pixel_bytes()
        // gives the storage back verbatim.
        assert_eq!(img.pixel_bytes(), &pixels[..]);
    }

    #[test]
    fn mask_semantics() {
        // 9x1 1bpp packed (stride 2): byte0 all ink, byte1 top bit ink.
        let pixels = vec![0xFFu8, 0x80];
        let img =
            BitmapData::new(9, 1, BitmapFormat::Bpp1, StrideRule::Packed, None, &pixels).unwrap();
        assert_eq!(img.mask_at(0, 0), Some(true));
        assert_eq!(img.mask_at(7, 0), Some(true));
        assert_eq!(img.mask_at(8, 0), Some(true));
        assert_eq!(img.mask_at(9, 0), None); // outside the image
        assert!(img.color_at(0, 0).is_none()); // no palette -> no color
    }

    #[test]
    fn transparent_index_resolves_none() {
        // Index 0 declared transparent -> "no color"; index 1 resolves.
        let palette = vec![0x00, 1, 2, 3, 0, 4, 5, 6];
        // 4x1 2bpp aligned (stride 4): units 0,1,0,0 in the first byte.
        let pixels = vec![0b00_01_00_00u8, 0, 0, 0];
        let img = BitmapData::new(
            4,
            1,
            BitmapFormat::Bpp2,
            StrideRule::Aligned4,
            Some(&palette),
            &pixels,
        )
        .unwrap()
        .with_transparent_index(Some(0));
        assert_eq!(img.color_at(0, 0), None); // transparent
        assert_eq!(img.unit_at(0, 0), Some(0));
        assert_eq!(img.color_at(1, 0), Some(Rgb8::rgb(4, 5, 6)));
    }

    #[test]
    fn exact_length_enforced() {
        // One byte short of stride*height -> shape error, never a silent
        // clip (the S3.1 exact-consumption invariant, kept).
        assert!(
            BitmapData::new(
                4,
                2,
                BitmapFormat::Bpp1,
                StrideRule::Packed,
                None,
                &[0u8; 1]
            )
            .is_err()
        );
        assert!(
            BitmapData::new(
                0,
                1,
                BitmapFormat::Bpp1,
                StrideRule::Packed,
                None,
                &[0u8; 1]
            )
            .is_err()
        );
        assert!(
            BitmapData::new(
                1,
                1,
                BitmapFormat::Bpp8,
                StrideRule::Packed,
                Some(&[0u8; 5]),
                &[0u8; 1]
            )
            .is_err()
        );
    }

    #[test]
    fn huge_palette_index_does_not_overflow() {
        // Regression: the S3.1 palette_color computed `i * 4 + 4` and
        // panicked (debug) / wrapped (release) for huge indices.
        let palette = vec![0u8; 8];
        let pixels = vec![0u8; 1];
        let img = BitmapData::new(
            1,
            1,
            BitmapFormat::Bpp8,
            StrideRule::Packed,
            Some(&palette),
            &pixels,
        )
        .unwrap();
        assert_eq!(img.palette_color(usize::MAX / 2), None);
        assert_eq!(img.palette_color(2), None);
        assert!(img.palette_color(0).is_some());
    }
}
