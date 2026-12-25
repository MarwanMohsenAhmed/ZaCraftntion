# Block analysis: `stone` (`minecraft:stone` → `zc:stone`)

Status: **studied, awaiting owner approval** (no code changed by this report).
Date: 2026-12-25. Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   (+ `items.json`, `materials.json`), PrismarineJS/minecraft-data, game 26.1.
2. Minecraft Wiki, "Stone" — <https://minecraft.wiki/w/Stone> (behavior
   semantics, mining table, map color, sounds).
3. Our code: `crates/zc-registry/src/builtin.rs`, `zc-terrain`, `zc-behavior`
   (`fluid.rs`, `redstone.rs`, `tnt.rs`, `piston.rs`), `zc-sim`
   (`interaction.rs`), `zc-meshing/src/tiles.rs`, Faithful packs under
   `crates/zc-render/assets/packs/faithful-{32x,64x}/`,
   `docs/blocks/PHASE0-FOUNDATION.md`, `docs/blocks/basics-audit-table.md`.

Stone is the reference case for the whole program: it is the simplest
possible block (one state, full opaque cube, no block entity, no random
tick) and **every gap it has is a schema/system gap, not a stone gap**.
If stone cannot reach parity, no block can; conversely, the Phase 0
schema plus a mining/drops model closes stone completely with zero
stone-specific code.

---

## 1. Minecraft spec

### 1.1 Identity and states

| Property | Value | Source |
|---|---|---|
| Registry name | `minecraft:stone` | blocks.json `name` |
| Block id (26.1 dump) | 1 | blocks.json `id` |
| Block states | **1** (`minStateId = maxStateId = defaultState = 1`, `states: []`) | blocks.json |
| Item form | `minecraft:stone`, stack size 64 | blocks.json `stackSize` |
| Rarity | Common | Wiki infobox |
| Bounding/collision shape | full cube `1×1×1` (`boundingBox: "block"`) | blocks.json |
| Support requirement | none (floats, no gravity) | Wiki (implicit: ordinary solid) |
| Waterloggable | no | Wiki (not listed; full cube) |
| Random tick | no | — |

### 1.2 Numeric properties

| Property | Value | Source |
|---|---|---|
| Hardness | **1.5** | blocks.json, Wiki |
| Blast resistance | **6.0** | blocks.json `resistance`, Wiki |
| Luminous / emission | no / **0** | blocks.json `emitLight` |
| Transparent | no | blocks.json, Wiki |
| Light filtered (opacity) | **15** (fully opaque) | blocks.json `filterLight` |
| Flammable | no; does not catch fire from lava | Wiki infobox |
| Friction | 0.6 (default; not in dump, Wiki default) | Wiki (general) |
| Push reaction | normal (piston pushes/pulls it; counts toward the 12-block push limit; not sticky) | Wiki (piston mechanics) |
| Map color | **11 `STONE`**, base RGB (112, 112, 112) | Wiki infobox |
| Note-block instrument | bass drum (block below note block) | Wiki infobox |
| Sound group | `stone`: `block.stone.break/place/step/hit/fall`, volume 1.0, pitch 0.8, attenuation 16 | Wiki sounds table |
| Suffocation | yes — full opaque cube; an entity whose head is inside takes suffocation damage (1 HP / 0.5 s in Java) | Wiki (general suffocation rule for opaque full cubes) |
| Redstone conduction | **solid conductor**: can be strongly powered (by a repeater/comparator/torch pointing into it, lever/button on it) and weakly powered (by adjacent wire); a strongly powered stone powers adjacent wire/components at 15, weakly powered stone activates adjacent components but does **not** power wire | Wiki (redstone mechanics: "solid block" / opaque conductor) |
| Comparator output | none (no block entity) | — |
| Beacon base | no | Wiki |
| Enderman pickup | no (not in the pickup list; cobblestone is not either) | Wiki (general) |

### 1.3 Mining and drops (exact)

- Tool class: **pickaxe** (`material: "mineable/pickaxe"`). A pickaxe of
  **any tier, wooden or better, is required for a drop**; mined by hand or
  with any non-pickaxe it breaks eventually and **drops nothing**
  (Wiki "Breaking"; blocks.json `harvestTools` lists exactly the seven
  pickaxes: wooden 914, copper 919, stone 924, golden 929, iron 934,
  diamond 939, netherite 944 — item ids from `items.json`).
