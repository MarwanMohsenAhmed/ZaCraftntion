//! Core `LightEngine` implementation: full chunk relight and incremental block-edit updates.

use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{BuildHasherDefault, Hasher};
use zc_registry::{BlockStateId, Registry};
use zc_world::{
    BlockPos, ChunkColumn, ChunkPos, Direction, SectionPos, World, EMPTY_HEIGHTMAP_VALUE,
    MAX_LIGHT, MAX_Y, MIN_Y, SECTION_COUNT, SECTION_SIZE, SECTION_VOLUME,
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

const SECTION_SIZE_I32: i32 = 16;
const SECTION_COUNT_I32: i32 = 16;
const CENTER_DIRTY_BIT: u32 = 1 << 13;

/// Fast zero-dependency integer hasher for `ChunkPos` and `SectionPos` scratch sets/maps.
///
/// Iteration order of these internal structures never affects output order or determinism.
#[derive(Default)]
struct PosHasher(u64);

impl Hasher for PosHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut h = self.0;
        for &b in bytes {
            h = h
                .wrapping_mul(0x517c_c1b7_2722_0a95)
                .wrapping_add(u64::from(b));
        }
        self.0 = h;
    }

    #[inline]
    fn write_i32(&mut self, i: i32) {
        let v = u64::from(i.cast_unsigned());
        self.0 = self.0.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ v.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    }
}

/// Batches per-cell dirty-section updates into a 27-bit exact face/edge/corner
/// neighborhood mask per touched section, then flushes once to `World`.
#[derive(Clone, Debug, Default)]
struct DirtyTracker {
    mru_pos: Option<SectionPos>,
    mru_mask: u32,
    map: HashMap<SectionPos, u32, BuildHasherDefault<PosHasher>>,
}

impl DirtyTracker {
    #[inline]
    fn clear(&mut self) {
        self.mru_pos = None;
        self.mru_mask = 0;
        self.map.clear();
    }

    #[inline]
    fn mark_cell(&mut self, spos: SectionPos, lx: usize, ly: usize, lz: usize) {
        let mask = cell_dirty_mask(lx, ly, lz);
        if self.mru_pos == Some(spos) {
            self.mru_mask |= mask;
            return;
        }
        if let Some(prev_pos) = self.mru_pos {
            *self.map.entry(prev_pos).or_insert(0) |= self.mru_mask;
        }
        self.mru_pos = Some(spos);
        self.mru_mask = mask;
    }

    fn flush_to_world(&mut self, world: &mut World) {
        if let Some(last_pos) = self.mru_pos.take() {
            let last_mask = self.mru_mask;
            self.mru_mask = 0;
            if self.map.is_empty() {
                flush_mask(world, last_pos, last_mask);
                return;
            }
            *self.map.entry(last_pos).or_insert(0) |= last_mask;
        }
        for (spos, mask) in self.map.drain() {
            flush_mask(world, spos, mask);
        }
    }
}

/// Exact 27-bit neighborhood mask `(dx + 1) * 9 + (dy + 1) * 3 + (dz + 1)`
/// matching `World::set_*_light`'s 1 / 2 / 4 / 8 dirty-section contract.
#[inline]
const fn cell_dirty_mask(lx: usize, ly: usize, lz: usize) -> u32 {
    let bx: u32 = match lx {
        0 => 0b011,
        15 => 0b110,
        _ => 0b010,
    };
    let by: u32 = match ly {
        0 => 0b011,
        15 => 0b110,
        _ => 0b010,
    };
    let bz: u32 = match lz {
        0 => 0b011,
        15 => 0b110,
        _ => 0b010,
    };
    let m_yz = ((by & 1) * bz) | (((by >> 1) & 1) * (bz << 3)) | (((by >> 2) & 1) * (bz << 6));
    ((bx & 1) * m_yz) | (((bx >> 1) & 1) * (m_yz << 9)) | (((bx >> 2) & 1) * (m_yz << 18))
}

