# deepslate_iron_ore — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition target. Sources:
Minecraft Wiki "Iron Ore" (accessed 2026-12-25), PrismarineJS
minecraft-data conventions per programme, current code cited inline.
Uncertain values flagged `[verify]`, never guessed.

## 0. Verdict in one paragraph

The block row is trivial — one opaque cube, hardness **4.5** (vs
iron_ore 3.0), blast 3, stone-pickaxe tier, drops 1 raw iron — and
every consumer already exists (props arm, loot drop key, raw_iron
item, Faithful tile in both packs). What does not exist is everything
that makes it *deepslate* iron ore: there is no deepslate host rock in
the game at all (terrain is stone to bedrock), so today iron veins
generate as plain `zc:iron_ore` at every depth, and the two
generation features that produce most deep iron — host-rock variant
selection and the large ore vein (deepslate iron ore + raw iron
blocks + tuff, y ≈ −60..−8) — are both absent. Shipping the row
alone gives a creative-only darker cube; parity is a terrain story,
shared with every deepslate ore variant and gated on the deepslate
block itself (BLOCK-LIST line 1142, far below this one).

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | deepslate_iron_ore | iron_ore (contrast) |
|---|---|---|
| Identifier | `minecraft:deepslate_iron_ore`, block + item, stack 64 | `minecraft:iron_ore` |
| States | 1 (no properties) | 1 |
| Hardness | **4.5** | 3.0 |
| Blast resistance | 3 | 3 (same — do not scale with hardness) |
| Tool | pickaxe, **stone tier or better** required for drops (`needs_stone_tool`) | same |
| Luminous / opacity | no / opaque full cube, filterLight 15 | same |
| Map color | deepslate-family dark grey `[verify exact id — deepslate uses its own map color, not stone's 11; confirm from data dump before landing]` | 11 STONE |
| Sound group | deepslate (distinct break/place/step set) | stone |
| Push reaction | normal (movable, sticky-pullable) | same |
| Flammable | no | no |
| Renewable | no | no |
| Tags | `iron_ores`, `mineable/pickaxe`, `needs_stone_tool` | same |

Breaking times (JE, seconds): hand 22.5 (no drop), wooden pickaxe
2.25 (no drop — below tier), stone 1.15 `[verify: Wiki table gives
iron pickaxe 1.15; stone ≈1.5]`, iron 1.15→ formula check:
`ceil(4.5·30/speed)` ticks = stone (speed 4) 34 ticks = 1.7 s
`[verify against Wiki table — our mining formula is the programme
standard, hardness 4.5 is the input that matters]`, diamond (8)
17 ticks ≈ 0.85 s, netherite (9) 15 ticks = 0.75 s, gold (12)
12 ticks but **no drop** (gold harvests wood tier only). The only
number this block contributes is hardness 4.5; everything else is
the shared mining engine.

### 1.2 Drops, Fortune, Silk Touch, smelting

- Without Silk Touch, stone-tier-or-better pickaxe: **1 raw iron**.
  Fortune multiplies the raw-iron count: I → 1–2 (avg 1.33),
  II → 1–3 (avg 1.75), III → 1–4 (avg 2.20) — standard ore Fortune
  distribution (uniform bonus roll, not per-level independent).
- **No experience from mining** (unlike coal/redstone/lapis/diamond
  ores). Some secondary sources claim 0–2 XP; that is coal's table
  copied wrongly. XP comes only from smelting: raw iron → iron
  ingot, 0.7 XP, furnace/blast furnace (blast = half time).
- Silk Touch: drops the deepslate_iron_ore block item itself. The
  silk-obtained block can also be smelted directly → iron ingot,
  0.7 XP (same as raw iron; blast furnace too).
- Wrong tool / hand / wooden / gold pickaxe: block breaks, **no
  drop** (`requires_correct_tool` + tier gate).
- Explosion: destroyed subject to blast 3; drop subject to
  explosion drop-decay (1/power) — shared explosion-loot context.
- Piston: pushed/pulled normally, no drop. Falling: not gravity.
  Waterlogging: no. Redstone: opaque conductor like stone.

