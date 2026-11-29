//! `%MSI` system-icon records (G section).
//!
//! Layout (CONFIRMED: doc 04 §10.1 + built-in blob, 19/19 records):
//!
//! ```text
//! +0x00  4   magic "%MSI"
//! +0x04  2   u16 BE version (must be 1)
//! +0x06  1   W   (must be > Wmin)
//! +0x07  1   H   (must be > Hmin)
//! +0x08  4   reserved (zero in all observed data)
//! +0x0C  1   Wmin
//! +0x0D  1   Hmin
//! +0x0E  1   format: 2 = 2bpp, 8 = 8bpp, 0x20 = 32bpp ARGB
//! +0x0F  1   palette count - 1 (2/8bpp require >= 2 colors; unused for 32bpp)
//! +0x10  (pal+1)*4  palette (2/8bpp), then pixels: rowbytes*H
//! ```
//!
//! Strides: 2bpp `((W+15)&~15)>>2`, 8bpp `(W+3)&~3`, 32bpp `W*4`.

use haxial_core::{PixelFormat, StrideRule};

use crate::{Error, Result};

/// `%MSI` pixel format byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MsiFormat {
    /// 2 bits per pixel, palette indexed.
    Bpp2,
    /// 8 bits per pixel, palette indexed.
    Bpp8,
    /// 32-bit per pixel, raw (no palette).
    Argb32,
}

/// A parsed `%MSI` record (borrowed from the containing file).
#[derive(Debug, Clone)]
pub struct MsiRecord<'a> {
    pub width: u8,
    pub height: u8,
    pub min_width: u8,
    pub min_height: u8,
    pub format: MsiFormat,
    pub palette: Option<&'a [u8]>,
    pub pixels: &'a [u8],
}

impl<'a> MsiRecord<'a> {
    /// Total record length (header + palette + pixels) if `data` is a valid
    /// record — does not require `data` to be exactly one record.
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        if data.len() < 16 {
            return Err(Error::MsiShape("shorter than 16 bytes"));
        }
        if &data[0..4] != b"%MSI" {
            return Err(Error::BadMagic {
                field: "%MSI",
                found: data[0..4].try_into().unwrap(),
            });
        }
        let ver = u16::from_be_bytes([data[4], data[5]]);
        if ver != 1 {
            return Err(Error::MsiShape("version != 1"));
        }
        let (w, h) = (data[6] as usize, data[7] as usize);
        let (wmin, hmin) = (data[12] as usize, data[13] as usize);
        // Legacy constraint: dimensions must *strictly* exceed the minimums.
        if w <= wmin || h <= hmin {
            return Err(Error::MsiShape("W/H not above minimum"));
        }
        let (format, stride) = match data[14] {
            2 => {
                let s = ((w + 15) & !15) >> 2;
                (MsiFormat::Bpp2, s)
            }
            8 => {
                let s = (w + 3) & !3;
                (MsiFormat::Bpp8, s)
            }
            0x20 => (MsiFormat::Argb32, w * 4),
            other => {
                return Err(Error::Core(haxial_core::Error::UnsupportedPixelFormat(
                    other,
                )));
            }
        };
        let pal_len = match format {
            MsiFormat::Argb32 => 0,
            _ => {
                let pal = data[15] as usize + 1;
                if pal < 2 {
                    return Err(Error::MsiShape("palette < 2 colors"));
                }
                pal * 4
            }
        };
        let need = 16 + pal_len + stride * h;
        if data.len() < need {
            return Err(Error::MsiShape("record truncated"));
        }
        let palette = (pal_len > 0).then_some(&data[16..16 + pal_len]);
        let pixels = &data[16 + pal_len..16 + pal_len + stride * h];
        Ok(MsiRecord {
            width: data[6],
            height: data[7],
            min_width: data[12],
            min_height: data[13],
            format,
            palette,
            pixels,
        })
    }

    /// Pixel format for renderer use, or `None` for 32bpp ARGB (not part
    /// of the indexed Bitmap9 family — the renderer must blit it raw, not
    /// decode it through a palette path).
    pub fn pixel_format(&self) -> Option<PixelFormat> {
        match self.format {
            MsiFormat::Bpp2 => Some(PixelFormat::Bpp2),
            MsiFormat::Bpp8 => Some(PixelFormat::Bpp8),
            MsiFormat::Argb32 => None,
        }
    }

    /// Stride rule used by this record's rows (always 4-byte aligned).
    pub fn stride_rule(&self) -> StrideRule {
        StrideRule::Bitmap9Aligned
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::msi_record as msi;

    #[test]
    fn parses_all_observed_shapes() {
        // Shapes mirror the 19 built-in G records (2bpp) + synthetic 8/32bpp.
        assert!(MsiRecord::parse(&msi(12, 16, 2, 3)).is_ok());
        assert!(MsiRecord::parse(&msi(19, 19, 2, 1)).is_ok());
        assert!(MsiRecord::parse(&msi(16, 16, 8, 255)).is_ok());
        assert!(MsiRecord::parse(&msi(16, 16, 0x20, 0)).is_ok());
    }

    #[test]
    fn rejects_bad_shapes() {
        // Dimension not strictly above minimum.
        let mut v = msi(16, 16, 2, 3);
        v[12] = 16; // Wmin == W -> must error
        assert!(MsiRecord::parse(&v).is_err());
        // Unknown format byte.
        let mut v = msi(12, 16, 2, 3);
        v[14] = 3; // 3bpp does not exist
        assert!(MsiRecord::parse(&v).is_err());
    }

    #[test]
    fn rejects_truncation_and_bad_magic() {
        let v = msi(12, 16, 2, 3);
        assert!(MsiRecord::parse(&v[..v.len() - 1]).is_err());
        let mut bad = v.clone();
        bad[0] = b'X';
        assert!(MsiRecord::parse(&bad).is_err());
        // Truncated header.
        assert!(MsiRecord::parse(&v[..8]).is_err());
    }
}