#[inline]
fn flush_mask(world: &mut World, spos: SectionPos, mut mask: u32) {
    if mask == CENTER_DIRTY_BIT {
        world.mark_section_dirty(spos);
        return;
    }
    while mask != 0 {
        let bit = mask.trailing_zeros();
        mask &= mask - 1;
        let dx = i32::try_from(bit / 9).unwrap_or(1) - 1;
        let dy = i32::try_from((bit / 3) % 3).unwrap_or(1) - 1;
        let dz = i32::try_from(bit % 3).unwrap_or(1) - 1;
        let Some(nx) = spos.x.checked_add(dx) else {
            continue;
        };
        let Some(nz) = spos.z.checked_add(dz) else {
            continue;
        };
        let ny = spos.y + dy;
        if (0..SECTION_COUNT_I32).contains(&ny) {
            world.mark_section_dirty(SectionPos::new(nx, ny, nz));
        }
    }
}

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
    relit_set: HashSet<ChunkPos, BuildHasherDefault<PosHasher>>,
    chunk_max_lb: Vec<i16>,
    dirty: DirtyTracker,
}

impl LightEngine {
    /// Creates a new `LightEngine` with empty scratch buffers.
    #[must_use]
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
        self.dirty.clear();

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

        // Phase 1: Compute per-chunk max light-blocking height and reset sections via
        // `World::fill_section_*_light` (automatic 3x3x3 dirtying + no-op suppression).
        self.chunk_max_lb.reserve(self.relit_chunks.len());
        for i in 0..self.relit_chunks.len() {
            let cpos = self.relit_chunks[i];
            let (max_lb, block_was_zero, sky_was_target) = {
                let col = world
                    .get_chunk(cpos)
                    .expect("relit chunk verified as loaded");
                let max_lb = col
                    .light_blocking_map()
                    .iter()
                    .copied()
                    .max()
                    .unwrap_or(EMPTY_HEIGHTMAP_VALUE);
                let mut blk_z = [false; SECTION_COUNT];
                let mut sky_t = [false; SECTION_COUNT];
                for sy in 0..SECTION_COUNT {
                    let sec = col.section(sy).expect("section index in 0..16");
                    blk_z[sy] = !sec.has_block_light_storage() && sec.block_light_uniform() == 0;
                    let sec_min_y = section_min_y(sy);
                    let target_sky = if i32::from(max_lb) < sec_min_y {
                        MAX_LIGHT
                    } else {
                        0
                    };
                    sky_t[sy] =
                        !sec.has_sky_light_storage() && sec.sky_light_uniform() == target_sky;
                }
                (max_lb, blk_z, sky_t)
            };
            self.chunk_max_lb.push(max_lb);

            for sy in 0..SECTION_COUNT {
                let spos = cpos.section_pos(section_y_i32(sy));
                let _ = world.fill_section_block_light(spos, 0);
                if !block_was_zero[sy] {
                    stats.block_cells_changed += SECTION_VOLUME as u64;
                }

                let target_sky = if i32::from(max_lb) < section_min_y(sy) {
                    MAX_LIGHT
                } else {
                    0
                };
                let _ = world.fill_section_sky_light(spos, target_sky);
                if !sky_was_target[sy] {
                    stats.sky_cells_changed += SECTION_VOLUME as u64;
                }
            }
        }

        // Phase 2: Sky light seeding & propagation (confined to relit_set).
        self.seed_and_propagate_sky_region(world, registry, &mut stats);

        // Phase 3: Block light seeding & propagation (confined to relit_set).
        self.seed_and_propagate_block_region(world, registry, &mut stats);

        self.dirty.flush_to_world(world);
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

        let block_relevant = old_props.opacity.max(1) != new_props.opacity.max(1)
            || old_props.face_occlusion != new_props.face_occlusion
            || old_props.emission != new_props.emission;
        let sky_relevant = old_props.opacity != new_props.opacity
            || old_props.face_occlusion != new_props.face_occlusion;

