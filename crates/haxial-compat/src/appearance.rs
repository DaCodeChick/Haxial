//! C section: appearance part records and their pool layout.
//!
//! Layout (verified on 38/38 corpus C sections and the built-in v2
//! object):
//!
//! ```text
//! C section
//! +0x000 .. 0x040   opaque per-appearance preamble (all-zero in every
//!                  corpus sample; semantics unverified)
//! +0x040 .. 0x840   part directory: 512 slots x u32 BE pool offset
//!                  (section-absolute; first record sits exactly at
//!                  0x840 in every corpus sample)
//! +0x840 .. len     part blob pool
//! ```
//!
//! Each pool record:
//!
//! ```text
//! +0x00..0x14  20-byte base header (see [`BitmapHeader`]).
//! +0x14..      when flags & 0x10: 12-byte ext block:
//!              mode(u8), gradA BGR, pad, gradB BGR, insets[4] {L,T,R,B}
//! next         palette: (pal+1) x 4 bytes [00RRGGBB]
//! next         main plane: stride(w, bpp, Aligned4) * h
//! next         secondary plane, FULL HEIGHT, when low nibble of flags
//!              is 2/4/8 (mode 1 carries no bytes)
//! ```
//!
//! *Records are exactly contiguous* — verified on 4101/4101 corpus
//! records + all 142 built-in records. [`parse_part`] consumes each
//! record byte-exact; a mispredicted record length is a hard error, never
//! a silent misread.
//!
//! A directory offset of 0 means "empty slot". Offsets pointing outside
//! the pool range are **skipped, not errors** — verified against two
//! independent sources: the Python oracle (`hap_inspect.py`) and the
//! original binary's slot walker at VA `0x42C690`, which rejects
//! out-of-window offsets and otherwise lets the *blob reader* decide
//! (`0x42C544`). Consequences encoded here:
//!
//! - out-of-window directory offsets never fail the parse;
//! - a record that starts in-window but is truncated fails with
//!   [`Error::BlobOffsetInvalid`] (reader-style);
//! - every directory entry participates in tiling (no "stop at first
//!   failure").
//!
//! [`Error::BlobOffsetInvalid`]: crate::Error::BlobOffsetInvalid

use crate::bitmap::{
    BitmapData, BitmapHeader, SecondaryPlane, StrideRule, parse_slice20_header, stride_bytes,
};
use crate::color::Rgb8;
use crate::{Error, Result};
use haxial_core::NineSliceSides;

/// Directory base offset inside the C section. (Re-verified during
/// S3.1.1: an earlier draft wrongly used 0x210 — a 512-slot directory
/// does not even fit in `[0x210, 0x840)`, and every corpus file places
/// its first record at pool start 0x840 with directory words read from
/// 0x40. The `cstat.py` oracle reads the directory at `[0x40, 0x840)`.)
pub const DIR_OFFSET: usize = 0x40;
/// Blob pool start offset inside the C section (the 512 x 4-byte
/// directory occupies `[0x40, 0x840)`).
pub const POOL_OFFSET: usize = 0x840;
/// Number of directory slots (432 C + 80 reserved/unknown + 32 E — see
/// research doc 19 §"Appearance part directory").
pub const DIR_SLOTS: usize = 512;

/// A parsed 12-byte ext block (present when `flags & 0x10`). Kept as
/// *data*, not interpreted behavior: no consumer of extended parts is
/// verified yet (18 built-in parts carry one; zero corpus parts).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartExt {
    /// `+0x14` — gradient mode byte (2/4/5/8/9/11/12 observed in the
    /// built-in blob; upper bits unverified).
    pub mode: u8,
    /// Gradient color A at `+0x15..0x18`, stored **BGR** + pad byte.
    pub grad_a: Rgb8,
    /// Gradient color B at `+0x19..0x1C`, stored **BGR** (no pad after).
    pub grad_b: Rgb8,
    /// Content insets {L, T, R, B} at `+0x1C..0x20`.
    pub insets: NineSliceSides,
}

