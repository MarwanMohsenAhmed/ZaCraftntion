# Library Guide: `zc-physics`

## 1. Purpose and Non-Goals

`zc-physics` owns deterministic voxel collision, swept AABB movement, block-targeting raycasts, fluid medium queries, and player movement/fluid constants for ZaCraftntion:
- Core `f64` math types (`Vec3`, `Aabb`) and contact tolerances (`CONTACT_EPS`, `GROUND_PROBE_EPS`).
- Registry-driven collision and targeting shape mapping (`collision_shape`, `block_collision_aabb`, `is_targetable`, `targeting_shape`).
- Exact per-axis swept AABB collision resolution with automatic step-assist (`move_and_collide`, `MoveResult`, `AxisContacts`).
- Placement and spawn-safety overlap queries (`is_aabb_free`, `would_block_overlap_aabb`).
- Deterministic 3D DDA voxel raycast with per-shape AABB hit testing (`raycast`, `RaycastHit`).
- Fluid medium overlap queries (`query_point_medium`, `query_aabb_medium`, `Medium`, `MediumOverlap`).
- Canonical player geometry, movement, and fluid constants (`constants::*`, `FluidConstants`, `fluid_constants`, `integrate_vertical_step`).

`zc-physics` deliberately does **not** own:
- Simulation tick scheduling, player input handling, or state integration loops (`zc-sim`).
- Entity-vs-entity collision, combat hitboxes, knockback, or pathfinding (`zc-entities`).
- Fluid flow simulation, buoyancy/drag state machines, or falling-block entities (`zc-behavior`).
- Camera transforms, view/projection matrices, or GPU rendering (`zc-render`, `zc-game`).
- World storage or block definitions (`zc-world`, `zc-registry`).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — reads `BlockStateId`, `BlockDef`, `BlockShape`, `RenderLayer`, `Registry`, and `builtin::LAVA`.
  - `zc-world` — reads `World`, `BlockPos`, `Direction`, `MIN_Y`, and `MAX_Y`.
- External crate dependencies: **none** (`std` only, including tests and benchmark).
- Platform portability: no OS, filesystem, GPU, window, or thread dependencies; `wasm32`-ready.
- Safety: `#![forbid(unsafe_code)]` is enforced in `src/lib.rs` and workspace lints.

## 3. Concepts and Invariants

- **Units and coordinate system:** Y-up, right-handed, 1 unit = 1 block, time in seconds, velocity in blocks/second. All physics math uses IEEE-754 `f64` without `f64::mul_add` (avoiding FMA divergence across CPUs/wasm32).
- **Entity position convention:** **Feet-centre** `(x, y, z)` where `(x, z)` is horizontal centre and `y = aabb.min.y` is the bottom of the feet. Standing flush on top of block `y = 63` places `feet_center.y == 64.0`. Eye position is `feet_center + (0, PLAYER_EYE_HEIGHT, 0)`.
- **Swept axis order:** `move_and_collide` resolves **`Y` first**, then the **dominant horizontal axis** (`X` then `Z` if `|dx| >= |dz|`, else `Z` then `X`).
- **Face snapping & resting contact:** When an axis sweep strikes a collider plane, the leading face of the moving AABB is snapped directly to that plane (preventing 1-ULP drift), and perpendicular-axis checks inset by `CONTACT_EPS = 1e-7`. Standing on a floor keeps `min.y` bit-exact over unlimited resting ticks with `on_ground == true` and zero penetration. After horizontal movement, `on_ground` is re-probed against the final resolved AABB so walking off a ledge never reports a phantom grounded state.
- **No tunnelling:** Each axis sweep checks all integer cells across the full signed displacement span (iterated in direction of motion with early exit on first blocking plane), making tunnelling through 1-block floors/walls or 0.5-block slabs impossible at any finite velocity.
- **Step assist (`STEP_HEIGHT = 0.6`):** Triggered only when grounded before horizontal motion and blocked on `X` or `Z`. Performs three exact sweeps (`+STEP_HEIGHT` up, horizontal `(dx, dz)`, `-actual_lift` down) and accepts the result only if squared horizontal progress increases (`+1e-9`), `min.y` rises (`> CONTACT_EPS`), and the stepped position is grounded/supported.
- **Collision & targeting shape mapping:**
  - `has_collision == false` or `BlockShape::Empty`: collision `None`.
  - `BlockShape::FullCube`: `[0, 1]^3`.
  - `BlockShape::SlabBottom`: `[0, 1] × [0, 0.5] × [0, 1]`.
  - `BlockShape::SlabTop`: `[0, 1] × [0.5, 1] × [0, 1]`.
  - `BlockShape::NonFull`: per-block local extents matching `zc-meshing`'s `non_full_extents` (keyed by `BlockStateId`, no dependency on `zc-meshing`):
    - `torch`, `redstone_torch` (lit + off): `[7/16, 0, 7/16]..[9/16, 10/16, 9/16]`.
    - `lantern`: `[5/16, 8/16, 5/16]..[11/16, 1, 11/16]`.
    - `lever` (off + on): `[6/16, 0, 6/16]..[10/16, 8/16, 10/16]`.
    - `redstone_wire` (all powers): `[0, 0, 0]..[1, 1/16, 1]`.
    - Unknown/custom `NonFull`: centred fallback `[4/16, 4/16, 4/16]..[12/16, 12/16, 12/16]`.
    - Collision applies only when `def.has_collision` is `true` (today: `lantern`; torch/wire/lever stay walk-through `None`).
