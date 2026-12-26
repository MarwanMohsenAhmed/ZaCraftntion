# medium_amethyst_bud — deep analysis and exact-parity plan

Status: studied; block absent entirely from the tree. Second of the
four amethyst growth stages (small -> **medium** -> large ->
cluster), all sharing one attachment/growth machine — see
`small_amethyst_bud.md` for the shared machine in full; this file
pins the medium stage's own data and deltas so the family
descriptor cannot clone the wrong row.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
/ `items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft
Wiki "Amethyst Cluster" (accessed 2026-12-26), sibling analyses
`small_amethyst_bud.md` / `amethyst_cluster.md` / `amethyst_block.md`,
and the current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

`medium_amethyst_bud` is absent entirely — no states, item, tile,
or behaviour (`grep -rn medium_amethyst crates/` is empty) — and it
is not a cube but a six-direction attached crystal: **12 states**
(`facing` x `waterlogged`), hardness/blast 1.5/1.5, emission **2**,
`filterLight` 0, map colour 24 COLOR_PURPLE, pickaxe-fastest with
**no harvest gate** (the dump lists no `harvestTools` for any bud,
unlike `amethyst_block`/`budding_amethyst`; cloning the sibling
arm's any-pickaxe gate would slow hand-breaking from the correct
2.25 s to 7.5 s through our mining factor). Its identity is
positional: it is *created* only by budding amethyst advancing a
small bud, it *advances* to large only while attached to budding
amethyst, and it drops **nothing** except itself under Silk Touch
(no shards — those start at the cluster). The host pieces are
partly present — budding amethyst is landed as inert state 816,
the random-tick engine with caller-seeded RNG exists, and the
Faithful tile is verified in both clones — but the sturdy-face
support predicate, clicked-face attachment placement, support-pop,
multi-box crystal model, waterlogging semantics, Silk Touch loot
context, and geode generation are all absent. An inert NonFull
row with a stretched tile would repeat the lever/candle
fake-parity class and must not be reported as parity. Allocation:
**12 states / 1 item / 1 tile** for this block; the family is
4 blocks x 12 states / 4 items / 4 tiles and should land as one
descriptor wave, not four solos.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:medium_amethyst_bud`, block + item, stack 64 | data (block 982 / item 1417 in 26.1; block 980 / item 1416 in 1.21.11) |
| Block states | 12: `facing` (down/east/north/south/up/west, default `up`) x `waterlogged` (default false) | data (states 23428-23439 in 26.1; 23226-23237 in 1.21.11), Wiki |
| Hardness / blast | 1.5 / 1.5 | data (`hardness`/`resistance`) + Wiki |
| Tool | pickaxe fastest, **no harvest gate** — hand breaks at the correct-tool rate and drops nothing either way | data (no `harvestTools` key, both versions) + Wiki breaking table |
| Breaking time | hand 2.25 s, wooden 1.15, stone 0.6, copper 0.45, iron 0.4, diamond 0.3, netherite 0.25, golden 0.2 (identical all four stages) | Wiki |
| Drops | nothing without Silk Touch (any tool, piston pop, explosion, support loss); itself with Silk Touch on **any** tool; **no amethyst shards at this stage** | Wiki; data `drops: []` |
| Luminous | emission **2** (small 1, large 4, cluster 5 — ladder, not a family constant) | data `emitLight: 2` + Wiki |
| Light filtering | `filterLight = 0`, transparent | data + Wiki |
| Waterloggable | yes, real Java state | data + Wiki |
| Map colour | 24 COLOR_PURPLE (same as amethyst/budding) | Wiki |
| Sound | dedicated `medium_amethyst_bud` sound type + amethyst chime overlay (see §1.3) | Wiki |
| Flammable | no; does not catch fire from lava | Wiki |
| Note block instrument | harp (default) | Wiki |
| Piston | push reaction Destroy — popped off, drops nothing; never pushed/pulled as a block | Wiki (pushed-off breaking) [verify push-reaction enum decompiled] |
| Shape | medium crystal cluster anchored to the support face, pointing along `facing`; larger than small, smaller than large; outline/collision extents per facing [verify Mojang model — do not guess] | Wiki renders |
| Spawn surface / beacon base / fuel / comparator | no / no / no / none | family negatives [verify spawn] |

