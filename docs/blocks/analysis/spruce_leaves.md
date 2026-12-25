# spruce_leaves — deep analysis and exact-parity plan

Status: landed in the leaves-families wave (`2db6686`), studied after
landing. Java Edition is the target unless stated. Sources:
PrismarineJS minecraft-data 26.1 `blocks.json`/`tints.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Spruce Leaves" /
"Leaves" / "Block tints" (accessed 2026-12-25),
`docs/blocks/analysis/oak_leaves.md` (shared leaves mechanics, not
repeated in full), `docs/blocks/analysis/spruce_sapling.md` (tree
shapes), and the current ZaCraftntion code cited inline. HEAD at
study time: `ed55759`; registry 538 states, tiles 129.

## 0. Verdict in one paragraph

The row is structurally right and one field is wrong in a way that is
visible in every screenshot: spruce leaves are the **fixed-tint
exception**. In Minecraft their greyscale texture is always multiplied
by the constant `#619961`, in every biome and in the inventory; only
oak/jungle/acacia/dark-oak/mangrove take the biome foliage colour.
ZaCraftntion's descriptor says `tinted: true` for spruce
(`crates/zc-registry/src/builtin.rs`, `LEAVES_SPECIES[1]`), so the
mesher emits `TintChannel::Foliage` and the shader multiplies by
plains `#77AB2F` — spruce renders the same bright plains green as oak
instead of its darker blue-green. The descriptor's boolean cannot
express the three real modes (biome / fixed colour / pre-coloured
texture), and birch has the identical bug (`#80A755`). Everything
else species-specific checks out: loot is sapling 5% + sticks 2% with
**no apple** (correctly absent), map colour 7 PLANT is correct, and
the 28-state distance/persistent/waterlogged system is shared and
generic. The remaining gaps are the shared leaves deferrals
(waterlogging mechanics, shears/Silk/Fortune, compost, fire) plus the
spruce source chain: no taiga worldgen, and sapling growth is an
approximate single cone with no pine variant and no 2x2 mega/podzol.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:spruce_leaves`, block + item, stack 64 | dump id 89 |
| Hardness / blast | 0.2 / 0.2 | dump + Wiki |
| Light filtering | `filterLight = 1` (diffuses sky light per layer) | dump |
| Collision / shape | full cube despite visual holes | dump `boundingBox: block` |
| Waterloggable | yes | dump states |
| Flammable | ignite 30, burn 60; catches fire from lava | Wiki |
| Map colour | **7 PLANT** | Wiki infobox |
| Compost | 30% chance to raise compost level by 1 | Wiki |
| Tags | `leaves`, `mineable/hoe`, `lava_pool_stone_cannot_replace` | Wiki data values |
| Renewable | yes (spruce/pine/mega trees) | Wiki |

Shared mechanics (distance 1–7 taxicab to nearest
`prevents_nearby_leaf_decay` log/wood, 1-tick-per-step propagation,
decay on random tick at distance 7 + non-persistent, player-placed =
persistent, waterlogged contained source that does not flow out in
JE, piston push reaction DESTROY, hoe-efficient, shears/Silk Touch
for the block item) are specified once in `oak_leaves.md` §1.2–1.5
and apply unchanged. Dump row: states 280–307 in 26.1, default state
307 = `distance=7, persistent=false, waterlogged=false`.

### 1.2 Tint — the species-defining exception

Spruce (and birch) leaves do **not** use the biome foliage colormap.
The texture is greyscale and is always multiplied by the constant
**`#619961`** — every biome, inventory icon included (Wiki "Spruce
Leaves": "the texture is always colored with #619961"; "Block tints"
lists birch `#80A755` and spruce `#619961` under constant colours;
Bedrock reaches the same constant through its evergreen colormap).
Contrast: oak/jungle/acacia/dark-oak/mangrove are biome-tinted
(plains `#77AB2F`, swamp/mangrove-swamp, badlands, cherry-grove and
pale-garden exceptions in `tints.json`); cherry and pale-oak leaves
ship pre-coloured textures and take no tint at all. So leaves have
**three** tint modes, and spruce is the proof that a boolean is not
enough:

| Mode | Species | Multiplier |
|---|---|---|
| Biome foliage | oak, jungle, acacia, dark_oak, mangrove | colormap by position |
| Fixed colour | **spruce `#619961`**, birch `#80A755` | constant, biome-independent |
| None (pre-coloured) | cherry, pale_oak | texture as-is |

Two cosmetic riders, both `[verify version scope]`: in biomes with
base temperature below 0.15, leaves fade toward white during snowfall
(8 blend stages), and falling-leaf particles spawn under leaves in
the leaf's own colour. Neither changes block logic; both need the
fixed colour as their base, which is another reason to store it as
data rather than bake it into a shader branch.

### 1.3 Drops — no apple

Without shears/Silk Touch, two independent rolls, same table on decay
(Fortune 0 column); burned leaves drop nothing:

| Drop | Fortune 0 | I | II | III |
|---|---|---|---|---|
| 1 spruce sapling | 5% (1/20) | 6.25% (1/16) | 8.33% (1/12) | 10% (1/10) |
| 1–2 sticks | 2% (1/50) | 2.22% (1/45) | 2.5% (1/40) | 3.33% (1/30) |

There is **no apple roll** — apples are oak and dark-oak only
(0.5%, Wiki "Leaves" table; this also settles the dark-oak apple
question left `[verify]` in the leaves wave: dark oak does drop
apples, spruce does not). Shears or Silk Touch drop the leaf block
item itself instead of rolling. Explosion destruction rolls the
table subject to explosion drop-decay (1/power).

### 1.4 Tree shapes and natural source

Spruce leaves reach the world through four tree shapes
(`spruce_sapling.md` §1.4, parameters `[verify]` against Mojang
configured-feature data — Wiki prose is not Java parameters):

- **Spruce tree** (single sapling): conical layered canopy, trunk
  roughly 6–10, alternating wider/narrower leaf layers shrinking to
  the top, corner trimming.
- **Pine tree** (single sapling, random alternative): taller bare
  trunk (roughly 7–11), canopy only in the top few layers.
- **Mega spruce** (2x2 saplings): 2x2 trunk, roughly 15–25 tall,
  layered canopy with horizontal branch logs, and podzol conversion
  in a disc around the base — the renewable podzol source.
- **Mega pine** (2x2 alternative): similar, **no** podzol conversion
  `[verify split]`.

