//! The `.hap` container: header, region layout, metadata block, color
//! table, image sections.
//!
//! Header (0x88 bytes, big-endian):
//!
//! ```text
//! +0x00  4  "%HAP"
//! +0x04  2  u16 version (1 or 2)
//! +0x06  2  reserved
//! +0x08  4  u32 field (opaque, kept verbatim)
//! +0x0C  1  option nibbles (editor display setting; parsed, not used)
//! +0x2C  4  u32 metadata-block offset (must be 0x88)
//! +0x30  4  u32 metadata-block size
//! +0x34  4  C section offset   +0x38 size
//! +0x3C  4  D section offset   +0x40 size
//! +0x44  4  E section offset   +0x48 size
//! +0x4C  4  F section offset   +0x50 size
//! +0x54  4  G section offset   +0x58 size
//! +0x7C  6  section flags: [C, D-valid, D-enc, E-enc, F-valid, G-valid]
//! ```
//!
//! **Region invariant (CONFIRMED on 111/111 corpus files + the built-in
//! v2 object):** regions lie contiguously from 0x88 in
//! metadata → C → D → E → F → G order (zero-size sections are absent),
//! and the last region ends exactly at EOF. The parser enforces this:
//! stray bytes or gaps are an error, not a silent ignore.
//!
//! *Zero-size* sections commonly carry stale, arbitrary offset values
//! (82 of the 111 corpus files carry at least one; re-measured
//! 2026-11-29 — an earlier "11 files" note did not reproduce) — legal,
//! ignored, exactly like the legacy reader. Only sections with non-zero
//! size participate in tiling.
//!
//! Flags: byte 0x7C (C) and 0x7D (D) must be 1 when those sections are
//! present; 0x7E selects the D encoding (1 = v1 204-word permutation
//! table, 2 = v2 54-word direct); 0x7F selects the E encoding; 0x80/0x81
//! gate F/G presence. F/G use the `%IKN`/`%MSI` record readers.

use crate::appearance::AppearanceParts;
use crate::icons::Icon;
use crate::system_icons::SystemIcon;
use crate::widget_images::WidgetImages;
use crate::{Error, Result};

/// Container version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HapVersion {
    /// Version 1 — every external corpus file (111/111).
    V1,
    /// Version 2 — observed only in the built-in EXE object so far.
    V2,
}

/// D-section color-word encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorTableEncoding {
    /// v1: 204 LE u32 color words (runtime permutation applied later).
    V1Table,
    /// v2: 54 LE u32 color words direct, plus an opaque extended color
    /// dictionary (verified consumed by the region check, not
    /// interpreted).
    V2Direct,
}

/// Parsed D section (color word table).
#[derive(Debug, Clone)]
pub struct ColorTable<'a> {
    /// Chosen by container version (v1 → `V1Table`, v2 → `V2Direct`).
    pub encoding: ColorTableEncoding,
    /// LE u32 words, decoded from the file's stored order. Values are raw
    /// `0x00BBGGRR` GDI color words; decode with
    /// [`crate::color::from_le00bbggrr`].
    pub words: Vec<u32>,
    /// v2 only: bytes past the 54-word table (opaque dictionary payload).
    pub extra: Option<&'a [u8]>,
}

/// The metadata block (legacy name: "Block A"): appearance metadata plus
/// up to four display-resource string regions.
#[derive(Debug, Clone)]
pub struct AppearanceMetadata<'a> {
    /// The fixed-shape metadata prefix (0x34 bytes, kept raw).
    pub prefix: &'a [u8],
    /// The four declared resource regions (font/text/pict/... slots);
    /// may be empty. Sizes are as declared — content is not re-parsed.
    pub resources: [&'a [u8]; 4],
}

