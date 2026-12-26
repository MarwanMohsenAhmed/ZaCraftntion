# wither_skeleton_skull — deep analysis and exact-parity plan

Status: studied only; **absent entirely** from ZaCraftntion (no states,
item, tiles, behaviour, or entity). Java Edition is the target unless
stated. Sources: PrismarineJS minecraft-data 26.1 and 1.21.11
`blocks.json` / `items.json` (local `~/workspace/minecraft-data-ref/`),
Minecraft Wiki "Wither Skeleton Skull" and "Head" (accessed
2026-12-26), and the current ZaCraftntion code cited inline. No ids
are claimed; allocation below is counts only, for the parent to
serialise.

## 0. Verdict in one paragraph

The wither skeleton skull is **not a cube and not really a decoration
first** — it is the wither-summoning keystone that happens to be
placeable, wearable, and note-block-active. Minecraft splits it across
**two blocks**: `wither_skeleton_skull` (floor form, 32 states =
`powered` × `rotation` 0–15) and `wither_skeleton_wall_skull` (wall
form, 8 states = `facing` × `powered`), sharing one stack-64 item.
ZaCraftntion has none of it: `grep -rin skull crates/` finds only the
wither rose and comments, `EntityKind` is pig/zombie/villager
(`crates/zc-entities/src/types.rs:36`), there is no armour/head slot,
no wither, no wither skeleton, no charged creeper, and the note block
is an inert single state (603, see `note_block.md`). Landing an inert
cube with a stretched tile would fake parity in exactly the
candle/lever class Marwan already rejected. The honest landing is one
**head-family wave** (all seven heads share placement, model, powered
tracking, and loot plumbing; only this one additionally feeds the
wither structure check), sequenced after the multi-box model system
and the immediate neighbour-update seam. `--` must wait for placement
in both forms, the wither summon, and a survival drop source.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:wither_skeleton_skull` block + item; wall form `minecraft:wither_skeleton_wall_skull` (no item) | data (26.1 blocks 455/456, item 1235) |
| Block states | floor **32** = `powered` bool × `rotation` 0–15; wall **8** = `facing` N/S/W/E × `powered` | data, identical shape in 1.21.11 (blocks 453/454) |
| Default state | `powered=false, rotation=0` (floor); `facing=north, powered=false` (wall) [verify default-state bit order in dump] | data |
| Hardness / blast resistance | **1.0 / 1.0** both forms | data + Wiki |
| Tool | **no tool accelerates breaking**; any item or hand harvests, always drops itself | Wiki |
| Breaking time | 1.5 s by hand and with every tool (hardness 1.0, no effective tool: `ceil(1.0*30/1)` = 30 ticks) | Wiki + formula |
| Light | emission 0, `filterLight = 0`, transparent (non-occluding) | data |
| Map colour | [verify — not in dump; do not guess] | — |
| Sound type | **stone** (explicitly not bone; Mojang marked WAI) | Wiki |
| Note-block instrument | `wither_skeleton` (mob ambient rattle) when placed **above** a note block | Wiki; `note_block.md` §1.2 |
| Rarity | Rare (item) | Wiki |
| Push reaction | **Destroy** — piston push breaks it off as an item; sticky piston cannot pull it | Wiki |
| Fluid contact | flowing water/lava contact breaks it off as an item | Wiki ("Head") |
| Explosion | **always drops itself** (no 1/power decay) | Wiki |
| Flammable | no [verify ignite/burn odds are 0/0] | general rules |
| Block entity | yes in vanilla (skull BE stores type/owner data; for mob skulls effectively inert payload) | Wiki |
| Renewable | yes, via wither skeleton drops | Wiki |

Silk Touch and Fortune change nothing about the block drop: it is
always exactly one skull item, from either form, powered or not.

### 1.2 Placement: two forms, sixteen rotations

- Clicking the **top face** of a block (or any placement that lands on
  a horizontal surface) places the floor form; clicking a **side
  face** places the wall form facing away from that wall. The item is
  one; the clicked face chooses the block — the same clicked-face
  seam logs already use for axis (`crates/zc-sim/src/interaction.rs:119`)
  but extended to choose between two block families, which no current
  placement rule does.
- Floor rotation is **16 directions** (22.5° steps, sign-style),
  derived from the placer's yaw at placement, snapped to the nearest
  sixteenth. It is not a 4-way facing and not free rotation.
- Wall form has only the 4 cardinal facings, pointing out from the
  supporting wall.
- Support: the skull needs a supporting block — floor form on a
  surface below, wall form against the wall behind it. Removing the
  support pops it as an item [verify exact sturdy-face requirement:
  full face vs any solid]. It cannot be placed floating, and
  placement against a ceiling is refused (no ceiling form exists).
- Model: a small centred skull box (roughly 8×8×8 px class) sitting
  on the floor / against the wall, rendered from the **entity**
  texture (`entity/skeleton/wither_skeleton.png` head region), not a
  block tile. Exact extents and UV regions [verify against Mojang
  model]; do not stretch a block tile over an inset box.
- Collision/outline is the small skull box, not the full cell;
  entities can stand in the same cell space around it [verify
  collision vs outline split].

### 1.3 `powered` state

- Both forms carry `powered`, mirroring whether the skull cell is
  receiving redstone power. For the wither skeleton skull itself,
  powering does **nothing visible** — no animation (unlike dragon
  head mouth and piglin head ears, which animate while powered), no
  sound, no signal output. The state exists because the head family
  shares the property.
- It must still track power exactly: a stale `powered` bit is
  observable via debug/F3-equivalent and via observer-style update
  detection, and the family wave will be wrong for dragon/piglin if
  the tracking seam is skipped here.
- The skull is **not** a redstone conductor (transparent, filterLight
  0) and emits no signal of its own.

### 1.4 The wither summon (the identity)

- Structure: 4 soul sand **or soul soil** (mixable [verify mixed T])
  in a T — vertical (3 tall + arms) or horizontal — plus **3 wither
  skeleton skulls** on the three top/arm positions. The T may be
  built in any orientation; the **last block placed must be one of
  the three skulls** — completing the T under pre-placed skulls does
  not summon.
- On completion the 7 structure blocks are consumed and the wither
  spawns at the structure centre with its spawn sequence (invulnerable
  charge-up, then explosion). Soul sand/soil rows already landed
  (675 / wave 39) and their analyses pin the base-block side
  (`soul_sand.md` §1.4, `soul_soil.md` gap 4); the skull is the
  missing trigger half.
- Only the floor form participates (skulls sit on top of the T arms);
  wall-form skulls never count. Rotation of the three skulls is
  irrelevant to the match.
- This needs an **edit-application pattern hook**: after a skull
  placement edit lands, test the candidate T configurations around
  the placed cell and, on match, replace structure with air + spawn
  intent. Behaviour currently cannot spawn entities (no
  behaviour↔entity seam; see `trial_spawner.md` gap 2) and there is
  no wither entity, boss bar, wither effect, or nether star.

### 1.5 Obtaining (survival source)

- **Mob drop**: a wither skeleton killed by a player or tamed wolf
  drops a skull at **2.5%**, +1% per Looting level in Java (3.5 /
  4.5 / **5.5%** at Looting III). Bedrock's +2%/level (8.5%) is a
  clone trap — do not use it. Kills not credited to player/wolf do
  not roll.
- **Charged creeper**: a wither skeleton killed by a charged
  creeper's explosion **always** drops its skull. Java caps this at
  **one head per explosion** — if the blast kills several
  head-dropping mobs, one is chosen at random; Bedrock drops all
  (clone trap). The charged creeper itself never drops a head.
- No crafting recipe, no structure loot, no trade. Without the
  wither skeleton mob (Nether fortress spawning) the skull is
  creative-only, and with it the entire wither → nether star →
  beacon chain is creative-only too (`beacon.md` gap 5).

### 1.6 Wearing it

- The item equips in the **head slot** (dump: `equippable` +
  `vanishing` enchant categories; enchantable only via anvil —
  Binding Curse / Vanishing Curse class).
- Wearing a wither skeleton skull does **not** halve wither skeleton
  detection range — the disguise rule applies to skeleton (not
  wither skeleton), zombie, creeper, and piglin heads at 50% range;
  this skull is the explicit exception. (Newer locator-bar hiding
  [verify version scope] is out of scope until that system exists.)
- No armour value, no durability.

### 1.7 Note block interaction

- Placed **directly above** a note block, activating the note block
  plays the wither skeleton ambient (rattle) sound instead of an
  instrument note; the block below the note block is irrelevant.
  This is the `instrument=wither_skeleton` state family in
  `note_block.md` — it needs the note-block state explosion, the
  instrument field, and licensed/original audio (Mojang samples must
  not be bundled, same constraint as note block instruments).

### 1.8 Negatives pinned (do not clone / do not invent)

- Not obtainable by smelting, stonecutting, or any recipe.
- Wall form has no item; breaking either form pays the one item.
- Powering it does not animate or sound (dragon/piglin only).
- Wearing it gives no disguise benefit against wither skeletons.
- A normal (uncharged) creeper, TNT, or any other explosion killing
  a wither skeleton does **not** guarantee the drop — only the 2.5%
  player/wolf roll and the charged-creeper rule exist.
- The wither boss itself never drops a skull (it drops a nether
  star); players and the ender dragon never drop heads to charged
  creepers.

## 2. Current ZaCraftntion behaviour

- **Absent entirely.** No `zc:wither_skeleton_skull` state, item, or
  tile; `docs/blocks/BLOCK-LIST.md:474` lists it unmarked, with the
  wall form at :475 as its own entry. Allocation needed: **40 states**
  (32 floor + 8 wall), **1 item**, **0 block tiles** — the model
  wants the entity head texture, and the Faithful sparse clones here
  contain only `textures/block/` (no `entity/` tree), so even the
  texture source is not yet in tree. A block-tile approximation
  would be a labelled deviation, not parity.
- **No mob**: `EntityKind` is pig/zombie/villager/item-drop/
  falling-block (`crates/zc-entities/src/types.rs:36`); no skeleton,
  wither skeleton, creeper (charged or otherwise), wolf, or wither.
  No Nether dimension or fortress generation to spawn one in.
- **No head slot**: no armour/equipment system at all; `ItemStack`
  carries no enchantment payload, so even the anvil-only curses are
  unrepresentable (shared per-stack wall, see `grindstone.md`).
- **Placement seam is close but insufficient**: `try_place`
  (`crates/zc-sim/src/interaction.rs:70`) already reads `hit.face`
  for log axis and refuses unsupported saplings/plants/wheat, but it
  cannot (a) choose between two block families by clicked face,
  (b) derive a 16-step rotation from player yaw — `facing_from_look`
  is dominant-axis 6-way only, or (c) run a post-placement structure
  pattern check. There is no use-on-block seam; the lever toggle is
  still hard-coded.
- **Model/geometry**: meshing has single-box `NonFull` extents with a
  centred fallback (`crates/zc-meshing/src/mesher.rs:62-78`) and
  stretched UVs — the lever/lantern approximation class. A skull
  needs the multi-box model system (per-part boxes, cropped UVs,
  22.5° rotation for floor form) shared with candle/stairs/door;
  physics extents are a second duplicated table that must move in
  lockstep.
- **`powered` tracking**: redstone power queries exist
  (`is_neighbor_powering`, `crates/zc-behavior/src/redstone.rs:141`)
  but neighbour notification is schedule-only — there is no immediate
  update seam to flip the `powered` bit the tick power changes (the
  shared seam sponge/dispenser/note-block/copper-bulb wait on).
- **Piston/fluid pop**: `PushReaction::Destroy` classification exists
  (`crates/zc-behavior/src/piston.rs:98`) but the pop path is
  lootless — `outcome.drops` is only fed by sapling/plant pops, so a
  pushed skull would vanish instead of dropping (shared gap with
  melon/sugar cane). Fluid-contact pop likewise has no drop channel.
- **Explosion drop**: TNT explosion is a radius-4 sphere destroying
  blast < 100 with **no block drops at all**
  (`crates/zc-behavior/src/tnt.rs:85-235`); the always-drops rule
  needs the explosion loot channel plus a per-block always-drop flag.
- **Note block**: inert state 603; no instrument field, no audio
  engine (`note_block.md`).
- Soul sand (675) and soul soil (827) base blocks exist, so the
  wither structure's base half is ready and waiting on this block
  plus the entity seam.

## 3. Gap table

| # | Gap | Size | Blocked on |
|---|---|---|---|
| 1 | 40 states + 1 item + entity-texture model (floor 16-rotation, wall 4-facing) | M | multi-box model wave; Faithful entity textures not in tree |
| 2 | Clicked-face form selection + yaw→rotation16 + support pop with drop | M | placement seam extension; loot-roll/pop drop channel |
| 3 | `powered` bit tracking both forms | S | immediate neighbour-update seam |
| 4 | Wither summon pattern check + structure consumption + spawn | L | behaviour↔entity seam; wither entity/effect/boss; edit-application hook |
| 5 | Survival source: wither skeleton mob + 2.5% (+Looting) drop; charged-creeper guaranteed drop, 1-per-explosion cap | L | Nether/fortress, mob roster, loot tables, enchantments, lightning/charged state |
| 6 | Head-slot equipping (no disguise benefit — pin the negative) | M | armour/equipment system; per-stack payload for curses |
| 7 | Note-block ambient sound above note block | M | note-block states + instrument field + audio licensing |
| 8 | Piston/fluid pop drops item; explosion always drops | S | pop/explosion loot channels (shared) |

## 4. Dependency-ordered plan

1. **Head-family descriptor** (registry): one table for all seven
   heads — floor/wall state ranges, item key, model/texture key,
   note instrument, disguise target (none for this skull). Allocate
   this skull's 40 states + 1 item as a family row, never as a
   one-off cube. Props: hardness/blast 1.0/1.0, `ToolTag::None`
   (no tool accelerates), opacity 0, `PushReaction::Destroy`,
   stone sound, self-drop.
2. **Model**: multi-box skull geometry with cropped entity-texture
   UVs; floor rotation in 22.5° steps, wall form offset against the
   support. Source the Faithful entity texture (sparse clone needs
   the `entity/` tree added) under the same Faithful license terms;
   no Mojang texture. Meshing + physics extents in lockstep.
3. **Placement**: extend `try_place` — clicked top face → floor form
   with `rotation` from player yaw snapped to 16; clicked side face
   → wall form facing outward; ceiling refused; support required,
   support loss pops with item drop via `outcome.drops`.
4. **`powered` tracking** on the immediate neighbour-update seam when
   it lands (shared proving case with copper bulb / note block);
   until then, do not fake it with delay-1 scheduling — label the
   deviation if rows land early.
5. **Pop/explosion loot**: piston push, fluid contact, and explosion
   destruction all pay exactly one skull item (always-drop flag in
   the explosion loot channel).
6. **Wither summon**: post-placement pattern hook testing all T
   orientations (vertical/horizontal, soul sand/soil mixed) with the
   placed skull as a required last piece; on match consume 7 blocks
   and emit a wither spawn intent through the behaviour↔entity seam.
   Acceptance: pre-placed skulls + T completed last does **not**
   summon; wall-form skulls never match; rotation irrelevant.
7. **Survival source**: wither skeleton mob (fortress spawning,
   wither-effect melee) with loot-table drop 2.5% + 1%/Looting on
   player/wolf-credited kills; charged-creeper kill guarantees the
   drop with the Java one-head-per-explosion random cap.
8. **Consumers**: head-slot equipping (pin no-disguise negative),
   note-block `wither_skeleton` instrument, anvil curses once
   per-stack payload exists.

## 5. Owner questions

- Land the head family rows + placement before the wither exists
  (creative decoration, labelled), or hold until summon + mob make
  it survival-real? Recommendation: family wave after multi-box
  models; wither summon as its own wave with the entity seam.
- `--` criteria: recommended after both placement forms + powered
  tracking + pop/explosion drops + wither summon + survival drop
  source; wearing/note-block as named deferrals if armour/audio lag.
- Entity-texture sourcing: extend the Faithful sparse clones to the
  `entity/` tree for all mob heads (and future mob models), or keep
  block-only and approximate? Recommendation: extend — heads are
  the first of many entity-textured blocks.
