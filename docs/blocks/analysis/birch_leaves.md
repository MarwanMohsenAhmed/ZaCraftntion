# birch_leaves — deep analysis and exact-parity plan

Status: studied; block landed in the leaves-families wave (`2db6686`),
states **342–369**, item state `BIRCH_LEAVES` = 366 (d7/p0/w0), tile 122.
Java Edition is the target unless stated. Sources: PrismarineJS
minecraft-data 26.1 `blocks.json` (local `~/workspace/minecraft-data-ref/`),
Minecraft Wiki "Birch Leaves" / "Leaves" / "Block tints" (accessed
2026-12-25), `docs/blocks/analysis/oak_leaves.md` (shared leaves system),
and the current ZaCraftntion code cited inline. HEAD at writing: `ed55759`.

## 0. Verdict in one paragraph

The row, loot and map colour are correct; **the tint is wrong, and it is
the one birch-specific bug in the family**. Birch (with spruce) is a
fixed-colour leaf in Java Edition — constant `#80A755` in every biome,
inventory included — but the descriptor marks birch `tinted: true`, so it
renders through the biome-foliage channel at plains `#77AB2F`: visibly
darker and far more saturated (blue channel 47 vs the correct 85) than
Minecraft birch, and it would drift with biome once per-biome tint lands,
which birch must never do. The root cause is representational:
`LeavesSpecies.tinted: bool` cannot express the three real modes
(biome / fixed-RGB / precoloured-none), so spruce has the identical bug
(`#619961` rendered as `#77AB2F`) while cherry/pale happen to be right.
Everything else birch-specific verifies clean: sapling 5% + sticks 2%,
no apple, map 7 PLANT, 28 states, generic distance/decay/persistent.
Remaining gaps are shared family deferrals (shears/Silk/Fortune, compost,
waterlogging, generation) plus zero birch-named tests.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:birch_leaves`, block + item, stack 64 | Wiki |
| Hardness / blast | 0.2 / 0.2 | data (`hardness`/`resistance`) + Wiki |
| Light filtering | `filterLight = 1`, diffuses sky light per layer | data + Wiki |
| Collision / shape | full cube despite visual holes | data `boundingBox: block` |
| Waterloggable | yes | data states + Wiki |
| Flammable | ignite 30, burn 60; catches fire from lava | Wiki |
| **Map color** | **7 PLANT** | Wiki infobox (verified 2026-12-25) |
| Push reaction | DESTROY; not sticky/slime/honey dragged | Wiki |
| Compost | 30% to raise level (stack ≈ 3.05 bone meal) | Wiki |
| Tags | `leaves`, `mineable/hoe` | Wiki data values |
| Renewable | yes (birch trees) | Wiki |

Dump row (26.1): block id 90, states 308–335, default 335
(`distance=7, persistent=false, waterlogged=false`), material
`leaves;mineable/hoe`, `drops: []` (conditional table, §1.3).

### 1.2 Block states — 28, shared semantics

`distance` 1–7 × `persistent` × `waterlogged`, identical rules to oak
(oak_leaves.md §1.2–1.4): taxicab distance to nearest
`prevents_nearby_leaf_decay` block (logs/wood, any species, stripped or
not; bamboo excluded), recomputed 1 tick after neighbour change,
propagating 1 step/tick (leafstone); random-tick decay only at
distance 7 + non-persistent; player-placed = persistent; waterlogged
contains source water that does not flow out in JE and is left behind
on break/decay/piston-destroy. Distance maintenance is species-blind:
birch leaves are supported by oak logs and conduct distance through
oak leaves, and vice versa. No snowy state.

### 1.3 Loot — verified

Without shears/Silk Touch, independent rolls; same table on decay;
burned leaves drop nothing; leaf item itself only via shears/Silk:

| Drop | Fortune 0 | I | II | III |
|---|---|---|---|---|
| 1 birch sapling | **5% (1/20)** | 6.25% (1/16) | 8.33% (1/12) | 10% (1/10) |
| 1–2 sticks | **2% (1/50)** | 2.22% (1/45) | 2.5% (1/40) | 3.33% (1/30) |
| apple | **never** | — | — | — |

Apple is oak **and dark oak** only (0.5%, Wiki Leaves table verified
2026-12-25) — birch must not roll it, and dark oak currently doesn't
either in ours (§3, sibling gap). Jungle is the sapling-rate exception
(2.5%); birch is the standard 5%.

### 1.4 Tint — the birch exception (verified)

Birch and spruce are the two fixed-colour leaves in Java Edition
(Wiki "Block tints", constant colours):

- **Birch: `#80A755` constant** — every biome, and the inventory icon
  uses the same colour (unlike biome leaves, whose item form is fixed
  `#48B518`).
