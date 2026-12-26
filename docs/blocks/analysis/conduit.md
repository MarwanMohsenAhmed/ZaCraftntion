# Conduit — deep analysis

Block: `minecraft:conduit`. ZaCraftntion: **absent entirely** —
no state, item, tile, recipe, or behaviour arm names it
(`grep conduit crates/` is empty; `docs/blocks/BLOCK-LIST.md`
lists it unmarked), and neither feedstock item
(`heart_of_the_sea`, `nautilus_shell`) exists. Allocation
needed, counts only, no ids claimed: **2 states / 1 item /
1 tile**, plus a block entity, an entity-style animated
model, particles, and the status-effect + drowning systems
it exists to drive. Faithful tile `conduit.png` verified
present in both local clones (f32+f64) — but see §1: it is
an entity sheet, not a cube tile.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **2 states**: `waterlogged` only. Dump: 26.1 block 790,
  states 15276–15277; 1.21.11 block 788, states
  15074–15075. Identical rows. Hardness **3.0**, blast
  resistance **3.0**, stack 64, self-drop,
  `emitLight` **15**, `filterLight` **1**, transparent,
  full-cube collision, pickaxe harvest gate (any pickaxe;
  hand/other tools drop nothing). Emission 15 is
  unconditional — a dry, inactive conduit on land still
  glows at full strength; do not gate it on activation.
- **It is a floating eye, not a cube**: the model is a
  small animated entity render (shell that opens when
  active, rotating inner eye that tracks the nearest
  player) inside a full-cube hitbox. `conduit.png` is the
  entity sheet for that model. Meshing it as a stretched
  full-cube tile is the candle/lever approximation class
  Marwan flagged; parity needs the block-entity render
  pass shared with chest/sign/banner. Map colour and
  note-block instrument `[verify]` against generator
  data, do not guess.
- **Activation = water + frame**: the conduit must be
  waterlogged (placed in water, or water flowed into its
  cell) **and** surrounded by a frame of prismarine,
  prismarine bricks, dark prismarine, or sea lanterns
  (mixed freely — exactly those four; prismarine
  stairs/slabs/walls do NOT count, the classic clone
  trap) arranged as three 5×5 rings in the XY, YZ, and
  XZ planes centred on the conduit, each ring's cells at
  Chebyshev distance 2 in its plane. Frame blocks
  counted = valid blocks in those ring positions,
  maximum **42** (shared corner/edge cells counted once
  `[verify exact counting]`).
  - **16 frame blocks** minimum to activate at all.
  - Effect radius scales with frame count: 16 blocks at
    minimum, **+16 per additional 7 frame blocks**, up to
    **96 blocks** at the full 42. `[verify exact steps]`
  - The frame is re-scanned periodically by the block
    entity (not on every neighbour update), so a
    just-broken frame keeps paying briefly and a
    just-completed frame activates with a delay
    `[verify cadence]`.
- **Conduit Power (the identity)**: while active, players
  in water or rain within the radius receive the Conduit
  Power status effect, refreshed continuously: prevents
  drowning (air does not deplete), grants underwater
  night vision, and speeds underwater mining (Haste-like,
  exact level `[verify]`). Leaving the water/rain or the
  radius lets it expire within seconds. It is an effect
  on players, not a property of the water — swimming
  mobs get nothing.
- **Attack**: a fully-framed conduit (all 42 frame
  blocks) periodically damages hostile mobs in water
  within **8 blocks** (4 HP per hit `[verify]`, beam
  particle to the target, roughly every 2 s `[verify]`).
  Partial frames never attack — the 42 threshold is a
  hard gate, not a scaling.
- **Recipe**: 1 heart of the sea (buried-treasure loot)
  surrounded by 8 nautilus shells (drowned drop / fishing
  / wandering trader). Neither item, nor any of their
  sources, exists here — the recipe cannot resolve and
  the block is creative-only until that chain lands; no
  substitute ingredient.
- **Negatives pinned**: no redstone output or comparator
  read; no GUI (unlike beacon — activation is purely
  structural); the frame blocks are not consumed and mine
  normally; dry conduit does nothing but glow; conduit
  power does not stack or extend from a second conduit
  (nearest/longest wins as with any effect source);
  pistons can push it `[verify]` and pushing breaks
  activation until re-framed and re-waterlogged.
