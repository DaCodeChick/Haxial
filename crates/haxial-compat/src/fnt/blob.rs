//! `.fnt` v2 parsing: header, face blocks, glyph rows, glyph pixels.
//!
//! Layout (CONFIRMED on 15/15 samples — 11 corpus files + 4 embedded —
//! via `tools/research/fnt_inspect.py` and the V1 code re-verification):
//!
//! ```text
//! +0x00  4   magic "%FNT"
//! +0x04  2   u16BE version = 2
//! +0x06  1   flag (0 in all samples; parsed, ignored)
//! +0x07  1   face count (1 in all samples)
//! +0x08  4   u32BE total size (equals real size in all 15)
//! +0x0C 12   zero
//! +0x18  1+  font name pstr (len byte + bytes)
//! +0x58  1+  author pstr
//! ...       zero-padded to 0xB8
//! +0xB8 84   face slot: +0x0B u8 face-block count, +0x0C u32BE block
//!             table offset (0x10C in every sample), +0x14 face-name pstr
//! +0x10C..   24-byte face blocks, one per size variant:
//!               +0x00 ascent, +0x01 descent, +0x10 u32BE row count D,
//!               +0x14 u32BE row-table base (blob-relative)
//! +…        per face block: D glyph rows of 16 bytes:
//!               +0x00 u32BE key, +0x04 u32BE pool offset,
//!               +0x08 w, +0x09 h, +0x0A xOff, +0x0B yOff, +0x0C advance
//! +…        1bpp pixel pool: rowBytes = (w+7)>>3 per row, MSB first
//! ```
//!
//! Row selection implements `inkBlitCore` exactly: direct index below
//! 0x100, key binary search in `[0x100, D)`, missing/zero-advance rows
//! fall back to the dedicated **row 26** missing-glyph slot (code point
//! 0x0A is exempt from the fallback).

use crate::Result;
use crate::bitmap::{BitmapData, BitmapFormat, StrideRule};

/// Header length (also the face-slot offset — the slot begins right
/// after the fixed header).
pub const HEADER_LEN: usize = 0xB8;
/// Blob-relative start of the (single) face slot; equal to
/// [`HEADER_LEN`] by layout.
pub const FACE_SLOT_OFFSET: usize = 0xB8;
/// Face slot length (0xB8..0x10C): count byte at slot+0x0B, block-table
/// offset at slot+0x0C, face-name pstr at slot+0x14.
pub const FACE_SLOT_LEN: usize = 84;
/// The dedicated missing-glyph row index (blob docs: "row 26").
pub const DEFAULT_ROW: usize = 26;

/// A parsed, validated `.fnt` blob (file bytes or embedded blob).
#[derive(Debug)]
pub struct FontFile<'a> {
    blob: &'a [u8],
    faces: Vec<Face<'a>>,
}

/// One 24-byte face block = one size variant.
#[derive(Debug, Clone, Copy)]
pub struct Face<'a> {
    /// Face block +0x00: ascent above the baseline.
    pub ascent: u8,
    /// Face block +0x01: descent below the baseline.
    pub descent: u8,
    /// Row count `D`.
    pub rows: usize,
    /// Blob-relative offset of the row table.
    pub row_base: usize,
    blob: &'a [u8],
}

/// A decoded 16-byte glyph row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphRow {
    /// Character key (BE u32). Below 0x100 it equals the row index; at
    /// 0x100+ it is the codepoint found by key search.
    pub key: u32,
    /// Pixel-pool offset, **blob-absolute** (verified: `pixels = blob +
    /// pool_off`, not pool-relative).
    pub pool_off: u32,
    /// Ink width in pixels (row +0x08); row stride is `(w+7)>>3`.
    pub width: u8,
    /// Ink height in rows (row +0x09).
    pub height: u8,
    /// Draw offset from the pen position (row +0x0A, signed).
    pub x_off: i8,
    /// Draw offset from the baseline (row +0x0B, signed).
    pub y_off: i8,
    /// Pen advance (row +0x0C). A zero-advance row triggers the row-26
    /// fallback in rendering (cp 0x0A exempt).
    pub advance: u8,
}