Natural generation: taiga, old-growth pine/spruce taiga, snowy taiga,
windswept forest/hills variants, plus abandoned camps in old-growth
taigas (Wiki "Leaves" generation list). Grown/worldgen leaves are
`persistent=false` with distance derived from the trunk; a felled
spruce canopy decays like oak. There is no crafting recipe; the item
comes from shears/Silk, creative, or loot.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | 28 states 314–341 (`zc:spruce_leaves/d{d}.p{p}.w{w}`), descriptor row `LEAVES_SPECIES[1]` base 314; item state `SPRUCE_LEAVES` = 338 (d7.p0.w0). `leaves_props/leaves_state/is_leaves` generic; oak legacy layout untouched. |
| Static props | `leaves_def`: opacity 1, cutout, full cube, collision, hardness 0.2, hoe. Props arm (`key.contains("_leaves")`): blast 0.2, **map 7**, Leaves sound, flammability 30/60, random_tick, push Destroy, no spawn surface, drop None (loot table). All match §1.1. |
| Behaviour | Generic: distance recompute through any leaves species, anchor = any `#logs` (bamboo excluded), decay d7 non-persistent with stale-distance guard (`crates/zc-behavior/src/leaves.rs`); player placement stamps persistent (`zc-sim` interaction). Species preserved across distance updates. |
| Loot | Generic species arm in `resolve_loot`: sapling denom 20 → `zc:spruce_sapling` 5%, sticks 1/50 for 1–2, apple gated on `zc:oak_leaves` prefix only. Base rates exact; no Fortune/shears/Silk/burned/explosion contexts. |
| Meshing/tile | Tile 121, Faithful 32x+64x bundled, greyscale verified by measurement (32x mean opaque RGB 121,121,121; 64x 128,128,128 — every opaque pixel R=G=B). One tile all faces, cutout. |
| **Tint** | **Wrong.** Descriptor `tinted: true` → `leaves_tinted()` true → `TintChannel::Foliage` → shader plains `#77AB2F` (`crates/zc-render/src/shader.wgsl:76`). Minecraft: constant `#619961`. Spruce is indistinguishable in hue from oak; in a future per-biome tint world it would also wrongly change colour by biome. Birch row has the same defect (`#80A755` expected). |
| Growth source | Spruce sapling grows an approximate cone (trunk 7–10, layers radius 2/2/1/1/1/0 from trunk top, corner skips) in `zc-behavior/src/sapling.rs` — labelled approximate in code, no pine variant, no 2x2 mega, no podzol conversion, clearance checked only in the trunk column. Grown leaves written d7 non-persistent and settled by distance maintenance. |
| Worldgen source | None: terrain biomes are Ocean/Plains/Forest/Desert/RockyHills, oak canopy only. No taiga, no spruce trees, no abandoned camps. Survival source is therefore sapling-only, and the first sapling itself has no survival source yet. |
| Waterlogging | State axis exists, mechanics dormant: decay/break leaves air, not water; placement into water does not waterlog. Shared deferral. |
| Compost/fire/Fast | Compost 30% has no item field; flammability data landed, no fire engine (burned-no-drops untestable); Fancy cutout only, no Fast opaque mode. Shared deferrals. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Tint | constant `#619961`, all biomes + inventory | biome foliage channel, plains `#77AB2F` | **H** (every spruce canopy wrong hue; birch identical) |
| 2 | Tint model | 3 modes: biome / fixed / none | descriptor bool `tinted` | **H** (blocks fix 1; snow-fade/particles also need the constant) |
| 3 | Natural source | taiga-family worldgen + abandoned camps | none; sapling-only, first sapling unobtainable in survival | **H** for survival loop |
| 4 | Tree shapes | spruce + pine single, mega spruce/pine 2x2 + podzol disc | one approximate cone, trunk-column clearance only | M (shape fidelity + podzol renewability) |
| 5 | Fortune loot | sapling 20/16/12/10, sticks 50/45/40/30 denominators | base rates only | M (enchantment system) |
| 6 | Shears/Silk self-drop | leaf item instead of rolls | item exists, no tool/enchant path grants it in survival | M |
| 7 | Waterlogged mechanics | contained source, left behind on decay/break/piston | axis dormant, decays to air | M (shared) |
| 8 | Compost 30% | composter input | no compost field/system | L (shared) |
| 9 | Fire | ignite 30/burn 60, lava-ignitable, burned = no drops | data landed, no engine | M (shared) |
| 10 | Snowfall fade + falling particles | white fade temp < 0.15 `[verify]`, coloured particles | absent | L (cosmetic) |
| 11 | Fast graphics | opaque option, inner faces culled | Fancy only | L (owner choice, oak §6) |
| 12 | Loot base rates / no apple | 5% sapling, 2% sticks, no apple | exact | — |
| 13 | Map colour / static row | 7 PLANT, 0.2/0.2, filter 1, push Destroy | exact | — |
| 14 | Distance/decay/persistent | 28 states, 1-tick propagation, d7 decay | generic system, species-preserved | — |

## 4. Parity plan

### Step 1 — tint mode in the descriptor (the spruce fix, XS–S)

Replace `LeavesSpecies.tinted: bool` with a tint mode carrying data:

```rust
pub enum LeavesTint {
    Biome,            // oak, jungle, acacia, dark_oak, mangrove
    Fixed(u32),       // spruce 0x619961, birch 0x80A755
    None,             // cherry, pale_oak (pre-coloured)
}
```

