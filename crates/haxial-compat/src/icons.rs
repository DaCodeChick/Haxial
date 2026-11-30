//! `%IKN` icon/mask records (F section, and v2 E section).
//!
//! Layout (CONFIRMED via the built-in blob raw walk — F rec0 "data"
//! decodes byte-exact: sub0 payload at chain 0x24 = right after the
//! 2×12 table, sub1 at chain 0xC4 = right after sub0's payload, record
//! end exact):
//!
//! ```text
//! +0x00  4   magic "%IKN"
//! +0x04  2   u16 BE version (must be 1)
//! +0x06  1   N  = path length (0 allowed)
//! +0x07  1   M  = image sub-record count
//! +0x08  N   path bytes, zero-padded so the sub-record table starts at
//!            8 + ((N+3)&~3)
//! +…     M × 12-byte sub-record headers (contiguous table)
//! +…     payload pool
//! ```
//!
//! Each 12-byte sub-record header:
//!
//! ```text
//! +0  u16BE W      +4  u8 flags (low 5 bits = secondary plane mode:
//! +2  u16BE H          0/1 none, 2/4/8 full plane follows; else corrupt)
//! +6  u8 pal-1     +5  u8 main bpp (1/2/4/8)
//! +8  u32BE payload offset, RECORD-relative (validated as
//!       `offset + payload_size <= record slice`, not as a size)
//! ```
//!
//! The payload at the declared offset is: palette (count×4,
//! `[00RRGGBB]`), then main rows (aligned stride × H), then the optional
//! secondary plane. Palette-before-pixels follows the C/E blob
//! convention (code-confirmed there; the `%IKN` blit path shares the
//! decode lineage).
//!
//! Deliberate strictness (all *unobservable on real data*):
//! - The validation window is the record *slice* (section remainder),
//!   exactly like the oracle tool: E-section records may declare
//!   payloads reaching into neighboring records (observed: built-in E
//!   rec1), and per-record extents are otherwise unpinned by the format.
//! - bpp 24: the oracle tool's size formula for it is a Python
//!   precedence artifact (`& ~3 * H`) and **zero** 24bpp records exist
//!   anywhere (corpus + built-in). No verified semantics ⇒ reject, don't
//!   guess ([`crate::Error::Format`]).
//! - Pixel bit order: GDI-DIB conventions (MSB first, high nibble
//!   first), consistent with the 4-byte-aligned row stride. Empirically
//!   indistinguishable on sampled icons; revisit only if a rendering
//!   baseline disagrees.

use crate::Result;
use crate::bitmap::{BitmapData, BitmapFormat, SecondaryPlane, StrideRule, stride_bytes};

/// One decoded image sub-record inside an `%IKN` record. Fields are the
/// raw decoded header + byte ranges; [`Self::bitmap_data`] assembles the
/// main plane when pixel semantics are needed.
#[derive(Debug, Clone)]
pub struct IconImage<'a> {
    pub width: u16,
    pub height: u16,
    /// Raw flags byte (low 5 bits = secondary plane mode, validated).
    pub flags: u8,
    pub format: BitmapFormat,
    /// Indexed formats always carry the palette in `%IKN` payloads.
    pub palette: Option<&'a [u8]>,
    /// Main pixel plane: `stride(Aligned4) × height` bytes.
    pub pixels: &'a [u8],
    /// Full-height secondary (shadow) plane, declared by flags low-5
    /// bits = 2/4/8. Never observed in real data — kept for reader
    /// fidelity.
    pub secondary: Option<&'a [u8]>,
    /// Where the payload was found (record-relative), for tooling.
    pub payload_at: usize,
}

impl<'a> IconImage<'a> {
    /// Assemble the main plane for pixel-semantics access. Always
    /// succeeds: `parse` guaranteed exact lengths when splitting.
    pub fn bitmap_data(&self) -> BitmapData<'a> {
        BitmapData::new(
            self.width,
            self.height,
            self.format,
            StrideRule::Aligned4,
            self.palette,
            self.pixels,
        )
        .expect("sub-record split was validated at parse time")
    }
}

/// A parsed `%IKN` record.
#[derive(Debug, Clone)]
pub struct Icon<'a> {
    /// Raw path bytes (may be empty; may contain `/`-style directory
    /// prefixes — the field is display metadata, not a lookup key).
    pub path: &'a [u8],
    pub images: Vec<IconImage<'a>>,
}

