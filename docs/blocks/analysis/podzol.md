# podzol — deep analysis and parity plan

Block: `minecraft:podzol` → ours `zc:podzol` (**does not exist yet**).
Status: analysis only, awaiting owner approval. No code changed, no ids claimed.

Sources, in the program's priority order:

1. Structured data: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   (podzol entry), `items.json` in the same folder.
2. Minecraft Wiki, "Podzol" and "Snow" (minecraft.wiki mirrors crawled
   2026-12-25) for behavior semantics; "Block behaviour (Java Edition)"
   defaults via the grass_block analysis.
3. Our code: `crates/zc-registry/src/builtin.rs` (125 states, Phase-0
   `BlockProps`), `crates/zc-behavior/src/grass.rs` (random-tick grass),
   `crates/zc-meshing/src/tiles.rs` (42 tiles), `crates/zc-items/src/lib.rs`
   (loot), `crates/zc-terrain/src/{config,lib,features}.rs` (5 biomes),
   Faithful packs + sparse source clones `~/workspace/faithful-ref/f32|f64`.
4. Sibling analyses: `grass_block.md` (snowy/tint/random-tick machinery),
   `dirt.md` (dirt family, conversions).

Java Edition is the reference edition throughout. ⚠️ marks facts that
could not be verified from the structured dump and should be re-checked
against a live JE client or the vanilla data generator before locking.

---

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:podzol`, item form exists, stack 64 | blocks.json id 11, items.json id 30 |
| Hardness (destroy time) | **0.5** (same as dirt, softer than grass 0.6) | blocks.json, Wiki |
| Blast resistance | **0.5** | blocks.json `resistance`, Wiki |
| Preferred tool | **shovel** (`mineable/shovel`); no minimum tier, `requiresCorrectToolForDrops = false` — bare hand drops loot | blocks.json `material`, no `harvestTools` |
| Breaking time | hand 0.75 s; wooden shovel 0.4; stone 0.2; copper 0.15; iron 0.15; diamond/netherite/gold 0.1 ⚠️ (derived from hardness 0.5 × 1.5 / speed, tick-ceiled: 15/8/4/3/3/2/2/2 ticks at speeds 1/2/4/5/6/8/9/12 — same formula our `zc-items::break_ticks` implements; Wiki table not re-read cell-by-cell) | formula + grass_block §1.1 multipliers |
| Transparent | No; `filterLight = 15` (fully opaque), `emitLight = 0` | blocks.json |
| Collision / outline shape | Full 1×1×1 cube (`boundingBox: "block"`) | blocks.json |
| Flammable | No; does not catch fire from lava | Wiki infobox |
| Friction / speed / jump factor | 0.6 / 1.0 / 1.0 (defaults, not overridden) | Block behaviour defaults |
| Piston push reaction | **NORMAL** (pushable and pullable) | default, Wiki |
| Gravity | No | no falling behavior |
| Map color | **34 PODZOL** (base rgb(129, 86, 49)) — the same color id oak log bark uses on x/z axes | Wiki infobox |
| Note block instrument | Default (Harp) ⚠️ (not in dump; dirt-family default) | inference |
| Sound type | **`gravel`** — break/place `block.gravel.break/place` vol 1.0 pitch 0.8, step/hit/fall gravel set, attenuation 16. Note: *not* the `grass` sound grass_block uses; dirt is also `gravel` | Wiki sounds table |
| Renewable | Yes, indirectly: growing a 2×2 mega spruce converts ground to podzol (§1.5), then Silk Touch harvest | Wiki |
| Block tags (JE) | `bamboo_plantable_on`, `enderman_holdable`, `mushroom_grow_block`, `valid_spawn`, `moss_replaceable`, `lush_ground_replaceable`, `mineable/shovel`, `dirt`, `sniffer_diggable_block` ⚠️ (Wiki data-values list; one mirror truncates it — re-verify against data generator tag dump before implementing tags) | Wiki |
| Randomly ticking | **No.** Podzol is inert: it never spreads, never decays, and is not converted by light, water, or cover (see §1.3). This is the single biggest behavioral difference from grass_block/mycelium, despite sharing their `snowy` property | Wiki |

### 1.2 Block states

Exactly one property, two states (blocks.json: `minStateId 12`,
`maxStateId 13`, `defaultState 13`):

| Property | Values | Default | Meaning |
|---|---|---|---|
| `snowy` | `false`, `true` | `false` | Snowy side/top rendering. True in-game when a snow layer, powder snow, or snow block sits directly on top (JE only; same derivation as grass_block/mycelium) |

- The snowy variant is a rendering state, not an obtainable item: Silk
  Touch drops the plain podzol item, which places as `snowy=false`
  (derivation then re-applies from whatever is above). JE commands can
  place `snowy=true` directly.
- Removing the snow above reverts it immediately (neighbor update, not
  random tick).
- **Unlike grass, thick snow (≥2 layers) does not kill podzol.** Grass
  reverts to dirt under thick snow on random tick; podzol has no decay
  path at all, so it stays podzol (snowy) indefinitely under any cover,
  opaque block, or water. ⚠️ Stated by the Wiki as "does not become dirt
  if a solid block is placed on top, no matter how long"; the thick-snow
  corollary follows from no-random-tick, not separately sourced.

### 1.3 Spread / decay: none (the defining trait)

- Podzol **never spreads** to dirt or anything else.
- Podzol **never decays** to dirt: no light requirement, survives under
  opaque cover, deep water, and in darkness forever.
- **Grass and mycelium cannot spread onto podzol** — their spread target
  is plain dirt only, and podzol is not dirt for that rule (it is in the
  `#dirt` tag, but spread checks the block, not the tag).
