# copper_block — deep analysis and exact-parity plan

Status: studied, **absent entirely**. Family representative for the
oxidation cube family. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json` /
`items.json` / `recipes.json` (local `~/workspace/minecraft-data-ref/`),
Minecraft Wiki "Oxidation" / "Block of Copper" (accessed 2026-12-26),
and the current ZaCraftntion code cited inline. No state/tile/item
ids are claimed by this document; counts only.

## 0. Verdict in one paragraph

`copper_block` does not exist in the tree — no state, item, tile, or
props arm; only its feedstock landed (`copper_ore` /
`deepslate_copper_ore` / `raw_copper_block`, states 803–805, and the
`zc:raw_copper` material). The static row is trivial and identical
across the whole family (3.0/6.0, stone-tier pickaxe gate, opaque
cube, stack 64, self-drop), but the block's identity is not the
cube: it is the **oxidation state machine** — four stages
(unaffected → exposed → weathered → oxidized), each a separate
block, advanced by random ticks with a neighbour-count probability
that makes lone blocks oxidize in ~67 minutes and dense builds take
days, locked by waxing (a parallel waxed block per stage), reversed
one stage per axe scrape, and reset by lightning. Landing the
unaffected cube alone would fake parity: a copper block that never
turns green is the one thing players would notice. The family this
representative covers is 24 single-state cubes (plain / cut /
chiseled × 4 stages × waxed/unwaxed), and the same machine drives
every other copper shape in the list (stairs, slabs, doors,
trapdoors, grates, bulbs, bars, chains, lanterns, chests — 117
copper entries in `BLOCK-LIST.md`), so the descriptor + behaviour
must be built once, generically, not per shape.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:copper_block`, block + item, stack 64 | data (26.1 block 1007, item 91; 1.21.11 block 1005) |
| Block states | **1** per stage-block (no properties; stage is block identity, not a state property) | data, both versions |
| Hardness / blast | 3.0 / 6.0, identical for all 24 family cubes | data + Wiki |
| Luminous / opacity | emission 0, `filterLight` 15 (fully opaque) | data |
| Collision / shape | full cube, solid, suffocating | data |
| Waterloggable / flammable | no / no | Wiki |
| Map colour | stage-dependent (unaffected orange family; exposed/weathered/oxidized progressively teal) — exact `MapColor` ids per stage `[verify]` against generator data; do not clone one value across stages | Wiki `[verify]` |
| Note-block instrument | bass drum `[verify]` | Wiki |
| Sound group | `copper` (dedicated; waxed variants share it) | Wiki |
| Push reaction | normal | Wiki general |
| Renewable | yes (ore is finite, but drowned drop copper ingots; trial chambers) | Wiki |

Family census (dump-verified, identical 26.1 / 1.21.11):

| Shape | Unwaxed stages | Waxed stages | States | Items |
|---|---|---|---|---|
| plain (`copper_block`, `exposed_copper`, `weathered_copper`, `oxidized_copper`) | 4 | 4 | 8 | 8 |
| cut (`cut_copper` + stage prefixes) | 4 | 4 | 8 | 8 |
| chiseled (`chiseled_copper` + stage prefixes) | 4 | 4 | 8 | 8 |

Naming trap, pinned: only the unaffected plain block carries the
`_block` suffix (`copper_block`, `waxed_copper_block`); the other
stages are `exposed_copper` etc. A naive `format!("{stage}_copper_block")`
descriptor generates three wrong keys.

### 1.2 Breaking, tools, drops, XP

- **Stone pickaxe or better harvests** (`incorrect_for_wooden_tool`;
  dump `harvestTools` = stone, copper, iron, diamond, netherite
  pickaxes in both versions). Wooden/golden/hand/wrong tool breaks
  with **no drop**. Same gate as `copper_ore` — in our tier terms
  `ToolTier::Stone` + `requires_correct_tool`, *not* the any-pickaxe
  `Wood` gate most storage blocks use. Clone trap: copying the
  iron/gold block arm (iron tier) or the coal block arm (wood tier)
  are both wrong.
