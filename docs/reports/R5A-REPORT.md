# ZaCraftntion R5a Report: `zc-physics`

## 1. Design Summary

`zc-physics` implements the R5a collision, movement, voxel raycast, medium query, and movement-constants core with zero external dependencies, `#![forbid(unsafe_code)]`, and full `wasm32` portability:

- **Precision & determinism:** All physics math uses IEEE-754 `f64` (avoiding `mul_add` FMA divergence) with feet-centre entity coordinates (`Aabb::from_feet_center`, `Aabb::from_player_feet`). No `HashMap` iteration and zero heap allocations in all hot paths (proven structurally; runtime `GlobalAlloc` counter omitted due to `#![forbid(unsafe_code)]`).
- **Swept collision & step assist:** Exact per-axis swept AABB resolution (`Y` first, then dominant horizontal axis with `X`-before-`Z` tie-break), direct plane snapping + `CONTACT_EPS = 1e-7` for exact resting contact without jitter or penetration, mathematically immune to tunnelling at any finite velocity, plus grounded 0.6-block step-assist that clears `0.5` slabs and rejects `1.0` full blocks and low ceilings.
- **Boundaries:** Unloaded horizontal chunks act as solid unit cubes at all `y` (including `y > MAX_Y`), `y < MIN_Y` (`-64`) acts as a solid floor, and `y > MAX_Y` (`191`) in loaded chunks is open air.
- **Voxel raycast (3D DDA):** Amanatides & Woo DDA with exact per-shape ray-vs-AABB hit testing (`FullCube`/`NonFull` unit cube, `SlabBottom` `[0, 0.5]`, `SlabTop` `[0.5, 1.0]`), fixed `X < Y < Z` tie-breaking, `distance = 0.0` origin-inside-solid policy, fluid pass-through, and immediate termination (`None`) at unloaded chunk boundaries or `y < MIN_Y`.
- **Medium queries & constants:** `query_point_medium` and `query_aabb_medium` detect `Air`, `Water`, and `Lava` overlap via `RenderLayer::Fluid` + `builtin::LAVA`/`"zc:lava"`, paired with `FluidConstants` and `integrate_vertical_step`.

## 2. Movement & Fluid Constants Table

| Constant | Value | Units | Gameplay Consequence |
|---|---|---|---|
| `DEFAULT_TICK_DT` | `0.05` | s | Reference 20 TPS simulation tick |
| `PLAYER_WIDTH` / `PLAYER_HALF_WIDTH` | `0.6` / `0.3` | blocks | Standard voxel player horizontal footprint |
| `PLAYER_HEIGHT` / `PLAYER_EYE_HEIGHT` | `1.8` / `1.62` | blocks | Fits under 2-block ceilings with `0.2` clearance |
| `STEP_HEIGHT` | `0.6` | blocks | Smoothly steps up `0.5` slabs; rejects `1.0` full blocks |
| `GRAVITY` | `28.0` | blocks/s² | `-1.4` blocks/s per 20 TPS tick |
| `JUMP_VELOCITY` | `8.4` | blocks/s | Exact apex **`1.2600` blocks** (midpoint 20 TPS & continuous; `1.4700` under move-then-gravity Euler — both in `[1.25, 1.5)`), `0.30` s (6 ticks) to apex, `0.60` s (12 ticks) flat air time |
| `TERMINAL_VELOCITY` | `54.0` | blocks/s | **`2.70` blocks/tick** at 20 TPS (within 2.5–3.0 target); reached in `1.93` s (`~52.1` blocks) |
| `WALK_SPEED` | `4.317` | blocks/s | `0.216` blocks/tick |
| `SPRINT_SPEED` | `5.612` | blocks/s | `1.30×` walk (`0.281` blocks/tick) |
| `SNEAK_SPEED` | `1.295` | blocks/s | `0.30×` walk (`0.065` blocks/tick) |
| `GROUND_ACCELERATION` | `40.0` | blocks/s² | Reaches walk speed in `~0.11` s (~2 ticks) |
| `GROUND_FRICTION` | `12.0` | s⁻¹ | Crisp stop from walk speed in `~0.3` s |
| `AIR_ACCELERATION` | `8.0` | blocks/s² | 20% of ground acceleration for mid-air steering |
| `AIR_DRAG` | `1.0` | s⁻¹ | Mild horizontal air damping |
| `WATER_GRAVITY_SCALE` | `0.25` | ratio | Effective gravity `7.0` blocks/s² in water |
| `WATER_DRAG` | `4.0` | s⁻¹ | Viscous damping in water |
| `WATER_SWIM_THRUST` | `14.0` | blocks/s² | Net `+7.0` blocks/s² upward swim acceleration |
| `WATER_MAX_SPEED` | `2.2` | blocks/s | Horizontal swim speed cap |
| `LAVA_GRAVITY_SCALE` | `0.20` | ratio | Effective gravity `5.6` blocks/s² in lava |
| `LAVA_DRAG` | `8.0` | s⁻¹ | Heavy viscous drag in lava |
| `LAVA_SWIM_THRUST` | `10.0` | blocks/s² | Net `+4.4` blocks/s² upward climb in lava |
| `LAVA_MAX_SPEED` | `1.2` | blocks/s | Heavy horizontal slowdown in lava |