- Spruce: `#619961` constant (sibling, same bug).
- Oak/jungle/acacia/dark oak/mangrove: biome foliage colormap
  (plains `#77AB2F`, swamp `#6A7039`, badlands `#9E814D`, …).
- Cherry/pale: precoloured texture, no tint multiply.

The texture itself is near-greyscale and expects the multiply: bundled
Faithful 32x `birch_leaves.png` measures mean opaque RGB ≈ (132,131,132)
— essentially grey, like oak/spruce tiles — so rendering it untinted
would be grey, and rendering it at plains foliage is the wrong green.
Bedrock technically picks birch from a constant colormap; JE hard-codes
it. Either way the observable JE result is one colour everywhere.
(Snowfall white-fade in cold biomes is a Bedrock/weather cosmetic;
not JE block behaviour, ignore.)

### 1.5 Generation and growth

Natural: birch trees in birch forest / old-growth birch forest / forest /
flower forest / meadow etc., plus abandoned-camp structures; tall birch
(super birch, trunk up to ~14) is worldgen-only in old-growth birch
forest — saplings never grow it. Sapling-grown birch: single tree,
trunk 5–7, blob canopy; oak/birch saplings within 2 blocks of flowering
azalea leaves have 5% bee-nest chance (growth system, not leaf block).
Falling-leaf particles spawn under leaves (cosmetic). Leaves smelt into
leaf litter in current versions (recipe-system scope); not a fuel.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | 28 states 342–369 via `leaves_def` (`builtin.rs:1663ff`): opacity 1, Cutout, FullCube, collision, hardness 0.2, `ToolTag::Hoe`. Keys `zc:birch_leaves/d{d}.p{p}.w{w}`. Descriptor row `LEAVES_SPECIES[2]` base 342, sapling `zc:birch_sapling`, denom 20, **`tinted: true`**, map 7. |
| Props | Generic `_leaves` arm (`builtin.rs:2135`): blast 0.2, map 7 (cherry 20 special-case), Leaves sound, ignite/burn 30/60, random_tick, push Destroy, spawn_surface false, drop None. All match §1.1. Note descriptor `map_color` field is **not consumed** anywhere — the arm hard-codes it; two sources of truth, drift risk (cherry already special-cased in the arm, not read from the row). |
| Behaviour | Species-generic `zc-behavior/src/leaves.rs`: distance recompute (anchor `is_log`, bamboo excluded via `in_logs_tag`), 1-step/tick propagation, random-tick decay d7 non-persistent with stale guard. Decay of waterlogged leaves → air (recorded deviation, MC leaves water). |
| Placement | `zc-sim` stamps persistent on any leaves placement (`interaction.rs:132`). No waterlog-on-place-into-water. |
| Loot | `zc-items` generic leaves arm: species found by key prefix, sapling 1/20 birch, sticks 1/50 count 1–2, apple gated `zc:oak_leaves` prefix — birch correctly never apples. Decay loot resolved in viewer from the edit (`viewer.rs:940`, `is_leaves`). No Fortune/shears/Silk, so leaf item is creative/`/give`-only. |
| Item | `block_item("zc:birch_leaves", BIRCH_LEAVES)` present (`zc-items:337`), stack 64. Creative inventory shows one entry (366 whitelisted in `zc-ui` variant hiding). |
| Meshing/tint | Tile 122 all faces, Faithful bundled both packs, pack `[tint]` leaves it tint-enabled (correct — tile is near-grey). **But** `tint_for_face` returns `TintChannel::Foliage` for birch (`leaves_tinted` → descriptor bool), and shader channel 2 is plains foliage `#77AB2F` (`shader.wgsl:76`). Wrong colour, wrong system (§1.4). |
| Growth | Birch sapling grows: `tree_for_sapling` 193 → birch log, species 2, trunk 5–7, blob layers — approximate shape pending Mojang configured-feature data. No bee nest, no tall birch. |
| Generation | No birch trees/biomes in `zc-terrain` (oak only); no abandoned camps. Survival source is sapling-grown only, and the first sapling itself is creative/`/give` until generation lands. |
| Tests | **Zero tests name birch_leaves** (grep over `crates --include=*test*.rs`). Generic leaves/loot/key-resolution guards cover it only incidentally; tint, map, loot-rate and no-apple are unpinned. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = specific
systems, L = metadata/future.

