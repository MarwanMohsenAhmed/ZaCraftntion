# stripped_cherry_log — deep analysis

Block-by-block parity programme. This is the stripped variant of the
cherry log family; the family spec, descriptor design, tests and
owner questions live in `cherry_log.md` and are **not** re-derived
here. This file confirms only what is stripped-specific: map colour,
sound, recipes (incl. hanging sign and shelf), and the strip
interaction. Sources: minecraft-data Java 26.1 local dump
(blocks/items/recipes, verified by direct read), Minecraft Wiki via
`cherry_log.md` §1, our code at HEAD `3343b38` (registry 221 states,
tiles 85/256; descriptor + spruce family landed wave 11,
`SoundGroup::CherryWood` already reserved in the enum). Headline:
mechanically identical to cherry_log except appearance, map colour
and recipe roles — **map 36 on all axes, `CHERRY_WOOD` sound** — and
it does not exist yet, because no cherry log family exists at HEAD.
It should land as 3 of the family's 12 states in the cherry_log
wave, not as its own wave. (Uncommitted working-tree family work by
the parent agent was not counted as landed here.)

## 1. Minecraft spec (stripped-specific, confirmed)

### 1.1 Row

`minecraft:stripped_cherry_log`, block id 65, states 183–185,
`axis ∈ {x,y,z}` default y, item id 153 stack 64 (dump-verified).
Hardness **2.0**, blast **2.0**, `mineable/axe`, no correct-tool
requirement (drops itself by hand; dump drops `[153]`), filterLight
15, emission 0, opaque full cube. Break ticks as cherry_log (hand
60, wooden axe 30, diamond axe 8). Pale-pink stripped grain on the
four side faces, stripped end-grain caps on the axis-perpendicular
faces — the near-black bark is gone, so a stripped cherry trunk
reads pink where the unstripped one reads dark. Placement axis from
clicked face; breaking any axis drops the one item. Silk/Fortune no
effect.

### 1.2 Map colour 36 and CherryWood sound — the two confirmations

- **Map colour 36 TERRACOTTA_WHITE on all three axes.** Stripped
  forms show the inner colour everywhere (cherry inner = 36, bark =
  43; `cherry_log.md` §1.2, Wiki Log infobox + map-colour table
  listing "Stripped Log" under 36). No axis function: a lying
  stripped cherry log is 36, where a lying unstripped one is 43.
  Clone traps: oak stripped gives 13 on all axes (wrong number,
  right shape); spruce stripped 34; copying the cherry_log axis
  rule without the stripped exception gives 43 lying (wrong);
  guessing pink gives 20 COLOR_PINK (leaves/sapling only) or 42
  TERRACOTTA_PINK (nothing cherry) — all wrong. Descriptor form:
  `map_inner` whenever the form is stripped, regardless of axis —
  exactly the landed `log_map_color` rule (`form % 2 == 1 || axis
  == 1 → map_inner`), so a cherry row `(36, 43)` needs no new code.
  Note 36 coincides with cherry_planks; that is correct, not a
  copy error.
- **Sound: `CHERRY_WOOD`, the species sound type** — stripped and
  unstripped share it; cherry is not generic-wood like spruce
  (`cherry_log.md` §1.3). Our `SoundGroup::CherryWood` variant
  already exists (`zc-registry/src/lib.rs`, reserved wave 10) but
  nothing consumes it yet: cherry_planks still rides the generic
  planks arm (Wood) and cherry_sapling is generic Grass / map 7
  instead of `CHERRY_SAPLING` / 20. The descriptor row carries
  `sound: SoundGroup::CherryWood`; the props arm must read it (or
  hardcode CherryWood in a cherry arm — either way never Wood).
  No audio engine consumes sound groups yet; this is data parity.
  ⚠ Wiki-sourced; dump carries no sound field. Note-block
  instrument bass, friction 0.6, push NORMAL, opaque redstone
  conductor, suffocates, mob-spawn surface. ⚠ Wiki-generic.
- Flammability ignite 5 / burn 5, fuel 300 ticks, smelts to
  charcoal — same as unstripped, `logs_that_burn` member, JE
  no-direct-lava-ignition quirk. ⚠ Wiki-generic.

### 1.3 Strip interaction (how this block comes to exist)

- Axe-use on a placed `cherry_log` (any axis) → stripped, **same
  axis**, 1 axe durability, irreversible; no item drop. Use beats
  placement; sneaking does not prevent stripping.
- Axe-use on `cherry_wood` → `stripped_cherry_wood`, **not** this
  block. Axe-use on stripped cherry log itself: nothing (placement
  proceeds normally).
