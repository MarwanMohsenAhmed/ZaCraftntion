# Block analysis: `air` (`minecraft:air` → `zc:air`)

Status: **studied, awaiting owner approval** (no code changed by this report).
Date: 2026-12-25. Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   (PrismarineJS/minecraft-data, game 26.1) — rows for `air`, `cave_air`,
   `void_air` quoted below.
2. Minecraft Wiki, "Air" — <https://minecraft.wiki/w/Air> (semantics of the
   three variants, replaceable behaviour). Numbers not in the dump and not
   certain from the Wiki are **flagged as uncertain** inline rather than
   invented.
3. Our code: `crates/zc-registry/src/lib.rs` + `builtin.rs`, `zc-world`
   (`section.rs`, `world.rs`, `column.rs`), `zc-physics/src/shapes.rs`,
   `zc-meshing/src/mesher.rs`, `zc-lighting/src/engine.rs`, `zc-behavior`
   (`fluid.rs`, `piston.rs`, `tnt.rs`, `redstone.rs`, `falling.rs`),
   `zc-sim/src/interaction.rs`, `zc-commands/src/exec.rs`, `zc-items`,
   `zc-save`, `zc-terrain/src/features.rs`, `zc-ui/src/state.rs`.

Air is the inverse of stone: stone's gaps were all missing shared systems;
air's behaviour is already essentially at parity everywhere it is consumed,
because "empty cell" is the assumption the whole engine was built on. The
real subject of this report is the **air family**: Minecraft has three air
blocks, we have one, and the predicate `BlockStateId::is_air()` meaning
"id == 0" is hardcoded at ~30 call sites across ten crates. Adding
`cave_air`/`void_air` naively (two registry rows) would silently break
fluids, pistons, placement, commands, and section storage, because every
one of those sites tests identity, not air-ness. That predicate is the
architecture item; everything else is a one-row data fix.

---

## 1. Minecraft spec

### 1.1 Identity and states — three blocks, one behaviour

Since the 1.13 flattening there are three air blocks. All three are
behaviourally identical; they differ only in **provenance** (where world
generation puts them) and therefore in identity-sensitive operations
(`/fill ... replace`, structure placement, debug readout).

| Property | `minecraft:air` | `minecraft:cave_air` | `minecraft:void_air` |
|---|---|---|---|
| Block id (26.1 dump) | 0 | 795 | 794 |
| Block states | **1** (`minStateId = maxStateId = defaultState = 0`, `states: []`) | **1** (state 15293) | **1** (state 15292) |
| Hardness (dump) | 0.0 | 0.0 | 0.0 |
| Blast resistance (dump `resistance`) | 0.0 | 0.0 | 0.0 |
| `diggable` (dump) | false | false | false |
| `transparent` (dump) | true | true | true |
| `emitLight` / `filterLight` | 0 / 0 | 0 / 0 | 0 / 0 |
| `boundingBox` (dump) | `"empty"` | `"empty"` | `"empty"` |
| `drops` (dump) | `[]` | `[]` | `[]` |
| `material` (dump) | `"default"` | `"default"` | `"default"` |

- **Where each is generated** (Wiki): plain `air` is the default empty
  cell above ground / in player-modified space; `cave_air` is placed by
  cave carvers underground; `void_air` is placed outside the buildable
  height range and by some structure/worldgen paths as an explicit
  "nothing here, do not treat as cave" marker. *Uncertain detail:* the
  exact list of `void_air` producers (structure templates vs. chunk
  generation padding vs. out-of-height queries) should be re-checked on
  the Wiki before terrain work depends on it; the cave/surface split is
  the well-established part. In-game the distinction is visible only via
  the F3 debug screen's targeted-block readout and identity-matching
  commands.
- **Family predicate**: game code tests air-ness as a family property
  (all three), never as identity with `minecraft:air` alone — e.g.
  placement replacement, fluid flow, piston space, and suffocation all
  treat the three identically. *Uncertain mechanism:* whether current
  Java implements this as a block tag (`#minecraft:air`) or a hardcoded
  three-way check in `BlockStateBase.isAir()`; either way the semantics
  are "any of the three".
