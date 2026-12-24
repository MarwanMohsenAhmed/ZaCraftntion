# ZaCraftntion Rust — R5a Brief: `zc-physics` (collision + movement core)

You are Neon, implementing one library of a clean Rust voxel engine for
Marwan (computer engineer). Read this brief plus the attached guides before
writing code. R5 is the first playable slice, split library-by-library:
**R5a `zc-physics` (this chat)**, then R5b `zc-sim`, then Muse integrates a
playable viewer (walk/jump, break/place, hotbar) and the owner tests on his
Ryzen 5 3400G + Vega iGPU + 16 GB RAM. A paired physics+sim roast follows
the owner test, before behavior work.

## How this project works

Built **library by library**. R0 registry/world, R1 lighting, R2 terrain,
R3 meshing, R4/R4b render + resource pack are finished and documented. You
receive **only the registry/world guides**, `docs/ARCHITECTURE.md`, the
guides README, and this brief — not source. Your sandbox contains labelled
**test doubles** for `zc-registry` and `zc-world` implementing only the
documented API subset you use, same names/types/signatures/constants/values
as the guides (especially `BlockShape`, `BlockDef::has_collision`, builtin
keys/properties, `World::get_block(BlockPos)`, `World::contains_chunk`,
coordinate types, `MIN_Y/MAX_Y`). Doubles are scaffolding, discarded on
integration, and contain no physics logic. Use only documented API; gaps or
defects go in the report, never invented silently.

Zero external dependencies. No `glam` (core crates stay GPU/OS-free and
wasm-portable), no ECS, no physics-engine crate. English code/comments/docs,
no Arabic in code, `#![forbid(unsafe_code)]`. Do not publish or push.

## Step 1 — Design note (short, before code)

Write `docs/PHYSICS-DESIGN-R5A.md` (1–2 pages) arguing: numeric types
(position/velocity precision at far coordinates, determinism), axis order
for swept movement and corner behaviour, substepping vs exact sweep,
step-assist rules, unloaded-chunk policy, collision-shape mapping from the
registry, medium (water/lava) model, and every movement constant with its
gameplay consequence (jump height in blocks, time to apex, terminal fall
speed, walk/sprint/sneak speeds). Argue any disagreement with this brief
concretely, then implement; do not stop after Step 1.

## Locked decisions (argue only with evidence)

- **Units:** blocks, seconds, blocks/second. Y-up, 1 unit = 1 block.
  Simulation tick is 20 TPS (`dt = 0.05`) in `zc-sim`; physics functions
  take explicit `dt`/delta and must behave sanely for other small `dt`.
- **Player capsule-as-AABB:** width 0.6 (half-extent 0.3), height 1.8,
  eye height 1.62. AABB position convention (feet-centre vs min-corner)
  is yours to choose, but document it everywhere and test it.
- **Collision shapes** from `Registry` + `BlockDef`:
  - `has_collision == false` or `BlockShape::Empty` (air, water, lava,
    torch): no collision.
  - `FullCube` with collision (stone, glass, leaves, ...): unit cube.
  - `SlabBottom`: `y in [0, 0.5]`; `SlabTop`: `y in [0.5, 1]`.
  - `NonFull` (lantern): **no collision in R5a**, documented. The registry
    has no collision-AABB descriptor yet; do not hardcode per-key extents
    in physics. Name the future registry extension in the guide.
- **Unloaded chunks are solid.** `World::get_block` returns air outside
  loaded chunks; physics must check loaded-ness (`contains_chunk`) and
  treat unloaded space as a full solid cube so the player can never fall
  through the world edge before streaming exists. Document the seam where
  streaming will revisit this. Below `MIN_Y` / above `MAX_Y`: state and
  test your policy (solid floor below, open above is the expected default).
- **No tunnelling** at terminal velocity in one 20 TPS tick
  (about 2.5–3 blocks/tick). Exact per-axis sweep and/or bounded
  substeps; prove it with a high-velocity test against a 1-block floor
  and wall.
- **Step assist 0.6 blocks:** walking into a slab (0.5) steps up smoothly;
  a full block (1.0) does not. Only when grounded (or the documented
  equivalent), only with headroom, only if the stepped position is
  supported; never step through ceilings or into walls. This is what
  makes slab terrain walkable without jumping.
