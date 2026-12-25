# mossy_cobblestone — deep analysis and exact-parity plan

Block: `minecraft:mossy_cobblestone` → ZaCraftntion
`zc:mossy_cobblestone`, state **647**, tile **185** (all faces).
Analysed at HEAD `eb86a86` (registry 650 states, tiles 188/256).
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(read directly: block row, harvest tools, recipes), Minecraft Wiki
`Mossy Cobblestone` (map colour, generation, stonecutting),
wave-23 report `docs/blocks/reports/wave-23-metal-bookshelf.md`,
sibling analysis `cobblestone.md`. Conflict order: official >
structured dump > Wiki. The dump has no map colours, so map colour
is Wiki-sourced and flagged as such.

## 0. Verdict in one paragraph

The skeleton is exact — single state, hardness 2.0, opaque full
cube, Faithful tile 185 in both packs, stack-64 self-drop item —
but **the props arm never landed**: `apply_minecraft_props` has no
`zc:mossy_cobblestone` arm at all, so the block runs on
`BlockProps::DEFAULT` plus the generic defaults. Live consequences:
blast resistance **0.0 instead of 6.0**, map colour **0 NONE
instead of 11 STONE**, and **no harvest gate** — bare hand breaks
it in 60 ticks (3.0 s) *and drops itself*, where Minecraft takes
~201 ticks (10.05 s) by hand and drops nothing (any pickaxe
required, wooden included, no tier beyond pickaxe-ness). Sound
(Stone), friction, push, spawn surface, sight opacity, drop key,
and flammability are correct only because the defaults happen to
match. **This is not mossy-only:** the whole wave-23 cube batch
643–649 lost its arms the same way (see §3.2 — deepslate diamond
ore currently drops *itself* instead of a diamond), and the
wave-23 report/commit message claim tiers that are not in the
tree. Root cause, from the commit diff: the cube script inserted
the new arms immediately before the `zc:oak_log` anchor, the gate
script edited those arms, and then the flower-audit fix replaced
the whole region from the first flower arm to the same anchor —
deleting the wave-23 arms before commit, with fmt/clippy/tests
all green because zero tests name any of 643–649. Everything else
missing is a consumer/source system: both crafting ingredients
(vine, moss block) are absent blocks, so there is **no survival
source at all** (creative/`/give`-only), and slab/stairs/wall,
stonecutter, structures, and the wild-trim smithing recipe are
deferred families. `--` is justified at family criteria once the
props arm is restored and pinned, with recipe/generation/shapes
as recorded deferrals — or held until a source lands; decide once
for the wave-23 batch (owner Q1).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1, identical in 1.21.11): block id 192, single
state (state 3368, no properties — no facing, no waterlogged
variant; a full cube cannot be waterlogged), item id 321,
hardness **2.0**, blast resistance **6.0**, filterLight **15**
(fully opaque), emitLight 0, stack 64, bounding box full block,
material `mineable/pickaxe`, drops itself (item 321). Harvest
tools in the dump are all seven pickaxes (914 wooden, 919 copper,
924 stone, 929 golden, 934 iron, 939 diamond, 944 netherite) —
the gate is pickaxe-vs-not with **no minimum tier**: a wooden (or
golden) pickaxe harvests it; bare hands and wrong tools break it
slowly and drop nothing. This is byte-identical to cobblestone's
row except identity — mossy *is* cobblestone mechanically.

Wiki infobox: renewable yes (craftable, §1.3), luminous no,
transparent no, flammable no, does not catch fire from lava,
**map colour 11 STONE** rgb(112,112,112) — the same grey as plain
cobblestone, *not* a green. This is the anti-clone pin: assigning
a plant/green map colour from the texture is the flower-wave
dye-colour mistake in reverse. Sound type stone (`block.stone.*`).
Note-block instrument: stone-family **basedrum** [verify against
the instrument table at the note-block wave — do not derive from
the sound group; lapis_block proved stone sound ≠ basedrum].
Friction default 0.6, piston push Normal, opaque full cube =
redstone conductor (can be strongly/weakly powered, relays,
supports wire/torch/lever), valid mob spawn surface, no gravity,
no random tick, no support need (floats).

Negatives worth pinning before family waves sweep it in: **not**
a beacon base (iron/gold/diamond/emerald/netherite only), **not**
compostable, **not** fuel, and there is **no
`infested_mossy_cobblestone`** — silverfish infest stone,
cobblestone, and stone-brick variants, not this block [verify
against the infested family when it lands; BLOCK-LIST has
`infested_mossy_stone_bricks` but no mossy-cobble entry, which
agrees].