| # | Property | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | **Tint colour/system** | fixed `#80A755`, all biomes + inventory | biome-foliage channel at plains `#77AB2F` | **H** — wrong green today, biome drift tomorrow |
| 2 | Descriptor tint model | 3 modes: biome / fixed RGB / none | `tinted: bool` (spruce same bug; cherry/pale right by accident) | **H** (root cause of 1) |
| 3 | Loot rates | sapling 5%, sticks 2%, no apple | exact ✓ (Fortune table absent, shared) | — / M |
| 4 | Map colour | 7 PLANT | 7 ✓ but hard-coded in props arm, descriptor field dead | L (drift) |
| 5 | States/distance/decay/persistent | 28, 1-tick propagation, d7 decay | exact generic ✓ | — |
| 6 | Shears/Silk self-drop | only way to obtain leaf item in survival | no shears/enchantments; item creative-only | M (shared) |
| 7 | Waterlogging | contained source, left on removal, no outflow | state axis exists, mechanics absent; decay → air | M (shared) |
| 8 | Compost 30% / smelt → leaf litter | yes | no composter/furnace consumer, no `compost_chance` field | M (shared) |
| 9 | Generation | birch forest trees, tall birch, camps | none; sapling-grown approx. blob only | M (biome wave) |
| 10 | Bee nest 5% near flowering azalea | oak/birch growth | absent (no azalea/bee systems) | L |
| 11 | Fast graphics / falling particles | option / cosmetic | Fancy only, no particles | L |
| 12 | Sibling: dark oak apple | 0.5% oak **and dark oak** | oak-only gate in loot arm | M (fix with §4) |
| 13 | Tests | — | none name birch; tint/loot/map unpinned | M |

## 4. Parity plan

Birch needs no new block code — one descriptor-schema fix, shared by
spruce, plus pins. Dependency order:

### Step 1 — tint mode in the descriptor (the fix, S)

Replace `LeavesSpecies.tinted: bool` with an enum in `zc-registry`:

```rust
pub enum LeavesTint {
    Biome,            // oak, jungle, acacia, dark_oak, mangrove
    Fixed(u32),       // birch 0x80A755, spruce 0x619961
    None,             // cherry, pale (precoloured texture)
}
```

`leaves_tinted(id) -> bool` becomes `leaves_tint(id) -> LeavesTint`
(const fn, same call sites). Meshing `tint_for_face` maps Biome →
`TintChannel::Foliage`, Fixed → new channels (below), None → None.
Do not special-case birch by name anywhere — the row carries the data,
exactly like `map_wood` fixed the log family.

### Step 2 — fixed-tint channels in meshing/shader (S)

`TintChannel` gains `Birch` and `Spruce` (or one `Fixed` channel with
per-vertex RGB when the per-biome-tint wave lands — channels are the
cheap interim, consistent with Grass/Foliage/Water today). Shader
`tint_color` adds linear-space values matching the existing convention
(sRGB→linear, as `#77AB2F` → `(0.184, 0.407, 0.028)`):

