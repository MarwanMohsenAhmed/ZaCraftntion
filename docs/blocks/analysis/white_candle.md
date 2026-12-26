# White Candle — deep analysis

Status: studied 2026-12-26. `white_candle` is absent from
ZaCraftntion: no states, no item, no recipe, no white dye. This is
the dyed-family representative; the shared cluster machinery is
fully analysed in `candle.md` and is cross-referenced, not
re-derived, here. This document pins the white-specific deltas,
corrects two stale points in `candle.md`, and records the family
allocation. Analysis only: no IDs allocated, no code or BLOCK-LIST
changed, `--` not claimed.

Allocation: white alone **16 states / 1 item / 2 tiles**; full
family 17 blocks (undyed + 16 dyed) × 16 = **272 states / 17
items / 34 tiles**, plus 17 candle-cake blocks (2 states each)
deferred with cake.

Target edition: **Java Edition**. Sources: Minecraft Wiki
"Candle", local PrismarineJS dumps (26.1 + 1.21.11, identical
rows), Faithful 32x/64x sparse clones, current ZaCraftntion code.

## Verdict

White candle is mechanically identical to the undyed candle — a
custom-model cluster block (1–4 per cell, light 3/6/9/12 when lit,
merge-on-place same colour only) — with exactly four deltas:
map colour, tiles, dye recipe, and natural generation. It must
land as one row of a 17-colour descriptor, never as a hand-cloned
block. The three blockers from `candle.md` all still stand:
multi-box cluster geometry, use-on-block seam
(add/light/extinguish), and ignition + honeycomb items. One
blocker from `candle.md` has since fallen: the atlas grew to
32×32 = 1024 tiles (454 used), so the family's 34 tiles now fit
easily — atlas capacity no longer gates the family wave.

## 1. Minecraft specification (white deltas)

| Property | White candle (Java) |
|---|---|
| Block states | `candles` 1–4 × `lit` × `waterlogged` = 16, default 1/unlit/dry |
| Dump identity | 26.1 block 945, states 23112–23127, item 1400; 1.21.11 block 943, states 22910–22925, item 1399 |
| Hardness / blast | 0.1 / 0.1, no tool gate, hand harvests |
| Light | Unlit 0; lit 3 × count (3/6/9/12); filterLight 0, transparent (dump `emitLight: 0` is the unlit default, not the lit value — clone trap) |
| Map colour | **3 WOOL** (undyed is 2 SAND; each dyed colour carries its dye map colour 15–29 — this corrects `candle.md`'s "0 NONE [verify]") |
| Item | Own item, stack 64; break/support-pop/piston drops `candles` count |
| Tiles | `white_candle` + `white_candle_lit`, verified single-frame in Faithful f32 (32×32) and f64 (64×64), not bundled |
| Sound / flammable / fuel | Dedicated `candle` sound; not flammable; not fuel; push Destroy |
| Recipe | Shapeless: 1 undyed candle + 1 white dye → 1 white candle (2×2-legal). **One-way**: dyed candles cannot be re-dyed or undyed |
| Generation | Ancient city chests (1–4, with undyed) — white is one of only two colours with structure loot; no other natural source |

Everything else is shared with `candle.md` §1: sturdy-top-face
support only, same-colour merge increment to 4 (white does not
merge into an undyed or other-colour cluster — colour mismatch
places normally/refuses per face rules `[verify]`), single `lit`
bit per cluster, lit by flint and steel / fire charge / flaming
projectile, extinguished by hand interaction, water, water
bottle, wind charge; waterlogged cannot be lit; one white candle
on an uneaten cake → `white_candle_cake` (`lit` only, light 3).

White-dye feedstock note: white dye comes from bone meal or lily
of the valley (also white tulip → light gray, not white — pinned
in the flower analyses). Bone meal item exists in tree but is
inert; the dye-conversion recipe does not.

## 2. ZaCraftntion today

- No candle of any colour: no states/items/tiles/recipes in any
  crate (grep `candle` in `crates/` is empty). Registry is at
  927 states, tiles 454/1024 — family allocation fits.
- `zc:white_dye` absent; only `zc:yellow_dye` and `zc:red_dye`
  exist (`zc-items`), so even the dye recipe's second ingredient
  is missing, on top of the missing undyed candle and honeycomb
  (only `zc:honeycomb_block` exists, not the honeycomb item).
- Shared gaps unchanged from `candle.md` §2: single-box
  `non_full_extents` (meshing) + duplicated `non_full_shape`
  (physics) with centred 8/16 fallback — a naively landed white
  candle is exactly the stretched-box fake Marwan flagged;
  `try_place` hard-codes the lever toggle, no merge-on-place, no
  sturdy-face predicate, no sneak-bypass; no flint and steel,
  fire charge, shears, or bees; no particles; loot schema needs
  the count-scaled arm (drop = `candles`).
- Per-state emission already exists in `BlockDef`, so the
  3/6/9/12 ladder is pure data once rows land; no Candle
  `SoundGroup` variant yet.

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | Multi-box cluster geometry, one shared shape source for mesher/physics/raycast (with stairs) | Blocker — identity |
| 2 | Use-on-block seam: same-colour merge increment, light, extinguish, sneak-bypass | Blocker |
| 3 | Ignition items (flint and steel, fire charge) + honeycomb item/bees for survival loop | High |
| 4 | White dye item + bone-meal/lily conversion; 14 other dyes for full family | Medium (white-specific) |
| 5 | Sturdy-top-face support predicate + support pop with count drop; count-scaled loot arm | High (shared) |
| 6 | Waterlogged convention + wash policy; Candle sound group | Medium (shared) |
| 7 | Ancient-city generation, flame/smoke particles, candle cake | Deferred with systems |

## 4. Implementation plan (dependency-ordered)

1. Shared multi-box shape model + use-on-block seam (per
   `candle.md` §4 steps 1–2) — white adds no new machinery.
2. 17-colour candle descriptor: per-colour map colour (white 3,
   undyed 2, dyed 15–29), 2 tiles per colour from Faithful both
   packs, emission 3×count on lit states, hardness/blast 0.1,
   push Destroy, opacity 0, Candle sound, item stack 64,
   count-scaled loot. Allocate all 272 states in one wave now
   that the atlas fits; waterlogged half per the standing
   append-only convention decision.
3. Placement/merge/light/extinguish arms keyed on colour
   identity: merge only into same-colour cluster, cap 4,
   preserve `lit`; colour mismatch never merges.
4. Recipes: string + honeycomb → undyed; undyed + dye → dyed
   (16 shapeless, one-way — no re-dye recipe may exist). White
   dye item + bone meal → white dye conversion lands with the
   dye-items wave.
5. Tests: emission per count/lit/colour, merge cap + colour
   mismatch refusal, map colour per colour (white 3 ≠ undyed 2),
   support pop count, waterlogged light refusal, outline boxes
   vs mesher agreement, loot count, no re-dye path.

## 5. Deferred, recorded

Candle cake family (with cake), ancient-city loot (structures),
flame/smoke particles, bees/honeycomb renewal, wind-charge
extinguish, dispenser fire-charge lighting, adventure-mode
extinguish rule.

## 6. Owner questions

1. Land all 17 colours as one descriptor wave (272 states, atlas
   now fits) or undyed first as the proving row?
2. `--` criteria: recommended held until cluster model +
   merge/light/extinguish + support pop + dye recipe work
   end-to-end; particles/ancient-city/cake excluded.
3. Inert unlit cluster interim (model + count, no ignition)
   labelled as such, or hold for the use-seam wave?
