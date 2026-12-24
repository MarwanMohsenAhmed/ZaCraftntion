//! Core `LightEngine` implementation: full chunk relight and incremental block-edit updates.

use std::collections::{HashSet, VecDeque};
use zc_registry::{BlockStateId, Registry};
use zc_world::{
    BlockPos, ChunkPos, Direction, World, EMPTY_HEIGHTMAP_VALUE, MAX_LIGHT, MAX_Y, MIN_Y,
    SECTION_COUNT, SECTION_SIZE, SECTION_VOLUME,
};

use crate::stats::LightStats;
use crate::transfer::{
    transfer_block, transfer_sky, virtual_sky_entry, BlockLightProps, LightChannel,
};

const HORIZONTAL_DIRS: [Direction; 4] = [
    Direction::South,
    Direction::North,
    Direction::East,
    Direction::West,
];

/// Stateful lighting engine owning reusable scratch queues and buffers.
///
/// Construction is cheap and holds no reference to any [`World`]. Reuse a single
/// `LightEngine` across repeated `relight_chunks` and `on_block_changed` calls so
/// internal queues stay warm and avoid per-call heap allocations.
#[derive(Clone, Debug, Default)]
pub struct LightEngine {
    add_queue: VecDeque<BlockPos>,
    remove_queue: VecDeque<(BlockPos, u8)>,
    reseed_buf: Vec<(BlockPos, u8)>,
    relit_chunks: Vec<ChunkPos>,
    relit_set: HashSet<ChunkPos>,
    chunk_max_lb: Vec<i16>,
}

impl LightEngine {
    /// Creates a new `LightEngine` with empty scratch buffers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Recomputes both sky and block light for the given loaded chunks.
    ///
    /// - Duplicate positions in `chunks` are deduplicated before processing.
    /// - Unloaded chunk positions are skipped and counted in
    ///   [`LightStats::skipped_unloaded_chunks`].
    /// - Results (light values and [`LightStats`]) are deterministic and independent
    ///   of both the order of `chunks` and chunk insertion order in `world`.
    /// - Loaded chunks outside `chunks` are never modified; their border cells act
    ///   as fixed boundary sources into the relit region.
    /// - Unloaded chunks contribute nothing except the virtual sky layer at
    ///   `y = MAX_Y + 1` above the relit region itself.
    ///
    /// # Panics
    ///
    /// Panics only if a chunk verified as loaded at entry is removed from
    /// `world` during the call, which cannot happen through this API because
    /// `world` is exclusively borrowed for the whole relight.
    pub fn relight_chunks(
        &mut self,
        world: &mut World,
        registry: &Registry,
        chunks: &[ChunkPos],
    ) -> LightStats {
        let mut stats = LightStats::default();
        self.add_queue.clear();
        self.remove_queue.clear();
        self.reseed_buf.clear();
        self.relit_chunks.clear();
        self.relit_set.clear();
        self.chunk_max_lb.clear();

        if chunks.is_empty() {
            return stats;
        }

        // Canonicalize input slice for strict determinism.
        self.relit_chunks.extend_from_slice(chunks);
        self.relit_chunks.sort_unstable();
        self.relit_chunks.dedup();

        // Partition loaded vs unloaded chunks.
        let mut write_idx = 0;
        for read_idx in 0..self.relit_chunks.len() {
            let cpos = self.relit_chunks[read_idx];
            if world.contains_chunk(cpos) {
                self.relit_chunks[write_idx] = cpos;
                self.relit_set.insert(cpos);
                write_idx += 1;
            } else {
                stats.skipped_unloaded_chunks += 1;
            }
        }
        self.relit_chunks.truncate(write_idx);

        if self.relit_chunks.is_empty() {
            return stats;
        }

        // Phase 1: Compute per-chunk max light-blocking height and reset sections via fast fills.
        self.chunk_max_lb.reserve(self.relit_chunks.len());
        for i in 0..self.relit_chunks.len() {
            let cpos = self.relit_chunks[i];
            let max_lb = {
                let col = world
                    .get_chunk(cpos)
                    .expect("relit chunk verified as loaded");
                col.light_blocking_map()
                    .iter()
                    .copied()
                    .max()
                    .unwrap_or(EMPTY_HEIGHTMAP_VALUE)
            };
            self.chunk_max_lb.push(max_lb);

            let col = world
                .get_chunk_mut(cpos)
                .expect("relit chunk verified as loaded");
            for sy in 0..SECTION_COUNT {
                let sec_min_y = MIN_Y + (sy as i32) * (SECTION_SIZE as i32);
                let sec = col.section_mut(sy).expect("section index in 0..16");

                // Block light: clear to uniform 0.
                let block_was_uniform_zero =
                    !sec.has_block_light_storage() && sec.block_light_uniform() == 0;
                let _ = sec.fill_block_light(0);
                if !block_was_uniform_zero {
                    stats.block_cells_changed += SECTION_VOLUME as u64;
                }

                // Sky light: uniform 15 for sections strictly above max_lb, else uniform 0.
                let target_sky = if i32::from(max_lb) < sec_min_y {
                    MAX_LIGHT
                } else {
                    0
                };
                let sky_was_uniform_target =
                    !sec.has_sky_light_storage() && sec.sky_light_uniform() == target_sky;
                let _ = sec.fill_sky_light(target_sky);
                if !sky_was_uniform_target {
                    stats.sky_cells_changed += SECTION_VOLUME as u64;
                }
            }

            // ChunkSection::fill_* bypasses World's dirty tracker; mark the chunk and
            // adjacent loaded border sections dirty so meshing observes updated light.
            world.mark_chunk_dirty(cpos);
            for dir in HORIZONTAL_DIRS {
                let (dx, _, dz) = dir.offset();
                let ncpos = ChunkPos::new(cpos.x + dx, cpos.z + dz);
                if world.contains_chunk(ncpos) && !self.relit_set.contains(&ncpos) {
                    world.mark_chunk_dirty(ncpos);
                }
            }
        }

        // Phase 2: Sky light seeding & propagation (confined to relit_set).
        self.seed_and_propagate_sky_region(world, registry, &mut stats);

        // Phase 3: Block light seeding & propagation (confined to relit_set).
        self.seed_and_propagate_block_region(world, registry, &mut stats);

        stats
    }