- Birch `#80A755` → approx `(0.216, 0.391, 0.090)`
- Spruce `#619961` → approx `(0.122, 0.318, 0.122)`

Verify the conversion against the three existing constants in the same
change; do not eyeball. Inventory/block-preview icon path must use the
same fixed colour (MC item form is `#80A755`, not `#48B518`). Pack
`[tint]` stays enabled for birch/spruce tiles (near-grey texture needs
the multiply) — add a pack test asserting birch/spruce tiles are
near-greyscale so a future precoloured tile can't double-tint silently.

### Step 3 — consume descriptor `map_color`, apple gate (XS, same pass)

Props arm reads map colour from the descriptor row instead of the
cherry special-case (kill the second source of truth before pale's
unverified value drifts). Loot apple gate becomes descriptor data too
(`apple: bool` on the row: oak + dark_oak true) — fixes gap 12 in the
same edit; birch row false pins no-apple by construction.

### Step 4 — shared systems (recorded, not birch work)

Shears + Silk Touch/Fortune loot context, waterlogging mechanics,
composter (`compost_chance: 30` item field), furnace leaf-litter,
birch-forest generation + tall birch + camps, bee nest, Fast graphics,
falling particles, per-biome tint (birch/spruce explicitly excluded
from that wave — fixed rows must not be swept into the colormap).

### Tests (exact assertions)

- Descriptor: birch row = base 342, denom 20, `Fixed(0x80A755)`,
  map 7, apple false; spruce `Fixed(0x619961)`; cherry/pale `None`;
  oak/jungle/acacia/dark/mangrove `Biome` (anti-sweep pin for the
  per-biome wave).
- Meshing: all 28 birch states → tile 122 + Birch channel, never
  Foliage; spruce likewise; oak stays Foliage.
- Loot (seeded/bounded RNG): birch sapling exactly on roll 0 of 20,
  sticks on 0 of 50 with count 1–2, apple never across forced rolls
  including the oak-apple roll value; dark oak apple on 0 of 200.
- Props: every birch state map 7, blast 0.2, push Destroy,
  ignite/burn 30/60, random_tick true.
- Behaviour (species-blindness pin): birch leaf touching oak log →
  d1; birch chain from birch log settles d1..d6, 7th decays;
  persistent birch d7 never decays.
- Pack: birch tile near-greyscale both packs, tint enabled.

## 5. Architecture notes

No blocker. The bool→enum change is the same lesson as `map_wood` and
`in_logs_tag`: a two-valued field silently misclassifies the third
real case, and the wrong value (plains foliage) is plausible enough to
ship green. `TintChannel` as a small enum of shader constants will not
scale to per-biome tint (that wave needs per-vertex RGB + biome
provider, oak_leaves.md B5) — when it lands, `Fixed(rgb)` rows feed
the vertex colour directly and birch/spruce need no further change,
which is why the descriptor should store the RGB now rather than a
channel id. Loot species lookup by `format!` key prefix per roll is
allocation in a hot-ish path and prefix-fragile (`dark_oak` vs `oak`
is safe today only by spelling); resolving species from state id via
`leaves_props` would need the loot API to take the state, not just the
def — note for the loot-context wave, not a birch fix.

## 6. Open questions for owner

1. `--` criteria: birch at family parity once tint fix + pins land,
   with shears/compost/waterlogging/generation as recorded shared
   deferrals (recommended, consistent with stripped-wood siblings)?
2. Fixed-tint channels now (Birch/Spruce shader cases) vs waiting for
   per-vertex RGB in the per-biome tint wave? Recommendation: channels
   now — birch is visibly wrong today and the enum row survives either
   renderer.
3. Accept Wiki `#80A755` / map 7 as final, or fold into the Mojang
   data-generator confirmation pass with the other map colours?
   (Tint constant is also in JE code constants; low risk either way.)

## 7. Size estimate

Steps 1–3: S (one descriptor field type, two shader cases, meshing
match, loot/props data reads, ~6 tests). No state/id/tile changes, no
save impact. Shared deferrals ride their own waves. Birch then differs
from Minecraft only where every leaves species does.
