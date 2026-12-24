//! Lighting operation statistics.

/// Measurable counters returned by [`crate::LightEngine`] operations.
///
/// Every counter is deterministic for a given world state and canonicalized
/// operation input.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct LightStats {
    /// Number of sky-light cell writes that changed a cell's stored level.
    ///
    /// During [`crate::LightEngine::relight_chunks`], a uniform section fill
    /// via `World::fill_section_sky_light` counts as `4096` if the section
    /// previously differed (or had heap storage) and `0` if it was already
    /// uniformly at the target level.
    pub sky_cells_changed: u64,
    /// Number of block-light cell writes that changed a cell's stored level.
    ///
    /// Uniform section fills via `World::fill_section_block_light` follow the
    /// same accounting rule as `sky_cells_changed`.
    pub block_cells_changed: u64,
    /// Total BFS queue pops expanded across both channels (add + removal).
    ///
    /// Uniform open-sky sections filled via `World::fill_section_sky_light(pos, 15)`
    /// contribute `0` to this counter.
    pub cells_visited: u64,
    /// Peak length reached by any single internal BFS queue during the call.
    pub peak_queue_len: usize,
    /// Number of unique unloaded [`zc_world::ChunkPos`] entries skipped by
    /// [`crate::LightEngine::relight_chunks`].
    pub skipped_unloaded_chunks: usize,
}

impl LightStats {
    #[inline]
    pub(crate) fn record_queue_len(&mut self, len: usize) {
        if len > self.peak_queue_len {
            self.peak_queue_len = len;
        }
    }
}
