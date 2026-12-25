# bamboo_planks — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, `items.json`, `recipes.json`, local dump), Minecraft Wiki
(Planks, Block of Bamboo, Bamboo Mosaic), Mojang 1.19.3/1.20 notes,
`docs/blocks/analysis/spruce_planks.md` (format/template species), our
code at HEAD `f2f4ad1` plus the uncommitted wave-4/5 working tree
(spruce row/item/tile, count-based crafting in `zc-items`). Headline:
**bamboo_planks does NOT differ in hardness** — it is 2.0 / blast 3.0 /
axe like every other plank. What makes bamboo the irregular species is
everything around the row: source chain (9 bamboo → 1 block of bamboo →
**2** planks, not 4), map color 18 COLOR_YELLOW, a distinct
`bamboo_wood` sound group, a raft instead of a boat, and the exclusive
bamboo_mosaic sub-family. It is the escape-hatch test case the spruce
report §4.1 predicted for any species-descriptor design.

## 1. Minecraft spec

### 1.1 The block itself

| Property | Value |
|---|---|
| States | **1** (no properties; block id 23, state id 27 in 26.1 dump) |
| Hardness | **2.0 — same as oak/spruce** (verified in dump; the "bamboo is softer" intuition is wrong. Block of bamboo is also 2.0, blast 2.0) |
| Blast resistance | 3.0 |
| Tool | axe (`mineable/axe`); **no correct-tool requirement** — drops itself by hand or anything |
| Break time | hand 60 ticks (3.0 s); wooden axe 30; stone 15; copper 12; iron 10; diamond 8; netherite 7; gold 5 (`ceil(hardness × 30 / speed)`, identical to spruce) |
| Drops | 1× bamboo_planks item (stack 64); explosion drop decay per JE rules |
| Opacity / light | opaque, filterLight 15, emission 0; suffocates, valid mob-spawn surface, redstone conductor like any opaque cube |
| Collision/selection | full cube |
| Flammability | **ignite odds 5, burn odds 20**; catches fire from lava (overworld set; only crimson/warped are non-flammable). Wiki infobox shows only "(5)"; burn 20 is the uniform planks value — flagged §6 |
| Fuel (item) | **300 ticks** (15 s = 1.5 smelts), same as all planks. Chain efficiency: 9 bamboo smelt 2.25 items raw, 1 block of bamboo 1.5, the 2 planks from it 3.0 — planks are the fuel-optimal form |
| Map color | **18 COLOR_YELLOW** (oak 13, spruce 34, birch 2 — see the live trap in §2) |
| Sound group | **`bamboo_wood`** — its own set (`block.bamboo_wood.break/place/hit/step/fall`), distinct from generic `wood` and from nether wood. The whole bamboo family uses it |
| Note block instrument | bass |
| Friction | 0.6 (default) |
| Piston | push reaction NORMAL |
| Tags | `#minecraft:planks` (block + item), `mineable/axe`. **Not** in `#minecraft:bamboo_blocks` (that tag is block of bamboo + stripped only). Bamboo mosaic is in neither `#planks` nor usable as a wood ingredient (Mojang 1.19.3 notes) — fuel only |
| Renewable | yes, and fast: bamboo plant grows in jungle/bamboo jungle, farmable; no tree/sapling cycle |
| Worldgen | never terrain; bamboo jungle surface plant is the source. No structure use verified here |

### 1.2 Crafting — the irregular chain

- **9 bamboo (item) → 1 block of bamboo**, shaped 3×3 full grid
  (dump-verified). Cannot be crafted back into 9 bamboo.
- **1 block of bamboo → 2 bamboo_planks**, shapeless (dump-verified:
  `ingredients [147] → {45, count 2}`). **Half the yield of a log.**
  Block of **stripped** bamboo also → 2 (Wiki; dump lists only the
  unstripped variant — same dump limitation as spruce wood/stripped,
  flagged §6). Axe-stripping block of bamboo works like a log.
- Unlike logs, block/stripped bamboo **cannot be smelted into
  charcoal** (MC-257428, works-as-intended). Any future charcoal recipe
  keyed on a "logs" group must exclude bamboo blocks.