- **Fluid medium height:** Surface height is `14/16 * level/8` where `level = builtin::fluid_level(id).unwrap_or(8)` (source = `14/16 = 0.875`). `query_point_medium` returns fluid only when fractional Y inside the cell is `< surface_height`; `query_aabb_medium` tests overlap against `[cell_min, cell_min + (1, surface_height, 1)]` with the `CONTACT_EPS` inset.
- **Unloaded chunks & vertical bounds (collision):**
  1. Unloaded chunk (`!world.contains_chunk(pos.chunk_pos())`): solid unit cube at all Y (including `y > MAX_Y`).
  2. Below `MIN_Y` (`pos.y < -64`): solid unit cube (world floor at `y = -64.0`).
  3. Above `MAX_Y` (`pos.y > 191`, loaded chunk): open air (`None`).
- **Raycast targetability & boundaries:** Targetable iff `shape != BlockShape::Empty && render_layer != RenderLayer::Fluid`. `FullCube` tests `[0, 1]^3`; `SlabBottom`/`SlabTop` test their exact half-height boxes; `NonFull` tests its real per-block extents box (above). Entering an unloaded chunk or `y < MIN_Y` terminates the ray and returns `None`. DDA tie-breaking is fixed `X` < `Y` < `Z`.
- **Determinism:** No `HashMap` iteration, fixed integer loop order, order-independent sweep extrema. Same inputs produce bit-for-bit identical outputs.

## 4. Public API Reference

### Re-exports (`zc_physics::*`)

`Vec3`, `Aabb`, `CONTACT_EPS`, `GROUND_PROBE_EPS`, `AxisContacts`, `MoveResult`, `move_and_collide`, `is_aabb_free`, `would_block_overlap_aabb`, `FluidConstants`, `fluid_constants`, `integrate_vertical_step`, `Medium`, `MediumOverlap`, `query_point_medium`, `query_aabb_medium`, `RaycastHit`, `raycast`, `collision_shape`, `block_collision_aabb`, `is_targetable`, `targeting_shape`.

### Module `math`