- **Determinism:** same inputs, same outputs, bit-for-bit on one platform;
  candidate-block iteration order must not affect results. No hash-map
  iteration in the hot path. No allocation in `move_and_collide` hot path
  (caller scratch or fixed small buffers; state which).
- **Medium query:** given an AABB or point, report air/water/lava overlap
  (fluids identified via registry render layer/key as documented) so
  `zc-sim` can apply buoyancy/drag/swim. Physics owns the constants:
  gravity, jump velocity, terminal velocity, walk/sprint/sneak speed,
  ground/air acceleration and friction model inputs, water/lava gravity
  scale, drag, and swim thrust. Justify each number; jump must clear
  1.25 blocks (one block plus margin) and not 1.5.

## Deliverable shape

`crates/zc-physics` library, depending only on `zc-world` + `zc-registry`:

- Own math types (`Vec3`-like, `Aabb`) with the precision you argued for;
  `Aabb` needs construction from feet-centre + size (player), offset,
  expand/shrink, intersection/overlap tests, min/max accessors.
- `collision_shape`-style query: block state -> optional local AABB.
- `move_and_collide(world, registry, aabb, delta) -> MoveResult` (names
  yours): resolved AABB/position, actual displacement, per-axis contact
  flags or normals, `on_ground`, hit-head, stepped-up flag. Exact
  resting contact: standing on a floor must report `on_ground` every
  tick without sinking, jitter, or accumulating penetration; sliding
  along a wall preserves tangential motion.
- `is_position_free` / overlap query for placement validation (sim will
  refuse placing a block inside the player) and spawn safety.
- **Voxel raycast (DDA)** for block targeting: origin + normalized
  direction + max distance -> optional hit { block pos, face normal,
  distance, hit point, block state }. Targetable = shape is not `Empty`
  and not a fluid (torch/lantern/slabs targetable; water/lava/air not).
  Define behaviour for origin inside a solid block, exact edge/corner
  ties (deterministic), negative coordinates, and unloaded chunks
  (expected: ray stops at unloaded boundary as if solid, or documented
  alternative argued in the design note).
- Movement constants module with documented values (above).
- Medium query + fluid constants (above).
- Guide `docs/guides/zc-physics.md` in the mandatory format
  (`docs/guides/README.md`): every public item documented with exact
  signatures, invariants, edge cases, measured bench numbers with machine
  context, known limits (NonFull collision, unloaded policy, no entity
  collision yet), versioning.
- Report `R5A-REPORT.md`: design summary, constants table with gameplay
  consequences, test list with what each pins, bench numbers, API list,
  guide gaps found in registry/world guides, deferred items.

## Tests (minimum; exact assertions, not smoke)

Fall and land exactly on floor (position, `on_ground`, no penetration,
stable over 100 resting ticks); jump arc apex in [1.25, 1.5) blocks using
your constants at 20 TPS; wall stop + slide; ceiling bonk; inside corner;
slab step-up succeeds, full-block step fails, step into low ceiling fails;
high-velocity floor/wall tunnelling; negative coordinates; unloaded-chunk
barrier; fluid no-collision + medium detection water vs lava; placement
overlap query; raycast all six faces, slab top at 0.5, through water to
solid behind, max-distance miss, origin-inside-solid policy, diagonal tie
determinism; determinism (same scenario twice, identical bits);
`move_and_collide` allocation behaviour if you claim zero-alloc (state how
proven or do not claim it).

Bench: `move_and_collide` and raycast in a terrain-like fixture (labelled
double world is fine; state fixture and machine). Target: player physics
must be noise next to meshing/rendering on the owner's weak CPU; report
ns/op honestly.

## Verification and packaging

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings
-W clippy::pedantic`, `cargo test` (exact counts), release build. No GPU,
window, FPS, or feel claims: movement feel is the owner's verdict after
R5b integration. Delete `target/` before packaging. Deliver ONE zip
`zacraftntion-r5a-physics.zip` containing `crates/zc-physics`, the guide,
design note, and report; test doubles labelled and clearly separable.
Report zip size and SHA-256 in chat. Publish/push nothing.
