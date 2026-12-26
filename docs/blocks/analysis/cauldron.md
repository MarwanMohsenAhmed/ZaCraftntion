# Cauldron — deep analysis

Block: `minecraft:cauldron`. ZaCraftntion: **absent entirely** — no
state, item, tile, recipe, or behaviour arm names it
(`grep -rin cauldron crates/` is empty; `docs/blocks/BLOCK-LIST.md`
lists `cauldron`, `water_cauldron`, `lava_cauldron`, and
`powder_snow_cauldron` unmarked). This is not one inert cube: in
Java it is a four-block family whose contents live entirely in
block identity/`level`, with **no block entity**. Allocation
needed, counts only, no ids claimed: **8 states / 1 item / 4
cauldron tiles** for the family (empty 1 + water 3 + lava 1 +
powder snow 3), plus bucket/bottle items. Faithful tiles verified
in both local clones: `cauldron_bottom.png`, `cauldron_inner.png`,
`cauldron_side.png`, `cauldron_top.png` (f32 + f64); contents can
reuse the water/lava/powder-snow surface tiles.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **Family/state layout (Java)**: `cauldron` 1 state (empty);
  `water_cauldron` `level` 1–3; `lava_cauldron` 1 state (always
  full, no levels, bottles refused); `powder_snow_cauldron`
  `level` 1–3. Dump: 26.1 blocks 387–390, states 9460–9467;
  1.21.11 blocks 386–389, states 9259–9266. Identical rows.
  Bedrock's six levels, dyed water, potion storage, and tipped
  arrows are **not** Java behaviour — do not implement them.
- **Static row, all four blocks**: hardness 2.0, blast resistance
  2.0, stack 64, `filterLight` 0, transparent, non-flammable,
  map colour 11 STONE, note instrument default (harp), **stone
  sound group despite being iron** (Mojang-confirmed, not a bug
  to "fix"). Emission: empty/water/powder snow 0, **lava 15**.
- **Tool/drop**: any pickaxe required — mined without one it
  drops nothing (harvest gate, `mineable/pickaxe`). Every variant
  drops the plain `cauldron` item; **contents are always lost**
  on break, explosion, or piston destruction `[verify piston]`.
  No Silk Touch distinction.
- **Recipe**: 7 iron ingots in a U (bottom row + both side
  columns). Iron ingot already exists in `zc-items`; shaped
  crafting does not.
- **Shape**: open-top vessel, not a solid cube — four walls, a
  floor, feet/rim detail, and a contents surface whose height
  rises with `level`. Entities can stand/fall inside; the rim
  must be jumped out of. Exact wall thickness, interior floor
  height, and per-level surface heights are Mojang-model data
  `[verify]`; this is the shared multi-box geometry class
  (composter bin, candle, lever), and a stretched inset box
  would repeat the fake the owner already flagged.
- **Water interactions**: water bucket fills empty/partial →
  level 3 and returns an empty bucket; empty bucket on level 3
  only → water bucket, cauldron empties (partial levels refuse
  the bucket). Water bottle adds exactly 1 level (refused at 3);
  glass bottle removes exactly 1 level → water bottle (works at
  any level ≥1). Fish/mob buckets do **not** fill it in Java.
  Water survives in the Nether and never freezes; biome water
  tint applies to the surface in Java.
- **Lava interactions**: lava bucket → `lava_cauldron`, empty
  bucket back; empty bucket reverses it. No bottle use, no
  partial levels. Emits light 15, burns non-fire-resistant
  entities inside, does **not** spread fire to neighbours, and
  does not react with water outside the cauldron. Putting water
  into a lava cauldron removes the lava `[verify exact Java
  bucket/bottle refusal vs replacement rules per contents pair]`.
- **Powder snow interactions**: powder snow bucket fills an
  **empty** cauldron to level 3; a partial powder-snow cauldron
  cannot be topped up by bucket (the bucket instead tries to
  place powder snow against it — pinned negative). Empty bucket
  on level 3 → powder snow bucket. Standing inside causes no
  freeze damage and leather boots do not prevent falling in;
  falling in does not cancel fall damage.
- **Environmental collection (identity)**: an empty or
  water-filled cauldron exposed to rain slowly gains water
  levels (random, ~5% of the snowfall accumulation rate
  `[verify exact random-tick probability]`); during snowfall an
  empty/partial powder-snow cauldron gains powder-snow levels
  instead. A cauldron up to 10 blocks below a downward pointed
  dripstone with a water source (or waterlogged block, Java)
  above the dripstone's support slowly fills with water; with
  lava above it fills completely with lava — this is Java's
  renewable-lava machine. Any solid block (or fluid, Java) in
  the drip column blocks filling.