```rust
pub const CONTACT_EPS: f64 = 1.0e-7;
pub const GROUND_PROBE_EPS: f64 = 1.0e-5;

#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }

impl Vec3 {
    pub const ZERO: Self;
    pub const ONE: Self;
    pub const X: Self;
    pub const Y: Self;
    pub const Z: Self;
    pub const fn new(x: f64, y: f64, z: f64) -> Self;
    pub const fn splat(v: f64) -> Self;
    pub fn scale(self, s: f64) -> Self;
    pub fn dot(self, rhs: Self) -> f64;
    pub fn length_squared(self) -> f64;
    pub fn length(self) -> f64;
    pub fn normalized(self) -> Option<Self>;
    pub fn min(self, rhs: Self) -> Self;
    pub fn max(self, rhs: Self) -> Self;
    pub fn abs(self) -> Self;
    pub fn is_finite(self) -> bool;
    pub fn block_pos(self) -> BlockPos;
}
// Also implements Add, Sub, Neg, Mul<f64>, Div<f64>.

#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Aabb { pub min: Vec3, pub max: Vec3 }

impl Aabb {
    pub fn new(min: Vec3, max: Vec3) -> Self; // debug_asserts min <= max
    pub fn from_feet_center(feet: Vec3, width: f64, height: f64) -> Self;
    pub fn from_player_feet(feet: Vec3) -> Self;
    pub fn unit_cube(pos: BlockPos) -> Self;
    pub fn from_block_local(pos: BlockPos, local: Self) -> Self;
    pub const fn min(self) -> Vec3;
    pub const fn max(self) -> Vec3;
    pub fn size(self) -> Vec3;
    pub fn center(self) -> Vec3;
    pub fn feet_center(self) -> Vec3;
    pub fn offset(self, delta: Vec3) -> Self;
    pub fn expand(self, amount: Vec3) -> Self;
    pub fn shrink(self, amount: Vec3) -> Self;
    pub fn intersects(self, other: Self) -> bool;
    pub fn intersects_with_eps(self, other: Self, eps: f64) -> bool;
    pub fn contains_point(self, point: Vec3) -> bool;
    pub fn is_finite(self) -> bool;
}
```

### Module `constants`

```rust
pub const DEFAULT_TICK_DT: f64 = 0.05;
pub const PLAYER_WIDTH: f64 = 0.6;
pub const PLAYER_HALF_WIDTH: f64 = 0.3;
pub const PLAYER_HEIGHT: f64 = 1.8;
pub const PLAYER_EYE_HEIGHT: f64 = 1.62;
pub const STEP_HEIGHT: f64 = 0.6;
pub const GRAVITY: f64 = 28.0;
pub const JUMP_VELOCITY: f64 = 8.4;
pub const TERMINAL_VELOCITY: f64 = 54.0;
pub const WALK_SPEED: f64 = 4.317;
pub const SPRINT_SPEED: f64 = 5.612;
pub const SNEAK_SPEED: f64 = 1.295;
pub const GROUND_ACCELERATION: f64 = 40.0;
pub const GROUND_FRICTION: f64 = 12.0;
pub const AIR_ACCELERATION: f64 = 8.0;
pub const AIR_DRAG: f64 = 1.0;
pub const WATER_GRAVITY_SCALE: f64 = 0.25;
pub const WATER_DRAG: f64 = 4.0;
pub const WATER_SWIM_THRUST: f64 = 14.0;
pub const WATER_MAX_SPEED: f64 = 2.2;
pub const LAVA_GRAVITY_SCALE: f64 = 0.20;
pub const LAVA_DRAG: f64 = 8.0;
pub const LAVA_SWIM_THRUST: f64 = 10.0;
pub const LAVA_MAX_SPEED: f64 = 1.2;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FluidConstants {
    pub gravity_scale: f64,
    pub drag: f64,
    pub swim_thrust: f64,
    pub max_speed: f64,
}
pub const WATER_FLUID: FluidConstants;
pub const LAVA_FLUID: FluidConstants;

pub const fn fluid_constants(medium: Medium) -> Option<FluidConstants>;
pub fn integrate_vertical_step(vy: f64, gravity: f64, terminal_velocity: f64, dt: f64) -> (f64, f64);
```

### Module `shapes`

```rust
pub fn collision_shape(id: BlockStateId, def: &BlockDef) -> Option<Aabb>;
pub fn block_collision_aabb(world: &World, registry: &Registry, pos: BlockPos) -> Option<Aabb>;
pub const fn is_targetable(def: &BlockDef) -> bool;
pub fn targeting_shape(id: BlockStateId, def: &BlockDef) -> Option<Aabb>;
```

### Module `collision`