- Species-specific recipes (dump-verified shapes/counts, same as oak
  unless noted): slab 3→6; stairs 6→4; fence 4 planks + 2 stick →3;
  fence gate 2 planks + 4 stick →1; door 6→3; trapdoor 6→2; pressure
  plate 2→1; button 1→1 shapeless; sign 6 + 1 stick →3; hanging sign
  6 **stripped bamboo block** + 2 chain →6; **raft 5→1** (boat shape,
  but a raft — there is no bamboo boat); chest raft = raft + chest
  shapeless.
- **Bamboo mosaic (exclusive)**: 2 bamboo slabs in a **vertical** 1×2
  column → 1 bamboo_mosaic (dump: `inShape [[280],[280]]`). Mosaic
  then has its own slab (3→6) and stairs (6→4). Mosaic hardness/blast
  2/3, map 18, flammable 5/20, fuel 300, bass — a second planks-like
  cube that is deliberately **not** a `#planks` ingredient.
- **Shelf exception**: bamboo_shelf recipe is 6 stripped bamboo block
  → 6 (dump), not planks — do not generate it from a planks template.
- **Tag recipes**: bamboo planks satisfy `#minecraft:planks`
  everywhere oak does (crafting table, chest, stick, wooden tools,
  bed, bookshelf, barrel, piston, shield, etc.). Bamboo adds no new
  generic shapes; it proves the tag set must include a species whose
  source is not a log.

### 1.3 The bamboo family (26.1 state counts verified in dump)

| Block | States | Hard/Blast | Notes |
|---|---|---|---|
| bamboo_slab | 6 (type × waterlogged) | 2 / 3 | double merges, opaque |
| bamboo_stairs | 80 (facing × half × shape × waterlogged) | 2 / 3 | shape neighbour-derived |
| bamboo_fence | 32 (4 connect × waterlogged) | 2 / 3 | collision 1.5 high |
| bamboo_fence_gate | 32 (facing × in_wall × open × powered) | 2 / 3 | redstone + hand open |
| bamboo_door | 64 (facing × half × hinge × open × powered) | 3 / 3 | two-block, hand-openable |
| bamboo_trapdoor | 64 (facing × half × open × powered × waterlogged) | 3 / 3 | climbable over ladder |
| bamboo_pressure_plate | 2 (powered) | 0.5 / 0.5 | any entity incl. items/arrows |
| bamboo_button | 24 (face × facing × powered) | 0.5 / 0.5 | wooden pulse 30 ticks |
| bamboo_sign / wall / hanging / wall hanging | 32 / 8 / 64 / 8 | 1 / 1 | block-entity text; sign item stacks 16 |
| bamboo_shelf | 64 (facing × powered × side_chain × waterlogged) | 2 / 3 | recipe from stripped block, §1.2 |
| **bamboo_mosaic** | **1** | 2 / 3 | exclusive; not `#planks` |
| bamboo_mosaic_slab | 6 | 2 / 3 | |
| bamboo_mosaic_stairs | 80 | 2 / 3 | |
| bamboo_raft / chest raft | entity + item, stack 1 | — | not blocks; raft, not boat |

Standard family excl. shelf/raft: **416 states** (identical to oak).
Mosaic sub-family adds **87** (1+6+80) → **503**, or 567 with shelf.
Source blocks are separate reports: bamboo_block (3 axis states,
2/2), stripped_bamboo_block (3, 2/2), bamboo plant (12 states:
age × leaves × stage, 1/1), bamboo_sapling/shoot (1), potted_bamboo (1).

## 2. ZaCraftntion today

- **Bamboo does not exist at all**: no registry row, item, tile, pack
  entry, recipe, bamboo plant/block, or jungle biome. Terrain grows
  oak only. `grep bamboo crates/` returns exactly one hit — the trap
  below.
