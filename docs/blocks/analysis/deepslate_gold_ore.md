# deepslate_gold_ore — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Gold Ore" (accessed
2026-12-25), and the current ZaCraftntion code cited inline. Values that
could not be verified against Mojang-primary data are flagged `[verify]`
rather than guessed.

## 0. Verdict in one paragraph

The block itself is a trivial clone of `gold_ore` with three changed
numbers (hardness 4.5 not 3.0, map colour 59 DEEPSLATE not 11 STONE,
deepslate sound type) and identical drops/tool/blast — one registry row,
one tile, one item, no new behaviour. Everything hard about it is
*around* it: **deepslate does not exist in ZaCraftntion** (no block, no
terrain layer — the underground is stone all the way to bedrock), tuff
does not exist either, and those two hosts are the *only* way this block
occurs naturally, because in Minecraft the variant is chosen by the host
rock the vein replaces, not by Y level. Our gold generation is also
quantitatively wrong for both variants (Y −58..20 peaking −28, veins of
3–5, stone-only replacement, no air-exposure discard, no badlands batch)
versus Minecraft's −64..32 peaking −16 in blobs of 0–13. So: land the row
now (creative-obtainable, exact mining/loot), but natural occurrence and
`--` are gated on the deepslate host layer + a host-aware ore-feature
rewrite shared by every deepslate ore, not on anything gold-specific.

## 1. Minecraft spec

### 1.1 Identity and static properties (vs `gold_ore`)

| Property | deepslate_gold_ore | gold_ore | Source |
|---|---|---|---|
| Identifier | `minecraft:deepslate_gold_ore`, block + item, stack 64 | `minecraft:gold_ore` | data + Wiki |
| States | 1 (no properties) | 1 | data (state id 130 in 26.1) |
| Hardness | **4.5** | 3.0 | data + Wiki |
| Blast resistance | 3.0 | 3.0 | data (`resistance`) |
| Luminous / light filter | emission 0, `filterLight = 15` (fully opaque) | same | data |
| Collision / shape | full cube | full cube | data `boundingBox: block` |
| Tool | pickaxe, `needs_iron_tool` (iron/diamond/netherite harvest; wood/stone/gold pickaxes break it with **no drop**) | same | data `harvestTools` (3 tools) + Wiki |
| Drops (no Silk Touch) | 1 raw gold | 1 raw gold | Wiki |
| Fortune | I: 1–2, II: 1–3, III: 1–4 raw gold (uniform count bonus, mean ≈2.2 at III) | same | Wiki |
| Silk Touch | drops the ore block itself | same | Wiki |
| Experience on mine | **none** (raw-metal ores — iron/gold/copper — give no mining XP; XP comes from smelting). Some third-party guides claim 0–7; that is the diamond/emerald range and is **not** on the Wiki page — treat as wrong | none | Wiki (absence) `[verify]` against loot table |
| Map colour | **59 DEEPSLATE** | 11 STONE | Wiki |
| Sound type | deepslate (distinct break/place/step set) | stone | Wiki `[verify]` exact group name in data |
| Flammable | no (ignite/burn odds 0) | no | Wiki |
| Friction / push reaction | default 0.6 / NORMAL (piston-movable) | same | defaults |
| Renewable | no | no | Wiki |
| Tags (block) | `gold_ores`, `mineable/pickaxe`, `needs_iron_tool`, `guarded_by_piglins` | same | Wiki data values |
| Tags (item) | `gold_ores`, `piglin_loved` | same | Wiki data values |
| Smelting | ore block → 1 gold ingot (furnace 200 ticks, blast furnace 100; smelting XP 1.0 `[verify]`) — same recipe accepts either variant; raw gold smelts identically | same | Wiki |
| Piglins | mining it angers nearby piglins even in gold armour / invisible (`guarded_by_piglins`); dropped ore item is inspected/picked up (`piglin_loved`) | same | Wiki |

Breaking times (JE, unenchanted; ticks at 20 TPS in parentheses, using
the standard `ceil(hardness × 30 / speed)` harvestable /
`ceil(hardness × 100 / speed)` non-harvestable rule our engine already
implements):