- No other production path: no crafting recipe creates it, and it
  does not generate in trees (cherry grove trunks/branches are
  unstripped; wood/stripped variants never generate,
  `cherry_log.md` §1.4). No vanilla structure source known
  `[verify]` — survival source is strip-only, which makes the
  strip interaction load-bearing for every recipe in §1.4.

### 1.4 Recipes (dump-verified by direct read, 26.1)

Ingredient = item 153 (`stripped_cherry_log`) unless noted:

| Result | Recipe | Source |
|---|---|---|
| 4× cherry_planks | 1× any cherry log-family variant, shapeless | Wiki; dump lists only `cherry_log` → 4 (tag-flattening limitation, `cherry_log.md` §1.3) |
| 3× stripped_cherry_wood | 4× stripped_cherry_log, 2×2 shaped | dump: `[[153,153],[153,153]] → 164×3` |
| 6× cherry_hanging_sign | 6× stripped_cherry_log + 2× iron_chain (top corners) | dump: `[[400,null,400],[153×3],[153×3]] → 1006×6` |
| 6× cherry_shelf | 6× stripped_cherry_log (two rows of 3, empty middle) | dump: `[[153×3],[null×3],[153×3]] → 309×6` |
| campfire / soul campfire | 3× `#logs` bottom row (153 is a listed variant) + 3 sticks + coal / soul soil | dump variants |
| smoker | 4× `#logs` around furnace (153 listed) | dump variants |

Species-exactness is the trap in both directions: hanging sign and
shelf require **stripped cherry specifically** — unstripped
cherry_log, stripped oak/spruce, and stripped_cherry_wood must all
be rejected (negative tests §4). Conversely the planks recipe
accepts this block only as one of the four cherry variants in a
`CHERRY_LOGS` group — never via the oak `LOGS` group, which would
craft oak planks. Standing cherry_sign does **not** use stripped
logs (6 cherry_planks + stick → 3, dump-verified); do not wire it
to this block by analogy with the hanging sign. The 4→3 stripped
wood recipe needs exact-form ×4: a summed `any_of` would wrongly
accept 2 stripped log + 2 stripped wood (birch stripped analysis,
same trap).

## 2. ZaCraftntion today

- **Absent entirely at HEAD**: no registry row, item, tile, pack
  entry or recipe for any cherry log form. Around it:
  `cherry_planks` (177, map 36, fuel 300, tile 60, generic Wood
  sound), `cherry_sapling` (196/200, stalls stage 1, generic
  Grass/7). Faithful tiles present unbundled both resolutions:
  `stripped_cherry_log.png` + `stripped_cherry_log_top.png`
  (verified in f32 clone listing; cherry_log.md verified f32+f64).
- **Descriptor landed** (wave 11): `WOOD_SPECIES` rows oak /
  pale_oak / spruce with `states[form][axis]`, `map_inner`,
  `map_bark`, `sound`; const `log_family` / `log_family_state` /
  `is_log` / `stripped_form` / `log_map_color`; meshing
  `LOG_TILES` parallel table; sim clicked-face axis generic;
  viewer axe-strip via `stripped_form`; leaves anchor via `is_log`
  (pale bug fixed). Cherry is one descriptor row
  `(map_inner 36, map_bark 43, sound CherryWood)` + one `LOG_TILES`
  row + items + `CHERRY_LOGS` recipe group — zero new match arms
  in sim/viewer/leaves/meshing. Remaining hand-written seam:
  per-species props arms in `apply_minecraft_props` (spruce arm
  pattern: blast 2, map by stripped/axis key test, sound, 5/5) —
  a cherry arm must set `SoundGroup::CherryWood`, not copy
  spruce's Wood. Sapling-arm ordering trap: the sapling drop chain
  matches `starts_with("zc:cherry")` → cherry_sapling; log keys
  must be claimed by the log props arm before any such prefix can
  capture them (acacia analysis flagged the same shape) —
  regression-test that `zc:stripped_cherry_log` drops itself.
- **Consumers absent**: no hanging sign / shelf / sign blocks, no
  `iron_chain` item, no campfire/smoker, no furnace (fuel/charcoal
  consumerless), no fire engine (5/5 consumerless), no audio
  consumer for CherryWood. Hanging sign needs block-entity text +
  facing/rotation/waterlogged states (64 states in dump for
  cherry_hanging_sign) and shelf 64 states — separate sign/shelf
  system waves; do not fake inert items for them now.
- Engines already correct once the row exists: mining/loot
  (2.0/axe/self-drop), blast/piston/spawn/conduction/suffocation,
  lighting, save palette (explicit keys), creative inventory
  (axis-variant exclusion list must gain the lying states).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Existence | 3 states + item + 2 tiles (of family 12/4/4) | nothing at HEAD | High for block; XS data in family wave |
