# Creaking Heart — deep analysis

Block: `minecraft:creaking_heart`. ZaCraftntion: **one inert cube
landed concurrently** (state 864, tiles 392/393, stack-64 block
item) — this analysis audits that row. The row is the least
important part of the block: a creaking heart is a **linked-mob
controller** (spawns, protects, tracks, and despawns a creaking;
grows resin when the creaking is hit; reports distance to a
comparator), and none of that exists. Allocation needed, counts
only, no new ids claimed: **18 states total** (1 landed, +17),
**6 tiles** (2 landed, +4 dormant/awake), 1 item (landed).
Faithful tiles verified in both local clones:
`creaking_heart{,_awake,_dormant}.png` +
`creaking_heart_top{,_awake,_dormant}.png` (f32 + f64); only the
plain (uprooted) pair is in the packs.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **18 states**: `axis` (x/y/z) × `creaking_heart_state`
  (`uprooted`/`dormant`/`awake`) × `natural` (bool). Dump: 26.1
  block 199, states 3889–3906; 1.21.11 block 198, states
  3688–3705. Identical rows in both versions. Default state is
  axis=y, uprooted, natural=false.
- **Static row**: hardness **10.0** (highest of any axe block),
  blast resistance 10.0, stack 64, `filterLight` 15 (opaque full
  cube, full collision, suffocates), emission 0 in **all** states
  (the awake orange eyes are texture, not light — do not add
  emission), non-flammable. Axe is speed-only: **no harvest
  gate**, any tool or hand breaks it and gets the drop. Breaking
  is slow even with good axes (~12.5 s iron axe).
- **Axis**: placed like a log — axis follows the clicked face.
  The end-grain (`_top`) texture shows on the two axis faces, the
  side texture on the other four, per state (6 tiles total).
- **Activation sandwich**: the heart is `uprooted` unless the two
  cells along its own axis hold pale-oak-family blocks — pale oak
  log, stripped pale oak log, pale oak wood, or stripped pale oak
  wood — **with the same axis orientation as the heart**. All
  four forms count (stripped wood included); planks, other
  species, and mismatched-axis pale logs do not. When sandwiched:
  `dormant` by day, `awake` at night (day-time **12600–23400**,
  the `gameplay/creaking_active` environment attribute; Overworld
  only by default, thunderstorms also wake it `[verify]`).
  Removing a sandwich log before a creaking has spawned reverts
  it to `uprooted`; once a creaking is linked, removing logs does
  **not** uproot it until the heart is broken.
- **Spawning**: an awake heart with no linked creaking waits
  2 ticks, rechecks the sandwich, then searches a **33×17×33**
  box centred on itself (±16 horizontal, ±8 vertical) for a valid
  spawn spot (solid non-leaf top below, creaking volume free of
  solids/liquid/entities; solids 2+ blocks above the ground
  inside the hitbox are ignored `[verify]`), retrying until it
  succeeds or is destroyed/uprooted; ~20-tick recheck cadence
  plus 2 ticks before the spawn `[verify exact cadence]`.
- **Link lifecycle**: exactly one linked creaking per heart. The
  creaking is **immune to all damage** while linked; breaking
  the heart kills it instantly (crumbles, no drops/XP). The heart
  removes/replaces it when: dawn comes (unless name-tagged —
  named creakings persist through the day but stay damage-immune
  and still get removed for straying/stuck), it strays **>34
  blocks** from the heart, or a player overlaps its hitbox for a
  few seconds `[verify exact ticks]`. A spawn-egg creaking is a
  different thing: unlinked, 1 HP, takes damage, stays by day —
  do not clone its behaviour onto the linked one.
- **Resin generation**: when the linked creaking is attacked at
  night by a player, a tamed wolf, or a player-caused explosion,
  the heart places **2–3 resin clumps** on faces of pale-oak-
  family blocks (log/stripped/wood/stripped wood) that are
  **connected to the heart** and within **2 blocks taxicab
  distance**, closest first; **5-second (100-tick) cooldown**
  between payouts. A particle trail flies creaking→heart on hit
  (that is how players find it). Dormant/uprooted hearts generate
  nothing. Resin clump itself is a 128-state multi-face block
  (6 face bools × waterlogged, dump states 8518–8645), hardness
  0, breaks instantly by hand, drops itself per face `[verify
  per-face count]`, map colour 37 TERRACOTTA_ORANGE.