| Tool | deepslate_gold_ore | drops? |
|---|---|---|
| Hand | 22.5 s (450) | no |
| Wooden pickaxe (speed 2, wood tier) | 11.25 s (225) | no |
| Stone pickaxe (speed 4, stone tier) | 5.65 s (113) | no |
| Golden pickaxe (speed 12, wood tier) | 1.9 s (38) | no — fast but wrong tier, the classic trap |
| Iron pickaxe (speed 6) | 1.15 s (23) | 1 raw gold |
| Diamond pickaxe (speed 8) | 0.85 s (17) | 1 raw gold |
| Netherite pickaxe (speed 9, not builtin here) | 0.75 s (15) | 1 raw gold |

The 1.5× hardness is the *only* gameplay difference from `gold_ore`
(iron pickaxe: 23 ticks vs 15). Blast resistance deliberately does
**not** scale with it (3.0 both) — do not derive one from the other.

### 1.2 Natural generation — host rock decides the variant

There is no separate "deepslate gold" feature. One gold ore feature
places veins, and each vein cell takes the variant of the block it
replaces:

- Replaceable hosts: stone, granite, diorite, andesite → `gold_ore`;
  **deepslate, and tuff below Y=0** → `deepslate_gold_ore` (JE).
  Tuff at/above Y=0 gives plain `gold_ore` — the Y=0 condition is on
  the tuff rule, not a general variant rule.
- Main batch: **4 attempts/chunk**, blobs of **0–13 blocks**
  (configured vein size 9 `[verify]`), Y **−64..32**, triangular
  distribution peaking at **Y=−16**.
- Buried batch: **½ attempt/chunk** (50% chance of one), blobs 0–13,
  uniform Y **−64..−48**.
- Badlands extra batch: **50 attempts/chunk**, blobs 0–13, uniform
  Y **32..256** (badlands biomes only; almost always plain `gold_ore`
  because the hosts up there are stone/terracotta-adjacent rock — the
  deepslate variant appears from this batch only where terrain dips
  into deepslate, which at Y≥32 it normally does not).
- **Air-exposure discard:** in the main + buried batches, 50% of vein
  blocks that would be exposed to air do not generate
  (`discard_chance_on_air_exposure = 0.5`); the badlands batch has no
  discard. This is why gold is rarely visible on cave walls.
- Because the main batch peaks at Y=−16, deep inside the deepslate
  layer (deepslate is solid from Y=0 down, with a noisy stone→deepslate
  transition roughly Y=8..0 `[verify]` exact noise rule), **most gold a
  survival player ever mines is the deepslate variant**. The plain
  variant dominates only in the Y=0..32 tail and in badlands.
- No other natural source: no structures/loot-table placement of the
  block itself is known `[verify]`; obtainable otherwise only via Silk
  Touch relocation or creative/`/give`.

### 1.3 Interactions summary

- Explosion: blast 3.0, destroyed by TNT at close range like stone ore;
  drop subject to explosion drop-decay (1/power, JE) — shared loot
  context, not gold-specific.
- Piston: NORMAL push/pull. Fire/lava: does not burn or catch.
- Redstone: opaque full cube, conducts like stone.
- Support/spawn: sturdy full cube; mobs can spawn on it (irrelevant
  underground, matters if placed decoratively).
