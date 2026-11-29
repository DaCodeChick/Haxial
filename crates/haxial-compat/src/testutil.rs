//! Shared test fixtures: byte-exact builders for `%IKN` / `%MSI` records,
//! shaped like the built-in blob data (payload offsets, not sizes;
//! contiguous or gapped pools).

use crate::ink;

/// `%IKN` record builder — see `ink::ikn_record`.
pub fn ikn_record(path: &[u8], subs: &[(u16, u16, u8, u8, usize)], gap: usize) -> Vec<u8> {
    ink::ikn_record(path, subs, gap)
}

/// `%MSI` record builder: 16-byte header (min 1,1), palette (except
/// format 0x20), then rows at the format's aligned stride.
pub fn msi_record(w: u8, h: u8, fmt: u8, pal: u8) -> Vec<u8> {
    let wsize = w as usize;
    let stride = match fmt {
        2 => ((wsize + 15) & !15) >> 2,
        8 => (wsize + 3) & !3,
        0x20 => wsize * 4,
        _ => unreachable!(),
    };
    let mut v: Vec<u8> = vec![b'%', b'M', b'S', b'I', 0x00, 0x01, w, h, 0, 0, 0, 0];
    v.extend_from_slice(&[1, 1, fmt, pal]);
    let pal_len = if fmt == 0x20 {
        0
    } else {
        (pal as usize + 1) * 4
    };
    v.resize(16 + pal_len + stride * h as usize, 0x5A);
    v
}

/// A `[u32 BE count][count x u32 BE offsets]` section wrapper: records are
/// placed contiguously after the table, each directory entry pointing at
/// its record (the real-data shape).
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
