//! Bitmap9 body: header fields, stride formulas, palette order, pixel
//! decode. See parent module docs for the two stride families.

use super::{nine_slice::NineSliceSides, Rgba8};
use crate::Error;
/// Supported Bitmap9 pixel formats. The discriminants match the on-disk
/// `bpl`/`bpp` byte. Custom formats (on-disk `0`, `3`, `5..8`, `>=0x80`)
/// do not occur in any verified corpus data and are rejected as
/// `UnsupportedPixelFormat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    Bpp1,
    Bpp2,
    Bpp4,
    Bpp8,
    /// 24-bit BGR, no palette. Not present in any verified part or
    /// record; compat decoders reject bpp 24 (kept for 32-bit blit
    /// surfaces / hypothetical use only).
    Bgr24,
}

impl PixelFormat {
    pub const fn from_bpl(b: u8) -> Option<Self> {
        match b {
            1 => Some(PixelFormat::Bpp1),
            2 => Some(PixelFormat::Bpp2),
            4 => Some(PixelFormat::Bpp4),
            8 => Some(PixelFormat::Bpp8),
            24 => Some(PixelFormat::Bgr24),
            _ => None,
        }
    }

    #[inline]
    pub const fn bits_per_pixel(self) -> usize {
        match self {
            PixelFormat::Bpp1 => 1,
            PixelFormat::Bpp2 => 2,
            PixelFormat::Bpp4 => 4,
            PixelFormat::Bpp8 => 8,
            PixelFormat::Bgr24 => 24,
        }
    }
}

/// Which row-stride family a decoded image uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrideRule {
    /// 9-slice/E-bitmap family: stride rounded up to a whole 4-byte word.
    /// Verified against 4243 blobs (corpus + built-in), zero errors.
    Bitmap9Aligned,
    /// Glyph-pool family: `(w * bpp + 7) / 8` bytes, no alignment padding.
    Packed,
}

/// Row stride in bytes for `width` pixels.
pub fn stride_bytes(width: u16, fmt: PixelFormat, rule: StrideRule) -> usize {
    let w = width as usize;
    match rule {
        StrideRule::Packed => (w * fmt.bits_per_pixel()).div_ceil(8),
        StrideRule::Bitmap9Aligned => match fmt {
            PixelFormat::Bpp1 => ((w + 31) & !31) >> 3,
            PixelFormat::Bpp2 => ((w + 15) & !15) >> 2,
            PixelFormat::Bpp4 => ((w + 7) & !7) >> 1,
            PixelFormat::Bpp8 => (w + 3) & !3,
            PixelFormat::Bgr24 => (w * 3 + 3) & !3,
        },
    }
}

/// Decode result for one pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pixel {
    /// `(x, y)` outside the image.
    OutOfBounds,
    /// Draw nothing: transparent index, or unset bit in a palette-less
    /// bitmap.
    Transparent,
    /// Indexed format with a palette: the palette color.
    Color(Rgba8),
    /// Palette-less bitmap (glyph raster) with the bit *set*: draw using the
    /// current text/fill color.
    Ink,
}

/// A decoded bitmap body: dimensions + pixel/palette byte ranges + stride.
///
/// Lifetime `'a` borrows the containing blob; no copies.
#[derive(Debug, Clone)]
pub struct BitmapImage<'a> {
    pub width: u16,
    pub height: u16,
    pub format: PixelFormat,
    /// Layout `flags` bit 0 (`tiled` / "tiled fill" in the C path).
    pub tiled: bool,
    /// Transparent palette index, if the layout declares one active.
    pub transparent_index: Option<u8>,
    palette: Option<&'a [u8]>,
    pixels: &'a [u8],
    stride: usize,
}

impl<'a> BitmapImage<'a> {
    /// Assemble from already-split parts, validating sizes.
    ///
    /// `pixels.len()` must be exactly `stride * height` (strict mode; the
    /// exact-consumption invariant verified on the whole corpus).
    pub fn new(
        width: u16,
        height: u16,
        format: PixelFormat,
        rule: StrideRule,
        palette: Option<&'a [u8]>,
        pixels: &'a [u8],
    ) -> Result<Self, Error> {
        if width == 0 || height == 0 {
            return Err(Error::OutOfBounds {
                region: "bitmap dimensions",
                offset: 0,
            });
        }
        let stride = stride_bytes(width, format, rule);
        let need = stride
            .checked_mul(height as usize)
            .ok_or(Error::OutOfBounds {
                region: "bitmap size overflow",
                offset: 0,
            })?;
        if pixels.len() != need {
            return Err(Error::OutOfBounds {
                region: "bitmap pixel length",
                offset: pixels.len(),
            });
        }
        if let Some(p) = palette {
            if !p.len().is_multiple_of(4) {
                return Err(Error::OutOfBounds {
                    region: "bitmap palette length",
                    offset: p.len(),
                });
            }
        }
        Ok(Self {
            width,
            height,
            format,
            tiled: false,
            transparent_index: None,
            palette,
            pixels,
            stride,
        })
    }

