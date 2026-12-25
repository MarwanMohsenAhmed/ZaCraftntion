# gold_block — deep analysis and exact-parity plan

Block: `minecraft:gold_block` ("Block of Gold") →
ZaCraftntion `zc:gold_block`, state **643**, tile **181**.
Analysed at HEAD `eb86a86` (registry 650 states, tiles 188/256).
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(read directly), Minecraft Wiki `Block of Gold` infobox and
breaking/beacon/note-block/piglin sections. Conflict order:
official > structured dump > Wiki. The dump has no map colours,
instruments or tags, so those are Wiki-sourced and flagged.

## 0. Verdict in one paragraph

**The wave-23 props arm is not in the tree, so the block runs on
schema defaults and four identity fields are silently wrong.**
State 643 exists as an opaque pickaxe cube (hardness 3.0) with
the Faithful tile in both packs, a stack-64 item, and both
9-ingot recipes — but `apply_minecraft_props` has **no
`zc:gold_block` arm at all** (nor arms for its wave-23 siblings
iron_block/bricks/bookshelf/mossy_cobblestone/diamond_block/
deepslate_diamond_ore). The arm was evidently deleted when the
flower-audit script replaced the whole region between the
dandelion arm and the oak-log arm, which is where the cube
adder had inserted the wave-23 arms; the wave-23 report's
"tiers" claim therefore never landed, and no test names the
block, so it shipped green. Consequences today: **no harvest
gate** (bare hand breaks it in 90 ticks *and it drops itself*;
Minecraft: 300 ticks, no drop — iron pickaxe or better
required), **blast resistance 0.0** instead of 6.0 (any TNT
deletes it), **map colour 0 NONE** instead of 30 GOLD, and
**stone sound** instead of metal. The fix is one XS props arm
— but it must restore all seven wave-23 arms, not just gold,
and add the pin tests whose absence let a whole batch vanish.
Beyond the row: gold block **is** a beacon base
(`beacon_base_blocks` tag; the set is iron/gold/diamond/
emerald/netherite — lapis excluded, see lapis_block.md), its
note-block instrument is **bell** (not derivable from the metal
sound), piglins are distracted by the dropped item and enraged
by breaking it nearby (`guarded_by_piglins`), and it generates
in ocean monuments (8 in the central room), ruined portals and
bastion remnants. None of those consumers exist. The survival
source chain is also open at the ingot: raw gold and gold
nuggets exist, but there is no furnace smelting and not even
the representable-today 9-nuggets → ingot recipe, so the block
is creative-fed. `--` after the arm + pins land, with
beacon/piglin/structures/instrument as recorded deferrals —
or held until smelting closes the ingot loop (owner Q1).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 and 1.21.11 identical): block id 174
(26.1) / 173 (1.21.11), single state, no properties, item id
92, hardness **3.0**, blast resistance **6.0**, filterLight
**15** (fully opaque), emitLight 0, stack 64, full-block
bounding box, drops itself (item 92). Harvest tools in the
dump are exactly **iron, diamond and netherite pickaxes** —
this is a `needs_iron_tool` block. Wooden, stone, copper and
golden pickaxes all break it slowly and drop nothing; the
golden pickaxe is the sharpest anti-clone pin (fastest tool,
wood tier, refused — same shape as lapis, one tier higher).

Wiki infobox: renewable yes, luminous no, transparent no,
flammable no, does not catch fire from lava, **map colour
30 GOLD** (rgb 250,238,77), note-block instrument **bell**,
sound type metal (`block.metal.*`, pitch-shifted 1.2/1.5 in
JE — a per-block pitch the current `SoundGroup` cannot
express; recorded, not blocking). Tags (Wiki data values):
`mineable/pickaxe`, `needs_iron_tool`, `beacon_base_blocks`,
`guarded_by_piglins`.

Identity facts a clone gets wrong:

1. **Iron tier, not stone.** Iron block and lapis block are
   stone-tier; gold and diamond blocks are iron-tier. A
   "storage blocks are stone-tier" family derivation is wrong
   in both directions within the same wave.