Dump-verified identical in 26.1 and 1.21.11 on every field above
except numeric ids. Clone traps to pin before any row lands:

1. **Harvest gate.** `amethyst_block` (815) and `budding_amethyst`
   (816) carry an any-pickaxe gate (`tool_tier = Wood`,
   `requires_correct_tool = true`, `builtin.rs:3857/3864`); buds
   and cluster do not. In our mining model (`zc-items`
   `mining_ticks`: factor 30 if `can_harvest`, else 100) a cloned
   gate makes hand-breaking 7.5 s instead of 2.25 s even though
   the drop is empty either way. Correct row: `tool = Pickaxe`,
   `requires_correct_tool = false`, `drop = None` until Silk
   Touch exists.
2. **Emission ladder.** 1/2/4/5 across small/medium/large/cluster;
   the plain/budding cubes emit 0 despite the bright texture.
   Medium is 2 — not small's 1, not a rounded "family glow".
3. **No shard yield.** Only the cluster pays shards (4 pickaxe /
   2 otherwise / Fortune-scaled). A descriptor that parameterises
   loot as "shards by stage" would invent income at medium/large.

### 1.2 Obtaining and growth (the identity)

- **Natural generation:** amethyst geodes — buds/clusters on
  exposed faces of budding amethyst in the inner wall (calcite,
  then smooth basalt outside). Stage distribution on generation
  [verify Mojang feature data]. Medium buds occur naturally in
  geodes; they are not only a growth intermediate.
- **Growth machine (budding-driven, not bud-driven):** when a
  budding amethyst block receives a random tick there is a 20%
  chance to act on **one randomly selected face** of the six. If
  that face's neighbouring cell is air or a **water source**, a
  small bud appears there. If the cell already holds a bud/cluster
  attached to that face below final stage, it advances one stage
  (small -> **medium** -> large -> cluster), preserving
  `facing`/`waterlogged`. Anything else on the chosen face (solid
  block, flowing water in Java, a bud facing another way) wastes
  the tick. Per-face advance probability is 1/30 per budding
  random tick; a medium bud therefore needs two further advances
  (~1 h 8 min mean at default random-tick speed with all faces
  exposed, Wiki arithmetic) to become a harvestable cluster.
  Bedrock also grows into flowing water — Java does not; do not
  clone that.
- **Attachment rule for growth:** a medium bud advances only while
  its support (the cell opposite `facing`) is budding amethyst —
  including a player-placed Silk-Touched bud. On any other support
  it is inert decoration forever. The bud itself receives no
  growth random tick; the tick belongs to the budding block.
- **Silk Touch is the only collection route:** any Silk Touch tool
  drops the medium bud item; without it every break method (hand,
  pickaxe, piston, explosion, support loss) drops nothing. There
  is no recipe. Renewable only through the budding loop + Silk
  Touch. Note the farming consequence: harvesting a medium bud
  with Silk Touch resets that face to empty (next spawn is a
  small bud), so medium is never a shard farm.
- **Bone meal does nothing** to buds or budding amethyst
  (negative pinned — no player-triggered acceleration).

### 1.3 Placement, support, and interaction

- **Placement:** `facing` is the clicked face's direction (the bud
  points away from the support it was clicked onto); clicking a
  floor gives `facing=up`, a ceiling `down`, a wall the horizontal
  direction. Placing into a water source sets `waterlogged=true`.
- **Support:** the support cell must present a sturdy full face
  toward the bud. Wiki: placeable on full blocks and full-surface
  sides (bottom of stairs / top of upside-down stairs, bottom of
  bottom slabs / top of top slabs), never on fences, walls, panes,
  bars, chains, heads, lanterns, chests, pointed dripstone, etc.,
  and explicitly not on leaves, big dripleaf, honey blocks, or
  chorus flowers even where a face looks full. Exact predicate =
  sturdy-face test + exclusion list [verify decompiled
  `canSurvive`].
- **Support loss:** removing/converting the support pops the bud
  (drops nothing — support pop has no Silk context). Same for a
  piston pushing the support away or pushing into the bud.