    pub fn with_tiled(mut self, tiled: bool) -> Self {
        self.tiled = tiled;
        self
    }

    pub fn with_transparent_index(mut self, tidx: Option<u8>) -> Self {
        self.transparent_index = tidx;
        self
    }

    #[inline]
    pub fn has_palette(&self) -> bool {
        self.palette.is_some()
    }

    /// Raw pixel-plane bytes (`stride * height`, row-major).
    pub fn pixels(&self) -> &'a [u8] {
        self.pixels
    }

    /// Raw palette entry `i` decoded from `[00][RR][GG][BB]`.
    pub fn palette_color(&self, i: usize) -> Option<Rgba8> {
        let p = self.palette?;
        if i * 4 + 4 > p.len() {
            return None;
        }
        let v = u32::from_be_bytes([p[i * 4], p[i * 4 + 1], p[i * 4 + 2], p[i * 4 + 3]]);
        Some(Rgba8::from_be00rrggbb(v))
    }

    /// Palette index at `(x, y)` for indexed formats (`None` if out of
    /// bounds or non-indexed). Bits are MSB-first within each stride row.
    pub fn pixel_index(&self, x: u16, y: u16) -> Option<u8> {
        if x >= self.width || y >= self.height {
            return None;
        }
        match self.format {
            PixelFormat::Bgr24 => None,
            PixelFormat::Bpp1 | PixelFormat::Bpp2 | PixelFormat::Bpp4 | PixelFormat::Bpp8 => {
                let bpp = self.format.bits_per_pixel();
                let bit = x as usize * bpp;
                let byte_index = y as usize * self.stride + bit / 8;
                let b = *self.pixels.get(byte_index)?;
                let shift = 8 - bpp - (bit % 8);
                Some((b >> shift) & ((1u16 << bpp) - 1) as u8)
            }
        }
    }

    /// Raw 3-byte BGR at `(x, y)` for [`PixelFormat::Bgr24`].
    pub fn pixel_bgr(&self, x: u16, y: u16) -> Option<Rgba8> {
        if self.format != PixelFormat::Bgr24 || x >= self.width || y >= self.height {
            return None;
        }
        let off = y as usize * self.stride + x as usize * 3;
        let b = *self.pixels.get(off)?;
        let g = *self.pixels.get(off + 1)?;
        let r = *self.pixels.get(off + 2)?;
        Some(Rgba8::rgb(r, g, b))
    }

    /// Full pixel decode honoring palette and transparency.
    pub fn pixel(&self, x: u16, y: u16) -> Pixel {
        if x >= self.width || y >= self.height {
            return Pixel::OutOfBounds;
        }
        match self.format {
            PixelFormat::Bgr24 => match self.pixel_bgr(x, y) {
                Some(c) => Pixel::Color(c),
                None => Pixel::OutOfBounds,
            },
            _ => {
                let Some(idx) = self.pixel_index(x, y) else {
                    return Pixel::OutOfBounds;
                };
                if self.transparent_index == Some(idx) {
                    return Pixel::Transparent;
                }
                match self.palette {
                    Some(_) => match self.palette_color(idx as usize) {
                        Some(c) => Pixel::Color(c),
                        // Index past palette: treat as transparent (draw
                        // nothing) rather than fabricating a color.
                        None => Pixel::Transparent,
                    },
                    // Palette-less bitmap: 1bpp; set bit = ink. (Multi-bpp
                    // palette-less layouts do not occur in verified data.)
                    None => {
                        if idx != 0 {
                            Pixel::Ink
                        } else {
                            Pixel::Transparent
                        }
                    }
                }
            }
        }
    }
}

/// The decoded 20-byte (or 32-byte with ext) 9-slice/C-blob *semantic* view:
/// header fields that sit beside the pixel body. Built from the same bytes;
/// lives here because the layout is shared by C parts, E bitmaps, and
/// glyph images.
#[derive(Debug, Clone)]
pub struct BlobHeaderFields {
    pub width: u16,
    pub height: u16,
    pub flags: u8,
    pub format: PixelFormat,
    /// Palette entry count (already `+1`-decoded).
    pub palette_count: usize,
    pub transparent_index: Option<u8>,
    /// `[+0x08]` clear/solid colour (`[00RRGGBB]`), used when no image.
    pub clear_color: Option<Rgba8>,
    /// `[+0x0C..+0x0F]` 9-slice caps {L,T,R,B}.
    pub caps: NineSliceSides,
    /// `[+0x10..+0x13]` margins {L,T,R,B} (packed BE u32).
    pub margins: NineSliceSides,
}