### 1.2 Mining times (Java, unenchanted, on ground, in air)

Identical to cobblestone: hand/wrong tool **10.05 s, no drop**;
wooden pickaxe 1.5 s; stone 0.75; copper 0.6; iron 0.5; diamond
0.4; netherite 0.35; golden 0.25. Formula: correct tool
hardness×1.5/speed (2×1.5/2 = 1.5 ✓), incorrect hardness×5
(10 s + tick rounding ✓). Silk Touch/Fortune change nothing —
it always drops itself exactly once; explosion drop decay
(1/power) is the shared explosion deferral.

### 1.3 Obtaining

1. **Crafting (dump-verified, both shapeless, 2 ingredients so
   inventory-legal — `needs_table: false` when landed):**
   cobblestone + **vine** → 1 mossy cobblestone;
   cobblestone + **moss block** → 1 mossy cobblestone.
   (Dump recipes for result 321: ingredients `[35, 411]` and
   `[35, 263]`.) This is the renewability loop.
2. **Natural generation (Wiki):** monster rooms (dungeon floors
   mix cobblestone/mossy), jungle pyramids (a main building
   block), pillager outposts, cold ocean ruins, plains/taiga/
   snowy-taiga/zombie villages, forest rocks (boulders) in old
   growth pine/spruce taiga, and around zombie/baby-zombie trial
   spawners in trial chambers.
3. Mining it with any pickaxe → itself. No smelting route in or
   out (unlike cobblestone → stone; mossy does not smelt).

### 1.4 Uses

- Crafting ingredient (dump-verified shapes): mossy cobblestone
  **slab** (3 in a row → 6), **stairs** (6 staircase → 4),
  **wall** (2 rows of 3 → 6) — BLOCK-LIST lines 834/820/429.
- **Wild armor trim** smithing-template duplication: template +
  7 diamonds + 1 mossy cobblestone (centre-bottom) → 2 templates
  (dump pattern verified; the mossy block is the jungle-temple
  thematic material).
- **Stonecutting:** 1 mossy → 2 slabs / 1 stairs / 1 wall (Wiki).
- Building block; note-block basedrum substrate [verify, §1.1].
- Not interchangeable with cobblestone in recipes generally
  (e.g. furnace/stone tools take cobblestone/blackstone/cobbled
  deepslate, not mossy) — do not add it to a cobblestone
  `any_of` group by family resemblance [verify per recipe when
  those land].

## 2. Current ZaCraftntion behaviour

- **State/identity:** `MOSSY_COBBLESTONE = 647`
  (`builtin.rs:289`), `opaque_cube("zc:mossy_cobblestone", 2.0,
  ToolTag::Pickaxe)` (`builtin.rs:2180`) — opacity 15, emission
  0, full-cube shape/collision/occlusion, opaque layer. Exact.
- **Props: no arm exists.** `grep mossy builtin.rs` returns only
  the const and the def row. So `apply_minecraft_props` leaves:
  blast **0.0** (MC 6.0), map colour **0** (MC 11), tool tier
  None + `requires_correct_tool: false` (MC any-pickaxe gate),
  and — by luck — sound Stone, friction 0.6, push Normal,
  ignite/burn 0/0, drop `zc:mossy_cobblestone` (generic
  key-split default), spawn surface + sight-opaque (generic
  full-cube defaults). All of those defaults match Minecraft;
  the three named fields do not.
- **Mining/loot consequence:** `can_harvest` short-circuits true
  (`zc-items/src/lib.rs:549`), so hand mining is
  `ceil(2.0×30/1) = 60` ticks **with** self-drop via
  `resolve_loot`; Minecraft is ~201 ticks with no drop. With a
  wooden pickaxe ours is `ceil(2.0×30/2) = 30` ticks = 1.5 s,
  already exact, and golden (speed 12, tier Wood) gives 5 ticks
  = 0.25 s with drop — also exact once the gate exists, because
  the gate is tier-Wood. The bug is purely the missing gate, not
  the mining formula.
- **Explosion consequence:** blast 0.0 vs 6.0. Today's TNT code
  only gates on `blast_resistance < 100.0`
  (`zc-behavior/src/tnt.rs:99`) and explosion falloff/drop decay
  are already recorded deferrals, so the observable difference
  today is small — but the stored datum is wrong for every
  future consumer (falloff, wither, respawn-anchor rules), and
  a blast-0 stone cube is exactly the kind of silent wrongness
  the block programme exists to catch.
- **Item:** `block_item("zc:mossy_cobblestone", …)`
  (`zc-items/src/lib.rs:407`), stack 64, fuel 0. Exact;
  `/give` resolves.