Meshing: `Biome` → existing `TintChannel::Foliage`; `Fixed(rgb)` →
a fixed-colour channel (new `TintChannel` variant carrying an index
into a small constant table, or per-vertex RGB if that lands first
for per-biome tint — do not bake spruce/birch as shader `case`
branches keyed by species, the constant belongs in the descriptor);
`None` → no tint. Inventory/creative icon uses the same fixed
colour. This is a two-species fix (spruce + birch) and should land
before any per-biome tint work, which would otherwise entrench the
wrong classification. Regression pins: spruce/birch never emit the
biome channel; oak still does; cherry/pale emit none; shader
constant table equals descriptor values (drift guard, same pattern
as `TILE_NAMES`).

### Step 2 — source chain (shared, dependency order)

Taiga-family biome + spruce/pine worldgen placers, or sapling-first
renewability once a first sapling is obtainable; exact shapes from
Mojang configured-feature data via the planned `zc-trees` composable
placer (trunk × foliage), not from Wiki prose — the current cone is
explicitly approximate and must not be promoted to parity by
assertion. Mega 2x2 detection + podzol disc ride the same placer;
canopy-volume clearance replaces trunk-column-only checks.
Abandoned camps are structure scope.

### Step 3 — shared leaves systems (already designed elsewhere)

Waterlogging mechanics (contained source, leftover water),
shears/Silk/Fortune loot contexts, compost chance item field, fire
engine consuming 30/60 with burned-no-drops, explosion drop-decay.
Spruce needs no species code in any of them beyond the loot row
already landed; do not special-case.

### Tests (exact assertions)

Descriptor: spruce tint mode is `Fixed(0x619961)`, birch
`Fixed(0x80A755)`, oak/jungle/acacia/dark/mangrove `Biome`,
cherry/pale `None`. Meshing: all 28 spruce states → tile 121 +
fixed channel, never `TintChannel::Foliage`. Loot: seeded rolls —
sapling denom 20, sticks denom 50 count 1–2, apple never rolls for
spruce across the full RNG sweep that triggers oak apple; decay
loot equals mined loot. Registry/props: map colour 7 on all 28
states, blast 0.2, push Destroy, flammability 30/60. Behaviour:
spruce leaf touching spruce log settles d1; chain through mixed
species (spruce→oak leaves) still propagates distance; felling the
trunk decays non-persistent spruce canopy and drops at base rates;
player-placed spruce leaves never decay. Pack: spruce tile
greyscale in both packs (R=G=B opaque) so the fixed multiplier is
load-bearing, tint not disabled in `pack.toml`.

## 5. Architecture notes

No new blocker: the descriptor already centralises species data, and
step 1 is a field-type change plus one meshing channel. The one
design warning is against the cheap fix — setting spruce
`tinted: false` would render the raw greyscale tile (mean 121 grey),
which is further from Minecraft than today's wrong green. Fixed
tint must multiply, not disable. If per-vertex RGB tint lands for
biome blending before this fix, `Fixed` becomes a constant RGB
vertex colour and the channel variant is unnecessary; either way the
descriptor enum is the stable interface. Tree-shape exactness stays
blocked on Mojang worldgen data (granite-pocket precedent: do not
invent parameters); tint, loot and map colour are fully verified
now and need no such data.

## 6. Open questions for owner

1. **Tint fix timing**: land `LeavesTint` enum now (spruce+birch,
   XS–S), or fold into the per-biome tint wave? Recommendation: now
   — it is a visible wrong hue on a landed block, and the enum is
   the interface the biome wave will consume anyway.
2. **`--` scope**: may spruce_leaves earn `--` once tint is fixed,
   with taiga worldgen / mega shapes / waterlogging / Fortune as
   recorded shared deferrals (sibling-consistent with the wood
   family decisions), or hold for the survival source loop?
   Recommendation: `--` after tint + pins; source chain is biome
   scope, not leaf scope.
3. **Snowfall fade / falling particles**: in scope for leaves parity
   or cosmetic-later? Recommendation: later, with weather/particles;
   the fixed colour data from step 1 is their prerequisite either
   way.