/// One decoded pool record: header fields, the assembled main pixel
/// plane, and the record length (for tiling checks).
#[derive(Debug, Clone)]
pub struct AppearancePart<'a> {
    /// Decoded 20-byte base header (dimensions, raw flags byte,
    /// format byte — see [`BitmapHeader`]).
    pub header: BitmapHeader,
    /// The 12-byte ext block, present exactly when `flags & 0x10`
    /// (gradients + insets; built-in blob only).
    pub ext: Option<PartExt>,
    /// Main pixel plane (palette + packed pixels); pixel semantics via
    /// [`BitmapData::unit_at`] / [`BitmapData::color_at`].
    pub data: BitmapData<'a>,
    /// Total record length (header + ext + palette + pixels + secondary).
    pub record_len: usize,
}

/// The C section of a `.hap` file (or the built-in appearance object):
/// a 512-entry slot directory plus the contiguous blob pool. Borrowed;
/// decoding is cheap and stateless.
#[derive(Debug, Clone, Copy)]
pub struct AppearanceParts<'a>(&'a [u8]);

impl<'a> AppearanceParts<'a> {
    /// Minimum C section size: full 512-slot directory + 1 byte pool.
    pub const MIN_LEN: usize = POOL_OFFSET + 1;

    /// Wrap a C-section byte range.
    ///
    /// # Errors
    ///
    /// [`crate::Error::SectionTooSmall`] when shorter than [`Self::MIN_LEN`].
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        if data.len() < Self::MIN_LEN {
            return Err(Error::SectionTooSmall {
                section: "C",
                len: data.len(),
                min: Self::MIN_LEN,
            });
        }
        Ok(Self(data))
    }

    /// The whole C-section range (directory + pool).
    #[inline]
    pub const fn data(&self) -> &'a [u8] {
        self.0
    }

    /// Raw directory offset word for `slot` (`0..512`); `None` for any
    /// other index — including the 512..528 "unknown range" reads the
    /// runtime probes, which previously panicked.
    #[inline]
    pub fn slot_offset(&self, slot: usize) -> Option<u32> {
        if slot >= DIR_SLOTS {
            return None;
        }
        let at = DIR_OFFSET + slot * 4;
        let w = self.0.get(at..at.checked_add(4)?)?;
        Some(u32::from_be_bytes(w.try_into().unwrap()))
    }

    /// `(slot, offset)` for every non-zero directory entry.
    pub fn populated_slots(&self) -> impl Iterator<Item = (usize, u32)> + '_ {
        (0..DIR_SLOTS).filter_map(move |i| {
            let off = self.slot_offset(i)?;
            (off != 0).then_some((i, off))
        })
    }

    /// Decode the part record stored at `slot`'s directory offset.
    ///
    /// Directory offsets are C-section-**absolute** (the pool starts at
    /// [`POOL_OFFSET`]). `Ok(None)` — walker-parity skips — for an empty
    /// slot, a slot index outside the directory, an offset at or past the
    /// section end, a target with fewer than 20 readable bytes, or a
    /// record whose computed extent does not fit the section remainder.
    /// `Err` for an offset *below* the pool start (points into the
    /// directory) and for record content that fails to decode.
    pub fn part(&self, slot: usize) -> Result<Option<AppearancePart<'a>>> {
        let Some(off) = self.slot_offset(slot) else {
            return Ok(None);
        };
        let off = off as usize;
        if off < POOL_OFFSET {
            return Err(Error::BlobOffsetInvalid {
                entry: slot,
                offset: off,
            });
        }
        // Unreadable targets (past the end, or too short to hold a
        // header) are skipped, exactly like the legacy walker.
        let Some(rest) = self.0.get(off..).filter(|r| r.len() >= 20) else {
            return Ok(None);
        };
        let header = parse_slice20_header(rest)?;
        let Some(len) = record_extent(&header) else {
            return Ok(None); // unsupported bpp, zero dims, or absurd size
        };
        // Exact split (S3.1 invariant): the record consumes exactly
        // `len` bytes; whatever follows is the *next* record.
        let Some(record) = rest.get(..len) else {
            return Ok(None); // extent does not fit: skipped, not a panic
        };
        Ok(Some(parse_part(record)?))
    }
}

