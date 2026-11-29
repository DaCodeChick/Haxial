//! `%IKN` ink/mask records (F section, and v2 E section).
//!
//! Layout (CONFIRMED via the built-in blob raw walk — F rec0 "data"
//! decodes byte-exact: sub0 payload at chain 0x24 = right after the 2x12
//! table, sub1 at chain 0xC4 = right after sub0's payload, record end
//! exact):
//!
//! ```text
//! +0x00  4   magic "%IKN"
//! +0x04  2   u16 BE version (must be 1)
//! +0x06  1   N  = path length (0 allowed)
//! +0x07  1   M  = sub-record count
//! +0x08  N   path bytes, zero-padded so the sub-record table starts at
//!            8 + ((N+3)&~3)
//! +…     M x 12-byte sub-record headers (contiguous table)
//! +…     payload pool
//! ```
//!
//! Each 12-byte sub-record header:
//!
//! ```text
//! +0  u16BE W   +4  u8 flags (low 5 bits = secondary plane mode:
//! +2  u16BE H       0/1 none, 2/4/8 full plane follows; anything else
//! +6  u8 pal-1      is corrupt)   +5  u8 main bpp (1/2/4/8)
//! +8  u32BE payload offset, RECORD-RELATIVE (validated as
//!       `offset + payload_size <= record slice`, not as a size)
//! ```
//!
//! The payload at the declared offset is: palette (count*4, `[00RRGGBB]`),
//! then main rows (aligned stride * H), then the optional secondary plane.
//! Palette-before-pixels follows the C/E blob convention (code-confirmed
//! there; the %IKN blit path shares the decode lineage).
//!
//! Deliberate strictness (all *unobservable on real data*):
//! - The validation window is the record *slice* (section remainder),
//!   exactly like the oracle tool: E-section records may declare payloads
//!   reaching into neighboring records (observed: built-in E rec1), and
//!   per-record extents are otherwise unpinned by the format.
//! - bpp 24: the oracle tool's size formula for it is a Python precedence
//!   artifact (`& ~3 * H`) and **zero** 24bpp records exist anywhere
//!   (corpus + built-in). No verified semantics => reject, don't guess.
//! - Pixel bit order: GDI-DIB conventions (MSB first, high nibble first),
//!   consistent with the 4-byte-aligned row stride. Empirically
//!   indistinguishable on sampled icons; revisit only if a rendering
//!   baseline disagrees.

use haxial_core::image::bitmap9::{stride_bytes, PixelFormat};
use haxial_core::StrideRule;

use crate::{Error, Result};

/// One decoded sub-record inside an `%IKN` record.
#[derive(Debug, Clone)]
pub struct IknSub<'a> {
    pub width: u16,
    pub height: u16,
    pub flags: u8,
    pub format: PixelFormat,
    pub palette: Option<&'a [u8]>,
    pub pixels: &'a [u8],
    /// Full-height secondary (mask) plane, declared by flags low-5-bits =
    /// 2/4/8. Never observed in real data — kept for reader fidelity.
    pub secondary: Option<&'a [u8]>,
    /// Where the payload was found (record-relative), for tooling.
    pub payload_at: usize,
}

/// A parsed `%IKN` record.
#[derive(Debug, Clone)]
pub struct IknRecord<'a> {
    /// Raw path bytes (may be empty; may contain `/`).
    pub path: &'a [u8],
    pub subs: Vec<IknSub<'a>>,
}

fn sec_plane_bpp(flags: u8) -> Option<u8> {
    match flags & 0x1F {
        2 | 4 | 8 => Some(flags & 0x1F),
        _ => None,
    }
}

