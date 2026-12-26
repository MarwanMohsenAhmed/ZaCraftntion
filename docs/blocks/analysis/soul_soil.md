# soul_soil — deep analysis and exact-parity plan

Status: studied; state 827 landed as a static cube (concurrent wave).
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki "Soul Soil"
(accessed 2026-12-26), the sibling `soul_sand.md` / `basalt.md`
analyses, and the current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

The static row is exact — state 827, hardness/blast 0.5/0.5,
shovel-fastest with no harvest gate, map colour 26 COLOR_BROWN,
Faithful tile 353 in both packs, stack-64 block item, full-cube
collision (correctly **no** slow, **no** sink, **no** bubble column,
unlike soul sand) — but every consumer that makes soul soil worth
having is absent: fire lit on it does not become soul fire (no fire
engine at all), the basalt generator (lava over soul soil beside blue
ice) does not exist in `zc-behavior` fluid code, Soul Speed has no
enchantment system to hook, the wither cannot be summoned on it, and
soul torch / soul campfire recipes cannot resolve because those blocks
do not exist. Sound group is also wrong (`Sand` instead of the
dedicated `soul_soil` type) and there is no `instrument` field (cow
bell, shared with soul sand). Allocation to fix the row itself:
**0 new states, 0 tiles, 0 items**. `--` should wait for at least the
soul-fire base behaviour + basalt generator, since a decorative brown
cube is not parity; the row alone is, however, already correct, so
this is a consumer wave, not a data wave.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:soul_soil`, block + item, stack 64 | data (block 287, item 362 in 26.1; block 286 in 1.21.11) |
| Block states | 1 (no properties) | data (`states: []`, min=max=6999 in 26.1) |
| Hardness | 0.5 | data + Wiki |
| Blast resistance | 0.5 | data (`resistance`) + Wiki |
| Luminous | no (emission 0) | data |
| Light filtering | `filterLight = 15`, fully opaque | data |
| Tool | shovel fastest (`mineable/shovel`), **no harvest gate** — hand drops it | data + Wiki |
| Drops | itself, any tool or hand | data (`drops: [soul_soil]`) |
| Gravity | **none** — never falls | Wiki |
| Flammable | no; does not catch fire from lava; burns indefinitely only when manually ignited on the top face, as soul fire | Wiki |
| Map colour | 26 COLOR_BROWN | Wiki |
| Note-block instrument | Cow Bell | Wiki |
| Sound type | dedicated `soul_soil` (not generic sand) | Wiki |
| Push reaction | Normal (pistons move it) | general rules |
| Collision/outline | **full cube** — no sink | Wiki |
| Tags | `soul_fire_base_blocks`, `soul_speed_blocks`, `wither_summon_base_blocks`, `mineable/shovel` | Wiki |
| Renewable | **yes** — soul campfire broken without Silk Touch drops soul soil, and soul campfires can be crafted from soul sand | Wiki |

Breaking: hand `ceil(0.5*30/1) = 15` ticks (0.75 s); wooden shovel
(speed 2) 8 ticks; diamond shovel (speed 8) 2 ticks. No tier ever
gates the drop. Identical mining row to soul sand.

### 1.2 The soul-sand contrast (pinned negatives)

Soul soil is defined by what it does **not** do versus soul sand;
copying soul-sand behaviour onto it is the clone trap:

- **No slow, no sink** — normal walk speed, full-height collision.
  (Soul sand: 0.4 velocity multiplier, 14/16 collision top.)
- **No bubble column** under water. (Soul sand: upward column.)
- **No nether wart growth** — wart grows on soul sand only; soul soil
  does not substitute. This is the single most common mix-up.
- Items do not fall through it into a hopper below (full cube).

And the shared positives, where soil **does** substitute for sand:

- **Soul fire base** — fire lit on top becomes soul fire.
- **Soul Speed** activation (see §1.4).
- **Wither summon base** — 4 soul soil (or soul sand, mixed allowed
  [verify mixed T]) in the T configuration + 3 wither skeleton skulls.
  (Some secondary guides claim soil cannot summon; the Wiki and the
  `wither_summon_base_blocks` tag say it can — trust the tag.)
- **Crafting ingredient** — soul torch and soul campfire accept soul
  soil or soul sand interchangeably (`soul_fire_base_blocks` item tag).

### 1.3 Soul fire

- Fire ignited on the top face of soul soil (or soul sand) is **soul
  fire**: blue, emission **10** (dimmer than normal fire's 15),
  burns indefinitely while the base block remains, does not spread
  [verify spread rules], and deals **2 HP per damage tick** to
  entities inside versus normal fire's 1 [verify tick cadence].
- Soul fire does **not** repel piglins (normal fire does); soul
  campfires/torches/lanterns do repel piglins. Pin this asymmetry
  before the piglin wave sweeps soul fire in.
- Natural soul fire in soul sand valleys sits on soul soil, not soul
  sand — a generation detail for the Nether wave.
- Removing/pushing the base block extinguishes the fire; the base
  block itself is never consumed.

### 1.4 Soul Speed

- Boots with Soul Speed I–III (treasure enchantment: piglin bartering
  / bastion loot, not the enchanting table) move faster on
  `soul_speed_blocks` (soul sand + soul soil) instead of being slowed
  (sand) or unaffected (soil), at a boot-durability cost per distance
  travelled, with soul particles. Exact speed bonus per level
  [verify decompiled]. No enchantment system exists here yet; record
  the contract so the soul-sand slow implementation leaves the hook
  and tags both blocks from day one.

### 1.5 Basalt generator (the renewable identity)

- **Rule:** lava (flowing or source [verify]) sitting **on top of
  soul soil** and **directly adjacent to blue ice** converts into
  basalt. Soul sand does **not** substitute; packed ice does **not**
  substitute for blue ice.
- This is the renewable basalt farm and the reason soul soil is
  gathered in bulk. Precedence versus the water-contact rules
  (cobblestone/obsidian/stone) when both could fire is flagged
  `[verify decompiled]` in `basalt.md`; do not guess the order.
- Blue ice already landed (state ~824, tile present); basalt landed
  in wave 35. Soul soil is the third leg; only the fluid rule is
  missing.

### 1.6 Crafting and obtaining

- **Soul torch:** coal or charcoal + stick + soul soil/sand → 4.
- **Soul campfire:** 3 sticks + soul soil/sand + 3 logs/stems/wood/
  hyphae (any) → 1. Broken without Silk Touch it drops **soul soil**
  (even if crafted from soul sand) — the renewability loop.
- **Soul lantern:** soul torch + 8 iron nuggets (consumer of the
  torch, not of soil directly).
- Natural generation: soul sand valley floors/ceilings mixed with
  soul sand, bone blocks, basalt pillars, natural soul fire. No
  Nether dimension exists here, so today it is creative/`/give` only.
- No smelting, no composting, not a beacon base, not fuel.

## 2. Current ZaCraftntion behaviour

- `crates/zc-registry/src/builtin.rs`: `SOUL_SOIL = 827`,
  `opaque_cube("zc:soul_soil", 0.5, ToolTag::Shovel)`; props arm sets
  blast 0.5, map 26, `SoundGroup::Sand`. No harvest gate (correct),
  self-drop by schema default (correct), full cube (correct).
- `crates/zc-meshing/src/tiles.rs`: tile 353 `SOUL_SOIL`, arm
  `builtin::SOUL_SOIL => SOUL_SOIL`; Faithful `soul_soil.png` present
  in both bundled packs (verified on disk).
- `crates/zc-items/src/lib.rs`: `block_item("zc:soul_soil", …)` —
  stack-64 item resolves for `/give` and creative inventory.
- Absent consumers, verified by grep: no fire/soul-fire code, no
  basalt rule in `zc-behavior` fluid handling (only
  cobble/obsidian/stone contact rules), no soul torch/campfire items
  or recipes, no enchantments/Soul Speed, no wither, no Nether
  generation, no `instrument` field on `BlockProps`, no
  `SoundGroup::SoulSoil` variant, zero tests naming soul soil.

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | No soul fire: ignition on top does nothing (no fire engine, no flint and steel) | H (identity) | fire wave + use-on-block seam |
| 2 | No basalt generator rule in fluid code | H (identity) | fluid contact precedence decision |
| 3 | No Soul Speed hook/tag data | M | enchantment system; tag both soul blocks when slow lands |
| 4 | No wither summon base | M | wither + skull item + edit-application pattern hook |
| 5 | Soul torch / soul campfire absent, so recipes + renewability loop absent | M | torch/campfire family wave |
| 6 | No Nether/soul-sand-valley generation; creative-only source | M | dimension + biome waves |
| 7 | Sound `Sand` instead of dedicated `soul_soil` type | L | `SoundGroup` variant (pair with soul sand fix) |
| 8 | No `instrument` field (cow bell unrecorded) | L | shared note-block schema |
| 9 | Zero pin tests naming soul soil | L | XS, land with any touch |

## 4. Dependency-ordered plan

1. **XS hygiene (now):** pin tests for the landed row (0.5/0.5, map 26,
   no gate, self-drop, full-cube collision, tile 353); add
   `SoundGroup::SoulSoil` + `SoulSand` variants together so the pair
   never drifts.
2. **Basalt generator (fluid wave, cheapest identity):** in the fluid
   contact step, lava cell with soul soil below and blue ice
   horizontally adjacent → basalt, after resolving precedence against
   water-contact rules `[verify decompiled]`. Tests: generator loop
   refills, soul-sand floor does nothing, packed-ice neighbour does
   nothing, lava beside blue ice without soil does nothing.
3. **Soul fire (fire wave):** `soul_fire_base_blocks` as explicit tag
   data (soil + sand), ignition chooses soul fire (emission 10,
   2 HP/tick, indefinite while base present, no piglin repel) versus
   normal fire; base removal extinguishes. Shared with the
   infiniburn-top rule for netherrack/magma — one mechanism, two
   fire kinds.
4. **Soul torch + soul campfire (family wave):** recipes accepting
   soil-or-sand via the tag group; campfire non-Silk drop = soul
   soil (renewability); piglin-repel radius for campfire/torch/
   lantern but not soul fire block.
5. **Soul Speed (enchantment wave):** tag-driven speed bonus +
   durability drain on both soul blocks; land together with the
   soul-sand slow so the pair is tested as one matrix.
6. **Wither (boss wave):** T-pattern detection over
   `wither_summon_base_blocks` (soil/sand, mixed [verify]) + 3 skulls,
   head-placed-last trigger via the edit-application hook.
7. **Generation (Nether wave):** soul sand valley floor/ceiling mix,
   natural soul fire on soil, basalt pillars; no fake overworld
   scatter before then.

## 5. Owner questions

- `--` criteria: recommended held until soul fire + basalt generator
  land (the two behaviours a player can test today once fire exists),
  not held for wither/Soul Speed/generation. Owner call.
- Basalt-generator precedence vs water contact: verify against
  decompiled before implementing, or accept a documented guess?
- Land the `SoundGroup` pair fix now as XS, or batch with the audio
  wave?

## 6. Uncertainties flagged, not invented

- Mixed soul soil + soul sand wither T [verify].
- Soul fire spread rules and damage tick cadence [verify].
- Basalt rule: flowing vs source lava, exact adjacency (horizontal
  only?), precedence vs water contact [verify decompiled].
- Soul Speed speed bonus per level and durability drain rate
  [verify decompiled].
