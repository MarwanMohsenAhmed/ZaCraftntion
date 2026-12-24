//! Canonical unsigned LEB128 varint codecs (`u32` and `u64`).

use crate::error::ReplayError;

/// Encodes `value` as canonical unsigned LEB128 (1..=5 bytes).
pub fn encode_u32(mut value: u32, out: &mut Vec<u8>) {
    loop {
        let low = (value & 0x7F) as u8;
        value >>= 7;
        if value == 0 {
            out.push(low);
            return;
        }
        out.push(low | 0x80);
    }
}

/// Decodes a canonical unsigned LEB128 `u32` from `data[*pos..]`.
pub fn decode_u32(data: &[u8], pos: &mut usize) -> Result<u32, ReplayError> {
    let mut result = 0u32;
    let mut shift = 0u32;
    for i in 0..5usize {
        if *pos >= data.len() {
            return Err(ReplayError::UnexpectedEof {
                needed: 1,
                remaining: 0,
            });
        }
        let byte = data[*pos];
        *pos += 1;
        if i == 4 && byte > 0x0F {
            return Err(ReplayError::VarintOverflow);
        }
        if i > 0 && byte == 0x00 {
            return Err(ReplayError::NonCanonicalVarint);
        }
        result |= u32::from(byte & 0x7F) << shift;
        if (byte & 0x80) == 0 {
            return Ok(result);
        }
        shift += 7;
    }
    Err(ReplayError::VarintOverflow)
}

/// Encodes `value` as canonical unsigned LEB128 (1..=10 bytes).
pub fn encode_u64(mut value: u64, out: &mut Vec<u8>) {
    loop {
        let low = (value & 0x7F) as u8;
        value >>= 7;
        if value == 0 {
            out.push(low);
            return;
        }
        out.push(low | 0x80);
    }
}

/// Decodes a canonical unsigned LEB128 `u64` from `data[*pos..]`.
pub fn decode_u64(data: &[u8], pos: &mut usize) -> Result<u64, ReplayError> {
    let mut result = 0u64;
    let mut shift = 0u32;
    for i in 0..10usize {
        if *pos >= data.len() {
            return Err(ReplayError::UnexpectedEof {
                needed: 1,
                remaining: 0,
            });
        }
        let byte = data[*pos];
        *pos += 1;
        if i == 9 && byte > 0x01 {
            return Err(ReplayError::VarintOverflow);
        }
        if i > 0 && byte == 0x00 {
            return Err(ReplayError::NonCanonicalVarint);
        }
        result |= u64::from(byte & 0x7F) << shift;
        if (byte & 0x80) == 0 {
            return Ok(result);
        }
        shift += 7;
    }
    Err(ReplayError::VarintOverflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u32_roundtrip_boundaries() {
        for v in [0u32, 1, 127, 128, 16_383, 16_384, u32::MAX] {
            let mut buf = Vec::new();
            encode_u32(v, &mut buf);
            let mut pos = 0;
            assert_eq!(decode_u32(&buf, &mut pos).unwrap(), v);
            assert_eq!(pos, buf.len());
        }
    }

    #[test]
    fn u64_roundtrip_boundaries() {
        for v in [0u64, 1, 127, 128, u64::from(u32::MAX), 1 << 63, u64::MAX] {
            let mut buf = Vec::new();
            encode_u64(v, &mut buf);
            let mut pos = 0;
            assert_eq!(decode_u64(&buf, &mut pos).unwrap(), v);
            assert_eq!(pos, buf.len());
        }
    }

    #[test]
    fn rejects_non_canonical_and_overflow() {
        let mut p = 0;
        assert_eq!(
            decode_u32(&[0x80, 0x00], &mut p),
            Err(ReplayError::NonCanonicalVarint)
        );
        let mut p = 0;
        assert_eq!(
            decode_u32(&[0xFF, 0xFF, 0xFF, 0xFF, 0x10], &mut p),
            Err(ReplayError::VarintOverflow)
        );
        let mut p = 0;
        assert_eq!(
            decode_u64(&[0x80, 0x00], &mut p),
            Err(ReplayError::NonCanonicalVarint)
        );
        let mut p = 0;
        assert_eq!(
            decode_u64(
                &[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x02],
                &mut p
            ),
            Err(ReplayError::VarintOverflow)
        );
    }
}
