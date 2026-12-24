# R1 Design Note: `zc-lighting`

Status: Design before implementation (R1).
Contract inputs: `docs/guides/zc-registry.md`, `docs/guides/zc-world.md`, `docs/ARCHITECTURE.md`, `R1-NEON-BRIEF.md`.

## 1. Public API Surface

`zc-lighting` depends only on `zc-registry` and `zc-world` (zero external dependencies, `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, portable to native and `wasm32`).

```rust
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct LightStats {
    pub sky_cells_changed: u64,
    pub block_cells_changed: u64,
    pub cells_visited: u64,
    pub peak_queue_len: usize,
    pub skipped_unloaded_chunks: usize,
}

#[derive(Clone, Debug, Default)]
pub struct LightEngine { /* reusable scratch queues and sorted chunk buffers */ }

impl LightEngine {
    pub fn new() -> Self;

    pub fn relight_chunks(
        &mut self,
        world: &mut World,
        registry: &Registry,
        chunks: &[ChunkPos],
    ) -> LightStats;

    pub fn relight_chunk(
        &mut self,
        world: &mut World,
        registry: &Registry,
        chunk: ChunkPos,
    ) -> LightStats;

    pub fn on_block_changed(
        &mut self,
        world: &mut World,
        registry: &Registry,
        pos: BlockPos,
        old: BlockStateId,
        new: BlockStateId,
    ) -> LightStats;
}
```

### Error Policy
All entry points are infallible and return `LightStats`:
- `relight_chunks` deduplicates and sorts the input slice, skips unloaded `ChunkPos` entries, and counts them in `skipped_unloaded_chunks`.
- `relight_chunk` is a 1-line wrapper calling `self.relight_chunks(world, registry, &[chunk])`.
- `on_block_changed` is a no-op (returning zeroed `LightStats`) when `old == new`, `!pos.is_in_bounds()`, or `!world.contains_chunk(pos.chunk_pos())`.
- If `Registry::get` returns `None` for an unknown `BlockStateId`, `zc-lighting` treats it conservatively as air-like (`opacity = 0, emission = 0, face_occlusion = 0`) rather than panicking.

## 2. Transfer Rules & Model Refinement

Two independent channels (`0..=15`) propagate across the 6-neighbourhood in `Direction::ALL` order.

### Sky Light Transfer (`a -> b` in direction `dir`)
1. If `def_a.occludes_face(dir.face_mask())` or `def_b.occludes_face(dir.opposite().face_mask())`, transferred level is `0`.
2. Sky-column exception: if `dir == Direction::Down && level_a == 15 && def_b.opacity == 0`, transferred level is `15`.
3. Otherwise: `level_a.saturating_sub(def_b.opacity.max(1))`.

### Block Light Transfer (`a -> b` in direction `dir`) — Concrete Refinement
The brief specifies that if `A` occludes the exit face toward `B` or `B` occludes the entry face, no light passes, and that emitters with `opacity == 15` still light their neighbours. However, `docs/guides/zc-registry.md` documents `face_occlusion = NONE` only for `zc:lava`, `zc:oak_leaves`, and slabs (`NEG_Y`/`POS_Y`), leaving `face_occlusion` unspecified for full-cube emitters (`zc:glowstone`, `zc:redstone_lamp_lit`).

If a full-cube emitter in the real `zc-registry` has `face_occlusion = face_mask::ALL` (natural for an opaque full cube), a literal exit-face check on `A` would block glowstone and lit redstone lamps from lighting any neighbour, breaking Fixture 3.

Refinement: for **block light**, a block's own `emission` radiates from its outer surface even if `def_a.occludes_face(dir.face_mask())` is true, while pass-through light from other sources is still blocked by `def_a.occludes_face(dir.face_mask())` and entry into `B` is still blocked by `def_b.occludes_face(dir.opposite().face_mask())`:

```rust
if def_b.occludes_face(dir.opposite().face_mask()) {
    return 0;
}
let out_level = if def_a.occludes_face(dir.face_mask()) {
    def_a.emission
} else {
    level_a
};
out_level.saturating_sub(def_b.opacity.max(1))
```

Properties:
- Identical to the brief's rule for every non-emitting block (`emission == 0`) and every non-occluding emitter (`torch`, `lantern`, `lava`).
- Makes full-cube emitters (`glowstone`, `redstone_lamp_lit`) work identically regardless of whether `zc-registry` sets `face_occlusion = ALL` or `NONE`.
- Remains strictly monotone and bounded on `0..=15`, preserving unique fixed-point convergence.

## 3. Queue Design & Allocation Behaviour

`LightEngine` owns plain-data reusable buffers (no trait objects, no per-call allocations after warm-up):
- `add_queue: VecDeque<BlockPos>` (12 bytes/entry). Storing only `BlockPos` and reading live light from `World` on pop prevents stale-level ghosts when a boundary survivor is later zeroed during removal.
- `remove_queue: VecDeque<(BlockPos, u8)>` (16 bytes/entry). Stores the pre-zeroing light level because removal zeroes the cell in `World` upon enqueue (which also serves as the visited guard).
- `reseed_buf: Vec<(BlockPos, u8)>` — collects emitters (block) or `y == MAX_Y` virtual-sky cells (sky) that were zeroed during removal so they are restored before the add BFS runs.
- `relit_chunks: Vec<ChunkPos>` and `relit_set: HashSet<ChunkPos>` — deduplicated, sorted working set for `relight_chunks` (iteration always uses the sorted `Vec`; `HashSet` is used only for O(1) membership checks, never iterated).

## 4. Full Relight (`relight_chunks`) & Open-Sky Fast Path

1. **Canonicalize input:** copy `chunks` into `relit_chunks`, `sort_unstable()`, `dedup()`. Partition out unloaded chunks into `skipped_unloaded_chunks` and populate `relit_set` with the remaining loaded chunks.
2. **Initialize sections & fast-path uniform fills:**
   For each `cpos` in `relit_chunks` (in sorted order):
   - Compute `max_lb_y = column.light_blocking_map().iter().copied().max().unwrap_or(EMPTY_HEIGHTMAP_VALUE)`.
   - For each section `sy in 0..16` (`sec_min_y = MIN_Y + sy * 16`):
     - `fill_block_light(0)` (O(1), drops heap array).
     - If `max_lb_y < sec_min_y`: `fill_sky_light(15)` (O(1), zero heap allocation, **0 BFS visits**).
     - Else: `fill_sky_light(0)` (O(1), lazy allocation on demand).
   - Because `ChunkSection::fill_*` via `get_chunk_mut` bypasses `World` dirty tracking, mark `cpos` dirty (`mark_chunk_dirty`) and mark adjacent loaded neighbour sections dirty so `zc-meshing` sees updated border light.
3. **Sky seeding (without visiting open-sky sections):**
   For each `cpos` in `relit_chunks`, for each `(lx, lz)` in `0..16 × 0..16`:
   - Let `h = column.light_blocking_height(lx, lz) as i32`.
   - For `y` in `(h + 1)..=min(MAX_Y, non_uniform_top_y(cpos))`, set `sky_light = 15` directly (not pushed to BFS).
   - Downward seed: if `h == MAX_Y`, apply virtual-sky transfer into `(x, MAX_Y, z)` and enqueue if `> 0`; else if `h >= MIN_Y`, apply downward transfer from `(x, h + 1, z)` (sky 15) into `(x, h, z)` and enqueue `(x, h, z)` if `> 0`.
   - Horizontal cliff-face seeds: for each horizontal `dir` whose neighbour column `(nx, nz)` is in `relit_set` with `nh = neighbor.light_blocking_height(nlx, nlz) as i32`: for `y` in `(h + 1)..=nh`, apply `transfer_sky(open_sky_cell, 15, neighbor_cell, dir)` and enqueue `(nx, y, nz)` if improved.
   - Loaded outside-region boundary sources: for each loaded horizontal neighbour chunk `ncpos` not in `relit_set`, scan non-zero border sections (skipping sections where `cpos` is uniformly 15 or `ncpos` is uniformly 0) and seed improved border cells into `add_queue`.
4. **Block seeding:**
   For each `cpos` in `relit_chunks`, for each non-empty section (`!section.is_empty()`), scan for blocks with `emission > 0`, set `block_light = emission`, and push to `add_queue`. Seed non-zero border cells from loaded outside-region neighbour chunks.
5. **BFS propagation:**
   Drain `add_queue` in FIFO order, expanding neighbours in `Direction::ALL` order, updating only chunks in `relit_set`. Track `cells_visited` (queue pops), `*_cells_changed`, and `peak_queue_len`.

## 5. Incremental Update (`on_block_changed`)

Caller calls `world.set_block(pos, new, registry)` first, then `engine.on_block_changed(world, registry, pos, old, new)`. Because `set_block` does not alter light arrays, `world.get_*_light(pos)` still holds the pre-edit light level.

For each channel (Block, then Sky):
1. **Determine if removal is required:**
   Let `old_level = get_light(pos)`. Removal is triggered iff `old_level > 0` and any of:
   - `def_new.opacity > def_old.opacity`,
   - `(def_new.face_occlusion & !def_old.face_occlusion) != 0` (catches placing a bottom slab where `pos`'s own light stays 15 while its downward exit face becomes occluded),
   - (Block only) `def_new.emission < def_old.emission`.
2. **Removal BFS:**
   Zero `pos` and push `(pos, old_level)` to `remove_queue`. While popping `(p, lvl)`:
   - For each in-bounds, loaded neighbour `n = p.offset(dir)`:
     - Let `cur = get_light(n)`. If `cur == 0`, continue.
     - Determine if `n` could have been fed by `p`:
       - Sky downward 15 exception: `channel == Sky && dir == Direction::Down && lvl == 15` (always removes `cur == 15` or `< 15`).
       - Otherwise: `cur < lvl`.
     - If removable: zero `n`, push `(n, cur)` to `remove_queue`. If `n` is itself an intrinsic source (Block: `def_n.emission > 0`; Sky: `n.y == MAX_Y` with non-zero virtual-sky transfer), push `(n, intrinsic_level)` to `reseed_buf`.
     - Else (`cur >= lvl`): push `n` to `add_queue` as a surviving boundary source.
3. **Reseed & local add seeding:**
   - Apply all entries in `reseed_buf` (setting light if higher and pushing to `add_queue`).
   - Apply `pos`'s own intrinsic source (Block: `def_new.emission`; Sky: virtual sky if `pos.y == MAX_Y`).
   - If `get_light(pos) > 0`, push `pos` to `add_queue` (covers removing a slab or reducing occlusion when `pos`'s own level did not change).
   - For every in-bounds, loaded neighbour `n` of `pos`: if `get_light(n) > 0`, push `n` to `add_queue` (covers light entering `pos` from surviving neighbours, including roof removal where `above` has sky 15).
4. **Add BFS:**
   Drain `add_queue` across all loaded chunks (never touching unloaded chunks or out-of-bounds Y).

## 6. Boundary Behaviour at Unloaded Chunks

- `zc-world` returns `UNLOADED_SKY_LIGHT = 15` from `World::get_sky_light` on unloaded chunks (designed for meshing padding). `zc-lighting` **never** reads light from unloaded chunks as a propagation source: every neighbour check is gated by `world.contains_chunk(n.chunk_pos())`.
- Unloaded chunks therefore contribute `0` sky and `0` block light across horizontal seams (only the virtual sky layer at `y = MAX_Y + 1` above loaded chunks contributes sky 15).
- **Consequence (seams):** A torch or open-sky overhang near an unloaded chunk edge cannot illuminate the unloaded chunk until it loads; conversely, a chunk loaded next to an already-lit chunk will not push its own torches into the older chunk if only the new chunk is relit.
- **Caller obligation:** When a new chunk loads, call `relight_chunks` on the newly loaded chunk (and, if torches/overhangs in the new chunk should light the already-loaded border, include its loaded neighbours or trigger incremental border updates).

## 7. Complexity

- `relight_chunks` on `N` chunks: `O(N * 256)` heightmap scans + `O(N * 16)` section fills + `O(V_lit)` BFS visits, where `V_lit` excludes all uniform open-sky sections, empty block-light sections, and unlit solid stone interiors.
- `on_block_changed`: bounded by the light radius (at most 15 Manhattan steps for block light; for sky roof edits, bounded by the affected column height × horizontal radius 15). Zero heap allocations after warm-up.
