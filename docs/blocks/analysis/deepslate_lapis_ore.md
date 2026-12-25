# deepslate_lapis_ore — deep analysis and exact-parity plan

Status: studied; block row landed wave 19 (`b76b52d`), state **597**,
tile 134. Java Edition is the target unless stated. Sources:
PrismarineJS minecraft-data 26.1 `blocks.json`/`items.json` (local
`~/workspace/minecraft-data-ref/`, read directly), Minecraft Wiki
"Lapis Lazuli Ore" (minecraft.wiki, accessed 2026-12-25), sibling
analyses `deepslate_coal_ore.md` / `deepslate_gold_ore.md` (shared
host-layer and XP/Fortune systems referenced, not re-derived), and
the current ZaCraftntion code cited inline. No new ids are claimed;
the parent serialises allocation.

## 0. Verdict in one paragraph

The landed row is exact where a row can be exact: hardness 4.5,
blast 3.0, stone-tier pickaxe gate, map colour 59, deepslate sound,
Faithful tile in both packs, and counted loot of 4–9 lapis lazuli
uniform — all verified below against the dump and Wiki. Unlike
deepslate coal (a rarity defined by barely-overlapping
distributions), deepslate lapis is a *mainline* ore: lapis peaks at
Y=0, exactly where the stone→deepslate transition sits, so roughly
half of all lapis a player mines is the deepslate variant. That
makes the shared gaps bite harder here than for any sibling:
**there is no natural source at all** (no lapis in terrain
`ORE_SPECS`, no deepslate/tuff host to convert), **no ore item row**
(Silk Touch relocation and `/give` cannot resolve), **no XP**
(Minecraft pays 2–5, the joint-highest ore XP with diamond/emerald
class), and no Fortune/Silk/furnace consumers. The block is
creative-placeable and survival-unobtainable; parity work is
generation + systems, not the row.

## 1. Minecraft spec

### 1.1 Identity and static properties (vs `lapis_ore`)

| Property | deepslate_lapis_ore | lapis_ore | Source |
|---|---|---|---|
| Identifier | `minecraft:deepslate_lapis_ore`, block + item, stack 64 | `minecraft:lapis_ore` | dump id 103, state 564; item exists in MC |
| States | 1 (no properties) | 1 | dump `states: []` |
| Hardness | **4.5** | 3.0 | dump + Wiki |
| Blast resistance | 3.0 | 3.0 | dump `resistance` + Wiki (does not scale with hardness) |
| Luminous / light filter | emission 0, `filterLight = 15` (fully opaque) | same | dump |
| Collision / shape | full cube, solid, suffocating | same | dump `boundingBox: block` |
| Tool | pickaxe, **stone tier or higher** (`needs_stone_tool`); wooden/golden harvest nothing | same | Wiki + dump `harvestTools` = copper/stone/iron/diamond/netherite pickaxes only (items 919/924/934/939/944) |
| Drops (no Silk Touch) | **4–9 lapis lazuli**, uniform, mean 6.5 | same | Wiki; dump `drops: [901]` = lapis_lazuli |
| Fortune | multiplier on the 4–9 roll: I max 18 (mean ≈8.67), II max 27 (mean ≈11.38), III max 36 (mean 14.3) | same | Wiki ore-bonus formula [verify means against Mojang loot data] |
| Silk Touch | drops the deepslate_lapis_ore block itself, no lapis, no XP | same (own variant) | Wiki |
| Experience on mine | **uniform 2–5 points** as orbs, no Silk Touch only; Fortune does not affect XP; explosion gives none | same | Wiki |
| Map colour | **59 DEEPSLATE** | 11 STONE | Wiki |
| Sound type | deepslate | stone | Wiki |
| Note-block instrument | bass drum | bass drum | Wiki [verify variant] |
| Flammable / waterloggable / renewable | no / no / no | same | Wiki |
| Friction / push reaction | default 0.6 / NORMAL (piston-movable) | same | defaults |
| Tags (block) | `lapis_ores`, `mineable/pickaxe`, `needs_stone_tool`, `overworld_carver_replaceables` [verify exact set] | same | Wiki data values |
| Smelting | ore block → 1 lapis lazuli + 0.2 XP stored in furnace (200 ticks; blast furnace 100 [verify]) — strictly worse than mining it (4–9 + 2–5 XP), exists for Silk-Touched stock | same recipe slot | Wiki [verify XP value] |

