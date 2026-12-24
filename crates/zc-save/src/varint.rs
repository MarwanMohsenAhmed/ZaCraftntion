//! Hand-written canonical unsigned LEB128 varint encoding and decoding for `u32`.

use crate::io::Reader;
use crate::types::SaveError;

/// Encodes a `u32` as canonical unsigned LEB128 (1 to 5 bytes) into `out`.
pub fn encode_varint_u32(mut value: u32, out: &mut Vec<u8>) {
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Decodes a canonical unsigned LEB128 `u32` from `reader`.
///
/// Rejects truncated sequences, encodings exceeding 5 bytes or `u32::MAX`,
/// and non-canonical overlong encodings (trailing zero payload byte with `shift > 0`).
pub fn decode_varint_u32(reader: &mut Reader<'_>) -> Result<u32, SaveError> {
    let mut result: u32 = 0;
    for i in 0..5u32 {
        let byte = reader.read_u8()?;
        if i == 4 && byte > 0x0F {
            return Err(SaveError::VarintOverflow);
        }
        if i > 0 && byte == 0 {
            return Err(SaveError::NonCanonicalVarint);
        }
        result |= u32::from(byte & 0x7F) << (i * 7);
        if (byte & 0x80) == 0 {
            return Ok(result);
        }
    }
    Err(SaveError::VarintOverflow)
}

#[cfg(test)]
mod tests {
    use super::{decode_varint_u32, encode_varint_u32};
    use crate::io::Reader;
    use crate::types::SaveError;

    #[test]
    fn roundtrip_boundaries() {
        let values = [
            0u32,
            1,
            127,
            128,
            16_383,
            16_384,
            2_097_151,
            2_097_152,
            268_435_455,
            268_435_456,
            u32::MAX,
        ];
        for v in values {
            let mut buf = Vec::new();
            encode_varint_u32(v, &mut buf);
            let mut r = Reader::new(&buf);
            assert_eq!(decode_varint_u32(&mut r), Ok(v));
            assert_eq!(r.remaining(), 0);
        }
    }

    #[test]
    fn rejects_overlong_and_overflow() {
        let mut r = Reader::new(&[0x80, 0x00]);
        assert_eq!(
            decode_varint_u32(&mut r),
            Err(SaveError::NonCanonicalVarint)
        );

        let mut r = Reader::new(&[0xFF, 0xFF, 0xFF, 0xFF, 0x10]);
        assert_eq!(decode_varint_u32(&mut r), Err(SaveError::VarintOverflow));

        let mut r = Reader::new(&[0x80, 0x80, 0x80, 0x80, 0x80, 0x01]);
        assert_eq!(decode_varint_u32(&mut r), Err(SaveError::VarintOverflow));
    }
}