```rust
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct AxisContacts {
    pub pos_x: bool, pub neg_x: bool,
    pub pos_y: bool, pub neg_y: bool,
    pub pos_z: bool, pub neg_z: bool,
}
impl AxisContacts {
    pub const fn any_horizontal(self) -> bool;
    pub const fn any(self) -> bool;
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MoveResult {
    pub aabb: Aabb,
    pub feet_center: Vec3,
    pub actual_delta: Vec3,
    pub contacts: AxisContacts,
    pub on_ground: bool,
    pub hit_head: bool,
    pub stepped_up: bool,
}

pub fn move_and_collide(world: &World, registry: &Registry, aabb: Aabb, delta: Vec3) -> MoveResult;
pub fn is_aabb_free(world: &World, registry: &Registry, aabb: Aabb) -> bool;
pub fn would_block_overlap_aabb(
    block_pos: BlockPos,
    block_id: BlockStateId,
    registry: &Registry,
    aabb: Aabb,
) -> bool;
```

### Module `medium`

```rust
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Medium { #[default] Air, Water, Lava }

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct MediumOverlap { pub in_water: bool, pub in_lava: bool }
impl MediumOverlap {
    pub const fn is_in_fluid(self) -> bool;
    pub const fn dominant(self) -> Medium;
}

pub fn query_point_medium(world: &World, registry: &Registry, point: Vec3) -> Medium;
pub fn query_aabb_medium(world: &World, registry: &Registry, aabb: Aabb) -> MediumOverlap;
```

### Module `raycast`

```rust
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RaycastHit {
    pub block_pos: BlockPos,
    pub face: Direction,
    pub distance: f64,
    pub hit_point: Vec3,
    pub block_state: BlockStateId,
}

pub fn raycast(
    world: &World,
    registry: &Registry,
    origin: Vec3,
    direction: Vec3,
    max_distance: f64,
) -> Option<RaycastHit>;
```

### Usage Example

```rust
use zc_physics::{
    Aabb, Vec3, move_and_collide, query_aabb_medium, raycast,
    constants::{DEFAULT_TICK_DT, GRAVITY, JUMP_VELOCITY, TERMINAL_VELOCITY, integrate_vertical_step},
};
use zc_registry::{Registry, builtin};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

let reg = Registry::builtin();
let mut world = World::new();
world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
world.set_block(BlockPos::new(2, 0, 2), builtin::STONE, &reg).unwrap();

let player = Aabb::from_player_feet(Vec3::new(2.5, 1.0, 2.5));
let (dy, _vy) = integrate_vertical_step(JUMP_VELOCITY, GRAVITY, TERMINAL_VELOCITY, DEFAULT_TICK_DT);
let moved = move_and_collide(&world, &reg, player, Vec3::new(0.2, dy, 0.0));
let medium = query_aabb_medium(&world, &reg, moved.aabb);
let hit = raycast(&world, &reg, Vec3::new(2.5, 2.62, 2.5), Vec3::new(0.0, -1.0, 0.0), 5.0);
```

## 5. Data Layout and Memory

Measured and test-pinned sizes on `x86_64` Linux (`rustc 1.100.1`):
- `Vec3`: **24 bytes** (`3 × f64`).
- `Aabb`: **48 bytes** (`2 × Vec3`).
- `AxisContacts`: **6 bytes** (`6 × bool`).
- `Medium`: **1 byte**; `MediumOverlap`: **2 bytes**.
- `FluidConstants`: **32 bytes** (`4 × f64`).
- `MoveResult`: **112 bytes** (`Aabb` + `2 × Vec3` + `AxisContacts` + `3 × bool` + padding).
- `RaycastHit`: **48 bytes** (`BlockPos` + `Direction` + `BlockStateId` + `f64` + `Vec3` + padding).

**Hot-path allocation behaviour:** Every public function in `zc-physics` performs **zero heap allocations** (proven structurally: all temporaries are stack primitives, no `alloc` collections are used anywhere in the crate, and underlying `World::contains_chunk`, `World::get_block`, and `Registry::get` are documented zero-allocation; a runtime `#[global_allocator]` counter test is omitted because `#![forbid(unsafe_code)]` forbids `unsafe trait GlobalAlloc`).

## 6. Errors and Edge Cases

