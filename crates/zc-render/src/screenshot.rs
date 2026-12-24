//! Binary P6 PPM screenshot encoding with `wgpu` row-padding removal.

use std::io;
use std::path::Path;

/// Computes the `wgpu` padded bytes-per-row for an RGBA8/BGRA8 texture of `width` pixels.
#[must_use]
pub const fn padded_bytes_per_row(width: u32) -> u32 {
    let unpadded = width.saturating_mul(4);
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    unpadded.div_ceil(align).saturating_mul(align)
}

/// Fallible binary PPM (P6) encoder that validates buffer stride and length
/// without panicking.
///
/// Set `is_bgra` to `true` when reading back from a `Bgra8Unorm*` surface format.
pub fn try_encode_ppm_p6(
    width: u32,
    height: u32,
    padded_bytes: &[u8],
    bytes_per_row: u32,
    is_bgra: bool,
) -> io::Result<Vec<u8>> {
    let row_bytes = (width as usize)
        .checked_mul(4)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "screenshot width overflow"))?;
    let stride = bytes_per_row as usize;
    if stride < row_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("bytes_per_row ({stride}) is smaller than width * 4 ({row_bytes})"),
        ));
    }
    let h = height as usize;
    if h > 0 {
        let required = (h - 1)
            .checked_mul(stride)
            .and_then(|v| v.checked_add(row_bytes))
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "screenshot buffer size overflow",
                )
            })?;
        if padded_bytes.len() < required {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "screenshot buffer too short: got {} bytes, need at least {required}",
                    padded_bytes.len()
                ),
            ));
        }
    }

    let header = format!("P6\n{width} {height}\n255\n");
    let rgb_len = (width as usize)
        .checked_mul(h)
        .and_then(|v| v.checked_mul(3))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "PPM size overflow"))?;
    let mut out = Vec::with_capacity(header.len() + rgb_len);
    out.extend_from_slice(header.as_bytes());

    for y in 0..h {
        let row_start = y * stride;
        let row = &padded_bytes[row_start..row_start + row_bytes];
        for px in row.as_chunks::<4>().0 {
            if is_bgra {
                out.push(px[2]);
                out.push(px[1]);
                out.push(px[0]);
            } else {
                out.push(px[0]);
                out.push(px[1]);
                out.push(px[2]);
            }
        }
    }
    Ok(out)
}

/// Converts a `wgpu` readback buffer (with 256-byte row alignment padding) into
/// a complete binary PPM (P6) byte buffer.
///
/// Set `is_bgra` to `true` when reading back from a `Bgra8Unorm*` surface format.
///
/// # Panics
///
/// Panics if `bytes_per_row < width * 4` or `padded_bytes` is shorter than the
/// required `(height - 1) * bytes_per_row + width * 4` bytes. Prefer
/// [`try_encode_ppm_p6`] when handling untrusted dimensions or buffers.
#[must_use]
pub fn encode_ppm_p6(
    width: u32,
    height: u32,
    padded_bytes: &[u8],
    bytes_per_row: u32,
    is_bgra: bool,
) -> Vec<u8> {
    try_encode_ppm_p6(width, height, padded_bytes, bytes_per_row, is_bgra)
        .expect("invalid screenshot readback buffer for encode_ppm_p6")
}

/// Writes binary P6 PPM bytes directly to `path`.
pub fn write_ppm_p6(
    path: &Path,
    width: u32,
    height: u32,
    padded_bytes: &[u8],
    bytes_per_row: u32,
    is_bgra: bool,
) -> io::Result<()> {
    let bytes = try_encode_ppm_p6(width, height, padded_bytes, bytes_per_row, is_bgra)?;
    std::fs::write(path, bytes)
}