- Drop with a pickaxe: **1× cobblestone** (blocks.json `drops: [35]`,
  item 35 = `cobblestone`). Note the asymmetry: cobblestone mined with a
  pickaxe also drops cobblestone (`drops: [35]`), so stone → cobble is
  one-way without smelting.
- **Silk Touch** pickaxe: drops **1× stone itself** (Wiki). Fortune does
  nothing (single guaranteed drop, no count randomisation).
- Explosion drop: in Java, blocks destroyed by an explosion drop their
  loot with probability `1 / explosion power` unless the explosion is from
  TNT with the modern "TNT always drops" rule (Java ≥1.15: TNT-destroyed
  blocks always drop). Stone's loot in that path is cobblestone.
- Breaking times (Java, on ground, not underwater/flying; formula
  `ticks = ceil(hardness × 30 / tool_speed)` with correct tool,
  `hardness × 100 / speed` without; tool speeds from `materials.json`
  `mineable/pickaxe`):

  | Tool | Speed | Ticks | Seconds |
  |---|---|---|---|
  | Hand / wrong tool | 1 | 150 | 7.50 |
  | Wooden pickaxe | 2 | 23 | 1.15 |
  | Stone pickaxe | 4 | 12 | 0.60 |
  | Copper pickaxe | 5 | 9 | 0.45 |
  | Iron pickaxe | 6 | 8 | 0.40 |
  | Golden pickaxe | 12 | 4 | 0.20 |
  | Diamond pickaxe | 8 | 6 | 0.30 |
  | Netherite pickaxe | 9 | 5 | 0.25 |

  Hand/wooden/stone rows are the Wiki's published table; the rest are the
  same formula with the dump's speeds (Wiki table continues identically).
  Efficiency/Haste scale speed further; creative mode breaks instantly.

### 1.4 Obtaining / production

- **Natural generation**: the majority solid of the Overworld above Y=0,
  under 1–5 layers of surface material (grass/dirt/gravel/clay/coarse
  dirt/podzol/mycelium/sand/sandstone/red sand/red sandstone/terracotta
  by biome); exposed on mountain surfaces. Below Y≈0 deepslate takes over
  (separate block, axis states, hardness 3.0, drops cobbled deepslate).
  Ores, granite/diorite/andesite/tuff/dirt/gravel pockets replace stone
  during generation. (Wiki "Natural generation"; variant values from
  blocks.json: granite/diorite/andesite hardness 1.5 / resistance 6,
  each drops itself — they are siblings, not stone states.)
- **Smelting**: cobblestone → stone (furnace/blast furnace input is
  cobblestone; 0.1 XP). Stone → **smooth stone** by smelting again
  (smooth stone: hardness 2.0, resistance 6, drops itself, id 624).
- **Fluid interaction**: **lava flowing down onto water (source or
  flowing) creates stone** in the water's cell (Wiki: "Stone can also be
  made by lava flowing on top of water blocks (both flowing and
  source)"). The neighbouring rules for context: water flowing into a
  lava **source** → obsidian; water into **flowing** lava → cobblestone;
  flowing lava horizontally into water → cobblestone. This is the
  cobblestone/stone generator distinction players build farms around.
- **Crafting/stonecutting outputs** (stone as ingredient; each product is
  its own block, family note only): stone bricks (4 stone → 4), stone
  slab (3 → 6; stonecutter 1 → 2), stone stairs (6 → 4; cutter 1 → 1),
  stone button (1 → 1), stone pressure plate (2 → 1), plus stonecutter
  variants (chiseled/mossy/cracked stone bricks are separate blocks).
  Stone is also a brewing-stand / furnace / lever / repeater / piston /
  dispenser / dropper ingredient (cobblestone in most of those recipes —
  exact recipe parity belongs to the items/recipes program, not here).
- **Infested stone** (`infested_stone`, id 332): looks identical to
  stone, hardness/resistance **0.75**, drops **nothing**, spawns a
  silverfish when mined (unless Silk Touch, which drops the infested
  block). Separate block; only matters because its texture is stone's
  and terrain/strongholds place it — listed so the family plan reserves
  it, no stone-code impact.