- **Live trap in the uncommitted working tree**:
  `apply_minecraft_props` in `crates/zc-registry/src/builtin.rs` has a
  generic `key.ends_with("_planks")` arm (blast 3, wood sound,
  ignite/burn 5/20, drop = key — all correct for bamboo) with a
  per-species map-color match containing
  `"zc:bamboo_planks" | "zc:bamboo_mosaic" => 2`. **2 is SAND (birch's
  color); bamboo is 18 COLOR_YELLOW.** The moment a bamboo row is
  added, this arm silently applies the wrong map color. The mosaic
  half of that entry is also dead code: `zc:bamboo_mosaic` neither
  ends in `_planks` nor equals the oak slab keys, so the arm never
  fires for it — mosaic would get default props (blast 0-ish, no
  drop) unless given its own arm. Fix both when the row lands; do not
  copy the value from the existing match. (Neighbouring entries in
  the same match deserve the same audit — e.g. pale_oak and mangrove
  vs the Wiki list 14 QUARTZ / 28 COLOR_RED — but that is their
  reports' business, flagged here only as a pattern warning.)
- The generic arm also assigns `SoundGroup::Wood`;
  `crates/zc-registry/src/lib.rs` `SoundGroup` has **no BambooWood
  variant** (Stone/Wood/Gravel/Grass/Sand/Glass/Metal/Leaves/None).
  Exact parity needs a new variant; until audio consumes sound groups
  this is metadata-only, but the enum addition is append-only-cheap
  now and a data migration later if rows ship as Wood first.
- Crafting now exists in count-based form (`zc-items` `RECIPES`:
  result, ingredient counts, `any_of` alternative groups,
  `needs_table` bool — no grid shapes). Current recipes hardcode
  `zc:oak_planks` for crafting_table/stick/wooden tools/slab; there
  is **no `#planks` group yet**, so bamboo (and spruce/birch/…)
  planks currently craft nothing generic. The `any_of` mechanism can
  express "any planks ×4" without a tag system, but every generic
  recipe must be edited per species added until a shared `PLANKS`
  const group exists. Count-based crafting also cannot express the
  mosaic recipe's vertical-only shape (2 slabs horizontal would
  wrongly succeed) — shape fidelity is a known crafting-engine gap,
  not bamboo-specific.
- The oak/spruce template is otherwise complete for the row:
  `opaque_cube(key, 2.0, Axe)`, `fuel_block(key, state, 300)`,
  mining/loot species-agnostic (hand 60 ticks, self-drop).
- Faithful source tiles exist locally, unbundled, both resolutions:
  `~/workspace/faithful-ref/{f32,f64}/assets/minecraft/textures/block/bamboo_planks.png`
  (plus bamboo_mosaic, bamboo_block(+top), stripped variants, door,
  trapdoor, sign, shelf, fence/gate). Bundle per Faithful License v4
  hygiene already in each pack: only needed tiles, credit/license
  present, document in `pack.toml`.
- Atlas: `BUILTIN_TILE_COUNT` 57 of 64 in the working tree (the
  `0..=39` doc comment in `tiles.rs` is stale). Bamboo planks needs
  1 tile and fits; the 503-state family (door top/bottom, trapdoor,
  sign, mosaic…) does not fit the remaining 7 alongside other waves.
  `untinted_tile_mask` u64 cap still binds.
- Shared systems still absent: fire spread (odds fields, no engine),
  furnace (fuel_ticks field, no consumer), shape/connection family
  engine, waterlogging, note-block instrument field, explosion drop
  decay, charcoal smelting (where bamboo must be excluded, §1.2).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | row + item + texture | nothing bamboo anywhere | **High** for this block; trivial data once allocated |
| 2 | Map color trap | 18 COLOR_YELLOW | pre-seeded match arm says **2** (birch/SAND); mosaic entry dead code | **High** — silent wrong data on row landing |
| 3 | Survival source chain | bamboo plant → 9 bamboo → block → **2** planks; stripped also → 2 | no plant, no bamboo item, no block/stripped, no jungle | **High** — row alone is creative-only; source blocks are later in BLOCK-LIST (bamboo_block, stripped, bamboo plant) so sequencing must pull them forward or accept lag |
| 4 | Yield ratio | 1 block → **2** planks (logs → 4) | only recipe is oak logs → 4 via `LOGS` any_of | Medium — one recipe row, but a descriptor that assumes "log→4" breaks here |
| 5 | `#planks` tag | bamboo accepted in all generic recipes; mosaic rejected | generic recipes hardcode oak; no PLANKS group | High, shared — bamboo is where "species = log clone" assumptions fail |
| 6 | Sound group | `bamboo_wood` distinct set | no enum variant; generic arm assigns Wood | Low now (no audio consumer), Medium later if rows ship wrong |
| 7 | Mosaic sub-family | mosaic cube + slab + stairs, 87 states, fuel-only ingredient | nothing; props arm unreachable for mosaic key | Medium — exclusive to bamboo, own report next in list |
| 8 | Raft vs boat | bamboo_raft/chest raft entities | no boats/rafts at all | Low, shared entity work; naming must not clone "boat" |
| 9 | Flammability/fuel | 5/20, catches from lava; fuel 300; no charcoal from bamboo block | fields exist, no fire/furnace engine | Medium, shared |
| 10 | Family shapes | 503 states (+64 shelf) | oak slab 2 states only; no shape engine | Medium, shared (oak §4.2) |
| 11 | Mining/drops | hand 60 ticks self-drop, axe faster | engine done, no bamboo row to feed it | Low — data entry |