- No random tick, no gravity, not replaceable, not waterloggable
  (full cube without the property).

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| The block | **Absent.** No registry row, no item, no tile. `grep deepslate` over `crates/` returns nothing; BLOCK-LIST has it unmarked at line 65, and plain `deepslate` itself is line 1142 — the host is ~1,077 places later in the programme order than its ore. |
| Host rock | **Absent.** No deepslate (3-axis states, hardness 3.0, blast 6.0, drops cobbled deepslate) and no tuff anywhere. Terrain fill (`zc-terrain/src/lib.rs:557ff`) writes bedrock band, surface, soil, gravel pockets, then `builtin::STONE` for everything else down to `MIN_Y = -64` (`zc-world` `MIN_Y=-64`, `MAX_Y=191`). There is no stone→deepslate transition at any Y. |
| `gold_ore` row | Exists, id 16, `opaque_cube("zc:gold_ore", 3.0, ToolTag::Pickaxe)` (`zc-registry/src/builtin.rs:720`); props arm (`builtin.rs:1251ff`) shared by coal/iron/gold/diamond: blast 3.0, map colour 11, `requires_correct_tool`, tier Iron for gold, drop `zc:raw_gold`. This arm is 90% of the deepslate row already — but note it hardcodes map 11 for the whole family, so the deepslate variant needs a per-key exception (59), exactly the clone trap the planks waves hit. |
| Mining/loot | Ready. `zc-items::can_harvest` (tag + tier ≥ Iron), `break_ticks` (30/100 factor, ceil), `resolve_loot` falls through to `props.drop` = 1 raw gold; `zc:raw_gold` material item exists (`zc-items/src/lib.rs:157`), `zc:gold_ore` block item exists (line 132). No Fortune, no Silk Touch, no enchantment context in `resolve_loot` (comment there already defers it), no XP system (correctly nothing to add for gold), no furnace/smelting (raw gold and ore are both dead ends today — shared with iron/copper). |
| Sound | `SoundGroup` (`zc-registry/src/lib.rs:200ff`) has Stone/Wood/Gravel/Grass/Sand/Glass/Metal/Leaves/BambooWood/None — **no Deepslate variant**. The ore arm sets no sound, so gold ore inherits default Stone (correct for plain, wrong for deepslate). No audio engine consumes it yet, so this is data-only debt, but the variant must be added with the row or it will be forgotten. |
| Tile/texture | Faithful `deepslate_gold_ore.png` verified present in both sparse clones (`~/workspace/faithful-ref/f32|f64/assets/minecraft/textures/block/`), **not bundled**: packs contain only `gold_ore.png`; `TILE_NAMES` (`zc-render/src/resource_pack.rs:84ff`) has `gold_ore` (tile 18, `zc-meshing/src/tiles.rs:48`) and no deepslate entry. Atlas is past the old 64-tile cap (tiles already exceed 71), so no atlas blocker. One tile, all faces, no tint. |
| Gold generation | Exists but wrong in every parameter (`zc-terrain/src/features.rs:254ff` `ORE_SPECS`, `place_ores_in_column`): gold spec Y **−58..20**, peak **−28**, vein walk length **3–5**, lattice-cell probability 0.11 (not attempts/chunk), replaces **only `builtin::STONE`** below surface, no air-exposure discard, no buried batch, no badlands batch (biomes are Ocean/Plains/Forest/Desert/RockyHills — no badlands), and the random-walk vein shape is not Minecraft's blob. It also cannot cut through granite/diorite/andesite pockets even once those generate (replace-set is a single id), and it places plain `gold_ore` at Y=−58, where Minecraft would place almost exclusively the deepslate variant. |
| World height | `MAX_Y = 191` vs Minecraft 319; the badlands batch (Y 32..256) would clip at 191 even if badlands existed. Not this block's problem to fix, but exact badlands parity is impossible until height grows — flag, don't silently clamp-and-claim. |
| Piglins / Nether | No piglins, no Nether; `guarded_by_piglins`/`piglin_loved` have no consumer. Metadata only. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block exists | row + item + tile | absent entirely | **H** |
| 2 | Natural occurrence | majority of all mined gold (peak Y=−16 in deepslate) | impossible — no deepslate/tuff host, generator emits plain ore at depth | **H** |
| 3 | Host layer | stone→deepslate transition ~Y=8..0, solid deepslate ≤0 | stone to bedrock | **H** (shared, gates every deepslate ore + deep-cave look) |
| 4 | Hardness 4.5 / blast 3.0 / iron tier / raw gold drop | exact numbers above | machinery ready, row missing | M (one row) |
| 5 | Map colour 59, deepslate sound | distinct from plain ore | family arm hardcodes 11; no Deepslate sound variant | M (clone trap) |
| 6 | Generation distribution | 4 + ½ attempts/chunk, blobs 0–13, −64..32 peak −16, 50% air discard | lattice prob, veins 3–5, −58..20 peak −28, no discard | **H** (shared ore-feature rewrite; also wrong for plain gold/iron/coal/diamond) |
| 7 | Replace-set | stone/granite/diorite/andesite/tuff/deepslate, variant by host | STONE only, single-id check | **H** (shared; igneous pockets + tuff + deepslate all blocked by it) |
| 8 | Badlands batch | 50/chunk, Y 32..256, no discard | no badlands biome; MAX_Y 191 clips range | M (biome wave; plain variant mostly) |
| 9 | Fortune 1–2/1–3/1–4, Silk Touch → block | enchantment loot | no enchantments | M (shared) |
| 10 | Smelting ore/raw → ingot | furnace + blast furnace | no furnace; raw gold dead-ends | M (shared) |
| 11 | Mining XP | none | none ✓ (do not add the 0–7 some guides claim) | — |
| 12 | Piglin guard/loved tags | aggro on mine, item inspection | no piglins | L |
| 13 | Explosion drop-decay, piston NORMAL, opaque conductor | standard full cube | defaults already match once row exists | L |

