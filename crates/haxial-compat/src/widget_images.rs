//! E section: per-widget bitmap store.
//!
//! Two encodings, selected by header byte `0x7F` (1 or 2):
//!
//! - **v1 table**: `0xC00`-byte row table (192 rows × 16 bytes: two u32
//!   BE blob offsets + 8 reserved) followed by a blob pool. A blob is an
//!   8-byte header (W BE16, H BE16, flags, bpp, pal−1, tidx) + palette +
//!   aligned rows. Offsets are section-relative and must point at or past
//!   `0xC00`.
//! - **v2 direct**: `[u32 BE count][count × u32 BE offsets]` then
//!   `%IKN` records at those offsets (only in v2 containers). The count
//!   is clamped to the section capacity (legacy parity) and out-of-range
//!   offsets are skipped, exactly like the oracle tool; a *resolvable*
//!   offset with bad `%IKN` content is an error. In the built-in data the
//!   table abuts the first record exactly.

use crate::Result;
use crate::bitmap::{BitmapData, BitmapFormat, StrideRule, stride_bytes};
use crate::icons::Icon;

/// One decoded bitmap entry from a v1 E table.
#[derive(Debug, Clone)]
pub struct WidgetImage<'a> {
    /// Row index (0..192) of the table row that references it.
    pub row: usize,
    /// 0 = first (normal) slot, 1 = second (alternate) slot in the row.
    pub slot: usize,
    /// Offset of the blob within the section (for tiling checks).
    pub offset: usize,
    /// Assembled main plane (palette + packed pixels).
    pub data: BitmapData<'a>,
    /// Full record length (8-byte header + palette + rows).
    pub record_len: usize,
}

/// Decoded E section content.
#[derive(Debug, Clone)]
pub enum WidgetImageEncoding<'a> {
    /// v1 encoding: assembled from the fixed 192 × 16-byte slot table
    /// (see module docs); only populated slots become records.
    V1(Vec<WidgetImage<'a>>),
    /// v2 encoding (built-in containers): directory of `%IKN` records
    /// — same record format as the F section (see [`crate::icons`]).
    V2(Vec<Icon<'a>>),
}

/// Borrowed E section view.
#[derive(Debug, Clone)]
pub struct WidgetImages<'a> {
    /// Which encoding this section uses, selected by its encoding flag
    /// byte (1 → V1, 2 → V2; other values are a parse error).
    pub encoding: WidgetImageEncoding<'a>,
}

const E_V1_TABLE_LEN: usize = 192 * 16;

/// Decode one v1 E blob at `off`: 8-byte header + palette + aligned main
/// plane. Exact consumption is enforced by [`BitmapData::new`].
fn decode_widget_bitmap<'a>(data: &'a [u8], off: usize) -> Result<(BitmapData<'a>, usize)> {
    let h = data
        .get(off..off + 8)
        .ok_or(crate::Error::BlobOffsetInvalid {
            entry: 0,
            offset: off,
        })?;
    let width = u16::from_be_bytes([h[0], h[1]]);
    let height = u16::from_be_bytes([h[2], h[3]]);
    let flags = h[4];
    let format = BitmapFormat::try_from(h[5]).map_err(crate::Error::Format)?;
    let pal_len = (h[6] as usize + 1) * 4;
    let stride = stride_bytes(width, format, StrideRule::Aligned4);
    let rows = stride
        .checked_mul(height as usize)
        .ok_or(crate::Error::BitmapShape("E bitmap pixel size overflow"))?;
    let need = 8 + pal_len + rows;
    if off + need > data.len() {
        return Err(crate::Error::BlobOffsetInvalid {
            entry: 0,
            offset: off,
        });
    }
    let palette = &data[off + 8..off + 8 + pal_len];
    let pixels = &data[off + 8 + pal_len..off + need];
    let data = BitmapData::new(
        width,
        height,
        format,
        StrideRule::Aligned4,
        Some(palette),
        pixels,
    )?
    .with_transparent_index((flags & 1 != 0).then_some(h[7]));
    Ok((data, need))
}