- **Decoration:** a Silk-Touched medium bud can be replanted on
  any legal support in any of the six orientations; only budding
  amethyst resumes growth (to large, not restarting at small).
- **Sound:** dedicated medium-bud break/place events (between
  small and large in pitch/volume), shared cluster hit/fall/step,
  plus the family chime overlay on general interaction and the
  breaking sound + chime when hit by a projectile (Wiki sound
  table). Exact vol/pitch per event [verify Wiki table at
  implementation]. No other block family chimes like this.
- No redstone emission/conduction (non-full), no container, no
  use-on-block interaction, not replaceable, friction default.

### 1.4 Family

- `small_amethyst_bud` (emission 1) / `large_amethyst_bud` (4) /
  `amethyst_cluster` (5): identical 12-state shape and 1.5/1.5
  data; crystal model grows per stage; only the cluster drops
  shards and itself under Silk Touch. All absent here. One
  descriptor (stage -> emission, model extents, loot kind) should
  drive all four; growth transitions are stage+1 state swaps at
  the same facing/waterlogged.
- `budding_amethyst`: landed state 816, inert — no random-tick
  growth, push reaction still Normal (comment defers piston
  Block), drop `None` correct. It is the engine half of this
  block's identity and must be completed in the same wave.
- `amethyst_block`: landed state 815 (see its analysis); shard
  item, 4-shard recipe, geode shell (calcite 814, smooth basalt)
  context all recorded there.

## 2. Current ZaCraftntion behaviour

- **Absent entirely:** no `zc:medium_amethyst_bud` key, states,
  item row, tile, recipe, or behaviour anywhere in `crates/`
  (grep-verified). Registry is at 904 states at analysis time;
  this block would append 12 states (or 6 dry-only if the
  waterlogging convention defers — see §6), 1 item, 1 tile.
- **Budding host is inert:** state 816 `opaque_cube` + props arm
  (`crates/zc-registry/src/builtin.rs:3864`: blast 1.5, map 24,
  `SoundGroup::Stone`, Wood tier gate, `drop = None`). No
  `random_tick` flag, and `BehaviorEngine::random_tick`
  (`crates/zc-behavior/src/lib.rs:545`) dispatches only
  leaves/saplings/farmland/wheat/grass — no budding arm exists to
  spawn a small bud or advance small -> medium -> large. Push
  reaction is Normal, so a piston would move the supposedly
  immovable growth source.
- **No attachment placement:** `try_place`
  (`crates/zc-sim/src/interaction.rs`) orients command blocks and
  pistons by look and logs by clicked-face axis, but has no
  facing-from-clicked-face arm, no sturdy-face predicate anywhere
  in the tree, and no sneak-bypass. Its support gates are
  below-cell only (sapling/ground-plant/wheat), which cannot
  express a ceiling or wall bud. Placing into water replaces the
  fluid via the generic `replaceable` schema — there is no
  waterlogged-state selection, so a bud placed in a geode pool
  would dam the water instead of coexisting with it.
- **No support-pop for attachments:** `neighbor_changed`
  (`zc-behavior/src/lib.rs:677`) is schedule-only; the existing
  pop modules (sapling, ground plant) check the cell *below* on a
  delay. A medium bud whose wall support is mined would float
  until some unrelated tick, which is observable-wrong (shared
  immediate-neighbour-update seam).
- **Model host would fake it:** `BlockShape::NonFull` renders one
  axis-aligned box from `non_full_extents`
  (`crates/zc-meshing/src/mesher.rs`, fallback a centred 8/16
  cube) with the tile stretched over each face, and physics
  duplicates the extents table (`crates/zc-physics/src/shapes.rs`)
  for collision/targeting. The registry `prop(key, emission)`
  helper is the closest row host (NonFull, Cutout, opacity 0,
  emission parameter) but hard-codes hardness 0, `ToolTag::None`,
  and `has_collision: false` — all three wrong or unverified for a
  bud. A six-facing crystal needs rotated multi-box geometry with
  cropped UVs (shared candle/lever/stairs wave); a stretched inset
  box is the exact defect class already rejected for lever/torch.
  Medium's extents differ from small's — a descriptor with one
  shared bud box would be subtly wrong at every stage.
