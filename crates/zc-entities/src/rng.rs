//! Deterministic 64-bit PRNG (`SplitMix64`) owned by `EntityStore`.
//! Zero external dependencies, no wall clock, identical across platforms.

/// Deterministic 64-bit pseudo-random number generator (`SplitMix64`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EntityRng {
    state: u64,
}

impl EntityRng {
    /// Creates a new generator seeded with `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Returns the internal PRNG state (useful for diagnostics/replay).
    #[must_use]
    pub const fn state(self) -> u64 {
        self.state
    }

    /// Advances the generator and returns the next `u64`.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Returns a uniformly distributed integer in `0..bound` (returns `0` if `bound == 0`).
    pub fn next_bounded(&mut self, bound: u32) -> u32 {
        if bound <= 1 {
            return 0;
        }
        let b = u64::from(bound);
        let threshold = b.wrapping_neg() % b;
        loop {
            let v = self.next_u64();
            if v >= threshold {
                // `v % b < b <= u32::MAX`, so truncation is impossible.
                #[allow(clippy::cast_possible_truncation)]
                return (v % b) as u32;
            }
        }
    }

    /// Returns a uniformly distributed integer in `min..=max`.
    /// If `min >= max`, returns `min`.
    pub fn next_range_u16(&mut self, min: u16, max: u16) -> u16 {
        if min >= max {
            return min;
        }
        let span = u32::from(max - min) + 1;
        #[allow(clippy::cast_possible_truncation)]
        let offset = self.next_bounded(span) as u16;
        min + offset
    }

    /// Returns a deterministic `f64` in `[0.0, 1.0)`.
    pub fn next_f64(&mut self) -> f64 {
        // Use top 53 bits for exact IEEE-754 mantissa precision.
        let bits = self.next_u64() >> 11;
        #[allow(clippy::cast_precision_loss)]
        let mantissa = bits as f64;
        mantissa * (1.0 / 9_007_199_254_740_992.0) // 2^-53
    }

    /// Returns a deterministic angle in `[-PI, PI)`.
    pub fn next_yaw(&mut self) -> f64 {
        self.next_f64() * std::f64::consts::TAU - std::f64::consts::PI
    }
}