- **Item form**: there is no obtainable air item. `minecraft:air` exists
  in the item registry only as the empty-stack sentinel (dump
  `stackSize: 64` is the generic default, not a real stack); it does not
  appear in the creative inventory, pick-block on air yields nothing, and
  no loot table drops it. *Uncertain:* exact `/give @s minecraft:air`
  feedback text/behaviour (error vs. silently empty hand) — verify if
  commands parity ever needs it. `cave_air`/`void_air` likewise have no
  usable item form.

### 1.2 Numeric / physical properties (all three variants)

| Property | Value | Source |
|---|---|---|
| Collision shape | **empty** — no collision, entities fall/pass through | dump `boundingBox: "empty"`, Wiki |
| Outline/targeting shape | **empty** — cannot be targeted by the crosshair, cannot be mined, no crack overlay | Wiki |
| Hardness / diggable | 0.0 / not diggable (untargetable, so mining time is moot; not bedrock-style −1) | dump |
| Blast resistance | **0.0** — explosion rays pass with only the base per-step attenuation; the cell is already empty so nothing is destroyed or dropped | dump |
| Light emission / opacity | **0 / 0** — fully light-transparent; sky light 15 propagates straight down through air unattenuated, sideways/downward block light attenuates by the usual −1 per step into air | dump, Wiki (light) |
| Replaceable | **yes** — placing a block into an air cell replaces it; air is the canonical member of the replaceable set (with water, lava, tall grass, etc.) | Wiki |
| Suffocation / breathing | no suffocation; head in air = breathing, drowning air refills | Wiki (general) |
| Support | provides **no support**: torches, wire, saplings, falling blocks etc. above/beside air pop off or fall | Wiki (general) |
| Spawn surface | air itself is not a spawn surface; mobs spawn *in* air cells standing on a valid block below, subject to light rules | Wiki (general) |
| Redstone | non-conductor: does not carry, strongly/weakly power, or block signal; components needing support cannot attach to air | Wiki (redstone mechanics) |
| Piston | free space: not counted toward the 12-block push limit, never pushed/pulled; retracted piston head cell and pulled-from cell become air | Wiki (piston mechanics) |
| Push reaction (data) | default/normal in the block properties — pistons special-case air as empty space rather than reading a `destroy`/`block` reaction | Wiki / game data (*mechanism inferred; observable behaviour is "free space" above*) |
| Flammability | not flammable; fire *occupies* an air cell and spreads into adjacent air next to flammable blocks; lava ignites flammables with air above | Wiki (fire mechanics) |
| Fluids | water/lava flow into air cells (down first, then sideways with level decay); a fluid cell that drains becomes air | Wiki (fluid mechanics) |
| Gravity / random tick | none / no | — |
| Waterloggable | no (air is what waterlogging replaces, conceptually) | Wiki |
| Friction | n/a (no collision, never stood on) | — |
| Map color | none (transparent on maps) | Wiki infobox (*no map color listed*) |
| Sound group | none (no break/place/step sounds) | Wiki (*no sounds listed*) |
| Note-block instrument | default harp when the block below a note block is air (*uncertain — instrument is determined by the block below; air falls through to the default*) | Wiki (note block) |
| Beacon base / comparator / enderman pickup | no / none / no | Wiki (general) |

### 1.3 Placement, breaking, and production

- **Breaking any block produces air** (the canonical `minecraft:air`,
  even underground where generation had placed `cave_air` — player edits
  normalize provenance). Explosions, piston destruction of
  destroy-reaction blocks, support-loss pop-off, and fluid drainage all
  likewise leave plain `air`. *Uncertain:* whether every one of those
  paths writes plain `air` vs. preserving a variant; player mining
  writing plain `air` is the established case.
- **Placement into air**: right-clicking a solid face places into the
  adjacent air cell; right-clicking a *replaceable* block (tall grass,
  water surface cases, etc.) replaces that cell itself. Air itself is
  never the click target (empty outline), so "place against air" does
  not exist without a supporting face within reach.