/// A fully parsed `.hap` file. All data is borrowed from the input.
#[derive(Debug, Clone)]
pub struct HapFile<'a> {
    /// Container version (`1` for the corpus, `2` for the built-in
    /// object).
    pub version: HapVersion,
    /// Editor option nibbles at +0x0C (low nibble = dark-mode flag in
    /// the tool's usage; stored raw).
    pub option_value: u8,
    /// Opaque u32 at +0x08 (kept verbatim; no verified semantics).
    pub field_08: u32,
    /// The metadata block (legacy "Block A"), kept raw-by-region.
    pub metadata: AppearanceMetadata<'a>,
    /// C section: appearance part directory + blob pool.
    pub parts: Option<AppearanceParts<'a>>,
    /// D section: color table.
    pub colors: Option<ColorTable<'a>>,
    /// E section: per-widget image store (v1 table or v2 `%IKN`).
    pub widget_images: Option<WidgetImages<'a>>,
    /// F section `%IKN` records (v2 containers only in all observed
    /// data).
    pub icons: Vec<Icon<'a>>,
    /// G section `%MSI` system-icon records (v2 containers only in all
    /// observed data).
    pub system_icons: Vec<SystemIcon<'a>>,
}

/// Read the four metadata-block resource sizes (one byte each at
/// A+0x22..0x26) and slice the resource area starting at A+0x34.
fn parse_metadata(a: &[u8]) -> Result<AppearanceMetadata<'_>> {
    if a.len() < 0x34 {
        return Err(Error::SectionTooSmall {
            section: "A",
            len: a.len(),
            min: 0x34,
        });
    }
    // Resources are length-prefixed *bytes*: each size is a single byte
    // (oracle: hap_inspect.block_a). Trailing slack in the block is
    // legal (the writer pads), so only overruns are errors.
    let mut off = 0x34usize;
    let mut resources: [&[u8]; 4] = [&[], &[], &[], &[]];
    for i in 0..4 {
        let size = a[0x22 + i] as usize;
        let end = off + size;
        if end > a.len() {
            return Err(Error::SectionTooSmall {
                section: "A",
                len: a.len(),
                min: 0x34,
            });
        }
        resources[i] = &a[off..end];
        off = end;
    }
    Ok(AppearanceMetadata {
        prefix: &a[..0x34],
        resources,
    })
}

fn parse_colors(d: &[u8], flag: u8) -> Result<ColorTable<'_>> {
    let (enc, fixed_words, split) = match flag {
        1 => (ColorTableEncoding::V1Table, 204, d.len()),
        2 => {
            if d.len() < 54 * 4 {
                return Err(Error::SectionTooSmall {
                    section: "D",
                    len: d.len(),
                    min: 54 * 4,
                });
            }
            (ColorTableEncoding::V2Direct, 54, 54 * 4)
        }
        other => {
            return Err(Error::BadEncodingFlag {
                section: "D",
                flag: other,
            });
        }
    };
    if d.len() < fixed_words * 4 {
        return Err(Error::SectionTooSmall {
            section: "D",
            len: d.len(),
            min: fixed_words * 4,
        });
    }
    // v1: every 4-byte word in the section is a color word (204 in
    // practice; extra words tolerated as opaque after conversion).
    let n_words = if enc == ColorTableEncoding::V1Table {
        d.len() / 4
    } else {
        54
    };
    let words: Vec<u32> = d[..n_words * 4]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| u32::from_le_bytes(*c))
        .collect();
    let extra = if enc == ColorTableEncoding::V2Direct && split < d.len() {
        Some(&d[split..])
    } else {
        None
    };
    Ok(ColorTable {
        encoding: enc,
        words,
        extra,
    })
}

/// Iterate `[u32 BE count][count × u32 BE offsets]` directory entries,
/// clamping the declared count to the section capacity and skipping
/// zero/out-of-range offsets (legacy-reader parity).
fn directory_entries(s: &[u8]) -> impl Iterator<Item = usize> + '_ {
    let declared = u32::from_be_bytes(s[..4].try_into().unwrap()) as usize;
    let count = declared.min(s.len() / 4 - 1);
    (0..count)
        .map(move |i| u32::from_be_bytes(s[4 + i * 4..8 + i * 4].try_into().unwrap()) as usize)
        .filter(|&off| off != 0 && off < s.len())
}