- **No panics on runtime inputs:** No public function panics on runtime inputs (only `Aabb::new` has a `debug_assert!(min <= max)` in debug builds).
- **Non-finite and inverted inputs:** Non-finite or inverted (`min > max`) AABBs are rejected without panicking: `move_and_collide` returns the original `aabb` with zero displacement; `is_aabb_free` returns `false`; `would_block_overlap_aabb` returns `false`; `query_point_medium` returns `Medium::Air`; `query_aabb_medium` returns empty overlap; `raycast` returns `None`; `integrate_vertical_step` returns `(0.0, vy)`.
- **Zero/negative raycast parameters:** Zero-length `direction` or `max_distance < 0.0` returns `None`.
- **Unknown `BlockStateId`:** If `Registry::get(id)` returns `None`, the block is treated as non-colliding, non-targetable, and `Medium::Air`.
- **Unloaded chunks & vertical limits:** Unloaded chunks and `y < MIN_Y` are solid for collision and opaque-terminating (`None`) for raycast; they report `Medium::Air` for fluid queries. Above `MAX_Y` in a loaded chunk is open air.
- **Extreme `i32` coordinates & high-altitude sky:** `floor_to_i32` clamps to `[i32::MIN, i32::MAX]`, raycast stepping uses `checked_add` to return `None` cleanly instead of overflowing, vertical `move_and_collide` sweeps and pure-vertical downward `raycast`s fast-forward across uniform empty sky above `MAX_Y` (avoiding unbounded loops), and DDA loop termination allows a `1e-12` tolerance so exact-`max_distance` diagonal hits are not lost to accumulation rounding (while `ray_aabb_intersect` still enforces exact `t <= max_distance`).

## 7. Testing

Integration test suite in `crates/zc-physics/tests/physics_tests.rs` (27 integration tests + 1 crate doc-test, all passing):
- `fall_and_land_exact_and_100_resting_ticks` — exact landing at `y = 1.0` and 100 resting ticks bit-exact without sinking or penetration.
- `jump_arc_apex_in_range_20_tps_and_euler` — 20 TPS midpoint apex (`1.26` blocks, 6 ticks), 20 TPS move-then-gravity Euler apex (`1.47` blocks), and 60 TPS `dt`-invariance.
- `wall_stop_and_tangential_slide` — flush wall stop preserving tangential motion.
- `ceiling_bonk_stops_upward_motion` — exact ceiling clamp and `hit_head`.
- `inside_corner_stops_both_axes` — simultaneous X/Z stop in an L-corner.
- `step_assist_slab_succeeds_full_block_and_low_ceiling_fail` — 0.5 slab step-up succeeds; 1.0 full block, low ceiling, and airborne approaches fail.
- `high_velocity_no_tunnelling_floor_and_wall` — no tunnelling at `-2.7`, `-15.0` (1-block floor), `+20.0` (1-block wall), and `-10.0` (0.5 slab).
- `negative_coordinates_movement_and_collision` — landing, slab step-up, and wall stop in chunk `(-1, -1)` and negative Y.
- `unloaded_chunk_barrier_and_vertical_world_bounds` — unloaded horizontal barrier (in-bounds and above `MAX_Y`), solid floor at `MIN_Y`, open air above `MAX_Y`.
- `collision_shapes_and_non_full_extents` — all `BlockShape` variants including `NonFull` real extents (`LANTERN` collision/targeting, torch/wire/lever walk-through, custom fallback).
- `fluid_no_collision_and_medium_detection` — water/lava non-collision, point/AABB queries, flush-surface non-submersion, water+lava overlap precedence, `fluid_constants`.
- `placement_overlap_and_spawn_safety` — `is_aabb_free` and `would_block_overlap_aabb` for solid, floor-adjacent, non-colliding, and unloaded-edge cases.
- `raycast_all_six_faces` — all 6 `Direction` faces with exact distance and hit point.
- `raycast_slabs_targetable_and_passthrough` — `SlabBottom` top at `+0.5`, pass-through over empty upper half, `SlabTop` underside at `+0.5`, `TORCH` and `LANTERN` targetable.
- `raycast_through_water_and_lava_to_solid_behind` — skips fluids to hit stone behind.
- `raycast_max_distance_miss_and_invalid_inputs` — exact reach boundary and invalid input guards.
- `raycast_origin_inside_solid_and_negative_coords` — `t = 0.0` origin-inside-solid policy and negative-coordinate raycast.
- `raycast_diagonal_tie_determinism_and_unloaded_stop` — repeatable diagonal corner raycast and termination at unloaded chunk gap.
- `determinism_bit_for_bit_across_runs` — compound multi-tick scenario repeated bit-for-bit.
- `far_coordinate_precision_and_type_sizes` — exact collision at `x = 100_004` and `size_of` layout pins.
- `regression_walk_off_ledge_clears_on_ground` — walking off a ledge clears `on_ground` on the exact tick the AABB leaves support.
- `regression_extreme_y_above_max_y_does_not_hang` — extreme `+Y`/`-Y` sweeps and vertical raycasts above `MAX_Y` complete immediately without unbounded sky loops.
- `regression_inverted_aabb_rejected_safely` — inverted `Aabb` (`min > max`) is rejected cleanly by `move_and_collide`, `is_aabb_free`, `would_block_overlap_aabb`, and `query_aabb_medium`.
- `regression_raycast_exact_max_distance_diagonal` — diagonal raycast hitting at exact `max_distance` succeeds without 1-ULP DDA drift miss.
- `non_full_targeting_uses_real_extents_for_wire_torch_and_lever` — rays above wire hit stone behind while low rays hit wire; rays beside torch/lever miss while centre rays hit.
- `lantern_blocks_collision_while_props_remain_walk_through` — player moving into a head-height lantern stops flush against its box; torch, wire, and lever remain walk-through.
- `fluid_medium_respects_level_surface_height` — level-1 flow and source water point/AABB medium queries honor `14/16 * level/8`.