- Drop is itself, exactly 1, every stage and waxed form (mining an
  oxidized block pays the oxidized item; stage is preserved through
  mining, unlike e.g. grass→dirt). No XP. Fortune/Silk irrelevant
  (self-drop already).
- Explosion behaviour is the generic cube rule (drop decay shared
  gap, not copper-specific).

### 1.3 Obtaining

- **Crafting:** 9 copper ingots → 1 copper block (3×3, table);
  reverse 1 block → 9 ingots (shapeless, inventory-legal). The
  reverse also accepts `waxed_copper_block` → 9 ingots (dump
  `recipes.json`); whether waxed exposed/weathered/oxidized unpack
  the same way `[verify]` — do not assume symmetry.
- **Cut:** 4 copper blocks → 4 cut copper (2×2, inventory-legal);
  stonecutter 1→1 for cut/chiseled/stairs/slabs `[verify counts]`.
- **Chiseled:** 2 cut copper slabs → 1 chiseled (slab family
  prerequisite), or stonecutter.
- **Waxing by crafting:** any unwaxed stage + honeycomb → waxed
  counterpart (shapeless); also in-world honeycomb use (§1.4).
- **World generation:** trial chambers contain copper blocks in
  various stages (including waxed and oxidized) — structure system,
  deferred; no terrain scatter, and do not fake one.
- **The chain is broken upstream today:** there is no
  `zc:copper_ingot` item and no furnace, so even with the row
  landed the block is creative-only until smelting (raw copper /
  ore → ingot) lands. Same dead-end the copper_ore analysis pinned.

### 1.4 Oxidation — the identity behaviour

Java rules (Wiki "Oxidation", constants as documented):

- Only **unwaxed** copper oxidizes; waxed blocks never change and
  do not count as neighbours. Oxidized is terminal.
- Driven purely by **random ticks**. On a random tick, an unwaxed
  block first passes a gate of **64/1125 ≈ 5.69%** ("pre-oxidation").
- It then scans all unwaxed copper (any shape — blocks, cut,
  stairs, slabs, doors, grates, bulbs, bars, chains, …) within
  **taxicab (Manhattan) distance 4**. If any neighbour is at a
  **lower** stage, oxidation is blocked outright this tick.
- Otherwise, with `a` = neighbours at a higher stage and `b` =
  neighbours at the same stage, the advance probability is
  `m · ((a+1)/(a+b+1))²`, where `m = 0.75` for unaffected and
  `m = 1` for exposed/weathered. (Wiki renders this as
  `c = (b+1)/(a+1)`-style algebra in places; the squared-ratio form
  above is the one consistent with the documented lone-block
  timings — re-derive against decompiled code before implementing,
  `[verify]`.)
- Consequences that must fall out of the formula, not be special-
  cased: a lone block averages ~26.7 min to exposed and ~20 min
  per later stage (~66.7 min total at random-tick speed 3, i.e.
  one random tick per block per ~1,365 game ticks); a dense wall
  of same-stage copper oxidizes orders of magnitude slower because
  `b` is large; spacing blocks ≥5 apart (outside each other's
  radius-4 scan) is the fast farm layout.
- Oxidation is **visual only** for the cube family: hardness,
  blast, drops, conduction unchanged across stages. (Bulbs/doors
  have stage-dependent function — their own analyses.)
- **Waxing:** honeycomb used on an unwaxed block converts it to the
  waxed counterpart in place (same stage/shape, other properties
  preserved), consuming the honeycomb, with particles/sound.
  Waxed texture is identical to unwaxed — the difference is
  purely behavioural, which makes a missing waxed row invisible
  until a build greens through its wax.
- **Scraping:** axe used on waxed copper removes only the wax
  (honeycomb not returned); axe on unwaxed exposed/weathered/
  oxidized scrapes back exactly one stage. Each use costs axe
  durability in Survival. Unaffected unwaxed: no effect.
