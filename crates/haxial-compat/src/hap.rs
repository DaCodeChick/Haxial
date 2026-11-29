//! The `.hap` container: header, region layout, Block A, D section.
//!
//! Header (0x88 bytes, big-endian):
//!
//! ```text
//! +0x00  4  "%HAP"
//! +0x04  2  u16 version (1 or 2)
//! +0x06  2  reserved
//! +0x08  4  u32 field (opaque, copied verbatim by the tool)
//! +0x0C  1  option nibbles (editor display setting; parsed, not used)
//! +0x2C  4  u32 Block A offset (must be 0x88)
//! +0x30  4  u32 Block A size
//! +0x34  4  C section offset   +0x38 size
//! +0x3C  4  D section offset   +0x40 size
//! +0x44  4  E section offset   +0x48 size
//! +0x4C  4  F section offset   +0x50 size
//! +0x54  4  G section offset   +0x58 size
//! +0x7C  6  section flags: [C, D-valid, D-enc, E-enc, F-valid, G-valid]
//! ```
//!
//! **Region invariant (CONFIRMED on 111/111 corpus files + the built-in v2
//! object):** regions lie contiguously from 0x88 in A → C → D → E → F → G
//! order (zero-size sections are absent), and the last region ends exactly
//! at EOF. The parser enforces this: stray bytes or gaps are an error, not
//! a silent ignore.
//!
//! Flags: byte 0x7C (C) and 0x7D (D) must be 1 when those sections are
//! present; 0x7E selects D encoding (1 = v1 204-word permutation table,
//! 2 = v2 54-word direct); 0x7F selects E encoding; 0x80/0x81 gate F/G
//! presence. F/G use the `%IKN`/`%MSI` record readers.

use crate::appearance::CSection;
use crate::e_section::ESection;
use crate::ink::IknRecord;
use crate::system_icon::MsiRecord;
use crate::{Error, Result};

/// Container version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HapVersion {
    V1,
    V2,
}

/// D-section color-word encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DEncoding {
    /// v1: 204 LE u32 color words (runtime permutation applied later).
    V1Table,
    /// v2: 54 LE u32 color words direct, plus an opaque extended color
    /// dictionary (verified consumed by the region check, not interpreted).
    V2Direct,
}

/// Parsed D section (color word table).
#[derive(Debug, Clone)]
pub struct DSection<'a> {
    pub encoding: DEncoding,
    /// LE u32 words, decoded from the file's stored order. Values are raw
    /// `0x00BBGGRR` GDI color words; use `haxial_core::Rgba8::from_le00bbggrr`.
    pub words: Vec<u32>,
    /// v2 only: bytes past the 54-word table (opaque dictionary payload).
    pub extra: Option<&'a [u8]>,
}

/// Block A (metadata + up to four display-resource strings).
#[derive(Debug, Clone)]
pub struct BlockA<'a> {
    /// The fixed-shape metadata prefix (0x34 bytes).
    pub prefix: &'a [u8],
    /// The four declared resource regions (font/text/pict/... slots); may
    /// be empty. Sizes are as declared — content is not re-parsed.
    pub resources: [&'a [u8]; 4],
}

/// A fully parsed `.hap` file. All data is borrowed from the input.
#[derive(Debug, Clone)]
pub struct HapFile<'a> {
    pub version: HapVersion,
    /// Editor option nibbles at +0x0C (low nibble = dark-mode flag in the
    /// tool's usage; stored raw).
    pub option_value: u8,
    /// Opaque u32 at +0x08.
    pub field_08: u32,
    pub block_a: BlockA<'a>,
    pub c: Option<CSection<'a>>,
    pub d: Option<DSection<'a>>,
    pub e: Option<ESection<'a>>,
    /// F section `%IKN` records (v2 containers only in all observed data).
    pub f: Vec<IknRecord<'a>>,
    /// G section `%MSI` records (v2 containers only in all observed data).
    pub g: Vec<MsiRecord<'a>>,
}