- **Loot:** `resolve_loot` (`crates/zc-items/src/lib.rs`) has no
  enchantment context, so the Silk-only self-drop is
  unrepresentable; the honest interim is `drop = None` (correct
  for every non-Silk break, which is all breaks that exist today).
  No `zc:amethyst_shard` item either, so even the cluster end of
  the loop cannot pay out.
- **Texture:** Faithful `medium_amethyst_bud.png` verified in both
  sparse clones (f32 32x32 RGBA, f64 64x64), binary alpha cutout,
  single frame — the `.mcmeta` carries only
  `mipmap_strategy: strict_cutout`, **not** an animation strip
  (no first-frame crop needed). Not bundled in either pack yet;
  `amethyst_block`/`budding_amethyst` tiles are.
- **Generation:** no geode feature in `zc-terrain` (grep: no
  `geode`), so even a landed row would be Creative/Silk-fed only
  until geodes generate. No dedicated sound group (`SoundGroup`
  has no Amethyst variant), no audio engine, no `instrument`
  field, no projectile-hit hook for the chime.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Block absent: 12 states / 1 item / 1 tile unallocated; family descriptor (4 stages) undesigned | high (identity) | registry/items/meshing |
| 2 | No budding growth machine: budding 816 has no `random_tick`, no 20%-one-face arm, no small->medium->large advance preserving facing/waterlogged | high (identity) | behavior |
| 3 | No sturdy-face support predicate (+ exclusion list) and no clicked-face attachment placement; below-only gates can't place ceiling/wall buds | high | sim/registry |
| 4 | No support-pop on support loss (schedule-only `neighbor_changed`, delay-1 below-checks) — bud would float | high | behavior (immediate seam) |
| 5 | No crystal model: single stretched NonFull box, duplicated meshing/physics extents, no rotation/crop; per-stage extents differ | high (visual) | meshing/physics |
| 6 | Waterlogged semantics absent: placing/growing in water replaces fluid instead of coexisting; allocation is the shared append-only decision | medium | registry/sim/behavior |
| 7 | Silk Touch loot unrepresentable (no enchantment context in `resolve_loot`); interim `drop = None` is honest but makes the item unobtainable in Survival | medium | items |
| 8 | Harvest-gate + emission + shard clone traps: sibling Wood gate must NOT be copied (hand 2.25 s); emission is 2; no shards below cluster | medium (data traps) | registry |
| 9 | No geode generation — no natural source; budding push reaction Normal vs immovable (sibling, same wave) | high / medium | terrain / registry |
| 10 | Sound generic/absent vs dedicated medium-bud type + chime overlay + projectile chime; no `instrument` field (harp) | low (audio-blocked) | registry/render |

Explicit negatives to pin: drops nothing without Silk Touch by
any method; no recipe; no shard yield at medium (or small/large);
bone meal inert; advances only on budding amethyst (decoration
elsewhere is frozen, and replanting on budding resumes at medium,
not small); flowing water never spawns/advances in Java; not
flammable, no lava ignition; emission 2 (not the cube's 0, not
small's 1, not the cluster's 5); piston Destroy, never carried;
budding never drops and never moves.

## 4. Plan (dependency order)

1. **Family descriptor + rows** (registry/items): one stage table
   (small/medium/large/cluster -> emission 1/2/4/5, model extents,
   loot kind none/none/none/shards) allocating 12 states each
   (`facing` x `waterlogged`, default up/dry), stack-64 block
   items, props blast 1.5, map 24, pickaxe-fastest **no gate**,
   `drop = None` for buds, push Destroy, spawn-surface false,
   opacity 0. Bundle the four Faithful tiles (single-frame cutout)
   in both packs. Pin tests: state count/defaults, emission
   ladder, hand mining ticks (45), empty loot, stage transitions
   small->medium->large->cluster preserving facing/waterlogged.
   Decide waterlogged allocation first (§6) — append-only, cannot
   be retrofitted cheaply.
2. **Crystal geometry** (meshing/physics, shared multi-box wave):
   per-stage multi-box model with cropped UVs, rotated to the six
   facings, one extents source shared by meshing, collision, and
   targeting (kill the duplicated tables for this family at
   least). Exact extents from Mojang models `[verify]`, not
   eyeballed, and not one box reused across stages. Interim
   NonFull stretched box only if explicitly labelled a
   placeholder, never parity.
