# white_glazed_terracotta — deep analysis and exact-parity plan

Block family: `minecraft:white_glazed_terracotta` as representative
of all 16 glazed terracotta colours → proposed
`zc:white_glazed_terracotta` … `zc:black_glazed_terracotta`.
**Absent from ZaCraftntion today**: no registry states, no items,
no tiles in either Faithful pack, no props arm. Counts only are
claimed here (64 states / 16 items / 16 tiles family-wide); state
and tile ids are the parent's to allocate serially. Analysed with
concurrent uncommitted parent work in the tree (registry at 712
states, tiles at 253/256 at analysis time) — those numbers are
context, not landed facts this file depends on.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(blocks/items read directly), Minecraft Wiki `Glazed Terracotta`
(map colours, instrument, obtaining, piston behaviour). Conflict
order: official > structured dump > Wiki. The dump has no map
colours, sound, push reaction, or smelting data, so those are
Wiki-sourced and flagged where unverified.

## 0. Verdict in one paragraph

This is not a plain coloured cube, and landing it as one would
fake parity in exactly the way the owner keeps catching. Three
things make the family itself: **(1) directional pattern** — each
colour has `facing` ×4 (north/south/west/east), set from the
placer's horizontal facing, and the single pattern texture is
UV-rotated per face so 2×2 arrangements form one larger design
(white forms a clover medallion; magenta is an arrow). Our mesher
has no per-face UV rotation at all (`tile_for_face` returns a tile
id only), so a naive landing renders every block identically
oriented and the family's whole purpose is lost. **(2) Push-only
piston behaviour** — pistons push glazed terracotta but sticky
pistons cannot pull it, and it does not stick to slime/honey.
`PushReaction::PushOnly` already exists in `zc-registry` with this
family named in its doc comment, but `zc-behavior`'s piston
classifier maps `PushOnly` to the same `Movable` class as
`Normal`, and `retract` pulls any `Movable` block — so today the
data would be honoured on push and silently violated on pull.
**(3) Smelting-only obtaining** — glazed comes from smelting the
matching stained terracotta; plain terracotta cannot be glazed,
there is no crafting recipe, and neither stained terracotta (16
blocks) nor a furnace/smelting table exists yet. On top of that,
the atlas is nearly full: 253/256 tiles at analysis time, and
this family needs 16 tiles — it cannot land before the atlas
strategy decision (UV rotation vs bigger atlas) that beds and
lying logs are already waiting on. Note the irony: per-face UV
rotation is both this family's rendering requirement and one of
the candidate atlas fixes. `--` held until facing placement +
UV-rotated pattern + push-only pull refusal + smelting chain
land; an inert creative-only cube row is explicitly not parity.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1): block ids **694–709**, states
**14966–15029** (4 per colour), item ids **599–614**, hardness
**1.4**, resistance **1.4**, filterLight **15**, emitLight 0,
transparent false, material `mineable/pickaxe`, stack 64,
self-drop for every colour. 1.21.11 rows are identical apart
from ids (blocks 692–707, states 14764–14827). The only block
state property is `facing` ∈ {north, south, west, east} — no
waterlogged, no axis. Default state is `facing=north`.
Harvest: any pickaxe (dump `harvestTools` lists all pickaxe
tiers); hand/wrong tool breaks slower and drops nothing.
Full cube: collision, targeting, redstone conduction, spawn
surface, sight opacity all follow the opaque-cube rule.
Friction 0.6, not flammable, not fuel, note-block instrument
**bass drum** (Wiki). Sound type is stone-like [verify exact
sound group against decompiled data before landing; do not
clone plain terracotta's arm blindly — hardness/blast already
differ: glazed 1.4/1.4 vs plain terracotta 1.25/4.2].
Map colours are the plain dye colours, **not** the terracotta
map palette (Wiki): white 8 SNOW, orange 15, magenta 16,
light blue 17, yellow 18, lime 19, pink 20, gray 21,
light gray 22, cyan 23, purple 24, blue 25, brown 26,
green 27, red 28, black 29. Clone trap: stained terracotta
uses 36–51 TERRACOTTA_*; copying that table here is wrong.