- **Tiles/render:** tile 185 all faces (`zc-meshing/src/tiles.rs`
  const + arm), Faithful 32x/64x PNGs bundled and registered in
  both `pack.toml`s, untinted (pre-coloured texture — correct,
  no tint channel). Exact.
- **Redstone/physics:** opaque full cube → conductor via the
  generic derivation, full collision/targeting, spawn surface.
  Exact by construction.
- **Recipes:** none. Neither ingredient exists as a block/item:
  no `zc:vine`, no `zc:moss_block` anywhere in `crates/`
  (grep-clean). Adding the recipe rows today would dangle —
  the wave-16 recipe-key guard would (correctly) fail them.
- **Generation:** none. Terrain has five biomes, no structures,
  no dungeon/jungle/old-growth-taiga, zero vegetation scatter;
  nothing emits 647. Survival-unobtainable, creative-fed.
- **Tests:** zero tests name mossy cobblestone (grep over
  `crates/*/tests/`), which is how a missing props arm shipped
  green — same failure mode as sandstone's gate and lapis's map
  colour.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Props arm missing: blast 0≠6, map 0≠11, no pickaxe gate (hand 60t+drop vs ~201t+none) | **Live bug** | XS: one arm cloned from `zc:cobblestone` |
| 2 | Same deletion hit all of 643–649 (gold/iron/bricks/bookshelf/diamond/deepslate-diamond): blast/map/gates default; deepslate diamond ore drops itself, not diamond | **Live bug, family** | XS: restore 7 arms + pins |
| 3 | No survival source: vine + moss block absent, both recipes unlandable, no generation | High (identity) | M: moss block cube pull-forward or vine system; structures later |
| 4 | Slab/stairs/wall family absent (connection geometry) | Deferred family | L, shared |
| 5 | Stonecutter absent (1→2 slab / 1 stairs / 1 wall) | Deferred system | M, shared |
| 6 | Wild-trim smithing duplication absent (no smithing/templates) | Deferred system | L, shared |
| 7 | Note-block instrument field absent (basedrum [verify]) | Deferred | shared with note wave |
| 8 | Explosion falloff/drop-decay, Fortune/Silk context | Shared deferrals | — |
| 9 | Zero tests name the block (or 643–649) | Process | XS pins, §5 |

### 3.1 Why gap 1 is one arm, not a redesign

The correct arm already exists verbatim for the sibling:
`"zc:cobblestone"` sets blast 6.0, map 11, tier Wood,
`requires_correct_tool: true`. Mossy needs exactly that (drop
and sound already default correctly; setting them explicitly in
the arm is still better than relying on defaults — the defaults
matching is what made the deletion invisible). No schema change,
no new field, no state renumbering.

### 3.2 Sibling warning — wave-23 batch 643–649

Verified in tree at HEAD: none of gold_block (643), iron_block
(644), bricks (645), bookshelf (646), diamond_block (648), or
deepslate_diamond_ore (649) has a props arm either. Consequences
beyond mossy's: metal/diamond blocks are hand-harvestable with
blast 0 and map 0 (MC: iron-tier/stone-tier gates, blast 6,
map 30/6/28 [verify values from the wave-23 script intent]);
bricks blast 0/map 0/no gate (MC 6/45/any-pickaxe); bookshelf
blast 0/map 0 (MC 1.5/13; its 3-book loot survives because that
lives in the items loot arm, not props); **deepslate diamond ore
drops itself** (generic key-split drop) instead of a diamond,
blast 0/map 0/no iron gate — the worst of the batch, a silent
loot identity break. The wave-23 report and commit message
state tiers/gates as landed; they are not. Whoever restores the
arms should correct the report or supersede it in the fixing
commit message, and the fix must land as one batch — restoring
mossy alone leaves six siblings wrong.

### 3.3 The anchor-collision class

This is the third script-anchor failure (wave-12 item rows,
pack-manifest substring, now region replacement). The shared
shape: a script edits by textual anchor, a later script's region
or substring silently includes/excludes the earlier edit, and
green tests prove nothing because the affected rows have no
pins. The class fix is not more careful scripts; it is a guard
test that makes a missing props arm loud — e.g. assert every
opaque-cube def whose key is in a stone/metal family list has
blast > 0 and map ≠ 0, or simpler and stronger: a table pinning
(blast, map, tier, gate) for every state ≥ 599 added by cube
batches, extended in the same commit that adds the batch. A
blanket "all cubes blast > 0" guard would false-positive on
legitimate 0-blast cubes (leaves are 0.2, sponge 0.6 — actually
few true zeros; glass 0.3), so the pin table is the safer form.