impl<'a> HapFile<'a> {
    /// Parse a complete `.hap` file (the file bytes, exactly as they
    /// appear on disk / in the exe blob).
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        if data.len() < 0x88 {
            return Err(Error::FileTooSmall(data.len()));
        }
        if &data[0..4] != b"%HAP" {
            return Err(Error::BadMagic {
                field: "HAP",
                found: data[0..4].try_into().unwrap(),
            });
        }
        let version = match u16::from_be_bytes([data[4], data[5]]) {
            1 => HapVersion::V1,
            2 => HapVersion::V2,
            v => return Err(Error::UnsupportedVersion(v)),
        };
        let field_08 = u32::from_be_bytes(data[8..12].try_into().unwrap());
        let option_value = data[0x0C];
        let flags: [u8; 6] = data[0x7C..0x82].try_into().unwrap();

        // Region walk: (name, offset, size) in file order.
        let secs: [(&str, usize, usize); 6] = {
            let mut r = [("", 0usize, 0usize); 6];
            let names = ["A", "C", "D", "E", "F", "G"];
            for i in 0..6 {
                let base = 0x2C + i * 8;
                r[i] = (
                    names[i],
                    u32::from_be_bytes(data[base..base + 4].try_into().unwrap()) as usize,
                    u32::from_be_bytes(data[base + 4..base + 8].try_into().unwrap()) as usize,
                );
            }
            r
        };
        // The metadata block's offset field is fixed to 0x88 by the format.
        if secs[0].1 != 0x88 {
            return Err(Error::RegionGap {
                region: "A",
                expected: 0x88,
                found: secs[0].1,
            });
        }
        let mut cursor = 0x88usize;
        for (name, off, size) in secs.iter() {
            if *size == 0 {
                continue;
            }
            if *off != cursor {
                return Err(Error::RegionGap {
                    region: name,
                    expected: cursor,
                    found: *off,
                });
            }
            let end = off.checked_add(*size).ok_or(Error::RegionPastEof {
                region: name,
                offset: *off,
                size: *size,
            })?;
            if end > data.len() {
                return Err(Error::RegionPastEof {
                    region: name,
                    offset: *off,
                    size: *size,
                });
            }
            cursor = end;
        }
        if cursor != data.len() {
            return Err(Error::TrailingBytes(data.len() - cursor));
        }

        // Section flag validity (0x7C..0x82).
        let flags_ok = flags[0] == 1
            && flags[1] == 1
            && matches!(flags[2], 1 | 2)
            && matches!(flags[3], 1 | 2)
            && matches!(flags[4], 0 | 1)
            && matches!(flags[5], 0 | 1);
        if !flags_ok {
            return Err(Error::FlagsInvalid(flags));
        }

        let section_slice = |idx: usize| -> &[u8] {
            let (_, off, size) = secs[idx];
            &data[off..off + size]
        };

        let metadata = parse_metadata(section_slice(0))?;

        // Section *presence* is by declared size (stale offsets ignored).
        let parts = match secs[1].2 {
            0 => None,
            _ => Some(AppearanceParts::parse(section_slice(1))?),
        };
        let colors = match secs[2].2 {
            0 => None,
            _ => Some(parse_colors(section_slice(2), flags[2])?),
        };
        let widget_images = match secs[3].2 {
            0 => None,
            _ => Some(WidgetImages::parse(section_slice(3), flags[3])?),
        };

        // F: directory of %IKN records (presence already gated by size).
        let icons = if secs[4].2 != 0 {
            if flags[4] != 1 {
                return Err(Error::BadEncodingFlag {
                    section: "F",
                    flag: flags[4],
                });
            }
            let s = section_slice(4);
            if s.len() < 4 {
                return Err(Error::SectionTooSmall {
                    section: "F",
                    len: s.len(),
                    min: 4,
                });
            }
            directory_entries(s)
                .map(|off| Icon::parse(&s[off..]))
                .collect::<Result<Vec<_>>>()?
        } else {
            Vec::new()
        };