## 4. Parity plan

Dependency order. Step 1 is this block; steps 2–3 are shared systems
that every deepslate ore (iron/coal next in BLOCK-LIST, then lapis/
redstone/diamond/emerald/copper) needs identically — build once, do not
special-case gold.

### Step 1 — the row (independent, do first)

Allocation: **1 state id, 1 tile id, 1 item id** (parent serialises;
registry is at `BUILTIN_COUNT = 196` at analysis time — claim no ids
here).

- Registry: append `zc:deepslate_gold_ore` as `opaque_cube(..., 4.5,
  ToolTag::Pickaxe)`. Extend the ore props arm (`builtin.rs:1251ff`) to
  include the key for blast 3.0 / requires-correct-tool / tier Iron /
  drop `zc:raw_gold`, with a per-key map-colour exception: deepslate
  variants 59, plain 11. Better: split the arm's map colour into a
  match on key now, because deepslate iron/coal (next blocks) hit the
  identical trap — write the pattern once.
- `SoundGroup::Deepslate` variant + set it on this row (data-only until
  audio lands; plain gold ore stays Stone).
- Meshing: one tile constant, all faces, `TintChannel::None`; bundle
  Faithful 32x + 64x `deepslate_gold_ore.png` (verified in both sparse
  clones), add to both `pack.toml`s and `TILE_NAMES`, keep the
  Faithful credit/license hygiene already in the packs. Procedural
  fallback: dark-grey ore pixel variant in `zc-render/src/atlas.rs`
  next to the existing `GOLD_ORE` arm (missing-tile path only).
- Items: `block_item("zc:deepslate_gold_ore", ...)` appended (append-only
  ids); creative inventory picks it up via the items-not-states filter.
  No fuel, stack 64 (item default `[verify]` max_stack handling).
- No behaviour code. Mining/loot/piston/lighting/spawn all fall out of
  the row + existing engines.

### Step 2 — deepslate host layer (shared prerequisite for occurrence)

This is the `deepslate` block's own wave (BLOCK-LIST 1142) pulled
forward in effect, because without it step 3 has nothing to replace.
Minimum slice needed by ores: deepslate block (axis x/y/z states,
hardness 3.0, blast 6.0, pickaxe any tier, drops cobbled deepslate —
which itself needs a row/item/tile), Faithful side/top tiles, terrain
transition (noisy blend ~Y=8..0, solid ≤0; exact Minecraft noise rule
`[verify]` from Mojang worldgen data — do not invent a gradient and
call it parity), and stats accounting (`stone_blocks` split). Tuff
(hardness 1.5, blast 6.0 `[verify]`) is the second host; it generates
in blobs in the deepslate layer and as dripstone-cave floors — its
generation can lag, but the ore replace-set (step 3) must name it from
the start so tuff's arrival doesn't require an ore rewrite.
Owner decision (section 6): pull deepslate forward vs ship ore rows
creative-only until BLOCK-LIST order reaches it. Recommendation: pull
the *layer* forward with the deepslate-ore cluster (gold/iron/coal are
consecutive in the list) — deep caves currently look wrong everywhere
below Y=0 anyway, which is the owner's stated visual-fidelity priority.

