//! Self-contained, deterministic integer hashing and 2D/3D gradient noise.
//!
//! Uses only integer wrapping arithmetic and basic IEEE-754 `f64` operations
//! (`+`, `-`, `*`, `/`, `floor`) with zero transcendental functions so output
//! is identical across `x86_64`, ARM64, and `wasm32`.

/// Exact IEEE-754 `f64` representation of `1 / sqrt(2)` for equal-length 2D diagonal gradients.
const INV_SQRT2: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// Eight equal-length 2D unit gradient vectors.
const GRADIENTS_2D: [(f64, f64); 8] = [
    (1.0, 0.0),
    (-1.0, 0.0),
    (0.0, 1.0),
    (0.0, -1.0),
    (INV_SQRT2, INV_SQRT2),
    (-INV_SQRT2, INV_SQRT2),
    (INV_SQRT2, -INV_SQRT2),
    (-INV_SQRT2, -INV_SQRT2),
];

/// Sixteen Perlin 3D cube-edge gradient vectors (12 unique cube edges + 4 regular
/// tetrahedron repeats, Perlin 2002) so gradient selection is a power-of-two mask `& 15`
/// with zero integer division.
const GRADIENTS_3D: [(f64, f64, f64); 16] = [
    (1.0, 1.0, 0.0),
    (-1.0, 1.0, 0.0),
    (1.0, -1.0, 0.0),
    (-1.0, -1.0, 0.0),
    (1.0, 0.0, 1.0),
    (-1.0, 0.0, 1.0),
    (1.0, 0.0, -1.0),
    (-1.0, 0.0, -1.0),
    (0.0, 1.0, 1.0),
    (0.0, -1.0, 1.0),
    (0.0, 1.0, -1.0),
    (0.0, -1.0, -1.0),
    (1.0, 1.0, 0.0),
    (-1.0, 1.0, 0.0),
    (0.0, -1.0, 1.0),
    (0.0, -1.0, -1.0),
];

/// `SplitMix64` mixing function (bijective on `u64`, wrapping arithmetic only).
#[inline]
pub(crate) const fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Deterministic 2D coordinate hash.
#[inline]
pub(crate) const fn hash2(seed: u64, salt: u64, x: i64, z: i64) -> u64 {
    let mut h = seed ^ salt;
    h = mix64(h.wrapping_add(x.cast_unsigned().wrapping_mul(0x9e37_79b9_7f4a_7c15)));
    mix64(h.wrapping_add(z.cast_unsigned().wrapping_mul(0xc2b2_ae3d_27d4_eb4f)))
}

/// Deterministic 3D coordinate hash.
#[inline]
pub(crate) const fn hash3(seed: u64, salt: u64, x: i64, y: i64, z: i64) -> u64 {
    let mut h = seed ^ salt;
    h = mix64(h.wrapping_add(x.cast_unsigned().wrapping_mul(0x9e37_79b9_7f4a_7c15)));
    h = mix64(h.wrapping_add(y.cast_unsigned().wrapping_mul(0x94d0_49bb_1331_11eb)));
    mix64(h.wrapping_add(z.cast_unsigned().wrapping_mul(0xc2b2_ae3d_27d4_eb4f)))
}

/// Maps a `u64` hash uniformly to `[0.0, 1.0)` using exact power-of-two scaling.
#[inline]
pub(crate) fn hash_to_unit_f64(h: u64) -> f64 {
    const SCALE: f64 = 1.0 / ((1u64 << 53) as f64);
    ((h >> 11) as f64) * SCALE
}

/// Quintic Perlin fade curve `6t^5 - 15t^4 + 10t^3`.
#[inline]
fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Linear interpolation `a + t * (b - a)`.
#[inline]
pub(crate) fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + t * (b - a)
}

/// Smooth Hermite step from `0.0` at `edge0` to `1.0` at `edge1`.
#[inline]
pub(crate) fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Single-octave 2D gradient noise in roughly `[-1.0, 1.0]`.
#[allow(clippy::cast_possible_truncation)] // world coordinates scaled by frequency fit well within i64
pub(crate) fn grad_noise_2d(seed: u64, salt: u64, x: f64, z: f64) -> f64 {
    let xi = x.floor() as i64;
    let zi = z.floor() as i64;
    let xf = x - (xi as f64);
    let zf = z - (zi as f64);

    let u = fade(xf);
    let v = fade(zf);

    let g00 = GRADIENTS_2D[(hash2(seed, salt, xi, zi) & 7) as usize];
    let g10 = GRADIENTS_2D[(hash2(seed, salt, xi.wrapping_add(1), zi) & 7) as usize];
    let g01 = GRADIENTS_2D[(hash2(seed, salt, xi, zi.wrapping_add(1)) & 7) as usize];
    let g11 =
        GRADIENTS_2D[(hash2(seed, salt, xi.wrapping_add(1), zi.wrapping_add(1)) & 7) as usize];

    let n00 = g00.0 * xf + g00.1 * zf;
    let n10 = g10.0 * (xf - 1.0) + g10.1 * zf;
    let n01 = g01.0 * xf + g01.1 * (zf - 1.0);
    let n11 = g11.0 * (xf - 1.0) + g11.1 * (zf - 1.0);

    let interp_x0 = lerp(n00, n10, u);
    let interp_x1 = lerp(n01, n11, u);
    // Scale slightly so 2D gradient noise spans roughly [-1.0, 1.0].
    lerp(interp_x0, interp_x1, v) * std::f64::consts::SQRT_2
}

