//! `%MSI` system-icon (cursor) records (G section).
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
//! +0x10  (pal+1)*4  palette (2/8bpp), then pixels: stride * H
//! ```
//!
//! Row strides — 2bpp `((W+15)&~15)>>2`, 8bpp `(W+3)&~3`, 32bpp `W*4` —
//! coincide exactly with [`StrideRule::Aligned4`] for the two indexed
//! formats, so [`SystemIcon::bitmap_data`] reuses that rule. 32bpp ARGB
//! has *no* indexed representation: it blits raw (no palette decode),
//! which is why its pixel access stays a raw byte slice.

use crate::Result;
use crate::bitmap::{BitmapData, BitmapFormat, StrideRule};

/// `%MSI` pixel format byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemIconFormat {
    /// 2 bits per pixel, palette indexed.
    Bpp2,
    /// 8 bits per pixel, palette indexed.
    Bpp8,
    /// 32 bits per pixel, raw (no palette). Kept raw on purpose: it is
    /// not part of the indexed decode family, and pretending otherwise
    /// (an `Argb32` "pixel format") would let renderers feed it to
    /// palette paths.
    Argb32,
}

/// A parsed `%MSI` record (borrowed from the containing file).
///
/// Fields stay **public** as a raw, transparent view of the decoded
/// record: unlike `IconImage`, no method here depends on cross-field
/// invariants being unmutatable — [`Self::bitmap_data`] re-checks them
/// and answers `None` on inconsistency, so post-parse mutation of the
/// public fields can only degrade lookups, never panic.
#[derive(Debug, Clone)]
pub struct SystemIcon<'a> {
    /// Width in pixels (record +0x06; 1..=255 by parse validation).
    pub width: u8,
    /// Height in pixels (record +0x07).
    pub height: u8,
    /// Minimum width accepted by the legacy reader (+0x0C): real W/H
    /// must *strictly* exceed the minimums.
    pub min_width: u8,
    /// Minimum height (+0x0D).
    pub min_height: u8,
    /// Decoded format byte (+0x0E); also fixes the row stride.
    pub format: SystemIconFormat,
    /// Palette range (`(count−1 bytes + 1) × 4`), `None` for ARGB32.
    pub palette: Option<&'a [u8]>,
    /// Raw pixel plane (stride × height; `stride = W*4` for ARGB32).
    pub pixels: &'a [u8],
}