- **Lightning:** a strike on unwaxed copper resets the struck
  block to unaffected and performs 3–5 random walks of 1–8 steps
  through nearby copper, scraping one stage per landed step
  `[verify walk constants]`. Waxed copper is immune. No lightning
  system exists here; record as a consumer of that wave, with the
  deoxidize entry point designed into the oxidation module now.
- Advancements ("Wax On" / "Wax Off") are consumers, not blockers.

### 1.5 Negatives pinned

- Copper **ore** and raw copper block do **not** oxidize (already
  pinned in copper_ore.md) — the oxidation descriptor must list
  members explicitly, never match on a `copper` key substring,
  which would also sweep in copper tools' block-items, torches,
  and the ore.
- Waxed blocks do not count as oxidation neighbours (a waxed
  lower-stage neighbour does **not** block a neighbour's advance).
- Rain/water do not accelerate or cause oxidation in Java (Bedrock
  differs — clone trap); submersion changes nothing.
- Stage does not affect beacon-base membership: copper block is
  **not** a beacon base material at any stage `[verify]`.
- Honeycomb waxing does not work through a crafting-grid-only
  shortcut in-world; both routes exist and both are real.

## 2. Current ZaCraftntion behaviour

- **Absent.** `grep copper` over registry/items/tiles finds only
  `copper_ore` (803), `deepslate_copper_ore` (804),
  `raw_copper_block` (805), the `zc:raw_copper` material, and a
  comment in `zc-items` noting the copper tool speed (5) for tools
  that do not exist. No `zc:copper_block` key anywhere.
- No `zc:copper_ingot`, no `zc:honeycomb`, no furnace/smelting, so
  no survival route to the block even if the row landed today.
- The random-tick engine exists and is the right host:
  `zc-behavior/src/lib.rs` `random_tick` dispatches per-family
  modules (`leaves.rs`, `sapling.rs`, `grass.rs`, farmland/wheat
  arms) gated on `props.random_tick`, with caller-seeded RNG —
  oxidation is one more dispatch arm plus a descriptor, provided
  the scan can read a radius-4 Manhattan neighbourhood (world
  reads are available to behavior; the scan is ~129 cells worst
  case, only after the 64/1125 gate passes, so cost is negligible).
- No use-on-block seam: honeycomb waxing and axe scraping are
  held-item-on-block actions, and the tree still hard-codes its
  few interactions (lever toggle in `try_place`, viewer-side axe
  strip). Wax/scrape must not become two more hard-coded arms;
  they are proving cases for the shared seam (with door toggle,
  hoe till, bone meal, shears).
- No `SoundGroup::Copper` variant; no `instrument` field on
  `BlockProps` (shared note-block gap); map-colour table is
  per-arm literals, so 24 arms would invite the silent-wrong-arm
  class already hit three times — descriptor-driven props or one
  merged family arm with a stage→colour lookup.
- Faithful tiles verified present in both sparse clones for the
  plain stages (`copper_block.png`, `exposed_copper.png`,
  `weathered_copper.png`, `oxidized_copper.png`) and cut/chiseled
  equivalents; waxed reuses the unwaxed tile. So the cube family
  needs **12 new tiles** (3 shapes × 4 stages), not 24.
- Atlas headroom is no longer the blocker it was for the colour
  families (32×32 = 1024 tiles since wave 29; ~373 used).

## 3. Gap table

| # | Gap | Severity | Notes |
|---|---|---|---|
| 1 | Whole family absent: 24 states / 24 items / 12 tiles | H | Counts only; parent allocates ids |
| 2 | Oxidation machine absent (random-tick gate 64/1125, radius-4 Manhattan scan, lower-stage block, squared-ratio probability, 0.75 unaffected factor) | H | The identity; cube without it is fake parity |
| 3 | Waxed counterparts + honeycomb item + waxing (craft + in-world use) absent | H | Invisible failure mode: identical texture |
| 4 | Axe scraping (wax off, then stage-by-stage) absent; no use-on-block seam | H | Shared seam, do not hard-code |
| 5 | No copper ingot / furnace → creative-only even after landing | H | Upstream chain, copper_ore analysis §3 |
| 6 | Recipes absent: 9 ingots ⇄ block, 4→4 cut, waxing shapeless, chiseled via slabs/stonecutter | M | First three landable the day ingot+honeycomb exist |
| 7 | `SoundGroup::Copper` missing; per-stage map colours unverified; no instrument field | M | Data hygiene; pin tests per stage |
| 8 | Lightning deoxidation absent (no lightning system) | L | Design entry point now, implement with weather |
| 9 | Trial-chamber generation absent | L | Structures wave; no fake scatter |
| 10 | Zero copper-block tests | M | Pin gate tier, stage preservation on mine, oxidation formula cases |

## 4. Dependency-ordered plan

1. **Descriptor first (registry):** one `COPPER_FAMILY` table —
   rows of (shape, stage 0–3, waxed bool, key, tile, map colour) —
   with explicit keys (the `_block` suffix trap, §1.1) and a
   `next_stage` / `prev_stage` / `waxed_counterpart` lookup.
   Every later copper shape (stairs, slab, door, grate, bulb…)
   adds rows, not code. Props from the descriptor: 3.0/6.0,
   `ToolTier::Stone` gate, `random_tick = !waxed && stage < 3`,
   self-drop. Guard test: every descriptor key resolves to a
   state + item; no key contains a generated wrong suffix.
2. **Rows + tiles + items:** 24 states, 24 block-items, 12 tiles
   copied from both Faithful packs (waxed shares tile). Pin tests:
   wooden pickaxe drops nothing, stone pickaxe drops self at
   every stage, mining preserves stage.
3. **Oxidation behaviour (`zc-behavior/src/copper.rs`):** dispatch
   arm in `random_tick`; 64/1125 gate via caller RNG; radius-4
   Manhattan scan over descriptor members only (explicit set,
   §1.5); lower-stage block; squared-ratio probability with the
   0.75 factor; edit to next-stage state of the same shape.
   Deterministic-seed tests: lone block advances at the documented
   mean over many trials; same-stage wall is dramatically slower;
   lower-stage neighbour blocks; waxed neighbour neither blocks
   nor counts; oxidized never advances. Re-derive the formula
   against decompiled sources before coding it (`[verify]` §1.4).
4. **Ingot chain:** `zc:copper_ingot` item; furnace smelting raw
   copper / copper ore → ingot (furnace wave); 9⇄1 block recipes
   (incl. waxed unpack `[verify]` scope); 4→4 cut recipe.
   Until the furnace lands, state plainly in the wave report that
   the family is creative-only.
5. **Use-on-block seam + wax/scrape:** honeycomb item (bees/hive
   source deferred; item + crafting waxing first), in-world wax,
   axe scrape with durability, particles/sound hooks when those
   systems exist. Land as seam arms, not `try_place` specials.
6. **Consumers later:** lightning deoxidize entry point, trial
   chambers, advancements, stonecutter routes, chiseled via cut
   slabs (slab family), copper tools (speed-5 tier already noted
   in `zc-items` header).

## 5. Owner questions

- Land the 24-cube family + oxidation in one wave, or cubes first
  (creative-only, non-oxidizing) with oxidation immediately after?
  Recommendation: one wave — a non-oxidizing copper block is the
  visible fake-parity case.
- `--` criteria: recommended after descriptor rows + oxidation
  formula tests + wax/scrape + ingot chain; not held for
  lightning/trial chambers.
- Does the oxidation descriptor wave also pull in cut stairs/slabs
  (connection/half geometry), or cubes only with shapes following
  their own geometry waves? Recommendation: cubes only; descriptor
  is shape-ready.