- **Commands**: `/setblock` and `/fill` accept all three variants by
  name; `keep` mode places only into air-family cells (*uncertain:*
  whether `keep` treats `cave_air`/`void_air` as "air" for this test —
  it should, under the family predicate); `destroy` mode drops loot of
  the replaced non-air block; `/fill ... replace minecraft:air` matches
  only plain air, not the variants (identity matching).
- **World bounds**: Overworld build range is Y −64..319 (384 tall).
  Outside it, block queries return `void_air`; entities falling below
  the world take void damage (4 HP per 0.5 s in Java) starting some
  distance below minimum Y (*uncertain exact threshold — commonly cited
  as 64 blocks below min build height*) and cannot be placed/built
  there. Unloaded chunks read as air-family for most queries but are not
  editable.
- **Natural generation**: caves are carved to `cave_air`, surface and
  sky are `air`, which is also why "is this cell cave air" is usable by
  other worldgen features as an underground marker.

### 1.4 Interactions summary

| System | Air behaviour |
|---|---|
| Fluids | flows into air; draining leaves air; air below a fluid source lets it fall |
| Fire | fire block occupies air; spread needs air adjacent to flammable; air itself never burns |
| Pistons | free space, not counted in 12; extension into air always succeeds (subject to the pushed line) |
| Explosions | resistance 0, rays pass, nothing to destroy/drop |
| Redstone | non-conductor, no support, signal does not pass through air except component-to-component adjacency rules |
| Entities | no collision (gravity + air drag 0.98/tick apply — entity physics, not a block property); breathing; spawning happens in air above valid surfaces |
| Light | opacity 0, emission 0, sky-15 column preserved downward |
| Falling blocks | fall through air until support; landing cell must be replaceable/air-family or the block breaks into an item |

---

## 2. ZaCraftntion today

### 2.1 What already matches

- **Identity**: `zc:air` is state id **0**, pre-registered by
  `RegistryBuilder::with_capacity` before any builtin row
  (`crates/zc-registry/src/lib.rs:457-480`), `builtin::AIR ==
  BlockStateId::AIR` (`builtin.rs:14`), append-only and never to change.
  `BlockStateId::default()` is air. One state, like Minecraft.
- **Core row**: opacity **0**, emission **0**, `face_occlusion: NONE`,
  `BlockShape::Empty`, `has_collision: false`, `ToolTag::None`
  (`lib.rs:465-475`). Tests assert not breakable / not full cube / not
  motion-blocking / not light-blocking (`lib.rs:681-685`).
- **World storage**: air is the zero value everywhere — a section with
  no heap storage reads as all-air, first non-air write allocates
  `Box<[u16;4096]>`, removing the last non-air block collapses storage
  back to `None` (`zc-world/src/section.rs:124-168`); `non_air_count`
  drives `is_empty`. Heightmaps use def predicates
  (`is_motion_blocking` = collision-or-fluid, `is_light_blocking` =
  opacity/occlusion, `lib.rs:325-336`), so air counts in neither —
  Minecraft `MOTION_BLOCKING`/`WORLD_SURFACE` semantics for air.
- **Out-of-range reads**: `World::get_block` returns `AIR` outside
  Y −64..191 or in unloaded chunks, never panics; `set_block` errors
  instead (`zc-world/src/world.rs:167-200`). Reads-as-air matches
  Minecraft's query behaviour (variant identity aside, §2.2).
- **Physics/targeting**: `collision_shape` → `None` for
  `has_collision == false` / `BlockShape::Empty`; `is_targetable` →
  false for `Empty` shape, so raycasts pass through air and it can
  never be mined or clicked (`zc-physics/src/shapes.rs:44-54,85-90`).
  Above `MAX_Y` in a loaded chunk is open (no collision) —
  `shapes.rs:71-73`.