Breaking times (JE, unenchanted; ticks at 20 TPS,
`ceil(hardness × 30 / speed)` harvestable /
`ceil(hardness × 100 / speed)` non-harvestable — the rule
`zc-items::break_ticks` already implements):

| Tool | deepslate_lapis_ore | drops? |
|---|---|---|
| Hand | 22.5 s (450) | no |
| Wooden pickaxe (speed 2, wrong tier) | 11.25 s (225) | no |
| Golden pickaxe (speed 12, wood tier) | 1.9 s (38) | no — fast but invalid tier |
| Stone pickaxe (speed 4) | 1.7 s (34) | 4–9 lapis + 2–5 XP |
| Copper pickaxe (speed 5, not builtin here) | 1.35 s (27) | yes |
| Iron pickaxe (speed 6) | 1.15 s (23) | yes |
| Diamond pickaxe (speed 8) | 0.85 s (17) | yes |
| Netherite pickaxe (speed 9, not builtin here) | 0.75 s (15) | yes |

The 1.5× hardness over plain lapis (stone pickaxe 34 vs 23 ticks)
is the only mining-feel difference; tier, drops, XP and blast are
identical. Clone traps: copying `lapis_ore` hardness 3.0, copying
deepslate *coal* tier (any pickaxe — wrong, lapis keeps stone
tier), and deriving blast from hardness (4.5 would be wrong).

### 1.2 Natural generation — peak sits on the deepslate seam

No separate deepslate feature; both lapis batches place cells and
each cell takes the variant of the host it replaces (Wiki):

- **Main batch** (`ore_lapis`): 2 attempts/chunk, blob size 0–10
  (configured size 7 [verify against Mojang data]), trapezoid
  Y −32..32 **peaking at Y=0**, no air-exposure discard.
- **Buried batch** (`ore_lapis_buried`): 4 attempts/chunk, blob
  0–10, uniform Y −64..64, **100% discard on air exposure** —
  buried cells only, never cave-visible.
- Replaceable hosts: stone, granite, diorite, andesite, tuff,
  deepslate. Replacing **deepslate → deepslate variant** at any Y;
  replacing **tuff below Y=0 → deepslate variant**, tuff at/above
  Y=0 → plain variant (same tuff rule as gold/coal).

Why this variant matters more than its siblings: the main batch
peak (Y=0) coincides with the noisy stone→deepslate transition
(Y≈8..0, solid deepslate at/below 0), so the densest lapis in the
world is split between variants by the host roll, and everything
below Y=0 — including the buried batch's whole lower half — is
deepslate variant. A player branch-mining at Y=0 for enchanting
lapis meets this block constantly. Contrast deepslate coal
(near-nonexistent) and deepslate gold (deep but off-peak): lapis
is the variant whose absence most distorts the survival loop,
because lapis is a consumable (enchanting) needed in bulk, and
4–9 per ore at Y=0 is the intended supply.

Interim-hack warning (shared with siblings): a "variant by Y<0"
emission rule would be *less* wrong here than for coal, but still
wrong in the transition band (plain lapis legitimately occurs at
Y=1..8 in deepslate pockets, deepslate lapis in tuff below 0, and
host identity — not Y — decides). Do not ship it; the host layer
is the fix (`deepslate_gold_ore.md` steps 2–3).

### 1.3 Consumers of the drop

Lapis lazuli item feeds: enchanting table (1–3 per enchant,
absent system), lapis block 9⇄1 (landed wave 19), blue/light-blue
dye recipes [verify exact set], banner patterns, decorated pots
[verify]. None of the enchanting/dye consumers exist yet, so even
creative-mined lapis currently dead-ends at the block recipe.