| 2 | Map colour | 36 all axes | no row; axis-rule clone gives 43 lying; pink guesses 20/42 | Low, the field clones get wrong |
| 3 | Sound | `CHERRY_WOOD` | enum variant exists, unused; planks/sapling generic | Low; data parity, no audio consumer |
| 4 | Strip source | axe on cherry_log, same axis | generic `stripped_form` ready, no cherry row to target | Medium — sole survival source |
| 5 | Planks recipe | any cherry variant → 4 cherry_planks | no `CHERRY_LOGS` group; oak `LOGS` trap | Medium |
| 6 | Stripped wood 4→3 | exact form ×4 | missing all species; summed any_of accepts mixed | Medium, shared |
| 7 | Hanging sign / shelf | 6 stripped (+2 chain) → 6 each | no sign/shelf/chain at all | Medium; separate system waves |
| 8 | Campfire/smoker `#logs` | stripped cherry is a variant | blocks absent | Low, shared |
| 9 | Leaf anchor | stripped log anchors any leaves | `is_log` generic, works once row lands | Low — falls out of descriptor |
| 10 | Fire/fuel/charcoal | 5/5, 300, charcoal | fields only, no engines | Medium, shared |

## 4. Parity plan

Land with the cherry family (cherry_log.md §4), not standalone:
descriptor row `(36, 43, CherryWood)`, 12 states form-major,
4 items `fuel_block(…, 300)`, 4 tiles (stripped side/end are this
block's two), props arm with CherryWood + map rule
stripped-or-no-axis-suffix → 36 else 43, `CHERRY_LOGS` → 4
cherry_planks. Same pass, owner permitting: cherry_planks sound →
CherryWood (family-wide data parity); cherry_sapling sound/map
fix recorded separately. Hanging-sign/shelf/campfire/smoker
recipes land with those blocks, ingredient recorded here so the
species-exactness is not lost. Allocation (claiming NO ids):
this block 3 states / 1 item / 2 tiles inside family 12/4/4;
registry 221 → 233, tiles 85 → 89/256 at HEAD counts (sibling
families in flight will move the base).

Tests (exact, when implemented): map 36 on x/y/z stripped log and
stripped wood, 43 only on lying unstripped; anti-pink assert (no
cherry log state map 20 or 42); sound CherryWood on all 12 states;
axe-strip axis=z cherry_log → stripped axis=z, durability −1,
stripped → no-op, cherry_wood → stripped wood not this block;
drop self from every axis (sapling-prefix regression); each cherry
variant → 4 cherry_planks, never oak; 4 stripped → 3 stripped
wood, 2 stripped log + 2 stripped wood → nothing; leaves beside
lying stripped cherry log anchor at distance 1; both packs resolve
stripped side/end tiles, none in tint mask. When signs land:
unstripped cherry_log and stripped oak rejected by hanging-sign
recipe.

## 5. Architecture blockers

- None stripped-specific. Inherited: recipe shape/chooser
  (planks-vs-wood one-key priority, exact-form ×4), sign/shelf
  block-entity systems, fire/furnace/audio consumers, lying-log
  UV rotation (visible on grown cherry branches, less so stripped),
  strip living in viewer not sim use-on-block. Descriptor decision
  is settled (landed wave 11) — cherry must not re-clone.

## 6. Open questions for owner

1. Cherry family allocation together (12 states) despite
   BLOCK-LIST interleaving (cherry_log 75 → stripped 86 → wood 97
   → stripped wood 105), marking this entry with the family?
   (Recommended, as spruce/birch.)
2. `cherry_planks` sound → CherryWood in the family pass, and
   cherry_sapling sound/map (CHERRY_SAPLING / 20) with it or
   deferred?
3. `--` before hanging sign/shelf exist (recommended yes —
   family+recipes+strip+anchor+map+sound, sign/shelf recorded
   deferrals), or hold?

## Uncertainty flags

- Map 36 all-axes and `CHERRY_WOOD` sound are Wiki-sourced
  (cherry_log.md §1.2/§1.3); dump carries neither field. The
  wood-axis=x/z = 43 reconciliation flagged there does not affect
  this block (stripped is 36 under every reading).
- Planks-from-stripped is Wiki semantics; dump `recipes.json`
  lists only `cherry_log` (tag flattening). Hanging sign, shelf,
  stripped wood, campfire/smoker variants are dump-exact above.
- Flammability 5/5, fuel 300, charcoal, instrument bass:
  Wiki-generic log rules.
- No structure generation source: `[verify]` if a Mojang worldgen
  pull happens; strip-only is the Wiki position carried here.

## Size estimate

**XS** inside the cherry family wave (3 states + 1 item + 2 tiles
of the family's 12/4/4, zero behaviour code under descriptor).
Standalone it would still be XS data but pointless: without
cherry_log there is nothing to strip, and without the family row
the descriptor/strip/anchor machinery cannot see it.