### 1.3 Natural generation — three batches + host-rock rule

Iron ore is **one feature family with host-dependent variant**: a
vein cell that replaces deepslate (or tuff below y=0) becomes
deepslate_iron_ore; replacing stone/andesite/diorite/granite/tuff
above becomes iron_ore. There is no separate "deepslate iron"
distribution — depth decides via the host rock. Deepslate itself
fills y<0 with a noisy transition y 0..−8 (stone/deepslate mix), so
in the transition band both variants occur in one vein; below ≈−8
all iron is the deepslate form.

JE placed features (Wiki):

| Batch | Attempts/chunk | Vein size | Y range | Distribution |
|---|---|---|---|---|
| Upper (mountain) | 90 | 9 (blobs 0–13 placed) | 80..384 | triangle, peak 232 |
| Middle (main) | 10 | 9 (blobs 0–13) | −24..56 | triangle, peak 16 |
| Small | 10 | 4 (blobs 0–5) | −64..72 | uniform |

`discard_chance_on_air_exposure = 0` for iron (veins exposed to
caves are kept — unlike diamond/gold buried-ore rules) `[verify
per-batch; Wiki/feature data]`. Replaceable set: stone,
andesite, diorite, granite, tuff (`stone_ore_replaceables`) and
deepslate (`deepslate_ore_replaceables` = deepslate + tuff), with
the tuff-below-0 → deepslate-variant rule above. Practical
consequence: the richest deepslate-iron band is just below y=0
(middle batch still near its peak, host already deepslate), tapering
to the small batch's uniform floor down to −64.

### 1.4 Large ore veins (the deep feature)