## 2. Current ZaCraftntion behaviour (HEAD `30b2241`)

Verified correct:

- Registry state **597** `zc:deepslate_lapis_ore`,
  `opaque_cube(..., 4.5, ToolTag::Pickaxe)`
  (`crates/zc-registry/src/builtin.rs:1999`), const
  `DEEPSLATE_LAPIS_ORE` (line 136).
- Props arm shared with plain lapis (lines 2247–2262): blast 3.0,
  map 59 via `starts_with("zc:deepslate")`, `SoundGroup::Deepslate`,
  `tool_tier = Stone`, `requires_correct_tool = true`,
  drop key `zc:lapis_lazuli`. Tier gate is real: wooden/golden
  pickaxe mine slowly and drop nothing via `can_harvest`.
- Counted loot in `zc-items::resolve_loot` (lines 540–544):
  `4 + next_bounded(6)` = uniform 4–9, mean 6.5, matching Wiki.
  This is the correct shape (counted loot, not schema drop) —
  the schema `p.drop` single-item path is correctly bypassed.
- Tile 134 (`zc-meshing/src/tiles.rs:279,558`), Faithful PNG
  bundled in both 32x/64x packs, `pack.toml` entries both packs,
  `TILE_NAMES` row present (drift guard covers count).
- `zc:lapis_lazuli` material item exists; 9⇄1 lapis block
  recipes landed. Creative inventory lists the ore
  (registry-driven), so it is placeable and mineable in creative
  testing today.

Gaps, in dependency order:

1. **No natural generation — survival-unobtainable (the headline
   gap).** `zc-terrain` `ORE_SPECS` has exactly four ores
   (coal/iron/gold/diamond, invented bands); lapis is absent
   entirely, plain and deepslate. There is also no deepslate or
   tuff host block in the registry, so even a lapis spec could
   only emit the plain variant into stone. Both batches, the
   trapezoid peak at Y=0, the buried batch's 100% air-exposure
   discard, and host-variant selection are all missing. Until
   the host layer + host-aware ore feature land, this block (and
   its plain sibling) exist only via creative/`/give`-style
   placement.
2. **No ore item row.** `ITEMS` has `zc:lapis_lazuli` and
   `zc:lapis_block` but no `zc:deepslate_lapis_ore` (nor
   `zc:lapis_ore`) block item. Consequences: `/give
   deepslate_lapis_ore` cannot resolve, and when Silk Touch
   lands there is no item for it to drop — the wave-12
   missing-item failure mode, pre-positioned. Fix is two
   append-only `block_item` rows (plain + deepslate) plus
   extending the key-resolution guard to ore self-drop keys.
3. **No XP.** Minecraft pays uniform 2–5 XP on mine (no Silk).
   There is no XP orb/level/HUD/save system and `resolve_loot`
   has no XP channel (shared with coal 0–2; lapis is the bigger
   loss — 2–5 is diamond-class). Recorded in wave-10 deferrals;
   lapis raises its priority because enchanting consumes both
   lapis *and* levels from the same mining trip.
4. **No Fortune / Silk Touch.** `resolve_loot` takes no
   enchantment context (comment at line 517 acknowledges).
   Fortune III should average 14.3 lapis/ore (max 36) — over
   double the current fixed 6.5 mean — and Silk should return
   the block (needs gap 2 first). Enchanting itself is absent,
   so this is correctly sequenced after the enchantment core,
   but the loot signature change should be designed once for
   all counted-loot ores (lapis, nether gold, coal, redstone,
   diamond, emerald).
5. **No furnace/smelting.** Ore → 1 lapis + 0.2 XP [verify]
   cannot be expressed; shared furnace deferral. Low value
   (mining dominates) but part of exact parity and the only
   use for Silk-Touched ore stock besides decoration.
6. **Explosion loot decay absent.** TNT-blasted ore should drop
   with probability 1/power; current explosion path has no
   per-block drop decay (shared, wave-10 deferral). No XP from
   explosion is already correct by absence.