- **Sounds/particles**: ambient hum while active,
  activation/deactivation sounds, bubble/beam particles
  around an active conduit and on affected players.
  None of these channels exist here yet.

## 2. Current ZaCraftntion behaviour

- Nothing: no registry row, so it cannot be placed,
  mined, given, or lit. The four frame materials DO
  exist (prismarine family + sea lantern landed in the
  prismarine/coral waves), so a player can build the
  frame today and put nothing in the middle.
- Waterlogging is absent engine-wide: water is its own
  block, never a property of a solid cell. The
  `waterlogged` state therefore has no producer — a
  landed conduit could never become waterlogged, hence
  never activate, even with the frame scan written.
  Allocation is the shared append-only decision: land
  both states now (wet half inert) or land dry-only and
  append later; every other waterloggable family faces
  the same call and they should all make it together.
- No status-effect system, no air/drowning model, no
  underwater vision or mining-speed modifier: even a
  correctly activating conduit would have nothing to
  apply. This is the same wall beacon, brewing, and
  suspicious stew hit; conduit is a consumer, not the
  place to invent the system.
- No block-entity store, no active-BE ticker, no
  particle system, no entity-model render pass for
  blocks: the frame scan, eye animation/tracking, and
  attack beam all wait on those shared substrates.
- Behaviour cannot see entities, so "players in water
  within radius" and "hostile mobs within 8" have no
  producer; both need the composition-root entity
  snapshot seam other analyses already queue.

## 3. Gap table

| Axis | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 2 (`waterlogged`) | 0 | row absent |
| Hardness/blast | 3.0 / 3.0, pickaxe gate | — | row absent |
| Emission/filter | 15 / 1, unconditional | — | row absent |
| Model | animated entity eye, opens when active | — | BE render pass |
| Activation | waterlogged + ≥16 frame blocks | no waterlogging | fluid-in-cell convention |
| Frame scan | periodic, 4 materials, ≤42 | — | active-BE ticker |
| Effect | Conduit Power (air, vision, mining) | no effects/drowning | status-effect core |
| Attack | full frame, hostiles in water ≤8 | behaviour blind to entities | entity snapshot seam |
| Recipe | heart of sea + 8 nautilus shells | neither item exists | treasure/drowned chain |
| Particles/sound | hum, bubbles, beam | none | particle/audio systems |

## 4. Plan (dependency-ordered)

1. **Shared substrates first, not conduit-specific**:
   waterlogging convention (fluid-in-cell) decided once
   for all families; block-entity store + save section;
   active-BE ticker (shared with furnace/hopper/campfire);
   status-effect core + air/drowning (shared with
   beacon/brewing); entity snapshot seam at the root.
2. **Row**: 2 states (or 1 dry + append later per the
   shared waterlogging call), 1 item, pickaxe gate,
   emission 15 / filter 1 unconditional, self-drop.
   Interim visual, if landed before the BE render pass,
   must be labelled an approximation — never claim the
   stretched cube is parity.
3. **Frame scan + activation** in the BE ticker: ring
   positions, four-material set, 16/42 thresholds,
   radius steps; pin tests for partial frame, wrong
   material (prismarine stairs must not count), dry
   conduit in a full frame (inactive), and radius at
   16/23/42 frame blocks.
4. **Effect application**: Conduit Power to players in
   water/rain in radius, refresh + expiry; pin the
   leaving-water and leaving-radius cases.
5. **Attack**: full-frame only, hostile-in-water ≤8,
   damage + cadence pins; partial frame must never fire.
6. **Model/particles/sound**: BE render pass eye that
   opens when active and tracks nearest player; hum and
   bubble/beam particles when those systems land.
7. **Recipe + sources**: heart of the sea (buried
   treasure) and nautilus shell (drowned/fishing/trader)
   chains; until then creative-only, stated plainly.

`--` held until activation + effect + attack work
end-to-end in Survival-obtainable form; a glowing inert
cube earns nothing.

## 5. Owner questions

- Land the inert row early (registration-first, per the
  2026-12-26 decision) or hold the whole block until
  waterlogging + effects exist, since a dry conduit can
  never do its one job?
- Waterlogged allocation: both states now vs dry-only,
  decided jointly with the other waterloggable families?
- Queue position of the status-effect core — conduit,
  beacon, and brewing all wait on it; which consumer
  proves it first?