2. **Map 30 GOLD is a dedicated entry**, shared with raw gold
   block and gold ore forms — not COLOR_YELLOW (18, sponge/
   yellow wool). The wave-23 script had 30 right; it just
   never survived to HEAD.
3. **Bell instrument, metal sound.** Instrument and sound
   group are independent axes (lapis: stone sound, harp).
   Raw gold block is bass drum; only the refined block is
   bell. Deriving either from the other, or from "gold", fails.
4. **Beacon base yes; lapis no.** The valid set is exactly
   {iron, gold, diamond, emerald, netherite} blocks. It must
   land as an explicit set/tag when the beacon does, never as
   "storage block" derivation (lapis_block.md §1.1).

### 1.2 Breaking and drops

Hardness 3.0, iron pickaxe or better for the drop; always
drops **itself**, never loose ingots. Fortune/Silk change
nothing. Wiki breaking times vs our formula
`ceil(hardness × factor / speed)`, factor 30 harvestable /
100 not:

| Tool | Speed | Harvests | MC time | Ticks (formula) |
|---|---:|---|---:|---:|
| Hand | 1 | no | 15 s | 300 |
| Wooden pickaxe | 2 | no | 7.5 s | 150 |
| Stone pickaxe | 4 | no | 3.75 s | 75 |
| Copper pickaxe | 5 | no | 3 s | 60 |
| Golden pickaxe | 12 | no (wood tier) | 1.25 s | 25 |
| Iron pickaxe | 6 | yes | 0.75 s | 15 |
| Diamond pickaxe | 8 | yes | 0.6 s | 12 |
| Netherite pickaxe | 9 | yes | 0.5 s | 10 |

Copper/netherite pickaxes don't exist as items yet; the rest
are live once the gate exists. Explosion: blast 6.0, drop
decay 1/power is the shared explosion deferral. Piston push
normal, friction 0.6, mobs spawn on it, blocks sight/light.

### 1.3 Recipes (dump-verified by direct read)

- **Craft**: shaped 3×3, nine `gold_ingot` → one
  `gold_block`. Table-only by shape.
- **Uncraft**: shapeless, one `gold_block` → **nine**
  `gold_ingot`. Inventory-legal.
- Adjacent, also dump-verified and currently missing here:
  nine `gold_nugget` → one `gold_ingot` (shaped 3×3) and
  one `gold_ingot` → nine `gold_nugget` (shapeless). Both
  are representable in today's recipe schema and matter
  because nether gold ore already drops nuggets — they are
  the only survival path to an ingot that doesn't need the
  furnace. No other recipe consumes the block.

### 1.4 Beacon base

Gold blocks form any layer of a beacon pyramid (3×3, 5×5,
7×7, 9×9 layers for levels 1–4), freely mixed with iron,
emerald, diamond and netherite blocks; the beacon checks
the `beacon_base_blocks` tag per cell, so a mixed pyramid
is fully valid and a lapis/coal/copper layer is fully
invalid. The payment item (iron/gold ingot, diamond,
emerald, netherite ingot) is a separate slot — the block
itself is never consumed. No beacon block, beam, effects,
or pyramid validation exists here; when it lands, the base
set is data (explicit five-key set), with lapis as the
negative pin.

### 1.5 Piglins, generation, other consumers

- **Piglins**: a dropped gold block item distracts piglins
  (run to it, inspect ~6 s JE, pick up), and breaking a
  placed gold block near piglins enrages them
  (`guarded_by_piglins`, shared with gold ore/block forms
  and gilded blackstone). Needs piglin AI + break-event
  attribution + Nether; none exist. The item-distraction
  half also needs item-entity "admired item" data keyed by
  item, not block — gold ingot/nugget/block share it.
- **Generation**: ocean monument central room (8 blocks
  encased in dark prismarine), ruined portals (small
  counts), bastion remnants (placed + treasure/bridge
  chests). No structures, no Nether, no dark prismarine.
- **Note block**: bell (above). No instrument field on
  `BlockProps` yet (note_block.md plan owns it).