- **Washing**: using dyed leather armour, leather/wolf armour,
  or a dyed shulker box on a water cauldron removes the dye;
  using a banner removes its **top** pattern layer. Each wash
  consumes exactly 1 water level; the water does not become
  dyed. Undyed items are refused without consumption `[verify]`.
- **Extinguishing**: a burning entity (player, mob, item,
  flaming arrow in Java) that reaches water or powder snow in
  the cauldron is extinguished, consuming 1 level per entity;
  powder snow then converts to water at one less level (level 1
  powder snow → empty `[verify]`).
- **Water negatives pinned**: cauldron water does not absorb
  explosion or fall damage, does not let players swim/float,
  does not activate Riptide, does not damage endermen/striders/
  blazes, does not drown mobs, fish ignore it, and a sponge
  cannot suck it up. Implementing it as a real fluid cell would
  break every one of these.
- **Comparator**: output = fill level — 0 empty, 1/2/3 for
  water or powder snow levels, **3 for lava**. Readable
  directly or through one solid block, with the through-block
  update lag preserved. Level changes send comparator updates,
  not general neighbour updates.
- **Pistons**: cauldrons are pushable/pullable and keep their
  contents/level (no block entity to block movement) — a
  comparator-readable memory cell in piston circuits.
- **Profession/generation**: leatherworker job-site block;
  generates in swamp huts (empty), igloo basements (water level
  2), woodland mansions, village tanneries (filled; three in
  Java plains), trail ruins/abandoned camps `[verify version]`.

## 2. Current ZaCraftntion behaviour

- Nothing: no `zc:cauldron` (or filled variants) state/item/
  tile/recipe/behaviour. Sibling analyses already depend on it:
  lava (renewable dripstone route), pointed dripstone,
  powder snow (snowfall renewal), banner/shulker washing, fire
  extinguishing.
- **No bucket or bottle items at all** (`grep bucket
  crates/zc-items/src/lib.rs` empty): no empty/water/lava/powder
  snow bucket, no glass/water bottle, and `ItemDef` has no
  remainder/return-item model, so even the fill/empty loop has
  no items to exchange. Iron ingot and leather exist.
- **No use-on-block seam**: `try_place` in
  `crates/zc-sim/src/interaction.rs:70` still hard-codes the
  lever toggle before hotbar validation; there is no held-item
  dispatch, sneak-bypass, or item-exchange channel back to the
  inventory. Every cauldron interaction (bucket, bottle, wash)
  is inexpressible today.
- **No weather**: no rain/snowfall system, biome temperature, or
  sky-exposure collection tick, so rain/snow filling has no
  producer. Random-tick host + seeded RNG exist (grass/leaves),
  which is the right deterministic home once weather lands.
- **No pointed dripstone** block or drip logic, so the
  renewable water/lava identity cannot be wired; the dripstone
  analysis already pins the ≤10-block column rule.
- **No comparator / analog channel**: redstone sources are
  boolean 15-or-nothing (`source_powers_direction`,
  `crates/zc-behavior/src/redstone.rs:27`); a 0–3 fill readout
  is unrepresentable, as with composter/daylight detector.
- **No entity-in-block seam**: behaviour cannot see entities,
  there is no `fire_ticks`/burning state, so extinguishing and
  lava-cauldron burning have no trigger; viewer lava damage is
  a hard-coded health drain, not an entity fire model.
- **Geometry**: meshing/physics extents are single-box `NonFull`
  tables duplicated across crates; an open vessel with interior
  floor + rising contents surface cannot be expressed, and the
  contents surface needs its own quad/tint (biome water colour)
  inside the walls.
- Villager is a placeholder body: no professions or job-site
  claiming, so leatherworker is deferred with the other
  workstations. No structures, so generation sites are moot.

## 3. Gap table