### 1.5 Interactions summary

| System | Stone behavior |
|---|---|
| Fluids | lava↓ onto water → stone (above); stone itself is not waterloggable, fluids flow around/over it |
| Fire/lava | not flammable, does not ignite from adjacent lava |
| Pistons | pushed/pulled normally, counts in the 12 limit, not sticky, does not break |
| Explosions | resistance 6: a point-blank TNT (power 4) destroys stone within roughly a 2–3 block radius with the standard ray-marched falloff; creeper (power 3) similar smaller; stone is **not** blast-proof (contrast obsidian 1200) |
| Redstone | opaque solid conductor, strong/weak powering as §1.2; wire/torch/lever/button/repeater can sit on/against it |
| Entities | full collision; suffocates; mobs path over it; endermen don't pick it up; silverfish hide only in infested variant |
| Light | blocks sky+block light completely (opacity 15), emits 0 |
| Falling | no gravity |
| Silk Touch / Fortune | silk → itself; fortune no effect |

---

## 2. ZaCraftntion today

### 2.1 What already matches

- **Registry**: `zc:stone`, state id **1** (append-only, never to change),
  defined via `opaque_cube("zc:stone", 1.5, ToolTag::Pickaxe)` in
  `crates/zc-registry/src/builtin.rs:362` → opacity 15, emission 0,
  face occlusion ALL, `RenderLayer::Opaque`, `BlockShape::FullCube`,
  `has_collision: true`, hardness **1.5**, tool **Pickaxe**. Every field
  the current `BlockDef` can express is already at the Minecraft value.
  The basics audit records stone as an exact match
  (`docs/blocks/basics-audit-table.md`: `1.5/1.5, resistance 6,
  pickaxe, 15/15, 0/0, 1 state — match`).
- **States**: 1 state, like Minecraft. No allocation needed, ever.
- **Meshing**: tile id 1 (`crates/zc-meshing/src/tiles.rs:14,98`), same
  tile on all six faces, full-cube culling/AO/smooth-light path.
- **Textures**: Faithful `stone.png` assigned in both bundled packs
  (`faithful-32x/tiles/stone.png`, `faithful-64x/tiles/stone.png`),
  loaded at native resolution, no tint (pre-coloured), all faces.
  This is the final texture assignment; nothing to redo.
- **Terrain**: stone is the underground majority fill and the ore host
  (`zc-terrain/src/lib.rs` surface/subsoil defaults to `builtin::STONE`,
  `features.rs:341,426` ores replace subterranean stone only) — the
  Minecraft role, though our biome/depth distribution is our own
  (deepslate transition below Y=0 does not exist yet; stone continues to
  bedrock — a terrain/deepslate gap, not a stone-definition gap).
- **Fluid interaction**: `zc-behavior/src/fluid.rs:286-313`
  `interaction_result` implements the exact Minecraft table, including
  **lava flowing down onto any water → `STONE`**, water→lava source
  obsidian, water→flowing lava cobblestone, flowing lava horizontally
  into water cobblestone. Verified against §1.4: **correct as-is**.
  (One documented deviation lives next door: source lava horizontally
  into water → obsidian in ours; Minecraft makes cobblestone there
  because only downward lava makes stone and only water-into-source
  makes obsidian. That is a lava/cobblestone-report item, flagged here
  because it touches the same table.)
- **Redstone conduction**: generic opaque-solid conduction exists —
  `zc-behavior/src/redstone.rs:95,118` `is_strongly_powered_solid` /
  `is_weakly_powered_solid`, weak powering of lamps/torch-inhibit
  without chaining. Stone participates correctly as an ordinary opaque
  cube; no stone-specific code, as in Minecraft.
- **Pistons**: stone is pushable/pullable via the generic rule
  (hardness in `[0,50)` in `zc-behavior/src/piston.rs:65-98`), 12-block
  limit and sticky behaviour are engine-level. Result matches Minecraft
  for stone, though the predicate is the hardness proxy (see §5).

### 2.2 What differs or is missing

- **Mining is creative-instant for everything.** `zc-sim/src/interaction.rs`
  `try_break` breaks any breakable block in one click (repeat cooldown
  only); hardness and `ToolTag` are never read by mining. There is no
  survival mining time, no tool in hand model, no "wrong tool = slow +
  no drop", no crack overlay stages.