/// A glyph with its decoded pixel block (1bpp packed, no palette: a
/// *mask*, see [`BitmapData::mask_at`]).
#[derive(Debug, Clone)]
pub struct Glyph<'a> {
    /// The selected row descriptor (selection rules: [`Face::row_for_render`]).
    pub row: GlyphRow,
    /// The decoded pixel block, exact `rowBytes × height` extent. No
    /// palette exists — this is a 1bpp ink mask, not indexed data.
    pub data: BitmapData<'a>,
}

impl<'a> FontFile<'a> {
    /// Parse a complete font blob. `blob` must be exactly one font (the
    /// whole file / the whole embedded blob).
    ///
    /// # Errors
    ///
    /// Truncation, bad magic/version/face count, a declared-size
    /// mismatch, or an out-of-range block/row table.
    pub fn parse(blob: &'a [u8]) -> Result<Self> {
        if blob.len() < HEADER_LEN + FACE_SLOT_LEN {
            return Err(crate::Error::FontTruncated {
                at: 0,
                need: HEADER_LEN + FACE_SLOT_LEN,
                have: blob.len(),
            });
        }
        if &blob[0..4] != b"%FNT" {
            return Err(crate::Error::BadMagic {
                field: "FNT",
                found: blob[0..4].try_into().unwrap(),
            });
        }
        let ver = u16::from_be_bytes([blob[4], blob[5]]);
        if ver != 2 {
            return Err(crate::Error::FontVersion(ver));
        }
        let face_count = blob[7];
        if face_count != 1 {
            return Err(crate::Error::UnsupportedFaceCount(face_count));
        }
        let declared = u32::from_be_bytes(blob[8..12].try_into().unwrap()) as usize;
        if declared != blob.len() {
            return Err(crate::Error::FontSizeMismatch {
                declared,
                actual: blob.len(),
            });
        }
        // Face slot (single face slot supported; the *blocks* inside it
        // are multi-size).
        let slot = FACE_SLOT_OFFSET;
        let block_count = blob[slot + 0x0B] as usize;
        let table = u32::from_be_bytes(blob[slot + 0x0C..slot + 0x10].try_into().unwrap()) as usize;
        if block_count == 0 {
            return Err(crate::Error::FontShape("zero face blocks"));
        }
        if table
            .checked_add(block_count * 24)
            .is_none_or(|end| end > blob.len())
        {
            return Err(crate::Error::FontShape("face block table past end"));
        }
        let mut faces = Vec::with_capacity(block_count);
        for k in 0..block_count {
            let b = table + k * 24;
            let rows = u32::from_be_bytes(blob[b + 0x10..b + 0x14].try_into().unwrap()) as usize;
            let row_base =
                u32::from_be_bytes(blob[b + 0x14..b + 0x18].try_into().unwrap()) as usize;
            if rows < DEFAULT_ROW + 1 {
                return Err(crate::Error::FontShape(
                    "row table shorter than the default row",
                ));
            }
            if row_base
                .checked_add(rows * 16)
                .is_none_or(|end| end > blob.len())
            {
                return Err(crate::Error::FontShape("row table past end"));
            }
            faces.push(Face {
                ascent: blob[b],
                descent: blob[b + 1],
                rows,
                row_base,
                blob,
            });
        }
        Ok(Self { blob, faces })
    }

    /// All decoded face blocks (one per size variant). A single face
    /// *slot* may declare several blocks (Mjolnir has two size
    /// variants), hence blocks ≠ slots here.
    pub fn faces(&self) -> &[Face<'a>] {
        &self.faces
    }

    /// The default (first) face.
    pub fn default_face(&self) -> Option<&Face<'a>> {
        self.faces.first()
    }

    /// Legacy face-size selection (`fntParseFace` tail): walk the face
    /// blocks and take the first with `ascent >= req_height`; if none
    /// qualifies, the last block is used.
    pub fn face_for_height(&self, req_height: u8) -> Option<&Face<'a>> {
        self.faces
            .iter()
            .find(|f| f.ascent >= req_height)
            .or_else(|| self.faces.last())
    }

    /// Font name pstr at +0x18 (raw bytes, may be empty).
    pub fn name(&self) -> &'a [u8] {
        pstr(self.blob, 0x18)
    }

    /// Author pstr at +0x58.
    pub fn author(&self) -> &'a [u8] {
        pstr(self.blob, 0x58)
    }
}

