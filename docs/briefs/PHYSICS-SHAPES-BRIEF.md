# Brief: per-block NonFull shapes + level-aware fluid medium (zc-physics)

Owner-approved fix for the three known `zc-physics` quirks found in external
review 2026-12-25. Work on a branch `fix/physics-shapes` from current `main`.
Do NOT push to `main`; leave commits on the branch for owner/Muse review.
Before starting: discard stale local edits (`git checkout -- crates/zc-registry
docs/guides/zc-registry.md` — those fixes already landed upstream), `git pull`.

## Problems to fix

1. **Targeting**: `targeting_shape` returns a full `[0,1]^3` cube for every
   `BlockShape::NonFull` block, so aiming above redstone wire / torch / lever
   hits them instead of the block behind.
2. **Collision**: `collision_shape` returns `None` for every `NonFull` block,
   so the player walks through `zc:lantern` even though the registry sets
   `has_collision = true` for it.
3. **Medium**: flowing fluids count as a full cube in `query_point_medium` /
   `query_aabb_medium`. A point 0.9 above a level-1 flow (renders ~0.11 tall)
   reports `Medium::Water`.

## Required design (do not improvise a different architecture)

- Keep the shape table inside `zc-physics/src/shapes.rs`, keyed by
  `BlockStateId`. Do NOT add descriptors to `zc-registry` in this fix, and do
  NOT make `zc-physics` depend on `zc-meshing`.
- Change signatures to take the id:
  `collision_shape(id: BlockStateId, def: &BlockDef) -> Option<Aabb>` and
  `targeting_shape(id: BlockStateId, def: &BlockDef) -> Option<Aabb>`.
  Update all callers (`collision.rs`, `raycast.rs`, tests, re-exports).
  No other crate calls these today; verify with grep before assuming.
- Local extents MUST match the meshing boxes exactly (source of truth:
  `crates/zc-meshing/src/mesher.rs` `non_full_extents`):
  - torch / redstone torch (lit+off): min `[7/16, 0, 7/16]`, max `[9/16, 10/16, 9/16]`
  - lantern: min `[5/16, 8/16, 5/16]`, max `[11/16, 1, 11/16]`
  - lever (off+on): min `[6/16, 0, 6/16]`, max `[10/16, 8/16, 10/16]`
  - redstone wire (all powers): min `[0,0,0]`, max `[1, 1/16, 1]`
  - unknown/custom `NonFull`: fallback centred box min `[4/16;3]`, max `[12/16;3]`
    (same as meshing `FALLBACK_NON_FULL_EXTENTS`)
- Collision: `NonFull` returns its extents box ONLY when
  `def.has_collision` is true (today: lantern only). Torch/wire/lever stay
  `None` (walk-through). FullCube/slabs/Empty/fluid behavior unchanged.
- Targeting: `NonFull` returns its extents box. FullCube/slabs unchanged.
  Air/fluids stay untargetable.
- Medium: fluid surface height = `14/16 * level/8` where level is
  `zc_registry::builtin::fluid_level(id).unwrap_or(8)` (source = 14/16).
  - `query_point_medium`: fluid only if the point's fractional y inside the
    cell is below the surface height.
  - `query_aabb_medium`: a fluid cell counts only if the AABB actually
    overlaps the fluid box `[cell_min, cell_min + (1, surface, 1)]`
    (keep the existing CONTACT_EPS inset convention).
  - Lava-over-water precedence and unloaded/out-of-bounds behavior unchanged.

## Acceptance tests (add to crates/zc-physics/tests/physics_tests.rs)

- Ray at y+0.9 over redstone wire misses the wire and hits the block behind;
  ray at y+0.03 hits the wire.
- Ray beside a torch (outside 7/16..9/16) misses; ray through its centre hits.
- `collision_shape(lantern)` is the lantern box; `move_and_collide` into a
  lantern at head height is blocked; torch/wire/lever collision stays `None`.
- Point 0.9 above level-1 flow = `Air`; point 0.05 above its floor = `Water`;
  point 0.9 above a water source cell = `Air` (surface 14/16 = 0.875);
  point 0.5 inside source = `Water`.
- AABB standing on top of a source cell (feet flush at surface) does not
  report submersion; AABB sunk halfway in does.
- Update the existing `collision_shapes_and_non_full_deferral` test to the new
  contract (rename it; lantern is no longer `None`).
- Update `crates/zc-physics/examples/physics_probe.rs`: the two "known quirk"
  demos must now show the fixed behavior (ray over wire hits behind / misses,
  point above shallow flow = Air) with corrected labels.
- Update `docs/guides/zc-physics.md` Section 8 (deferred shapes) to describe
  the new contract instead of the deferral.

## Hard constraints

- No behavior change for FullCube, slabs, Empty, or fluid targeting.
- No new dependencies. `#![forbid(unsafe_code)]` stays. No `mul_add`.
- Determinism: pure functions of (id, def, world); no HashMap iteration.
- Verify before reporting:
  `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace` (all green, report exact counts),
  `cargo run -p zc-physics --example physics_probe` (paste output).
- Detailed commit message(s): subject + body with what/why/how verified.
  Commit on `fix/physics-shapes` only. Do not push `main`.