- Bone meal on podzol does nothing; bone-mealing adjacent grass does not
  convert podzol. Sheep do not graze it (grazing targets grass_block).
- Consequence for us: podzol needs **no behavior code at all** — no
  random-tick registration, no entry in `zc-behavior`. The only dynamic
  behavior is the shared snowy derivation (§1.2) and tool conversions
  (§1.6). Any implementation that routes podzol through the grass
  spread/decay module would be a parity bug.

### 1.4 Drops and obtaining

- Mined with any tool or bare hand **without** Silk Touch: drops
  **1× dirt** (blocks.json `drops: [28]`, item 28 = dirt). Fortune does
  not change this. Identical rule to grass_block/mycelium.
- Mined with a **Silk Touch** tool (any tool type): drops **1× podzol**
  item. Snowy state is lost.
- Explosion: blast resistance 0.5; loot follows the normal table subject
  to explosion drop decay (same shared system as every block).
- Endermen can pick up podzol (`enderman_holdable`) — a non-Silk-Touch
  way to obtain the item; no enderman exists yet.
- Wandering trader sells podzol for emeralds ⚠️ (trade table not in the
  dump; price/count unverified — record only, no trader system exists).
- Not craftable. No recipe produces podzol.

### 1.5 Natural generation and creation

- **Old growth pine taiga** and **old growth spruce taiga**: podzol
  blankets much of the surface in patches mixed with grass block and
  coarse dirt, especially around the large spruce trees. (Pre-1.18 names:
  giant tree taiga / giant spruce taiga.)
- **Bamboo jungle**: podzol surface patches among the bamboo.
- **Trial chambers**: podzol around bogged and cave-spider trial
  spawners; also abandoned camps in bamboo jungle / old growth taiga
  ⚠️ (newer structure loot/floor detail, Wiki-mirror only).
- **Mega spruce growth (player-driven creation):** growing a large
  spruce from 4 saplings in a 2×2 square converts the topmost ground
  blocks around the trunk to podzol. Replaceable set: grass block, dirt,
  mycelium, coarse dirt, rooted dirt, moss block, pale moss block, mud,
  muddy mangrove roots (and the blocks the saplings were planted on).
  JE reach: at most 6 blocks east/south (+X/+Z), 5 west/north, 3 above
  and 2 below the planting level; the exact randomized disc pattern
  inside that box is ⚠️ unverified here — it belongs to the spruce-tree
  feature analysis, not this block. This is also the renewable-dirt
  route (moss → podzol → mine → dirt).