- **No drops at all.** Breaking stone yields nothing; there is no loot
  table, no cobblestone drop, no Silk Touch concept, and
  `EntityKind::ItemDrop` is reserved but rejected by spawn helpers
  (`zc-entities/src/types.rs:34,44`, `store.rs:128`). No inventory
  consumption/collection loop exists to receive a drop either (hotbar
  placement is creative-infinite).
- **Blast resistance does not exist.** `BlockDef` has no
  `blast_resistance`; TNT destroys by the hardness proxy
  (`zc-behavior/src/tnt.rs:89-99`: hardness in `[0,50)` destroyed,
  radius 4, no per-block falloff). Stone happens to be destroyed by
  point-blank TNT in both games, but for the wrong reason and with the
  wrong radius profile: ours destroys stone uniformly out to radius 4,
  Minecraft's resistance-6 falloff spares stone beyond ~2–3 blocks and
  behind shielding blocks. The proxy also misclassifies neighbours
  (e.g. it cannot express obsidian 50/1200 vs stone 1.5/6 — the exact
  pair the audit flagged).
- **No smelting/crafting/stonecutting**: cobblestone→stone and
  stone→smooth stone do not exist; smooth stone, stone bricks, slab,
  stairs, button, pressure plate blocks do not exist yet (family wave).
- **No suffocation damage**, no map color, no sound group, no
  note-block instrument, no friction field (stone is the 0.6 default, so
  physics is accidentally correct), no flammability field (stone is
  non-flammable and there is no fire system, accidentally correct),
  no push-reaction field (stone is Normal, accidentally correct).
- **Infested stone** does not exist (no silverfish either).
- **Explosion drops**: none (no drops system, above).

---

## 3. Gap table

Severity: **blocker** = parity impossible until fixed · **major** =
player-visible wrong behavior · **minor** = data/feel detail ·
**none** = already at parity.

| Property / behavior | Minecraft | Ours today | Severity |
|---|---|---|---|
| States | 1 | 1 (id 1) | none |
| Hardness | 1.5 | 1.5 | none |
| Opacity / emission | 15 / 0 | 15 / 0 | none |
| Shape / collision | full cube | full cube | none |
| Tool class | pickaxe | `ToolTag::Pickaxe` (unused by mining) | minor (data present, unconsumed) |
| Texture | Faithful 32/64 `stone.png` all faces | assigned, native res | none |
| Terrain role | underground majority, ore host | same role | none (distribution is terrain's own spec) |
| Lava↓ + water → stone | yes | yes, exact table | none |
| Redstone conduction | opaque solid, strong/weak | generic opaque conduction | none |
| Piston push/pull | normal, counts to 12 | generic rule, same result | none (wrong predicate, right answer) |
| Blast resistance | 6.0, ray falloff | absent; hardness<50 proxy, flat radius 4 | **major** |
| Mining time | 7.5 s hand … 0.20 s gold pick (table §1.3) | instant (creative) | **blocker** (no survival mining model) |
| Pickaxe required for drop | yes, any tier | no drops exist | **blocker** (no drops/inventory model) |
| Drop | 1× cobblestone; Silk Touch → stone | nothing | **blocker** |
| Explosion drops | cobblestone (TNT always drops, JE) | nothing | major (rides on drops) |
| Smelting cobble→stone→smooth | yes | no furnace/recipes | major (system, family wave) |
| Stone family blocks | smooth/bricks/slab/stairs/button/plate/infested | absent | major (family wave, separate blocks) |
| Suffocation | 1 HP/0.5 s head-in-block | none | minor (entity-system gap) |
| Map color | 11 STONE (112,112,112) | no field | minor (no maps yet) |
| Sound group | `stone`, pitch 0.8 | no audio system/field | minor |
| Note-block instrument | bass drum | no note block/field | minor |
| Friction / flammability / push reaction | 0.6 / no / normal | no fields; defaults accidentally right | minor (schema completeness) |
| Deepslate below Y≈0 | stone yields to deepslate | stone to bedrock | minor (terrain + deepslate block) |

---

## 4. Parity plan (dependency order)

Stone needs **no stone-specific behavior code**. Every step is Phase 0
schema or a shared system, owned by exactly one crate, per the program
rules (behavior/commands → registry+world only; additions get their own
engine or modify the single owner).

1. **Phase 0 `BlockDef` extension** — owner `zc-registry`.
   Add the fields already designed in `PHASE0-FOUNDATION.md`, with stone's
   row: `blast_resistance: 6.0`, `tool_tier: Wood` (minimum tier for
   drop; any pickaxe qualifies), `requires_correct_tool: true`,
   `drops: <loot ref: cobblestone ×1, silk-touch override stone ×1>`,
   `flammability: (0,0)`, `friction: 0.6`, `push_reaction: Normal`,
   `sound_group: Stone`, `map_color: 11`, `random_tick: false`,
   `gravity: false`, `support: None`, `family: Cube`,
   `state_props: []`. Generated table with source+version header;
   stone's existing state id 1 unchanged (append-only rule trivially
   satisfied — no new states).
