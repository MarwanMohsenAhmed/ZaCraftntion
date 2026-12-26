# Block analysis: `light` (`minecraft:light` → `zc:light`)

Status: **studied, awaiting owner approval** (no code changed by this report).
Date: 2026-12-26. Sources, in the programme's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   + `items.json`, cross-checked against `1.21.11` (identical row).
2. Minecraft Wiki, "Light (block)" — <https://minecraft.wiki/w/Light_4>
   (behaviour, interaction, tags, history). Numbers not in the dump and
   not certain from the Wiki are flagged `[verify]` inline.
3. Our code: `crates/zc-registry/src/{lib,builtin}.rs`,
   `zc-lighting/src/engine.rs`, `zc-meshing/src/mesher.rs`,
   `zc-physics/src/shapes.rs`, `zc-sim/src/interaction.rs`,
   `zc-behavior/src/{fluid,falling,piston,tnt}.rs`, `zc-items/src/lib.rs`,
   `zc-commands/src/exec.rs`.

**Headline:** absent entirely — no `zc:light` state, no item — and it is
not a glowing cube but an **invisible, replaceable, conditionally
targetable operator block**: 32 states (`level` 0–15 × `waterlogged`),
emission equal to `level`, empty shape, unbreakable, explosion-immune.
The good news is that the two engines it touches most are already
shaped right: lighting reads per-state `emission` from the registry row,
and the mesher already skips `BlockShape::Empty` non-fluid cells, so a
correct row set lights the world and renders nothing with zero engine
changes. The hard parts are everything around the row: the item carries
its level in a per-stack `block_state` component (our `ItemStack` has no
payload), targeting exists only while holding a light item in the main
hand (our `is_targetable` is a static function of the def), right-click
cycles the level (no use-on-block seam), and the held-item reveal is a
particle icon (no particle system, and the Faithful sparse clones carry
no light item texture). An inert 16-state cube — or worse, one state at
emission 15 cloned from glowstone — would fake the one thing this block
is for: precise, invisible, per-cell light control.

---

## 1. Minecraft spec (Java Edition)

### 1.1 Identity and states

| Property | Value | Source |
|---|---|---|
| Block id (26.1 dump) | 525 (1.21.11: 523) | dump |
| Item id (26.1 dump) | 504 (1.21.11: 503), stack 64 | dump |
| States | **32** = `level` (int 0–15) × `waterlogged` (bool); state ids 12535–12566 | dump |
| Default state | `level=15, waterlogged=false` (dump `defaultState` 12566, the maximum — Mojang enumerates booleans true-first, so default is last) | dump + Wiki state table |
| Hardness | **−1** (unbreakable), `diggable: false` | dump |
| Blast resistance | **3,600,000.75** (dump `resistance: 3600000.8`) — explosion-immune class with bedrock/barrier | Wiki + dump |
| `emitLight` / `filterLight` | dump says 15 / 0 — 15 is the **maximum over states**; per-state emission = `level` (0–15), opacity 0 always | dump + Wiki |
| `transparent` / `boundingBox` | true / `"empty"` | dump |
| Drops | `[]` — never drops, by any method | dump |
| Tool | none; cannot be mined at all (like air) | Wiki |
| Rarity | Epic (Java) | Wiki |
| Map colour | 0 NONE dry, **12 WATER** when waterlogged | Wiki |
| Note-block instrument | default (harp) | Wiki |
| Flammable / catches from lava | no / no | Wiki |
| Sound group | `stone` (place/break/hit rows exist despite invisibility) | Wiki |
| Block tags | `dragon_transparent`, `wither_immune` (since 1.19 withers/dragons cannot break it) | Wiki |
| Renewable / natural generation | no / never generates; operator/map-maker block | Wiki |

### 1.2 Behaviour

- **Invisible, no hitbox** — normally. It becomes targetable **only
  while the player holds a light item in the main hand**: then a small
  particle icon (the per-level item sprite, since 1.18; four yellow
  stars before) marks the cell centre and a full-cube outline/hitbox is
  interactive. With particles at the lowest setting the icon vanishes
  but the hitbox remains. In **Survival** the hitbox shows while holding
  the item but the block is **not interactive** (no level cycling); in
  **Adventure** it cannot be placed and placed lights are completely
  inaccessible — only their light shows.