- Podzol does not generate in any other biome; in particular not in
  regular taiga, snowy taiga, or jungle (non-bamboo).

### 1.6 Tool conversions and planting rules

| Interaction | Minecraft rule | Our system exists? |
|---|---|---|
| Shovel use (right-click) | Converts podzol → **dirt path**, 1 durability, `item.shovel.flatten` sound. Same conversion as grass/dirt/coarse/rooted dirt/mycelium (since 1.17 for podzol). ⚠️ Whether JE requires air (or non-solid) above the block to flatten was not verified; farmland tilling does require air above, flattening is believed to check the above cell too — pin in the dirt_path analysis | No tool-use-on-block system, no dirt_path block |
| Hoe use | **Does nothing.** Podzol cannot be tilled to farmland directly (unlike dirt/grass/coarse/rooted). Workaround in JE: shovel → dirt path → hoe → farmland | No hoe-use system; the *negative* rule must be encoded when tilling lands (allowlist dirt/grass/coarse/rooted/path, never podzol/mycelium) |
| Mushrooms | Brown/red mushrooms can be **placed and spread on podzol at any light level** (`mushroom_grow_block`, like mycelium) and huge mushrooms can grow from it. Normal ground requires light ≤ 12 for mushroom placement/spread | No mushrooms |
| Saplings / flowers / sugar cane / bamboo | Plantable as on dirt/grass (`bamboo_plantable_on` tag) | No planting system; oak trees exist in terrain only |
| Sniffer | Sniffers can dig seeds from podzol (`sniffer_diggable_block`) | No sniffer |
| Animal / mob spawning | `valid_spawn` surface. ⚠️ Whether podzol is in `animals_spawnable_on` (grass is) was not confirmed from the truncated tag list — do not assume passive-spawn parity until tags are pulled | Natural spawn reads `props.spawn_surface` (full cube ⇒ true) |
| Piston | Pushable/pullable as a normal block; snowy state travels, then neighbor update re-derives it | Pistons exist; generic push works once the state exists |
| Fire / lava adjacency | Not flammable, not ignited by lava | No fire system; record `ignite/burn = 0` |
| Composter | Not compostable in JE ⚠️ (grass block likewise; verify with composter analysis) | No composter |

### 1.7 Textures and tint

- Three faces, `cube_bottom_top` shape: top = `podzol_top` (dark
  reddish-brown needle litter), sides = `podzol_side` (dirt with a brown
  fringe band at the top — **pre-colored in the texture**, there is no
  greyscale overlay and no `tintindex`), bottom = plain `dirt`.
- **No biome tint on any face.** Unlike grass top/overlay and leaves,
  podzol renders identically in every biome. Meshing must tag
  `TintChannel::None` everywhere; the pack must not enable tint for its
  tiles. (This also means podzol is immune to the per-biome-tint blocker
  that grass/leaves/water carry.)
- Snowy state: Wiki says "snowy side and top texture"; the Snow article
  says the cover "turns white on the top and around the sides" for
  grass/mycelium/podzol. There is **no `podzol_snow*` texture file** in
  vanilla/Faithful (verified in both Faithful source clones: only
  `podzol_top.png` and `podzol_side.png` exist), so the snowy model
  necessarily reuses shared snow tiles. ⚠️ Exact vanilla model mapping
  unverified — candidates: side = `grass_block_snow`, top = `snow`
  (fully white), or top = `podzol_top` hidden under the snow layer.
  Our grass snowy mapping already chose side `grass_snow_side` + top
  `snow` (tiles 40/41); podzol snowy should reuse the identical pair for
  consistency unless the vanilla model check says otherwise. Bottom
  stays `dirt`.