- **Meshing**: air cells are skipped (`mesher.rs:669`), air neighbours
  never occlude (`mesher.rs:763`) and are never AO occluders
  (`mesher.rs:353`). Note the skip is doubly guarded: any non-fluid
  `BlockShape::Empty` cell is also skipped (`mesher.rs:689`), so a
  future air variant would mesh correctly even before predicate
  migration.
- **Lighting**: opacity 0 from the def; emission scan skips air cells
  (`zc-lighting/src/engine.rs:542,881` — an optimization, emission is 0
  anyway); above-world sky seeding uses `BlockLightProps::OPEN_AIR`
  (`engine.rs:486`). Sky-15 straight down through air holds.
- **Behavior**: fluids flow into air and drain back to air
  (`zc-behavior/src/fluid.rs:27,181,216,272`); piston treats air as
  free space and writes air on retract/pull
  (`piston.rs:74,297,304`); TNT skips air cells (`tnt.rs:94,214`) and
  destroyed blocks become air (`tnt.rs:229`); redstone treats air as
  non-conductor and support-loss pops wire to air
  (`redstone.rs:48,70,279-281`); falling dispatch falls into air
  (`falling.rs:36,69`). All match §1.4 observable behaviour.
- **Interaction**: breaking writes `AIR` (`zc-sim/src/interaction.rs:40`);
  placing into air (or fluid) cells is allowed
  (`interaction.rs:126-132`); placing air itself is refused as
  `InvalidHotbarState` (`interaction.rs:111`) — the empty-hand case,
  since the viewer mirrors empty/tool hotbar slots to `AIR`. Survival
  mining can never target air (raycast + `is_targetable`).
- **Items**: no air item exists in `zc-items` (correct — §1.1); air's
  `props.drop` is `None`; creative inventory UI explicitly skips air
  (`zc-ui/src/state.rs:187`). No Faithful texture is assigned or needed
  (air renders nothing; the `--` criterion "Faithful texture assigned"
  is vacuous for air and should be recorded as such, not faked with a
  tile).
- **Commands**: `/setblock`/`/fill` resolve `zc:air` by key and can
  clear cells to air; `keep` mode tests `old_state.is_air()`, `destroy`
  mode emits `BlockDestroyed` only for non-air
  (`zc-commands/src/exec.rs:567,586,737`).
- **Save**: palette stores the key `zc:air`, RLE runs of air compress
  (`zc-save/src/codec.rs:943` skips air in one scan); hotbar air =
  empty slot round-trips (`codec.rs:595`).
- **Terrain**: generation fills non-terrain cells with air; tree
  placement replaces air only (`zc-terrain/src/features.rs:664,685`).

### 2.2 What differs or is missing

- **`cave_air` and `void_air` do not exist.** No registry rows, no keys;
  `/setblock zc:cave_air` is `UnknownBlock`; caves generate as plain
  air; out-of-height queries return plain air. Provenance identity is
  entirely absent.
- **`is_air()` is identity, not family.** `BlockStateId::is_air()` is
  `self.0 == 0` (`lib.rs:106-108`) and is the *only* air test in the
  codebase: ~30 call sites in `zc-world` (section storage/count),
  `zc-meshing`, `zc-lighting`, `zc-behavior` (all five modules),
  `zc-sim` interaction, `zc-commands`, `zc-save`, `zc-terrain`,
  `zc-ui`, plus examples. If cave/void rows were appended today, they
  would: block fluid flow (`fluid.rs:181,216,272`), count as pushable
  matter for pistons (push reaction `Normal` default, `piston.rs:74`
  skip missed), refuse placement into them (`interaction.rs:126`),
  break `/fill keep` (`exec.rs:567`), keep section storage allocated
  and `non_air_count > 0` forever (`section.rs:137-168`), and appear in
  the creative inventory (`state.rs:187`). Meshing and lighting would
  survive by shape/opacity accident (above). This is the blocker in §5.