- **Level cycling:** in Creative, use-clicking a placed light while
  holding a light item increments `level` by 1, wrapping 15 → 0. Pick
  block while holding a light copies the placed level back into the
  hotbar. Level 0 is functionally identical to air (but keeps its
  identity for commands/observers).
- **Replaceable:** placing any block into its cell destroys the light
  (no drop). Breaking a neighbour does nothing — it attaches to nothing
  and needs no support; it floats anywhere.
- **Fluids:** water/lava cannot flow through a dry light (it blocks flow
  like a solid for fluid purposes). It is waterloggable: placing it in
  water, or water into its cell (bucket/debug stick), sets
  `waterlogged=true` and the cell then contains source water + light.
  (Bedrock also lets flowing water share the cell; Java does not.)
- **Falling blocks** (sand/gravel/anvil) pass through it as through air;
  if one lands in/over the cell the light is destroyed (replaced).
- **Pistons:** Wiki states push/pull for Bedrock with a `[verify]` tag;
  Java push reaction is not pinned by the sources read here — default
  properties imply `Normal` (movable, counts toward 12), but this must
  be verified in Java before implementation `[verify]`. Do not clone
  barrier's `Block` or torch's `Destroy` on assumption.
- **Observers** detect its state changes (placement, cycling, removal).
- **Redstone:** non-conductor, emits no signal; light output never
  *reduces* existing light — it only adds (no "dark block").
- **Obtaining:** Creative inventory Operator Utilities tab (cheats +
  operator-items option, since 1.19.3), or `/give`. The item's level is
  carried by the `block_state` component:
  `/give <target> minecraft:light[block_state={level:"<int>"}]`; a
  missing/invalid component shows the yellow-stars placeholder sprite
  and places at level 15. In the inventory each level has its own
  sprite with the number in the top-left corner. No recipe, no loot, no
  survival source.
- **Placement:** placed like a normal block against a face, at the
  item's level; placing into water waterlogs it. Survival placement is
  allowed if somehow obtained; Adventure placement is refused.

## 2. ZaCraftntion today

- **Absent.** No `zc:light*` key in `builtin.rs` (registry currently
  927 states incl. air, `BUILTIN_COUNT`), no item row in `zc-items`,
  nothing in the creative inventory. `/give light` and
  `/setblock … light` cannot resolve.
- **Lighting engine is ready.** `zc-lighting` reads `def.emission`
  per state (`engine.rs` emission seeding + decrease handling on edit),
  so 32 rows with `emission = level`, `opacity = 0`,
  `face_occlusion = NONE` propagate exactly, including level-0 = air
  and sky light passing straight down unattenuated. No engine change.
- **Mesher is ready.** Non-fluid `BlockShape::Empty` cells are skipped
  (`mesher.rs`: `def.shape == BlockShape::Empty && !is_fluid` →
  continue), so invisibility is free — *provided* the row is `Empty`,
  not a `NonFull` prop (the lever/torch stretched-box fake class) and
  not `FullCube` with a transparent tile. No tile is needed or wanted
  for the block itself.
- **Physics is ready.** `collision_shape` returns `None` for
  `has_collision == false` / `Empty`; `is_targetable` is
  `shape != Empty && layer != Fluid`, so an `Empty` row is untargetable
  — correct for the normal case, wrong for the held-item case (below).
- **Placement path is half-ready.** `try_place` in
  `zc-sim/src/interaction.rs` places into the cell adjacent to the hit
  face only if that cell's def has `props.replaceable`. A light row
  with `replaceable = true` is therefore correctly destroyed by placing
  into it — but the player can never target the light cell itself to
  place against it, and placing a light *item* needs the item to exist
  and to carry a level.
- **Fluids accidentally correct (dry case).** `zc-behavior/fluid.rs`
  flows only into `is_air()` cells, so water/lava correctly refuse to
  enter a dry light cell. The waterlogged half does not exist:
  waterlogging is unimplemented generally (waterlogged leaves/roots
  states are inert rows), there is no bucket item, and a
  `waterlogged=true` light row would be a dry cell with a lying name
  until the fluid-in-cell convention lands.