impl<'a> IknRecord<'a> {
    /// Parse an `%IKN` record. `data` is the record *plus* everything after
    /// it in its section (the validation window is the section remainder —
    /// see module docs). Section walkers pass `&section[off..]`.
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        if data.len() < 8 {
            return Err(Error::IknShape("record shorter than 8 bytes"));
        }
        if &data[0..4] != b"%IKN" {
            return Err(Error::BadMagic {
                field: "%IKN",
                found: data[0..4].try_into().unwrap(),
            });
        }
        let ver = u16::from_be_bytes([data[4], data[5]]);
        if ver != 1 {
            return Err(Error::IknVersion(ver));
        }
        let n = data[6] as usize;
        let m = data[7] as usize;
        let npad = (n + 3) & !3;
        let table = 8 + npad;
        if data.len() < table + m * 12 {
            return Err(Error::IknShape("path/sub table past record"));
        }
        let path = &data[8..8 + n];
        let mut subs = Vec::with_capacity(m);
        for i in 0..m {
            let so = table + i * 12;
            let w = u16::from_be_bytes([data[so], data[so + 1]]);
            let h = u16::from_be_bytes([data[so + 2], data[so + 3]]);
            let flags = data[so + 4];
            let bpp = data[so + 5];
            let pal_len = data[so + 6] as usize + 1;
            let chain =
                u32::from_be_bytes([data[so + 8], data[so + 9], data[so + 10], data[so + 11]])
                    as usize;
            if w == 0 || h == 0 || w >= 0x4000 || h >= 0x4000 {
                return Err(Error::IknShape("implausible W/H"));
            }
            if !matches!(flags & 0x1F, 0 | 1 | 2 | 4 | 8) {
                return Err(Error::IknShape("bad secondary plane mode"));
            }
            // bpp 24 rejected: see module docs.
            let format = PixelFormat::from_bpl(bpp)
                .filter(|f| *f != PixelFormat::Bgr24)
                .ok_or(Error::Core(haxial_core::Error::UnsupportedPixelFormat(bpp)))?;
            let main_len = stride_bytes(w, format, StrideRule::Bitmap9Aligned) * h as usize;
            let sec_len = sec_plane_bpp(flags)
                .map(|m| {
                    let sf =
                        PixelFormat::from_bpl(m).ok_or(Error::IknShape("bad secondary bpp"))?;
                    Ok::<usize, Error>(stride_bytes(w, sf, StrideRule::Bitmap9Aligned) * h as usize)
                })
                .transpose()?
                .unwrap_or(0);
            // Indexed formats always carry the palette in %IKN.
            let pal_bytes = pal_len * 4;
            let need = pal_bytes + main_len + sec_len;
            let end = chain
                .checked_add(need)
                .filter(|e| *e <= data.len())
                .ok_or(Error::IknPayloadPastRecord { sub: i })?;
            let payload = &data[chain..end];
            let palette = &payload[..pal_bytes];
            let pixels = &payload[pal_bytes..pal_bytes + main_len];
            let secondary = (sec_len > 0).then_some(&payload[pal_bytes + main_len..]);
            subs.push(IknSub {
                width: w,
                height: h,
                flags,
                format,
                palette: Some(palette),
                pixels,
                secondary,
                payload_at: chain,
            });
        }
        Ok(IknRecord { path, subs })
    }
}