3. **Attachment placement + support** (sim/registry/behavior):
   sturdy-face predicate with the exclusion list (leaves/honey/
   big dripleaf/chorus flower + no-full-face blocks), `facing` =
   clicked face, waterlogged selection when placing into a water
   source, refusal on illegal support (not pop-after-place), and
   support-pop via the immediate neighbour-update seam (delay-1
   schedule only as a labelled interim). Piston Destroy pop drops
   nothing; support pushed away pops the bud.
4. **Budding growth machine** (behavior): `random_tick = true` on
   budding 816, push reaction Block; arm implementing exactly:
   20% gate, one uniform random face, air -> small bud dry, water
   source -> small bud waterlogged, same-facing bud/cluster below
   final stage -> stage+1 preserving waterlogged, else nothing.
   Caller-seeded RNG via the existing `next_bounded` channel so
   replays stay deterministic. Tests: seeded face selection,
   flowing-water refusal, wrong-facing bud blocks growth,
   player-placed medium bud on budding advances to large, medium
   bud on stone never does, mean-rate sanity over many seeded
   ticks.
5. **Silk Touch loot** (items, with enchantment context): Silk on
   any tool -> bud item; cluster 4/2/Fortune shard table and
   `zc:amethyst_shard` item + 4-shard block recipe land with it so
   the loop closes end to end.
6. **Geode generation** (terrain/structures): layered ellipsoid
   (smooth basalt / calcite / amethyst+budding inner wall, hollow
   centre, crack, occasional water) from Mojang feature
   parameters, buds/clusters seeded on exposed budding faces with
   natural stage mix including medium. Do not fake with an ore
   scatter band.
7. **Sound/instrument**: `SoundGroup::Amethyst`-family variants as
   data now (per-stage break/place pitch), chime overlay +
   projectile chime when audio/projectiles land; harp in the
   shared `instrument` table. Original/licensed samples only.

## 5. Architecture blockers

No new architecture invented by this block; it consumes shared
seams and adds exact data to each: multi-box rotated model
geometry with one extents source (candle/lever/stairs wave),
sturdy-face support predicate + clicked-face placement
(ladder/torch/sign wave), immediate neighbour-update seam for
support-pop (sponge/door/rail wave), waterlogging convention
(append-only allocation decision), Silk Touch/Fortune loot context
in `resolve_loot`, structure/feature generation (geode), audio +
projectile events (chime), `BlockProps.instrument`. The one
genuinely new datum is the budding growth rule itself, and its
host (random-tick dispatch + seeded RNG) already exists — the arm
is small once the states exist.

## 6. Owner questions

1. Land the four stages + budding growth as one family wave
   (recommended — the growth machine is meaningless with one
   stage), or register rows first and behaviour later under the
   current registration-first direction?
2. Waterlogged states: allocate the full 12/block now, or 6
   dry-only until the project-wide waterlogging convention is
   decided? (Growth into geode water is core identity, so 12 is
   recommended here even if behaviour lags.)
3. `--` criteria: hold until growth + support-pop + model +
   Silk/geode source land (recommended), or accept
   Creative-decoration parity after steps 1-3?

## 7. Uncertainties

- Exact outline/collision extents per stage and facing, and
  whether collision equals outline `[verify Mojang model]`;
  §1.1 deliberately does not invent numbers.
- Support predicate exact form (sturdy-face test + exclusion
  list) and spawn-surface value `[verify decompiled canSurvive]`.
- Push reaction Destroy is Wiki-inferred from pushed-off
  breaking `[verify decompiled enum]`.
- Per-stage sound vol/pitch values `[verify Wiki sound table]`.
- Geode size/depth/rarity, budding fraction of inner wall, and
  generated stage distribution `[verify Mojang feature data]`
  (shared with `amethyst_block.md` §7).
- Growth ordering (20% gate then face vs face then 20%) is
  probability-equivalent (1/30 per face per tick) but
  consumes seeded RNG differently; pick one and pin it in tests,
  noting replay streams will differ from Mojang's either way.