- **Falling blocks half-ready.** `is_falling_support` returns false for
  no-collision/non-full-cube occupants, so gravity blocks fall through
  a light cell; the landing outcome ("landed in a replaceable cell" in
  `zc-entities`) then replaces it — correct, *iff* `replaceable = true`
  is set, which is exactly the flag a naive row would forget.
- **Explosion:** `tnt.rs` treats `blast_resistance < 100` as
  destructible. The row must carry the real 3,600,000.75 or TNT deletes
  map lighting. `apply_minecraft_props` defaults blast to 0 and —
  worse — defaults `p.drop = Some(key)`, so an unarmed row would also
  invent a drop. Both need an explicit arm. Derivations that *do* come
  out right for an `Empty`/no-collision row: `spawn_surface = false`,
  `sight_opaque = false` (opacity ≠ 15).
- **Item system cannot carry the level.** `ItemKind::Block(BlockStateId)`
  binds one item row to one state; `ItemStack` has no per-stack payload
  (the same wall as banner layers / shulker contents / head profiles).
  One `zc:light` item can therefore only ever place one level.
- **No conditional targeting, no use-on-block, no pick-block, no
  particles, no observer, no adventure mode.** `is_targetable(def)` has
  no held-item/gamemode context; `try_place` hard-codes special cases
  (lever, piston, log, leaves) with no general use seam; there is no
  middle-click pick block at all; the renderer has no particle system
  for the reveal icon; observer is absent. Creative instant-break of
  bedrock exists, but light is untargetable so that path never sees it.
- **Textures:** the Faithful sparse clones contain only
  `textures/block/`; there is no `light` block tile (correctly — the
  block has no model) and no item sprites in the clone. The 16 level
  sprites + placeholder are *item* textures; sourcing them needs the
  item-texture tree of the packs, not the block atlas. Zero atlas tiles
  should be spent on this block.

## 3. Gap table

| # | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| 1 | 32 states, emission = level, invisible, replaceable, unbreakable, blast-immune | absent entirely | identity |
| 2 | Item carries level via `block_state` component; 16 sprites; invalid → stars + 15 | no item; no per-stack payload in `ItemStack` | identity |
| 3 | Targetable only while holding light (main hand); Creative cycles level on use, wrap 15→0; pick-block copies level | static `is_targetable`; no use seam; no pick-block | identity |
| 4 | Held-item particle reveal icon per level (particles-off still leaves hitbox) | no particle system; no item sprites in clones | major (usability) |
| 5 | Waterlogged form holds source water + light; fluids blocked when dry | dry blocking accidental-correct; waterlogging unimplemented, no bucket | major |
| 6 | Survival: hitbox visible, not interactive; Adventure: unplaceable, inaccessible | no adventure mode; no gamemode-conditional interaction | minor |
| 7 | Observer detects changes; `dragon_transparent`/`wither_immune`; piston reaction `[verify]` | no observer/dragon/wither; push reaction must not be guessed | minor/deferred |
| 8 | Operator Utilities creative tab, cheats-gated | creative inventory is a flat item list; no operator gating | minor |

## 4. Plan (dependency-ordered)

1. **Rows first (cheap, honest):** append 32 states
   `zc:light/level_<n>` × dry/waterlogged (key scheme to match the
   leaves `/`-variant convention; parent serialises allocation — no ids
   claimed here). Each row: `shape: Empty`, `has_collision: false`,
   `opacity: 0`, `emission: level`, `face_occlusion: NONE`,
   `hardness: -1.0`, `tool: None`, render layer irrelevant-but-not-Fluid
   (Cutout, matching other empty props). Props arm in
   `apply_minecraft_props` (explicit, before any prefix arm can catch
   `light_blue_*` — note the family-prefix trap: `family` splits on
   `_`, so a careless `light` arm must match the full key, never the
   family): `blast_resistance: 3_600_000.75`, `replaceable: true`,
   `drop: None`, `map_color: 0` dry / `12` waterlogged,
   `sound: Stone`, `push:` per verified Java value, flammability 0/0,
   `spawn_surface: false` (derived, pin it anyway). Helper
   `light_state(level, waterlogged)` + `light_level(id)` in `builtin.rs`
   mirroring `leaves_state`. Pin tests: emission ladder 0–15 both
   waterlogged forms, mesher emits zero quads, lighting seeds level and
   level-0 seeds nothing, TNT blast predicate refuses, falling support
   false, `try_place` into the cell succeeds (replaceable), raycast
   passes through.
