# sea_pickle — deep analysis

## Headline

Absent entirely: no states, item, tile, placement, or behaviour in tree
(`grep -ri sea_pickle crates/` is empty; BLOCK-LIST line 807 unmarked).
It is **not a glowing cube and not a Cross plant** — it is a
merge-on-place cluster (`pickles` 1–4 in one cell, like candle /
pink_petals / turtle eggs) whose identity is **conditional emission**:
it emits light **only while waterlogged**, scaling 6/9/12/15 with the
count, and is completely dark dry. Allocation: **8 states / 1 item /
1 tile**. The dump's `emitLight: 6` is the *minimum wet* value, not a
constant — a row cloned from glowstone/sea_lantern (always-on emission)
or from a flower (no emission, no merge) is wrong on the defining axis.

## Minecraft spec (dump-verified)

Identical in 26.1 (block 788, states 15267–15274, item 212) and
1.21.11 (block 786, states 15065–15072), cross-checked against the Wiki:

| Property | Value |
|---|---|
| States | `pickles` 1–4 × `waterlogged` = 8; default pickles=1, waterlogged=**true** (dump defaultState = first state) |
| Hardness / blast | 0.0 / 0.0 — instant-break by hand, any tool |
| Tool | none fastest in particular, **no harvest gate** |
| Collision | empty — walk/swim through; small outline box(es) only |
| Opacity | `filterLight 1`, transparent |
| Emission | **waterlogged only**: 1→6, 2→9, 3→12, 4→15; dry = 0 |
| Map colour | green class `[verify Mojang]` (dump carries none) |
| Flammability | not flammable `[verify]`; does not catch from lava |
| Stack | 64, self-drop |
| Drop count | **equals pickles** (3-cluster → 3 items), wet or dry |
| Compost | 65% |
| Fuel | not fuel |
| Sound | dedicated wet/slime-class group `[verify]` |
| Push reaction | Destroy `[verify]` (piston/water flow breaks + drops) |

### Placement / accumulation (the identity, shared seam)

- Places on top of most solid blocks **and** non-solid blocks in Java
  (e.g. fences) — Bedrock's complete-block-only rule is a clone trap.
  No soil/coral requirement for placement; coral matters only for
  bone meal (below).
- Placing another pickle item **into the same cell** increments
  `pickles` by 1 (max 4) instead of refusing; at 4, refused/no-op.
  Same merge-on-place seam as candle/pink_petals/wildflowers/
  leaf_litter/snow layers — build once, descriptor-driven.
- Placed in water it is waterlogged (and lit); placed dry it is dark.
  Water flowing in/out toggles `waterlogged` — and therefore the
  light — without breaking it (unlike ground plants, which wash away).
- Support removal breaks it and drops `pickles` items `[verify exact
  support predicate — sturdy top face vs any block below]`.

### Bone meal (the renewable loop)

- Bone meal on a **waterlogged** pickle sitting on a **living coral
  block**: the target colony grows (+1, cap 4) and new colonies of
  1–3 pickles generate on empty cells above living coral blocks within
  horizontal taxicab distance ≤ 2, at the same level or one below.
  This is the farm; it is also the only multiplication route — pickles
  never grow or spread naturally and need no light.
- Bone meal anywhere else (dry, or on stone/sand/dead coral): consumed,
  nothing happens. That wasted-consumption negative is observable and
  must be pinned, not "fixed" into a refusal.
- Living coral blocks exist in tree (states 835–839, dead 840–844),
  so the substrate predicate is expressible today; dead coral must
  **not** qualify (clone trap: same tiles family, opposite rule).

### Consumers / sources

- Smelt 1 pickle → 1 **lime dye** (+0.1 XP, Java). Lime dye item does
  not exist yet (only yellow/red dyes landed); furnace absent anyway.
- Composter 65% (composter absent).
- Generation: warm-ocean coral reefs, colonies on coral blocks;
  desert-village decoration. No warm ocean / reef / village generation
  in tree — creative-only until then, no invented recipe.
- **Not** a bee flower, **not** food, **not** dye-craftable directly
  (smelting only — some guides wrongly say crafting-grid).

### Model

1–4 small upright pickle bodies clustered in the cell (fixed quadrant
positions per count), cutout alpha, one Faithful tile `sea_pickle.png`
verified single-frame in f32 (32×32) + f64 (64×64), not bundled.
Wet form shows a pale-green glowing tip — in vanilla this is part of
the same texture/emissive rendering; our mesher has no emissive
overlay channel (Cross path hard-codes non-emissive), so a wet cluster
would light the water correctly but not *look* lit. Multi-box cluster
geometry with cropped UVs is the shared model seam; a centred
`NonFull` inset box stretched with the tile is the lever/candle fake
class and must not ship as parity.

## Current state in ZaCraftntion

- No row/item/tile. Registry is at 927 states; allocation would append
  8 states (pickles × waterlogged — allocate all 8 now, append-only,
  wet half inert until fluid-in-cell semantics land, same call as
  light/barrier analyses).
- Per-state `emission` already exists on `BlockDef`, so the 6/9/12/15
  wet ladder + 0 dry is expressible as data with zero engine change —
  the good news. `filterLight 1` maps to opacity 1.
- `zc:bone_meal` item exists but is inert (no use-on-block seam).
- Living/dead coral block rows exist (835–844) for the bone-meal
  substrate predicate.
- No lime dye, furnace, composter, warm ocean, or reef generation.

## Gaps (dependency-ordered)

1. **Merge-on-place accumulation absent** — `try_place` places the
   hotbar state verbatim into an adjacent cell and refuses occupied
   cells; increment-in-place (and the at-4 refusal) is inexpressible.
   Shared with candle/petals/snow; sea pickle is a clean proving case
   because it has no facing/quadrant-rotation state.
2. **Waterlogging semantics absent** — flag precedent only (leaves,
   mangrove roots); no fluid-in-cell, no flow-in/flow-out toggle, so
   the wet/dry emission switch — the block's identity — cannot trigger
   in-world. Placing into a water cell must produce the wet state.
3. **Count-keyed loot** — `resolve_loot` takes `&BlockDef` only, no
   state/count parameter; drop = pickles needs the same state-keyed
   loot arm as petals/cake/snow layers (descriptor, not hand arms).
4. **No use-on-block seam** — bone-meal growth/spread (taxicab-2 over
   living coral, same-or-one-below, 1–3 per new colony) plus the
   consumed-but-nothing negative; sneak-bypass included.
5. **Cluster geometry + emissive tip** — multi-box cropped-UV model
   and an emissive overlay channel; interim single box is a named
   fake, not parity.
6. **Consumers/source absent** — lime dye + furnace smelting,
   composter 65%, reef generation. Creative-only until then.

## Plan

1. Descriptor row set: 8 states, per-state emission ladder (wet
   6/9/12/15, dry 0), opacity 1, 0/0, push Destroy, item, 1 tile
   bundled in both packs; pin tests for emission ladder + dry-dark.
2. Merge-on-place seam (shared): increment to 4, refuse at 4,
   consume one item per increment.
3. Waterlogged placement + flow toggle wired to emission.
4. State-keyed loot arm (drop = pickles) incl. support-pop and
   piston/wash paths.
5. Bone-meal arm on the use-on-block seam with living-coral
   predicate + wasted-consumption negative pinned.
6. Cluster model + emissive tip; lime-dye smelting when furnace lands.

`--` held until merge + wet/dry emission toggle + count loot +
bone-meal spread work end-to-end; generation/composter as named
deferrals. Owner questions: land inert 8-state row now vs hold for
merge/waterlogging seams; emissive-tip exactness in `--` criteria.