## 3. Verification & Test Suite

Commands run on the workspace (with labelled test doubles):
- `cargo fmt --all -- --check` — **pass** (0 diffs)
- `cargo clippy --all-targets -- -D warnings -W clippy::pedantic` — **pass** (0 warnings)
- `cargo test --workspace` — **20 integration tests + 1 doc-test = 21 passed, 0 failed, 0 ignored**
- `cargo build --release --workspace` — **pass**

Integration tests (`crates/zc-physics/tests/physics_tests.rs`):
1. `fall_and_land_exact_and_100_resting_ticks` — exact landing at `y = 1.0`, `on_ground`, zero penetration, bit-exact stability across 100 resting ticks.
2. `jump_arc_apex_in_range_20_tps_and_euler` — 20 TPS midpoint apex (`1.26` blocks, tick 6), 20 TPS move-then-gravity Euler apex (`1.47` blocks), and 60 TPS `dt`-invariance.
3. `wall_stop_and_tangential_slide` — flush wall clamp preserving full tangential Z displacement.
4. `ceiling_bonk_stops_upward_motion` — exact ceiling clamp at `y = 3.0` with `hit_head` and `contacts.pos_y`.
5. `inside_corner_stops_both_axes` — simultaneous X/Z stop in an L-corner without penetration.
6. `step_assist_slab_succeeds_full_block_and_low_ceiling_fail` — `0.5` slab step-up succeeds; `1.0` full block, low ceiling (`< 1.8` headroom), and airborne approaches fail.
7. `high_velocity_no_tunnelling_floor_and_wall` — no tunnelling at `-2.7`, `-15.0` (1-block floor), `+20.0` (1-block wall), and `-10.0` (0.5 slab).
8. `negative_coordinates_movement_and_collision` — landing, slab step-up, and wall stop in chunk `(-1, -1)` at `y = -20`.
9. `unloaded_chunk_barrier_and_vertical_world_bounds` — unloaded horizontal barrier (in-bounds & above `MAX_Y`), solid floor at `MIN_Y`, open air above `MAX_Y`.
10. `collision_shapes_and_non_full_deferral` — all `BlockShape` variants including `LANTERN` (`NonFull` -> `None`).
11. `fluid_no_collision_and_medium_detection` — non-collision through water/lava, point & AABB queries, flush-surface non-submersion, water+lava overlap (`Lava` dominant), `fluid_constants`.
12. `placement_overlap_and_spawn_safety` — `is_aabb_free` and `would_block_overlap_aabb` for solid, floor-adjacent, non-colliding, and unloaded-edge cases.
13. `raycast_all_six_faces` — all 6 `Direction` faces with exact `distance`, `hit_point`, `block_pos`, and `block_state`.
14. `raycast_slabs_targetable_and_passthrough` — `SlabBottom` top at `+0.5`, pass-through over empty upper half, `SlabTop` underside at `+0.5`, `TORCH`/`LANTERN` targetability.
15. `raycast_through_water_and_lava_to_solid_behind` — traverses fluids and hits solid stone behind.
16. `raycast_max_distance_miss_and_invalid_inputs` — exact reach boundary and invalid input guards (`ZERO`, negative, `NaN`).
17. `raycast_origin_inside_solid_and_negative_coords` — `t = 0.0` origin-inside-solid hit and negative-coordinate raycast.
18. `raycast_diagonal_tie_determinism_and_unloaded_stop` — repeatable diagonal corner raycast and termination at unloaded chunk gap.
19. `determinism_bit_for_bit_across_runs` — compound 25-tick movement + raycast scenario repeated bit-for-bit.
20. `far_coordinate_precision_and_type_sizes` — exact resting/wall collision at `x = 100_004` and `size_of` layout pins.
21. Crate doc-test (`crates/zc-physics/src/lib.rs`) — exercises jump integration, `move_and_collide`, and `raycast`.