    /// Convenience wrapper that relights a single chunk via [`Self::relight_chunks`].
    pub fn relight_chunk(
        &mut self,
        world: &mut World,
        registry: &Registry,
        chunk: ChunkPos,
    ) -> LightStats {
        self.relight_chunks(world, registry, &[chunk])
    }

    /// Incrementally updates both sky and block light after `world.set_block(pos, new, registry)`
    /// has already been applied.
    ///
    /// - No-op (returning zeroed [`LightStats`]) if `old == new`, `pos` is out of height bounds,
    ///   or `pos.chunk_pos()` is unloaded.
    /// - Propagates across chunk and section borders into all loaded neighbours, and never
    ///   touches unloaded chunks.
    pub fn on_block_changed(
        &mut self,
        world: &mut World,
        registry: &Registry,
        pos: BlockPos,
        old: BlockStateId,
        new: BlockStateId,
    ) -> LightStats {
        let mut stats = LightStats::default();
        if old == new || !pos.is_in_bounds() || !world.contains_chunk(pos.chunk_pos()) {
            return stats;
        }

        let old_props = BlockLightProps::from_registry(registry, old);
        let new_props = BlockLightProps::from_registry(registry, new);

        // Block channel update.
        self.update_channel_incremental(
            world,
            registry,
            pos,
            old_props,
            new_props,
            LightChannel::Block,
            &mut stats,
        );

        // Sky channel update.
        self.update_channel_incremental(
            world,
            registry,
            pos,
            old_props,
            new_props,
            LightChannel::Sky,
            &mut stats,
        );

        stats
    }

