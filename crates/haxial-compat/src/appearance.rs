//! C section: the appearance part directory + 9-slice part blob pool.
//!
//! Layout (CONFIRMED, 38/38 corpus files + built-in):
//!
//! ```text
//! +0x000  0x40   per-appearance preamble (defaults/palette — opaque here)
//! +0x040  2048   512 x u32 BE part offsets, relative to section start.
//!                0 = empty slot. Slots 464..511 reserved (E section only).
//! +0x840  ...    part blob pool: records addressed by the directory.
//! ```
//!
//! A part record = 20-byte base header (+12 if `flags & 0x10` ext) +
//! palette (`(pal+1)*4`) + main pixel rows (4-byte-aligned stride) +
//! optional full-height secondary plane (flags low-5 mode 2/4/8 —
//! present in the legacy reader, present in **zero** observed records;
//! decoded identically to the `%IKN` rule to keep one unverified path, not
//! two). bpp 24 is rejected: never observed, no verified semantics (the
//! oracle tool's 24bpp size formula is a precedence bug).
//!
//! Records are addressed only via directory offsets; a blob that fails to
//! decode makes the *file* invalid (strict), matching the legacy loader which
//! rejects the whole document on a bad part.

use haxial_core::image::bitmap9::{parse_blob20_header, stride_bytes, BlobHeaderFields};
use haxial_core::{BitmapImage, NineSliceSides, PixelFormat, StrideRule};

use crate::{Error, Result};

/// The 12-byte extended block present when `flags & 0x10`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtBlock {
    /// Gradient/pattern mode byte (raw; consumer semantics land in S3.3).
    pub mode: u8,
    /// Gradient stop A (`BGR` on disk).
    pub grad_a: haxial_core::Rgba8,
    /// Gradient stop B (`BGR` on disk).
    pub grad_b: haxial_core::Rgba8,
    /// Content insets {L,T,R,B} (from ext bytes 8..12).
    pub insets: NineSliceSides,
}

/// A fully decoded C-section part blob.
#[derive(Debug, Clone)]
pub struct PartBlob<'a> {
    pub header: BlobHeaderFields,
    pub ext: Option<ExtBlock>,
    pub image: BitmapImage<'a>,
    /// Total record length in bytes (base/ext + palette + pixels + secondary).
    pub record_len: usize,
}

/// Borrowed view of a C section.
#[derive(Debug, Clone)]
pub struct CSection<'a> {
    data: &'a [u8],
}

/// Number of directory slots (432 C + 80 reserved + 32 E-shared).
pub const DIR_SLOTS: usize = 512;
/// Directory starts here; pool starts here too (dir = 0x840 bytes).
pub const DIR_OFFSET: usize = 0x40;
pub const POOL_OFFSET: usize = 0x840;

impl<'a> CSection<'a> {
    pub fn parse(section: &'a [u8]) -> Result<Self> {
        if section.len() <= POOL_OFFSET {
            // A C section must at least contain the directory; a file whose
            // C section is exactly the directory is technically shape-valid
            // but has zero parts — treat <= 0x840 as too small (0x840 is
            // dir-inclusive: directory occupies 0x40..0x840).
            return Err(Error::SectionTooSmall {
                section: "C",
                len: section.len(),
                min: POOL_OFFSET,
            });
        }
        Ok(Self { data: section })
    }

