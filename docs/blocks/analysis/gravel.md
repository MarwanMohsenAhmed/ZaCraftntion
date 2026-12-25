# Gravel — deep analysis and parity plan

Status: analysis only, awaiting owner approval. No code changed by this report.
Target: Java Edition behavior (the project's reference edition), structured
values from minecraft-data 26.1, semantics from Minecraft Wiki, checked
2026-12-25.

Concurrency note: the main agent is implementing the fluid-contact fix,
Phase 0 schema, random-tick dispatch, and the items/mining/drops system in
parallel with this analysis. Everything below is written against the code as
read on 2026-12-25; §4/§5 flag exactly where those in-flight systems land for
gravel so this plan composes with them instead of duplicating them. The
falling-block engine design is **not** re-derived here — `sand.md` already
proposed it; gravel reuses it verbatim (§5.1) and adds only gravel-specific
deltas (flint loot, suspicious variant, recipes, generation).

Sources:

- `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json` — `gravel`,
  `suspicious_gravel`, `coarse_dirt`, `sand` entries.
- Minecraft Wiki: <https://minecraft.wiki/w/Gravel>,
  <https://minecraft.wiki/w/Flint>,
  <https://minecraft.wiki/w/Suspicious_Gravel>,
  <https://minecraft.wiki/w/Falling_block> (via sand.md).
- ZaCraftntion: `crates/zc-registry/src/builtin.rs`,
  `crates/zc-registry/src/lib.rs`, `crates/zc-behavior/src/falling.rs`,
  `crates/zc-behavior/src/lib.rs`, `crates/zc-terrain/src/lib.rs`,
  `crates/zc-entities/src/types.rs`, `crates/zc-sim/src/interaction.rs`,
  `crates/zc-meshing/src/tiles.rs`,
  `crates/zc-render/assets/packs/faithful-{32x,64x}/`,
  `docs/blocks/PHASE0-FOUNDATION.md`, `docs/blocks/analysis/sand.md`.

---

## 1. Minecraft spec (exact)

### 1.1 Identity and numeric properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:gravel`, block + item | Wiki |
| Block states | **1** (no properties; minecraft-data state id 124, min=max=default=124) | blocks.json |
| Hardness | **0.6** | blocks.json, Wiki infobox |
| Blast resistance | **0.6** | blocks.json `resistance`, Wiki infobox |
| Tool | shovel fastest (`mineable/shovel`); **not required** — hand/wrong tool still drops (flint roll applies regardless of tool type) | blocks.json material; Wiki breaking table |
| Breaking time (JE) | hand **0.9 s**; wooden shovel 0.45; stone 0.25; copper 0.2; iron 0.15; diamond 0.15; netherite 0.15; golden 0.1 s | Wiki |
| Drops | **10% flint, else itself** (see §1.2 for the full loot rule) | Wiki; blocks.json `drops:[63]` is only the base item id, the chance lives in the loot table |
| Stack size | 64 | blocks.json |
| Opacity / light | fully opaque (`filterLight` 15), emits 0, not transparent | blocks.json |
| Collision / shape | full 1×1×1 cube (`boundingBox: "block"`) | blocks.json |
| Flammable | **No**; does not catch fire from lava | Wiki infobox |
| Map color | **11 `STONE`**, base RGB **112, 112, 112** (`#707070`) | Wiki infobox |
| Note block instrument | **Snare Drum** (gravel under a note block) | Wiki infobox |
| Friction | default 0.6 (no gravel-specific override) | Wiki materials (not in structured dump) |
| Piston push reaction | **Normal** — pushed and sticky-pulled like ordinary solid blocks | Wiki materials |
| Sound group | `gravel` (`block.gravel.break/step/place/hit/fall`) | Wiki sounds |
| Renewable | Yes — piglin barter (8–16 gravel, ~8.53% = 40/469 per gold ingot); also enderman-held gravel always drops on death | Wiki |
| Tags (Java) | block: `bamboo_plantable_on`, `enderman_holdable`, `mineable/shovel` | Wiki data values |

### 1.2 The flint loot rule (gravel's signature mechanic)

Gravel is the game's flint source. Exact Java rule when the block is
**destroyed by mining** (Wiki Gravel + Flint, agreeing):

| Tool enchantment | P(flint) | Else |
|---|---|---|
| none | **10%** (1/10) | drops 1× gravel |
| Fortune I | **14.2857…%** (1/7) | drops 1× gravel |
| Fortune II | **25%** (1/4) | drops 1× gravel |
| Fortune III | **100%** | — |
| Silk Touch (any) | **0%** | always drops 1× gravel |

Corollaries that matter for implementation:

- Exactly **one** item drops either way; flint *replaces* the gravel, it is
  not a bonus roll. Fortune changes the probability, never the count.
- The roll is independent of tool type: bare hand, pickaxe, axe all roll
  10%. Only Fortune/Silk Touch on the held tool matter.
- **Falling gravel that breaks on a non-solid/non-full block drops itself
  and never rolls flint** (§1.3). This is the classic torch trick and the
  reason the falling engine's landing policy must carry a "no loot roll,
  drop self" branch distinct from mining loot.
- Explosion destruction follows the generic loot rule (survives with
  probability 1/explosion power in JE loot tables) — same shared loot
  engine question as every block; gravel adds nothing special.
- Flint is an item with no block form; it feeds flint-and-steel, arrows,
  fletching table recipes (item-system scope, not gravel scope).

This is a *probabilistic alternative-drop* loot table — the first one in the
basics wave. Whatever loot representation the in-flight items/mining work
chooses must express: weighted alternatives, enchantment-conditioned
weights (Fortune table above), Silk Touch override, and a deterministic RNG
source (seeded, replay-safe — see §5.3).

### 1.3 Gravity — falling block entity

Identical mechanics to sand; full derivation in `sand.md` §1.2, not repeated.
Gravel-specific points only:

- Unsupported gravel becomes a `minecraft:falling_block` entity on block
  update; lands as a block on a solid top surface.
- Landing in a cell occupied by a non-solid block (torch, rail, redstone
  dust) or non-full block (bottom slab, soul sand): **breaks, drops 1×
  gravel item, never flint**, and the occupant (torch etc.) survives.
- Gravel **can be placed directly on a non-solid block without falling**
  (placement does not itself trigger the fall; a later block update does).
  This asymmetry is real JE behavior and must be preserved — it is what
  makes gravel-on-torch a stable decoration until disturbed.
- Falling onto a player/mob: suffocation (1 HP per 10 ticks with eyeline
  inside the cube) until the block is destroyed, the entity moves out, or
  it dies. No anvil-style impact damage.
- Cobweb slows the fall; passing fully through / touching a block inside
  the web breaks it into the item drop.
- Worldgen-floating gravel stays until it receives a block update.

### 1.4 Generation (where Minecraft puts it)

- **Ore-feature blobs**: 14 attempts per chunk, feature size 0–160, all Y
  levels, all biomes; replaces stone, granite, andesite, diorite, tuff,
  deepslate. This is the dominant underground source — large pockets, the
  classic cave-in hazard.
- **Shallow-water disks** replacing dirt in grassy biomes except swamps,
  most commonly rivers, flatlands, undeep oceans; one layer in deeper
  water (oceans incl. cold/frozen).
- **Windswept gravelly hills**: gravel layers cover most of the surface.
- **Stony shores**: gravel strips.
- Structures: cold/warm ocean ruins, trail ruins, villages, abandoned
  camps (paths/fill).
- Nether: layers along lava-sea shores (1 deep in Nether wastes, 3–5 in
  soul sand valley / basalt deltas), ore blobs replacing netherrack
  2/chunk, size 0–160, Y 5–41. (Nether is out of current scope; recorded
  for the dimension wave.)

### 1.5 Crafting / conversions involving gravel

| Recipe | Input | Output |
|---|---|---|
| Coarse dirt | 2× dirt + 2× gravel (2×2 checkerboard) | 4× coarse dirt |
| Concrete powder (×16 colors) | 4× sand + 4× gravel + 1× matching dye | 8× concrete powder |

Gravel is an ingredient, never a crafting output. Coarse dirt (hardness
0.5, blast 0.5, shovel, 1 state — blocks.json) does **not** fall and grass
does not spread onto it; it exists in this report only because gravel is
half its recipe. Concrete powder is itself a gravity block that hardens on
water contact — family member of the falling engine, separate block report.

### 1.6 Suspicious gravel (archaeology variant)

Separate block, recorded here because it shares gravel's falling engine
with a different landing policy and converts *into* gravel:

- Hardness/blast **0.25/0.25**, shovel, 1 block with `dusted` 0–3
  (4 states, minecraft-data ids 125–128), drops **nothing** when mined —
  even with Silk Touch; unobtainable by mining.
- Generates in cold ocean ruins and trail ruins (some trail-ruins gravel
  is replaced by it), each naturally generated one holding structure loot.
- Brushing (brush item, 96 ticks = 4.8 s, stages at 6+20+30+40 ticks)
  extracts the loot item and **converts the block into regular gravel**.
  Stopping mid-brush reverts stages gradually. Player-placed suspicious
  gravel yields nothing when brushed.
- Gravity-affected but **always breaks with no drop after any fall**;
  piston push destroys it, sticky piston cannot pull it. (JE quirk: falling
  >600 ticks — cobweb/bubble column — drops it as an item without loot;
  documented, recommend not replicating until archaeology exists.)
- Textures: Faithful source has `suspicious_gravel_0..3.png` in both
  resolutions (verified in `~/workspace/faithful-ref/f{32,64}`), matching
  the 4 `dusted` states.

Archaeology (brush item, loot tables per structure, block-entity loot
storage) is a system of its own; suspicious gravel should land with it, not
with plain gravel. What plain gravel needs from it now is only that the
falling engine's landing policy be per-family data (§5.1), which sand.md
already specified.

### 1.7 Interactions / support

- **Bamboo** can be placed and grown on gravel (`bamboo_plantable_on`).
  Sugar cane / cactus / dead bush / turtle eggs do **not** accept gravel
  (they key on the `#sand` tag / dirt-family) — gravel is not a plant
  substrate beyond bamboo.
- Full opaque cube ⇒ redstone conductor (strong/weak power semantics of a
  solid block), suffocating, mob-spawnable surface, blocks light fully.
- Endermen can pick up and carry gravel (`enderman_holdable`).
- No random tick, no fluid interaction, no fire interaction, no
  bonemeal/hoe/shovel transformation (shovel is only the fast tool).

---

## 2. ZaCraftntion today

### 2.1 Registry row — already exact where expressible

`crates/zc-registry/src/builtin.rs:23` — `GRAVEL = BlockStateId 5`;
`builtin.rs:366` — `opaque_cube("zc:gravel", 0.6, ToolTag::Shovel)`.
Hardness 0.6 ✓, shovel ✓, opacity 15 ✓, emission 0 ✓, full cube +
collision ✓, 1 state ✓. Same situation as stone/dirt/sand: every field
the current `BlockDef` (`crates/zc-registry/src/lib.rs:164` — key, opacity,
emission, face_occlusion, render_layer, shape, has_collision, hardness,
tool) can express is already at the Minecraft value. Blast resistance 0.6,
map color 11, sound group, friction, push reaction, gravity flag, loot
reference have no fields yet — Phase 0 schema territory
(`docs/blocks/PHASE0-FOUNDATION.md:45-55` already lists every one of them,
including `gravity` noting "today hardcoded sand/gravel").

### 2.2 Falling — cell-step model, same as sand, with gravel-specific wrongness

- `crates/zc-behavior/src/lib.rs:279` — `is_falling_block` hardcodes
  `SAND || GRAVEL` by id. No schema flag; red sand / concrete powder /
  suspicious gravel / anvil cannot become data rows.
- `crates/zc-behavior/src/falling.rs` `step_falling`: one cell per
  scheduled step, `FALLING_TICK_DELAY = 2` ticks (`lib.rs:64`) ⇒ constant
  10 blocks/s teleport, no entity, no acceleration (MC: accel 0.04
  b/tick², drag 0.98, terminal 39.2 b/s — sand.md §1.2).
- Support test `is_falling_support` (falling.rs): any `has_collision`
  non-fluid block supports. Consequences, both inverted vs MC:
  - Gravel **rests on bottom slabs and lanterns** — locked in by test
    `gravel_on_bottom_slab_and_lantern_rests_above_and_bounds_safe`
    (`crates/zc-behavior/tests/behavior_tests.rs:708`). MC: falling gravel
    landing there breaks into a gravel item.
  - Gravel falling onto a torch/wire/lever **overwrites and deletes it**
    (falling.rs comment: "overwriting air, fluid, or torch; no drops").
    MC: torch survives, gravel drops as item, never flint.
- Placed-on-non-solid asymmetry: ours falls on the next neighbor update
  scheduling path; there is no distinction between placement-triggered and
  update-triggered checks, and no item drop exists to break into
  (`ItemDrop` reserved/rejected, `crates/zc-entities/src/types.rs:34,44`).
- No suffocation damage anywhere.

### 2.3 Mining / drops — absent (in-flight system)

`crates/zc-sim/src/interaction.rs` is creative instant-break with repeat
cooldown; hardness/`ToolTag` are never read, nothing drops, no inventory.
So today gravel: instant break, no flint roll, no gravel item. This is
exactly the items/mining/drops system the main agent is building now;
gravel's requirement on it is §1.2's loot table (§4 step 3).

### 2.4 Terrain generation — present, differently shaped

`crates/zc-terrain/src/lib.rs`:

- Surface: ocean floor gravel patches (`patch > 0.18`, lib.rs:861),
  RockyHills slope/high gravel (`patch > 0.25`, lib.rs:876) and patchy
  gravel (`patch > 0.10`, lib.rs:881) — a rough analogue of MC's
  ocean-layer + gravelly-hills + stony-shore rules, driven by our biome
  set (no rivers/windswept/stony-shore biomes exist).
- Underground: 3D-noise gravel pockets in stone (`SALT_UG_GRAVEL`,
  lib.rs:63,373,597-601) — analogue of MC's ore-feature blobs, but
  noise-threshold shaped rather than 14-attempts/size-0–160 features, and
  with no Y distribution matching MC (all levels is at least correct).
- Anti-floating guards (lib.rs:481-490 surface, lib.rs:586 subsoil,
  lib.rs:597 underground): gravel above a carved cave cell is suppressed /
  the cave cell is backfilled, and a regression test asserts zero floating
  sand/gravel (`terrain_tests.rs:815`). MC actually *does* generate
  floating gravel that falls on first update; ours is safer-than-MC here.
  Keep or relax is an owner call (§6) — note the guard also deletes the
  classic "dig into a gravel pocket ceiling" hazard geometry underground
  only where caves intersect pockets.

### 2.5 Meshing / texture — done

Tile 6 (`crates/zc-meshing/src/tiles.rs:24`), all faces
(`tiles.rs:106`). Faithful `gravel.png` present and wired in both packs
(`faithful-32x/tiles/gravel.png` 32×32, `faithful-64x/tiles/gravel.png`
64×64, `pack.toml:23` in 32x; same mapping in 64x). No tint (pre-coloured,
correct — MC gravel is untinted). Suspicious gravel tiles exist in the
Faithful source (`suspicious_gravel_0..3.png`, both resolutions) but are
not in our packs — they arrive with the archaeology block, 4 tiles.

### 2.6 What is already at parity

Hardness/tool/opacity/emission/shape/state-count, redstone conduction and
piston pushability (via generic opaque-cube paths), mob-spawn surface,
texture assignment 32+64, presence in ocean/hills/underground generation,
falling at all (wrong model, right trigger direction: neighbor update →
scheduled fall, priority −10 ahead of redstone/fluids).

---

## 3. Gap table

| # | Property / behavior | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|---|
| G1 | Flint loot (10% / Fortune 1/7, 1/4, 100% / Silk Touch 0%) | probabilistic alternative drop | no drops at all; instant break | **High** — gravel's identity; gated on in-flight items/loot |
| G2 | Fall kinematics | falling entity, accel/drag/terminal 39.2 b/s | cell teleport, const 10 b/s, 2-tick delay | **High** — shared with sand, engine designed in sand.md |
| G3 | Landing on torch/wire/slab/lantern | breaks → gravel item, occupant survives, never flint | deletes torch; rests on slab/lantern (test-locked) | **High** — inverted behavior, item-destroying |
| G4 | Placed on non-solid | rests until block update | no placement/update distinction | Medium |
| G5 | Suffocation | 1 HP / 10 ticks, eyeline in cube | none | Medium — shared falling-engine piece |
| G6 | Mining times | 0.9 s hand → 0.1 s golden shovel (table §1.1) | instant | Medium — in-flight mining system |
| G7 | Blast resistance 0.6 | ray-marched falloff vs 0.6 | hardness<50 proxy, flat radius | Medium — Phase 0 field + blast model (shared) |
| G8 | Gravity as data | family property (~25 blocks) | hardcoded `SAND‖GRAVEL` id check | Medium — Phase 0 `gravity` flag |
| G9 | Support predicates | `replaceable` + `solid_top_surface` data | derived from `has_collision` | Medium — schema predicates (sand.md) |
| G10 | Suspicious gravel | 4 dusted states, brush loot, breaks-no-drop falling, piston-destroy | absent | Low now — archaeology system, own wave |
| G11 | Recipes | coarse dirt (2 dirt+2 gravel→4), concrete powder (4+4+dye→8) | no crafting | Low — crafting system, data rows when it lands |
| G12 | Generation shape | 14 blobs/chunk size 0–160 all Y; river disks; gravelly hills; stony shores | noise pockets + patch thresholds; no river/shore biomes | Low — distribution polish, biome-dependent |
| G13 | Metadata | map color 11, sound `gravel`, snare instrument, friction 0.6, push Normal, non-flammable | no fields (defaults accidentally right except map/sound/instrument absent) | Low — Phase 0 fields |
| G14 | Bamboo substrate, enderman holdable | tag-driven | no tags/plants/enderman | Low — tag system when plants/mobs need it |
| G15 | Renewable via piglin barter | 8–16 @ 40/469 | no piglins/barter | Low — Nether wave |

Nothing in G1–G15 is gravel-unique architecture. G2/G3/G5/G8/G9 are the
sand falling engine; G1/G6 are the in-flight items/mining/loot; G7/G13 are
Phase 0 schema; G10/G11/G14/G15 are future systems where gravel is a data
row. Gravel's only original contribution to the programme is G1's loot
shape (probabilistic alternative + Fortune table) — the loot engine must
be able to express it, and gravel is the test case that proves it.

---

## 4. Parity plan (dependency order)

Owner crate rules respected throughout: behavior/commands → registry+world
only; entities → registry/world/physics; additions get their own engine or
modify the single owner. State ids append-only; gravel stays id 5, tile 6.

1. **Phase 0 schema slice** (in flight, main agent) — `zc-registry`.
   Gravel row gains: `blast_resistance: 0.6`, `gravity: true`,
   `map_color: 11`, `sound_group: Gravel`, `friction: 0.6`,
   `push_reaction: Normal`, `flammability: (0,0)`, loot reference id for
   step 3. `is_falling_block` becomes a schema-flag read, deleting the
   hardcoded id pair in `zc-behavior/src/lib.rs:279`. No new state ids.
   *Tests:* registry row assertion (all values above); `is_falling_block`
   true for gravel via flag, false for stone/dirt.
2. **Support predicates** (with Phase 0 / falling engine) — `zc-registry`
   data (`replaceable`, `solid_top_surface` per sand.md), consumed by
   `zc-behavior`. Torch/wire/lever: replaceable, no solid top. Bottom
   slab/lantern: solid-ish top is *not* a full solid top surface for
   landing purposes (MC breaks there) — encode exactly the MC landing
   matrix from sand.md, gravel inherits it.
   *Tests:* predicate table for torch, wire, lever, bottom slab, top slab,
   lantern, stone, water, air.
3. **Flint loot table** (in-flight items/mining/drops) — loot definition
   owned by the new items/loot engine (registry+world deps only per
   stone.md recommendation); `zc-sim` mining resolves it on break.
   Table: alternatives [flint w=10, gravel w=90] base; Fortune I [1,6],
   II [1,3], III [1,0]; Silk Touch → gravel guaranteed. RNG: seeded
   deterministic stream owned by sim (replay-safe), *not* behavior.
   Mining times from §1.1 via hardness 0.6 + shovel speeds (shared mining
   model; gravel adds no special case).
   *Tests (exact):* seeded distribution over 100,000 rolls within
   tolerance of 10.0% / 14.2857% / 25% / 100%; Silk Touch 0/1000 flint;
   exactly one item per break in all branches; hand break rolls flint
   (tool type irrelevant); explosion branch uses generic survival chance,
   still exactly ≤1 item.
4. **Falling-block engine** (designed in sand.md §4/§5, reuse as-is) —
   entity in `zc-entities`, `SpawnFallingBlock` outcome from
   `zc-behavior`, landed/broke events back through composition root,
   item-drop entity prerequisite (in-flight items work). Gravel deltas:
   landing-break drops **gravel item, no flint roll** (loot bypass flag on
   the broke event); placement on non-solid does not self-trigger.
   *Tests (exact):* fall-time table matches sand.md (1-block ≈7 ticks,
   10-block ≈24); gravel onto torch → torch intact + 1 gravel item + 0
   flint over 1000 seeded trials; onto bottom slab/lantern → item, slab
   intact (replaces the inverted behavior test at behavior_tests.rs:708);
   placed on torch → rests; neighbor update → falls and breaks to item;
   column of 5 gravel, remove support → all 5 land stacked, count
   conserved; suffocation 1 HP/10 ticks with eyeline inside, stops on
   exit.
5. **Blast model** (shared, Phase 0 consumer) — `zc-behavior` TNT reads
   `blast_resistance` with ray falloff; gravel 0.6 behaves like dirt/sand
   class. *Test:* TNT at fixed distances destroys/preserves gravel per MC
   profile; gravel vs stone (6.0) vs obsidian (1200) ordering asserted.
6. **Recipes as data** (when crafting lands) — coarse dirt 2+2→4,
   concrete powder 4 sand+4 gravel+dye→8 (×16). No gravel code.
   *Tests:* recipe resolution counts exact.
7. **Suspicious gravel + archaeology** (own wave) — append 4 state ids
   (`zc:suspicious_gravel` dusted 0–3) at whatever the next free ids are
   then (append-only; do not reserve now), 4 Faithful tiles
   `suspicious_gravel_0..3` into both packs, landing policy
   `BreakNoDrop`, `push_reaction: Destroy`, brush interaction in items
   engine, structure loot via block-entity storage. Gravel conversion on
   brush completion targets existing id 5.
   *Tests:* mined → nothing (incl. Silk Touch); fall any height → nothing;
   piston push → destroyed, sticky pull → stays; brush 96 ticks → loot +
   block becomes gravel id 5.
8. **Generation polish** (deferrable, biome-gated) — `zc-terrain`: blob
   feature shape closer to 14 attempts/size 0–160 if/when feature
   placement replaces noise pockets; river-disk and stony-shore rules when
   those biomes exist. Decide floating-gravel guard (§6 Q2) before touching.
   *Tests:* deterministic seed snapshot counts within stated bands; zero
   floating gravel iff guard kept.

Steps 1–3 are the critical path and all three are already in flight under
the main agent; gravel adds data + tests to each, no new engine. Step 4 is
the sand engine. Gravel can be marked done (`--`) when 1–5 land; 6–8 are
system waves that revisit it as a data row.

---

## 5. Architecture blockers / redesign

### 5.1 Falling engine — reuse sand.md, no new design

The blocker is identical to sand's and already analyzed: cell-step falling
in `zc-behavior` cannot express entity kinematics, landing-break-to-item,
or per-family landing policy. Sand.md's design (entity in `zc-entities`,
behavior emits spawn outcomes, composition root translates, item-drop
prerequisite, landing-policy enum) covers gravel unchanged; gravel only
adds the `DropSelfNoLootRoll` landing outcome value if sand's enum doesn't
already distinguish it from generic drop-self (sand drops itself too, but
sand has no loot roll to bypass — the flag must exist before gravel lands,
or gravel will silently roll flint on torch landings, a visible MC
divergence players farm-test). Alternatives (cell-step stopgap,
behavior-owned entity) were analyzed and rejected in sand.md; not reopened.