fn pstr(blob: &[u8], at: usize) -> &[u8] {
    let Some(&len) = blob.get(at) else {
        return &[];
    };
    let end = (at + 1 + len as usize).min(blob.len());
    &blob[at + 1..end]
}

impl<'a> Face<'a> {
    /// Line height = ascent + descent (legacy `fontRecHeight`).
    #[inline]
    pub fn line_height(&self) -> u16 {
        self.ascent as u16 + self.descent as u16
    }

    /// Raw row by index (no selection logic).
    pub fn row_raw(&self, index: usize) -> Option<GlyphRow> {
        if index >= self.rows {
            return None;
        }
        let r = self.row_base + index * 16;
        let d = self.blob.get(r..r + 16)?;
        Some(GlyphRow {
            key: u32::from_be_bytes(d[0..4].try_into().unwrap()),
            pool_off: u32::from_be_bytes(d[4..8].try_into().unwrap()),
            width: d[8],
            height: d[9],
            x_off: d[10] as i8,
            y_off: d[11] as i8,
            advance: d[12],
        })
    }

    /// The row used for rendering `cp`, implementing the legacy selection
    /// exactly:
    /// - `cp < 0x100`: direct index;
    /// - `cp >= 0x100`: exact-key binary search over `[0x100, rows)`;
    /// - a missing row, or a zero-advance row (`cp == 0x0A` exempt),
    ///   falls back to [`DEFAULT_ROW`]. A selected row whose *pixel
    ///   block* is invalid still resolves here; [`Self::glyph`] then
    ///   yields `None` (nothing drawn) — the legacy string-abort quirk
    ///   is deliberately not reproduced.
    pub fn row_for_render(&self, cp: u32) -> Option<GlyphRow> {
        let sel = if cp < 0x100 {
            self.row_raw(cp as usize)
        } else {
            self.search_row(cp)
        };
        match sel {
            Some(r) if r.advance != 0 || cp == 0x0A => Some(r),
            _ => self.fallback_row(cp),
        }
    }

    /// The glyph to draw for `cp`, or `None` when nothing is drawn.
    ///
    /// Note on a legacy quirk: `inkBlitCore` guards the pixel block with
    /// `poolOff + w*h <= size` (uses `w*h`, not `rowBytes*h`) and *aborts
    /// the whole string* when the guard fails. We use the correct exact
    /// bounds for decoding and treat an out-of-range block like the
    /// missing glyph. Whether to reproduce the string-abort (and the
    /// too-small guard window) is an S3.2 renderer decision; the
    /// difference is only observable on corrupt fonts.
    pub fn glyph(&self, cp: u32) -> Option<Glyph<'a>> {
        let row = self.row_for_render(cp)?;
        Self::glyph_from_row(row, self.blob)
    }

    /// Decode the raw row at table `index` (0..rows), without the
    /// missing-glyph fallback of [`Self::glyph`]. For full-table sweeps
    /// (font debugging, renderer pre-baking).
    pub fn glyph_at(&self, index: usize) -> Option<Glyph<'a>> {
        let row = self.row_raw(index)?;
        Self::glyph_from_row(row, self.blob)
    }

    /// Build a glyph from a row descriptor: empty rows (zero width or
    /// height, no pool data) and out-of-range pixel blocks yield `None`.
    fn glyph_from_row(row: GlyphRow, blob: &'a [u8]) -> Option<Glyph<'a>> {
        if row.width == 0 || row.height == 0 || row.pool_off == 0 {
            return None;
        }
        let start = row.pool_off as usize;
        let len = (row.width as usize).div_ceil(8) * row.height as usize;
        let pixels = blob.get(start..start.checked_add(len)?)?;
        let data = BitmapData::new(
            row.width as u16,
            row.height as u16,
            BitmapFormat::Bpp1,
            StrideRule::Packed,
            None,
            pixels,
        )
        .ok()?;
        Some(Glyph { row, data })
    }

    /// Exact-key binary search over rows `[0x100, rows)`, mirroring
    /// `fontGlyphSearch`. Unresolved compat detail: the legacy search's
    /// not-found convention (pure failure vs. insertion point) is not
    /// pinned; all sampled tables are gap-free so both coincide. We
    /// return only exact key matches; anything else triggers the row-26
    /// fallback.
    fn search_row(&self, cp: u32) -> Option<GlyphRow> {
        if self.rows <= 0x100 {
            return None;
        }
        let (mut lo, mut hi) = (0x100usize, self.rows);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let r = self.row_raw(mid)?;
            match r.key.cmp(&cp) {
                core::cmp::Ordering::Less => lo = mid + 1,
                core::cmp::Ordering::Greater => hi = mid,
                core::cmp::Ordering::Equal => return Some(r),
            }
        }
        None
    }

    /// Row 26 fallback, unless `cp` itself *is* the fallback row.
    fn fallback_row(&self, cp: u32) -> Option<GlyphRow> {
        if cp == DEFAULT_ROW as u32 {
            return None; // no recursive fallback
        }
        let r = self.row_raw(DEFAULT_ROW)?;
        // If even row 26 is blank, nothing is drawn.
        if r.advance == 0 || r.pool_off == 0 {
            return None;
        }
        Some(r)
    }
}