    #[inline]
    pub fn data(&self) -> &'a [u8] {
        self.data
    }

    /// Raw directory offset entry for `slot` (relative to section start).
    pub fn slot_offset(&self, slot: usize) -> u32 {
        assert!(slot < DIR_SLOTS, "slot index out of directory");
        let o = DIR_OFFSET + slot * 4;
        u32::from_be_bytes([
            self.data[o],
            self.data[o + 1],
            self.data[o + 2],
            self.data[o + 3],
        ])
    }

    /// Iterate `(slot, offset)` for populated slots.
    pub fn populated_slots(&self) -> impl Iterator<Item = (usize, u32)> + '_ {
        (0..DIR_SLOTS).filter_map(move |i| {
            let off = self.slot_offset(i);
            (off != 0).then_some((i, off))
        })
    }

    /// Parse the part blob referenced by `slot`.
    ///
    /// The blob is decoded from `offset` *within the section*; the record
    /// must fit entirely. Offsets pointing into the directory area or past
    /// the end are `Err` (files must not be trusted).
    pub fn part(&self, slot: usize) -> Result<Option<PartBlob<'a>>> {
        let off = self.slot_offset(slot) as usize;
        if off == 0 {
            return Ok(None);
        }
        if off < POOL_OFFSET || off >= self.data.len() {
            return Err(Error::BlobOffsetInvalid {
                entry: slot,
                offset: off,
            });
        }
        let rest = &self.data[off..];
        let header = parse_blob20_header(rest)?;
        let hdr_len = if header.has_ext() { 32 } else { 20 };
        if rest.len() < hdr_len {
            return Err(Error::BlobOffsetInvalid {
                entry: slot,
                offset: off,
            });
        }
        let ext = if header.has_ext() {
            let e = &rest[20..32];
            Some(ExtBlock {
                mode: e[0],
                // On-disk gradient stops are BGR triples.
                grad_a: haxial_core::Rgba8::rgb(e[2], e[1], e[0]),
                grad_b: haxial_core::Rgba8::rgb(e[5], e[4], e[3]),
                insets: NineSliceSides::from_ltrb([e[8], e[9], e[10], e[11]]),
            })
        } else {
            None
        };
        // bpp 24 has no verified semantics and zero observations: reject.
        if header.format == PixelFormat::Bgr24 {
            return Err(Error::BlobOffsetInvalid {
                entry: slot,
                offset: off,
            });
        }
        let pal_len = header.palette_count * 4;
        let main_len = stride_bytes(header.width, header.format, StrideRule::Bitmap9Aligned)
            * header.height as usize;
        if !matches!(header.secondary_mode(), 0 | 1 | 2 | 4 | 8) {
            return Err(Error::BlobOffsetInvalid {
                entry: slot,
                offset: off,
            });
        }
        let sec_len = match header.secondary_mode() {
            2 => stride_bytes(header.width, PixelFormat::Bpp2, StrideRule::Bitmap9Aligned),
            4 => stride_bytes(header.width, PixelFormat::Bpp4, StrideRule::Bitmap9Aligned),
            8 => stride_bytes(header.width, PixelFormat::Bpp8, StrideRule::Bitmap9Aligned),
            _ => 0,
        } * header.height as usize;
        let need = hdr_len + pal_len + main_len + sec_len;
        if rest.len() < need {
            return Err(Error::BlobOffsetInvalid {
                entry: slot,
                offset: off,
            });
        }
        let palette = (pal_len > 0).then_some(&rest[hdr_len..hdr_len + pal_len]);
        let pixels = &rest[hdr_len + pal_len..hdr_len + pal_len + main_len];
        let image = BitmapImage::new(
            header.width,
            header.height,
            header.format,
            StrideRule::Bitmap9Aligned,
            palette,
            pixels,
        )?
        .with_tiled(header.flags & 1 != 0)
        .with_transparent_index(header.transparent_index);
        Ok(Some(PartBlob {
            header,
            ext,
            image,
            record_len: need,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a synthetic section: directory + two blobs at known offsets.
    #[test]
    fn directory_roundtrip_and_pool() {
        let mut sec = vec![0u8; POOL_OFFSET];
        // Blob 1 at 0x900: 4x4 8bpp, 2 colors, caps all 1.
        let mut blob = vec![0x00, 0x04, 0x00, 0x04, 0x01, 0x08, 0x01, 0x00];
        blob.extend_from_slice(&[0; 4]); // clear color
        blob.extend_from_slice(&[1, 1, 1, 1, 0, 0, 0, 0]); // caps/margins
        blob.extend_from_slice(&[0u8; 8]); // palette 2 entries
        blob.extend_from_slice(&[0u8; 16]); // stride 4 * 4 rows
        sec.resize(0x900, 0);
        sec.extend_from_slice(&blob);
        let len1 = blob.len(); // 20 + 8 + 16 = 44
        sec[DIR_OFFSET + 7 * 4..][..4].copy_from_slice(&0x900u32.to_be_bytes());
        // Blob 2 (ext block, 4bpp) right after blob 1: 4x2, 1 color + ext.
        let off2 = 0x900 + len1;
        let mut b2 = vec![0x00, 0x04, 0x00, 0x02, 0x11, 0x04, 0x00, 0x00];
        b2.extend_from_slice(&[0; 12]);
        b2.extend_from_slice(&[0u8; 12]); // ext block
        b2.extend_from_slice(&[0u8; 4]); // palette 1 entry
        b2.extend_from_slice(&[0u8; 8]); // 2 rows of 4-byte stride
        sec.extend_from_slice(&b2);
        sec[DIR_OFFSET + 511 * 4..][..4].copy_from_slice(&(off2 as u32).to_be_bytes());

        let c = CSection::parse(&sec).unwrap();
        let slots: Vec<_> = c.populated_slots().collect();
        assert_eq!(slots, vec![(7, 0x900), (511, off2 as u32)]);

        let p7 = c.part(7).unwrap().unwrap();
        assert_eq!((p7.image.width, p7.image.height), (4, 4));
        assert_eq!(p7.record_len, 44);
        let p511 = c.part(511).unwrap().unwrap();
        assert!(p511.ext.is_some());
        assert_eq!(p511.record_len, 32 + 4 + 8);
        assert!(c.part(0).unwrap().is_none());

        // Blob whose declared body runs past section end -> error.
        let mut bad = sec.clone();
        bad.truncate(0x900 + 20);
        assert!(CSection::parse(&bad).unwrap().part(7).is_err());
    }

    #[test]
    fn rejects_offsets_pointing_into_directory() {
        let mut sec = vec![0u8; POOL_OFFSET + 64];
        sec[DIR_OFFSET..DIR_OFFSET + 4].copy_from_slice(&0x20u32.to_be_bytes()); // into dir area
        let c = CSection::parse(&sec).unwrap();
        assert!(c.part(0).is_err());
    }
}