- **Air's `BlockProps` row is wrong in three fields**, because air is
  pre-registered in the builder and **bypasses
  `builtin::apply_minecraft_props`** (which only runs over
  `BUILTIN_DEFS`, `builtin.rs:686-693`), leaving `BlockProps::DEFAULT`:
  - `replaceable: false` — contradicts the schema's own doc comment
    ("Placement replaces this block (air, fluids, wire, tall grass)",
    `lib.rs:240-241`) and Minecraft. Currently masked because
    `zc-sim` hardcodes `existing.is_air() || fluid` instead of reading
    `props.replaceable` (`interaction.rs:126-128`), and the viewer's
    survival place-consume check ORs `is_air()` with the flag. Any
    future consumer trusting the flag (falling-block landing,
    structure placement, tool-use) gets air wrong.
  - `spawn_surface: true` — air is not a spawn surface. Masked because
    natural spawn tests the block *below* the spawn cell; still wrong
    data waiting for a consumer that tests the cell itself.
  - `sound: SoundGroup::Stone` — should be `SoundGroup::None` (the
    variant exists and its doc even says "No sound (air, fluids)",
    `lib.rs:218-219`). Masked only because there is no audio system yet.
  - Correct by default: `blast_resistance: 0.0`, `drop: None`,
    `map_color: 0`, `random_tick/gravity: false`,
    `sight_opaque: false`, `push: Normal` (matches Minecraft's
    data-plus-special-case, §1.2), friction 0.6 (n/a).
- **Hardness −1.0 vs Minecraft 0.0/undiggable.** Ours uses the
  bedrock-style sentinel so `is_breakable()` is false (`lib.rs:317-319`)
  and `zc-items::break_ticks` returns `None`. Observable behaviour is
  identical today (untargetable either way), but it is a data
  divergence: any system that reads hardness numerically (future
  explosion-adjacent logic, data export, Anvil translation) sees
  "unbreakable" where Minecraft says "instant but untargetable".
- **`render_layer: RenderLayer::Opaque`** for air (`lib.rs:470`).
  Harmless today (mesher skips by id/shape before layer matters), but
  it is a latent trap for generic layer-based classification
  (`is_motion_blocking` already special-cases `Fluid`; a future
  "opaque layer ⇒ occludes" shortcut would break on air). There is no
  `RenderLayer::None`/invisible variant.
