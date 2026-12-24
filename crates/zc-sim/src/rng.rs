//! Deterministic seeded PRNG (`Xoshiro256StarStar`) and random-tick sampler.

use zc_world::{BlockPos, ChunkPos, SECTION_COUNT};

/// Default number of random block positions sampled per 16×16×16 section per tick.
pub const DEFAULT_RANDOM_TICKS_PER_SECTION: u32 = 3;

/// Hard upper bound on random ticks per section per call to prevent unbounded allocation.
pub const MAX_RANDOM_TICKS_PER_SECTION: u32 = 64;

/// Deterministic, zero-dependency PRNG (`Xoshiro256StarStar`, seeded via `SplitMix64`).
///
/// Portable across native targets and `wasm32`; identical seed and call sequence
/// produce identical output bit-for-bit.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SimRng {
    state: [u64; 4],
}

impl SimRng {
    /// Creates a new generator from a 64-bit seed using `SplitMix64` expansion.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        let (s0, z0) = splitmix64_step(seed);
        let (s1, z1) = splitmix64_step(z0);
        let (s2, z2) = splitmix64_step(z1);
        let (s3, _) = splitmix64_step(z2);
        Self {
            state: [s0, s1, s2, s3],
        }
    }

    /// Generates the next pseudo-random `u64`.
    pub fn next_u64(&mut self) -> u64 {
        let result = self.state[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.state[1] << 17;

        self.state[2] ^= self.state[0];
        self.state[3] ^= self.state[1];
        self.state[1] ^= self.state[2];
        self.state[0] ^= self.state[3];

        self.state[2] ^= t;
        self.state[3] = self.state[3].rotate_left(45);

        result
    }

    /// Generates the next pseudo-random `u32` (high 32 bits of [`Self::next_u64`]).
    #[allow(clippy::cast_possible_truncation)]
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// Generates a uniform pseudo-random integer in `0..bound` (`0` if `bound == 0`).
    pub fn next_bounded(&mut self, bound: u32) -> u32 {
        if bound <= 1 {
            return 0;
        }
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let r = self.next_u32();
            if r >= threshold {
                return r % bound;
            }
        }
    }

    /// Samples `ticks_per_section` (clamped to [`MAX_RANDOM_TICKS_PER_SECTION`])
    /// pseudo-random block positions in every section (`0..SECTION_COUNT`) of each
    /// chunk in `chunks`, writing them into `out` (after clearing `out`).
    ///
    /// Callers seeking chunk-insertion-order independence should pass
    /// `world.sorted_chunk_positions()`.
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    pub fn sample_random_ticks(
        &mut self,
        chunks: &[ChunkPos],
        ticks_per_section: u32,
        out: &mut Vec<BlockPos>,
    ) {
        out.clear();
        let per_section = ticks_per_section.min(MAX_RANDOM_TICKS_PER_SECTION);
        if per_section == 0 || chunks.is_empty() {
            return;
        }
        let total = chunks
            .len()
            .saturating_mul(SECTION_COUNT)
            .saturating_mul(per_section as usize);
        out.reserve(total);

        for &chunk in chunks {
            for sy in 0..SECTION_COUNT {
                let section = chunk.section_pos(sy as i32);
                for _ in 0..per_section {
                    let bits = self.next_u32() & 0x0FFF;
                    let lx = (bits & 0xF) as usize;
                    let lz = ((bits >> 4) & 0xF) as usize;
                    let ly = ((bits >> 8) & 0xF) as usize;
                    out.push(BlockPos::from_section_local(section, lx, ly, lz));
                }
            }
        }
    }
}

const fn splitmix64_step(seed: u64) -> (u64, u64) {
    let next = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = next;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31), next)
}