7. **Zero tests name this block.** Nothing pins hardness 4.5 /
   blast 3.0 / map 59 / stone-tier gate (wooden pickaxe drops
   nothing, golden too) / loot bounds 4 and 9 / break ticks
   34 (stone) and 225 (wooden, no drop). The shared props arm
   means a plain-lapis edit can silently move the deepslate
   numbers; the anti-clone pins are hardness and map colour
   differing while tier/loot stay equal.
8. **Downstream consumers absent.** Enchanting table (the
   reason lapis exists), dye recipes, banner patterns — lapis
   lazuli currently only compacts into a block. Recorded so
   the enchanting wave knows its supply side is this block at
   Y=0.

## 3. Exact-parity plan (dependency order)

1. **XS, now:** append `zc:lapis_ore` + `zc:deepslate_lapis_ore`
   block-item rows at `ITEMS` end; add pin tests (hardness/blast/
   map/tier gate/loot bounds/break ticks above, both variants
   asserted as a pair). No behaviour change beyond `/give`.
2. **Host layer (shared, `deepslate_gold_ore.md` steps 2–3):**
   deepslate + tuff blocks, noisy Y≈8..0 transition, host-aware
   ore placement with replace-sets {stone, granite, diorite,
   andesite → plain; deepslate → deepslate; tuff → deepslate iff
   Y<0}. Lapis then needs only its two batch specs: main
   2/chunk trapezoid −32..32 peak 0 size 7 [verify], buried
   4/chunk uniform −64..64 size 7 discard-on-air 1.0. Validate
   by counted distribution over generated chunks (peak at Y=0,
   variant split across the seam, buried batch never
   air-adjacent), not by eyeballing one cave. Exact parameters
   from Mojang configured-feature data when pulled — do not
   hand-tune `base_prob` to look right.
3. **XP core (shared):** orb entity, level curve, HUD, save,
   `BlockProps.xp_range` or loot XP channel; lapis 2–5, coal
   0–2 in the same pass. Silk suppresses XP.
4. **Enchantment context in `resolve_loot` (shared):** Fortune
   multiplier formula for counted ores (lapis means
   6.5/8.67/11.38/14.3), Silk self-drop via gap-1 item rows.
5. **Furnace (shared):** smelt ore → 1 lapis + stored XP;
   blast-furnace acceptance [verify].
6. **Explosion drop decay 1/power (shared).**

Architecture blockers: none specific to this block. It rides the
host-layer, XP, enchantment-context and furnace systems already
identified by sibling ore analyses; the only lapis-specific data
are the two batch specs and the 2–5 XP range.

## 4. Owner questions

1. `--` scope: row-exact now vs held until natural generation
   (step 2) makes it survival-obtainable? Recommend **hold** —
   unlike deepslate coal, this variant is mainline supply, so
   creative-only status is a real gameplay hole, not a rarity
   footnote. Decide once for all deepslate ores, but lapis is
   the strongest case for holding.
2. Generation parameters: accept Wiki batch numbers now
   (2 + 4 attempts, trapezoid −32..32 peak 0, buried uniform
   −64..64, size 7) or block on the Mojang configured-feature
   pull? Recommend Wiki numbers with counted-distribution
   validation, parameters marked for replacement.
3. XP priority: lapis + enchanting are one loop; does XP core
   jump ahead of other deferred systems (fire, waterlogging)
   so the enchanting wave isn't supply-blocked twice?

## 5. Uncertainty flagged

- Blob configured size 7 vs Wiki prose "0–10" — reconcile from
  Mojang data; do not assert both.
- Fortune means computed from the standard ore-bonus multiplier;
  verify against Mojang loot tables (base roll then multiplier
  vs independent rolls changes variance, not mean).
- Smelting XP 0.2 and blast-furnace acceptance [verify].
- Note-block bass for the variant, exact tag set, dye/banner/
  pot consumer list [verify] at their waves.
- Map colour 59 and sound type are Wiki-sourced (dump has no
  map colours); consistent across all deepslate ore siblings.