## 4. Parity plan

### 4.1 Species descriptor: bamboo is the escape-hatch proof

Spruce report §4.1 recommended a const species descriptor with an
escape hatch for bamboo. Bamboo shows exactly which fields cannot be
derived from "wood species" defaults: source kind (crafted block, not
log), planks yield (**2**, not 4), source recipe (9 bamboo → block),
map color 18, sound group `bamboo_wood`, vehicle kind (raft), extra
sub-family (mosaic), charcoal exclusion, shelf recipe source
(stripped block). Recommendation stands: descriptor fields for
`source_keys`, `planks_yield`, `map_color`, `sound`, `vehicle`,
`has_mosaic`; generic consumers (registry props, items, recipes,
`#planks` group) read the descriptor so bamboo is data, not branches
scattered through four crates. If the owner chose hand-cloning at
spruce/birch, bamboo is the species where the clone must be edited in
every touchpoint — budget accordingly and do not clone the map-color
match value (§2 trap).

### 4.2 Bamboo planks itself — S, data entry once ids are allocated

1. Registry: 1 state, `opaque_cube("zc:bamboo_planks", 2.0, Axe)`;
   props blast 3, map_color **18** (fix the pre-seeded `=> 2`),
   ignite/burn 5/20, drop `zc:bamboo_planks`,
   requires_correct_tool false, spawn_surface true, friction/push
   defaults. Sound: add `SoundGroup::BambooWood` (append variant)
   and special-case bamboo keys out of the generic arm's Wood, or
   record Wood as an explicit placeholder deviation — owner's call
   (§6), but do not let it happen silently via the generic arm.
2. Item: `fuel_block("zc:bamboo_planks", …, 300)`, stack 64.
3. Meshing/packs: 1 tile, all faces; bundle Faithful
   `bamboo_planks.png` into faithful-32x and faithful-64x with
   pack.toml entries (license hygiene as oak/spruce).
4. Recipes: introduce a shared `PLANKS` any_of group in `zc-items`
   (oak + every landed species incl. bamboo; **exclude mosaic**)
   and point crafting_table/stick/wooden tools at it — this fixes
   spruce/birch/etc. at the same time. Species recipe
   `1 bamboo_block → 2 bamboo_planks` (any_of incl. stripped) lands
   only when bamboo_block exists (§4.3 sequencing).
5. No behaviour code. Mining, loot, blast, piston, spawn consume
   existing data paths.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- This block: 1 block state id, 1 tile id, 1 item id.
- Source chain (separate reports, needed for `--`): bamboo_block
  3 states + 2 tiles (side/top) + 1 item; stripped_bamboo_block
  3 states + 2 tiles + 1 item; bamboo item (material, fuel 50 ticks
  = 0.25 smelts — verify in its report); bamboo plant 12 states +
  stalk/leaf tiles; shoot/potted optional.
- Family later: 503 state ids (567 with shelf), ~13 item ids
  (slab/stairs/fence/gate/door/trapdoor/plate/button/sign/hanging
  sign/raft/chest raft/mosaic; mosaic slab/stairs +2), tiles at
  least planks (shared slab/stairs/fence/gate/plate/button), mosaic,
  door bottom, door top, trapdoor, sign, hanging sign, shelf.
  Atlas must grow past 64 + widen tint mask before the family wave.
- Sequencing: BLOCK-LIST order puts bamboo_planks/mosaic before
  bamboo_block/stripped/bamboo plant. Either pull the source chain
  forward with planks (recommended for a testable survival loop:
  plant is worldgen, but block→planks crafting is testable from
  creative-given bamboo items) or ship planks creative-only and say
  so in the `--` criteria.

### 4.4 Tests (exact assertions, when implemented)