impl<'a> SystemIcon<'a> {
    /// Parse one `%MSI` record from `data` (only a prefix is required —
    /// the record need not end at the slice end).
    ///
    /// # Errors
    ///
    /// [`crate::Error::SystemIconShape`] for bad magic/version/dimensions
    /// /format byte/palette count/truncation.
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        if data.len() < 16 {
            return Err(crate::Error::SystemIconShape("shorter than 16 bytes"));
        }
        if &data[0..4] != b"%MSI" {
            return Err(crate::Error::BadMagic {
                field: "%MSI",
                found: data[0..4].try_into().unwrap(),
            });
        }
        let ver = u16::from_be_bytes([data[4], data[5]]);
        if ver != 1 {
            return Err(crate::Error::SystemIconShape("version != 1"));
        }
        let (w, h) = (data[6] as usize, data[7] as usize);
        let (wmin, hmin) = (data[12] as usize, data[13] as usize);
        // Legacy constraint: dimensions must *strictly* exceed the minimums.
        if w <= wmin || h <= hmin {
            return Err(crate::Error::SystemIconShape("W/H not above minimum"));
        }
        let (format, stride) = match data[14] {
            2 => (SystemIconFormat::Bpp2, ((w + 15) & !15) >> 2),
            8 => (SystemIconFormat::Bpp8, (w + 3) & !3),
            0x20 => (SystemIconFormat::Argb32, w * 4),
            _ => {
                return Err(crate::Error::SystemIconShape("unknown format byte"));
            }
        };
        let pal_len = match format {
            SystemIconFormat::Argb32 => 0,
            _ => {
                let pal = data[15] as usize + 1;
                if pal < 2 {
                    return Err(crate::Error::SystemIconShape("palette < 2 colors"));
                }
                pal * 4
            }
        };
        let need = 16 + pal_len + stride * h;
        if data.len() < need {
            return Err(crate::Error::SystemIconShape("record truncated"));
        }
        let palette = (pal_len > 0).then_some(&data[16..16 + pal_len]);
        let pixels = &data[16 + pal_len..16 + pal_len + stride * h];
        Ok(SystemIcon {
            width: data[6],
            height: data[7],
            min_width: data[12],
            min_height: data[13],
            format,
            palette,
            pixels,
        })
    }

    /// Indexed format for renderer use; `None` for 32bpp ARGB (blit raw,
    /// never through a palette path).
    pub fn bitmap_format(&self) -> Option<BitmapFormat> {
        match self.format {
            SystemIconFormat::Bpp2 => Some(BitmapFormat::Bpp2),
            SystemIconFormat::Bpp8 => Some(BitmapFormat::Bpp8),
            SystemIconFormat::Argb32 => None,
        }
    }

    /// Assembled main plane for the indexed formats; `None` for ARGB32
    /// (use [`Self::pixels`] raw — no indexed view exists by design).
    ///
    /// Also `None` if the stored ranges do not match the declared
    /// format/geometry — impossible straight out of [`Self::parse`],
    /// but the fields are public, so a caller who mutates them after
    /// parse gets a failed lookup, never a panic.
    pub fn bitmap_data(&self) -> Option<BitmapData<'a>> {
        let format = self.bitmap_format()?;
        BitmapData::new(
            self.width as u16,
            self.height as u16,
            format,
            StrideRule::Aligned4,
            self.palette,
            self.pixels,
        )
        .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::msi_record as msi;

    #[test]
    fn parses_all_observed_shapes() {
        // Shapes mirror the 19 built-in G records (2bpp, always >= 2
        // colors — the legacy reader rejects 1-color indexed cursors)
        // plus synthetic 8bpp/32bpp shapes.
        for (w, h, f, p) in [
            (12u8, 16u8, 2u8, 3usize),
            (19, 19, 2, 2),
            (16, 16, 8, 255),
            (16, 16, 0x20, 0),
        ] {
            let rec = msi(w, h, f, p);
            let icon =
                SystemIcon::parse(&rec).unwrap_or_else(|_| panic!("{w}x{h} fmt {f:#x} pal {p}"));
            // Raw strides match the Aligned4 rule for indexed formats.
            if let Some(data) = icon.bitmap_data() {
                assert_eq!(
                    data.pixel_bytes().len(),
                    data.stride() * data.height() as usize
                );
            }
        }
    }

    #[test]
    fn argb32_has_no_indexed_view() {
        let rec = msi(16, 16, 0x20, 0);
        let icon = SystemIcon::parse(&rec).unwrap();
        assert_eq!(icon.bitmap_format(), None);
        assert!(icon.bitmap_data().is_none());
        assert!(icon.palette.is_none());
        assert_eq!(icon.pixels.len(), 16 * 4 * 16); // raw W*4 stride
    }

    #[test]
    fn rejects_bad_shapes() {
        // Dimension not strictly above minimum.
        let mut v = msi(16, 16, 2, 3);
        v[12] = 16; // Wmin == W -> must error
        assert!(SystemIcon::parse(&v).is_err());
        // Unknown format byte.
        let mut v = msi(12, 16, 2, 3);
        v[14] = 3; // 3bpp does not exist
        assert!(SystemIcon::parse(&v).is_err());
    }

    #[test]
    fn rejects_truncation_and_bad_magic() {
        let v = msi(12, 16, 2, 3);
        assert!(SystemIcon::parse(&v[..v.len() - 1]).is_err());
        let mut bad = v.clone();
        bad[0] = b'X';
        assert!(SystemIcon::parse(&bad).is_err());
        // Truncated header.
        assert!(SystemIcon::parse(&v[..8]).is_err());
    }
}