#[cfg(test)]
pub(crate) fn ikn_record(
    path: &[u8],
    subs: &[(u16, u16, u8, u8, usize)],
    pool_gap: usize,
) -> Vec<u8> {
    let npad = (path.len() + 3) & !3;
    let table_len = subs.len() * 12;
    let mut pool: Vec<u8> = Vec::new();
    let mut heads: Vec<[u8; 12]> = Vec::new();
    for (idx, &(w, h, flags, bpp, pal)) in subs.iter().enumerate() {
        if pool_gap > 0 && idx > 0 {
            pool.resize(pool.len() + pool_gap, 0xFF);
        }
        let fmt = PixelFormat::from_bpl(bpp).unwrap();
        let main = stride_bytes(w, fmt, StrideRule::Bitmap9Aligned) * h as usize;
        let sec = match flags & 0x1F {
            m @ (2 | 4 | 8) => {
                stride_bytes(
                    w,
                    PixelFormat::from_bpl(m).unwrap(),
                    StrideRule::Bitmap9Aligned,
                ) * h as usize
            }
            _ => 0,
        };
        let pal_bytes = pal * 4;
        let chain = 8 + npad + table_len + pool.len();
        let mut hd = [0u8; 12];
        hd[0..2].copy_from_slice(&w.to_be_bytes());
        hd[2..4].copy_from_slice(&h.to_be_bytes());
        hd[4] = flags;
        hd[5] = bpp;
        hd[6] = (pal - 1) as u8;
        hd[8..12].copy_from_slice(&(chain as u32).to_be_bytes());
        heads.push(hd);
        pool.resize(pool.len() + pal_bytes, 0xAB);
        pool.resize(pool.len() + main + sec, 0x5A);
    }
    let mut v = Vec::new();
    v.extend_from_slice(b"%IKN");
    v.extend_from_slice(&1u16.to_be_bytes());
    v.push(path.len() as u8);
    v.push(subs.len() as u8);
    v.extend_from_slice(path);
    v.resize(8 + npad, 0);
    for hd in &heads {
        v.extend_from_slice(hd);
    }
    v.extend_from_slice(&pool);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_builtin_data_record_shape() {
        // Byte-exact mirror of built-in F rec0 ("data", 732 bytes):
        //   sub0 13x16 4bpp pal8  @ chain 0x24 (table end)
        //   sub1 25x32 4bpp pal6  @ chain 0xC4 (right after sub0's payload)
        //   total = 0x2DC exactly.
        let r = ikn_record(b"data", &[(13, 16, 1, 4, 8), (25, 32, 1, 4, 6)], 0);
        assert_eq!(r.len(), 0x2DC, "fixture must match the real record size");
        let ikn = IknRecord::parse(&r).unwrap();
        assert_eq!(ikn.path, b"data");
        assert_eq!(ikn.subs.len(), 2);
        assert_eq!(ikn.subs[0].payload_at, 0x24);
        assert_eq!(ikn.subs[1].payload_at, 0xC4);
        assert_eq!(ikn.subs[1].pixels.len(), 16 * 32); // stride 16 * H 32
    }

    #[test]
    fn zero_path_and_gaps_and_truncation() {
        // Zero path (built-in E records) parses.
        let r = ikn_record(b"", &[(32, 32, 0, 4, 6)], 0);
        assert_eq!(IknRecord::parse(&r).unwrap().subs.len(), 1);
        // Payload gaps between subs: chain-following still parses.
        let r = ikn_record(b"x", &[(8, 8, 0, 1, 2), (8, 8, 0, 1, 2)], 4);
        assert_eq!(IknRecord::parse(&r).unwrap().subs.len(), 2);
        // Chop bytes off the end: last payload no longer fits -> error.
        let mut short = r.clone();
        let n = short.len();
        short.truncate(n - 4);
        assert!(IknRecord::parse(&short).is_err());
        // Bad magic / version.
        let mut bad = r.clone();
        bad[3] = b'X';
        assert!(IknRecord::parse(&bad).is_err());
        let mut bad = r.clone();
        bad[5] = 2;
        assert!(IknRecord::parse(&bad).is_err());
    }

    #[test]
    fn chain_is_an_offset_not_a_size() {
        let r = ikn_record(b"data", &[(13, 16, 1, 4, 8), (25, 32, 1, 4, 6)], 0);
        let ikn = IknRecord::parse(&r).unwrap();
        // sub1's chain (0xC4) is an offset, not a size: the payload is
        // exactly the rest of the record (24 + 512 bytes).
        assert_eq!(ikn.subs[1].payload_at, 0xC4);
        assert_eq!(
            r.len() - ikn.subs[1].payload_at,
            ikn.subs[1].palette.unwrap().len() + ikn.subs[1].pixels.len()
        );
        // A chain pointing past the end is rejected (sub1 header at 0x18).
        let mut bad = r.clone();
        bad[0x18 + 8..0x18 + 12].copy_from_slice(&0x9000u32.to_be_bytes());
        assert!(IknRecord::parse(&bad).is_err());
    }

    #[test]
    fn rejects_bogus_descriptors() {
        let mut r = ikn_record(b"", &[(8, 8, 0, 4, 2)], 0);
        let t = 8; // sub table start (N=0 -> no path padding)
        r[t + 5] = 24; // bpp 24: rejected (no verified semantics)
        assert!(IknRecord::parse(&r).is_err());
        let mut r = ikn_record(b"", &[(8, 8, 0, 4, 2)], 0);
        r[t + 1] = 0; // zero W (u16BE: low byte is the 8)
        assert!(IknRecord::parse(&r).is_err());
        let mut r = ikn_record(b"", &[(8, 8, 0, 4, 2)], 0);
        r[t + 2..t + 4].copy_from_slice(&0x4000u16.to_be_bytes()); // H too big
        assert!(IknRecord::parse(&r).is_err());
        // flags low-5 = 0x11: not a known plane mode -> corrupt.
        let r = ikn_record(b"", &[(8, 8, 0x11, 4, 2)], 0);
        assert!(IknRecord::parse(&r).is_err());
        // Valid secondary plane (flags 0x02): 2bpp full plane follows.
        let r = ikn_record(b"", &[(8, 8, 0x02, 8, 2)], 0);
        let ikn = IknRecord::parse(&r).unwrap();
        assert_eq!(ikn.subs[0].secondary.map(|s| s.len()), Some(4 * 8));
    }
}