- Not a fuel, not compostable, no dye/stew identity — the
  negatives are clean.

## 2. Current ZaCraftntion behaviour

At HEAD `eb86a86`:

- **State 643** `opaque_cube("zc:gold_block", 3.0,
  ToolTag::Pickaxe)` (builtin.rs:2176), const `GOLD_BLOCK`,
  tile **181** Faithful both packs, item `block_item`
  stack 64, recipes 9 ingots → block (table) and block →
  9 ingots (anywhere) in zc-items. Those parts are exact.
- **No props arm.** `apply_minecraft_props` has no
  `zc:gold_block` match arm, so the block keeps
  `BlockProps::DEFAULT` plus shape-derived defaults:
  blast **0.0**, map **0**, sound **Stone**, tool_tier
  **None**, requires_correct_tool **false**. Drop defaults
  to the base key (correct by luck), spawn_surface and
  sight_opaque derive correctly from the opaque cube.
  Root cause: the flower-audit replacement spanned from
  the first flower arm to the oak-log arm, deleting every
  arm the cube adder had inserted in between — all seven
  wave-23 blocks (gold/iron/bricks/bookshelf/mossy/
  diamond/deepslate-diamond-ore) lost blast/map/sound/
  tier/gate in one edit. Bookshelf's 3-book loot survived
  only because it lives in the items loot arm. The wave-23
  report and commit message claim tiers landed; they did
  not. This is the same silent-loss class as the wave-12
  item rows and the pack-manifest substring bug: a scripted
  region edit with no per-block assertion afterwards.
- **Mining consequence**: `can_harvest` short-circuits true
  (no gate), so hand mines in `ceil(3×30/1)` = 90 ticks
  and drops the block; stone/wood/golden pickaxes also
  drop it. Minecraft: 300/150/75/25 ticks, no drop.
- **Explosion consequence**: blast 0.0 vs 6.0 — TNT that
  Minecraft gold shrugs off at distance deletes it, and
  the destructibility test sees a softer block than stone.
- **No tests name gold_block** (grep over test files: zero),
  which is how a deleted arm stayed green through
  fmt/clippy/full tests.
- **Source chain open**: `zc:gold_ingot` item exists but
  nothing produces it in survival — gold ore drops raw
  gold (no furnace to smelt it), nether gold ore drops
  nuggets (no 9-nugget recipe), no trades/structures.
  The block is creative/`/give`-fed; uncrafting it is
  currently the only ingot source, a closed loop of one.
- **Consumers absent**: no beacon (no base-set data
  anywhere), no piglins/Nether, no structures, no
  instrument field, no audio consumer for the metal sound
  even once the arm is restored.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Props arm missing: no iron-tier gate (hand drops it in 90t vs MC 300t/no-drop), blast 0 vs 6, map 0 vs 30 GOLD, stone vs metal sound. Same deletion hit all 7 wave-23 blocks | **High (live bug)** | XS arm ×7 + pins |
| 2 | No pin tests for any wave-23 block; scripted region edits can silently delete arms again | High (class) | S: per-block props assertions + guard that every BUILTIN_DEFS key matches a props arm or an explicit default allowlist |
| 3 | Ingot unobtainable in survival: no smelting, no 9-nugget → ingot / ingot → 9-nugget recipes (representable today) | Medium | XS recipes now; furnace wave for raw gold |
| 4 | Beacon absent; base set {iron,gold,diamond,emerald,netherite} not represented — family derivation would wrongly include lapis | Medium (future silent bug) | XS data with beacon wave |
| 5 | Bell instrument not represented (no `instrument` field; raw gold = bass drum negative) | Low | With note-block wave |
| 6 | Piglin distraction/anger (`guarded_by_piglins`) absent; needs piglin AI, admired-item data, break attribution, Nether | Low (deferred system) | L, own wave |
| 7 | Generation absent: ocean monument 8-block core, ruined portals, bastions | Low (deferred) | Structures wave |
| 8 | Metal sound pitch (1.2/1.5) not expressible in SoundGroup; no audio consumer at all | Low | Audio wave |
| 9 | Explosion drop decay 1/power (shared) | Low | Explosion parity wave |

