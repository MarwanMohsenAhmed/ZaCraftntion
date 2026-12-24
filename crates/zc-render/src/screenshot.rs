//! Binary P6 PPM screenshot encoding with `wgpu` row-padding removal.

use std::io;
use std::path::Path;

/// Computes the `wgpu` padded bytes-per-row for an RGBA8/BGRA8 texture of `width` pixels.
pub const fn padded_bytes_per_row(width: u32) -> u32 {
    let unpadded = width * 4;
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    unpadded.div_ceil(align) * align
}

/// Converts a `wgpu` readback buffer (with 256-byte row alignment padding) into
/// a complete binary PPM (P6) byte buffer.
///
/// Set `is_bgra` to `true` when reading back from a `Bgra8Unorm*` surface format.
pub fn encode_ppm_p6(
    width: u32,
    height: u32,
    padded_bytes: &[u8],
    bytes_per_row: u32,
    is_bgra: bool,
) -> Vec<u8> {
    let header = format!("P6\n{width} {height}\n255\n");
    let rgb_len = (width as usize) * (height as usize) * 3;
    let mut out = Vec::with_capacity(header.len() + rgb_len);
    out.extend_from_slice(header.as_bytes());

    let stride = bytes_per_row as usize;
    let row_bytes = (width as usize) * 4;
    for y in 0..(height as usize) {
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
    out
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
    let bytes = encode_ppm_p6(width, height, padded_bytes, bytes_per_row, is_bgra);
    std::fs::write(path, bytes)
}