| # | Gap | Minecraft | ZaCraftntion | Size |
|---|-----|-----------|--------------|------|
| 1 | Family absent | 8 states (1+3+1+3), 2.0/2.0 pickaxe gate, contents lost on break | nothing | S |
| 2 | Bucket/bottle items | empty/water/lava/powder buckets, glass/water bottles, remainder exchange | no bucket/bottle items, no remainder model | M (shared) |
| 3 | Use-on-block seam | fill/empty/wash by held item, sneak-bypass, refusals without consumption | lever hard-coded, no dispatch | M (shared) |
| 4 | Vessel geometry | walls + floor + level surface, stand inside, jump out | single-box extents, duplicated tables | M (shared multi-box) |
| 5 | Rain/snow collection | slow random fill under open sky, biome-dependent | no weather system | L (shared) |
| 6 | Dripstone filling | ≤10 below tip, water by level / lava full, renewable lava | no pointed dripstone | M (shared) |
| 7 | Washing | leather/shulker undye, banner top layer, −1 level | no dyed-item payloads, no seam | M (shared) |
| 8 | Extinguish/burn | burning entity −1 level, powder→water; lava burns inside | no fire_ticks, behaviour blind to entities | M (shared) |
| 9 | Comparator analog | output 0–3, lava = 3, through-block lag | boolean power model, no comparator | M (shared) |
| 10 | Recipe | 7 iron ingots U | iron exists, no shaped crafting | S–M |
| 11 | Piston memory | push/pull keeps contents | piston exists, cauldron absent | XS once 1 lands |
| 12 | Leatherworker/generation | job site, hut/igloo/mansion/tannery | placeholder villager, no structures | L (deferred) |

## 4. Dependency-ordered plan

1. **Family rows**: 8 states across four keys
   (`zc:cauldron`, `zc:water_cauldron` ×3, `zc:lava_cauldron`,
   `zc:powder_snow_cauldron` ×3), 1 item, 4 Faithful tiles +
   contents surfaces; props 2.0/2.0, pickaxe gate, map 11,
   stone sound, `filterLight` 0, lava emission 15, drop plain
   cauldron from every variant, contents lost. Pin tests:
   hand-break drops nothing, filled break drops empty cauldron.
   Interim shape labelled deviation only — no solid-cube parity
   claim; the vessel waits on multi-box geometry (4).
2. **Bucket/bottle items + remainder model** (shared with
   fluids/furnace): empty/water/lava/powder-snow buckets
   (stack 16 filled `[verify]`, 64 empty `[verify]`), glass and
   water bottles; held-item exchange in the use seam.
3. **Use-on-block seam** (shared): cauldron arm implementing
   the full interaction matrix — bucket fill/empty (full-only
   emptying, partial refusal), bottle ±1 water level, lava
   bucket swap, powder bucket empty-only fill, cross-contents
   refusals/replacements `[verify]` resolved first, Creative
   non-consumption, sneak-bypass placement. Acceptance tests
   per matrix cell, including the pinned negatives (fish
   bucket, partial powder top-up, bottle on lava).
4. **Multi-box vessel geometry** (shared wave): walls + floor +
   rim + per-level contents surface in one extents source for
   meshing/physics/raycast; biome-tinted water surface; stand
   inside / jump out acceptance on the owner's machine.
5. **Comparator analog channel** (shared): cauldron as a 0–3
   proving case beside composter; comparator updates on level
   change, through-block lag preserved.
6. **Environmental filling**: weather system (rain vs snowfall
   by biome temperature + sky exposure) driving random-tick
   collection; pointed dripstone drip arm filling the cauldron
   ≤10 below (water by level, lava full) — renewable lava
   end-to-end test.
7. **Entity interactions**: `fire_ticks` + entity-in-block seam
   → extinguishing (−1 level, powder→water conversion) and
   lava-cauldron burning; water negatives pinned by test (no
   swim, no fall/explosion absorption, no drowning).
8. **Washing consumers**: dyed leather/shulker/banner payloads
   undyed at −1 level when those item systems land.
9. **Recipe + profession/generation last**: 7-iron U with
   shaped crafting (or owner-approved count approximation);
   leatherworker claiming and structure generation with their
   systems.

## 5. Owner questions

- Land the 8-state family + bucket/bottle loop before vessel
  geometry and weather (cauldron looks like an inset box, no
  rain filling meanwhile), or hold for the multi-box wave?
  Recommendation: land with the use seam — it is the proving
  case for bucket remainder exchange — labelling deviations.
- Bucket items are a shared prerequisite (fluids, furnace fuel,
  milking, powder snow): queue the bucket wave before cauldron,
  or bundle buckets into the cauldron wave?
- `--` criteria: recommended after fill/empty matrix + vessel
  geometry + recipe; rain/dripstone/comparator/washing as
  recorded shared deferrals, not blockers — or is renewable
  lava (dripstone) part of cauldron's identity for `--`?
