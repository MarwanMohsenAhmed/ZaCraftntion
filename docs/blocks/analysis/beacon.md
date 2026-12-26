# Beacon — deep analysis

Block: `minecraft:beacon`. ZaCraftntion: **absent entirely** —
no state, item, tile, recipe, or behaviour arm names it
(`grep beacon crates/` is empty; `docs/blocks/BLOCK-LIST.md`
lists it unmarked). Allocation needed, counts only, no ids
claimed: **1 state / 1 item / 1 tile** for the block itself,
plus a block entity, a beam renderer, a GUI, and the entire
status-effect system it exists to drive. Faithful tile
`beacon.png` verified present in both local clones (f32+f64).

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **1 state**, no properties. Dump: 26.1 block 408, state
  9980; 1.21.11 block 407, state 9779. Identical rows.
  Hardness **3.0**, blast resistance **3.0**, stack 64,
  self-drop, `emitLight` **15**, `filterLight` **1**,
  transparent, full-cube collision. It glows at 15 even when
  inactive — the emission is not conditional on the pyramid.
- **It is a glass box with a core, not a cube**: the model is
  an outer glass shell, an inner obsidian base, and a small
  glowing core (the nether star). A single stretched tile on
  a full cube is the candle/lever approximation class Marwan
  flagged; parity needs the multi-box model (shell + base +
  core, core rendered fullbright) or an explicitly labelled
  interim. Map colour and note-block instrument `[verify]`
  against generator data, do not guess.
- **Activation = pyramid + sky**: the beacon must sit centred
  on a complete pyramid of **iron, gold, diamond, emerald, or
  netherite blocks** (mixed freely — the set is exactly those
  five; copper/coal/redstone/lapis blocks do NOT count, the
  classic clone trap) and have an unobstructed column to the
  sky: only transparent blocks may be above it (glass and
  stained glass pass; a single opaque block anywhere above
  kills the beam). Pyramid levels:
  - L1: 3×3 = 9 blocks; L2: +5×5 = 34; L3: +7×7 = 83;
    L4: +9×9 = 164. A layer counts only if complete and every
    layer above it is complete; breaking one block drops the
    level (and can deactivate a chosen effect it no longer
    supports).
  - The pyramid is re-scanned periodically (every 4 s with
    the effect pulse `[verify exact tick cadence]`), not on
    every neighbour update — a just-broken pyramid keeps
    paying for up to one cycle.
- **Beam**: a vertical light column from the beacon to the
  sky (rendered ~2048 blocks), visible from very far
  (beam render distance far exceeds chunk render distance
  `[verify exact]`). Passing the beam through **stained
  glass / stained glass panes tints it**; multiple stained
  layers average/mix the colour progressively, and the tint
  persists above the last glass. This makes the beam a
  per-column colour computation, not a fixed sprite. Our
  stained glass landed cutout with no beam-tint field
  (recorded in the stained-glass analysis).
- **Powers (the identity)**: chosen in a GUI by paying **one**
  iron ingot, gold ingot, emerald, diamond, or netherite
  ingot (consumed on confirm; re-choosing costs again).
  Primary powers unlock by level: **Speed I / Haste I** (L1),
  **Resistance I / Jump Boost I** (L2), **Strength I** (L3).
  At L4 a secondary slot opens: **Regeneration I**, or the
  primary raised to **level II** — never both, no
  Regeneration II, Regeneration is never a primary.
- **Pulse**: every **4 seconds** the chosen effects are
  applied to **players only** (not mobs) in a box reaching
  **20/30/40/50 blocks** (L1–L4) to each side and downward,
  and upward range + world height (effectively to the sky).
  Java box is symmetric; Bedrock is +1 north/west — do not
  clone. Duration **9 + 2×level seconds** (11/13/15/17), so
  effects linger seconds after leaving. Ambient particles,
  no HUD icon flashing like potions `[verify]`.
- **Recipe**: 5 glass + 1 nether star + 3 obsidian. The
  nether star (wither drop) does not exist here, and glass
  exists — so the recipe cannot resolve until the wither
  chain lands; no substitute.
- **Negatives pinned**: no redstone output/comparator read;
  effects do not stack from two beacons choosing the same
  power (highest level wins — the 6-beacon full-buff setup
  works by choosing differently); pyramid base blocks under
  an active beacon still mine normally; the beam does not
  light blocks (emission 15 is only the block itself);
  water/lava above blocks the beam `[verify fluid column
  rule]`; piston push reaction `[verify]` before wiring.

## 2. Current ZaCraftntion behaviour

- Nothing. Registry is at 873 states (`BUILTIN_COUNT`); no
  beacon row, item, tile in the packs, or behaviour.