impl<'a> WidgetImages<'a> {
    /// Interpret an E-section range under the encoding flag from header
    /// byte `0x7F`.
    ///
    /// # Errors
    ///
    /// [`crate::Error::SectionTooSmall`] for a section below its
    /// mandatory table, [`crate::Error::BlobOffsetInvalid`] for a table
    /// offset inside the table area or at a truncated blob,
    /// [`crate::Error::BadEncodingFlag`] for a flag outside `{1, 2}`.
    pub fn parse(section: &'a [u8], flag: u8) -> Result<Self> {
        let encoding = match flag {
            1 => {
                if section.len() < E_V1_TABLE_LEN {
                    return Err(crate::Error::SectionTooSmall {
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
                        let off =
                            u32::from_be_bytes(section[o..o + 4].try_into().unwrap()) as usize;
                        if off == 0 {
                            continue;
                        }
                        if off < E_V1_TABLE_LEN {
                            return Err(crate::Error::BlobOffsetInvalid {
                                entry: row * 2 + slot,
                                offset: off,
                            });
                        }
                        let (data, record_len) =
                            decode_widget_bitmap(section, off).map_err(|_| {
                                crate::Error::BlobOffsetInvalid {
                                    entry: row * 2 + slot,
                                    offset: off,
                                }
                            })?;
                        blobs.push(WidgetImage {
                            row,
                            slot,
                            offset: off,
                            data,
                            record_len,
                        });
                    }
                }
                WidgetImageEncoding::V1(blobs)
            }
            2 => {
                if section.len() < 4 {
                    return Err(crate::Error::SectionTooSmall {
                        section: "E",
                        len: section.len(),
                        min: 4,
                    });
                }
                let declared = u32::from_be_bytes(section[..4].try_into().unwrap()) as usize;
                // Legacy reader clamps the count to what the section
                // could hold; oversized counts with padding are legal.
                let count = declared.min(section.len() / 4 - 1);
                let mut records = Vec::new();
                for i in 0..count {
                    let off = u32::from_be_bytes(section[4 + i * 4..8 + i * 4].try_into().unwrap())
                        as usize;
                    if off == 0 || off >= section.len() {
                        // Oracle-tool parity: skip, do not fail.
                        continue;
                    }
                    records.push(Icon::parse(&section[off..])?);
                }
                WidgetImageEncoding::V2(records)
            }
            other => {
                return Err(crate::Error::BadEncodingFlag {
                    section: "E",
                    flag: other,
                });
            }
        };
        Ok(WidgetImages { encoding })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures;

    #[test]
    fn v1_table_roundtrip() {
        // Table with row 5 slot A -> blob at 0xC00.
        let mut sec = vec![0u8; 0xC00];
        sec[5 * 16..5 * 16 + 4].copy_from_slice(&0xC00u32.to_be_bytes());
        // Blob: 2x2 4bpp, 2 colors, flags 1, tidx 0: stride 4 bytes.
        // Palette BEFORE pixels (code-confirmed C/E family).
        let mut blob: Vec<u8> = vec![0, 2, 0, 2, 1, 4, 1, 0];
        blob.extend_from_slice(&[0x00, 0x11, 0x22, 0x33, 0x00, 0x44, 0x55, 0x66]);
        blob.extend_from_slice(&[0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
        sec.extend_from_slice(&blob);
        let e = WidgetImages::parse(&sec, 1).unwrap();
        let WidgetImageEncoding::V1(blobs) = &e.encoding else {
            panic!("wrong encoding")
        };
        assert_eq!(blobs.len(), 1);
        assert_eq!(blobs[0].row, 5);
        let img = &blobs[0].data;
        // MSB-first nibbles: (0,0) = high nibble of byte 0 = 1 -> color
        // 0x445566; (1,0) = nibble 0 = the transparent index -> no color.
        assert_eq!(img.transparent_index(), Some(0));
        assert_eq!(img.unit_at(0, 0), Some(1));
        assert_eq!(
            img.color_at(0, 0),
            Some(crate::color::Rgb8::rgb(0x44, 0x55, 0x66))
        );
        assert_eq!(img.unit_at(1, 0), Some(0));
        assert_eq!(img.color_at(1, 0), None);
        assert_eq!(img.color_at(1, 1), None);
    }

    #[test]
    fn v1_rejects_offsets_into_table_area_and_truncated_blobs() {
        let mut sec = vec![0u8; 0xC00 + 64];
        sec[..4].copy_from_slice(&0x10u32.to_be_bytes()); // offset inside table
        assert!(WidgetImages::parse(&sec, 1).is_err());
        let mut sec = vec![0u8; 0xC00 + 64];
        sec[..4].copy_from_slice(&0xC00u32.to_be_bytes()); // truncated blob
        assert!(WidgetImages::parse(&sec, 1).is_err());
        // Section smaller than the mandatory table.
        assert!(WidgetImages::parse(&[0u8; 0x100], 1).is_err());
    }

    #[test]
    fn v2_ikn_directory_and_clamp() {
        // Real-data shape (built-in E): table abuts the records; each
        // record is a full %IKN (N=0 path, subs with payload offsets).
        let recs = vec![
            fixtures::ikn_record(b"", &[(8, 8, 0, 4, 2)], 0),
            fixtures::ikn_record(b"", &[(16, 16, 0, 8, 4)], 0),
        ];
        let sec = fixtures::dir_section(&recs);
        let e = WidgetImages::parse(&sec, 2).unwrap();
        let WidgetImageEncoding::V2(rs) = &e.encoding else {
            panic!("wrong encoding")
        };
        assert_eq!(rs.len(), 2);
        assert_eq!(rs[1].images[0].pixels().len(), 16 * 16); // stride 16 * H 16

        // Inflated count with an all-zero table tail: clamped, zero
        // records, no error (legacy tolerance).
        let mut sec = 99u32.to_be_bytes().to_vec();
        sec.resize(40, 0);
        let e = WidgetImages::parse(&sec, 2).unwrap();
        let WidgetImageEncoding::V2(rs) = &e.encoding else {
            panic!("wrong encoding")
        };
        assert!(rs.is_empty());

        // Bad encoding flag.
        assert!(WidgetImages::parse(&sec, 3).is_err());
    }
}