2. **Blast model** — owner `zc-behavior` (`tnt.rs`).
   Replace the hardness proxy with resistance-based ray-marched falloff
   (Minecraft: rays from explosion centre, intensity reduced by
   `(resistance/5 + 0.3) × step` per block). Stone (6.0) then survives
   at the correct distance and behind shielding; obsidian (1200)
   becomes truly immune in the same change. Piston pushability switches
   from the hardness proxy to `push_reaction` in the same pass
   (`piston.rs`).
3. **Survival mining model** — owner `zc-sim` (interaction), consuming
   registry data only. Held-tool concept (tool class + tier + speed from
   the item side), break progress `speed / (hardness × 30)` per tick
   with correct tool, `speed / (hardness × 100)` without; crack stages
   0–9 for the renderer; creative mode keeps instant break. Stone
   acceptance numbers are the §1.3 table (hand 150 ticks, wooden 23,
   stone 12, copper 9, iron 8, gold 4, diamond 6, netherite 5).
4. **Drops + item entities + pickup** — owners: loot resolution in
   `zc-behavior` or a new `zc-loot` (registry+world deps only; decide in
   Phase 0 — recommendation §5), item entity in `zc-entities`
   (un-reserve `ItemDrop`: gravity, merge, despawn 5 min, pickup radius),
   inventory/hotbar counts in `zc-sim`/`zc-ui`. Stone acceptance:
   pickaxe → 1 cobblestone item; hand/wrong tool → nothing; Silk Touch
   flag on tool → 1 stone; explosion → cobblestone per TNT-always-drops.
5. **Family wave** (separate block reports, listed for dependency
   completeness): smooth stone + smelting (furnace system), stone
   bricks/slab/stairs/button/pressure plate (shape families in
   `zc-meshing` + placement in `zc-sim`), infested stone + silverfish
   (`zc-entities`), granite/diorite/andesite/tuff/deepslate terrain
   pockets (`zc-terrain`). Faithful textures for all of these exist in
   the upstream packs and are assigned when each block lands, 32+64,
   same as stone's already-assigned `stone.png`.
6. **Minor fields consumed when their systems land**: `map_color` →
   maps, `sound_group` → `zc-audio`, instrument → note block,
   suffocation → `zc-entities`/`zc-sim` head-in-opaque check
   (1 HP / 10 ticks). No stone work in any of them beyond the data row.

### Tests to add (exact assertions)

- Registry: `stone` def equals the §1.2 row (hardness 1.5, blast 6.0,
  opacity 15, emission 0, tier Wood, requires tool, map color 11);
  state count for `zc:stone` == 1; id == 1 (append-only guard).
- Mining (`zc-sim`): ticks-to-break stone == {hand 150, wood 23,
  stone 12, copper 9, iron 8, gold 4, diamond 6, netherite 5};
  creative == 1 tick (instant).
- Drops: pickaxe break → exactly one cobblestone item entity at block
  centre; hand break → zero item entities; silk-touch pickaxe → one
  stone; TNT at distance 1 → cobblestone drop present.
- Blast (`zc-behavior`): TNT centred 1 block from stone destroys it;
  stone at distance 4 on an open ray survives; stone fully shielded by
  obsidian survives a point-blank TNT; obsidian itself never destroyed.
- Fluid (already covered, keep as regression): lava source flowing down
  onto water source and onto flowing water both yield `zc:stone`;
  horizontal flowing lava into water yields cobblestone, not stone.