        if !block_relevant && !sky_relevant {
            return stats;
        }

        self.dirty.clear();

        if block_relevant {
            self.update_channel_incremental(
                world,
                registry,
                pos,
                old_props,
                new_props,
                LightChannel::Block,
                &mut stats,
            );
        }

        if sky_relevant {
            self.update_channel_incremental(
                world,
                registry,
                pos,
                old_props,
                new_props,
                LightChannel::Sky,
                &mut stats,
            );
        }

        self.dirty.flush_to_world(world);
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
            let max_non_uniform_sy = y_to_section_index(max_lb);
            let non_uniform_top_y = section_min_y(max_non_uniform_sy) + SECTION_SIZE_I32 - 1;
            let end_y = non_uniform_top_y.min(MAX_Y);

            let col = world.get_chunk_mut(cpos).expect("loaded");
            let lb_map = *col.light_blocking_map();

            for sy in 0..=max_non_uniform_sy {
                let sec_min_y = section_min_y(sy);
                let sec_max_y = sec_min_y + SECTION_SIZE_I32 - 1;
                let spos = cpos.section_pos(section_y_i32(sy));
                let sec = col.section_mut(sy).expect("valid section");

                for lz in 0..SECTION_SIZE {
                    let row_base = lz << 4;
                    for lx in 0..SECTION_SIZE {
                        let h = i32::from(lb_map[row_base | lx]);
                        let start_y = (h + 1).max(MIN_Y);
                        if start_y > sec_max_y || end_y < sec_min_y {
                            continue;
                        }
                        let y_lo = start_y.max(sec_min_y);
                        let y_hi = end_y.min(sec_max_y);
                        let ly_lo = usize::try_from(y_lo - sec_min_y).unwrap_or(0);
                        let ly_hi = usize::try_from(y_hi - sec_min_y).unwrap_or(15);
                        for ly in ly_lo..=ly_hi {
                            if let Ok(prev) = sec.set_sky_light(lx, ly, lz, MAX_LIGHT) {
                                if prev != MAX_LIGHT {
                                    self.dirty.mark_cell(spos, lx, ly, lz);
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
            let lb_map = *world.get_chunk(cpos).expect("loaded").light_blocking_map();
            let base_x = cpos.min_block_x();
            let base_z = cpos.min_block_z();

            for lz in 0..SECTION_SIZE {
                let row_base = lz << 4;
                let wz = base_z.wrapping_add(i32::try_from(lz).unwrap_or(0));
                for lx in 0..SECTION_SIZE {
                    let h = i32::from(lb_map[row_base | lx]);
                    let wx = base_x.wrapping_add(i32::try_from(lx).unwrap_or(0));

                    // Downward seed from open sky into the highest light-blocking block at y = h.
                    if h >= MIN_Y {
                        let col = world.get_chunk_mut(cpos).expect("loaded");
                        let target_props =
                            BlockLightProps::from_registry(registry, col.get_block(lx, h, lz));
                        let incoming = virtual_sky_entry(target_props);
                        if incoming > col.get_sky_light(lx, h, lz) {
                            let sy = y_to_section_index(h);
                            let ly = y_to_local(h);
                            let spos = cpos.section_pos(section_y_i32(sy));
                            if let Ok(prev) = col.set_sky_light(lx, h, lz, incoming) {
                                if prev != incoming {
                                    self.dirty.mark_cell(spos, lx, ly, lz);
                                    stats.sky_cells_changed += 1;
                                }
                            }
                            if incoming > 1 {
                                self.add_queue.push_back(BlockPos::new(wx, h, wz));
                                stats.record_queue_len(self.add_queue.len());
                            }
                        }
                    }

                    // Horizontal cliff-face seeds from open-sky cells (y > h) into adjacent columns
                    // inside relit_set whose light_blocking_height nh >= y.
                    for dir in HORIZONTAL_DIRS {
                        let (dx, _, dz) = dir.offset();
                        let Some((ncpos, nlx, nlz, nx, nz)) =
                            step_horizontal_local(cpos, lx, lz, dx, dz)
                        else {
                            continue;
                        };
                        if !self.relit_set.contains(&ncpos) {
                            continue;
                        }
                        let ncol = world.get_chunk_mut(ncpos).expect("relit neighbor loaded");
                        let nh = i32::from(ncol.light_blocking_height(nlx, nlz));
                        if nh > h {
                            let start_y = (h + 1).max(MIN_Y);
                            for y in start_y..=nh.min(MAX_Y) {
                                let n_props = BlockLightProps::from_registry(
                                    registry,
                                    ncol.get_block(nlx, y, nlz),
                                );
                                let incoming = transfer_sky(
                                    BlockLightProps::OPEN_AIR,
                                    MAX_LIGHT,
                                    n_props,
                                    dir,
                                );
                                if incoming > ncol.get_sky_light(nlx, y, nlz) {
                                    let sy = y_to_section_index(y);
                                    let ly = y_to_local(y);
                                    let spos = ncpos.section_pos(section_y_i32(sy));
                                    if let Ok(prev) = ncol.set_sky_light(nlx, y, nlz, incoming) {
                                        if prev != incoming {
                                            self.dirty.mark_cell(spos, nlx, ly, nlz);
                                            stats.sky_cells_changed += 1;
                                        }
                                    }
                                    if incoming > 1 {
                                        self.add_queue.push_back(BlockPos::new(nx, y, nz));
                                        stats.record_queue_len(self.add_queue.len());
                                    }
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
            let col = world.get_chunk_mut(cpos).expect("loaded");
            for sy in 0..SECTION_COUNT {
                let sec = col.section_mut(sy).expect("valid section");
                if sec.is_empty() {
                    continue;
                }
                let sec_pos = cpos.section_pos(section_y_i32(sy));
                for ly in 0..SECTION_SIZE {
                    for lz in 0..SECTION_SIZE {
                        for lx in 0..SECTION_SIZE {
                            let id = sec.get_block(lx, ly, lz);
                            if id.is_air() {
                                continue;
                            }
                            let em = registry.get(id).map_or(0, |d| d.emission);
                            if em > 0 {
                                if let Ok(prev) = sec.set_block_light(lx, ly, lz, em) {
                                    if prev != em {
                                        self.dirty.mark_cell(sec_pos, lx, ly, lz);
                                        stats.block_cells_changed += 1;
                                    }
                                }
                                if em > 1 {
                                    let wp = BlockPos::from_section_local(sec_pos, lx, ly, lz);
                                    self.add_queue.push_back(wp);
                                    stats.record_queue_len(self.add_queue.len());
                                }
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

            for dir in HORIZONTAL_DIRS {
                let (dx, _, dz) = dir.offset();
                let Some(ncx) = cpos.x.checked_add(dx) else {
                    continue;
                };
                let Some(ncz) = cpos.z.checked_add(dz) else {
                    continue;
                };
                let ncpos = ChunkPos::new(ncx, ncz);
                if self.relit_set.contains(&ncpos) || !world.contains_chunk(ncpos) {
                    continue;
                }
                let into_region_dir = dir.opposite();

                for sy in 0..SECTION_COUNT {
                    let sec_min_y = section_min_y(sy);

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

                    self.seed_external_section_face(
                        world,
                        registry,
                        cpos,
                        ncpos,
                        sy,
                        dir,
                        into_region_dir,
                        channel,
                        stats,
                    );
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn seed_external_section_face(
        &mut self,
        world: &mut World,
        registry: &Registry,
        cpos: ChunkPos,
        ncpos: ChunkPos,
        sy: usize,
        dir: Direction,
        into_region_dir: Direction,
        channel: LightChannel,
        stats: &mut LightStats,
    ) {
        let sec_min_y = section_min_y(sy);
        let section_pos = cpos.section_pos(section_y_i32(sy));

        // Scan the 16x16 face along this border in deterministic (ly, u) order.
        for ly in 0..SECTION_SIZE {
            let y = sec_min_y + i32::try_from(ly).unwrap_or(0);
            for u in 0..SECTION_SIZE {
                let (dst_x, dst_z, src_x, src_z) = match dir {
                    Direction::South => (u, SECTION_SIZE - 1, u, 0),
                    Direction::North => (u, 0, u, SECTION_SIZE - 1),
                    Direction::East => (SECTION_SIZE - 1, u, 0, u),
                    Direction::West => (0, u, SECTION_SIZE - 1, u),
                    _ => unreachable!(),
                };

                let (out_level, out_block) = {
                    let ncol = world.get_chunk(ncpos).expect("loaded");
                    let nsec = ncol.section(sy).expect("valid section");
                    let lvl = match channel {
                        LightChannel::Sky => nsec.get_sky_light(src_x, ly, src_z),
                        LightChannel::Block => nsec.get_block_light(src_x, ly, src_z),
                    };
                    if lvl == 0 {
                        continue;
                    }
                    (lvl, nsec.get_block(src_x, ly, src_z))
                };

                let out_props = BlockLightProps::from_registry(registry, out_block);
                let in_col = world.get_chunk_mut(cpos).expect("loaded");
                let in_sec = in_col.section_mut(sy).expect("valid section");
                let in_props =
                    BlockLightProps::from_registry(registry, in_sec.get_block(dst_x, ly, dst_z));
                let incoming = match channel {
                    LightChannel::Sky => {
                        transfer_sky(out_props, out_level, in_props, into_region_dir)
                    }
                    LightChannel::Block => {
                        transfer_block(out_props, out_level, in_props, into_region_dir)
                    }
                };
                let cur = match channel {
                    LightChannel::Sky => in_sec.get_sky_light(dst_x, ly, dst_z),
                    LightChannel::Block => in_sec.get_block_light(dst_x, ly, dst_z),
                };
                if incoming > cur {
                    let changed = match channel {
                        LightChannel::Sky => in_sec
                            .set_sky_light(dst_x, ly, dst_z, incoming)
                            .is_ok_and(|prev| prev != incoming),
                        LightChannel::Block => in_sec
                            .set_block_light(dst_x, ly, dst_z, incoming)
                            .is_ok_and(|prev| prev != incoming),
                    };
                    if changed {
                        self.dirty.mark_cell(section_pos, dst_x, ly, dst_z);
                        record_cell_change(stats, channel);
                    }
                    if incoming > 1 {
                        let target = BlockPos::new(
                            cpos.min_block_x()
                                .wrapping_add(i32::try_from(dst_x).unwrap_or(0)),
                            y,
                            cpos.min_block_z()
                                .wrapping_add(i32::try_from(dst_z).unwrap_or(0)),
                        );
                        self.add_queue.push_back(target);
                        stats.record_queue_len(self.add_queue.len());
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
        let opacity_increased = match channel {
            LightChannel::Sky => new_props.opacity > old_props.opacity,
            LightChannel::Block => new_props.opacity.max(1) > old_props.opacity.max(1),
        };
        let emission_decreased =
            channel == LightChannel::Block && new_props.emission < old_props.emission;

        let needs_removal =
            old_level > 0 && (opacity_increased || newly_occluded || emission_decreased);

        if needs_removal {
            self.set_light_tracked(world, pos, channel, 0, stats);
            self.remove_queue.push_back((pos, old_level));
            stats.record_queue_len(self.remove_queue.len());
            self.drain_remove_bfs(world, registry, channel, stats);
        }

        // Apply any zeroed intrinsic sources collected during removal.
        for i in 0..self.reseed_buf.len() {
            let (rpos, rlvl) = self.reseed_buf[i];
            if rlvl > get_light(world, rpos, channel) {
                self.set_light_tracked(world, rpos, channel, rlvl, stats);
                if rlvl > 1 {
                    self.add_queue.push_back(rpos);
                    stats.record_queue_len(self.add_queue.len());
                }
            }
        }
        self.reseed_buf.clear();

        // Apply `pos`'s own intrinsic source (emitter for Block, virtual sky at MAX_Y for Sky).
        let self_intrinsic = intrinsic_source_level(pos, new_props, channel);
        if self_intrinsic > get_light(world, pos, channel) {
            self.set_light_tracked(world, pos, channel, self_intrinsic, stats);
        }

        // If `pos` can propagate light out (level > 1), enqueue it.
        if get_light(world, pos, channel) > 1 {
            self.add_queue.push_back(pos);
            stats.record_queue_len(self.add_queue.len());
        }

        // Seed all loaded neighbors of `pos` that can transfer light into `pos`.
        for dir in Direction::ALL {
            let Some(next) = pos.checked_offset(dir) else {
                continue;
            };
            if !next.is_in_bounds() || !world.contains_chunk(next.chunk_pos()) {
                continue;
            }
            if get_light(world, next, channel) > 1 {
                self.add_queue.push_back(next);
                stats.record_queue_len(self.add_queue.len());
            }
        }

        self.drain_add_bfs(world, registry, channel, false, stats);
    }

    fn drain_remove_bfs(
        &mut self,
        world: &mut World,
        registry: &Registry,
        channel: LightChannel,
        stats: &mut LightStats,
    ) {
        while let Some((p, lvl)) = self.remove_queue.pop_front() {
            stats.cells_visited += 1;

            let cpos = p.chunk_pos();
            let (lx, _, lz) = p.local_coords();
            let mut cross_chunk = [(Direction::Up, BlockPos::default()); 2];
            let mut cross_count = 0usize;

            if let Some(col) = world.get_chunk_mut(cpos) {
                for dir in Direction::ALL {
                    let Some(next) = p.checked_offset(dir) else {
                        continue;
                    };
                    if !next.is_in_bounds() {
                        continue;
                    }
                    let (dx, _, dz) = dir.offset();
                    let crosses = (dx < 0 && lx == 0)
                        || (dx > 0 && lx == 15)
                        || (dz < 0 && lz == 0)
                        || (dz > 0 && lz == 15);
                    if crosses {
                        cross_chunk[cross_count] = (dir, next);
                        cross_count += 1;
                        continue;
                    }
                    self.visit_remove_neighbor(col, cpos, next, dir, lvl, registry, channel, stats);
                }
            }

            for &(dir, next) in &cross_chunk[..cross_count] {
                let ncpos = next.chunk_pos();
                if let Some(ncol) = world.get_chunk_mut(ncpos) {
                    self.visit_remove_neighbor(
                        ncol, ncpos, next, dir, lvl, registry, channel, stats,
                    );
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    fn visit_remove_neighbor(
        &mut self,
        col: &mut ChunkColumn,
        cpos: ChunkPos,
        next: BlockPos,
        dir: Direction,
        lvl: u8,
        registry: &Registry,
        channel: LightChannel,
        stats: &mut LightStats,
    ) {
        let (nlx, nly, nlz) = next.local_coords();
        let cur = get_col_light(col, nlx, next.y, nlz, channel);
        if cur == 0 {
            return;
        }
        let sky_down_15 =
            channel == LightChannel::Sky && matches!(dir, Direction::Down) && lvl == MAX_LIGHT;
        if cur < lvl || sky_down_15 {
            let spos = cpos.section_pos(section_y_i32(y_to_section_index(next.y)));
            if set_col_light(col, nlx, next.y, nlz, channel, 0) {
                self.dirty.mark_cell(spos, nlx, nly, nlz);
                record_cell_change(stats, channel);
            }
            self.remove_queue.push_back((next, cur));
            stats.record_queue_len(self.remove_queue.len());

            let intrinsic = match channel {
                LightChannel::Block => {
                    let id = col.get_block(nlx, next.y, nlz);
                    if id.is_air() {
                        0
                    } else {
                        registry.get(id).map_or(0, |d| d.emission)
                    }
                }
                LightChannel::Sky => {
                    if next.y == MAX_Y {
                        let props = BlockLightProps::from_registry(
                            registry,
                            col.get_block(nlx, next.y, nlz),
                        );
                        virtual_sky_entry(props)
                    } else {
                        0
                    }
                }
            };
            if intrinsic > 0 {
                self.reseed_buf.push((next, intrinsic));
            }
        } else if cur > 1 {
            self.add_queue.push_back(next);
            stats.record_queue_len(self.add_queue.len());
        }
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

            let cpos = pos.chunk_pos();
            let (lx, _, lz) = pos.local_coords();
            let mut cross_chunk = [(Direction::Up, BlockPos::default()); 2];
            let mut cross_count = 0usize;

            let (level, props_a) = {
                let Some(col) = world.get_chunk_mut(cpos) else {
                    continue;
                };
                let level = get_col_light(col, lx, pos.y, lz, channel);
                if level <= 1 {
                    continue;
                }
                let props_a =
                    BlockLightProps::from_registry(registry, col.get_block(lx, pos.y, lz));

                for dir in Direction::ALL {
                    let Some(next) = pos.checked_offset(dir) else {
                        continue;
                    };
                    if !next.is_in_bounds() {
                        continue;
                    }
                    let (dx, _, dz) = dir.offset();
                    let crosses = (dx < 0 && lx == 0)
                        || (dx > 0 && lx == 15)
                        || (dz < 0 && lz == 0)
                        || (dz > 0 && lz == 15);
                    if crosses {
                        cross_chunk[cross_count] = (dir, next);
                        cross_count += 1;
                        continue;
                    }

                    let (nlx, nly, nlz) = next.local_coords();
                    let props_b =
                        BlockLightProps::from_registry(registry, col.get_block(nlx, next.y, nlz));
                    let incoming = match channel {
                        LightChannel::Sky => transfer_sky(props_a, level, props_b, dir),
                        LightChannel::Block => transfer_block(props_a, level, props_b, dir),
                    };
                    if incoming > get_col_light(col, nlx, next.y, nlz, channel) {
                        let spos = cpos.section_pos(section_y_i32(y_to_section_index(next.y)));
                        if set_col_light(col, nlx, next.y, nlz, channel, incoming) {
                            self.dirty.mark_cell(spos, nlx, nly, nlz);
                            record_cell_change(stats, channel);
                        }
                        if incoming > 1 {
                            self.add_queue.push_back(next);
                            stats.record_queue_len(self.add_queue.len());
                        }
                    }
                }
                (level, props_a)
            };

            for &(dir, next) in &cross_chunk[..cross_count] {
                let ncpos = next.chunk_pos();
                if restrict_to_relit_set && !self.relit_set.contains(&ncpos) {
                    continue;
                }
                let Some(ncol) = world.get_chunk_mut(ncpos) else {
                    continue;
                };
                let (nlx, nly, nlz) = next.local_coords();
                let props_b =
                    BlockLightProps::from_registry(registry, ncol.get_block(nlx, next.y, nlz));
                let incoming = match channel {
                    LightChannel::Sky => transfer_sky(props_a, level, props_b, dir),
                    LightChannel::Block => transfer_block(props_a, level, props_b, dir),
                };
                if incoming > get_col_light(ncol, nlx, next.y, nlz, channel) {
                    let spos = ncpos.section_pos(section_y_i32(y_to_section_index(next.y)));
                    if set_col_light(ncol, nlx, next.y, nlz, channel, incoming) {
                        self.dirty.mark_cell(spos, nlx, nly, nlz);
                        record_cell_change(stats, channel);
                    }
                    if incoming > 1 {
                        self.add_queue.push_back(next);
                        stats.record_queue_len(self.add_queue.len());
                    }
                }
            }
        }
    }

    #[inline]
    fn set_light_tracked(
        &mut self,
        world: &mut World,
        pos: BlockPos,
        channel: LightChannel,
        level: u8,
        stats: &mut LightStats,
    ) {
        let cpos = pos.chunk_pos();
        let Some(col) = world.get_chunk_mut(cpos) else {
            return;
        };
        let (lx, ly, lz) = pos.local_coords();
        if set_col_light(col, lx, pos.y, lz, channel, level) {
            self.dirty.mark_cell(pos.section_pos(), lx, ly, lz);
            record_cell_change(stats, channel);
        }
    }
}

/// Steps one block horizontally from `(cpos, lx, lz)` by `(dx, dz)` without `i32` overflow.
#[inline]
fn step_horizontal_local(
    cpos: ChunkPos,
    lx: usize,
    lz: usize,
    dx: i32,
    dz: i32,
) -> Option<(ChunkPos, usize, usize, i32, i32)> {
    let (ncx, nlx) = if dx < 0 && lx == 0 {
        (cpos.x.checked_sub(1)?, 15)
    } else if dx > 0 && lx == 15 {
        (cpos.x.checked_add(1)?, 0)
    } else {
        (cpos.x, usize::try_from(i32::try_from(lx).ok()? + dx).ok()?)
    };
    let (ncz, nlz) = if dz < 0 && lz == 0 {
        (cpos.z.checked_sub(1)?, 15)
    } else if dz > 0 && lz == 15 {
        (cpos.z.checked_add(1)?, 0)
    } else {
        (cpos.z, usize::try_from(i32::try_from(lz).ok()? + dz).ok()?)
    };
    let ncpos = ChunkPos::new(ncx, ncz);
    let nx = ncpos
        .min_block_x()
        .wrapping_add(i32::try_from(nlx).unwrap_or(0));
    let nz = ncpos
        .min_block_z()
        .wrapping_add(i32::try_from(nlz).unwrap_or(0));
    Some((ncpos, nlx, nlz, nx, nz))
}

#[inline]
const fn section_y_i32(sy: usize) -> i32 {
    match sy {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        5 => 5,
        6 => 6,
        7 => 7,
        8 => 8,
        9 => 9,
        10 => 10,
        11 => 11,
        12 => 12,
        13 => 13,
        14 => 14,
        _ => 15,
    }
}

#[inline]
const fn section_min_y(sy: usize) -> i32 {
    MIN_Y + section_y_i32(sy) * SECTION_SIZE_I32
}

#[inline]
fn y_to_section_index(y: i32) -> usize {
    usize::try_from((y - MIN_Y) >> 4).unwrap_or(0)
}

#[inline]
fn y_to_local(y: i32) -> usize {
    usize::try_from(y & 15).unwrap_or(0)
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
fn get_col_light(col: &ChunkColumn, lx: usize, y: i32, lz: usize, channel: LightChannel) -> u8 {
    match channel {
        LightChannel::Sky => col.get_sky_light(lx, y, lz),
        LightChannel::Block => col.get_block_light(lx, y, lz),
    }
}

#[inline]
fn set_col_light(
    col: &mut ChunkColumn,
    lx: usize,
    y: i32,
    lz: usize,
    channel: LightChannel,
    level: u8,
) -> bool {
    match channel {
        LightChannel::Sky => col
            .set_sky_light(lx, y, lz, level)
            .is_ok_and(|prev| prev != level),
        LightChannel::Block => col
            .set_block_light(lx, y, lz, level)
            .is_ok_and(|prev| prev != level),
    }
}

#[inline]
fn record_cell_change(stats: &mut LightStats, channel: LightChannel) {
    match channel {
        LightChannel::Sky => stats.sky_cells_changed += 1,
        LightChannel::Block => stats.block_cells_changed += 1,
    }
}
