# glow_lichen — deep analysis and exact-parity plan

Status: studied; block absent entirely from ZaCraftntion.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Glow Lichen" (accessed 2026-12-26), Faithful sparse clones
`~/workspace/faithful-ref/f32|f64`, and the current ZaCraftntion code
cited inline.

## 0. Verdict in one paragraph

`glow_lichen` is absent: no states, no item, no tile, no behaviour
(`grep -rin lichen crates/` returns nothing; only the unmarked
BLOCK-LIST row exists). It is not a cube and not a cross plant — it is
the **multi-face attachment** family shared with `sculk_vein` and
`resin_clump`: 128 states = six face booleans
(`down/east/north/south/up/west`) × `waterlogged`, dump-verified
identical in 26.1 (block 367, states 8390–8517) and 1.21.11 (block
366, states 8189–8316), hardness/blast 0.2/0.2, `filterLight = 0`,
non-solid, emission **7**, map colour 61 GLOW_LICHEN, harp instrument,
dedicated `glow_lichen` sound type (grass-derived), stack 64, one
Faithful tile (`glow_lichen.png`, verified 32×32 in f32 and 64×64 in
f64, neither copied into the bundled packs). Its identity is four
systems, none of which exist here: (1) face-plane geometry — up to six
flat quads hugging the inside faces of one cell, merging when more
faces are added to the same cell; (2) placement-into-existing-cell
merging plus a sturdy-face support predicate, with per-face support
loss pruning only the unsupported faces; (3) shears-only harvest where
the drop count equals the number of faces present; and (4) bone-meal
spread to a random adjacent cell (the renewable farm loop; it never
spreads on its own). A naive cube/cross landing would be wrong in
shape, drop, placement, and light. Allocation to land: **128 states,
1 tile, 1 block item** (plus the shears item it depends on).

