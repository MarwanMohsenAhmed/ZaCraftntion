# Firefly Bush — deep analysis

Block: `minecraft:firefly_bush` → ZaCraftntion
`zc:firefly_bush`, **absent entirely** (no registry row,
item, tile, or code reference; only an unmarked
`BLOCK-LIST.md` line). Allocation: **1 state / 1 item /
2 tiles** (base + emissive overlay, see below), appended
at the next free ids — do not hard-code an id here, the
registry is moving wave by wave. Sources: local
PrismarineJS dump (26.1 block 1167 / item 208, 1.21.11
block 1165 / item 208 — rows identical), Minecraft Wiki
`Firefly Bush`. Faithful tiles verified in both local
clones: `firefly_bush.png` (f32 32×32, f64 64×64, single
frame) **and** `firefly_bush_emissive.png` (f32 32×320,
f64 64×640 = 10-frame animated strip, `.mcmeta`
frametime 3). Neither is bundled yet.

## 1. Minecraft spec (Java)

- **Identity**: decorative plant (1.21.5 "Spring to Life")
  whose whole point is atmosphere: faint light + drifting
  firefly **particles** in darkness + night buzzing.
  Renewable. Not pottable `[verify]`. Bedrock snowlogging
  (kills light/particles/sound) is not to clone.
- **1 state**: no properties — no `waterlogged` (fluid
  flow breaks it), no age, no facing. Dump: `states: []`,
  `boundingBox: empty`, `transparent: true`,
  `filterLight: 0`.
- **Static row**: hardness **0.0**, blast **0.0**, stack
  64, emission **2** (dump `emitLight: 2`), map colour
  **7 PLANT**, note-block instrument default (harp),
  flammable but does **not** catch fire from lava
  (ignite/burn odds `[verify]`, cf. bush 60/100 — do not
  assume), sound type `sweet_berry_bush` (break/place
  vol 0.8 pitch 0.8, grass hit/step/fall) — **not** the
  plain `grass` type bush uses. No recipe, not fuel
  `[verify]`, no XP.
- **Shape**: cross plant, cutout, no collision,
  replaceable `[verify]` (cf. bush), piston push
  **destroy** (with loot), does not suffocate/conduct/
  support. Outline extents `[verify]` against the model.
- **Tint — clone trap**: texture is **pre-coloured**
  (dominant Faithful pixels dark olive ≈ (54,59,30)),
  unlike bush/short_grass whose greyscale tiles take the
  biome grass tint. Firefly bush takes **no tint**;
  routing it into the bush arm's tint (or the current
  bush Foliage bug) double-darkens it.
- **Emissive overlay — the visual identity**: the
  pulsating "fireflies" on the bush render at **maximum
  brightness regardless of surrounding light** (placed
  form only; item form uses ambient brightness). This is
  a second animated texture layer
  (`firefly_bush_emissive`, 10 frames, frametime 3)
  composited over the base cross — not the block-light
  emission 2, which is separate and tiny.
- **Particles — the behavioural identity**: if internal
  light at its position ≤ **13** (even if covered by
  blocks), each tick **70%** chance to spawn a firefly
  particle in an air block up to 5 above and 5
  horizontally (Java; Bedrock 10 — do not clone).
  Particles live 200–300 ticks, fade in/out pale yellow,
  move erratically, collide with solids, glow visually
  but emit **no actual light**.
- **Ambient sound**: at night (day-time 12600–23400),
  random buzzing (`block.firefly_bush.bush`) if no
  collidable block above (leaves excepted). Independent
  of the particle light gate: a dark cave by day gets
  particles, no buzz.
- **Harvest/drops**: instant-break (0.05 s) with anything
  or hand, **always drops itself** — no shears/Silk
  condition. Also drops itself when support is
  moved/removed/destroyed, water/lava flows in, a piston
  pushes it or into its space, or its mud support
  converts to clay.
- **Support/placement**: vegetation soil set (grass
  block, dirt family, farmland, mud, muddy mangrove
  roots, moss/pale moss, mycelium `[verify exact tag]`);
  not sand family (dead_bush-only extension). Unsupported
  placement refused; support loss pops it **with
  self-drop**. No light requirement `[verify]`.
- **Interactions**: bone meal spreads it to neighbouring
  blocks (renewable loop; attempt count/area `[verify]`,
  cf. bush). Composter **30%**. Wandering trader sells
  1 for 3 emeralds (6%, 12 in stock).
- **Generation**: random patches on grass near water in
  most Overworld biomes; on mud near water in mangrove
  swamps; anywhere in swamps; abandoned camps in
  swamps/forests. Densities/placed-feature ids
  `[verify]` before terrain work.