/// Parse the 20-byte base header of a 9-slice/C-blob record.
///
/// Returns the fields plus `has_ext` (flag bit `0x10`) so the caller can
/// advance 20 or 32 bytes. `b[0x07]` is the transparent index when
/// `flags & 1`.
pub fn parse_blob20_header(h: &[u8]) -> Result<BlobHeaderFields, Error> {
    if h.len() < 20 {
        return Err(Error::Eof {
            at: 0,
            need: 20,
            have: h.len(),
        });
    }
    let flags = h[4];
    let format = PixelFormat::from_bpl(h[5]).ok_or(Error::UnsupportedPixelFormat(h[5]))?;
    let palette_count = h[6] as usize + 1;
    let tidx = if flags & 1 != 0 { Some(h[7]) } else { None };
    let clear = u32::from_be_bytes([h[8], h[9], h[10], h[11]]);
    Ok(BlobHeaderFields {
        width: u16::from_be_bytes([h[0], h[1]]),
        height: u16::from_be_bytes([h[2], h[3]]),
        flags,
        format,
        palette_count,
        transparent_index: tidx,
        clear_color: if clear != 0 {
            Some(Rgba8::from_be00rrggbb(clear))
        } else {
            None
        },
        caps: NineSliceSides::from_ltrb([h[12], h[13], h[14], h[15]]),
        margins: NineSliceSides::from_ltrb([h[16], h[17], h[18], h[19]]),
    })
}

impl BlobHeaderFields {
    /// Flag bit `0x10`: 12-byte extended block follows the 20-byte base.
    pub fn has_ext(&self) -> bool {
        self.flags & 0x10 != 0
    }

