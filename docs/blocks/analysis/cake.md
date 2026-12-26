# Cake — deep analysis

Status: studied 2026-12-26. `cake` is absent from ZaCraftntion: no
states, no item, no recipe, no hunger/food system to eat it with.
This document is analysis only: it allocates no IDs, changes no
code or BLOCK-LIST, and does not claim the block is done (`--`).
Landing it needs **7 states, 1 item (stack 1), 4 tiles**, plus the
17 candle-cake blocks (2 states each) deferred with the candle
family. Its identity is not the cube — it is a **placed, sliceable
food block**: right-click eats a slice in place, the model shrinks
from one side, and a comparator reads the remaining slices.

Target edition: **Java Edition**.

Sources used:

- Minecraft Wiki, "Cake"
- Local PrismarineJS `minecraft-data` dumps (26.1 block 298, states
  7027–7033, item 1086; 1.21.11 block 297, states 6826–6832, item
  1085 — identical rows)
- Faithful 32x/64x sparse clones (tile inventory)
- Current ZaCraftntion code (`zc-registry`, `zc-meshing`,
  `zc-physics`, `zc-sim`, `zc-items`, `zc-behavior`)

## Verdict

Cake is the first **edible block** and a consumer of four missing
systems at once: (1) hunger/saturation (no food system exists at
all — no hunger bar, no eating, no food items), (2) the general
use-on-block seam (right-click eating; today `try_place` hard-codes
the lever toggle), (3) analog comparator output (`(7 − bites) × 2`;
redstone emission is boolean 15-or-nothing and there is no
comparator), and (4) per-state shrinking geometry with an exposed
`cake_inner` cut face (today one `BoxExtents` per state with
stretched UVs — the lever/candle fake class). An inert full cube
would be wrong in shape, inedible, and comparator-silent: exactly
the fake-parity class Marwan rejected. Registration-first is
possible (7 rows + tiles) only as a labelled interim.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition cake |
|---|---|
| Block states | `bites` 0–6 (7 states), default 0 (whole) |
| Dump identity | 26.1 block 298, states 7027–7033; 1.21.11 block 297, states 6826–6832 |
| Item form | Own item, **stacks to 1** (unique among placeable foods) |
| Hardness / blast resistance | 0.5 / 0.5 |
| Tool | None fastest; hand harvests but **drops nothing** at any bites, Silk Touch included (dump `drops: []`) |
| Light | Emission 0, filterLight 0, transparent |
| Collision / outline | Shape below; collision = outline (you can stand on it, 8/16 tall) |
| Map colour | NONE/0 `[verify]` |
| Sound | Wool-like soft set `[verify exact group]` |
| Flammable | No |
| Fuel | Not fuel |
| Push reaction | Destroy (piston pops it, no drop) `[verify]` |
| Waterloggable | No |
| Note-block instrument | Default harp `[verify]` |
| Support | Needs a sturdy top face below; losing support pops it (no drop) `[verify]` |

### 1.2 Geometry — the shrinking model

Whole cake: box **(1,0,1)–(15,8,15)** in sixteenths (14×8×14,
centred, half height). Each bite removes a 2/16 slice from the
**west** side: `min.x = 1 + 2×bites`, so bites=6 leaves a
2×8×14 sliver at x 13–15. The exposed cut face uses
`cake_inner`; outer sides `cake_side`, top `cake_top`, bottom
`cake_bottom` — 4 tiles, all verified present in Faithful 32x and
64x clones, single-frame. UVs are cropped to the box, not
stretched: the top texture loses its western strip per bite.

This is single-box-per-state geometry (unlike candle clusters), so
it fits the existing `NonFull` extents mechanism **if** extents
become per-state (7 boxes) and UV cropping is exact. Today
`zc-meshing::non_full_extents` is a hand table with a centred
8/16 fallback and `adjust_uv` only partially crops; physics has a
duplicated extents table that must agree or standing on a bitten
cake floats/clips. The cut-face tile switch (`cake_inner` on the
west face only when bites>0) needs per-face tile selection keyed
on state — `tile_for_face` is central, so this is one arm, but it
must not leak `cake_inner` onto the whole cake's west side.

### 1.3 Eating — the identity

- Right-click a placed cake (empty hand or any item not otherwise
  usable on it) eats one slice instantly: `bites += 1`; eating at
  bites=6 removes the block.
- Each slice restores **2 hunger (1 shank) and 0.4 saturation**
  `[verify saturation]`; whole cake = 14 hunger / 2.8 saturation
  across 7 slices.
- Cake slices can be eaten **even at full hunger** (unlike held
  food) `[verify]` — pin this negative before implementing, it is
  the classic cake quirk.
- Eating is not a held-food use action: no eat animation/timing,
  no item consumption, multiple players can share one cake.
- Sneak-right-click places a block against it instead (sneak-bypass
  convention); without sneak, right-click with a block in hand
  still eats rather than places `[verify]`.
- Placing: cake item places bites=0 on a sturdy top face; it
  cannot be placed in mid-air or on a wall/ceiling.

### 1.4 Comparator output

