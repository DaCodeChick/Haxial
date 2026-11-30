//! Shared test fixtures: byte-exact builders for `%IKN` / `%MSI` records
//! and section wrappers, shaped like the built-in blob data (payload
//! offsets, not sizes; contiguous or gapped pools).

#![cfg(test)]

use crate::bitmap::{BitmapFormat, StrideRule, stride_bytes};

/// `%IKN` record builder: `subs` are `(W, H, flags, bpp, palette_count)`;
/// `gap` inserts dead bytes between pool payloads (gapped-pool shape).
pub fn ikn_record(path: &[u8], subs: &[(u16, u16, u8, u8, usize)], gap: usize) -> Vec<u8> {
    let npad = (path.len() + 3) & !3;
    let table_len = subs.len() * 12;
    let mut pool: Vec<u8> = Vec::new();
    let mut heads: Vec<[u8; 12]> = Vec::new();
    for (idx, &(w, h, flags, bpp, pal)) in subs.iter().enumerate() {
        if gap > 0 && idx > 0 {
            pool.resize(pool.len() + gap, 0xFF);
        }
        let fmt = BitmapFormat::try_from(bpp).unwrap();
        let main = stride_bytes(w, fmt, StrideRule::Aligned4) * h as usize;
        let sec = match flags & 0x1F {
            m @ (2 | 4 | 8) => {
                let sf = BitmapFormat::try_from(m).unwrap();
                stride_bytes(w, sf, StrideRule::Aligned4) * h as usize
            }
            _ => 0,
        };
        let pal_bytes = pal * 4;
        // Payload offset is RECORD-relative: table end + pool position.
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

/// `%MSI` record builder: 16-byte header, palette (except ARGB32), then
/// rows at the format's aligned stride.
pub fn msi_record(w: u8, h: u8, fmt: u8, pal: usize) -> Vec<u8> {
    let wsize = w as usize;
    let stride = match fmt {
        2 => ((wsize + 15) & !15) >> 2,
        8 => (wsize + 3) & !3,
        0x20 => wsize * 4,
        _ => unreachable!("fixture format byte must be 2/8/0x20"),
    };
    let mut v: Vec<u8> = vec![b'%', b'M', b'S', b'I', 0x00, 0x01, w, h, 0, 0, 0, 0];
    v.extend_from_slice(&[1, 1, fmt, pal.saturating_sub(1) as u8]);
    let pal_len = if fmt == 0x20 { 0 } else { pal * 4 };
    v.resize(16 + pal_len + stride * h as usize, 0x5A);
    v
}

/// A `[u32 BE count][count × u32 BE offsets]` section wrapper: records
/// are placed contiguously after the table, each directory entry pointing
/// at its record (the real-data shape).
pub fn dir_section(records: &[Vec<u8>]) -> Vec<u8> {
    let mut v: Vec<u8> = Vec::new();
    v.extend_from_slice(&(records.len() as u32).to_be_bytes());
    let table_end = 4 + records.len() * 4;
    let mut off = table_end;
    let mut offs = Vec::new();
    for r in records {
        offs.push(off);
        off += r.len();
    }
    for o in offs {
        v.extend_from_slice(&(o as u32).to_be_bytes());
    }
    for r in records {
        v.extend_from_slice(r);
    }
    v
}