- **Drops**: without Silk Touch, **1–3 resin clumps** (Fortune
  raises the max by 1/level, up to 6 at Fortune III); with Silk
  Touch, the heart itself. Dump `drops` = resin_clump item only —
  the self-drop is silk-only, never the default. Breaking a
  **`natural=true`** heart additionally pays **20–24 XP**
  (Survival only). Explosion destruction drops follow the same
  loot `[verify]`.
- **`natural`**: true only for world-generated hearts (and
  preserved through Silk Touch collection/replacement? — placed
  hearts are natural=false `[verify]`). It gates the XP payout
  and nothing else observable; player-grown pale oaks never
  generate hearts.
- **Generation**: **10%** of pale oak trees in the pale garden
  contain a heart inside the top of the trunk, always fully
  covered by pale oak logs, never exposed to air; also in some
  abandoned-camp variants `[verify]`. No other biome/source.
- **Crafting**: shaped vertical column — pale oak log / **block
  of resin** / pale oak log → 1 creaking heart. Plain pale oak
  **log** only: stripped log and pale oak wood do **not**
  substitute in the recipe (they only count for activation).
  Resin block = 9 resin clumps; resin clump smelts to resin
  brick. Crafted hearts work anywhere in the Overworld when
  sandwiched (advancement "Heart Transplanter", 1.21.6).
- **Comparator**: reads the heart directly — output
  `15 − floor(distance/32 × 15)` where distance is Euclidean
  heart→linked-creaking; 0 when no creaking is linked. The heart
  emits no redstone power itself and is not a conductor beyond
  ordinary opaque-cube rules `[verify]`.
- **Sound**: dedicated `creaking_heart` sound type (creaks on
  state change/spawn), not generic wood. Note-block instrument
  bass drum `[verify]` (wood-family default). Map colour
  `[verify]` — landed 26 COLOR_BROWN is unconfirmed.

## 2. Current ZaCraftntion behaviour

- **Row**: state 864 `opaque_cube("zc:creaking_heart", 10.0,
  ToolTag::Axe)`, props blast 10.0, map 26, `SoundGroup::Wood`.
  Hardness/blast/tool/opacity correct; no harvest gate (correct
  by default). Tiles 392 (top) / 393 (side) wired by direction —
  but always on Up/Down vs sides: there is no axis, so a
  "sideways" heart cannot exist and the end grain never rotates.
- **Drop is wrong**: no loot arm, so `resolve_loot` falls through
  to the schema self-drop — mining pays the heart itself, where
  Minecraft pays 1–3 resin clumps and the heart only under Silk
  Touch. There is no `zc:resin_clump` item or block at all, no
  Silk Touch/Fortune context in `resolve_loot` (held item only),
  and no XP system for the natural-heart payout.
- **No states**: no axis placement (sim log-axis-by-clicked-face
  exists for logs but is not wired to this key), no
  uprooted/dormant/awake machine, no `natural` bit, dormant/awake
  tiles absent from both packs.
- **No behaviour**: `zc-behavior` has no creaking module;
  `neighbor_changed` is schedule-only (no immediate seam), and
  behaviour receives `sky_darkening`, not day-time — the
  12600–23400 night window cannot even be expressed from current
  inputs (sky darkening is a light value, wrong during storms
  and under roofs; the heart keys off time, not light).
- **No creaking entity**: `EntityKind` is pig/zombie/villager
  (+ item/falling drops). No linked-mob identity, damage
  immunity, freeze-when-watched AI, name-tag persistence, or
  heart↔entity reference in either direction. Behaviour cannot
  see entities at all today, so spawn/link/despawn has no home.
- **No recipe**: resin block (861) and pale oak log exist, but
  no creaking-heart recipe; `Recipe` is ingredient-count based
  (no shaped patterns), so the vertical-column shape can only be
  approximated as 2 pale logs + 1 resin block, `needs_table`.
  Note the sibling resin block row itself looks wrong: landed
  1.5/pickaxe vs dump hardness **0.0**, no tool `[verify blast]`.
