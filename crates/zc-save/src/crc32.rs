//! Hand-written table-driven IEEE 802.3 CRC32 (polynomial `0xEDB88320`, reflected).

const CRC32_POLY: u32 = 0xEDB8_8320;

const fn build_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i: u32 = 0;
    while i < 256 {
        let mut crc = i;
        let mut bit = 0;
        while bit < 8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ CRC32_POLY;
            } else {
                crc >>= 1;
            }
            bit += 1;
        }
        table[i as usize] = crc;
        i += 1;
    }
    table
}

const CRC32_TABLE: [u32; 256] = build_table();

/// Computes the standard IEEE 802.3 CRC32 checksum of `data`.
#[must_use]
pub fn crc32_ieee(data: &[u8]) -> u32 {
    crc32_ieee_parts(&[data])
}

/// Computes the standard IEEE 802.3 CRC32 checksum over the concatenation of `parts`
/// without allocating an intermediate buffer.
#[must_use]
pub(crate) fn crc32_ieee_parts(parts: &[&[u8]]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for part in parts {
        for &byte in *part {
            let idx = ((crc ^ u32::from(byte)) & 0xFF) as usize;
            crc = (crc >> 8) ^ CRC32_TABLE[idx];
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::{crc32_ieee, crc32_ieee_parts};

    #[test]
    fn ieee_standard_check_vectors() {
        assert_eq!(crc32_ieee(b""), 0x0000_0000);
        assert_eq!(crc32_ieee(b"123456789"), 0xCBF4_3926);
        assert_eq!(
            crc32_ieee(b"The quick brown fox jumps over the lazy dog"),
            0x414F_A339
        );
        assert_eq!(
            crc32_ieee_parts(&[b"1234", b"567", b"89"]),
            crc32_ieee(b"123456789")
        );
    }
}