- **The pyramid half is ready, the payoff half is not**: all
  five base blocks exist as rows (iron/gold/diamond/emerald/
  netherite), so a pyramid scan is implementable today — but
  there is **no status-effect system at all** (`grep` for
  effect/potion/haste/regeneration in `crates/` is empty):
  no effect instances on the player, no speed/haste/
  resistance/jump/strength modifiers, no HUD icons, no
  ambient particles. A beacon without effects is a lamp.
- **No block-entity store**: chosen primary/secondary power
  and pyramid level are BE state (shared blocker with
  chest/dispenser/furnace/vault); save v1 has no BE section,
  so a chosen power could not persist.
- **No GUI / use-on-block seam**: `zc-ui` has no container
  screens; `zc-sim` `try_place` hard-codes the lever toggle,
  so opening the power menu and consuming the payment item
  cannot be expressed. Payment items partially exist (iron/
  gold ingot, diamond, emerald; netherite ingot absent).
- **No beam renderer**: meshing/render has no tall
  translucent column, no per-column tint from stained glass,
  no far-distance beam pass. Stained glass rows carry no
  beam-tint colour field.
- **No sky-access query** exposed to behaviour (sky light
  exists in `zc-lighting`, but "column above is all
  transparent" is a different predicate from light level —
  glass passes both, but e.g. leaves/water edge cases
  differ `[verify]`), and behaviour cannot see the player,
  so the 4-second player pulse has no home (same
  entity-aware active-BE tick the furnace/vault want).
- **No wither / nether star**, so no survival source;
  creative-only until the boss chain lands.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| State/row | 1 state, 3/3, emit 15, filter 1 | absent | row |
| Model | glass shell + base + glowing core | no multi-box model | visual identity |
| Pyramid | 5-block set, L1–L4 scan, 4 s rescan | base rows exist, no scan | identity |
| Sky access | transparent column or no beam | no predicate | identity |
| Beam | sky column, stained-glass tint mixing | no renderer, no tint field | visual identity |
| Powers | 5 primary by level + L4 secondary | no effect system at all | identity |
| Pulse | 4 s, box 20–50, duration 11–17 s, players only | behaviour can't see player | identity |
| GUI/payment | choose power, 1 ingot/gem consumed | no GUI, no use seam | identity |
| Persistence | chosen powers in BE/save | no BE store | architecture |
| Source | nether star recipe | no wither/star | survival |

## 4. Dependency-ordered plan

1. **Hold the inert row, or label it**: a glowing cube that
   never beams or buffs fakes parity. If a creative building
   row is wanted, land 1 state (3/3, emit 15, filterLight 1,
   self-drop, Faithful tile) labelled creative-only, never
   `--`. Recommended: hold until step 3 at least.
2. **Status-effect core** (shared with potions/food/wither):
   effect instances with amplifier/duration/ambient flag on
   the player (and later mobs), attribute modifiers for
   speed/haste/resistance/jump/strength, regeneration tick,
   HUD icons, save persistence. This is the long pole;
   beacon is its cleanest first consumer.
3. **Block-entity store + save v2** (shared wave): beacon BE
   = chosen primary/secondary + cached level; replay hash
   includes it.
4. **Pyramid scan + sky-access predicate** in behaviour:
   exact five-block set as explicit data (never
   blast/hardness-derived), complete-layer rule, 4-second
   rescan cadence with seeded acceptance tests (9/34/83/164
   blocks, one missing corner drops a level, copper block
   in the layer invalidates it).
5. **Entity-aware active tick**: 4-second pulse, Java
   symmetric box 20/30/40/50, duration 9+2×level, players
   only, highest-amplifier-wins across beacons.
6. **Use-on-block seam + beacon GUI**: power selection gated
   by current level, payment item consumed on confirm only,
   sneak-bypass places instead.
7. **Beam renderer**: translucent column to sky, far render
   distance, stained-glass tint mixing (needs beam-tint
   colour on stained glass/pane rows), multi-box beacon
   model (shell/base/core) with the geometry wave.
8. **Wither + nether star** for the survival recipe;
   advancement/sound polish last.

## 5. Owner questions

- Land the labelled creative-only glowing row now for
  builds, or hold until effects + pyramid make it a real
  beacon? (Recommended: hold; it is the poster child for
  fake parity.)
- Status effects: build the general potion-grade system
  first, or a beacon-only buff struct that potions later
  absorb? (Recommended: general core, beacon as first
  consumer — a beacon-only struct will be rewritten.)
- `--` criteria: recommended held until pyramid + beam +
  GUI/payment + pulse land; wither source and tint mixing
  can trail only if stated.
- Beam tint: exact colour-averaging formula is
  `[verify decompiled]`; accept single-glass tint first and
  mixing later, or wait for exact?