- Row: hardness 2.0 (**not** softer — regression-test the intuition),
  blast 3, map_color **18** (explicitly assert `!= 2`), ignite/burn
  (5,20), drop self, tool axe, requires_correct_tool false, sound
  BambooWood (or documented Wood placeholder).
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipes: 9 bamboo → 1 bamboo_block (needs_table); 1 bamboo_block
  → **2** bamboo_planks; 1 stripped_bamboo_block → 2; crafting_table
  and stick accept bamboo planks via PLANKS group; mosaic (when it
  lands) is **rejected** by the same recipes; bamboo slab recipe
  rejects oak planks (species-specific); charcoal recipe (when
  smelting lands) rejects bamboo_block/stripped.
- Fuel (when furnace lands): 1 bamboo planks = 300 ticks; chain
  9 bamboo → 2 planks = 600 ticks total.
- Texture: both packs resolve bamboo_planks tile, not `missing`.

## 5. Architecture blockers

- **B1 (data trap, immediate): pre-seeded map color 2 + dead mosaic
  arm** (§2). Not an architecture problem — a wrong constant waiting
  for the row. Fix in the same commit that adds the row, with the
  `!= 2` assertion.
- **B2 (decision, shared with spruce §4.1): species descriptor vs
  hand-cloning.** Bamboo is the most expensive species to hand-clone
  (yield, source, sound, raft, mosaic all differ). If cloning
  continues, each difference is a separate edit site and the map
  trap shows how they drift.
- **B3 (shared): `#planks` group in recipes, fire engine, furnace,
  connection-shape/waterlogging engine, atlas growth past 64,
  shaped-recipe fidelity (mosaic vertical column).** Planks row
  itself is blocked by none; its `--` is blocked by the source
  chain (bamboo_block at minimum) + PLANKS group.
- **B4 (worldgen): no jungle/bamboo jungle, no bamboo plant
  growth.** Renewable-source parity needs biome + plant growth
  (age/leaves/stage states, growth on dirt/grass/gravel/sand etc. —
  own report). Crafting-first with creative bamboo items is a
  viable interim if owner accepts source lag explicitly.

## 6. Open questions for owner

1. Sequencing: pull bamboo_block + stripped + bamboo item forward
   with planks so 9→1→2 is testable end-to-end, or planks row only
   (creative-only until source wave)?
2. Sound: add `SoundGroup::BambooWood` variant now (metadata-correct,
   no audio yet) or ship Wood placeholder? (Recommend variant now —
   append-only, avoids wrong data in saves/reports.)
3. Species strategy confirmation after bamboo's differences:
   descriptor table (spruce §4.1) or continue hand-cloning with
   bamboo as a fully manual species?
4. Mosaic: implement with bamboo family wave as its own block
   (next in BLOCK-LIST) or defer until shape engine exists, given
   mosaic cube alone is another S data row?
5. Raft naming/scope: when boats arrive, bamboo gets raft/chest
   raft entities — confirm no "bamboo boat" clone.

## Uncertainty flags

- Burn odds 20: Wiki infobox exposes only ignite "(5)"; 20 is the
  uniform planks value assumed from oak/spruce reports, not
  independently dump-verified (minecraft-data carries no flammability).
- Stripped bamboo block → 2 planks: Wiki-sourced; local recipes dump
  lists only unstripped (same limitation as spruce stripped/wood).
- Bamboo item fuel 50 ticks (0.25 smelts) is from Wiki fuel
  efficiency text (9 bamboo = 2.25 items); verify exact tick value
  in the bamboo plant/item report.
- Family flammability/sound assumed uniform `bamboo_wood` 5/20;
  verify per block (sign/button/plate, mosaic slab/stairs) in their
  reports. Mosaic map 18 / fuel 300 / bass are Wiki-verified;
  mosaic burn odds same caveat as planks.
- Shelf recipe (6 stripped → 6) is dump-verified; shelf behaviour
  itself unverified, own report later.
- Explosion drop decay and lava-ignition exact mechanics belong to
  fire/explosion reports, not re-derived here.
- Working-tree state (spruce row, atlas 57/64, map-color match incl.
  the bamboo `=> 2` entry) was uncommitted at analysis time; if the
  parent wave commits different values, §2 must be re-checked
  against HEAD before implementing.

## Size estimate

Planks itself: **S** (1 state + 1 item + 1 tile + map-color fix,
zero behaviour code). PLANKS recipe group: **S shared**, fixes all
landed species. Source chain (block/stripped/item, excl. plant
worldgen): **S–M**. Species descriptor refactor: **M shared**
(spruce §4.1). Family + mosaic: **L shared** shape engine, then
per-species data; mosaic cube alone is **S**.