impl<'a> Icon<'a> {
    /// Parse an `%IKN` record. `data` is the record *plus* everything
    /// after it in its section (the validation window is the section
    /// remainder — see module docs). Section walkers pass
    /// `&section[off..]`.
    ///
    /// # Errors
    ///
    /// Bad magic/version, a sub-table extending past the window,
    /// implausible dimensions, an invalid secondary-plane mode, an
    /// unsupported bpp byte, or a payload that does not fit the window.
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        if data.len() < 8 {
            return Err(crate::Error::IconShape("record shorter than 8 bytes"));
        }
        if &data[0..4] != b"%IKN" {
            return Err(crate::Error::BadMagic {
                field: "%IKN",
                found: data[0..4].try_into().unwrap(),
            });
        }
        let ver = u16::from_be_bytes([data[4], data[5]]);
        if ver != 1 {
            return Err(crate::Error::IconVersion(ver));
        }
        let n = data[6] as usize;
        let m = data[7] as usize;
        let npad = (n + 3) & !3;
        let table = 8 + npad;
        if data.len() < table + m * 12 {
            return Err(crate::Error::IconShape("path/sub table past record"));
        }
        let path = &data[8..8 + n];
        let mut images = Vec::with_capacity(m);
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
                return Err(crate::Error::IconShape("implausible W/H"));
            }
            let secondary_mode = SecondaryPlane::from_ikn_flags(flags)
                .map_err(|_| crate::Error::IconShape("bad secondary plane mode"))?;
            // bpp 24 rejected via the TryFrom contract: see module docs.
            let format = BitmapFormat::try_from(bpp).map_err(crate::Error::Format)?;
            let main_len = stride_bytes(w, format, StrideRule::Aligned4) * h as usize;
            let sec_len = secondary_mode
                .plane_bytes(w, h, StrideRule::Aligned4)
                .unwrap_or(0);
            // Indexed formats always carry the palette in %IKN.
            let pal_bytes = pal_len * 4;
            let need = pal_bytes + main_len + sec_len;
            let end = chain
                .checked_add(need)
                .filter(|e| *e <= data.len())
                .ok_or(crate::Error::IconPayloadPastRecord { sub: i })?;
            let payload = &data[chain..end];
            let palette = &payload[..pal_bytes];
            let pixels = &payload[pal_bytes..pal_bytes + main_len];
            let secondary = (sec_len > 0).then_some(&payload[pal_bytes + main_len..]);
            images.push(IconImage {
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
        Ok(Icon { path, images })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::ikn_record;

    #[test]
    fn parses_builtin_data_record_shape() {
        // Byte-exact mirror of built-in F rec0 ("data", 732 bytes):
        //   sub0 13x16 4bpp pal8  @ chain 0x24 (table end)
        //   sub1 25x32 4bpp pal6  @ chain 0xC4 (right after sub0 payload)
        //   total = 0x2DC exactly.
        let r = ikn_record(b"data", &[(13, 16, 1, 4, 8), (25, 32, 1, 4, 6)], 0);
        assert_eq!(r.len(), 0x2DC, "fixture must match the real record size");
        let ikn = Icon::parse(&r).unwrap();
        assert_eq!(ikn.path, b"data");
        assert_eq!(ikn.images.len(), 2);
        assert_eq!(ikn.images[0].payload_at, 0x24);
        assert_eq!(ikn.images[1].payload_at, 0xC4);
        assert_eq!(ikn.images[1].pixels.len(), 16 * 32); // stride 16 * H 32
        // The assembled view sees the same plane, stride-aware.
        let img = ikn.images[1].bitmap_data();
        assert_eq!(img.stride(), 16);
        assert_eq!(img.pixel_bytes().len(), 16 * 32);
    }

    #[test]
    fn zero_path_and_gaps_and_truncation() {
        // Zero path (built-in E records) parses.
        let r = ikn_record(b"", &[(32, 32, 0, 4, 6)], 0);
        assert_eq!(Icon::parse(&r).unwrap().images.len(), 1);
        // Payload gaps between subs: chain-following still parses.
        let r = ikn_record(b"x", &[(8, 8, 0, 1, 2), (8, 8, 0, 1, 2)], 4);
        assert_eq!(Icon::parse(&r).unwrap().images.len(), 2);
        // Chop bytes off the end: last payload no longer fits -> error.
        let mut short = r.clone();
        let n = short.len();
        short.truncate(n - 4);
        assert!(Icon::parse(&short).is_err());
        // Bad magic / version.
        let mut bad = r.clone();
        bad[3] = b'X';
        assert!(Icon::parse(&bad).is_err());
        let mut bad = r.clone();
        bad[5] = 2;
        assert!(Icon::parse(&bad).is_err());
    }

    #[test]
    fn chain_is_an_offset_not_a_size() {
        let r = ikn_record(b"data", &[(13, 16, 1, 4, 8), (25, 32, 1, 4, 6)], 0);
        let ikn = Icon::parse(&r).unwrap();
        // sub1's chain (0xC4) is an offset, not a size: the payload is
        // exactly the rest of the record (24 + 512 bytes).
        assert_eq!(ikn.images[1].payload_at, 0xC4);
        assert_eq!(
            r.len() - ikn.images[1].payload_at,
            ikn.images[1].palette.unwrap().len() + ikn.images[1].pixels.len()
        );
        // A chain pointing past the end is rejected (sub1 header at 0x18).
        let mut bad = r.clone();
        bad[0x18 + 8..0x18 + 12].copy_from_slice(&0x9000u32.to_be_bytes());
        assert!(Icon::parse(&bad).is_err());
    }

    #[test]
    fn rejects_bogus_descriptors() {
        let mut r = ikn_record(b"", &[(8, 8, 0, 4, 2)], 0);
        let t = 8; // sub table start (N=0 -> no path padding)
        r[t + 5] = 24; // bpp 24: rejected (no verified semantics)
        assert!(Icon::parse(&r).is_err());
        let mut r = ikn_record(b"", &[(8, 8, 0, 4, 2)], 0);
        r[t + 1] = 0; // zero W (u16BE: low byte is the 8)
        assert!(Icon::parse(&r).is_err());
        let mut r = ikn_record(b"", &[(8, 8, 0, 4, 2)], 0);
        r[t + 2..t + 4].copy_from_slice(&0x4000u16.to_be_bytes()); // H too big
        assert!(Icon::parse(&r).is_err());
        // flags low-5 = 0x11: not a known plane mode -> corrupt (this is
        // where the %IKN mask (0x1F) differs from the C mask (0x0F)).
        let r = ikn_record(b"", &[(8, 8, 0x11, 4, 2)], 0);
        assert!(Icon::parse(&r).is_err());
        // Valid secondary plane (flags 0x02): 2bpp full plane follows.
        let r = ikn_record(b"", &[(8, 8, 0x02, 8, 2)], 0);
        let ikn = Icon::parse(&r).unwrap();
        assert_eq!(ikn.images[0].secondary.map(|s| s.len()), Some(4 * 8));
    }
}