Analog output = **`(7 − bites) × 2`**: whole 14, bites=6 → 2,
absent 0. Read through a comparator facing the cake (directly or
through one solid block). This is the same missing analog channel
as target/daylight-detector/sculk-sensor: `source_powers_direction`
is boolean, and no comparator block exists. Cake is the simplest
analog source (pure function of state, no ticker), so it is a good
first pin test for that seam: 14/12/…/2/0.

### 1.5 Recipe and sources

Shaped: 3 milk buckets (top row), sugar + egg + sugar (middle),
3 wheat (bottom) → 1 cake; **buckets return empty** (crafting
remainder). Feedstock gaps: no milk bucket, sugar, or egg items
(wheat item exists); `Recipe` has no remainder field, so the
bucket return is unrepresentable today — crafting cake would eat
3 buckets. Also: villager trades (farmer sells cake), chest loot
in some structures `[verify]`, and candle-cake interaction below.
No world generation.

### 1.6 Candle cake (family boundary)

Placing a candle on an **uneaten** cake converts it to
`candle_cake` (or dyed variant): 17 blocks × `lit` 2 states,
hardness 0.5, dump-verified (26.1 block 961). Eating a candle
cake drops the candle item and leaves cake at bites=1; breaking
it drops only the candle; lit candle cake emits light 3 and can
be lit/extinguished like a candle; comparator reads it as whole
(14). This couples cake to the candle family wave — allocate
together or explicitly defer; do not let a plain-cake landing
silently claim the family.

## 2. Current ZaCraftntion state

- No `cake`/`candle_cake` states, item, tiles, or recipe anywhere
  in `crates/` (grep-clean); BLOCK-LIST entries unmarked.
- **No hunger/food system**: no hunger/saturation state on the
  player, no eating, no food items — cake slices would restore
  nothing. This is the hard identity blocker, shared with all
  food (carrots/potatoes/beetroots analyses hit the same wall).
- **No use-on-block seam**: `try_place` hard-codes lever toggle;
  right-click eating, sneak-bypass, and place-vs-eat precedence
  are inexpressible.
- **No analog redstone**: boolean emission only, no comparator.
- Geometry: `NonFull` single box + stretched/partial UV crop,
  duplicated meshing/physics extents tables; per-state extents
  and cut-face tile arm do not exist yet.
- Items: `max_stack` exists, so stack-1 cake item is representable
  (tools already stack 1); inventory merge respects it.
- Recipes: shaped patterns and remainders absent; milk/sugar/egg
  items absent. Creative-only until the food chain lands.
- Support-pop: neighbour updates are schedule-only; a cake whose
  support is removed would float until the immediate seam lands.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/tiles | 7 bites, stack-1 item, 4 tiles | Absent | Registration |
| Eating | Right-click slice, +2 hunger/0.4 sat | No hunger system, no use seam | **Identity** |
| Full-hunger eating | Allowed `[verify]` | Inexpressible | Identity quirk |
| Model | 14×8×14 shrinking westward, inner cut face | Centred 8/16 fallback, stretched UV | Visual (Marwan's class) |
| Comparator | (7−bites)×2 analog | Boolean only, no comparator | System |
| Drop | Nothing, ever (no Silk) | Schema drop would need explicit None | Clone trap |
| Recipe | Milk/sugar/egg/wheat, buckets return | No feedstock, no remainder | Survival source |
| Support | Sturdy below, pops unsupported | Schedule-only updates | Behaviour |
| Candle cake | 17 blocks, lit, candle drops on eat | Absent (candle family) | Family |
| Push reaction | Destroy, no drop `[verify]` | Default Normal if cloned | Clone trap |

## 4. Dependency-ordered plan

1. **Hunger/food core** (shared, owner-queued): hunger +
   saturation on player, depletion, HUD; cake is a consumer, not
   the place to invent it.
2. **Use-on-block seam** with sneak-bypass and place-vs-use
   precedence (shared with door/candle/composter/workstations).
3. **Rows + geometry**: 7 states, stack-1 item, 4 Faithful tiles,
   per-state extents (meshing+physics one source), cropped UVs,
   `cake_inner` west-face arm for bites>0, drop=None, push
   Destroy, support gate. Pin tests: extents per bites, inner
   face only when bitten, no drop at any bites.
4. **Eating arm** on the use seam: bites+1 / remove at 6,
   +2/0.4, full-hunger rule as verified.
5. **Analog seam + comparator** (shared): cake output
   (7−bites)×2 as first pin test.
6. **Recipe chain**: milk bucket/sugar/egg items, shaped recipe,
   crafting remainder for buckets.
7. **Candle-cake family** with the candle wave: conversion,
   lit/light 3, eat-drops-candle, comparator 14.

`--` held until eating + geometry + comparator land; recipe and
candle-cake as named deferrals only if Marwan accepts
creative-only cake meanwhile.

## 5. Owner questions

- Registration-first interim (7 inert rows, labelled) or hold cake
  until hunger + use seam exist, since an inedible cake is the
  fake class?
- Hunger/food core queue position — cake, crops, and campfire all
  wait on it; is it a systems-wave candidate after registration?
- Candle-cake allocated with cake or with the candle family?
