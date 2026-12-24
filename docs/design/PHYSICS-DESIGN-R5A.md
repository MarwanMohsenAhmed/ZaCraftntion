# ZaCraftntion R5a Design Note: `zc-physics`

Status: Design note for R5a (`zc-physics`), written before implementation against `docs/ARCHITECTURE.md`, `docs/guides/zc-registry.md`, `docs/guides/zc-world.md`, and `docs/briefs/R5A-NEON-BRIEF.md`.

## 1. Numeric Types and Determinism

All physics coordinates, extents, velocities, accelerations, and raycast distances use IEEE-754 **`f64`**.

- **Far-coordinate precision:** `f32` has a 24-bit significand; at `x = 16_384` blocks its ULP is `~1e-3` blocks and at `x = 1_048_576` its ULP is `0.0625` blocks, which breaks `0.3` player half-extents and resting contact stability. `f64` has a 53-bit significand (`1 ULP ≈ 3.7e-9` at `30_000_000` blocks), keeping contact math well below `CONTACT_EPS = 1e-7` across any realistic world extent.
- **Determinism:** Standard `f64` arithmetic without `f64::mul_add` (avoiding hardware-FMA divergence across CPUs/wasm32), no `HashMap` iteration in any physics path, and fixed integer cell traversal order. Every candidate-collider sweep takes a pure extremum (`min` for positive motion, `max` for negative motion), so results are mathematically independent of candidate iteration order and bit-for-bit repeatable on a given platform.
- **Zero heap allocation:** `move_and_collide`, `is_aabb_free`, `would_block_overlap_aabb`, `query_point_medium`, `query_aabb_medium`, and `raycast` allocate zero heap memory. All state lives in stack primitives; world reads rely on `World::contains_chunk`, `World::get_block`, and `Registry::get`, which are documented zero-allocation in their guides.

## 2. Coordinate and AABB Conventions

- **Units:** 1 unit = 1 block, Y-up, right-handed, time in seconds, velocity in blocks/second.
- **World AABB:** `Aabb { min: Vec3, max: Vec3 }` with `min <= max` per axis.
- **Entity position convention:** **Feet-centre** `(x, y, z)`, where `(x, z)` is the horizontal centre and `y = min.y` is the sole of the feet. Standing on top of block `y = 63` places `feet.y == 64.0` exactly, and eye position is `(feet.x, feet.y + PLAYER_EYE_HEIGHT, feet.z)`. `Aabb::from_feet_center(feet, width, height)` and `Aabb::feet_center()` convert between the two representations cleanly.
- **Player dimensions:** `PLAYER_WIDTH = 0.6` (`PLAYER_HALF_WIDTH = 0.3`), `PLAYER_HEIGHT = 1.8`, `PLAYER_EYE_HEIGHT = 1.62`.

## 3. Collision Shape Mapping from `zc-registry`

`collision_shape(def: &BlockDef) -> Option<Aabb>` maps a block definition into local `[0, 1]^3` block space:

| `has_collision` | `BlockShape` | Local Collision AABB | Built-in Examples |
|---|---|---|---|
| `false` | any | `None` | `zc:air`, `zc:water`, `zc:lava`, `zc:torch` |
| `true` | `Empty` | `None` | (defensive guard) |
| `true` | `FullCube` | `[0, 1] × [0, 1] × [0, 1]` | `zc:stone`, `zc:glass`, `zc:oak_leaves`, ... |
| `true` | `SlabBottom` | `[0, 1] × [0, 0.5] × [0, 1]` | `zc:oak_slab_bottom` |
| `true` | `SlabTop` | `[0, 1] × [0.5, 1] × [0, 1]` | `zc:oak_slab_top` |
| `true` | `NonFull` | `None` (deferred in R5a) | `zc:lantern` |

Per the R5a brief, `BlockShape::NonFull` returns `None` rather than hardcoding per-key extents in `zc-physics`. Future `zc-registry` extension: add an optional collision bounds descriptor (e.g. `collision_bounds: Option<[f32; 6]>` or a `CollisionShape` enum supporting 1..N local boxes for stairs/fences/lanterns) to `BlockDef`. Unknown `BlockStateId`s (`Registry::get` returning `None`) are treated as non-colliding.

## 4. Unloaded Chunks and World Height Bounds

`World::get_block` returns `AIR` for unloaded chunks and out-of-bounds Y. Physics enforces explicit boundaries in strict precedence order:

1. **Unloaded horizontal chunk (`!world.contains_chunk(pos.chunk_pos())`):** treated as a **full solid unit cube** at every Y (including `y > MAX_Y`) so an entity cannot jump over the world height limit to walk off the loaded edge.
2. **Below `MIN_Y` (`pos.y < -64`):** treated as a **full solid unit cube** (solid world floor at `y = -64.0`).
3. **Above `MAX_Y` (`pos.y > 191`, in a loaded chunk):** treated as **open air** (no collision).
4. **In-bounds loaded cell:** resolved via `collision_shape(registry.get(world.get_block(pos)))`.