- Faithful assignment (both packs): `podzol_top.png` ← Faithful
  `podzol_top.png`, `podzol_side.png` ← Faithful `podzol_side.png`,
  verbatim, no compositing (unlike `grass_side`). Both files confirmed
  present at 32× and 64× in `~/workspace/faithful-ref/f32|f64`.
  License hygiene as usual: only these two needed tiles, credit +
  unmodified LICENSE already in each pack, document in pack.toml header.

---

## 2. ZaCraftntion today

### 2.1 Registry (`crates/zc-registry/src/builtin.rs`)

- **Podzol does not exist.** 125 states (0..=124, append-only);
  `GRASS_BLOCK_SNOWY = 124` was the last append. The dirt family today is
  exactly dirt (2), grass_block (3), grass_block_snowy (124). No coarse
  dirt, rooted dirt, mycelium, farmland, dirt path, or mud either.
- Phase-0 `BlockProps` already has every field podzol needs:
  `blast_resistance`, `friction`, `push`, `ignite/burn_odds`,
  `random_tick`, `gravity`, `replaceable`, `map_color`, `sound`,
  `tool_tier`, `requires_correct_tool`, `drop`, `spawn_surface`,
  `sight_opaque`. `apply_minecraft_props` fills dirt as
  blast 0.5 / map 10 / `SoundGroup::Gravel` and grass as blast 0.6 /
  map 7 / `SoundGroup::Grass` / `random_tick = true` / drop dirt.
  Podzol is a dirt-shaped row with map 34 and `random_tick = false`
  (the default) — **no schema change needed**.
- Defaults in `apply_minecraft_props` already give a full opaque cube
  `sight_opaque = true`, `spawn_surface = true`, `drop = Some(own key)`;
  podzol only needs the drop overridden to `zc:dirt`.

### 2.2 Behavior (`crates/zc-behavior/src/grass.rs`)

- Grass spread/decay is implemented and wired (random-tick dispatch,
  sky-darkening, brightness gates). Spread target check is
  `world.get_block(target) == builtin::DIRT` — exact-state equality.
  **Podzol is therefore automatically spread-proof the day it exists**,
  with zero behavior changes. This is the correct-by-construction case;
  it must be pinned by a test so a future "dirt family" refactor does
  not silently make podzol spreadable.
- Snowy derivation does **not** exist yet for grass either: state 124 is
  reachable via commands/preview, and derivation activates when snow
  layer/block states land (per grass_block analysis §4 Step 1). Podzol
  snowy inherits exactly that pending mechanism — same predicate, same
  neighbor-update hook, no podzol-specific code.
- No tool-use-on-block anywhere (no shovel flatten, no hoe till), no
  dirt_path/farmland states to convert to.

### 2.3 Meshing / rendering / textures

- `zc-meshing/src/tiles.rs`: 42 builtin tiles (0..=41; 40
  `GRASS_SNOW_SIDE`, 41 `SNOW`), atlas capacity 64, `u64` tint mask.
  `tile_for_face`/`tint_for_face` are per-state match arms; grass snowy
  maps Up→`SNOW`, Down→`DIRT`, sides→`GRASS_SNOW_SIDE`, no tint.
  Podzol needs two new tile ids (top, side) and arms mirroring grass
  with `TintChannel::None` on all faces including the top.
- Faithful packs contain neither podzol tile yet; pack.toml has no
  podzol lines. Source files verified present in both resolutions
  (§1.7). No compositing, no tint flag.

### 2.4 Items / mining / loot (`crates/zc-items`)

- No `zc:podzol` item. Block items exist for dirt/grass; loot resolution
  (`resolve_loot`) reads `props.drop` generically, so podzol mined
  without Silk Touch drops dirt **for free** once the row sets
  `drop = Some("zc:dirt")` and the dirt item resolves.