- Redstone (regression): lever on stone strongly powers it; wire
  adjacent to strongly powered stone reads 15; weakly powered stone
  lights an adjacent lamp but does not power adjacent wire.
- Piston (regression): stone pushes/pulls, 13th stone in a line blocks
  the push (12 limit).

---

## 5. Architecture blockers and redesign proposal

Stone itself fits the current architecture perfectly — one state, opaque
cube, generic conduction/piston/fluid paths already correct. The
blockers are the three shared systems stone exposes:

1. **No mining/drops/inventory model (blocker).** `zc-sim` interaction
   is creative-instant; `ToolTag` is dead data; `ItemDrop` is a reserved
   enum variant that spawn helpers reject; the hotbar has no counts.
   *Alternatives:* (a) bolt drops onto `zc-sim` break handling and spawn
   item entities from the viewer — fast, but the viewer is the interim
   composition root and every future breaker (explosions, pistons,
   commands, falling blocks) would duplicate loot logic; (b) a small
   `zc-loot` crate (deps: registry+world only, like behavior) owning
   loot tables and drop resolution, called by sim/behavior/commands,
   emitting item-spawn intents that the composition root hands to
   `zc-entities`. **Recommendation: (b)** — it matches the
   one-owner-per-system law, keeps behavior's dependency rule intact,
   and stone's table (cobble / silk-self / explosion rule) is the
   simplest possible first loot table to validate it against.
   *Cost:* one new crate + ItemDrop implementation + inventory counts;
   this is the survival-loop milestone, shared by all 1,286 blocks.
2. **Hardness-as-blast/push proxy (major).** `tnt.rs` and `piston.rs`
   both predicate on `hardness ∈ [0,50)`. It gives the right answer for
   stone and the wrong answer for the stone/obsidian pair that defines
   blast design, and it cannot express destroy-on-push blocks (torch,
   wire) vs block-push blocks (obsidian, bedrock) distinctly from
   hardness. *Fix is data, not redesign:* Phase 0 `blast_resistance` +
   `push_reaction` fields and the ray-marched explosion in
   `zc-behavior`. No crate-boundary change. *Cost:* small, one behavior
   pass + table regeneration.
3. **`BlockDef` is hand-written rows, not generated data (scaling
   blocker, not stone blocker).** 124 hand rows work; 35,723 states do
   not. Phase 0 already designs the generated-table + validator route
   (`PHASE0-FOUNDATION.md`); stone's row above is written to drop into
   that table unchanged. The `&'static str` key also blocks runtime
   datapack/import placeholder blocks (known, recorded in the audit) —
   irrelevant to stone, relevant to the Anvil-import lock.

No other redesign is needed for stone. In particular: no new state ids,
no meshing change, no texture change, no terrain change, no fluid or
redstone change.

---

## 6. Open questions for the owner

1. **Survival scope order**: stone parity is gated on the
   mining/drops/inventory milestone (§5.1). Do we build that milestone
   now (it unblocks every block's drops/mining rows), or keep
   creative-only and mark mining/drop rows "deferred-survival" in each
   block report until the survival loop is scheduled?
2. **Explosion drop rule**: Java modern (TNT always drops loot) vs
   classic probability `1/power`? Recommendation: Java modern, it is
   what current players expect and simpler to test deterministically.
3. **Copper pickaxe**: 26.1 data includes copper tools (speed 5,
   between stone and iron). Include copper in the tool-tier ladder from
   the start, or skip until the items wave? (Data row above already
   carries it; excluding it later is a table edit, not code.)
4. **Deepslate transition**: when deepslate lands, should terrain switch
   stone→deepslate below Y≈0 like Minecraft (changes existing world
   generation/seeds), or keep our stone-to-bedrock column? Terrain
   decision, flagged here because it changes where stone generates.

---

## Estimate

- Stone-specific work: **zero code, one data row** (already correct in
  every field that exists; Phase 0 adds the rest).
- Shared work it depends on: Phase 0 schema (designed, not built) +
  blast model (small) + mining/drops/inventory milestone (the real
  cost, one survival-loop stage). Once those land, stone is at parity
  with no further touches, and every other opaque-cube block inherits
  the same path.