One source conflict, resolved: the minecraft-data dump says
`emitLight: 0` for glow lichen in both versions. That is a dump bug —
the Wiki, the in-game behaviour, and the block's entire purpose say
emission 7. Trust 7; do not clone the dump value. (The same dump is
correct on hardness, states, and `filterLight`.)

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:glow_lichen`, block + item, stack 64 | data (item 412 in 26.1, 411 in 1.21.11) |
| Block states | 128 = 6 face booleans × `waterlogged` | data, both versions |
| Default state | all faces `false`, `waterlogged=false` | Wiki state table |
| Hardness / blast | 0.2 / 0.2 | data + Wiki |
| Emission | **7** (dump `emitLight: 0` is wrong, see §0) | Wiki |
| Light filtering | `filterLight = 0`, transparent, non-solid, no collision | data (`boundingBox: empty`) + Wiki |
| Tool | axe fastest; **shears are the only harvest tool** | data `vine_or_glow_lichen;plant;mineable/axe` + Wiki |
| Drops | shears: one item **per face present** (1–6); anything else: nothing. Silk Touch irrelevant (shears already pay the block) | Wiki; data `drops: []` |
| Map colour | 61 GLOW_LICHEN | Wiki |
| Sound | dedicated `glow_lichen` type, grass break/place/hit at pitch 0.8/0.5, vine step | Wiki |
| Flammable | yes, catches fire from lava; ignite/burn odds `[verify]` | Wiki |
| Piston | destroy reaction `[verify]` (plant-family default) | inferred, flag |
| Note block instrument | harp (default) | Wiki |
| Compost | 50% chance to raise level by 1 | Wiki; composter analysis §tiers |
| Waterloggable | yes | data + Wiki |
| Climbable | **no** (unlike vines — pinned negative) | Wiki history |
| Renewable | yes, via bone-meal spread + shears | Wiki |

Mining times (hardness 0.2): hand/shears 0.3 s, wooden axe 0.15 s,
stone/copper axe 0.1 s, iron/diamond/netherite/golden axe 0.05 s,
sword 0.2 s (Wiki table). Shears are *not* speed-boosted by default;
Efficiency II shears instant-mine. Note the split identity: the
fastest tool (axe) destroys it lootless, the harvest tool (shears)
mines at hand speed. Any single-`tool`-tag model gets one of the two
halves wrong.

### 1.2 Face states, model, and support

Each boolean says lichen coats that inner face of the cell — `down=true`
means a quad on the floor of the cell (growing on top of the block
below), `up=true` a quad on the ceiling, and so on. Up to six faces
merge into one block; placing another lichen against a different
support face of the same cell adds that face instead of replacing.
The model is one flat cutout quad per true face, slightly offset from
the support surface (model moved 0.01 → 0.1 in 21w05a; exact offset
`[verify]` against the Mojang model JSON — do not guess). No
collision, no occlusion, outline/targeting shape is the union of the
face planes `[verify exact outline boxes]`.

Support: each face needs a sturdy face on the neighbouring block in
that direction. When a support is removed, only the faces that lost
support are pruned; the block survives while at least one face
remains, and pops (lootless? `[verify]` — support-loss drop behaviour)
when the last face goes. This per-face pruning is neighbour-update
driven and immediate; a delay-1 scheduled pop leaves floating quads
for a tick — same immediate-update seam as sponge/bed/fence/chorus.

The all-false state exists (debug-stick only): invisible, but emission
7 persists until replaced. Whether to allocate the two empty-face
states (dry/wet) for exact parity or skip them is an allocation
decision (§5); Minecraft's 128 includes them.

### 1.3 Placement, fluids, and merging

- Placeable on any side of a solid block, including floor and
  ceiling; the clicked face decides which boolean is set. Placement
  into a cell already holding lichen merges the new face (consuming
  one item per added face); placing a face that already exists is
  refused/no-op `[verify consumption on duplicate face]`.
- Waterlogged placement: placing into water sets `waterlogged=true`
  and the water stays. It does not pop off underwater (unlike vines).
- **Cannot be broken by flowing water or lava** (like signs) — it
  blocks/redirects flow instead, so it is a fluid-control block; but
  it is flammable, so lava eventually burns it rather than washing it.
  Historical quirk, now fixed in Java: placing into lava no longer
  creates waterlogged lichen (21w05a) — do not clone the old bug.
- Mining removes **all** faces in the cell at once; shears drop one
  item per face. There is no per-face mining.

### 1.4 Bone-meal spread (the renewable loop)

Bone meal on glow lichen spreads it to a **random adjacent cell** if
possible; if no valid spread exists the bone meal is not consumed.
Spread can coat the sides and top of an adjacent block but not the
back `[verify exact candidate enumeration against decompiled
`GlowLichenBlock` — the farm geometry depends on it]`. Otherwise it
never spreads naturally: no random-tick growth, ever. This plus
shears harvest is the farm: bone meal in, up to 6 items per cell out.
Dispensers can apply the bone meal (observer-clock farms), which
waits on the dispenser/use seam.

### 1.5 Generation and consumers

- Natural generation: cave interiors at any height, on stone,
  andesite, diorite, granite, calcite, tuff, deepslate, any ore, and
  dripstone block faces exposed to air or water; also underwater and
  in/upon structures, occasionally surface-lit. **Never in deep dark**
  or ice caves (pinned negatives). More frequent in ravines
  `[verify density parameters against Mojang worldgen data]`.
- Composter: 50% tier (already recorded in the composter analysis).
- Light source for cave decoration/mob-proofing at level 7 — weaker
  than a torch (14); two lichens do not stack emission.
- Endermen do not pick it up `[verify]`; not a support for plants,
  torches, etc. (non-sturdy all faces); sculk sensors do not react to
  placement beyond generic block-place vibration `[verify]`.
- Negatives pinned: no recipe, no fuel, no beacon base, not
  climbable, no natural spread, axe harvest pays nothing, Fortune
  does not multiply the per-face drop `[verify Fortune]`.

## 2. Current ZaCraftntion behaviour

- Nothing: no `zc:glow_lichen` state, item, tile, loot arm, or
  behaviour; `zc:shears` item also absent, so even the harvest tool
  does not exist. `ToolTag::Shears` exists in
  `crates/zc-registry/src/lib.rs` and cobweb already (mis)uses the
  shears/sword-drop pattern via `requires_correct_tool`.
- The tool model cannot express this block: `BlockDef.tool` is one
  tag and `can_harvest` in `crates/zc-items/src/lib.rs` requires
  `tag == def.tool`. Set `tool = Axe` + `requires_correct_tool` and
  axes harvest (wrong); set `tool = Shears` and shears mine fast
  while axes lose their speed bonus (wrong). Speed-tool and
  harvest-tool must split, or shears-harvest becomes a special case —
  cobweb, leaves, and vines share the hole.
- Geometry: `BlockShape` has only Empty/FullCube/Slab/NonFull/Cross.
  NonFull is one box from `non_full_extents`
  (`crates/zc-meshing/src/mesher.rs`, centred 8/16 fallback) with a
  duplicated physics table (`crates/zc-physics/src/shapes.rs`);
  Cross is diagonal quads. Neither can render six axis-aligned face
  planes, and raycast targeting (`zc-physics` shapes) has no
  per-face-plane outline. This is the multi-box model hole, in its
  flat-quad form — shared with sculk vein, resin clump, vine, and
  (partially) ladder/pane/sign.
- Placement: `try_place` in `crates/zc-sim/src/interaction.rs` places
  into `hit.block_pos + hit.face`, refuses non-replaceable targets,
  and has no merge-into-existing-cell path, no clicked-face-derived
  state for attachments (logs use `hit.face` for axis — the precedent
  exists), and no sturdy-face predicate anywhere in the tree
  (`grep sturdy crates/` is empty). Lever toggle is still hard-coded
  in `try_place`; there is no use-on-block seam for bone meal.
- Loot: `resolve_loot` receives only `&BlockDef` + held item; a
  per-face count needs the face mask — either encoded in the
  per-state key (128 keys, parse popcount) or the loot signature
  grows a state parameter. The latter is cleaner and other families
  (candle count, sea pickle count) need it too.
- `neighbor_changed` in `crates/zc-behavior/src/lib.rs` is
  schedule-only; per-face support pruning needs the immediate seam.
  Fluid code has no wash-away immunity concept for attachments
  (torch wash-away is itself still missing), and `replaceable`
  derivation would let fluids overwrite lichen if the row is careless.
- Bone meal item exists (`zc:bone_meal`, material row) but is inert:
  no use-on-block seam, so no spread. Composter absent; the 50%
  tier is recorded but `ItemDef` has no compost-chance field.
  No `instrument` field on `BlockProps`. Terrain has cave carving
  (`zc-terrain` features) but no cave-surface decoration pass, no
  deep-dark biome to exclude, and deepslate/tuff/calcite/dripstone
  hosts landed creative-only (waves 36–37), so generation has hosts
  but no placement pass.
- Emission itself is fine: `BlockDef.emission` exists and lighting
  radiates from emitters; an emission-7 row would light correctly
  the day it lands.

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | Block absent: 128 face×waterlogged states, item, tile | H | allocation decision (128 states, append-only) |
| 2 | No face-plane multi-quad geometry shared by meshing/raycast (physics: no collision) | H | multi-box model wave (sculk vein/resin clump/vine) |
| 3 | No merge-on-place into existing cell; no clicked-face attachment state | H | placement-context work in `try_place` |
| 4 | No sturdy-face support predicate; no per-face pruning on support loss | H | immediate neighbour-update seam |
| 5 | Shears item absent; speed-tool vs harvest-tool split unrepresentable | H | shears item + tool-model change (cobweb/leaves share) |
| 6 | Per-face drop count (popcount) unrepresentable in `resolve_loot` | M | loot signature grows state/mask parameter |
| 7 | Bone-meal spread absent (item inert, no use-on-block seam) | H | use-on-block seam (moss/azalea share) |
| 8 | Fluid wash-away immunity + flow blocking; waterlogged placement | M | fluid/attachment rules + waterlogging convention |
| 9 | Cave generation absent (hosts exist, no decoration pass; deep-dark exclusion moot) | M | terrain decoration pass |
| 10 | Compost 50%, harp instrument, flammability odds, dedicated sound — unrecorded fields | L | compost/instrument fields; fire engine for odds |
| 11 | Dump `emitLight: 0` trap — row must hard-code emission 7 | L | care at landing; pin test |

## 4. Dependency-ordered plan

1. **XS prep:** add `zc:shears` item (stack 1, durability 238,
   iron-ingot recipe once iron chain allows) and split speed-tool
   from harvest-tool in `zc-items`/`zc-registry` — cobweb's
   shears/sword drop and leaves get fixed in the same pass. Pin:
   axe breaks lichen fastest lootless, shears harvest at hand speed.
2. **Multi-face geometry** with sculk vein + resin clump as one
   family wave: per-state face mask → flat quads at the verified
   offset, cutout layer, no collision, raycast outline = face
   planes. One tile, UV as-is per face (rotation per face
   `[verify]` against model).
3. **Allocate 128 states** append-only (face mask × waterlogged),
   creative inventory one entry. Props: 0.2/0.2, emission 7,
   opacity 0, map 61, grass-derived sound (dedicated group later),
   push Destroy `[verify]`, flammable odds `[verify]`,
   `spawn_surface = false`, `replaceable = false`,
   `sight_opaque = false`, drop = self × popcount via loot arm.
4. **Placement + support:** clicked-face → face bit; merge into
   existing lichen cell; sturdy-face predicate (shared with
   torch/ladder/sign); immediate per-face pruning on neighbour
   change, pop when mask empties. Pin tests: corner 3-face merge,
   support removal prunes one face only, last-face pop, ceiling
   placement, duplicate-face refusal.
5. **Harvest:** shears-only loot arm paying popcount; explosion
   drop behaviour `[verify]`; support-loss pop drop `[verify]`.
6. **Bone-meal spread** on the use-on-block seam: random adjacent
   candidate per the verified enumeration, not consumed on failure,
   dispenser-compatible. Acceptance: farm loop (1 cell → bone meal
   → shears) is net-positive exactly as Minecraft.
7. **Fluids:** wash-away immunity, flow blocking, waterlogged
   placement into water; lava burns (fire engine) rather than
   washes.
8. **Generation:** cave-surface decoration pass on the listed host
   blocks exposed to air/water, any height, deep-dark/ice-cave
   exclusion when those biomes exist; density from Mojang data,
   not invented.
9. **Consumers:** compost 50% when composter + field land; harp
   instrument when the field lands.

## 5. Owner questions

- Land glow lichen + sculk vein + resin clump as one multi-face
  family wave (recommended — one geometry/placement/support system,
  three blocks), or lichen alone first as the proving case?
- Allocate all 128 states including the two invisible empty-face
  states for exact parity, or 126 and label the deviation? (Save-v2
  key+props encoding would make this moot; append-only ids make it
  permanent either way.)
- Waterlogged variants now (128) or dry-only first (64) pending the
  waterlogging convention decision shared with slab/stairs/door?
- `--` criteria: recommended held until face geometry + merge
  placement + support pruning + shears popcount harvest + bone-meal
  spread land; emission-7 decoration alone is not parity.

## 6. Uncertainties flagged, not invented

Exact quad offset and outline boxes, per-face UV rotation,
ignite/burn odds, piston reaction, support-loss and explosion drop
behaviour, duplicate-face item consumption, bone-meal candidate
enumeration, generation density, Fortune interaction, enderman and
sculk-sensor interactions are all marked `[verify]` above against
decompiled Mojang data / model JSON. The dump's `emitLight: 0` is
recorded as a known-wrong value, not propagated. Everything else is
dump-verified in both 26.1 and 1.21.11 or Wiki-stated.