/// Multi-octave fBm parameters (lacunarity `2.0`, persistence `0.5`).
#[derive(Copy, Clone, Debug)]
pub(crate) struct FbmParams {
    pub(crate) base_freq: f64,
    pub(crate) octaves: u32,
    pub(crate) lacunarity: f64,
    pub(crate) persistence: f64,
}

impl FbmParams {
    pub(crate) const fn standard(base_freq: f64, octaves: u32) -> Self {
        Self {
            base_freq,
            octaves,
            lacunarity: 2.0,
            persistence: 0.5,
        }
    }
}

/// Normalized multi-octave 2D fBm gradient noise in roughly `[-1.0, 1.0]`.
pub(crate) fn fbm_2d(seed: u64, salt: u64, x: f64, z: f64, params: FbmParams) -> f64 {
    let mut sum = 0.0;
    let mut amp = 1.0;
    let mut norm = 0.0;
    let mut freq = params.base_freq;

    for oct in 0..params.octaves {
        let oct_salt = salt.wrapping_add(u64::from(oct).wrapping_mul(0x517c_c1b7_2722_0a95));
        sum += amp * grad_noise_2d(seed, oct_salt, x * freq, z * freq);
        norm += amp;
        amp *= params.persistence;
        freq *= params.lacunarity;
    }

    if norm > 0.0 {
        sum / norm
    } else {
        0.0
    }
}

/// Single-octave 3D gradient noise in roughly `[-1.0, 1.0]`.
#[allow(clippy::cast_possible_truncation)] // world coordinates scaled by frequency fit well within i64
pub(crate) fn grad_noise_3d(seed: u64, salt: u64, x: f64, y: f64, z: f64) -> f64 {
    let xi = x.floor() as i64;
    let yi = y.floor() as i64;
    let zi = z.floor() as i64;
    let xf = x - (xi as f64);
    let yf = y - (yi as f64);
    let zf = z - (zi as f64);

    let u = fade(xf);
    let v = fade(yf);
    let w = fade(zf);

    let dot = |dx: i64, dy: i64, dz: i64, fx: f64, fy: f64, fz: f64| -> f64 {
        let h = hash3(
            seed,
            salt,
            xi.wrapping_add(dx),
            yi.wrapping_add(dy),
            zi.wrapping_add(dz),
        );
        let g = GRADIENTS_3D[((h >> 32) & 15) as usize];
        g.0 * fx + g.1 * fy + g.2 * fz
    };

    let c000 = dot(0, 0, 0, xf, yf, zf);
    let c100 = dot(1, 0, 0, xf - 1.0, yf, zf);
    let c010 = dot(0, 1, 0, xf, yf - 1.0, zf);
    let c110 = dot(1, 1, 0, xf - 1.0, yf - 1.0, zf);
    let c001 = dot(0, 0, 1, xf, yf, zf - 1.0);
    let c101 = dot(1, 0, 1, xf - 1.0, yf, zf - 1.0);
    let c011 = dot(0, 1, 1, xf, yf - 1.0, zf - 1.0);
    let c111 = dot(1, 1, 1, xf - 1.0, yf - 1.0, zf - 1.0);

    let row00 = lerp(c000, c100, u);
    let row10 = lerp(c010, c110, u);
    let row01 = lerp(c001, c101, u);
    let row11 = lerp(c011, c111, u);

    let plane0 = lerp(row00, row10, v);
    let plane1 = lerp(row01, row11, v);

    lerp(plane0, plane1, w)
}

/// Normalized multi-octave 3D fBm gradient noise in roughly `[-1.0, 1.0]`.
pub(crate) fn fbm_3d(seed: u64, salt: u64, x: f64, y: f64, z: f64, params: FbmParams) -> f64 {
    let mut sum = 0.0;
    let mut amp = 1.0;
    let mut norm = 0.0;
    let mut freq = params.base_freq;

    for oct in 0..params.octaves {
        let oct_salt = salt.wrapping_add(u64::from(oct).wrapping_mul(0x517c_c1b7_2722_0a95));
        sum += amp * grad_noise_3d(seed, oct_salt, x * freq, y * freq, z * freq);
        norm += amp;
        amp *= params.persistence;
        freq *= params.lacunarity;
    }

    if norm > 0.0 {
        sum / norm
    } else {
        0.0
    }
}