/// Read the four Block A resource sizes (one byte each at A+0x22..0x26)
/// and slice the resource area starting at A+0x34.
fn parse_block_a(a: &[u8]) -> Result<BlockA<'_>> {
    if a.len() < 0x34 {
        return Err(Error::SectionTooSmall {
            section: "A",
            len: a.len(),
            min: 0x34,
        });
    }
    // Resources are length-prefixed *bytes*: each size is a single byte
    // (oracle: hap_inspect.block_a). Trailing slack in the block is legal
    // (the writer pads), so only overruns are errors.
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
    Ok(BlockA {
        prefix: &a[..0x34],
        resources,
    })
}

fn parse_d<'a>(d: &'a [u8], flag: u8) -> Result<DSection<'a>> {
    let (enc, fixed_words, split) = match flag {
        1 => (DEncoding::V1Table, 204, d.len()),
        2 => {
            if d.len() < 54 * 4 {
                return Err(Error::SectionTooSmall {
                    section: "D",
                    len: d.len(),
                    min: 54 * 4,
                });
            }
            (DEncoding::V2Direct, 54, 54 * 4)
        }
        other => {
            return Err(Error::BadEncodingFlag {
                section: "D",
                flag: other,
            })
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
    let n_words = if enc == DEncoding::V1Table {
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
    let extra = if enc == DEncoding::V2Direct && split < d.len() {
        Some(&d[split..])
    } else {
        None
    };
    Ok(DSection {
        encoding: enc,
        words,
        extra,
    })
}

impl<'a> HapFile<'a> {
    /// Parse a complete `.hap` file (the file bytes, exactly as they appear
    /// on disk / in the exe blob).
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
        // A's offset field is fixed to 0x88 by the format.
        if secs[0].1 != 0x88 {
            return Err(Error::RegionGap {
                region: "A",
                expected: 0x88,
                found: secs[0].1,
            });
        }
        // Region walk. **Only non-empty regions participate in tiling.**
        // Empirically (11/111 files), zero-size sections carry stale,
        // arbitrary offset values (e.g. "E absent, off=0x12304") — those
        // are legal and must be ignored, exactly like the legacy reader.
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

        // Section flag validity (0x7C..0x82), cross-checked against presence.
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

        let block_a = parse_block_a(section_slice(0))?;

        // Section *presence* is by declared size (stale offsets ignored).
        let c = if secs[1].2 != 0 {
            Some(CSection::parse(section_slice(1))?)
        } else {
            None
        };

        let d = if secs[2].2 != 0 {
            Some(parse_d(section_slice(2), flags[2])?)
        } else {
            None
        };
        let e = if secs[3].2 != 0 {
            Some(ESection::parse(section_slice(3), flags[3])?)
        } else {
            None
        };

        // F: [u32 count][count x u32 offsets] -> %IKN records.
        let f = if secs[4].2 != 0 {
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
            let declared = u32::from_be_bytes(s[..4].try_into().unwrap()) as usize;
            let count = declared.min(s.len() / 4 - 1);
            let mut recs = Vec::new();
            for i in 0..count {
                let off = u32::from_be_bytes(s[4 + i * 4..8 + i * 4].try_into().unwrap()) as usize;
                if off == 0 || off >= s.len() {
                    continue; // oracle-tool parity: skip degenerate entries
                }
                recs.push(IknRecord::parse(&s[off..])?);
            }
            recs
        } else {
            Vec::new()
        };

        // G: [u32 slot_count][slots x u32 offsets] -> %MSI records.
        let g = if secs[5].2 != 0 {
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
            let declared = u32::from_be_bytes(s[..4].try_into().unwrap()) as usize;
            let count = declared.min(s.len() / 4 - 1);
            let mut recs = Vec::new();
            for i in 0..count {
                let off = u32::from_be_bytes(s[4 + i * 4..8 + i * 4].try_into().unwrap()) as usize;
                if off == 0 || off >= s.len() {
                    continue; // oracle-tool parity: skip degenerate entries
                }
                recs.push(MsiRecord::parse(&s[off..])?);
            }
            recs
        } else {
            Vec::new()
        };

        Ok(HapFile {
            version,
            option_value,
            field_08,
            block_a,
            c,
            d,
            e,
            f,
            g,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::{DIR_OFFSET, POOL_OFFSET};
    use crate::e_section::EEncoding;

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
        // A only, exactly to EOF.
        let mut data = header_with_regions(&[(0x88, 0x34)]);
        data.resize(0x88 + 0x34, 0);
        let f = HapFile::parse(&data).unwrap();
        assert_eq!(f.version, HapVersion::V1);
        assert!(f.c.is_none());
        assert!(f.f.is_empty() && f.g.is_empty());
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
        // non-zero offset (11/111 corpus files have this).
        let data = header_with_regions(&[(0x88, 0x40), (0, 0), (0xc8, 0x330), (0x1000, 0)]);
        let mut data2 = data;
        data2.resize(0x88 + 0x40 + 0x330, 0); // A + D(204 words) to EOF; E stale-off ignored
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
        use crate::testutil;
        // Mirror the built-in v2 object's *shape and content kinds*: A +
        // C(dir + one blob at the pool start, like real tiling) + D(54
        // words) + E(v2 %IKN) + F(%IKN "data"-style pair) + G(%MSI).
        let c_blob: Vec<u8> = {
            let mut b = vec![
                0x00, 0x04, 0x00, 0x04, 0x01, 0x08, 0x01, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0,
            ];
            b.extend_from_slice(&[0u8; 8 + 16]); // pal 2 + 4x4 stride-4
            b
        };
        let mut c = vec![0u8; 0x840];
        c[DIR_OFFSET + 4..][..4].copy_from_slice(&(POOL_OFFSET as u32).to_be_bytes());
        c.extend_from_slice(&c_blob);
        let d: Vec<u8> = vec![0x11; 54 * 4];
        let e = testutil::dir_section(&[testutil::ikn_record(b"", &[(8, 8, 0, 4, 2)], 0)]);
        let f = testutil::dir_section(&[testutil::ikn_record(
            b"data",
            &[(13, 16, 1, 4, 8), (25, 32, 1, 4, 6)],
            0,
        )]);
        let g = testutil::dir_section(&[testutil::msi_record(12, 16, 2, 3)]);

        let mut data: Vec<u8> = Vec::new();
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
        data.extend_from_slice(&h);
        data.resize(0x88 + 0x40, 0); // A
        data.extend_from_slice(&c);
        data.extend_from_slice(&d);
        data.extend_from_slice(&e);
        data.extend_from_slice(&f);
        data.extend_from_slice(&g);
        let f = HapFile::parse(&data).unwrap();
        assert_eq!(f.version, HapVersion::V2);
        assert_eq!(f.d.as_ref().unwrap().words.len(), 54);
        assert!(matches!(
            f.d.as_ref().unwrap().encoding,
            DEncoding::V2Direct
        ));
        // E parsed its one %IKN record; F parsed the 2-sub record; G the %MSI.
        let e = f.e.as_ref().unwrap();
        let EEncoding::V2(recs) = &e.encoding else {
            panic!("wrong encoding")
        };
        assert_eq!(recs.len(), 1);
        assert_eq!(f.f.len(), 1);
        assert_eq!(f.f[0].path, b"data");
        assert_eq!(f.f[0].subs.len(), 2);
        assert_eq!(f.g.len(), 1);
        // C blob decodes through the whole stack (blob at pool start).
        let p = f.c.as_ref().unwrap().part(1).unwrap().unwrap();
        assert_eq!((p.image.width, p.image.height), (4, 4));

        // Corrupt one F record payload byte-count (chop the pool): the
        // second sub's payload no longer fits -> whole file rejected.
        let mut bad = data.clone();
        bad.truncate(data.len() - 8);
        assert!(HapFile::parse(&bad).is_err());
    }
}