- **No void.** Below `MIN_Y` physics returns a solid unit cube ("world
  floor", `shapes.rs:62-70`) and unloaded chunks are solid at any Y;
  Minecraft lets entities fall into the void and takes void damage.
  Our world is also 256 tall (Y −64..191, 16 sections) vs Minecraft
  Overworld 384 (−64..319): the entire Y 192..319 band of air, and
  build height, does not exist. Both are deliberate safety/scope
  choices so far, but they are air-adjacent divergences a parity claim
  must state.
- **Replaceable placement is hardcoded, not data-driven** (shared gap,
  surfaced by air): `interaction.rs:126-128` allows placing only into
  air/fluid, ignoring `props.replaceable` — so redstone wire
  (`replaceable: true` in `builtin.rs:858`) and future tall grass
  cannot be replaced by clicking them, and the click-target-replacement
  rule (§1.3) does not exist. Air works only because it is named in
  the hardcode.
- **Suffocation/breathing**: no suffocation system exists yet, so
  "head in air breathes" is trivially true and head-in-stone is wrong
  in the other direction (stone report already tracks this; air needs
  no work when it lands beyond being the non-suffocating default).
- **Fire**: no fire system; air's role as fire's host cell/spread
  medium is unimplemented with it (fire report's problem, listed for
  completeness).

---

## 3. Gap table

Severity: **blocker** = parity impossible until fixed · **major** =
player-visible wrong behavior · **minor** = data/feel detail ·
**none** = already at parity.

| Property / behavior | Minecraft | Ours today | Severity |
|---|---|---|---|
| States (plain air) | 1, id 0 | 1, id 0, append-only | none |
| Collision / targeting | empty / empty | `Empty` shape, no collision, untargetable | none |
| Opacity / emission | 0 / 0 | 0 / 0 | none |
| Blast resistance | 0.0 | 0.0 (DEFAULT, by luck) | none |
| Drops / item form | none / unobtainable | `drop: None`, no item, UI-excluded | none |
| Texture | none | none assigned (vacuous) | none |
| Meshing / AO / culling | renders nothing, occludes nothing | skipped, non-occluder | none |
| Fluid flow into / drain to air | yes | yes | none |
| Piston free space | yes, not in 12 | yes | none |
| Redstone non-conductor, no support | yes | yes | none |
| Break → air, place into air | yes | yes | none |
| `/setblock`/`/fill` air, keep/destroy modes | yes | yes (plain air only) | none |
| `cave_air` / `void_air` existence | two extra blocks, provenance identity | absent; caves/out-of-range are plain air | **major** (identity/worldgen; zero behaviour diff) |
| Air-family predicate | family test everywhere | `is_air()` == id 0 at ~30 sites; variants would break fluids/pistons/placement/commands/storage | **blocker** for variants (not for plain air) |
| `props.replaceable` | true | **false** (builder bypasses props table); masked by sim hardcode | **major** (wrong data, latent) |
| `props.spawn_surface` | false | **true** (DEFAULT) | minor (masked) |
| `props.sound` | none | `Stone` (DEFAULT) | minor (no audio yet) |
| Hardness | 0.0, undiggable | −1.0 sentinel | minor (behaviour identical) |
| `render_layer` | n/a (invisible) | `Opaque` | minor (latent trap) |
| Replaceable placement rule | data-driven; click replaceable cell to replace it | hardcoded air/fluid; no click-replacement | major (shared; air itself works) |
| Void below world | fall + void damage | solid physics floor below −64 | major (deliberate; owner call) |
| World height | −64..319 (384) | −64..191 (256) | major (scope; 8 more sections) |
| Unloaded-chunk reads | air-family, uneditable | air reads, solid physics, sky 15 | minor (deliberate safety) |
| Suffocation/breathing, fire host cell | systems exist | systems absent (air side trivially correct) | minor (other reports) |

---

## 4. Parity plan (dependency order)

Plain air needs one data-row fix; the family needs one predicate
migration. No air-specific behaviour code anywhere — same lesson as
stone, one level down.

1. **Fix air's row at the source** — owner `zc-registry`.
   In `RegistryBuilder::with_capacity` (`lib.rs:465-475`) give air its
   real props instead of `BlockProps::DEFAULT`:
   `replaceable: true`, `spawn_surface: false`, `sound: SoundGroup::None`,
   rest as-is (`blast_resistance: 0.0`, `drop: None`, `map_color: 0`,
   `push: Normal`). Decide hardness −1 vs 0.0 in the same edit (§6.2);
   if 0.0, `is_breakable` must stay false via shape/targetability, so
   audit its consumers first (`zc-sim` break, viewer survival mining,
   `zc-items::break_ticks`). Consider a `RenderLayer` audit note rather
   than a new variant unless a consumer appears.
   *This step is independent and should land even if variants defer.*
2. **Air-family predicate** — owner `zc-registry`, consumers migrate.
   Add the family flag to the data row (e.g. `props.air: bool`, true
   only for the three variants — name it to avoid colliding with the
   id test, e.g. `is_air_family` on `BlockDef`) plus
   `Registry::is_air(id)` resolving through the def, keeping
   `BlockStateId::is_air()` as the canonical-plain-air fast path with
   docs stating the distinction. Then migrate call sites **by
   category**, not by blanket replace:
   - *Behaviour sites → family predicate*: fluid flow targets
     (`fluid.rs`), piston free space (`piston.rs`), falling support
     (`falling.rs`), redstone conduction/support (`redstone.rs`), TNT
     skip (`tnt.rs`), sim placement replacement (`interaction.rs` —
     and switch it to `props.replaceable` in the same pass, closing
     the wire/tall-grass gap), commands `keep`/`destroy`
     (`exec.rs`), creative-inventory exclusion (`zc-ui`), terrain
     replace-air-only placement (`features.rs`), lighting emission
     skip (optional; opacity already correct).
   - *Identity/storage sites → owner decision first (§6.1)*: section
     `non_air_count`/storage collapse (`section.rs`), mesher cell skip
     (already shape-safe; migrate for clarity), save palette/RLE
     (`codec.rs`), snapshot dirty logic. Minecraft preserves variant
     identity in paletted storage; collapsing a pure-`cave_air` section
     to plain air is a save/load identity change.
3. **Register the variants** — owner `zc-registry`.
   Append `zc:cave_air` and `zc:void_air` as new state ids **allocated
   from the single state/tile ledger at integration time** (parallel
   waves are allocating ids; this report deliberately does not claim
   specific numbers), rows identical to fixed air including the family
   flag, keys encoding nothing else (no properties). No items, no
   tiles, no drops. `/setblock`/`/fill` then work by key for free;
   `fill ... replace zc:air` correctly does not match variants.
4. **Terrain provenance** — owner `zc-terrain`.
   Cave carvers write `zc:cave_air` instead of air; surface/sky stays
   plain air; tree/feature "replace air only" becomes family-aware per
   step 2 (features above ground should still not overwrite cave air
   underground — in practice they never reach it; state the rule
   explicitly in code). Out-of-height `get_block` returning
   `zc:void_air` is a `zc-world` change — only if step 5's void
   decision wants the identity; the read-as-air behaviour must not
   change for existing consumers (family predicate makes it safe).
5. **Void + height** — owners `zc-world`/`zc-physics`/`zc-entities`,
   **separate owner decision, not air-row work**: solid floor below
   −64 → fall-through + void damage (rate/threshold to verify, §1.3),
   and/or 16 → 24 sections for Y ..319. Both touch save format,
   lighting, meshing budgets, and spawn logic; neither blocks steps
   1–4. Listed here so the air `--` claim states its boundary.
6. **Systems that consume air later** (no air work): suffocation/
   breathing (`zc-entities`/`zc-sim`), fire host/spread
   (`zc-behavior` fire engine), structure-void placement semantics
   (structures wave), note-block default instrument (note block
   report).

### Tests to add (exact assertions)

- Registry: air def equals the §1.2 row — opacity 0, emission 0,
  shape `Empty`, no collision, `replaceable == true`,
  `spawn_surface == false`, `sound == None`, `blast_resistance == 0.0`,
  `drop == None`, id 0; cave/void rows identical except key, family
  flag true for all three and false for e.g. water/stone;
  `Registry::is_air` true for the three ids, false for water (fluid is
  replaceable but **not** air — the distinction the predicate exists
  to protect).
- Behaviour parametrized over the three variants (one test each, same
  assertions): water source flows down into variant cell; piston
  extends into variant cell and variant does not count toward 12;
  falling sand falls through variant; placement into variant succeeds
  in sim; `/fill keep` places into variant; wire above variant pops;
  raycast passes through variant and hits stone behind; meshing a
  section of pure variant emits zero faces; lighting sky column
  through variant stays 15.
- Identity: `/fill ... replace zc:air` does **not** match cave/void
  cells; breaking a block adjacent to cave air writes plain `zc:air`;
  save/load round-trip preserves variant ids (or, if §6.1 chooses
  normalization, asserts normalization explicitly — either way, pinned
  by test, not accident).
- Storage (per §6.1 decision): section of pure cave_air either keeps
  storage + exact count, or collapses to air — assert whichever was
  chosen, including `is_empty` semantics.
- Regression: plain-air behaviour unchanged — existing fluid/piston/
  TNT/redstone/sim suites pass untouched; creative inventory contains
  none of the three variants.

---

## 5. Architecture blockers and redesign proposal

1. **`is_air()` identity assumption (blocker for the family, invisible
   for plain air).** The engine's most fundamental predicate conflates
   "is the canonical empty cell" with "is air". Minecraft separates
   these; we cannot express cave/void parity — or even register the
   rows safely — until we do. *Alternatives:* (a) never add variants;
   keep one air forever and record provenance as a permanent,
   deliberate divergence (zero cost; loses cave identity, structure
   semantics that key on it, and exact `/fill replace` parity);
   (b) family flag on `BlockDef`/`BlockProps` + `Registry::is_air(id)`
   + categorized call-site migration (§4.2) — mechanical, ~30 sites,
   each site's category is decidable from its surrounding code as
   surveyed in §2.2; (c) make cave/void *aliases* that normalize to id
   0 on write (identity only in commands/save palette) — preserves
   storage invariants but makes in-world identity unobservable, which
   is most of the point of the variants; rejected unless storage cost
   proves real. **Recommendation: (b)**, sequenced after the row fix,
   because the same predicate is what future replaceable/air-like
   blocks (structure void, light block's air states) will need, and
   because (a) should be an explicit owner decision, not a default
   discovered when structures land.
   *Cost:* one props field + registry helper + a migration pass with
   parametrized tests; no crate-boundary change (registry is already
   a dependency of every consumer site listed).
2. **Section storage identity (decision, not redesign).**
   `non_air_count` and collapse-to-`None` assume id 0 is the only
   empty value (`section.rs:137-168`). Preserving variant identity
   means cave-air sections allocate storage (Minecraft does the
   equivalent in palettes); normalizing means identity loss on
   collapse. Either is implementable in `zc-world` alone; it must be
   chosen before step 3 registers variants, because it changes what
   `is_empty` means for meshing/lighting skip optimizations.
3. **Air bypasses the props table (minor, symptomatic).** The builder
   hardcodes air with `BlockProps::DEFAULT` while every other row goes
   through `apply_minecraft_props` — which is how three wrong fields
   shipped unnoticed. Fix is §4.1; the general lesson for the program:
   any future pre-registered sentinel row must carry its full props
   inline and a test asserting the row, since the table pass will
   never see it.
4. **World height / void (major, separate).** 256 vs 384 height and
   solid-floor-vs-void are world/physics scope decisions with
   save-format consequences; air parity for the *block* does not
   require them, but a whole-game parity claim does. Not redesigned
   here; flagged with owners in §4.5.

No other redesign is needed. In particular: no meshing change (shape
skip already generalizes), no lighting change (opacity-driven), no
texture/tile allocation, no item, no terrain algorithm change beyond
which air id carvers write.

---

## 6. Open questions for the owner

1. **Variants now or deferred?** Register `cave_air`/`void_air` with
   the family predicate (§4.2–4.3) in this wave, or record single-air
   as a deliberate divergence until terrain/structures need provenance?
   And if registering: preserve variant identity in section storage
   (allocate for pure-cave-air sections, exact save round-trip) or
   normalize to plain air on collapse (cheaper, identity loss)?
   Recommendation: register + preserve; the predicate migration is the
   valuable part and storage cost is bounded by cave volume.
2. **Hardness −1 vs 0.0**: align data with Minecraft (0.0, undiggable
   via empty shape) after auditing `is_breakable` consumers, or keep
   the sentinel as a documented deviation? Recommendation: align —
   data rows should say what Minecraft says; untargetability already
   guarantees the behaviour.
3. **Void and height**: keep solid floor below −64 and 256 height as
   stated divergences, or schedule void fall/damage and/or Y ..319?
   (Independent of the air row; affects save format and budgets.)
4. **`--` criteria for air**: confirm "Faithful texture assigned" is
   recorded as vacuous/n-a for the air family rather than blocking
   the mark, since there is correctly no texture.

---

## Estimate

- Plain air: **one row fix** (§4.1) plus tests; behaviour already at
  parity. It can earn `--` on that alone if the owner scopes the mark
  to `zc:air` and records variants/void/height as named divergences.
- Air family: predicate field + ~30-site categorized migration +
  two registry rows + terrain carver id + parametrized tests — a
  small, mechanical wave, shared value for structure void and any
  future air-like block. No new crate, no boundary change.
- Void/height: separate world-scope decision, excluded from the
  estimate above.