/// Shared test fixture: build a synthetic 1-face font with `rows` rows,
/// each a 3×3 advance-4 glyph (rows 0x0A excepted). Pool offsets are
/// **blob-absolute** (matching the legacy `poolOff + w*h <= size`
/// guard); a 1-byte pad keeps every real offset nonzero. Lives outside
/// `mod tests` so the measure module can reuse it.
#[cfg(test)]
pub(crate) fn synth_font(rows: usize) -> Vec<u8> {
    let table = 0x10Cusize;
    let row_base = table + 24; // one face block
    let mut b = vec![0u8; row_base];
    b[0..4].copy_from_slice(b"%FNT");
    b[4..6].copy_from_slice(&2u16.to_be_bytes());
    b[7] = 1; // face count
    b[0x18] = 4;
    b[0x19..0x1D].copy_from_slice(b"Test");
    b[0x58] = 6;
    b[0x59..0x5F].copy_from_slice(b"Haxial");
    let slot = FACE_SLOT_OFFSET;
    b[slot + 0x0B] = 1; // one face block
    b[slot + 0x0C..slot + 0x10].copy_from_slice(&(table as u32).to_be_bytes());
    b[table] = 12; // ascent
    b[table + 1] = 3; // descent
    b[table + 0x10..table + 0x14].copy_from_slice(&(rows as u32).to_be_bytes());
    b[table + 0x14..table + 0x18].copy_from_slice(&(row_base as u32).to_be_bytes());
    b.resize(row_base + rows * 16, 0);
    let pool_abs = row_base + rows * 16;
    let mut pool: Vec<u8> = vec![0u8];
    for i in 0..rows {
        let r = row_base + i * 16;
        b[r..r + 4].copy_from_slice(&(i as u32).to_be_bytes()); // key == row idx
        if i != 0x0A {
            let off = (pool_abs + pool.len()) as u32;
            b[r + 4..r + 8].copy_from_slice(&off.to_be_bytes());
            b[r + 8] = 3;
            b[r + 9] = 3;
            b[r + 0x0C] = 4;
            pool.extend_from_slice(&[0b1110_0000, 0b1010_0000, 0b1110_0000]);
        }
    }
    b.extend_from_slice(&pool);
    let n = b.len();
    b[8..12].copy_from_slice(&(n as u32).to_be_bytes());
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synth(rows: usize) -> Vec<u8> {
        super::synth_font(rows)
    }

    #[test]
    fn parses_synthetic_font() {
        let b = synth(0x120);
        let f = FontFile::parse(&b).unwrap();
        assert_eq!(f.name(), b"Test");
        assert_eq!(f.author(), b"Haxial");
        let face = f.default_face().unwrap();
        assert_eq!((face.ascent, face.descent, face.line_height()), (12, 3, 15));
        assert_eq!(face.rows, 0x120);
    }

    #[test]
    fn rejects_malformed_headers() {
        // Truncated.
        assert!(FontFile::parse(&[0u8; 10]).is_err());
        // Bad magic.
        let mut b = synth(0x120);
        b[3] = b'X';
        assert!(FontFile::parse(&b).is_err());
        // Version.
        let mut b = synth(0x120);
        b[5] = 3;
        assert!(FontFile::parse(&b).is_err());
        // Size field mismatch (the exact-size invariant of all 15 samples).
        let mut b = synth(0x120);
        let n = b.len();
        b[8..12].copy_from_slice(&((n + 1) as u32).to_be_bytes());
        assert!(FontFile::parse(&b).is_err());
        // Row table extending past the blob.
        let mut b = synth(0x120);
        let tb = 0x10C;
        b[tb + 0x10..tb + 0x14].copy_from_slice(&0xFFFFu32.to_be_bytes());
        assert!(FontFile::parse(&b).is_err());
    }

    #[test]
    fn face_height_selection() {
        // Two face blocks, contiguous at the block-table offset (the
        // layout real fonts use): ascents 12 and 15, row tables elsewhere.
        let mut b = vec![0u8; 0x200];
        b[0..4].copy_from_slice(b"%FNT");
        b[4..6].copy_from_slice(&2u16.to_be_bytes());
        b[7] = 1;
        b[FACE_SLOT_OFFSET + 0x0B] = 2;
        b[FACE_SLOT_OFFSET + 0x0C..FACE_SLOT_OFFSET + 0x10]
            .copy_from_slice(&0x10Cu32.to_be_bytes());
        let block = |b: &mut Vec<u8>, asc, desc, base: u32| {
            let mut e = vec![0u8; 24];
            e[0] = asc;
            e[1] = desc;
            e[0x10..0x14].copy_from_slice(&27u32.to_be_bytes());
            e[0x14..0x18].copy_from_slice(&base.to_be_bytes());
            b.extend_from_slice(&e);
        };
        // Truncate padding to place blocks exactly at 0x10C/0x124.
        b.truncate(0x10C);
        block(&mut b, 12, 3, 0x200);
        block(&mut b, 15, 4, 0x3C0);
        b.resize(0x3C0 + 27 * 16, 0);
        let new_len = b.len() as u32;
        b[8..12].copy_from_slice(&new_len.to_be_bytes());
        let f = FontFile::parse(&b).unwrap();
        assert_eq!(f.faces().len(), 2);
        // first with ascent >= request
        assert_eq!(f.face_for_height(1).unwrap().ascent, 12);
        assert_eq!(f.face_for_height(13).unwrap().ascent, 15);
        // above all ascents -> last block
        assert_eq!(f.face_for_height(99).unwrap().ascent, 15);
    }

    #[test]
    fn row_selection_matches_legacy() {
        let b = synth(0x120);
        let f = FontFile::parse(&b).unwrap();
        let face = f.default_face().unwrap();
        // direct index below 0x100
        let r = face.row_for_render('A' as u32).unwrap();
        assert_eq!(r.key, 'A' as u32);
        // exact search above 0x100
        let r = face.row_for_render(0x110).unwrap();
        assert_eq!(r.key, 0x110);
        // missing code point (table has keys 0..0x11F) -> row 26 fallback
        let r = face.row_for_render(0x1FF).unwrap();
        assert_eq!(r.key, DEFAULT_ROW as u32);
        // newline is exempt from the blank-row fallback: row 0x0A exists
        // with advance 0 / poolOff 0 and must be selected as-is (draws
        // nothing, but is not replaced by row 26).
        let nl = face
            .row_for_render(0x0A)
            .expect("newline row must not fall back");
        assert_eq!(nl.key, 0x0A);
        assert_eq!(nl.advance, 0);
        // glyph decode: 3x3, MSB-first packed. Row 0 = 1110_0000 -> the
        // first THREE pixels are ink (bits 7..5), the rest transparent.
        let g = face.glyph('A' as u32).unwrap();
        assert_eq!((g.data.width(), g.data.height()), (3, 3));
        assert_eq!(g.data.mask_at(0, 0), Some(true));
        assert_eq!(g.data.mask_at(1, 0), Some(true));
        assert_eq!(g.data.mask_at(2, 0), Some(true));
        assert_eq!(g.data.mask_at(0, 1), Some(true));
        assert_eq!(g.data.mask_at(1, 1), Some(false));
        assert_eq!(g.data.mask_at(2, 1), Some(true));
        // newline glyph: blank row -> no pixels -> None (draws nothing)
        assert!(face.glyph(0x0A).is_none());
        // missing code point falls back to the row-26 glyph (it is drawn,
        // not skipped) — and never panics, however far out of range.
        let g = face.glyph(0xFFFF_FFFF).expect("fallback glyph must exist");
        assert_eq!(g.row.key, DEFAULT_ROW as u32);
    }
}