Separately from blobs, JE generates **large ore veins**: iron veins
in the deepslate layer, roughly **y −60..−8** `[verify exact
bounds]`, long winding bodies (tens of blocks long) composed of
deepslate_iron_ore, **blocks of raw iron** (≈2% of vein cells
`[verify]`), and tuff as filler, gated by a veininess noise field
plus rarity — most chunks have none, a found vein yields hundreds
of raw iron. Copper has the mirror feature higher up (y 0..50,
granite filler). This is a distinct worldgen system (noise-driven
vein body, not blob placement), shared iron/copper, and it is the
single richest iron source in the game. It needs three blocks we
lack: deepslate (host), tuff (filler), raw_iron_block.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | **Absent.** No state, no key. `zc:iron_ore` exists (id 15, hardness 3.0, pickaxe) at `crates/zc-registry/src/builtin.rs:719`; registry at 196 states, tiles at 72 (atlas already grown past 64). |
| Props | Ore arm exists (`builtin.rs:1251`): coal/iron/gold/diamond → blast 3, map 11, `requires_correct_tool`, tier (iron = Stone), drop `zc:raw_iron`. Deepslate variant needs hardness 4.5 on the row + arm membership; map 11 would be **wrong** for it (see 1.1 `[verify]`). No `SoundGroup::Deepslate` variant exists (`zc-registry/src/lib.rs:200` — Stone/Wood/Gravel/Grass/Sand/Glass/Metal/Leaves/BambooWood/None); interim Stone, exact group is a schema addition shared by all deepslate-family blocks. |
| Items/loot | `zc:raw_iron` material exists (`zc-items/src/lib.rs:156`); `resolve_loot` schema-drop path + harvest gate exist, so correct-tool → 1 raw iron works the day the row lands. No Fortune/Silk Touch (programme-wide), no XP system, no furnace/smelting (raw iron is currently a dead-end material; iron tools exist as items with no survival source chain). Block item row for the ore itself: absent (needs 1 item id). |
| Terrain host | **No deepslate anywhere**: `grep deepslate crates/zc-terrain` = 0 hits. Underground is stone from surface to bedrock; no y<0 transition, no tuff, no raw_iron_block. World Y −64..191 (`zc-world`) vs MC −64..319 — upper iron batch (80..384, peak 232) is mostly above our ceiling; mountain iron cannot exist until height grows (owner decision, programme-wide). |
| Terrain ores | `ORE_SPECS` (`zc-terrain/src/features.rs:266`): iron = one spec, y −56..64, peak 12, base_prob 0.25, vein walk 4–7, replaces **only `builtin::STONE`** below surface. So deep iron today is plain iron_ore embedded in stone at y −56 — wrong block, wrong host, wrong hardness feel. One triangular spec vs MC's three batches; no uniform small batch to −64 (floor −56), no upper batch, no air-exposure rule (ours never places in caves by construction — replace-stone-only gives discard-0-equivalent for exposed faces, accidentally right), no large veins. Vein shape is a clamped 6-way random walk, not MC's ellipsoid blob — acceptable approximation already in place for all ores. |
| Meshing/texture | No tile. Faithful `deepslate_iron_ore.png` verified present in `~/workspace/faithful-ref/f32` and `f64`; needs bundling into both packs + `TILE_NAMES` + tile-for-face arm, same as every cube wave. No tint. |
| Creative/UI | Would appear automatically via items-not-states filter once item row exists. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block exists | row + item + tile | absent entirely | **H** |
| 2 | Hardness | 4.5 (1.5× iron_ore) | n/a; deep iron mines at 3.0 | **H** |
| 3 | Host rock | deepslate below y≈0, noisy 0..−8 transition | stone to bedrock | **H** (deepslate block's wave) |
| 4 | Variant selection | host decides iron vs deepslate_iron per cell | always iron_ore | **H** |
| 5 | Generation batches | 90×size9 upper / 10×size9 peak16 / 10×size4 uniform −64..72 | 1 spec y−56..64 peak12 size4–7 | M (density curve wrong; deep floor missing −64..−57) |
| 6 | Large ore veins | iron vein y≈−60..−8, raw iron blocks + tuff | absent | M (richest source; own system) |
| 7 | Drops | 1 raw iron, stone+ pickaxe, Fortune avg 1.33/1.75/2.20, Silk → block | schema drop ready; Fortune/Silk absent programme-wide | M (shared) |
| 8 | Smelting chain | raw iron / ore → ingot 0.7 XP | no furnace, no XP, raw_iron dead-end | M (shared) |
| 9 | Map color / sound | deepslate color `[verify]` / deepslate group | would inherit stone 11 / Stone | L |
| 10 | Blast 3, tier stone, opaque, push normal | — | arm already exact once added | — |
| 11 | Upper batch y80..384 | mountain iron | world caps at 191 | M (height decision) |

## 4. Parity plan (dependency order)

Allocation for this block: **1 state id, 1 tile id, 1 item id**
(parent serialises; no ids claimed here).

1. **Row (zc-registry + zc-meshing + packs + zc-items)** — XS.
   `opaque_cube("zc:deepslate_iron_ore", 4.5, Pickaxe)` appended;
   extend ore props arm with per-key map color (verify deepslate
   value first — do not copy 11) and drop `zc:raw_iron`, tier Stone,
   blast 3; Faithful tile bundled 32/64 + `TILE_NAMES` + face arm;
   `block_item` row. Sound: Stone interim, `SoundGroup::Deepslate`
   when the deepslate family lands (one variant, many consumers —
   do not add it for this block alone unless parent prefers).
   Tests: hardness 4.5 vs iron 3.0 asserted side by side; mining
   ticks stone pickaxe = `ceil(4.5·30/4)` = 34, wooden/gold = no
   drop, hand = no drop; loot = exactly 1 raw_iron; blast 3.
2. **Host-rock variant selection (zc-terrain)** — depends on
   deepslate block + underground stratification (stone → transition
   0..−8 → deepslate), which is the deepslate wave's work, not this
   block's. Ore placement then maps replaced-cell host → variant:
   deepslate (or tuff below 0) → deepslate_iron_ore, else iron_ore.
   Generalise `OreSpec` with `deepslate_variant: Option<BlockStateId>`
   so coal/gold/diamond/redstone/lapis/copper/emerald variants are
   data, not code. Replace-set widens from stone-only to
   stone/andesite/diorite/granite/tuff/deepslate as those hosts
   exist (igneous pockets still deferred — until then granite etc.
   simply never occur underground, replace-set is forward data).
3. **Three-batch iron distribution (zc-terrain)** — replace the
   single iron spec with middle (10 attempts, size 9, triangle
   −24..56 peak 16) + small (10, size 4, uniform −64..72); upper
   batch clipped to world height (80..191, peak unreachable) or
   omitted until height decision — owner question. Attempts/chunk
   must be translated into our cell-hash probability honestly:
   calibrate by measured blocks/chunk at peak vs MC expectation,
   assert in terrain stats test (iron count in y −8..0 band >
   y −56..−48 band; deepslate variant fraction below −8 = 100%,
   above 0 = 0%). Determinism: salts per batch, existing hash
   scheme.
4. **Large ore veins (zc-terrain, own feature)** — noise-gated
   vein body y≈−60..−8 `[verify bounds/params from Mojang worldgen
   data before coding — veininess threshold, raw-block chance,
   tuff filler ratio are not in the block dump]`; needs tuff +
   raw_iron_block rows first. Shared with copper vein. Schedule
   as its own wave; this block is a consumer.
5. **Shared systems** — Fortune/Silk loot contexts, furnace +
   XP (0.7), explosion drop-decay: programme-wide, referenced not
   built here.

`--` criteria for this block: row exact (step 1) + generates as
deepslate variant in deepslate host with three-batch curve (steps
2–3). Large veins (step 4) arguably gate `--` since they are a
primary source; owner call (question 2).

## 5. Architecture blockers

- **B1. Deepslate stratification is the real prerequisite.** Every
  deepslate ore variant (coal/iron/gold/diamond/lapis/redstone/
  emerald/copper) plus cobbled/polished/tile/brick family waits on
  the same host change: terrain underground composition by depth
  with noisy transition. That wave touches terrain stats, cave
  floors, lava basins (y −55..−53 currently in stone), and every
  ore spec's replace-set. Design once there; this analysis only
  consumes it. Sequencing trap: deepslate_iron_ore sits at
  BLOCK-LIST line 67 while deepslate is line 1142 — list order
  cannot be implementation order for generation; row-first
  (creative) now, generation when host lands, is the pragmatic
  split (same pattern as spruce_planks before spruce log).
- **B2. World height 191 vs MC 319.** Upper iron batch peak 232 is
  unreachable; mountain biomes/iron parity needs a height decision
  (sections 16 → 24, save/replay/meshing/perf on Vega). Not this
  block's call, but iron density at altitude stays wrong until then.
- **B3. OreSpec expressiveness.** One spec = one block, one
  triangle, stone-only replace. Three batches + host variants +
  uniform distribution + per-batch discard need spec fields
  (distribution enum, variant pair, replace-set) — small,
  contained in zc-terrain, benefits all ores. Do it in step 2/3,
  not per-ore hacks.
- **Non-blockers checked:** registry/tile/item append-only space
  (196 states, 72 tiles), loot/harvest engine (ready), Faithful
  tile (present both packs), mining formula (hardness input only),
  piston/blast/opacity defaults (exact).

## 6. Open questions for owner

1. Row-first now (creative cube, generation later with deepslate
   host) or hold the whole block until the deepslate wave so it
   never exists without its host? Recommendation: row-first —
   hardness/drop parity is testable now, list order preserved.
2. Does `--` require large ore veins, or is three-batch blob
   generation + variant selection enough, veins as a later feature
   wave? Recommendation: veins later (own system, copper-shared);
   note the debt in the wave report.
3. Upper iron batch: clip to y≤191 (some mountain iron, wrong
   curve) or omit until world-height decision? Recommendation:
   omit — clipped triangle peak at ceiling reads as a bug.
4. Exact generation parameters (vein bounds, raw-block %, discard
   chances, deepslate map color): pull Mojang worldgen data, or
   accept Wiki-level approximation like current ORE_SPECS?
   Recommendation: Wiki approximation for batches, Mojang data
   before large veins (noise params are not guessable).

## 7. Size estimate

Step 1 XS (one cube row + arm + tile + item + tests, add_cubes
pattern). Steps 2–3 M, mostly inside the deepslate-host wave
(shared by 8 ore variants). Step 4 L (new worldgen system).
This block alone never justifies B1/B2; it rides them.
