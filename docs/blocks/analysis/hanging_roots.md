# Hanging Roots — deep analysis

Status: studied 2026-12-26. `hanging_roots` is absent from
ZaCraftntion: no states, no item, no tile in either bundled pack, no
behaviour (`grep -rn hanging_roots crates/` finds nothing; only the
BLOCK-LIST entry). This document is analysis only: it allocates no
IDs, changes no code or BLOCK-LIST, and does not claim the block is
done (`--`).

Landing needs **2 states, 1 item, 1 tile** — a small allocation whose
identity is nevertheless three behaviours our engine cannot express
today: **ceiling attachment** (support is the block *above*, the
inverse of every ground plant we have), **shears-only collection**
(the drop exists only under one tool, and no shears item exists), and
**renewable production from rooted dirt** (bone meal grows roots
below rooted dirt; a hoe converts rooted dirt to dirt + roots).
`rooted_dirt` already landed (state 874), so the producer block
exists and is currently a dead end — hanging roots are what make it
a farm.

Target edition: **Java Edition**. Bedrock differences (Silk Touch
tools also collecting) are out of scope; in Java **only shears**
collect, Silk Touch on another tool does not — that negative is the
collection identity, do not clone the Bedrock rule.

Sources used:

- Minecraft Wiki, "Hanging Roots" (breaking/shears, underside-only
  placement, bone meal on rooted dirt, hoe conversion, compost 30%)
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json` / `items.json`, dump-verified identical for this
  block)
- Current ZaCraftntion code (`zc-registry`, `zc-sim`, `zc-behavior`,
  `zc-meshing`, `zc-items`, `zc-terrain`)
- `docs/blocks/analysis/rooted_dirt`-adjacent findings in the wave-47
  report, `cave_vines.md` / `spore_blossom.md` (ceiling-plant
  family), `vine.md` (shears loot class)

## Verdict

Hanging roots look like the cheapest plant in the game — one cross
tile, instant break, no growth, no light — and that is exactly the
trap. Every cheap landing path in our tree is wrong in a different
direction:

- Cloning a **ground plant** (cross shape, soil support below) inverts
  the support direction: roots attach to the underside of a block and
  pop when the block *above* is removed. Our support machinery
  (`sapling_can_survive_on`, `is_ground_plant` ids 621..=642) only
  ever looks down.
- Cloning a **flower/mushroom row** gives a self-drop by hand;
  Minecraft drops **nothing** unless broken with shears (dump
  `drops: []` is the tell). A hand-collectable hanging root destroys
  the shears gate that is its only survival friction.
- Landing the row **without the rooted-dirt producers** makes it
  creative-only decoration, while in Minecraft it is one of the few
  fully renewable lush-cave blocks: bone meal on rooted dirt regrows
  it indefinitely (the azalea farm), and hoeing rooted dirt yields
  one while converting the dirt. Both producers ride the absent
  use-on-block seam.

The good news: the static row is trivial, the Faithful tile is
verified single-frame in both clones, per-state emission is 0 (no
emissive work, unlike cave vines), and the waterlogged pair follows
the leaves/roots precedent. What is missing is shared machinery, not
block-specific code: ceiling-support predicate + pop, shears item +
tool-gated loot, and use-on-block dispatch for bone meal / hoe.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition hanging roots |
|---|---|
| States | `waterlogged` bool = **2**, default false |
| Dump identity | 26.1: block 1120 (states 27919–27920, default 27920); 1.21.11: block 1118 (states 27717–27718); identical hardness/material |
| Hardness / blast | 0.0 / 0.0, instant break by hand or any tool |
| Item form | `hanging_roots`, stacks to 64 |
| Transparency | transparent, `filterLight` 0, emission 0 |
| Collision | none (`boundingBox: empty`); outline is a thin hanging box `[verify extents]` |
| Map colour | `[verify]` (dump carries none; do not clone rooted dirt's 10 without checking) |
| Sound | dedicated `hanging_roots` sound type `[verify]`; no such `SoundGroup` in tree |
| Instrument | `[verify]` (no `instrument` field in tree either way) |
| Flammability | `[verify]` — plant-class values must not be assumed; check before copying the flower arm (60/100) |
| Push reaction | Destroy (pistons break it) `[verify]` |
| Compost | 30% chance to raise compost level |
| Fuel | none |

### 1.2 Placement and support — the inverted plant

- Placeable **only on the underside of a block**: the clicked face
  must be a bottom face with a sturdy support above the target cell.
  It cannot be placed on the ground, on walls, or floating.
- Support is **any sturdy bottom face**, not only rooted dirt —
  rooted dirt is where it *generates*, but players attach it under
  stone, planks, moss, etc. as ceiling decoration. Restricting
  placement to rooted dirt would be a generation/placement confusion
  (same class as coral's sturdy-top rule in `tube_coral.md`, mirrored).
- Removing the support above pops the roots. Whether the pop drops
  the item is `[verify]` — shears-gating suggests no drop (the pop is
  not a shears break), which must be pinned before landing, because
  our ground-plant pop is currently lootless and would accidentally
  match only if Minecraft also drops nothing.
- Waterloggable: placing into water (or water flowing in) gives the
  `waterlogged=true` state, which behaves as a water source cell for
  flow/swim purposes — the shared fluid-in-cell convention, still
  unbuilt engine-wide (leaves/roots pairs are flag-only precedent).

### 1.3 Breaking and loot — shears or nothing

- Instant break with anything, but the item drops **only when broken
  with shears** in Java. Hand, axe, sword, Silk Touch pickaxe: no
  drop. Dump `drops: []` encodes exactly this (no unconditional drop).
- No XP, no Fortune interaction (count is exactly 1 under shears).
- This is the vine/glow-lichen loot class: tool-identity-gated loot.
  Our `resolve_loot` has no held-tool/enchantment context beyond the
  harvest-gate flag, and there is **no shears item** in `zc-items`
  (`ToolTag::Shears` exists in the registry with no item behind it).
  Interim honest row: `drop = None` (never self-drop), so a landed
  row cannot be hand-farmed before shears exist.

### 1.4 Production — rooted dirt is the farm

Two renewable producers, both use-on-block actions on the already
landed `rooted_dirt` (state 874):

1. **Bone meal on rooted dirt** grows hanging roots in the cell
   below it, if that cell is air (or water — grown roots under water
   are waterlogged `[verify]`). Repeatable indefinitely: shear the
   roots, bone-meal again. This is the azalea/rooted-dirt farm loop
   and the reason the block is renewable without a lush cave.
   Bone meal is consumed only on success `[verify]`; if roots already
   hang below, or the cell is blocked, nothing happens.
2. **Hoe on rooted dirt** converts it to plain dirt and yields one
   hanging roots item (dropped or given `[verify]`). One-way: the
   rooted dirt is spent. Note the hoe here is a *use* action, not a
   harvest tool — rooted dirt mined with a hoe still drops rooted
   dirt; only the right-click conversion produces roots.

Natural generation: lush caves, hanging from rooted dirt at the cave
ceiling beneath surface azalea trees; also part of the azalea tree
structure's root column. No lush-cave biome, azalea tree placer, or
rooted-dirt generation exists in `zc-terrain` (oak only), so
generation is a named deferral — the bone-meal loop is the survival
source that must land first, since it needs no biome.

### 1.5 Consumers and negatives

- Composter input at 30% (composter absent; `compost_chance` field
  absent project-wide).
- Not food, not a crafting ingredient, not fuel, no recipe.
- Does not grow, spread, or age; a placed root is static forever.
  Do not wire it into random tick.
- Not climbable (unlike cave vines / weeping vines it hangs beside).
- Bees, foxes, and other lush-cave consumers do not interact with it.

## 2. Current ZaCraftntion state

- **Absent entirely.** No `zc:hanging_roots` key, item, or tile;
  `grep -rn hanging_roots crates/` is empty.
- **Producer block present but inert:** `rooted_dirt` state 874
  (0.5 hardness, shovel, map 10, gravel sound) drops itself; bone
  meal item exists (`zc:bone_meal`, inert — no use dispatch); hoes
  exist as tools with no use-on-block action (tilling also absent).
- **Support machinery points the wrong way:** placement gate
  (`zc-sim/src/interaction.rs`) and pop logic (`zc-behavior`) check
  the cell *below* via `sapling_can_survive_on` and the hard-coded
  `is_ground_plant` range 621..=642, which silently excludes any
  appended plant. There is no sturdy-face predicate in any direction.
- **Shears do not exist as an item.** `ToolTag::Shears` is declared
  in `zc-registry` and referenced by the cobweb arm
  (`requires_correct_tool`), but `zc-items` has no shears row, no
  durability, no recipe (2 iron ingots diagonal).
- **Cross meshing exists** (plants/saplings/flowers) with cutout
  layer; a hanging cross needs the quad pair anchored to the cell
  top rather than the bottom — check whether the Cross mesher is
  symmetric enough that this is free, or whether roots would render
  sprouting upward from the cell floor `[verify in mesher]`.
- **Faithful tile verified:** `hanging_roots.png` single-frame
  32×32 in f32, 64×64 in f64, not bundled in either pack. No
  animation strip, no tint (pre-coloured tile).
- **Waterlogging flag precedent only** (leaves, mangrove roots):
  states can be allocated, fluid semantics cannot yet be honoured.

## 3. Gap table

| # | Gap | Severity | Shared with |
|---|---|---|---|
| 1 | No ceiling-support predicate / placement gate / support pop (support above, sturdy bottom face) | Identity | spore blossom, cave vines head, pointed dripstone (ceiling form) |
| 2 | No shears item; loot has no tool-identity gate (interim `drop=None`) | Identity | vine, glow lichen, cobweb, leaves |
| 3 | No use-on-block seam: bone-meal-on-rooted-dirt growth, hoe conversion | Identity (renewability) | composter, dirt path, tilling, candle |
| 4 | Cross quad anchoring for a hanging plant `[verify]` | Visual | spore blossom |
| 5 | Waterlogged fluid semantics | Minor | all waterloggable families |
| 6 | No lush-cave generation / azalea tree root column | Source deferral | cave vines, dripleaf, moss |
| 7 | Map colour / sound group / flammability unverified; no `hanging_roots` SoundGroup | Data | — |
| 8 | Compost 30% homeless (no composter, no field) | Consumer | all plants |

## 4. Dependency-ordered plan

1. **Data pins first (XS):** verify map colour, flammability, pop
   drop-or-not, bone-meal consumption-on-failure, hoe yield delivery,
   outline extents. None of these may be cloned from rooted dirt or
   the flower arm.
2. **Row + item + tile (XS, registration-first):** 2 states
   (dry/waterlogged, append-only — allocate both now), item stack 64,
   Faithful tile into both packs, Cross shape, hardness/blast 0,
   `drop = None` interim, push Destroy, spawn_surface false,
   sight_opaque false. Explicit props arm — a `_roots` suffix arm
   would collide with mangrove roots (cutout lattice, full collision,
   waterlogged pair, self-drop: wrong on every axis).
3. **Ceiling support:** sturdy-bottom-face predicate (shared
   sturdy-face work, ceiling direction), placement gate (bottom face
   click only), neighbour-change pop when support above is lost.
   Must not join `is_ground_plant`'s id range; descriptor-keyed.
4. **Shears item + tool-gated loot:** shears row (durability 238,
   recipe 2 iron), loot context carrying held-tool identity so
   shears-break pays 1 and everything else pays 0. This unblocks
   vine/lichen/cobweb loot honesty in the same wave.
5. **Use-on-block producers:** bone meal on rooted dirt → roots
   below (air/water cell check, consumption rules); hoe on rooted
   dirt → dirt + roots item. Both are small arms once the seam
   exists; the seam itself is the shared long pole.
6. **Deferred, named:** lush-cave generation, azalea root column,
   composter consumer, waterlogged fluid semantics.

`--` held until ceiling placement/pop + shears collection + the
bone-meal regrowth loop work end-to-end in Survival. A creative-only
cross that hand-drops and floats is the fake class; registration
(step 2) may land early under Marwan's 2026-12-26 registration-first
decision, labelled creative-only until steps 3–5 land.

## 5. Owner questions

- Land the inert row now (registration-first) or hold for the
  ceiling-support + shears wave? The row is 2 states and the tile is
  ready; the risk is only mislabelling, which the interim
  `drop=None` prevents.
- Is hanging roots the proving case for ceiling support (cheapest:
  no growth, no berries, no cascade), ahead of spore blossom and
  cave vines?
- Shears wave timing: hanging roots + vine + glow lichen + cobweb
  all wait on the same item; land shears with this block or as its
  own tool wave?