## 4. Benchmark Numbers

Measured via `cargo run --release -p zc-physics --example bench_physics` on sandbox VM (`Intel Xeon Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1`; **not** the target Ryzen 5 3400G / Vega machine), 5×5-chunk (25-chunk) test-double terrain fixture, `500,000` ops per benchmark:

| Operation | Total Time (500k ops) | Latency |
|---|---|---|
| `move_and_collide (flat walk)` | `245.684 ms` | `491.37 ns/op` |
| `move_and_collide (slab step-up)` | `419.138 ms` | `838.28 ns/op` |
| `move_and_collide (wall slide)` | `641.356 ms` | `1,282.71 ns/op` |
| `raycast (5-block hit)` | `104.628 ms` | `209.26 ns/op` |
| `raycast (5-block air miss)` | `169.743 ms` | `339.49 ns/op` |
| `query_aabb_medium (water)` | `48.731 ms` | `97.46 ns/op` |
| `is_aabb_free (player)` | `50.231 ms` | `100.46 ns/op` |

## 5. Public API Summary

- **Math:** `Vec3`, `Aabb`, `CONTACT_EPS`, `GROUND_PROBE_EPS`.
- **Shapes:** `collision_shape`, `block_collision_aabb`, `is_targetable`, `targeting_shape`.
- **Collision & Placement:** `AxisContacts`, `MoveResult`, `move_and_collide`, `is_aabb_free`, `would_block_overlap_aabb`.
- **Raycast:** `RaycastHit`, `raycast`.
- **Medium:** `Medium`, `MediumOverlap`, `query_point_medium`, `query_aabb_medium`.
- **Constants:** `constants::*`, `FluidConstants`, `WATER_FLUID`, `LAVA_FLUID`, `fluid_constants`, `integrate_vertical_step`.

## 6. Guide Gaps Found (`zc-registry.md` / `zc-world.md`)

1. **`zc-registry.md` — Missing collision bounds for `BlockShape::NonFull`:** `zc:lantern` has `has_collision = true` and `shape = NonFull`, but `BlockDef` has no sub-block bounds descriptor. Deferred to `None` in R5a per brief.
2. **`zc-registry.md` — No `FluidKind` / fluid descriptor:** Fluids are identified only via `RenderLayer::Fluid`; distinguishing water vs lava requires checking `builtin::LAVA` / `"zc:lava"`.
3. **`zc-registry.md` — Incomplete built-in `hardness`/`tool` listing:** Only a subset of the 25 built-ins have explicit `hardness` and `tool` values documented in Section 4 (unused by `zc-physics`, noted for test-double completeness).
4. **`zc-world.md` — Separate `contains_chunk` + `get_block` lookups:** Because `get_block` returns `AIR` for unloaded chunks, physics currently performs two chunk-map lookups per cell. An optional `World::try_get_block(BlockPos) -> Option<BlockStateId>` would halve chunk-map lookups in hot physics loops.

## 7. Deferred Items

- `BlockShape::NonFull` collision and sub-block targeting bounds (awaits `zc-registry` bounds extension).
- Multi-box block shapes (stairs, fences, walls, open doors).
- Entity-vs-entity collision and push-out (`zc-entities`).
- Streaming-aware unloaded-chunk freeze/pause policy (`zc-sim` + future streaming).
- Real-hardware feel and movement tuning on the owner's Ryzen 5 3400G + Vega iGPU after R5b `zc-sim` integration (no GPU, FPS, or feel claims made here).