## 4. Dependency-ordered plan

1. **Restore the seven wave-23 props arms** in one commit,
   values from the wave-23 script + tier pass: gold
   blast 6/map 30/Metal/Iron-tier/gate; iron 6/6/Metal/
   Stone/gate; bricks 6/45/Stone/Wood/gate; bookshelf
   1.5/13/Wood (drop via loot arm already); mossy
   cobblestone 6/11/Stone/Wood/gate; diamond 6/28/Metal/
   Iron/gate; deepslate diamond ore 3/59/Deepslate/Iron/
   gate/drop diamond. (Sibling analyses should re-verify
   each value; gold's are verified in §1.) Correct the
   wave-23 report with an erratum line rather than
   rewriting history.
2. **Pin tests + arm-coverage guard**: assert gold props
   exactly (blast 6, map 30, Metal, Iron, gate true);
   mining rows hand 300/no-drop, stone 75/no-drop, golden
   25/no-drop, iron 15/drop; round-trip 9 ingots ↔ block
   lossless. Guard: every builtin key either matches a
   props arm or is on a reviewed default-allowlist — the
   class fix for region-edit deletions, sibling to the
   item-row guard from wave 16.
3. **Nugget recipes** (9 nuggets → ingot, ingot → 9
   nuggets) so nether gold ore closes a survival loop to
   the block before the furnace exists.
4. **Furnace wave** (shared): raw gold → ingot (+XP),
   closing the overworld source chain.
5. **Beacon wave**: explicit base set as data, lapis
   negative pin, mixed-pyramid acceptance test.
6. **Note-block wave**: `instrument` field, gold = bell,
   raw gold = bass drum, lapis = harp pins together.
7. **Piglin/Nether + structures waves**: admired-item
   distraction, guarded-block anger, monument/portal/
   bastion generation.

## 5. Test pins (write with step 1–2)

- Props exact: hardness 3.0, blast 6.0, map 30, sound
  Metal, tier Iron, requires_correct_tool, drop self,
  opacity 15, stack 64, fuel 0.
- Mining: hand 300 ticks no drop; wooden 150 no; stone
  75 no; golden 25 no (anti-clone vs lapis stone gate and
  vs iron block stone gate — same wave, different tier);
  iron 15 drop; diamond 12 drop.
- Recipes: 9 ingots at table → 1 block; block anywhere →
  9 ingots; 8 ingots refuse; round-trip lossless;
  craft-priority note (9 ingots + 1 block at a table
  crafts a block first — shared one-key deviation).
- Tile 181 present in both packs; pack replaced-count
  guard already covers registration.
- Future-consumer pins recorded for their waves: beacon
  pyramid all-gold and mixed gold/iron valid, lapis layer
  invalid; note block on gold = bell, on raw gold = bass
  drum; piglin admires dropped item, anger on break.

## 6. Owner questions

1. `--` after arm restore + pins + nugget recipes
   (recommended; beacon/piglin/structures/instrument as
   named deferrals), or held until furnace smelting
   closes the raw-gold loop?
2. Arm-coverage guard shape: explicit default-allowlist
   test (recommended) vs making `apply_minecraft_props`
   exhaustive-by-construction (bigger refactor)?
3. Erratum to wave-23 report in the restore commit
   (recommended) vs silent fix?

## 7. Uncertainties

- Map 30 GOLD, bell instrument, metal sound and the two
  tags are Wiki-sourced (dump carries none of them);
  consistent across Wiki infobox/data-values, low risk,
  re-verify in a Mojang data pull.
- Piglin inspect duration 6 s is JE Wiki prose; exact
  anger radius/duration needs decompiled data in the
  piglin wave — not asserted beyond existence.
- Ocean monument 8-block core is Wiki prose; exact
  placement waits for structure data.
- Whether the arm deletion happened exactly as §2
  reconstructs (flower region replace) is inferred from
  arm positions and the surviving loot arm; the fact of
  absence at HEAD is grep-verified.