**Streaming seam:** When chunk streaming is introduced, `zc-sim` should freeze or pause entities whose broadphase touches an unloaded chunk border, or pass a world/readiness predicate to distinguish "loading in flight" from "hard world boundary".

## 5. Swept Movement, Axis Order, and Exact Sweep vs Substepping

`move_and_collide(world, registry, aabb, delta)` uses **exact per-axis swept AABB resolution**, not fixed substepping:

- **Why exact sweep over substepping:** Substepping with a fixed step size scales work linearly with speed and still risks corner/thin-slab artefacts if step size exceeds half-block thickness. Exact per-axis sweep expands the moving AABB by the full signed displacement along the active axis and tests every integer cell in that swept span, making tunnelling through a 1-block or 0.5-block surface mathematically impossible at any finite velocity (including terminal velocity `2.70` blocks/tick and stress tests at `20+` blocks/tick). Iterating the sweep-axis layers in the direction of motion allows early exit once a hit plane clamps the remaining travel.
- **Axis order:** **`Y` first**, then the **dominant horizontal axis** (`X` then `Z` if `|dx| >= |dz|`, else `Z` then `X`).
  - Resolving `Y` first establishes floor/ceiling contact before horizontal motion so falling diagonally onto a floor lands cleanly without snagging on the floor block's side face.
  - Resolving the larger horizontal axis first prevents catching on flush seams when walking nearly parallel to a wall, while `|dx| == |dz|` breaks ties deterministically (`X` then `Z`).
  - At an inside corner, both horizontal axes clamp independently against their respective walls; at an outside corner, the dominant axis slides smoothly along the contacted face.
- **Exact resting contact & face snapping:** When a sweep hits a collider face `plane`, the moving AABB's leading face is snapped directly to `plane` (and trailing face set to `plane ∓ extent`) rather than adding a rounded delta. Perpendicular-axis overlap tests inset by `CONTACT_EPS = 1e-7`, preventing 1-ULP floating-point drift from snagging on adjacent flush faces. Standing on a floor keeps `min.y` bit-exact over unlimited resting ticks with zero sinking or jitter.
- **`on_ground` determination:** `true` if the Y sweep hit a floor (`dy < 0` with Y contact) **or** if `actual_dy <= 0` and a downward ground probe (`GROUND_PROBE_EPS = 1e-5`) from the final AABB hits a solid collider. This reports `on_ground` reliably even when a caller passes `dy == 0.0` while walking on flat ground.

## 6. Step-Assist Rules (`STEP_HEIGHT = 0.6`)

When horizontal motion is requested (`dx != 0 || dz != 0`), blocked on `X` or `Z`, and the entity is grounded (supported before horizontal motion), `move_and_collide` evaluates a candidate stepped path from the post-Y-sweep AABB:

1. Sweep **up** by `+STEP_HEIGHT` (`0.6`). Abort if actual lift `<= CONTACT_EPS` (ceiling directly above).
2. Sweep **horizontally** by `(dx, dz)` using the same deterministic horizontal axis order.
3. Sweep **down** by `-actual_lift` to settle onto the step surface.
4. Accept the stepped result iff: (a) squared horizontal progress strictly exceeds the unstepped progress (`+1e-9`), (b) the entity actually rose (`min.y` increased by `> CONTACT_EPS`), and (c) the final stepped AABB is grounded/supported.

Because every sub-step is a full exact sweep, stepping can never clip through ceilings or walls. A `0.5`-block slab clears with `0.1` margin; a `1.0`-block step fails; a slab under a low ceiling (`< 1.8` headroom) fails because the horizontal sweep collides with the ceiling.

## 7. Voxel Raycast (3D DDA)

`raycast(world, registry, origin, direction, max_distance) -> Option<RaycastHit>` uses 3D DDA (Amanatides & Woo) combined with exact ray-vs-AABB intersection per visited cell:

- **Targetable predicate:** `def.shape != BlockShape::Empty && def.render_layer != RenderLayer::Fluid`. Air, water, and lava are skipped; full cubes, slabs, torches, and lanterns are targetable.
- **Per-shape hit geometry:** `FullCube` and `NonFull` test against `[0, 1]^3`; `SlabBottom` tests against `[0, 1] × [0, 0.5] × [0, 1]`; `SlabTop` tests against `[0, 1] × [0.5, 1] × [0, 1]`. Rays passing through the open half of a slab continue to blocks behind it; rays striking a bottom slab from above report `Direction::Up` at `y = cell.y + 0.5`.
- **Origin inside a targetable block:** Tested before stepping; returns `distance = 0.0`, `hit_point = origin`, and `face` opposing the dominant direction component (tie-break `Y` > `X` > `Z`).
- **Deterministic edge/corner ties:** DDA advances strictly one axis per iteration with fixed tie-break order `X` < `Y` < `Z`.
- **Negative coordinates:** Initial cell uses `floor()`, never truncation.
- **Unloaded chunks & vertical limits:** Entering an unloaded chunk or `y < MIN_Y` **terminates the ray immediately and returns `None`** (acting as an opaque barrier so rays cannot target blocks across unloaded voids, while never fabricating a fake `BlockStateId` that `zc-sim` could not interact with). Above `MAX_Y`, the ray traverses air and early-exits `None` if `dir.y >= 0.0`.

## 8. Medium Query and Fluid Model

`query_point_medium` and `query_aabb_medium` inspect loaded in-bounds cells for `def.render_layer == RenderLayer::Fluid`:

- `id == builtin::LAVA || def.key == "zc:lava"` maps to `Medium::Lava`; all other `RenderLayer::Fluid` blocks map to `Medium::Water`.
- `query_aabb_medium` returns `MediumOverlap { in_water, in_lava }` using `CONTACT_EPS`-inset bounds so standing flush on top of a fluid surface does not falsely report submersion. `MediumOverlap::dominant()` prioritizes `Lava` > `Water` > `Air`.
- `fluid_constants(medium)` returns `FluidConstants { gravity_scale, drag, swim_thrust, max_speed }` so `zc-sim` applies buoyancy, drag, and swim thrust without duplicating constants.

## 9. Movement Constants and Gameplay Consequences

Reference tick: `DEFAULT_TICK_DT = 0.05` s (20 TPS). `integrate_vertical_step(vy, gravity, terminal_velocity, dt)` uses exact constant-acceleration kinematics (`vy_next = (vy - g * dt).max(-v_term); dy = 0.5 * (vy + vy_next) * dt`) so jump height is `dt`-invariant.

| Constant | Value | Units | Gameplay Consequence |
|---|---|---|---|
| `GRAVITY` | `28.0` | blocks/s² | Crisp voxel gravity; `-1.4` blocks/s per 20 TPS tick |
| `JUMP_VELOCITY` | `8.4` | blocks/s | Exact apex = **`1.2600` blocks** (continuous & 20 TPS midpoint; `1.4700` under move-then-gravity Euler — both in `[1.25, 1.5)`), time to apex = **`0.30` s** (6 ticks), flat jump air time = **`0.60` s** (12 ticks) |
| `TERMINAL_VELOCITY` | `54.0` | blocks/s | **`2.70` blocks/tick** at 20 TPS (within 2.5–3.0 target); reached in `1.93` s (`~52.1` blocks fallen) |
| `WALK_SPEED` | `4.317` | blocks/s | Standard voxel walk pace (`0.216` blocks/tick) |
| `SPRINT_SPEED` | `5.612` | blocks/s | `1.30×` walk speed (`0.281` blocks/tick) |
| `SNEAK_SPEED` | `1.295` | blocks/s | `0.30×` walk speed (`0.065` blocks/tick) |
| `GROUND_ACCELERATION` | `40.0` | blocks/s² | Reaches walk speed in `~0.11` s (~2 ticks) |
| `GROUND_FRICTION` | `12.0` | s⁻¹ | Stops from walk speed in `~0.3` s without sliding |
| `AIR_ACCELERATION` | `8.0` | blocks/s² | 20% of ground control for mid-air course adjustment |
| `AIR_DRAG` | `1.0` | s⁻¹ | Mild horizontal air damping |
| `STEP_HEIGHT` | `0.6` | blocks | Clears `0.5` slabs smoothly; rejects `1.0` full blocks |
| `WATER_GRAVITY_SCALE` | `0.25` | ratio | Effective gravity `7.0` blocks/s² in water |
| `WATER_DRAG` | `4.0` | s⁻¹ | Viscous damping; slow controlled sinking |
| `WATER_SWIM_THRUST` | `14.0` | blocks/s² | Net `+7.0` blocks/s² upward thrust when swimming |
| `WATER_MAX_SPEED` | `2.2` | blocks/s | Horizontal swim cap (~51% of walk speed) |
| `LAVA_GRAVITY_SCALE` | `0.20` | ratio | Effective gravity `5.6` blocks/s² in lava |
| `LAVA_DRAG` | `8.0` | s⁻¹ | Heavy drag; thick slow movement |
| `LAVA_SWIM_THRUST` | `10.0` | blocks/s² | Net `+4.4` blocks/s² upward climb in lava |
| `LAVA_MAX_SPEED` | `1.2` | blocks/s | Horizontal wade cap (~28% of walk speed) |
