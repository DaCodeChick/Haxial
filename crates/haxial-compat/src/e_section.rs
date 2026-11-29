//! E section: per-widget appearance bitmap store.
//!
//! Two encodings, selected by header byte `0x7F` (1 or 2):
//!
//! - **v1 table**: `0xC00`-byte row table (192 rows x 16 bytes: two u32 BE
//!   blob offsets + 8 reserved) followed by a blob pool. Blob = 8-byte
//!   header (W,H,flags,bpp,pal-1,tidx) + palette + aligned rows. Offsets
//!   are section-relative and must point at or past `0xC00`.
//! - **v2 direct**: `[u32 BE count][count x u32 BE offsets]` then `%IKN`
//!   records at those offsets (only in v2 containers). The count is
//!   clamped to the section capacity (legacy parity) and out-of-range
//!   offsets are skipped, exactly like the oracle tool; a *resolvable*
//!   offset with bad `%IKN` content is an error. Built-in data: the table
//!   (4 + n*4 bytes) abuts the first record exactly.

use haxial_core::image::bitmap9::stride_bytes;
use haxial_core::{BitmapImage, PixelFormat, StrideRule};

use crate::ink::IknRecord;
use crate::{Error, Result};

/// One decoded bitmap entry from a v1 E table.
#[derive(Debug, Clone)]
pub struct Ev1Blob<'a> {
    /// Row index (0..192) of the table row that references it.
    pub row: usize,
    /// 0 = first (normal) slot, 1 = second (alternate) slot in the row.
    pub slot: usize,
    /// Offset of the blob within the section (for tiling checks).
    pub offset: usize,
    pub image: BitmapImage<'a>,
    /// Full record length (8-byte header + palette + rows).
    pub record_len: usize,
}

/// Decoded E section content.
#[derive(Debug, Clone)]
pub enum EEncoding<'a> {
    V1(Vec<Ev1Blob<'a>>),
    V2(Vec<IknRecord<'a>>),
}

/// Borrowed E section view.
#[derive(Debug, Clone)]
pub struct ESection<'a> {
    pub encoding: EEncoding<'a>,
}

const E_V1_TABLE_LEN: usize = 192 * 16;

fn decode_e_bitmap<'a>(data: &'a [u8], off: usize) -> Result<(BitmapImage<'a>, usize)> {
    if off + 8 > data.len() {
        return Err(Error::BlobOffsetInvalid {
            entry: 0,
            offset: off,
        });
    }
    let h = &data[off..off + 8];
    let w = u16::from_be_bytes([h[0], h[1]]);
    let hgt = u16::from_be_bytes([h[2], h[3]]);
    let flags = h[4];
    let format = PixelFormat::from_bpl(h[5]).ok_or(Error::Core(
        haxial_core::Error::UnsupportedPixelFormat(h[5]),
    ))?;
    let pal_len = (h[6] as usize + 1) * 4;
    if w == 0 || hgt == 0 {
        return Err(Error::IknShape("zero-size E bitmap"));
    }
    let main_len = stride_bytes(w, format, StrideRule::Bitmap9Aligned) * hgt as usize;
    let need = 8 + pal_len + main_len;
    if off + need > data.len() {
        return Err(Error::BlobOffsetInvalid {
            entry: 0,
            offset: off,
        });
    }
    let palette = &data[off + 8..off + 8 + pal_len];
    let pixels = &data[off + 8 + pal_len..off + need];
    let img = BitmapImage::new(
        w,
        hgt,
        format,
        StrideRule::Bitmap9Aligned,
        Some(palette),
        pixels,
    )?
    .with_tiled(flags & 1 != 0)
    .with_transparent_index((flags & 1 != 0).then_some(h[7]));
    Ok((img, need))
}