- **Silk Touch does not exist** in the items engine (no enchantment
  context; `resolve_loot` doc says "Fortune/Silk Touch layer on later").
  So the silk-self half of §1.4 is blocked on the same shared
  enchantment work as grass/glass — not podzol-specific. Until then
  podzol is obtainable only via creative inventory / commands, exactly
  like grass block today.
- Mining time comes from hardness + tool tag generically
  (`break_ticks`): hardness 0.5 + Shovel reproduces §1.1 times with no
  new code.

### 2.5 Terrain (`crates/zc-terrain`)

- Five biomes only: Ocean, Plains, Forest, Desert, RockyHills
  (`config.rs`). No taiga of any kind, no jungle/bamboo jungle, no
  spruce trees (oak only, `features.rs`), no snow placement.
  `surface_block_with_context` returns sand/gravel/grass/stone only.
- Therefore podzol has **no natural generation home** in the current
  worldgen, and no mega-spruce conversion path. Adding the block alone
  makes it a creative/command/silk-only block until a taiga/jungle biome
  wave lands. Whether that is acceptable for `--` is an owner question
  (§5) — block parity and biome parity are separable, but a player in
  survival would never see podzol.

---

## 3. Gap table

Severity: **H** = visible wrong behavior in normal play today;
**M** = wrong in reachable situations / blocks parity sign-off;
**L** = cosmetic, future-system, or record-only.

| # | Property / behavior | Minecraft | Ours | Severity |
|---|---|---|---|---|
| 1 | Block existence | `minecraft:podzol`, 2 states | absent from registry | **H** for the block itself (nothing to place/mine/see) |
| 2 | Hardness 0.5 / blast 0.5 / shovel / opaque full cube / friction 0.6 / push NORMAL / not flammable | §1.1 | schema supports all; no row yet | M (data-only fix) |
| 3 | `snowy` state | 2 states, derived from snow above | no podzol states; snowy derivation itself still pending snow blocks (shared with grass) | M (needs snow wave) |
| 4 | No spread / no decay / no random tick | inert forever | automatically satisfied if row sets `random_tick = false` and behavior never touches it; grass spread target is exact `DIRT` | — match by construction (pin with test) |
| 5 | Grass/mycelium cannot spread onto podzol | target is plain dirt only | exact-state check already guarantees it | — match by construction (pin with test) |
| 6 | Drop: dirt; Silk Touch → podzol | loot table | generic `props.drop` gives dirt; Silk Touch system absent (shared with grass/glass) | M (survival obtainability) |
| 7 | Item form (stack 64, places snowy=false) | exists | no item | M (data-only fix) |
| 8 | Textures top/side/bottom, no tint | `podzol_top`/`podzol_side`/`dirt`, pre-colored | tiles absent from meshing + both Faithful packs | M (asset mapping only) |
| 9 | Snowy rendering | white side/top via shared snow tiles ⚠️ exact model unverified | grass snowy pair (tiles 40/41) exists to reuse | L until snow exists |
| 10 | Map color 34 PODZOL / sound `gravel` | §1.1 | fields exist (`map_color`, `SoundGroup::Gravel`); no maps/audio consumers | L record-only |
| 11 | Shovel → dirt path | conversion + durability + sound | no tool-use system, no dirt_path | M (shared conversion wave) |
| 12 | Hoe does nothing | negative rule | no hoe-use system; must encode allowlist when tilling lands | L now, M at tilling wave |
| 13 | Natural generation: old growth taigas, bamboo jungle, trial chambers | surface blanket/patches | no taiga/jungle biomes, no structures | **H** for survival visibility; terrain-scope, not block-scope |
| 14 | Mega spruce growth conversion | 2×2 spruce converts ground disc | no spruce, no sapling growth | M (tree-feature wave) |
| 15 | Mushroom place/spread any light; sapling/flower/cane/bamboo planting | `mushroom_grow_block` etc. | no planting/mushroom systems, no tags | L future-system |
| 16 | Tags (`dirt`, `valid_spawn`, `enderman_holdable`, `sniffer_diggable_block`, …) | data-driven | no tag system; `spawn_surface` default true approximates `valid_spawn` | L until consumers exist |
| 17 | Enderman pickup / wandering trader sale / sniffer digging | §1.4/§1.6 | no such entities | L out of scope |
| 18 | Bone meal / sheep grazing do nothing | negative rules | no bone meal/sheep; nothing to fix, record only | — |