    /// Secondary-plane mode for the **C-section/E-bitmap** family = low
    /// nibble of flags: 0/1 = none; 2/4/8 = full plane follows. (The
    /// `%IKN` family validates 5 bits — oracle parity. Only {0x00, 0x01}
    /// occur in the 4243-blob corpus, so the wider set is reader
    /// fidelity, not observed data.)
    pub fn secondary_mode(&self) -> u8 {
        self.flags & 0x0F
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stride_formatters_match_oracle() {
        // Reference: tools/research/cstat.py rowbytes() — the formula
        // validated against 4243 blobs with zero size mismatches.
        let rb = |w: usize, bpp: usize| -> usize {
            match bpp {
                1 => ((w + 31) & !31) >> 3,
                2 => ((w + 15) & !15) >> 2,
                4 => ((w + 7) & !7) >> 1,
                8 => (w + 3) & !3,
                _ => unreachable!(),
            }
        };
        for w in [1u16, 7, 8, 9, 11, 16, 17, 31, 32, 33, 64, 100, 255, 1000] {
            for (fmt, bpp) in [
                (PixelFormat::Bpp1, 1),
                (PixelFormat::Bpp2, 2),
                (PixelFormat::Bpp4, 4),
                (PixelFormat::Bpp8, 8),
            ] {
                assert_eq!(
                    stride_bytes(w, fmt, StrideRule::Bitmap9Aligned),
                    rb(w as usize, bpp),
                    "w={w} bpp={bpp}"
                );
            }
        }
        // Glyph family: packed, e.g. 7px 1bpp = 1 byte; 9px = 2 bytes.
        assert_eq!(stride_bytes(7, PixelFormat::Bpp1, StrideRule::Packed), 1);
        assert_eq!(stride_bytes(9, PixelFormat::Bpp1, StrideRule::Packed), 2);
        assert_eq!(
            stride_bytes(11, PixelFormat::Bpp1, StrideRule::Bitmap9Aligned),
            4
        );
        // 24bpp: 4-byte aligned triplets.
        assert_eq!(
            stride_bytes(10, PixelFormat::Bgr24, StrideRule::Bitmap9Aligned),
            32
        );
        assert_eq!(stride_bytes(10, PixelFormat::Bgr24, StrideRule::Packed), 30);
    }

    #[test]
    fn fourbpp_decode_and_palette_order() {
        // 2x2 image, 4bpp: stride = align8px -> 8px wide = 4 bytes/row.
        // Row bytes: [0x12, 0, 0, 0] then [0x34, 0, 0, 0].
        // Pixels row0: idx1, idx2; row1: idx3, idx4.
        let palette: &[u8] = &[
            0x00, 0x11, 0x22, 0x33, // 0
            0x00, 0xAA, 0x00, 0x00, // 1 -> r=AA? layout is [00][RR][GG][BB]
            0x00, 0x00, 0xBB, 0x00, // 2
            0x00, 0x00, 0x00, 0xCC, // 3
            0x00, 0xDE, 0xAD, 0xEF, // 4
        ];
        let pixels: &[u8] = &[0x12, 0, 0, 0, 0x34, 0, 0, 0];
        let img = BitmapImage::new(
            2,
            2,
            PixelFormat::Bpp4,
            StrideRule::Bitmap9Aligned,
            Some(palette),
            pixels,
        )
        .unwrap();
        assert_eq!(img.pixel_index(0, 0), Some(1));
        assert_eq!(img.pixel_index(1, 0), Some(2));
        assert_eq!(img.pixel_index(0, 1), Some(3));
        assert_eq!(img.pixel_index(1, 1), Some(4));
        assert_eq!(img.pixel(1, 1), Pixel::Color(Rgba8::rgb(0xDE, 0xAD, 0xEF)));
        assert_eq!(img.pixel(2, 0), Pixel::OutOfBounds);
    }

    #[test]
    fn transparency_and_ink() {
        // 1bpp, no palette: bit set = Ink, unset = Transparent.
        let pixels: &[u8] = &[0b1000_0000, 0, 0, 0];
        let img = BitmapImage::new(
            2,
            1,
            PixelFormat::Bpp1,
            StrideRule::Bitmap9Aligned,
            None,
            pixels,
        )
        .unwrap();
        assert_eq!(img.pixel(0, 0), Pixel::Ink);
        assert_eq!(img.pixel(1, 0), Pixel::Transparent);

        // 8bpp with transparent index 0xFF: index 0 draws, 0xFF skips.
        let pal: &[u8] = &[0x00, 0x80, 0x80, 0x80, 0x00, 0xFF, 0x00, 0x00];
        let px: &[u8] = &[0x00, 0xFF, 0x01, 0x00]; // stride 4
        let img = BitmapImage::new(
            3,
            1,
            PixelFormat::Bpp8,
            StrideRule::Bitmap9Aligned,
            Some(pal),
            px,
        )
        .unwrap()
        .with_transparent_index(Some(0xFF));
        assert_eq!(img.pixel(0, 0), Pixel::Color(Rgba8::rgb(0x80, 0x80, 0x80)));
        assert_eq!(img.pixel(1, 0), Pixel::Transparent);
        assert_eq!(img.pixel(2, 0), Pixel::Color(Rgba8::rgb(0xFF, 0x00, 0x00)));
    }

    #[test]
    fn bgr24_decode() {
        // 2x1 image: stride 8 bytes: [B0 G0 R0 B1 G1 R1 pad].
        let px: &[u8] = &[0xAA, 0xBB, 0xCC, 0x11, 0x22, 0x33, 0, 0];
        let img = BitmapImage::new(
            2,
            1,
            PixelFormat::Bgr24,
            StrideRule::Bitmap9Aligned,
            None,
            px,
        )
        .unwrap();
        assert_eq!(img.pixel(0, 0), Pixel::Color(Rgba8::rgb(0xCC, 0xBB, 0xAA)));
        assert_eq!(img.pixel(1, 0), Pixel::Color(Rgba8::rgb(0x33, 0x22, 0x11)));
    }

    #[test]
    fn malformed_bodies_rejected() {
        // Pixel length shorter than stride*h -> error, never panic.
        assert!(BitmapImage::new(
            40,
            40,
            PixelFormat::Bpp1,
            StrideRule::Bitmap9Aligned,
            None,
            &[0u8; 4]
        )
        .is_err());
        // Zero dimension -> error.
        assert!(BitmapImage::new(0, 4, PixelFormat::Bpp1, StrideRule::Packed, None, &[]).is_err());
        // Odd palette length -> error.
        assert!(BitmapImage::new(
            4,
            1,
            PixelFormat::Bpp1,
            StrideRule::Bitmap9Aligned,
            Some(&[0u8; 6]),
            &[0u8; 4]
        )
        .is_err());
    }

    #[test]
    fn header_parse() {
        // A synthetic C-blob header: 16x16, plain tiled, 8bpp, 4 colors,
        // tidx active = 0, clear = 0x00102030, caps {1,2,3,4}, margins all 2.
        let h: &[u8] = &[
            0x00, 0x10, 0x00, 0x10, 0x01, 0x08, 0x03, 0x00, 0x00, 0x10, 0x20, 0x30, 1, 2, 3, 4, 2,
            2, 2, 2,
        ];
        let f = parse_blob20_header(h).unwrap();
        assert_eq!((f.width, f.height), (16, 16));
        assert_eq!(f.format, PixelFormat::Bpp8);
        assert_eq!(f.palette_count, 4);
        assert_eq!(f.transparent_index, Some(0));
        assert_eq!(f.clear_color, Some(Rgba8::rgb(0x10, 0x20, 0x30)));
        assert!(!f.has_ext());
    }
}
