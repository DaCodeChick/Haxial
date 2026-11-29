//! Bounds-checked byte reader.
//!
//! Every multi-byte read is range-validated; malformed or truncated input
//! yields [`Error::Eof`] (or a shape error), never a panic and never an
//! out-of-bounds read. All legacy file formats store multi-byte integers
//! big-endian, except the explicitly documented D-section color words and the
//! `%FNT` glyph-pixel bit order (see those format modules).

use crate::Error;

/// Cursor-based reader over an immutable byte slice.
#[derive(Debug, Clone)]
pub struct ByteReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> ByteReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// Current cursor position (offset from the start of the slice).
    #[inline]
    pub fn pos(&self) -> usize {
        self.pos
    }

    /// Bytes left between the cursor and the end of the slice.
    #[inline]
    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    fn take_n(&mut self, n: usize) -> Result<&'a [u8], Error> {
        if self.remaining() < n {
            return Err(Error::Eof {
                at: self.pos,
                need: n,
                have: self.remaining(),
            });
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    pub fn u8(&mut self) -> Result<u8, Error> {
        Ok(self.take_n(1)?[0])
    }

    pub fn u16_be(&mut self) -> Result<u16, Error> {
        let s = self.take_n(2)?;
        Ok(u16::from_be_bytes([s[0], s[1]]))
    }

    pub fn u32_be(&mut self) -> Result<u32, Error> {
        let s = self.take_n(4)?;
        Ok(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
    }

    /// Little-endian u32 (used only by explicitly LE fields, e.g. D-section
    /// color words stored as `0x00BBGGRR`).
    pub fn u32_le(&mut self) -> Result<u32, Error> {
        let s = self.take_n(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        self.take_n(n)
    }

    pub fn skip(&mut self, n: usize) -> Result<(), Error> {
        self.take_n(n)?;
        Ok(())
    }

    /// Absolute, bounds-checked slice at `offset` (cursor untouched).
    pub fn slice_at(&self, offset: usize, len: usize) -> Result<&'a [u8], Error> {
        let end = offset.checked_add(len).ok_or(Error::OutOfBounds {
            region: "checked slice (overflow)",
            offset,
        })?;
        if offset > self.data.len() || end > self.data.len() {
            return Err(Error::Eof {
                at: offset,
                need: len,
                have: self.data.len().saturating_sub(offset),
            });
        }
        Ok(&self.data[offset..end])
    }

    /// Remaining unconsumed bytes (for exact-consumption assertions).
    pub fn rest(&self) -> &'a [u8] {
        &self.data[self.pos..]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_multibyte_be_and_le() {
        let data = [0x12u8, 0x34, 0x12, 0x00, 0x00, 0x00, 0x78, 0x56, 0x34, 0x12];
        let mut r = ByteReader::new(&data);
        assert_eq!(r.u16_be().unwrap(), 0x1234);
        assert_eq!(r.u32_be().unwrap(), 0x1200_0000);
        assert_eq!(r.u32_le().unwrap(), 0x1234_5678); // LE read of 78 56 34 12
        assert_eq!(r.remaining(), 0);
    }

    #[test]
    fn truncation_yields_error_not_panic() {
        let data = [0x01u8, 0x02];
        let mut r = ByteReader::new(&data);
        assert!(r.u16_be().is_ok());
        assert!(matches!(
            r.u32_be(),
            Err(Error::Eof {
                at: 2,
                need: 4,
                have: 0
            })
        ));
        assert!(matches!(r.take(1), Err(Error::Eof { .. })));
    }

    #[test]
    fn slice_at_bounds() {
        let data = [0u8; 8];
        let r = ByteReader::new(&data);
        assert_eq!(r.slice_at(4, 4).unwrap().len(), 4);
        assert!(r.slice_at(6, 4).is_err());
        assert!(r.slice_at(usize::MAX, 4).is_err()); // overflow guarded
    }
}