## 4. Dependency-ordered plan

1. **Restore the seven wave-23 props arms** (643–649) in
   `apply_minecraft_props`, mossy cloned from cobblestone
   (blast 6.0, map 11, tier Wood, gate true, explicit sound
   Stone + drop self). Owning crate: `zc-registry`. No state,
   tile, or item changes. Correct the wave-23 report claim in
   the commit body.
2. **Pin tests** (§5) in the same commit, including the batch
   pin table from §3.3 so the next region replacement fails
   loudly instead of shipping.
3. **Survival source, cheapest first:** pull **moss block**
   forward as a cube (0.1/0.1, hoe, map 19 [verify], Faithful
   tile exists) *only together with* a source for it — a
   creative-only moss block just moves the dead end one step.
   Real sources are lush caves (generation), wandering-trader
   trade (villager system), or bone-meal spread (use-on-block
   seam + spread rules). **Vine** is the other ingredient and
   the harder block (5-face connection states, shears-only
   loot, climbable, spread) — its own analysis/wave. Until one
   lands, land neither recipe; record both as ready-to-encode
   (`needs_table: false`, shapeless 1+1). Do not substitute a
   fake ingredient (e.g. leaves) to close the loop early.
4. **Generation** with structures: dungeon floors and jungle
   pyramid palette are the canonical mossy placements; forest
   rocks need old-growth taiga biome. All structure-wave scope;
   palette entries can name 647 today so the structure wave
   does not rediscover it.
5. **Family shapes + stonecutter** when connection geometry
   lands: slab/stairs/wall states, crafting shapes from §1.4,
   stonecutter 1→2/1/1. Mossy is a plain consumer; no
   mossy-specific geometry.
6. **Smithing** wild-trim duplication with the template system;
   recipe pattern already dump-pinned in §1.4.

## 5. Test pins (write with step 1–2)

- Props exact: blast 6.0, map 11, sound Stone, tier Wood,
  `requires_correct_tool`, drop `zc:mossy_cobblestone`,
  flammability 0/0, spawn surface true.
- Anti-clone pins: map == 11 (not a green/plant colour);
  golden pickaxe **harvests** (5 ticks, drop) — distinguishes
  the any-pickaxe gate from lapis's stone-tier gate where gold
  is refused; wooden pickaxe 30 ticks + drop; hand 200 ticks
  by formula (MC ~201 with rounding — pin ours, note delta)
  and **no drop**; axe/shovel/hoe no drop.
- Sibling batch pins for 643–646, 648–649 (blast/map/tier/gate
  each), including deepslate diamond ore drop ==
  `zc:diamond` and hand-mining it drops nothing.
- Guard: pin table over cube-batch states (§3.3); a deleted arm
  must fail a test, not just change behaviour.
- Recipe readiness (when ingredients land): both shapeless
  recipes craft off-table (`craft_first(false)`), exact
  ingredient identity (cobblestone, not mossy/stone
  substitutes), result count 1.
- Tile: 185 all six faces, both packs present (pack test
  already covers registration count).

## 6. Owner questions

1. `--` after arm restore + pins at family criteria (recipe/
   generation/shapes as named deferrals), or held until a
   survival source (moss/vine/structures) lands? Decide once
   for the wave-23 batch; mossy's loop is more identity-bearing
   than bricks', less than bookshelf's enchanting role.
2. Moss block pull-forward: land the cube early as a
   creative/decorative block (recipe still blocked on its own
   source), or wait and land cube+source+recipe together?
   Recommend together — an inert moss block invites the same
   "landed" overclaim as wave 23.
3. Accept Wiki map 11 / basedrum [verify] now, or fold into a
   Mojang data pull (map colours + instruments for all landed
   blocks) before the note-block wave?

## 7. Uncertainties flagged, not asserted

- Note-block instrument basedrum: stone-family inference, Wiki
  table not directly read for this block.
- Generation list (structures/biomes) is Wiki prose; exact
  palettes/probabilities (dungeon floor mix ratio, boulder
  size) need structure data, none asserted here.
- Hand-mining tick count: Minecraft 10.05 s includes its
  rounding; our formula yields exactly 200 ticks. Pin ours,
  do not claim tick-parity on the incorrect-tool path.
- Sibling map values in §3.2 (gold 30, iron 6, bricks 45,
  diamond 28) are from the wave-23 batch intent, not
  re-verified against Wiki in this analysis.
- Infested-mossy-cobblestone absence inferred from BLOCK-LIST
  contents + family knowledge; verify at the infested wave.