---

## 4. Parity plan

Dependency order. **No ids are claimed by this analysis** — state, tile,
and item ids come from the single allocation ledger at implementation
time (parallel wave analyses are proposing appends concurrently).

### Step 1 — Registry rows (zc-registry)

Append **2 state ids** from the ledger:
- `zc:podzol` — `opaque_cube(..., 0.5, ToolTag::Shovel)`.
- `zc:podzol_snowy` — identical def, variant key following the
  `zc:grass_block_snowy` convention (save palette stores keys; the
  state-props generalization, when it lands, records both as
  podzol[snowy=false/true]).

Props arm in `apply_minecraft_props` for both keys:
`blast_resistance = 0.5`, `map_color = 34`, `sound = SoundGroup::Gravel`,
`drop = Some("zc:dirt")`, and explicitly **not** `random_tick`
(default false — add a comment that podzol is inert, unlike grass, so a
future editor does not "fix" it by copying the grass arm).
Everything else is already the default: friction 0.6, push Normal,
ignite/burn 0, gravity false, replaceable false, spawn_surface true,
sight_opaque true, tool tier None, requires_correct_tool false.

### Step 2 — Tiles + meshing + Faithful packs

- Append **2 tile ids** from the ledger: `PODZOL_TOP`, `PODZOL_SIDE`.
  Snowy reuses existing `GRASS_SNOW_SIDE` (40) + `SNOW` (41) + `DIRT`
  (2) — no third tile. Atlas 42→44 of 64, tint mask unaffected
  (podzol tiles untinted; mask bit stays 0).
- `tile_for_face`: podzol Up→`PODZOL_TOP`, Down→`DIRT`, sides→
  `PODZOL_SIDE`; podzol_snowy Up→`SNOW`, Down→`DIRT`, sides→
  `GRASS_SNOW_SIDE` (mirroring grass snowy exactly, pending the ⚠️
  vanilla-model check in §1.7).
- `tint_for_face`: `TintChannel::None` for both states, all faces.
  Explicitly do **not** copy the grass-top tint arm.
- Both Faithful packs: add `tiles/podzol_top.png` and
  `tiles/podzol_side.png` verbatim from the matching-resolution source,
  pack.toml tile lines with tint off, header comment noting verbatim
  (no composite), CREDITS.md tile list updated. License copy/link
  already present; only-needed-tiles rule satisfied (2 tiles).

### Step 3 — Item + loot (zc-items)

- Append **1 item id** from the ledger: block item `zc:podzol`,
  max_stack 64, places the `snowy=false` state, fuel 0.
- Loot needs no code: `props.drop = zc:dirt` + generic `resolve_loot`.
  Silk Touch → self waits for the shared enchantment context (same
  blocker as grass/glass); when it lands, podzol joins the
  "silk drops self, else props.drop" family — no podzol-specific table.
- Creative inventory / block preview pick the new states up through the
  registry automatically (verify counts in UI tests, as the 124→125
  append required).

### Step 4 — Snowy derivation (shared, when snow lands)

No podzol-specific work: extend the grass snowy neighbor-update hook's
state-pair table with (podzol, podzol_snowy) when snow layer/block
states exist. Until then `zc:podzol_snowy` is command/preview-reachable
only, exactly like grass snowy today. Piston moves re-derive via the
same hook.

### Step 5 — Conversions (shared tool-use wave, not podzol-only)

When tool-use-on-block + dirt_path land: shovel-use allowlist gains
podzol → dirt_path (1 durability, flatten sound); hoe-use allowlist
must **exclude** podzol (and mycelium) while including
dirt/grass/coarse/rooted/dirt_path. Encode both lists in one place
(the dirt-family conversion table) so the negative rule cannot drift.