- **Clone traps**:
  - vs `bush`: emission 0, greyscale grass-tinted,
    shears/Silk-only self-drop, `grass` sound, no
    particles/buzz/emissive layer. Firefly is the
    opposite on drops, tint, and sound.
  - vs `brown_mushroom`: also an emissive cross plant
    (emission 1) — the right *shape* template
    (`plant_def(key, emission)`), but mushroom map 26,
    opaque-below support, random-tick spread, no
    self-drop guarantee. Clone the def helper, not the
    props arm.
  - vs glowstone/lantern class: emission 2 is ambient
    decoration, not a light source; do not "fix" it up.

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:firefly_bush` anywhere in `crates/`.
  Landing the row is cheap because the family machinery
  exists: `plant_def("zc:firefly_bush", 2)` in
  `crates/zc-registry/src/builtin.rs` (Cross, cutout,
  opacity 0, hardness 0, no collision — same helper as
  brown_mushroom emission 1), a props arm (blast 0,
  map 7, ignite/burn `[verify]`, push Destroy,
  `spawn_surface=false`, replaceable, `drop=self` —
  note the ground-plant arm sets `drop=None` for
  bush/grass; firefly must **not** join that arm
  verbatim), `block_item` in zc-items (stack 64, not
  fuel), tiles in zc-meshing `tiles.rs` +
  `resource_pack.rs`.
- **Ground-plant range trap**: `is_ground_plant(id)` is
  the hard-coded range **621..=642**; an appended state
  falls outside it, so placement support gate (zc-sim
  `try_place`), support-pop (zc-behavior
  `step_ground_plant`), and the behaviour dispatch
  ranges at `lib.rs:408/498/635` would all silently
  skip it — it would place on stone and float forever.
  The range (or a key-based predicate) must be extended
  deliberately, and `step_ground_plant`'s pop loot
  (only dead_bush stick today) must pay the firefly
  self-drop.
- **Support predicate**: `sapling_can_survive_on` =
  dirt, grass (+snowy), coarse dirt, podzol (+snowy),
  muddy roots, mud — missing farmland, moss, pale moss,
  mycelium, rooted dirt (shared family gap, same as
  bush §2; fix once for the family).
- **Emissive rendering gap**: mesher computes
  `emissive = def.emission > 0` for cube faces
  (`mesher.rs:739`) but the Cross path hard-codes
  `pack_flags(tint, false)` (`mesher.rs:773`) — even
  brown_mushroom's cross quads carry no emissive flag.
  And the flag is whole-quad: there is no second
  overlay quad, no per-tile emissive mask, and no
  animated-tile support (animated strips elsewhere are
  cropped to frame 1). So today the bush would render
  as a plain dark cross lit by ambient + its own
  emission-2 light field — the glowing dots, its
  identity, absent. Cropping the emissive strip to one
  frame and compositing it into the base tile would
  fake the dots but they'd darken with ambient light,
  wrong at night exactly when it matters.
- **Particles**: no particle system exists at all
  (`grep -ri particle crates/` = 0 hits). No ambient
  block sound either (no audio engine; `SoundGroup`
  has no SweetBerryBush variant — Grass is the interim,
  recorded as such).
- **Missing systems**: no bone-meal use interaction
  (item is material only), no composter (30%
  unrecorded; leaves-descriptor `compost` field is the
  precedent shape), no wandering trader/trades, no
  terrain vegetation scatter and no swamp/mangrove
  biome (`Biome` = Ocean/Plains/Forest/Desert/
  RockyHills), no `instrument` field (harp default is
  the safe interim), no catches-from-lava field
  (flammability rows can't express "flammable but not
  from lava" — shared with the fire-engine queue).

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tiles | 1 / stack 64 / base+emissive | absent | cheap row, 2 tiles |
| Hardness/blast/map | 0 / 0 / 7 PLANT | — | in props arm |
| Emission | 2 | lighting engine ready | `plant_def(_, 2)` |
| Drops | always self, incl. pop/piston/fluid | ground-plant pop pays ~nothing | arm + pop loot |
| Tint | none (pre-coloured) | bush arm would tint | keep out of tint arms |
| Support | vegetation set incl. farmland/moss/mycelium | subset predicate; range 621..=642 excludes append | shared family gap + range fix |
| Emissive overlay | animated, fullbright dots | Cross path `emissive=false`; no overlay/anim tiles | render system |
| Particles | 70%/tick, light ≤13, 5×5, 200–300 t | no particle system | system (identity) |
| Night buzz | 12600–23400, open sky above | no audio | system |
| Bone meal / composter | spread / 30% | neither exists | system |
| Generation/trader | near-water patches, swamp, camps; 3 emeralds | no scatter, no swamp biome, no trader | terrain + entity |

## 4. Plan (dependency-ordered)

1. **Row + item + base tile** (registration wave):
   `plant_def("zc:firefly_bush", 2)`, own props arm
   (map 7, blast 0, push Destroy, replaceable,
   `drop=self`, flammability `[verify]`), block item,
   Faithful base tile both packs, **no tint**. Pin
   tests: emission 2, drop self by hand, tint None.
2. **Ground-plant membership**: extend/replace the
   621..=642 range so placement gate + support-pop +
   dispatch cover the appended state; pop pays
   self-drop. Pin: place-on-stone refused,
   support-removed pops with item, place-on-sand
   refused (dead_bush contrast).
3. **Support predicate completion** (family wave with
   bush): farmland/moss/pale-moss/mycelium/rooted-dirt.
4. **Emissive overlay**: second cross quad pair with
   the emissive tile, fullbright (fix Cross
   `pack_flags` emissive while there — brown_mushroom
   benefits); animated-tile support (10 frames,
   frametime 3) or recorded frame-1 interim. This is
   the shared animated-texture queue (prismarine,
   magma, sculk…), not a firefly one-off.
5. **Particle system** (identity): light-gated
   (≤13 internal) ambient emitters; firefly parameters
   above as the first customer alongside spore blossom
   / dripping / torch smoke. Budget for weak Vega:
   70%/tick/bush × patch density is the load case.
6. **Bone-meal spread + composter 30% + buzz** when
   those systems land; record explicitly.
7. **Generation**: near-water patch feature; swamp /
   mangrove-swamp biomes and abandoned camps are
   terrain/structure scope. Wandering-trader trade
   with the trader entity.

## 5. Owner questions

- `--` criteria: recommended held until row + support/
  pop-self-drop + emissive overlay land (the glowing
  dots are the block); particles/buzz/generation as
  recorded system deferrals — or held for particles
  too, since drifting fireflies are arguably the
  identity (same call shape as spore_blossom).
- Registration-first (Marwan 2026-12-26 «لا كمل بعدين»):
  land the inert row now in a cube/plant batch, or
  hold until the emissive-overlay step so it never
  ships as a plain dark bush?