### Step 3 — host-aware ore feature (shared rewrite, `zc-terrain`)

Replace the `OreSpec` lattice/walk with a Minecraft-shaped feature,
parameterised per ore (this fixes plain gold, iron, coal, diamond
distributions in the same change — coordinate so their analyses, when
written, reference this design instead of re-deriving it):

- Per-ore config: attempts/chunk (integer + fractional via seeded
  Bernoulli), height distribution (triangular peak or uniform band),
  blob size, air-exposure discard chance, replace-set with
  host→variant mapping:
  `{stone, granite, diorite, andesite} → gold_ore`,
  `{deepslate} → deepslate_gold_ore`,
  `{tuff} → deepslate_gold_ore if y < 0 else gold_ore`.
  The mapping is data per ore family (stone/deepslate variant pair),
  not gold code.
- Gold parameters: main 4/chunk triangular −64..32 peak −16; buried
  ½/chunk uniform −64..−48; both discard 0.5 on air exposure; blob
  0–13 (configured size 9 `[verify]` against Mojang
  `configured_feature` data before locking the blob algorithm —
  Minecraft's blob is a union of spheres along a random axis, not our
  6-way walk; approximate shape is an owner-visible deviation to state,
  not hide).
- Determinism: keep the pure seed/coords property (neighbourhood
  evaluation across chunk borders, as `place_ores_in_column` already
  does with ±3 padding; blob radius may exceed 3 — padding must grow
  to the blob bound or veins clip at borders, assert in tests).
  `ore_abundance_scale` config multiplies attempts, documented as a
  deviation knob (default 1.0 = Minecraft).
- Badlands batch: defer to badlands biome wave; record parameters
  (50/chunk, uniform 32..256, discard 0) in the config as a disabled
  entry so it isn't rediscovered later. Note MAX_Y=191 clipping.
- Stats: split `gold_ore_blocks` into plain/deepslate counts (terrain
  probe/bench/tests consume these; update deliberately).

Interim option if step 2 is deferred: emit `deepslate_gold_ore` by
Y<0 while host is still stone. **Not recommended** — deepslate ore
embedded in pale stone looks broken (the exact complaint class that
started this programme) and bakes a Y-rule that must be ripped out when
the host lands, changing worldgen hashes twice. Ship the row
creative-only instead and say so in the wave report.

### Step 4 — shared consumers (no gold-specific work)

Fortune/Silk Touch loot context in `resolve_loot` (count bonus 1..1+level
uniform; silk → ore block item, which step 1 already registers);
furnace/blast-furnace smelting (ore block and raw gold → gold ingot —
needs `zc:gold_ingot` item, currently absent `[verify]`); explosion
drop-decay; piglin tags when Nether/piglins exist. Each is programme
infrastructure; this block just becomes a data row in them.

### Tests (exact assertions)

Registry/items: row hardness 4.5, blast 3.0, map 59, sound Deepslate,
tier Iron, requires-correct-tool, drop `zc:raw_gold`; plain gold ore
still map 11 / hardness 3.0 (clone-trap regression); `break_ticks`:
hand 450, wood pick 225, stone pick 113, gold pick 38, iron pick 23,
diamond pick 17; `can_harvest` false for wood/stone/gold pickaxes and
hand, true iron+; `resolve_loot` = exactly 1 raw gold with iron
pickaxe, empty with stone pickaxe. Meshing/pack: tile resolves in both
Faithful packs, no tint, untinted-mask unchanged. Terrain (step 3):
over a fixed seed/area, deepslate-variant fraction of gold below Y=0
≈100% where host is deepslate and 0% above the transition; no gold
cell replaces a non-host block; air-exposed gold fraction measurably
below the no-discard control (discard working); vein sizes within
0–13; attempts/chunk within statistical bounds of 4.5 (assert with
wide tolerance + fixed seed, not exact counts, unless the blob
algorithm is Mojang-exact); chunk-border veins unclipped (generate
same area as one column vs neighbours, compare); determinism hash
updated deliberately with the change called out. Save/replay:
round-trip a placed deepslate gold ore (key palette).

