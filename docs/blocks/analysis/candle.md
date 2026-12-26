# Candle — deep analysis

Status: studied 2026-12-26. `candle` is absent from ZaCraftntion: no
states, no item, no recipe, no honeycomb. Marwan flagged the visual
class directly: small blocks (candle, lever, …) look wrong rendered
as full cubes because Minecraft gives them a custom model. This
document is analysis only: it allocates no IDs, changes no code or
BLOCK-LIST, and does not claim the block is done (`--`). Landing the
undyed candle needs **16 states, 1 item, 2 tiles**; the full family
is 17 blocks (undyed + 16 dyed) × 16 states = **272 states, 17
items, 34 tiles**, plus 17 candle-cake blocks deferred with cake.

Target edition: **Java Edition**. Bedrock differences (lighting by
burning mobs/Fire Aspect) are out of scope.

Sources used:

- Minecraft Wiki, "Candle"
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json`/`items.json`, identical candle rows)
- Faithful 32x/64x sparse clones (tile inventory)
- Current ZaCraftntion code (`zc-registry`, `zc-meshing`,
  `zc-physics`, `zc-sim`, `zc-items`)

## Verdict

The candle is a **custom-model cluster block**, not a cube: 1–4
candles share one cell, each count has its own multi-box model and
outline, light scales 3/6/9/12 with count when lit, and placement
into an existing same-colour cluster increments the count instead of
placing a new cell. Three systems it needs do not exist yet:
(1) multi-box geometry shared by mesher/physics/raycast (today one
`BoxExtents` per state in meshing, a duplicated table in physics,
centred 8/16 fallback for anything unlisted — the exact "full cube"
look Marwan reported for small blocks), (2) a general use-on-block
seam for light/extinguish/add-candle (lever toggle is hard-coded in
`try_place`), and (3) ignition items (flint and steel, fire charge)
plus honeycomb/bees for the survival recipe. Landing an inert
unlit cube first would fake parity; landing the cluster model with
count/light but no ignition is a labelled interim at best.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition candle |
|---|---|
| Block states | `candles` 1–4 × `lit` × `waterlogged` = 16, default 1/unlit/dry |
| Dump identity | 26.1 block 944, states 23096–23111; 1.21.11 block 942, states 22894–22909 (dyed +1..16, candle cakes follow) |
| Item form | Own item, stacks to 64; breaking drops `candles` count of the item |
| Hardness / blast resistance | 0.1 / 0.1 |
| Tool | None fastest; hand harvests, no gate |
| Light emission | Unlit 0; lit 3 × count (3/6/9/12); filtering 0, transparent |
| Collision / outline | No collision; outline = cluster box per count (below) |
| Map colour | 0 NONE `[verify]` |
| Sound | Dedicated `candle` sound type |
| Flammable | No (lit candle does not spread fire) |
| Fuel | Not fuel |
| Push reaction | Destroy (piston pops it, drops count) |
| Waterloggable | Yes; waterlogged candle cannot be lit, water extinguishes |
| Note-block instrument | Default harp `[verify]` |

### 1.2 Model and outline (the custom-model point)

Each candle is a 2×6×2 (in sixteenths) wax column with a wick; the
cluster arranges 1–4 columns at fixed offsets, heights vary slightly
per position. The outline/collision shape is one box per count,
growing with the cluster — approximately: 1 candle centred
7–9 × 0–6 × 7–9; 2–4 candles widen toward ~5–11 × 0–6 × 5–11
`[verify exact boxes against Mojang models/decompiled CandleBlock
before coding]`. Two tiles per colour: `<colour>_candle` and
`<colour>_candle_lit` (lit texture brightens the top). Faithful
32x/64x both carry all 34 tiles (undyed + 16 colours × lit/unlit),
verified in the sparse clones. Flame is particles, not geometry.

This is the same geometry class as lever/torch/lantern/wall-torch/
ladder/pressure-plate: sub-box models the mesher must emit as
inset boxes with cropped UVs, with physics/raycast outlines in
lockstep. Today `zc-meshing::non_full_extents` and
`zc-physics::non_full_shape` are separate hand-maintained tables
with a centred 8/16 fallback — any small block landed without
entries in both renders/targets as a wrong box, and a FullCube row
renders as the full cube Marwan saw. The candle additionally needs
**multi-box** emission (up to 4 columns), which neither table can
express; stairs need the same multi-box model, so build it once.

### 1.3 Placement and cluster growth

- Places only on a sturdy top face (solid support; not on chests,
  cobwebs, other non-solid blocks). No wall/ceiling form.
- Right-clicking an existing candle cluster with the **same colour**
  candle increments `candles` up to 4, consuming one item; a fifth
  or a different colour does not merge (places against the cluster
  normally / refuses per face rules `[verify]`).
- Adding to a lit cluster: new candles are lit too (single `lit`
  bit for the whole cluster).
- Support loss pops the cluster dropping the full count.
- Placing into water waterlogs it; it then cannot be lit until the
  water is removed. Flowing water/lava wash behaviour follows the
  shared wash-away policy `[verify]`.

### 1.4 Lighting and extinguishing

- Placed unlit. Lit by flint and steel, fire charge (hand or
  dispenser), or flaming projectile. Not lit by adjacent fire/lava
  spread (candle is not flammable; lava contact destroys/washes per
  fluid policy, it does not light it) `[verify]`.
- Extinguished by player interaction (right-click, empty hand or
  any non-ignition item, not in adventure mode), water/water
  bottle (splash/lingering), and wind charge.
- Lit cluster emits fire particles per candle; smoke on extinguish.
- One candle on an uneaten cake converts it to `candle_cake`
  (17 variants, `lit` only, light 3 when lit); eating/breaking the
  cake drops the candle; interacting with the candle part
  extinguishes without eating. Deferred with cake itself.

### 1.5 Obtaining

- Recipe: string above honeycomb (shaped vertical pair, 2×2-legal)
  → 1 undyed candle. String exists in `zc-items`; honeycomb does
  not (bees/beehive/shears chain absent).
- Dyeing: shapeless candle + dye → dyed candle (16 recipes; only
  yellow/red dye items exist today). Dyed candles cannot be
  re-dyed or undyed.
- No natural generation (trial-chamber loot `[verify]`); survival
  source is crafting only.

## 2. ZaCraftntion today

- No candle states/items/tiles; grep finds only BLOCK-LIST rows
  (candle + 16 dyed + 17 candle cakes, all unmarked).
- Registry: `BlockShape::NonFull` exists; emission is per-state in
  `BlockDef`, so 3/6/9/12 lit states are representable as data.
  Sound groups have no Candle variant.
- Meshing: single-box `non_full_extents` table (torch/lantern/
  lever/wire/farmland) with centred 8/16 fallback; no multi-box
  emission, no per-count cluster offsets, UV cropping exists only
  implicitly via full-tile faces.
- Physics: duplicated `non_full_shape` table, same fallback;
  raycast targeting uses it, so outline parity needs both tables —
  the farmland drift lesson applies.
- Sim: `try_place` is single-cell placement with hard-coded lever
  toggle; no use-on-block dispatch, no cluster-increment arm, no
  sturdy-top-face predicate (shared hole with wall torch/ladder/
  pressure plate), sneak-bypass absent.
- Items: string exists; honeycomb, flint and steel, fire charge,
  14 of 16 dyes absent. Loot schema drops one item key; count-scaled
  drop (`candles` items) needs the loot arm pattern used by
  clay/wheat.
- Particles: none anywhere; flame/smoke deferred globally.
- Atlas: 237/256 tiles used; full candle family needs 34 tiles →
  overflow. Undyed alone needs 2. Family landing is blocked on the
  atlas strategy decision (UV rotation vs larger atlas) already
  open for beds.

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | Multi-box cluster geometry (mesher + physics + raycast, one shared shape source) | Blocker — identity |
| 2 | Use-on-block seam: add-candle, light, extinguish, sneak-bypass | Blocker |
| 3 | Sturdy-top-face support predicate + support pop with count drop | High (shared) |
| 4 | Ignition items (flint and steel/fire charge) + honeycomb source | High for survival loop |
| 5 | Atlas capacity for 34 family tiles | High (shared decision) |
| 6 | Count-scaled loot, dye recipes/items | Medium |
| 7 | Waterlogged states convention, wash policy | Medium (shared) |
| 8 | Candle sound group, flame particles, candle cake | Deferred with systems |

## 4. Implementation plan (dependency-ordered)

1. **Shared multi-box shape model** (with stairs): state → small
   static list of boxes + per-box tile/UV crop, consumed by
   meshing, physics collision (none for candle) and raycast
   outline; agreement test so tables cannot drift. Retrofit
   torch/lantern/lever onto it, deleting the duplicated tables —
   this fixes Marwan's "small blocks look like full cubes" class,
   not just candle.
2. **Registry family descriptor**: 17 colours × count × lit
   (waterlogged per the standing convention decision), emission
   3×count on lit states, hardness/blast 0.1, push Destroy,
   opacity 0, Candle sound group, item per colour stack 64,
   count-scaled loot arm.
3. **Placement**: sturdy-top-face gate; same-colour cluster
   increment arm in the use-on-block seam (consume item, cap 4,
   preserve lit); support pop dropping full count.
4. **Light/extinguish**: flint-and-steel + fire-charge items with
   durability/use rules, extinguish interaction, water extinguish
   via wash/waterlog policy; lighting refused while waterlogged.
5. **Recipes**: string+honeycomb (honeycomb item; bee source
   deferred, creative/loot obtainable interim labelled), 16 dye
   recipes as dye items land.
6. **Tiles**: 2 per colour from Faithful both packs; family wave
   only after atlas decision, undyed+dyed order by atlas budget.
7. **Tests**: emission per count/lit, cluster increment cap and
   colour mismatch, support pop count, extinguish/light refusal
   waterlogged, outline boxes per count vs mesher agreement,
   loot count.

## 5. Deferred, recorded

Candle cake (with cake), flame/smoke particles, bees/honeycomb
renewal, trial-chamber loot, wind-charge extinguish (no wind
charge), dispenser fire-charge lighting (no dispenser), adventure
mode extinguish rule.

## 6. Owner questions

1. Land undyed candle alone first (2 tiles) or wait for atlas
   decision and land all 17 colours as one family wave?
2. Multi-box shape model now as infrastructure (also unblocks
   stairs/lever/torch correctness) vs candle-only boxes?
3. `--` criteria: recommended only after cluster model + light/
   extinguish + support pop + recipe; particles/cake excluded.
