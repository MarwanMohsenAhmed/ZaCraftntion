# melon — deep analysis and exact-parity plan

Block: `minecraft:melon` → ZaCraftntion `zc:melon`, state **678**
(single state), tiles **211/212** (`melon_top` / `melon_side`,
Faithful 32x + 64x both bundled). Analysed at HEAD `1c3191b`
(landed wave 26, `bc1671e`). Sources: PrismarineJS minecraft-data
26.1 + 1.21.11 local dumps (read directly), Minecraft Wiki
`Melon` / `Melon Seeds` / pumpkin-and-melon farming tutorial.
Conflict order: official > structured dump > Wiki. The dump
encodes no loot probabilities, map colour, compost chance, or
stem mechanics, so those are Wiki-sourced; constants not verified
against a decompiled pull are flagged.

## 0. Verdict in one paragraph

The static row landed exactly — hardness/blast **1.0/1.0**, axe
fastest with no harvest gate, map colour **19 COLOR_LIGHT_GREEN**,
wood sound, opaque full cube, stack-64 block item, Faithful
top/side tiles, and base loot **3–7 melon slices uniform** — but
the fruit is currently a dead-end decoration: **(1) a piston
pushes it intact** (push reaction defaults to Normal), where
Minecraft breaks it into 3–7 slices — the exact behaviour every
automatic melon farm is built on, and merely flipping the prop to
Destroy is not enough because the piston pop path drops nothing;
**(2) there is no way to grow one** — melon seeds, melon stem
(age 0–7) and attached stem (facing ×4) do not exist, so the
block is creative/crafted-only and the renewable food loop cannot
start; **(3) slices are inert** — `zc:melon_slice` is a plain
material with no food values (Minecraft: 2 hunger / 1.2
saturation [verify]), and none of the three recipes exist
(9 slices → melon, 1 slice → 1 seed, 8 gold nuggets + slice →
glistering melon slice); **(4) no natural generation** (jungle
patches, savanna-village piles/farms, woodland-mansion tillage
rooms). Fix order: piston-break with loot roll (XS data + shared
loot channel), the three recipes + seed item (XS), stem family
with the shared crop growth-points formula (M, family wave with
pumpkin), food values with the eating system, generation with
biomes/structures.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 / 1.21.11 identical shape): block id
361/360, **1 state** (no properties), hardness **1.0**, blast
resistance **1.0**, filterLight **15** (fully opaque), emitLight
0, bounding box `block` (full cube collision/outline), stack 64,
material `gourd;mineable/axe`, drops list names the melon_slice
item (a possible drop, not a self-drop). Wiki: map colour
**19 COLOR_LIGHT_GREEN**, note-block instrument **harp**
(default), sound type **wood** (`block.wood.*`), **not
flammable**, does not catch fire from lava, tags
`enderman_holdable`, `mineable/axe`, `sword_efficient`.
Renewable: yes.

Mining: any tool or hand harvests (no correct-tool gate); axe is
fastest (wooden axe 0.75 s, stone 0.4, iron 0.25, diamond/netherite
0.2, gold 0.15, hand 1.5); sword is second-fastest at 1.0 s but
takes **2 durability** per block (`sword_efficient`).

### 1.2 Loot

Breaking by hand, any tool, **or piston push** drops **3–7 melon
slices** (uniform, mean 5). **Silk Touch** drops the block
itself. **Fortune** raises the maximum (Fortune III mean 6.4314
[exact distribution verify against loot table before coding —
do not approximate as uniform 3–9]). Explosion drop decay
(1/power survival) applies as for other blocks. There is no XP.

### 1.3 Piston behaviour (identity)

A melon **breaks when pushed** by a piston, dropping its 3–7
slices; it cannot be pulled by a sticky piston. Push reaction is
Destroy. This is the harvesting mechanism of every automatic
melon/pumpkin farm (observer watches the stem/fruit cell, piston
breaks the fruit into a water stream). Same rule for pumpkin
(drops the block item) and carved pumpkin/jack o'lantern.

### 1.4 Farming — stem family (separate blocks, recorded here)

The fruit never grows on farmland; a **melon stem** does.
`melon_stem` has `age=0..7` (dump: 8 states, hardness/blast
0/0, transparent, filterLight 0); `attached_melon_stem` has
`facing` ×4 (4 states) and is the form a mature stem takes once
it has produced a fruit, curving toward it. Mechanics:

- Seeds plant only on farmland (use-on-block), stem grows on
  random ticks with the **same growth-points formula as wheat**
  (hydrated centre/neighbours, row-layout penalty), light ≥ 9
  at the stem [some sources say block above / 10 — verify
  against decompiled; wheat analysis records raw brightness].
- At age 7, a further successful growth roll attempts fruit:
  pick one of the four horizontal neighbours; if that cell is
  empty and the block beneath is dirt, coarse dirt, rooted
  dirt, grass block, farmland, podzol, mycelium, moss block,
  pale moss block, mud, muddy mangrove roots (dirt path also
  listed in tutorial [verify]), place the melon there — and
  **farmland beneath the fruit reverts to dirt**. If the chosen
  side is unsuitable the attempt fails that tick (it does not
  scan all four sides).
- The producing stem becomes attached (facing the fruit) and
  produces nothing more until that melon is harvested; a stem
  connects **only to fruit it produced** (Java) — a melon placed
  or grown adjacent to a different mature stem does not attach
  to it or block it. On harvest the stem reverts to mature
  unattached and can fruit again indefinitely.
- Bone meal advances stem age only; it never forces fruit.
- Stem loot: 0–3 seeds, chance rising with age (age 0 ≈ 81%
  nothing; exact table in loot data [verify]).
- Average fruit interval ≈ 272 s per stem under good
  conditions (tutorial figure, layout-dependent).

### 1.5 Recipes and item uses

- **9 melon slices → 1 melon** (3×3, storage/trade form).
- **1 melon slice → 1 melon seeds** (shapeless).
- **8 gold nuggets + 1 melon slice → glistering melon slice**
  (brewing: potion of healing; not edible itself).
- Melon slice is food: **2 hunger, 1.2 saturation** [verify],
  eaten in 1.6 s like most foods, stack 64.
- Composting: melon block **65%**, melon slice **50%** [verify],
  melon seeds **30%** chance to raise compost level by 1.
- Seeds also breed/lead chickens and speed baby growth, like
  other seeds.
- Trades: journeyman (level 3) farmer buys **4 melons for
  1 emerald** (stock 12); wandering trader sells melon seeds
  for 1 emerald. Seeds also in mineshaft/dungeon chest loot.
- An enderman holding a melon drops the block on death
  (`enderman_holdable`).

### 1.6 Natural generation

Jungle biome patches on grass; piles and some farm plots in
savanna villages; tillage (dual-stage farm) rooms in woodland
mansions (with stems). No other overworld source.

### 1.7 Explicit negatives

Not flammable and never catches from lava (do not sweep into a
plant flammability pass); no fuel value; not a beacon base;
instrument is harp despite wood sound (instrument must be data,
never derived from sound group); fruit placement has no support
requirement (it is a normal solid cube once placed/grown);
melon block itself is not edible.

## 2. Current ZaCraftntion behaviour

- `builtin.rs:344` `MELON = 678`, `opaque_cube("zc:melon", 1.0,
  ToolTag::Axe)` — hardness, opacity 15, full-cube shape and
  collision correct; no harvest gate set, so hand/any tool
  harvests, matching Minecraft.
- Props arm (`builtin.rs:3035`): blast 1.0, map 19, sound Wood,
  drop key `zc:melon_slice` — all exact. Everything else is
  `BlockProps::DEFAULT`: push **Normal** (wrong, §1.3),
  flammability 0/0 (correct), random_tick false (correct — the
  fruit itself never ticks), spawn_surface default.
- Tiles 211 top / 212 side wired for both Faithful packs;
  bottom face reuses top tile (correct, Minecraft uses the same
  end texture top and bottom).
- Items: `block_item("zc:melon", MELON)` stack 64;
  `material("zc:melon_slice")` with no food data (no food field
  exists on `ItemDef` at all). Loot arm `zc-items:728`:
  `3 + next_bounded(5)` slices — exact base distribution.
- No recipes mention melon or slices; no `zc:melon_seeds`,
  no glistering slice, no stem states, no generation, no
  composter, no enderman, no trades.
- Piston: `piston.rs` classifies by `props.push`; Normal →
  Movable, so a piston shoves the melon one cell intact and a
  sticky piston can pull it back. Even if the prop were Destroy
  today, the poppable path destroys to air **with no drops**
  (piston.rs comment: "popped to air (no drops)"), so the
  3–7 slice roll needs the shared loot-roll intent channel on
  `BehaviorOutcome` (same hole as plant support-pop loot and
  torch/lever piston drops).
- No tests name melon.

## 3. Gap table