    /// Pass A of sky seeding: direct-fill open-sky column cells inside
    /// non-uniform sections without BFS visits.
    fn fill_open_sky_columns(&mut self, world: &mut World, stats: &mut LightStats) {
        for i in 0..self.relit_chunks.len() {
            let cpos = self.relit_chunks[i];
            let max_lb = i32::from(self.chunk_max_lb[i]);
            if max_lb < MIN_Y {
                // Entire chunk is uniform sky 15; nothing to fill.
                continue;
            }
            let max_non_uniform_sy = ((max_lb - MIN_Y) >> 4) as usize;
            let non_uniform_top_y =
                MIN_Y + ((max_non_uniform_sy + 1) as i32) * (SECTION_SIZE as i32) - 1;
            let base_x = cpos.min_block_x();
            let base_z = cpos.min_block_z();

            for lz in 0..SECTION_SIZE {
                for lx in 0..SECTION_SIZE {
                    let h = i32::from(
                        world
                            .get_chunk(cpos)
                            .expect("loaded")
                            .light_blocking_height(lx, lz),
                    );
                    let start_y = (h + 1).max(MIN_Y);
                    let end_y = non_uniform_top_y.min(MAX_Y);
                    if start_y <= end_y {
                        for y in start_y..=end_y {
                            let wp = BlockPos::new(base_x + lx as i32, y, base_z + lz as i32);
                            if let Ok(prev) = world.set_sky_light(wp, MAX_LIGHT) {
                                if prev != MAX_LIGHT {
                                    stats.sky_cells_changed += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn seed_and_propagate_sky_region(
        &mut self,
        world: &mut World,
        registry: &Registry,
        stats: &mut LightStats,
    ) {
        self.add_queue.clear();

        self.fill_open_sky_columns(world, stats);

        // Pass B: Seed downward entries into h(lx, lz) and horizontal cliff faces into deeper columns.
        for i in 0..self.relit_chunks.len() {
            let cpos = self.relit_chunks[i];
            let base_x = cpos.min_block_x();
            let base_z = cpos.min_block_z();

            for lz in 0..SECTION_SIZE {
                for lx in 0..SECTION_SIZE {
                    let h = i32::from(
                        world
                            .get_chunk(cpos)
                            .expect("loaded")
                            .light_blocking_height(lx, lz),
                    );
                    let wx = base_x + lx as i32;
                    let wz = base_z + lz as i32;

                    // Downward seed from open sky into the highest light-blocking block at y = h.
                    if h >= MIN_Y {
                        let target = BlockPos::new(wx, h, wz);
                        let target_props =
                            BlockLightProps::from_registry(registry, world.get_block(target));
                        let incoming = virtual_sky_entry(target_props);
                        if incoming > world.get_sky_light(target) {
                            if let Ok(prev) = world.set_sky_light(target, incoming) {
                                if prev != incoming {
                                    stats.sky_cells_changed += 1;
                                }
                            }
                            self.add_queue.push_back(target);
                            stats.record_queue_len(self.add_queue.len());
                        }
                    }

                    // Horizontal cliff-face seeds from open-sky cells (y > h) into adjacent columns
                    // inside relit_set whose light_blocking_height nh >= y.
                    for dir in HORIZONTAL_DIRS {
                        let (dx, _, dz) = dir.offset();
                        let nx = wx + dx;
                        let nz = wz + dz;
                        let ncpos = ChunkPos::new(nx.div_euclid(16), nz.div_euclid(16));
                        if !self.relit_set.contains(&ncpos) {
                            continue;
                        }
                        let nlx = nx.rem_euclid(16) as usize;
                        let nlz = nz.rem_euclid(16) as usize;
                        let nh = i32::from(
                            world
                                .get_chunk(ncpos)
                                .expect("relit neighbor loaded")
                                .light_blocking_height(nlx, nlz),
                        );
                        if nh > h {
                            let start_y = (h + 1).max(MIN_Y);
                            for y in start_y..=nh.min(MAX_Y) {
                                let neighbor = BlockPos::new(nx, y, nz);
                                let n_props = BlockLightProps::from_registry(
                                    registry,
                                    world.get_block(neighbor),
                                );
                                let incoming = transfer_sky(
                                    BlockLightProps::OPEN_AIR,
                                    MAX_LIGHT,
                                    n_props,
                                    dir,
                                );
                                if incoming > world.get_sky_light(neighbor) {
                                    if let Ok(prev) = world.set_sky_light(neighbor, incoming) {
                                        if prev != incoming {
                                            stats.sky_cells_changed += 1;
                                        }
                                    }
                                    self.add_queue.push_back(neighbor);
                                    stats.record_queue_len(self.add_queue.len());
                                }
                            }
                        }
                    }
                }
            }
        }

        // Pass C: Seed from loaded neighbor chunks outside relit_set.
        self.seed_external_borders(world, registry, LightChannel::Sky, stats);

        // Pass D: Run sky add BFS confined to relit_set.
        self.drain_add_bfs(world, registry, LightChannel::Sky, true, stats);
    }

    fn seed_and_propagate_block_region(
        &mut self,
        world: &mut World,
        registry: &Registry,
        stats: &mut LightStats,
    ) {
        self.add_queue.clear();

        // Pass A: Seed all emitters inside non-empty sections of relit_chunks.
        for i in 0..self.relit_chunks.len() {
            let cpos = self.relit_chunks[i];
            for sy in 0..SECTION_COUNT {
                let is_empty = world
                    .get_chunk(cpos)
                    .expect("loaded")
                    .section(sy)
                    .expect("valid section")
                    .is_empty();
                if is_empty {
                    continue;
                }
                let sec_pos = cpos.section_pos(sy as i32);
                for ly in 0..SECTION_SIZE {
                    for lz in 0..SECTION_SIZE {
                        for lx in 0..SECTION_SIZE {
                            let id = world
                                .get_chunk(cpos)
                                .expect("loaded")
                                .section(sy)
                                .expect("valid section")
                                .get_block(lx, ly, lz);
                            if id.is_air() {
                                continue;
                            }
                            let em = registry.get(id).map_or(0, |d| d.emission);
                            if em > 0 {
                                let wp = BlockPos::from_section_local(sec_pos, lx, ly, lz);
                                if let Ok(prev) = world.set_block_light(wp, em) {
                                    if prev != em {
                                        stats.block_cells_changed += 1;
                                    }
                                }
                                self.add_queue.push_back(wp);
                                stats.record_queue_len(self.add_queue.len());
                            }
                        }
                    }
                }
            }
        }

        // Pass B: Seed from loaded neighbor chunks outside relit_set.
        self.seed_external_borders(world, registry, LightChannel::Block, stats);

        // Pass C: Run block add BFS confined to relit_set.
        self.drain_add_bfs(world, registry, LightChannel::Block, true, stats);
    }

    fn seed_external_borders(
        &mut self,
        world: &mut World,
        registry: &Registry,
        channel: LightChannel,
        stats: &mut LightStats,
    ) {
        for i in 0..self.relit_chunks.len() {
            let cpos = self.relit_chunks[i];
            let max_lb = i32::from(self.chunk_max_lb[i]);
            let base_x = cpos.min_block_x();
            let base_z = cpos.min_block_z();

            for dir in HORIZONTAL_DIRS {
                let (dx, _, dz) = dir.offset();
                let ncpos = ChunkPos::new(cpos.x + dx, cpos.z + dz);
                if self.relit_set.contains(&ncpos) || !world.contains_chunk(ncpos) {
                    continue;
                }
                let into_region_dir = dir.opposite();

                for sy in 0..SECTION_COUNT {
                    let sec_min_y = MIN_Y + (sy as i32) * (SECTION_SIZE as i32);

                    // Skip sections where the inside chunk is uniformly sky 15.
                    if channel == LightChannel::Sky && max_lb < sec_min_y {
                        continue;
                    }

                    // Skip sections where the outside neighbor is uniformly 0.
                    let neighbor_all_zero = {
                        let ncol = world.get_chunk(ncpos).expect("loaded");
                        let nsec = ncol.section(sy).expect("valid section");
                        match channel {
                            LightChannel::Sky => {
                                !nsec.has_sky_light_storage() && nsec.sky_light_uniform() == 0
                            }
                            LightChannel::Block => {
                                !nsec.has_block_light_storage() && nsec.block_light_uniform() == 0
                            }
                        }
                    };
                    if neighbor_all_zero {
                        continue;
                    }

                    // Scan the 16x16 face along this border in deterministic (ly, u) order.
                    for ly in 0..SECTION_SIZE {
                        let y = sec_min_y + ly as i32;
                        for u in 0..SECTION_SIZE {
                            let (lx, lz) = match dir {
                                Direction::South => (u, SECTION_SIZE - 1),
                                Direction::North => (u, 0),
                                Direction::East => (SECTION_SIZE - 1, u),
                                Direction::West => (0, u),
                                _ => unreachable!(),
                            };
                            let in_pos = BlockPos::new(base_x + lx as i32, y, base_z + lz as i32);
                            let out_pos = in_pos.offset(dir);

                            let out_level = get_light(world, out_pos, channel);
                            if out_level == 0 {
                                continue;
                            }
                            let out_props =
                                BlockLightProps::from_registry(registry, world.get_block(out_pos));
                            let in_props =
                                BlockLightProps::from_registry(registry, world.get_block(in_pos));
                            let incoming = match channel {
                                LightChannel::Sky => {
                                    transfer_sky(out_props, out_level, in_props, into_region_dir)
                                }
                                LightChannel::Block => {
                                    transfer_block(out_props, out_level, in_props, into_region_dir)
                                }
                            };
                            if incoming > get_light(world, in_pos, channel) {
                                set_light(world, in_pos, channel, incoming, stats);
                                self.add_queue.push_back(in_pos);
                                stats.record_queue_len(self.add_queue.len());
                            }
                        }
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn update_channel_incremental(
        &mut self,
        world: &mut World,
        registry: &Registry,
        pos: BlockPos,
        old_props: BlockLightProps,
        new_props: BlockLightProps,
        channel: LightChannel,
        stats: &mut LightStats,
    ) {
        self.add_queue.clear();
        self.remove_queue.clear();
        self.reseed_buf.clear();

        let old_level = get_light(world, pos, channel);
        let newly_occluded = (new_props.face_occlusion & !old_props.face_occlusion) != 0;
        let opacity_increased = new_props.opacity > old_props.opacity;
        let emission_decreased =
            channel == LightChannel::Block && new_props.emission < old_props.emission;

        let needs_removal =
            old_level > 0 && (opacity_increased || newly_occluded || emission_decreased);

        if needs_removal {
            set_light(world, pos, channel, 0, stats);
            self.remove_queue.push_back((pos, old_level));
            stats.record_queue_len(self.remove_queue.len());

            while let Some((p, lvl)) = self.remove_queue.pop_front() {
                stats.cells_visited += 1;

                for dir in Direction::ALL {
                    let Some(next) = p.checked_offset(dir) else {
                        continue;
                    };
                    if !next.is_in_bounds() || !world.contains_chunk(next.chunk_pos()) {
                        continue;
                    }
                    let cur = get_light(world, next, channel);
                    if cur == 0 {
                        continue;
                    }

                    let sky_down_15 = channel == LightChannel::Sky
                        && matches!(dir, Direction::Down)
                        && lvl == MAX_LIGHT;
                    if cur < lvl || sky_down_15 {
                        set_light(world, next, channel, 0, stats);
                        self.remove_queue.push_back((next, cur));
                        stats.record_queue_len(self.remove_queue.len());

                        // Preserve intrinsic sources that were zeroed during removal.
                        let next_props =
                            BlockLightProps::from_registry(registry, world.get_block(next));
                        let intrinsic = intrinsic_source_level(next, next_props, channel);
                        if intrinsic > 0 {
                            self.reseed_buf.push((next, intrinsic));
                        }
                    } else {
                        // Surviving boundary source: re-propagate from it in the add phase.
                        self.add_queue.push_back(next);
                        stats.record_queue_len(self.add_queue.len());
                    }
                }
            }
        }

        // Apply any zeroed intrinsic sources collected during removal.
        for &(rpos, rlvl) in &self.reseed_buf {
            if rlvl > get_light(world, rpos, channel) {
                set_light(world, rpos, channel, rlvl, stats);
                self.add_queue.push_back(rpos);
                stats.record_queue_len(self.add_queue.len());
            }
        }
        self.reseed_buf.clear();

        // Apply `pos`'s own intrinsic source (emitter for Block, virtual sky at MAX_Y for Sky).
        let self_intrinsic = intrinsic_source_level(pos, new_props, channel);
        if self_intrinsic > get_light(world, pos, channel) {
            set_light(world, pos, channel, self_intrinsic, stats);
        }

        // If `pos` still holds non-zero light (e.g. slab removed or emitter placed), propagate out.
        if get_light(world, pos, channel) > 0 {
            self.add_queue.push_back(pos);
            stats.record_queue_len(self.add_queue.len());
        }

        // Seed all loaded neighbors of `pos` so surviving light can enter `pos` (covers opening
        // a roof, removing an opaque wall, or re-lighting `pos` after partial occlusion change).
        for dir in Direction::ALL {
            let Some(next) = pos.checked_offset(dir) else {
                continue;
            };
            if !next.is_in_bounds() || !world.contains_chunk(next.chunk_pos()) {
                continue;
            }
            if get_light(world, next, channel) > 0 {
                self.add_queue.push_back(next);
                stats.record_queue_len(self.add_queue.len());
            }
        }

        self.drain_add_bfs(world, registry, channel, false, stats);
    }

    fn drain_add_bfs(
        &mut self,
        world: &mut World,
        registry: &Registry,
        channel: LightChannel,
        restrict_to_relit_set: bool,
        stats: &mut LightStats,
    ) {
        while let Some(pos) = self.add_queue.pop_front() {
            stats.cells_visited += 1;

            let level = get_light(world, pos, channel);
            if level == 0 {
                continue;
            }
            let props_a = BlockLightProps::from_registry(registry, world.get_block(pos));

            for dir in Direction::ALL {
                let Some(next) = pos.checked_offset(dir) else {
                    continue;
                };
                if !next.is_in_bounds() {
                    continue;
                }
                let next_chunk = next.chunk_pos();
                if restrict_to_relit_set {
                    if !self.relit_set.contains(&next_chunk) {
                        continue;
                    }
                } else if !world.contains_chunk(next_chunk) {
                    continue;
                }

                let props_b = BlockLightProps::from_registry(registry, world.get_block(next));
                let incoming = match channel {
                    LightChannel::Sky => transfer_sky(props_a, level, props_b, dir),
                    LightChannel::Block => transfer_block(props_a, level, props_b, dir),
                };
                if incoming > get_light(world, next, channel) {
                    set_light(world, next, channel, incoming, stats);
                    self.add_queue.push_back(next);
                    stats.record_queue_len(self.add_queue.len());
                }
            }
        }
    }
}

#[inline]
fn intrinsic_source_level(pos: BlockPos, props: BlockLightProps, channel: LightChannel) -> u8 {
    match channel {
        LightChannel::Block => props.emission,
        LightChannel::Sky => {
            if pos.y == MAX_Y {
                virtual_sky_entry(props)
            } else {
                0
            }
        }
    }
}

#[inline]
fn get_light(world: &World, pos: BlockPos, channel: LightChannel) -> u8 {
    match channel {
        LightChannel::Sky => world.get_sky_light(pos),
        LightChannel::Block => world.get_block_light(pos),
    }
}

#[inline]
fn set_light(
    world: &mut World,
    pos: BlockPos,
    channel: LightChannel,
    level: u8,
    stats: &mut LightStats,
) {
    match channel {
        LightChannel::Sky => {
            if let Ok(prev) = world.set_sky_light(pos, level) {
                if prev != level {
                    stats.sky_cells_changed += 1;
                }
            }
        }
        LightChannel::Block => {
            if let Ok(prev) = world.set_block_light(pos, level) {
                if prev != level {
                    stats.block_cells_changed += 1;
                }
            }
        }
    }
}