2. **Item interim (owner decision, §5):** either (a) 16 item rows
   `zc:light_0..15` bound to the dry states — immediately usable,
   creative-inventory visible, but invents 16 item ids Minecraft
   doesn't have and pollutes `/give`; or (b) one `zc:light` item bound
   to level 15 (the default/placeholder behaviour) and level control
   only via cycling/`/setblock` until per-stack payload lands. (b) is
   the honest interim; (a) is the usable one. Do not silently pick.
3. **Conditional targeting + use seam (shared architecture):**
   `is_targetable` needs held-item context — thread the selected item
   (and gamemode) into the raycast/targeting query in `zc-physics`/
   `zc-sim`, targetable iff held item is a light item, full-cube
   targeting box in that case only. Then the use-on-block seam (shared
   with door toggle, candle, daylight detector, composter): use on a
   light in Creative while holding light → `level = (level+1) % 16`,
   preserving waterlogged, emitting a normal `BlockEdit` so lighting
   decrease/increase handling and neighbour updates fire. Survival:
   targetable, use does nothing. This seam is the same one a dozen
   analyses are waiting on; light is a clean, small proving case.
4. **Reveal icon:** needs the particle system (or a renderer overlay
   pass drawing the level sprite at cell centres within range while a
   light item is held — cheaper and arguably better on the Vega, but a
   deviation to name). Item sprites must be sourced from the Faithful
   item tree (16 levels + placeholder) under the same licence/credit
   rules; until then a numbered placeholder is a named deferral, not a
   silent fake. Particles-off setting behaviour rides along.
5. **Waterlogging convention (shared):** when fluid-in-cell lands,
   `waterlogged=true` rows become source-water cells that still emit;
   placing light into water and bucket-placing water into light set the
   flag; map colour 12 already pinned. Until then the 16 waterlogged
   rows are allocation-only — which is still the right call, because
   state allocation is append-only and 16-now/16-later would split the
   family (same argument as amethyst buds/sculk: allocate 32).
6. **Consumers later:** observer detection (free once observer exists —
   it watches state changes), dragon/wither immunity tags (with those
   mobs), operator-tab gating (with creative-inventory redesign),
   pick-block level copy (with pick-block generally), adventure-mode
   rules (with the gamemode).

## 5. Owner questions

1. **Item interim:** one `zc:light` item at level 15 (honest, level via
   cycling) or 16 item rows (usable now, invented ids)? Recommendation:
   one item + cycling, since cycling is needed anyway and 16 rows would
   need deleting when per-stack payload lands.
2. **Allocation:** 32 states now (incl. inert waterlogged half) vs 16
   dry only? Recommendation: 32 — append-only registry, family stays
   contiguous, waterlogging is core to this block's map-making use.
3. **Reveal rendering:** real particles (needs particle system) or
   renderer overlay sprites while holding the item (cheaper, deviation)?
4. **`--` criteria:** recommend holding `--` until rows + item + cycling
   + reveal land; waterlogged behaviour and observer can be named
   deferrals. A rows-only landing is `-` (studied/registered), never
   `--` — invisible light you cannot see, target, or adjust is not yet
   the Minecraft block.

## 6. Clone traps pinned

- Glowstone/`emissive_cube` clone: opaque, occluding, collidable,
  visible, hardness 0.3, drops dust — every axis wrong.
- Torch/`prop()` clone: `NonFull` stretched box renders a visible
  inset cube and becomes targetable/minable (hardness 0).
- Dump `emitLight: 15` read as constant emission: levels 0–14 would all
  shine at 15; emission is per-state.
- Forgetting `replaceable: true`: light becomes an indestructible
  invisible wall cell that placement and falling blocks cannot clear.
- Forgetting the props arm: blast 0 (TNT deletes it) + invented
  self-drop from the `p.drop = Some(key)` default.
- `light` prefix arm catching `light_blue_*`/`light_gray_*` families
  (wool, concrete, carpet, glass…) in `apply_minecraft_props`.
- Level-0 row optimised away as "just air": identity matters for
  commands, observers, cycling (0 is one click below 1), and save
  round-trip.