| # | Gap | Severity | Notes |
|---|-----|----------|-------|
| 1 | Piston pushes melon intact; sticky pulls it | High (identity/farm automation) | Push Destroy + loot roll on pop; pumpkin/carved share |
| 2 | No seeds/stem/attached-stem — cannot grow | High (renewable loop) | Family wave with pumpkin; growth-points formula shared with wheat |
| 3 | Slice not food; no eating system values | Medium | 2 hunger / 1.2 sat [verify]; needs food field + use action |
| 4 | Three recipes missing (block, seeds, glistering) | Medium | All ingredients except seeds/glistering exist or land with gap 2 |
| 5 | No natural generation | Medium | Jungle biome + structures absent |
| 6 | Silk Touch / Fortune loot variants | Medium | Enchantment context absent globally |
| 7 | Sword-efficient mining (speed + 2 durability) | Low | No sword items / `ToolTag::Sword` yet |
| 8 | Compost 65% (block) / 50% / 30% | Low | No composter or compost field |
| 9 | Instrument harp, enderman-holdable, farmer trade | Low | No instrument field / enderman / trading |
| 10 | Explosion drop decay | Low | Shared explosion-parity work |

## 4. Plan (dependency order)

1. **XS data**: `p.push = PushReaction::Destroy` on melon (and
   pumpkin/carved pumpkin in the same commit — same rule).
   Pin test: registry props for 678.
2. **Loot-roll channel** (shared): piston pop of a Destroy block
   emits its loot roll (melon 3–7 slices; pumpkin self item;
   torch/lever/wire self) instead of vanishing. This is the
   same `BehaviorOutcome` drops intent the plant-pop and
   wash-away work needs — build once, route all three.
   Pin tests: piston extends into melon → air + 3–7 slice drop
   entity; sticky retract does not pull; melon in a 12-block
   push line pops without counting toward the limit [verify
   limit interaction].
3. **XS items/recipes**: `zc:melon_seeds` material (plantable
   form lands with stems), `zc:glistering_melon_slice`;
   recipes 9 slices → melon (table), slice → seeds, 8 nuggets
   + slice → glistering. Gold nugget already exists.
4. **Stem family wave** (with pumpkin, one descriptor):
   `melon_stem` age 0–7 + `attached_melon_stem` facing ×4
   states appended; seed planting via use-on-block seam on
   farmland; growth via the exact growth-points function from
   the wheat analysis; fruit attempt = random side, empty cell,
   soil predicate list (§1.4), farmland-under-fruit → dirt,
   stem → attached facing fruit; harvest reverts stem;
   producer-only attachment (no scan-attach on neighbour
   update); bone meal ages stem, never fruits; stem seed loot
   by age. Stem rendering needs its own tiles
   (`melon_stem`, `attached_melon_stem`, tint by age [verify
   exact tint ramp]) — check Faithful clone coverage first.
5. **Food**: `ItemDef` food values (hunger/saturation/eat time)
   + eating action; slice 2/1.2 [verify]. Lands with the
   general food wave (bread/apple already waiting).
6. **Generation**: jungle patches with the jungle biome;
   village/mansion forms with structures. Do not fake with a
   plains scatter.
7. **Deferred consumers**: composter chances, Silk/Fortune,
   sword efficiency, instrument field, enderman holdable,
   farmer/wandering-trader trades, explosion decay — each
   recorded above with its constant so the owning wave does
   not re-derive it.

## 5. Architecture notes

- Melon is the cleanest proof that **push reaction is identity
  data, not a shape heuristic**: a full opaque cube that breaks
  when pushed. The registry already carries it as data; only
  the arm value and the pop-loot channel are missing.
- Fruit production is a **two-block state machine** (stem ↔
  attached stem + fruit cell) with producer-only attachment —
  the attachment is stored in the stem's state, not derived by
  scanning neighbours, which is why a hand-placed melon next to
  a mature stem does nothing. Any implementation that derives
  attachment from adjacency will fail that case (Bedrock
  behaviour, explicitly not Java).
- The stem wave should be descriptor-driven over
  {melon, pumpkin} from day one: same ages, same fruit-attempt
  algorithm, different fruit state/seed item/loot. Pumpkin
  fruit differs only in loot (self) and carving.

## 6. Owner questions

1. `--` criteria: hold until piston-break + stem loop land
   (recommended — those two are the block's identity), or
   accept cube+loot parity?
2. Stem wave timing: with pumpkin as one family wave
   (recommended) or melon alone first?
3. Food values: land slice data with the general eating system,
   or add the `ItemDef` food field early as inert data?