        // G: directory of %MSI records (built-in: 20 entries, entry 0 is
        // a zero dummy offset -> 19 records).
        let system_icons = if secs[5].2 != 0 {
            if flags[5] != 1 {
                return Err(Error::BadEncodingFlag {
                    section: "G",
                    flag: flags[5],
                });
            }
            let s = section_slice(5);
            if s.len() < 4 {
                return Err(Error::SectionTooSmall {
                    section: "G",
                    len: s.len(),
                    min: 4,
                });
            }
            directory_entries(s)
                .map(|off| SystemIcon::parse(&s[off..]))
                .collect::<Result<Vec<_>>>()?
        } else {
            Vec::new()
        };

        Ok(HapFile {
            version,
            option_value,
            field_08,
            metadata,
            parts,
            colors,
            widget_images,
            icons,
            system_icons,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::{DIR_OFFSET, POOL_OFFSET};
    use crate::fixtures;
    use crate::widget_images::WidgetImageEncoding;

    fn header_with_regions(regions: &[(usize, usize)]) -> Vec<u8> {
        let mut h = vec![0u8; 0x88];
        h[..4].copy_from_slice(b"%HAP");
        h[4..6].copy_from_slice(&1u16.to_be_bytes());
        for (i, (off, size)) in regions.iter().enumerate() {
            let base = 0x2C + i * 8;
            h[base..base + 4].copy_from_slice(&(*off as u32).to_be_bytes());
            h[base + 4..base + 8].copy_from_slice(&(*size as u32).to_be_bytes());
        }
        h[0x7C] = 1;
        h[0x7D] = 1;
        h[0x7E] = 1;
        h[0x7F] = 1;
        h
    }

    #[test]
    fn minimal_valid_file() {
        // Metadata block only, exactly to EOF.
        let mut data = header_with_regions(&[(0x88, 0x34)]);
        data.resize(0x88 + 0x34, 0);
        let f = HapFile::parse(&data).unwrap();
        assert_eq!(f.version, HapVersion::V1);
        assert!(f.parts.is_none());
        assert!(f.icons.is_empty() && f.system_icons.is_empty());
    }

    #[test]
    fn trailing_bytes_and_gaps_rejected() {
        let mut data = header_with_regions(&[(0x88, 0x34)]);
        data.resize(0x88 + 0x34 + 3, 0);
        assert!(matches!(
            HapFile::parse(&data),
            Err(Error::TrailingBytes(3))
        ));
        let data = header_with_regions(&[(0x8C, 0x34)]); // A not at 0x88
        assert!(matches!(
            HapFile::parse(&data),
            Err(Error::RegionGap { .. })
        ));
        // A real-file quirk that must NOT error: zero-size E with a stale
        // non-zero offset (82/111 corpus files have at least one such
        // stale entry — see module docs).
        let data = header_with_regions(&[(0x88, 0x40), (0, 0), (0xc8, 0x330), (0x1000, 0)]);
        let mut data2 = data;
        data2.resize(0x88 + 0x40 + 0x330, 0); // A + D(204 words) to EOF; stale E ignored
        assert!(HapFile::parse(&data2).is_ok());
    }

    #[test]
    fn header_shape_rejections() {
        assert!(matches!(
            HapFile::parse(&[0u8; 4]),
            Err(Error::FileTooSmall(4))
        ));
        let mut d = header_with_regions(&[]);
        d[0] = b'X';
        assert!(matches!(HapFile::parse(&d), Err(Error::BadMagic { .. })));
        let mut d = header_with_regions(&[]);
        d[5] = 3; // version is BE at +0x04..0x06
        assert!(matches!(
            HapFile::parse(&d),
            Err(Error::UnsupportedVersion(3))
        ));
        // Regions running past EOF.
        let data = header_with_regions(&[(0x88, 0xFFFF)]);
        assert!(matches!(
            HapFile::parse(&data),
            Err(Error::RegionPastEof { .. })
        ));
        // Bad flags (D encoding 3) — caught by the whole-header flag
        // validity check before section parsing.
        let mut data = header_with_regions(&[(0x88, 0x34)]);
        data.resize(0x88 + 0x34, 0);
        data[0x7E] = 3;
        assert!(matches!(HapFile::parse(&data), Err(Error::FlagsInvalid(_))));
    }

    #[test]
    fn v2_full_container_like_builtin() {
        // Mirror the built-in v2 object's *shape and content kinds*:
        // A + C (dir + one blob at the pool start, like real tiling) +
        // D (54 words) + E (v2 %IKN) + F (%IKN "data"-style pair) +
        // G (%MSI).
        let c_blob: Vec<u8> = {
            let mut b = vec![
                0x00, 0x04, 0x00, 0x04, 0x01, 0x08, 0x01, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0,
            ];
            b.extend_from_slice(&[0u8; 8 + 16]); // pal 2 + 4x4 stride-4
            b
        };
        let mut c = vec![0u8; POOL_OFFSET];
        c[DIR_OFFSET + 4..][..4].copy_from_slice(&(POOL_OFFSET as u32).to_be_bytes());
        c.extend_from_slice(&c_blob);
        let d: Vec<u8> = vec![0x11; 54 * 4];
        let e = fixtures::dir_section(&[fixtures::ikn_record(b"", &[(8, 8, 0, 4, 2)], 0)]);
        let f = fixtures::dir_section(&[fixtures::ikn_record(
            b"data",
            &[(13, 16, 1, 4, 8), (25, 32, 1, 4, 6)],
            0,
        )]);
        let g = fixtures::dir_section(&[fixtures::msi_record(12, 16, 2, 3)]);

        let regions: Vec<(usize, usize)> = {
            let mut off = 0x88;
            let mut v = Vec::new();
            for sz in [0x40usize, c.len(), d.len(), e.len(), f.len(), g.len()] {
                v.push((off, sz));
                off += sz;
            }
            v
        };
        let mut h = header_with_regions(&regions);
        h[4..6].copy_from_slice(&2u16.to_be_bytes());
        h[0x7E] = 2;
        h[0x7F] = 2;
        h[0x80] = 1;
        h[0x81] = 1;
        let mut data: Vec<u8> = Vec::new();
        data.extend_from_slice(&h);
        data.resize(0x88 + 0x40, 0); // metadata block
        data.extend_from_slice(&c);
        data.extend_from_slice(&d);
        data.extend_from_slice(&e);
        data.extend_from_slice(&f);
        data.extend_from_slice(&g);
        let file = HapFile::parse(&data).unwrap();
        assert_eq!(file.version, HapVersion::V2);
        assert_eq!(file.colors.as_ref().unwrap().words.len(), 54);
        assert!(matches!(
            file.colors.as_ref().unwrap().encoding,
            ColorTableEncoding::V2Direct
        ));
        // E parsed its one %IKN record; F parsed the 2-image record; G
        // the %MSI.
        let e = file.widget_images.as_ref().unwrap();
        let WidgetImageEncoding::V2(recs) = &e.encoding else {
            panic!("wrong encoding")
        };
        assert_eq!(recs.len(), 1);
        assert_eq!(file.icons.len(), 1);
        assert_eq!(file.icons[0].path, b"data");
        assert_eq!(file.icons[0].images.len(), 2);
        assert_eq!(file.system_icons.len(), 1);
        // C blob decodes through the whole stack (blob at pool start).
        let p = file.parts.as_ref().unwrap().part(1).unwrap().unwrap();
        assert_eq!((p.data.width(), p.data.height()), (4, 4));

        // Corrupt the F record pool (chop 8 bytes): the second image's
        // payload no longer fits -> whole file rejected.
        let mut bad = data.clone();
        bad.truncate(data.len() - 8);
        assert!(HapFile::parse(&bad).is_err());
    }
}