## 5. Architecture blockers

### B1. Host-before-ore ordering (programme-level, not code)

BLOCK-LIST order puts deepslate ores at lines 65–70 and `deepslate` at
1142. Implemented strictly in list order, three ore rows land with no
natural occurrence and no way to verify generation parity, then the
host arrives ~1,070 blocks later and every ore's generation must be
revisited. The list is registry order, not dependency order; the
deepslate cluster (deepslate + cobbled deepslate + tuff + the ores) is
one dependency unit. Recommendation in section 6. No code redesign —
a sequencing decision.

### B2. Ore generation model mismatch (shared)

Current generator (lattice probability + bounded random walk +
single-host replace) cannot express attempts/chunk, triangular height
distributions, air-exposure discard, blob shapes, or host→variant
mapping. This is a rewrite of `place_ores_in_column`/`OreSpec`, not a
parameter tweak, and it changes every existing ore's distribution and
worldgen hashes. It must land once, for all ores, with before/after
counts reported (owner interrogates numbers). Exact Mojang blob
algorithm + configured-feature parameters need a data pull
(`[verify]` items in 1.2); without it we ship statistically-close
generation and must label it approximate, same precedent as igneous
pockets.

### B3. Terrain has no deep-rock stratigraphy

Fill logic is surface/soil/stone; adding a deepslate transition touches
fill, cave carving (caves currently carve stone; deepslate caves need
the host preserved around carves), gravel pockets (do they occur in
deepslate in MC? gravel blobs replace stone/deepslate/tuff `[verify]`),
lava basins, stats, and every terrain test hash. Contained in
`zc-terrain` (registry+world deps suffice), but it is the largest
single piece in this plan and belongs to the deepslate wave, with this
analysis as a consumer requirement.

### Non-blockers checked

Registry/item/tile append-only allocation (1/1/1); atlas capacity
(past 64 already); mining/loot engines (tier gate, 30/100 rule, drop
key all exist); Faithful tiles present in both resolutions; lighting/
physics/piston defaults for an opaque full cube; save palette (unique
key `zc:deepslate_gold_ore`); no random tick/gravity/waterlogging;
XP correctly absent so no XP-system dependency for this block.

## 6. Open questions for owner

1. **Sequencing:** pull deepslate (+ cobbled deepslate, tuff) forward
   to land with the deepslate gold/iron/coal cluster, or ship the three
   ore rows creative-only and wait for BLOCK-LIST order (~line 1142)?
   Recommendation: pull forward — deep underground is visually wrong
   today (stone to bedrock) independent of ores.
2. **Generation fidelity:** pull Mojang configured-feature data for
   exact blob algorithm/parameters (vein size, transition noise), or
   ship statistically-matched approximation labelled as such?
   Recommendation: data pull if cheap; the distribution numbers above
   are Wiki-verified, the blob shape is the unverified part.
3. **`--` criteria:** does this block earn `--` with row + mining/loot
   + host-aware generation, while Fortune/Silk/smelting/badlands/
   piglins are still missing shared systems? Consistent with prior
   waves (no `--` awarded yet): no — mark studied, revisit when the
   shared systems land. Owner to confirm the standing rule applies.
4. **Badlands + world height:** badlands gold (Y 32..256) needs a
   badlands biome and MAX_Y beyond 191 for exactness. Defer both to
   their waves (recommended) vs clamp batch to 191 when badlands lands.

## 7. Size estimate

This block alone (step 1): XS — one row, one tile ×2 packs, one item,
one sound variant, tests; under an hour including verification, same
shape as the planks/igneous cube waves. Natural occurrence: step 2
(deepslate layer) M–L in `zc-terrain` + deepslate/cobbled rows;
step 3 (ore-feature rewrite) M, shared by all ores and fixing four
existing distributions. Fortune/Silk (M, shared), furnace (M–L,
shared), badlands (biome wave). Deepslate gold ore reaches
survival parity (find it at Y≈−16, mine it in 23 ticks with iron,
get raw gold) with steps 1+2+3; full parity rides the shared systems
in step 4. The same steps then make deepslate iron/coal (next in list)
near-free rows.
