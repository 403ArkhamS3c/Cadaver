//! Bounds-checked binary reader — the core of Experiment 001.
//!
//! All reads go through [`Reader`], which routes every offset/size computation
//! through [`checked_range`]. The five properties from the project plan (§9)
//! hold by construction:
//!
//! 1. `offset <= buffer_len` — checked before subtraction.
//! 2. `size <= buffer_len - offset` — checked before returning a range.
//! 3. `end = offset + size` — computed only with checked arithmetic.
//! 4. `end <= buffer_len` — consequence of (2) and (3).
//! 5. No integer overflow — `checked_add`/`checked_sub` everywhere; the
//!    module denies any unchecked arithmetic side effects.

#![deny(clippy::arithmetic_side_effects)]

use crate::pe::error::ParseError;

/// Compute a validated half-open byte range `[offset, offset + size)` within a
/// buffer of length `buffer_len`.
///
/// Returns `None` if the range would leave the buffer or overflow `usize`.
///
/// This is the function specified in Experiment 001 (project plan §9):
///
/// ```text
/// property 1: offset <= buffer_len
/// property 2: size   <= buffer_len - offset
/// property 3: end    = offset + size
/// property 4: end    <= buffer_len
/// property 5: no integer overflow
/// ```
pub fn checked_range(buffer_len: usize, offset: usize, size: usize) -> Option<(usize, usize)> {
    // Property 1 + 5: subtract only when offset is within the buffer.
    let remaining = buffer_len.checked_sub(offset)?;

    // Property 2: the requested size must fit in what is left.
    if size > remaining {
        return None;
    }

    // Property 3 + 5: end is computed with checked addition.
    let end = offset.checked_add(size)?;

    // Property 4: holds because size <= remaining == buffer_len - offset.
    debug_assert!(end <= buffer_len);

    Some((offset, end))
}

/// A bounds-checked cursor over a byte slice.
///
/// Every read validates the range first; a failure yields a [`ParseError`]
/// instead of a panic or an out-of-bounds access.
#[derive(Debug, Clone)]
pub struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    pub fn with_position(buf: &'a [u8], pos: usize) -> Result<Self, ParseError> {
        if pos > buf.len() {
            return Err(ParseError::RangeOutOfBounds {
                offset: pos,
                size: 0,
                len: buf.len(),
            });
        }
        Ok(Self { buf, pos })
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    #[allow(dead_code)]
    pub fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }

    /// Read `size` bytes at absolute `offset`, without moving the cursor.
    pub fn slice_at(&self, offset: usize, size: usize) -> Result<&'a [u8], ParseError> {
        let (start, end) = checked_range(self.buf.len(), offset, size).ok_or(if offset
            .checked_add(size)
            .is_none()
        {
            ParseError::RangeOverflow { offset, size }
        } else {
            ParseError::RangeOutOfBounds {
                offset,
                size,
                len: self.buf.len(),
            }
        })?;
        Ok(&self.buf[start..end])
    }

    /// Read `size` bytes at the cursor and advance it.
    pub fn read_bytes(&mut self, size: usize) -> Result<&'a [u8], ParseError> {
        let (start, end) = checked_range(self.buf.len(), self.pos, size).ok_or(if self
            .pos
            .checked_add(size)
            .is_none()
        {
            ParseError::RangeOverflow {
                offset: self.pos,
                size,
            }
        } else {
            ParseError::RangeOutOfBounds {
                offset: self.pos,
                size,
                len: self.buf.len(),
            }
        })?;
        self.pos = end;
        Ok(&self.buf[start..end])
    }

    pub fn read_u8(&mut self) -> Result<u8, ParseError> {
        let b = self.read_bytes(1)?;
        Ok(b[0])
    }

    pub fn read_u16(&mut self) -> Result<u16, ParseError> {
        let b = self.read_bytes(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    pub fn read_u32(&mut self) -> Result<u32, ParseError> {
        let b = self.read_bytes(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_u64(&mut self) -> Result<u64, ParseError> {
        let b = self.read_bytes(8)?;
        let mut a = [0u8; 8];
        a.copy_from_slice(b);
        Ok(u64::from_le_bytes(a))
    }

    /// Read a NUL-padded fixed-size ASCII field (e.g. section names).
    pub fn read_fixed_ascii(&mut self, size: usize) -> Result<String, ParseError> {
        let raw = self.read_bytes(size)?;
        let trimmed: Vec<u8> = raw.iter().copied().take_while(|&c| c != 0).collect();
        String::from_utf8(trimmed).map_err(|_| ParseError::NonAsciiField {
            field: "fixed ASCII field",
        })
    }
}