### 1.2 Facing and pattern orientation

Placement sets `facing` from the placer's horizontal facing
(the direction the player looks, snapped to cardinal) — not
from the clicked face. Clicking a wall, floor, or ceiling does
not change the rule; pitch is ignored. The pattern texture is
the same image on all six faces, rotated per face as a
function of `facing` so the design wraps coherently: the top
face pattern rotates in 90° steps with facing, and side faces
present the pattern upright relative to that rotation. This is
what makes 2×2 (and larger) same-colour arrangements compose
into one motif, and what makes magenta usable as a direction
arrow. Exact per-face rotation table must be pinned against
Mojang blockstate/model data (or screenshot matrix in vanilla)
before coding — the sign convention (does `facing=north` mean
pattern-top points north or south) is exactly the kind of
thing that ships mirrored. Flagged `[verify]`; do not guess.
Breaking and re-placing is the only way to re-orient; pistons
move the block without changing `facing`.

### 1.3 Piston behaviour (identity)

Push reaction is **push-only**: a piston (sticky or not) pushes
it normally, counting toward the 12-block limit; a sticky
piston retracting does **not** pull it back — it stays where it
landed. It also does not adhere to slime blocks or honey
blocks when those are pushed/pulled (no adhesion grouping).
This one-way behaviour is a real redstone building block
(flying machines, piston doors), not trivia. Explosion,
falling (it is not gravity-affected), and fluid behaviour are
ordinary opaque-cube.

### 1.4 Obtaining

Smelting only: stained terracotta of the matching colour →
glazed terracotta of that colour, 1:1, in furnace (blast
furnace/smoker do not accept it — it is a plain smelting
recipe, not blasting/smoking) [verify recipe type + XP value
against Mojang recipe data; Wiki lists small XP]. Plain
(undyed) terracotta has no glazed form and cannot be smelted
into one. The chain behind it: clay block → smelt → plain
terracotta → craft 8 terracotta + 1 dye → 8 stained → smelt
→ glazed. Colour is locked once stained; no re-dyeing, no
un-glazing. Natural generation: white glazed terracotta in
some desert village buildings; other colours appear in trail
ruins and trial-chamber-adjacent generation [verify per-colour
structure list before any generation work]. Mason villager
trades sell glazed terracotta [verify]. None of these sources
exist in ZaCraftntion yet (no villages/structures/trades).

## 2. ZaCraftntion today

- **Absent entirely.** `grep glazed` finds only the
  `PushReaction::PushOnly` doc comment in
  `crates/zc-registry/src/lib.rs` naming this family. No
  states, items, tiles, or props. Plain `zc:terracotta`
  exists (1.25, blast 4.2, map 34, stone sound, any-pickaxe
  gate) but stained terracotta (16) does not, so even the
  smelting input is missing.
- **PushOnly is data without enforcement.**
  `classify_piston_block` in `crates/zc-behavior/src/piston.rs`
  maps `Normal | PushOnly => Movable`, and `retract` pulls
  the block in front of a sticky head if it classifies
  `Movable`. A glazed block landed today with correct props
  would be pulled back — observable wrong behaviour with
  correct-looking data, the worst kind.
- **No UV rotation in the mesher.** `tile_for_face(id, dir)`
  returns only a tile id; face UVs are fixed. There is no
  channel for "same tile, rotated 90° on this face", which
  this family needs on every face, and which lying logs,
  rails, and bed tiles also want.
- **Placement facing exists but is the wrong shape.**
  `try_place` in `crates/zc-sim/src/interaction.rs` orients
  command blocks and pistons from look direction
  (`facing_from_look`, 6-way including up/down) and logs from
  clicked face. Glazed needs horizontal-only cardinal facing
  from player yaw — a small new arm, but the yaw→cardinal
  sign convention must match the pattern rotation table or
  every design ships rotated.
- **Atlas headroom: 3 tiles** (253/256 at analysis time).
  Sixteen pattern tiles do not fit. Faithful sources exist:
  all 16 `*_glazed_terracotta.png` verified present in both
  f32 and f64 sparse clones.