impl<'a> ESection<'a> {
    /// `flag`: header byte 0x7F (1 = v1 table, 2 = v2 `%IKN`).
    pub fn parse(section: &'a [u8], flag: u8) -> Result<Self> {
        match flag {
            1 => {
                if section.len() < E_V1_TABLE_LEN {
                    return Err(Error::SectionTooSmall {
                        section: "E",
                        len: section.len(),
                        min: E_V1_TABLE_LEN,
                    });
                }
                let mut blobs = Vec::new();
                for row in 0..192usize {
                    let row_off = row * 16;
                    for slot in 0..2usize {
                        let o = row_off + slot * 4;
                        let off = u32::from_be_bytes([
                            section[o],
                            section[o + 1],
                            section[o + 2],
                            section[o + 3],
                        ]) as usize;
                        if off == 0 {
                            continue;
                        }
                        if off < E_V1_TABLE_LEN {
                            return Err(Error::BlobOffsetInvalid {
                                entry: row * 2 + slot,
                                offset: off,
                            });
                        }
                        let (image, record_len) = decode_e_bitmap(section, off).map_err(|_| {
                            Error::BlobOffsetInvalid {
                                entry: row * 2 + slot,
                                offset: off,
                            }
                        })?;
                        blobs.push(Ev1Blob {
                            row,
                            slot,
                            offset: off,
                            image,
                            record_len,
                        });
                    }
                }
                Ok(ESection {
                    encoding: EEncoding::V1(blobs),
                })
            }
            2 => {
                if section.len() < 4 {
                    return Err(Error::SectionTooSmall {
                        section: "E",
                        len: section.len(),
                        min: 4,
                    });
                }
                let declared = u32::from_be_bytes(section[..4].try_into().unwrap()) as usize;
                // Legacy reader clamps the count to what the section holds.
                let count = declared.min(section.len() / 4 - 1);
                let mut records = Vec::new();
                for i in 0..count {
                    let off = u32::from_be_bytes(section[4 + i * 4..8 + i * 4].try_into().unwrap())
                        as usize;
                    if off == 0 || off >= section.len() {
                        // Oracle-tool parity: skip, do not fail.
                        continue;
                    }
                    records.push(IknRecord::parse(&section[off..])?);
                }
                Ok(ESection {
                    encoding: EEncoding::V2(records),
                })
            }
            other => Err(Error::BadEncodingFlag {
                section: "E",
                flag: other,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v1_table_roundtrip() {
        // Table with row 5 slot A -> blob at 0xC00.
        let mut sec = vec![0u8; 0xC00];
        sec[5 * 16..5 * 16 + 4].copy_from_slice(&0xC00u32.to_be_bytes());
        // Blob: 2x2 4bpp, 2 colors, flags 1 tidx 0: stride = 4 bytes.
        // Palette BEFORE pixels (code-confirmed C/E family).
        let mut blob: Vec<u8> = vec![0, 2, 0, 2, 1, 4, 1, 0];
        blob.extend_from_slice(&[0x00, 0x11, 0x22, 0x33, 0x00, 0x44, 0x55, 0x66]);
        blob.extend_from_slice(&[0x10, 0, 0, 0, 0x00, 0, 0, 0]);
        sec.extend_from_slice(&blob);
        let e = ESection::parse(&sec, 1).unwrap();
        let EEncoding::V1(blobs) = &e.encoding else {
            panic!("wrong encoding")
        };
        assert_eq!(blobs.len(), 1);
        assert_eq!(blobs[0].row, 5);
        // MSB-first nibble: (0,0) = high nibble = palette entry 1.
        assert_eq!(
            blobs[0].image.pixel(0, 0),
            haxial_core::Pixel::Color(haxial_core::Rgba8::rgb(0x44, 0x55, 0x66))
        );
        // (1,0) = nibble 2 -> past the 2-entry palette; (1,1) nibble 0 is
        // the active transparent index. Both draw nothing.
        assert_eq!(blobs[0].image.pixel(1, 0), haxial_core::Pixel::Transparent);
        assert_eq!(blobs[0].image.pixel(1, 1), haxial_core::Pixel::Transparent);
    }

    #[test]
    fn v1_rejects_offsets_into_table_area_and_truncated_blobs() {
        let mut sec = vec![0u8; 0xC00 + 64];
        sec[..4].copy_from_slice(&0x10u32.to_be_bytes()); // offset inside table
        assert!(ESection::parse(&sec, 1).is_err());
        let mut sec = vec![0u8; 0xC00 + 64];
        sec[..4].copy_from_slice(&0xC00u32.to_be_bytes()); // truncated blob
        assert!(ESection::parse(&sec, 1).is_err());
        // Section smaller than the mandatory table.
        assert!(ESection::parse(&[0u8; 0x100], 1).is_err());
    }

    #[test]
    fn v2_ikn_directory_and_clamp() {
        use crate::testutil;
        // Real-data shape (built-in E): table abuts the records; each
        // record is a full %IKN (N=0 path, subs with payload offsets).
        let recs = vec![
            testutil::ikn_record(b"", &[(8, 8, 0, 4, 2)], 0),
            testutil::ikn_record(b"", &[(16, 16, 0, 8, 4)], 0),
        ];
        let sec = testutil::dir_section(&recs);
        let e = ESection::parse(&sec, 2).unwrap();
        let EEncoding::V2(rs) = &e.encoding else {
            panic!("wrong encoding")
        };
        assert_eq!(rs.len(), 2);
        assert_eq!(rs[1].subs[0].pixels.len(), 16 * 16); // stride 16 * H 16

        // Inflated count with an all-zero table tail: clamped, zero
        // records, no error (legacy tolerance).
        let mut sec = 99u32.to_be_bytes().to_vec();
        sec.resize(40, 0);
        let e = ESection::parse(&sec, 2).unwrap();
        let EEncoding::V2(rs) = &e.encoding else {
            panic!("wrong encoding")
        };
        assert!(rs.is_empty());

        // Bad encoding flag.
        assert!(ESection::parse(&sec, 3).is_err());
    }
}