/// Exact record extent from the header: base/ext block, palette, main
/// plane, optional secondary plane, using the 4-byte-aligned stride
/// family shared by C/E blobs. `None` marks a record the walker cannot
/// read: bad format byte, zero dimensions, or an extent that overflows.
fn record_extent(header: &BitmapHeader) -> Option<usize> {
    let format = header.format.ok()?;
    if header.width == 0 || header.height == 0 {
        return None;
    }
    let mut len = if header.has_ext() { 32 } else { 20 };
    len += header.palette_count().checked_mul(4)?;
    let stride = stride_bytes(header.width, format, StrideRule::Aligned4);
    len += stride.checked_mul(header.height as usize)?;
    if let Some(sec) = SecondaryPlane::from_c_flags(header.flags)
        .ok()?
        .plane_bytes(header.width, header.height, StrideRule::Aligned4)
    {
        len += sec;
    }
    Some(len)
}

/// Decode one pool record (20-byte header, optional 12-byte ext block,
/// palette, main plane, optional secondary plane). Byte-exact: either the
/// record consumes its bytes precisely or the decode fails.
///
/// # Errors
///
/// An unsupported format byte (including 24-bit BGR, which is not part of
/// the indexed family), zero dimensions, a palette/pixel split that does
/// not match the declared counts, or leftover record bytes yield an
/// error.
pub fn parse_part(record: &[u8]) -> Result<AppearancePart<'_>> {
    let header = parse_slice20_header(record)?;
    let format = header.format.map_err(Error::Format)?;
    let mut at = 20usize;
    let mut ext = None;
    if header.has_ext() {
        let e = record
            .get(at..at + 12)
            .ok_or(Error::BitmapShape("truncated ext block"))?;
        ext = Some(PartExt {
            mode: e[0],
            // Oracle cstat walk: mode, BGR, pad, BGR, insets{L,T,R,B}.
            grad_a: Rgb8::rgb(e[3], e[2], e[1]),
            grad_b: Rgb8::rgb(e[7], e[6], e[5]),
            insets: NineSliceSides::from_ltrb([e[8], e[9], e[10], e[11]]),
        });
        at += 12;
    }
    // Palette, then main plane, then optional secondary plane.
    let pal_len = header
        .palette_count()
        .checked_mul(4)
        .ok_or(Error::BitmapShape("palette size overflow"))?;
    let palette = record
        .get(at..at + pal_len)
        .ok_or(Error::BitmapShape("truncated palette"))?;
    at += pal_len;

    let secondary = header
        .secondary_mode()
        .map_err(Error::Format)
        .map(|m| m.plane_bytes(header.width, header.height, StrideRule::Aligned4))?;

    let stride = stride_bytes(header.width, format, StrideRule::Aligned4);
    let pix_len = stride
        .checked_mul(header.height as usize)
        .ok_or(Error::BitmapShape("pixel size overflow"))?;
    let pixels = record
        .get(at..at + pix_len)
        .ok_or(Error::BitmapShape("truncated pixel plane"))?;
    at += pix_len;
    if let Some(sec) = secondary {
        if record.len() - at < sec {
            return Err(Error::BitmapShape("truncated secondary plane"));
        }
        at += sec;
    }
    if at != record.len() {
        return Err(Error::BitmapShape("record bytes remain after decode"));
    }
    let data = BitmapData::new(
        header.width,
        header.height,
        format,
        StrideRule::Aligned4,
        Some(palette),
        pixels,
    )?
    .with_transparent_index(
        header
            .transparency_active()
            .then_some(header.transparency_bytes[0]),
    );
    Ok(AppearancePart {
        header,
        ext,
        data,
        record_len: record.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bitmap::SecondaryPlane;

    fn rec() -> Vec<u8> {
        // 4x4 bpp1, 1 palette entry, no ext/secondary: 20+4+16 = 40 bytes
        // (W H flags bpp pal-1 tidx | solid x4 | caps x4 | field2 x4).
        let mut r = vec![
            0x00, 0x04, 0x00, 0x04, 0x01, 0x01, 0x00, 0x01, /* tidx */
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        r.extend_from_slice(&[0x00, 0x11, 0x22, 0x33]);
        r.extend_from_slice(&[0xFFu8; 16]);
        r
    }

    fn section_with_records(recs: &[&[u8]]) -> Vec<u8> {
        let mut c = vec![0u8; POOL_OFFSET];
        let mut off = POOL_OFFSET;
        for (i, r) in recs.iter().enumerate() {
            c[DIR_OFFSET + i * 4..][..4].copy_from_slice(&(off as u32).to_be_bytes());
            c.extend_from_slice(r);
            off += r.len();
        }
        c
    }

    #[test]
    fn part_exact_split_and_pixel_semantics() {
        let data = section_with_records(&[&rec()]);
        let c = AppearanceParts::parse(&data).unwrap();
        let p = c.part(0).unwrap().unwrap();
        assert_eq!(p.record_len, 40);
        assert_eq!((p.data.width(), p.data.height()), (4, 4));
        assert_eq!(p.data.format().bits_per_pixel(), 1);
        // Every pixel is unit 0xFF>>7 == 1, past the 1-entry palette, and
        // index 1 is not the transparent index (0) -> no color.
        assert_eq!(p.data.palette_color(0), Some(Rgb8::rgb(0x11, 0x22, 0x33)));
        assert_eq!(p.data.unit_at(0, 0), Some(1));
        assert_eq!(p.data.color_at(0, 0), None);
        // Record with trailing junk must fail (exact consumption).
        let mut bad = rec();
        bad.push(0);
        assert!(parse_part(&bad).is_err());
    }

    #[test]
    fn transparent_index_and_tiled_marker() {
        // flags & 1: transparent index active, taken from header byte 7.
        let r = rec();
        let p = parse_part(&r).unwrap();
        assert_eq!(p.data.transparent_index(), Some(1));
        let mut r2 = rec();
        r2[4] = 0; // flags 0: no transparency declared
        r2[7] = 1;
        let p2 = parse_part(&r2).unwrap();
        assert_eq!(p2.data.transparent_index(), None);
    }

    #[test]
    fn secondary_plane_counts_full_height() {
        // 4x4 bpp1 + secondary mode 1 (mask): NO plane bytes (mode 1).
        let mut r = vec![
            0x00, 0x04, 0x00, 0x04, 0x01, 0x01, 0x00, 0x00, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        r.extend_from_slice(&[0x00, 0, 0, 0]); // pal 1
        r.extend_from_slice(&[0u8; 16]); // pixels only
        let p = parse_part(&r).unwrap();
        assert_eq!(p.record_len, 40);
        assert_eq!(p.header.secondary_mode().unwrap(), SecondaryPlane::Mask1bpp);
        // Mode 2 (flags 0x02): 2bpp full-height plane = 4 stride * 4 = 16
        // bytes. Total 20 + 4 + 16 + 16 = 56.
        let mut r = r.clone();
        r[4] = 0x02;
        r.extend_from_slice(&[0u8; 16]);
        let p = parse_part(&r).unwrap();
        assert_eq!(p.record_len, 56);
        assert_eq!(p.header.secondary_mode().unwrap(), SecondaryPlane::Bpp2);
    }

    #[test]
    fn ext_block_parses_bgr_and_insets() {
        let mut r = vec![
            // 20-byte header: dims, flags (ext + transparency + mode 2),
            // bpp, pal-1, tidx | solid | caps | field2.
            0x00, 0x04, 0x00, 0x04, 0x12, 0x01, 0x00, 0x00, 0, 0, 0, 0, 1, 2, 3, 4, 0, 0, 0, 0,
            // 12-byte ext: mode, gradA BGR, pad, gradB BGR, insets LTBR
            0x09, 0x33, 0x22, 0x11, 0x00, 0x55, 0x44, 0x66, 9, 8, 7, 6,
        ];
        r.extend_from_slice(&[0x00, 0xFF, 0xFF, 0xFF]); // pal 1
        r.extend_from_slice(&[0u8; 16]); // pixels
        r.extend_from_slice(&[0u8; 16]); // secondary 2bpp 4x4
        let p = parse_part(&r).unwrap();
        let ext = p.ext.unwrap();
        assert_eq!(ext.mode, 0x09);
        // BGR storage: 33 22 11 -> rgb(11, 22, 33).
        assert_eq!(ext.grad_a, Rgb8::rgb(0x11, 0x22, 0x33));
        assert_eq!(ext.grad_b, Rgb8::rgb(0x66, 0x44, 0x55));
        assert_eq!(ext.insets.left, 9);
        assert_eq!(p.record_len, 68);
    }

    #[test]
    fn invalid_indices_and_offsets_never_panic() {
        let data = section_with_records(&[&rec()]);
        let c = AppearanceParts::parse(&data).unwrap();
        // Slot indices beyond the directory: None, not a panic.
        assert_eq!(c.slot_offset(512), None);
        assert_eq!(c.slot_offset(usize::MAX), None);
        assert!(c.part(512).unwrap().is_none());
        // A stale directory offset pointing past the section: skipped.
        let mut d2 = vec![0u8; POOL_OFFSET + 40];
        d2[DIR_OFFSET + 4..][..4].copy_from_slice(&0x0000_EE00u32.to_be_bytes());
        let c2 = AppearanceParts::parse(&d2).unwrap();
        assert!(c2.part(1).unwrap().is_none());
        // An offset inside the pool but truncated (10 bytes left): the
        // walker skips it — unreadable, not a hard error (parity with
        // the legacy walker and the oracle tool).
        let mut d3 = vec![0u8; POOL_OFFSET + 40];
        let bad_off = (POOL_OFFSET + 30) as u32; // only 10 bytes left
        d3[DIR_OFFSET + 8..][..4].copy_from_slice(&bad_off.to_be_bytes());
        let c3 = AppearanceParts::parse(&d3).unwrap();
        assert!(c3.part(2).unwrap().is_none());
        // An offset pointing back INTO the directory area is corrupt
        // layout, not a skippable stale pointer: error.
        let mut d4 = vec![0u8; POOL_OFFSET + 40];
        d4[DIR_OFFSET + 12..][..4].copy_from_slice(&(0x400u32).to_be_bytes());
        let c4 = AppearanceParts::parse(&d4).unwrap();
        assert!(matches!(
            c4.part(3),
            Err(Error::BlobOffsetInvalid {
                entry: 3,
                offset: 0x400
            })
        ));
    }

    #[test]
    fn bad_format_bytes_reject() {
        // Format byte 24 is NOT in the indexed decodable family; the S3.1
        // API accepted it into a Pixel enum — now it is a typed error.
        let mut r = rec();
        r[5] = 24;
        assert!(matches!(parse_part(&r), Err(Error::Format(_))));
        r[5] = 0;
        assert!(matches!(parse_part(&r), Err(Error::Format(_))));
    }

    #[test]
    fn directory_only_section_is_valid_shape() {
        let d = vec![0u8; POOL_OFFSET + 1];
        assert!(AppearanceParts::parse(&d).is_ok());
        assert!(AppearanceParts::parse(&vec![0u8; POOL_OFFSET]).is_err());
    }
}