### Step 6 — Generation (terrain wave, owner-scoped)

Deferred until a taiga/jungle biome wave: old growth pine/spruce taiga
surface patches (podzol + coarse dirt + grass mix around large
spruces), bamboo jungle patches, mega-spruce growth conversion disc
(§1.5 replaceable set + reach box; exact pattern from the spruce
feature analysis). Trial-chamber/abandoned-camp placement belongs to
structures. None of this blocks Steps 1–3.

### Tests to add (exact assertions)

- zc-registry: both podzol defs hardness 0.5, opacity 15, emission 0,
  FullCube, collision, tool Shovel; props blast 0.5, map_color 34,
  sound Gravel, `random_tick == false`, drop `zc:dirt`,
  spawn_surface true, push Normal.
- zc-behavior: grass beside podzol with light ≥ 9 above never converts
  podzol over N seeded random ticks (spread-proof pin); podzol under an
  opaque cover / in darkness is unchanged after random ticks (inert
  pin — guards against routing podzol through grass decay).
- zc-items: `break_ticks(podzol, None) == 15`,
  wooden shovel 8, stone shovel 4; `resolve_loot` without silk =
  `[(dirt, 1)]` for hand and every shovel tier; item places
  snowy=false state, stack 64.
- zc-meshing: face→tile mapping for both states; tint channel None on
  all 12 face/state combinations.
- Pack loading: both Faithful packs resolve podzol_top/podzol_side at
  their tile size with tint disabled (existing pack tests extended).

### Allocation needs summary (claim nothing)

| Resource | Count | Notes |
|---|---|---|
| Block state ids | 2 | podzol + podzol_snowy, append-only from ledger |
| Tile ids | 2 | top + side; snowy reuses tiles 40/41/2 |
| Item ids | 1 | block item, places snowy=false |
| Faithful files | 2 per pack | verbatim, no composite, tint off |
| Behavior code | 0 | inert by design; snowy hook shared later |
| Schema fields | 0 | Phase-0 props already sufficient |

---

## 5. Blockers and owner questions

**Blockers (shared systems, none podzol-specific):**

- B1. **Snow states + snowy derivation** — podzol_snowy (and grass
  snowy) stay command-only until snow layer/block exists.
- B2. **Silk Touch / enchantment context** in zc-items — without it,
  survival players cannot obtain podzol as an item (same as grass).
- B3. **Tool-use-on-block + dirt_path** — shovel flattening; hoe
  negative rule must land with tilling.
- B4. **Taiga/jungle biomes + spruce trees** in zc-terrain — without
  them podzol never generates and mega-spruce creation is impossible.
- B5. **Tag system** — `mushroom_grow_block`, `dirt`,
  `enderman_holdable`, etc. have no consumer yet; record-only.
- B6. ⚠️ **Vanilla snowy model mapping** (§1.7) and ⚠️ tag list /
  flatten-above-cell rule / trader trade — verify against vanilla data
  generator output or live JE before locking those details. None blocks
  Steps 1–3.

**Owner questions:**

1. Scope: land podzol as a block-only wave (Steps 1–3, creative/command
   obtainable, no natural generation) and defer taiga generation to a
   biome wave — or hold podzol until old-growth taiga exists so it is
   survival-visible on arrival? Recommendation: block-only now; it is
   one of the cheapest blocks in the programme (zero behavior code) and
   unblocks the dirt-family conversion table.
2. Does `--` (done) for podzol require natural generation, or is
   block-level parity (props/states/textures/drops/inertness) enough
   with generation tracked under the biome wave? This sets the bar for
   every biome-bound block after it (mycelium, nylium, …).
3. Snowy top: reuse our grass-snowy choice (white `snow` top) for
   podzol without waiting for the vanilla-model check, accepting a
   possible one-tile correction later?