- **No generation**: no pale garden biome, pale oak trees are
  sapling-grown approximations; the 10% covered-trunk heart has
  nowhere to generate. Creative/`/give`-only today.
- **No comparator/analog channel** anywhere in the tree, no
  particle system for the hit trail, no dedicated sound group.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States | 18 (axis×state×natural) | 1 inert | identity |
| Activation sandwich | 4 pale forms, same axis | absent | identity |
| Day/night state | dormant/awake 12600–23400 | absent, no time input | identity |
| Creaking spawn/link | 33×17×33, immune, lifecycle | no entity, no link | identity |
| Resin on hit | 2–3 clumps, 100t cooldown | no clump block/item | identity |
| Drop | 1–3 clumps, silk=self, natural 20–24 XP | self-drop always | wrong loot |
| Recipe | log/resin block/log column | absent (ingredients exist) | survival chain |
| Generation | 10% pale garden trunks | no biome | source |
| Comparator | 15−floor(d/32×15) | no analog channel | redstone |
| Tiles | 6 (3 states × side/top) | 2 (uprooted only) | visual |
| Map/sound/instrument | dedicated `[verify]` | 26/Wood generic | data |

## 4. Plan (dependency-ordered)

1. **XS data/loot honesty**: add `zc:resin_clump` item; loot arm
   1–3 clumps (silk self-drop waits on enchantment context, note
   it); fix resin block hardness 0.0; pin tests (10.0/10.0, no
   gate, no emission). Recipe 2 pale oak log + 1 resin block,
   `needs_table` (shaped-column exactness waits on crafting
   grid; plain log only — never wire the pale-family predicate
   into the recipe).
2. **State family**: +17 states (axis × uprooted/dormant/awake ×
   natural), +4 tiles, axis placement via existing log
   clicked-face path, tile selection by axis+state. Descriptor
   predicate `is_pale_oak_family(id) -> Option<axis>` over the
   four forms in `WOOD_SPECIES` pale row — shared with resin
   placement and activation, explicitly not the recipe.
3. **Time input + state machine**: behaviour needs day-time (or
   a `creaking_active` bool computed by the caller, mirroring
   the environment attribute) — do not derive from
   `sky_darkening`. Sandwich check on neighbour change +
   scheduled recheck; dormant/awake/uprooted transitions with
   the linked-creaking uproot exemption.
4. **Creaking entity + link store**: new `EntityKind::Creaking`
   (freeze-when-watched AI is its own design), heart→entity link
   persisted in a block-entity-lite store (position-keyed,
   save v2) — the first block that *requires* BE-lite plus
   behaviour↔entity visibility; spawn search 33×17×33, despawn
   rules (dawn/named/>34/stuck), damage immunity + hit event
   routed back to the heart.
5. **Resin clump block**: 128-state multi-face (multi-box model
   wave), placement walk (connected pale family, taxicab ≤2,
   closest first, 2–3 faces, 100-tick cooldown in BE-lite).
6. **Comparator analog output** (shared channel with bulb/
   detector), particle trail, dedicated sound group, pale
   garden generation (10% covered trunk, natural=true), XP/
   Fortune/Silk payout.

## 5. Owner questions

- `--` criteria: recommended held until activation + linked
  creaking + resin loop land; the cube row alone is fake parity
  (a heart that never wakes). Creative-only inert row meanwhile
  is the current landed state — keep or hold placement until
  step 3?
- BE-lite timing: this block, dispenser, and furnace all want
  the same store; creaking heart additionally needs
  behaviour↔entity visibility, which no container does. Land
  BE-lite with containers first, or let the heart force both?
- Recipe shape: accept ingredient-count approximation now
  (2 logs + resin block, any arrangement) or hold for shaped
  crafting grid?
- Uncertainties flagged `[verify]`, not invented: map colour,
  instrument, thunderstorm waking, spawn cadence/spot rules,
  stuck-overlap ticks, natural preservation through silk,
  resin-clump per-face drop count, explosion loot.