- **No furnace/smelting, no dyes beyond yellow/red, no
  stained terracotta** — the entire obtaining chain is
  missing, so a landed row would be creative-only.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States | 16 colours × facing 4 = 64 | absent | blocker |
| Pattern orientation | UV-rotated per face from facing; 2×2 motifs compose | no UV rotation channel | blocker (identity) |
| Placement | facing = placer horizontal cardinal | no arm; 6-way look helper only | high |
| Piston pull | sticky cannot pull; no slime/honey adhesion | PushOnly classified Movable, retract pulls it | high (silent wrong) |
| Obtaining | smelt stained terracotta 1:1 | no stained, no furnace, no smelting table | blocker for survival |
| Atlas | 16 pattern tiles | 253/256 used, 3 free | blocker until atlas decision |
| Static row | 1.4/1.4, any-pickaxe gate, map dye colours, bass drum | absent; plain terracotta arm is a clone trap | low once allocated |
| Generation/trades | desert village (white), trail ruins, mason | no structures/trades | deferred |

## 4. Plan (dependency-ordered)

1. **Atlas decision first** (owner): mesher UV rotation vs
   growing past 16×16. This family is an argument for UV
   rotation — it needs the mechanism anyway, and rotation
   also unblocks lying logs and reduces bed tile pressure.
   Do not allocate 16 tiles into a 3-tile hole.
2. **UV rotation channel in `zc-meshing`**: per-face rotation
   (0/90/180/270) returned alongside tile id, applied to
   face UVs; pin with a screenshot matrix (one colour, four
   facings, top + two sides) against vanilla before family
   rollout. Keep it generic — rails/logs/beds reuse it.
3. **Piston PushOnly enforcement in `zc-behavior`**: split
   classification so push accepts PushOnly but sticky
   retract refuses it (and, when slime/honey land, adhesion
   grouping excludes it). Pin tests: sticky push+retract
   leaves block in place; normal push still moves it;
   12-limit counting unchanged. This fix is correct today
   even before the family lands.
4. **Registry family descriptor**: 16 colours × 4 facings,
   props arm explicit per family (blast 1.4, map dye table
   §1.1, any-pickaxe gate `ToolTier::Wood` +
   `requires_correct_tool`, `push: PushOnly`, stone sound
   [verify], instrument bass drum when the field exists).
   Item per colour, stack 64, default state facing=north.
   Creative inventory shows 16 entries, not 64.
5. **Placement arm in `zc-sim`**: horizontal cardinal from
   player yaw; sign convention verified against the §4.2
   screenshot matrix, not assumed. Piston movement preserves
   facing (already true: state moves as-is).
6. **Obtaining chain** with the furnace wave: stained
   terracotta family (own analysis; map 36–51, dye recipe
   8+1) + smelting table row stained→glazed per colour.
   Until then the family is creative-only and must be
   labelled as such in the wave report.
7. **Tests**: facing placement from 4 yaws; 2×2 motif
   composition (tile+rotation assertions per cell, not just
   screenshots); sticky pull refusal; hand-break no drop;
   map colour table pinned per colour.

## 5. Owner questions

1. Atlas: UV rotation (recommended — this family needs it
   regardless) or bigger atlas, given Vega VRAM at 64x?
2. Land the family creative-only ahead of furnace/stained,
   labelled as such, or hold the whole family for the
   smelting chain so survival obtaining is never faked?
3. `--` criteria: facing + pattern + push-only + smelting
   chain (recommended), or family-criteria earlier with
   obtaining as recorded deferral?

## 6. Uncertainties

Flagged, not invented: exact per-face UV rotation table and
facing sign convention `[verify vs Mojang models/screenshot
matrix]`; sound group `[verify decompiled]`; smelting XP
value and recipe-type exclusions `[verify Mojang recipe
data]`; per-colour natural generation and mason trade
details `[verify before generation/trade work]`. Dump facts
(hardness/blast/states/items/harvest) and Wiki map colours /
instrument / push-only behaviour are as sourced above.
