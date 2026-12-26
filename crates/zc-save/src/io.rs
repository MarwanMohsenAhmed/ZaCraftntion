//! Safe, panic-free binary cursor and writer helpers with strict bounds and cap checks.

use crate::types::SaveError;

/// Bounds-checked little-endian binary reader over an immutable byte slice.
pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    #[must_use]
    pub const fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    #[must_use]
    pub const fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    pub fn read_slice(&mut self, len: usize) -> Result<&'a [u8], SaveError> {
        let rem = self.remaining();
        if len > rem {
            return Err(SaveError::UnexpectedEof {
                needed: len,
                remaining: rem,
            });
        }
        let end = self.pos + len;
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N], SaveError> {
        let slice = self.read_slice(N)?;
        let mut arr = [0u8; N];
        arr.copy_from_slice(slice);
        Ok(arr)
    }

    pub fn read_u8(&mut self) -> Result<u8, SaveError> {
        Ok(self.read_array::<1>()?[0])
    }

    pub fn read_bool(&mut self, field: &'static str) -> Result<bool, SaveError> {
        match self.read_u8()? {
            0 => Ok(false),
            1 => Ok(true),
            value => Err(SaveError::InvalidBool { field, value }),
        }
    }

    pub fn read_u16(&mut self) -> Result<u16, SaveError> {
        Ok(u16::from_le_bytes(self.read_array::<2>()?))
    }

    pub fn read_u32(&mut self) -> Result<u32, SaveError> {
        Ok(u32::from_le_bytes(self.read_array::<4>()?))
    }

    pub fn read_i32(&mut self) -> Result<i32, SaveError> {
        Ok(i32::from_le_bytes(self.read_array::<4>()?))
    }

    pub fn read_u64(&mut self) -> Result<u64, SaveError> {
        Ok(u64::from_le_bytes(self.read_array::<8>()?))
    }

    pub fn read_f32(&mut self, field: &'static str) -> Result<f32, SaveError> {
        let val = f32::from_bits(self.read_u32()?);
        if !val.is_finite() {
            return Err(SaveError::NonFiniteFloat { field });
        }
        Ok(if val == 0.0 { 0.0 } else { val })
    }

    pub fn read_f64(&mut self, field: &'static str) -> Result<f64, SaveError> {
        let val = f64::from_bits(self.read_u64()?);
        if !val.is_finite() {
            return Err(SaveError::NonFiniteFloat { field });
        }
        Ok(if val == 0.0 { 0.0 } else { val })
    }

    /// Reads a `u32`-length-prefixed UTF-8 string slice without heap allocation after
    /// verifying both `max_len` and remaining bytes.
    pub fn read_str(
        &mut self,
        field: &'static str,
        max_len: usize,
        allow_empty: bool,
    ) -> Result<&'a str, SaveError> {
        let raw_len = self.read_u32()?;
        let len = usize::try_from(raw_len).map_err(|_| SaveError::StringTooLong {
            field,
            len: usize::MAX,
            max: max_len,
        })?;
        if len > max_len {
            return Err(SaveError::StringTooLong {
                field,
                len,
                max: max_len,
            });
        }
        if !allow_empty && len == 0 {
            return Err(SaveError::EmptyKey { field });
        }
        let bytes = self.read_slice(len)?;
        std::str::from_utf8(bytes).map_err(|_| SaveError::InvalidUtf8 { field })
    }

    /// Reads a `u32`-length-prefixed UTF-8 `String` after verifying both `max_len`
    /// and remaining bytes before any heap allocation.
    pub fn read_string(
        &mut self,
        field: &'static str,
        max_len: usize,
        allow_empty: bool,
    ) -> Result<String, SaveError> {
        self.read_str(field, max_len, allow_empty)
            .map(str::to_owned)
    }

    /// Checks that `count` entries of minimum wire size `min_entry_bytes` can fit
    /// in the remaining bytes, preventing untrusted-length pre-allocation attacks.
    pub fn ensure_min_entries(
        &self,
        count: usize,
        min_entry_bytes: usize,
    ) -> Result<(), SaveError> {
        let rem = self.remaining();
        let needed = count
            .checked_mul(min_entry_bytes)
            .ok_or(SaveError::UnexpectedEof {
                needed: usize::MAX,
                remaining: rem,
            })?;
        if needed > rem {
            return Err(SaveError::UnexpectedEof {
                needed,
                remaining: rem,
            });
        }
        Ok(())
    }
}

/// Little-endian binary writer backed by `Vec<u8>`.
pub struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    #[must_use]
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap),
        }
    }

    #[must_use]
    pub fn into_inner(self) -> Vec<u8> {
        self.buf
    }

    pub fn write_u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    pub fn write_bool(&mut self, v: bool) {
        self.buf.push(u8::from(v));
    }

    pub fn write_u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_u64(&mut self, v: u64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_f32(&mut self, field: &'static str, v: f32) -> Result<(), SaveError> {
        if !v.is_finite() {
            return Err(SaveError::NonFiniteFloat { field });
        }
        let canonical = if v == 0.0 { 0.0 } else { v };
        self.write_u32(canonical.to_bits());
        Ok(())
    }

    pub fn write_f64(&mut self, field: &'static str, v: f64) -> Result<(), SaveError> {
        if !v.is_finite() {
            return Err(SaveError::NonFiniteFloat { field });
        }
        let canonical = if v == 0.0 { 0.0 } else { v };
        self.write_u64(canonical.to_bits());
        Ok(())
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    pub fn write_string(
        &mut self,
        field: &'static str,
        s: &str,
        max_len: usize,
        allow_empty: bool,
    ) -> Result<(), SaveError> {
        let len = s.len();
        if len > max_len {
            return Err(SaveError::StringTooLong {
                field,
                len,
                max: max_len,
            });
        }
        if !allow_empty && len == 0 {
            return Err(SaveError::EmptyKey { field });
        }
        let len_u32 = u32::try_from(len).map_err(|_| SaveError::StringTooLong {
            field,
            len,
            max: max_len,
        })?;
        self.write_u32(len_u32);
        self.write_bytes(s.as_bytes());
        Ok(())
    }

    pub fn buf_mut(&mut self) -> &mut Vec<u8> {
        &mut self.buf
    }
}