### 5.2 Loot representation — gravel is the forcing case

Current code has no loot concept at all. The in-flight items/mining work
must pick a representation; gravel constrains it: weighted alternatives,
enchantment-conditioned weight tables (Fortune), Silk Touch override,
exactly-one-item invariant, explosion survival modifier, and a
deterministic seeded RNG. Recommendation: loot tables as data (generated
tables per Phase 0 direction), resolved by a small loot owner with
registry+world deps only (stone.md's `zc-loot` suggestion), called by sim
(mining), behavior (explosions, via outcome — behavior must not spawn
items directly), and entities (mob drops later). If the in-flight design
instead hardcodes per-block drop logic in sim, gravel is where that breaks
first (Fortune table + bypass flag) — flagging now so it lands as data.

### 5.3 RNG determinism

Flint rolls must come from a seeded stream recorded/derived consistently
with replay (same seed + same actions ⇒ same flint). Owner: sim (it owns
player action timing), seeded from world seed + a loot stream salt,
advanced only on loot resolution. Behavior/explosion loot rolls need the
same stream passed through the outcome path — decide once in the loot
design; gravel's 100k-roll distribution test doubles as the determinism
test (fixed seed ⇒ exact count asserted, not just tolerance).

### 5.4 No other blockers

State ids (gravel stays 5; suspicious appends later), atlas (tile 6 wired;
+4 suspicious tiles fits 64-capacity), meshing, lighting (opacity 15
already), save/replay (key palette), physics (full cube) — all checked,
none block gravel parity. Terrain anti-floating guard is a policy choice,
not an architecture limit.

---

## 6. Open questions for owner

1. **Loot RNG feel**: exact MC probabilities with seeded determinism
   (recommended, §5.3) — any objection to flint outcomes being
   replay-deterministic rather than truly random per session?
2. **Floating gravel in worldgen**: keep our zero-floating guard
   (safer, fewer cave-in surprises, diverges from MC) or relax to MC
   behavior (floating pockets that fall on first update — the classic
   gravel-ceiling hazard)? Affects sand identically; decide once.
3. **Suspicious gravel timing**: with archaeology wave (recommended) or
   pull the block forward as a falling-engine test case before brush/loot
   exist (it would be unobtainable decoration until then)?
4. **Generation fidelity**: is noise-pocket underground gravel acceptable
   long-term, or should the 14-attempts/blob feature model be scheduled
   with the structures/feature-placement wave?
5. **Done criteria**: mark gravel `--` after steps 1–5 (block parity),
   with recipes/suspicious/generation revisited in their system waves —
   or hold `--` until every row of §3 closes? (Same question applies to
   the whole basics wave; gravel is just where it bites first because of
   suspicious gravel.)