### Benchmark (`crates/zc-physics/examples/bench_physics.rs`)

Measured in `--release` on sandbox VM (`Intel Xeon Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1`; **not** the target Ryzen 5 3400G / Vega machine), against the 5×5-chunk (25-chunk) labelled test-double terrain fixture (`500,000` ops each):

| Operation | Measured Latency |
|---|---|
| `move_and_collide (flat walk)` | `307.31 ns/op` |
| `move_and_collide (slab step-up)` | `361.61 ns/op` |
| `move_and_collide (wall slide)` | `583.13 ns/op` |
| `raycast (5-block hit)` | `81.43 ns/op` |
| `raycast (5-block air miss)` | `112.23 ns/op` |
| `query_aabb_medium (water)` | `48.87 ns/op` |
| `is_aabb_free (player)` | `49.64 ns/op` |

## 8. Known Limits and Extension Points

- **`BlockShape::NonFull` shapes:** `collision_shape(id, def)` and `targeting_shape(id, def)` keep a small local shape table in `crates/zc-physics/src/shapes.rs` matching `zc-meshing`'s `non_full_extents` verbatim (no `zc-meshing` dependency, no `zc-registry` change yet). `def.has_collision` gates collision (so `zc:lantern` collides at `[5/16, 8/16, 5/16]..[11/16, 1, 11/16]` while torch/wire/lever stay walk-through). If `zc-registry` later adds per-block collision/outline descriptors, this table can move there cleanly.
- **Fluid classification & height:** Uses `builtin::fluid_kind(id)` and `builtin::fluid_level(id)` (source = level 8, surface height `14/16 * level/8`); custom-registry fluids fall back to `def.key == "zc:lava"` and default height `14/16`, everything else `RenderLayer::Fluid` is water.
- **Unloaded-chunk barrier seam:** Unloaded chunks currently act as solid walls for collision and opaque stops for raycasts. When chunk streaming arrives, `zc-sim` should pause entity simulation near streaming borders or supply a chunk-readiness predicate.
- **No entity-vs-entity collision:** Deferred to `zc-entities`.
- **Chunk-lookup batching:** `block_collision_aabb` currently calls `world.contains_chunk` followed by `world.get_block`; if `zc-world` adds `try_get_block(BlockPos) -> Option<BlockStateId>`, physics can halve chunk-map lookups.

## 9. Versioning

- **Breaking changes:** Changing `Aabb` feet-centre semantics, changing `move_and_collide` axis order or step-assist behaviour, changing movement/fluid constants (which alters replay trajectories), changing `raycast` tie-break or unloaded-chunk semantics, or modifying fields/variants of public structs/enums.
- **On-disk/wire formats:** None defined by `zc-physics`.
