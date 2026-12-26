# Golden Dandelion — deep analysis

Block: `minecraft:golden_dandelion` (Java 26.1 "Tiny Takeover",
added 26.1 snap5). ZaCraftntion: **already registered** in the
wave-22 flower family — 1 state / 1 item / 1 tile allocated,
crafting recipe landed; the defining baby-mob age-lock
interaction and every other consumer are absent. Allocation
needed, counts only: **0 new states / 0 new items / 0 new
tiles** for the block itself (`potted_golden_dandelion` is a
separate BLOCK-LIST entry, not counted here). Faithful tile
verified present in both local clones
(`golden_dandelion.png`, f32 32×32, f64 64×64, palette PNG,
**no `.png.mcmeta` in either pack** — single frame, not an
animated strip, no cropping needed; contrast plain
`dandelion.png`, which does carry an mcmeta).

## 1. Minecraft spec (newer Java, Wiki semantics)

- **Identity**: a craftable small flower whose headline use is
  item-side, not block-side: feed it to a baby mob to pause
  aging, feed a second to resume. Placed, it is an ordinary
  one-block flower decoration. Renewable.
- **1 state**: no block properties (no facing, age, or
  `waterlogged`); tags `#flowers` + `#small_flowers` (block
  and item). Cross model, transparent, no collision,
  emission 0, stack 64.
- **Static row**: hardness **0**, blast resistance **0**,
  any tool / by hand, breaks effectively instantly
  (0.05 s default breaking time), flammable JE 60
  (burn odds `[verify]` against dump — do not clone
  Bedrock's 30), does not catch fire from lava.
- **Drops**: itself, always, with any item or by hand.
  Shears and Silk Touch are irrelevant — there is no
  shears-only or silk-only drop branch to clone, and
  Fortune changes nothing. Also drops itself when washed
  away by water, broken by a piston extending/pushing into
  its cell, or popped by support loss; broken by lava it
  drops nothing. Explosion drop decay `[verify]`.
- **Support** (plantable on): grass block, dirt, coarse
  dirt, rooted dirt, farmland, podzol, mycelium, moss block,
  pale moss block, mud, muddy mangrove roots — the standard
  small-flower dirt-tag set, farmland included. Not
  `#replaceable` (placing a block into its cell does not
  silently overwrite it; grass/short-grass behaviour is the
  wrong clone).
- **Map colour**: **7 PLANT** — not a gold/yellow dye colour;
  the name is the clone trap. **Note-block instrument**:
  default (harp). **Sound**: generic `grass` sound type
  (break/place pitch 0.8, hit 0.25/0.5, step 0.15, fall
  0.5/0.75); the dedicated sounds are item-side
  (`item.golden_dandelion.use` / `.unuse`, vol/pitch 1.0).
- **Obtained**: (a) **crafting** — shaped 3×3, 1 dandelion
  in the centre surrounded by **8 gold nuggets** → 1
  (crafting table required; recipe-book unlock on first
  breeding `[verify]`); (b) **wandering trader** ordinary
  trade, 6% offer chance, 2 emeralds → 1, 12 in stock.
  **No natural generation** anywhere — no biome feature,
  no chest loot; bone meal does not spread/duplicate it
  (explicitly excluded even where Bedrock flower-spreading
  exists). Survival source is therefore exactly as deep as
  dandelion + gold supply, no deeper.
- **Baby-mob age-lock (the identity mechanic)**: use on a
  baby mob that normally ages → consumed, sets Java NBT
  `AgeLocked=1`, resets and locks remaining aging time
  (24000 ticks / 20 min most mobs, 48000 / 40 min
  snifflets), prevents despawning, green particles drift
  **downward**, `use` sound. Use a second on the same mob
  → `AgeLocked=0`, aging resumes from the reset value,
  particles drift **upward**, `unuse` sound. **2-second
  per-mob use cooldown** (anti-double-click). Exclusions
  via entity tag `#cannot_be_age_locked`: baby villagers
  and monsters generally — but the membership moved across
  snapshots (tadpoles allowed from snap6, baby hoglins
  allowed from snap7 despite being monsters, tamed baby
  skeleton/zombie horses excluded from snap6; small sulfur
  cubes only from 26.2), so the exact final tag contents
  are `[verify]` against the target-version dump, never
  hand-listed from memory. Baby zombies/piglins never age
  anyway. Age-locked babies still cannot breed, and e.g. a
  locked baby turtle never drops its scute — consequences
  fall out of the aging system, not this item.
- **Clone traps vs plain dandelion** (same shape/row,
  different consumers — copying the dandelion consumer set
  wholesale is wrong in both directions):
  - **Cannot be composted** (dandelion: 65%). Must stay out
    of any composter table when that system lands.
  - **Bees neither attracted nor pollinate it** (dandelion:
    bee flower, leads/breeds bees) — yet it **does** count
    as the flower for the 5% bee-nest roll when an
    oak/birch/cherry sapling grows within 2 blocks
    (2–3 bees). Both halves must be pinned; either alone
    is a parity lie.
  - **Yellow dye**: 1 golden dandelion → 1 yellow dye,
    same as dandelion (added during 26.1 development;
    `[verify]` shapeless/inventory-legal in dump).
  - **Suspicious stew**: usable as the flower ingredient,
    Saturation 0.35 s JE (identical effect to dandelion
    stew); also feedable to a non-baby brown mooshroom
    then milked with a bowl — but a **baby** brown
    mooshroom age-locks instead of taking the stew effect
    (snap8). Exact stew ingredient set `[verify]` (sources
    differ on mushroom count; do not invent).
  - **Piglin-loved**: dropped item is run to and inspected
    by piglins (6 s JE) like other gold items; counts for
    "Oooh, Shiny!". Dandelion does not.
  - **Flower pot**: placeable in a pot as the separate
    `potted_golden_dandelion` block (own BLOCK-LIST line).
  - No rabbit lure/breeding role is documented `[verify]`
    before assuming the dandelion rabbit behaviour clones.

## 2. Current ZaCraftntion behaviour

- **Registry**: state 627, `sapling_def("zc:golden_dandelion")`
  in `crates/zc-registry/src/builtin.rs` — Cross shape,
  Cutout, opacity 0, no collision, hardness 0, `ToolTag::None`.
  Correct for a small flower.
- **Props arm** (shared small-flower arm, merged with
  dandelion/torchflower/poppy/etc.): blast 0, map_color 7
  PLANT (correct — not gold), Grass sound, ignite 60 /
  burn 100, push `Destroy`, `spawn_surface` false,
  `replaceable` false. Drop unset → schema self-drop.
  This arm is already the right row; golden dandelion
  needs **no** species-specific props divergence.
- **Item + recipe**: `block_item("zc:golden_dandelion", …)`
  in `crates/zc-items`, and the crafting recipe is landed
  (1 dandelion + 8 `zc:gold_nugget`, `needs_table: true`).
  The count-based recipe model cannot express the shaped
  ring/centre arrangement or the breeding unlock — labelled
  simplification shared with all shaped recipes.
- **Meshing/render**: tile 165, name in
  `crates/zc-render/src/resource_pack.rs`, Faithful 32/64
  tiles present (above), cross quads, no tint (correct —
  pre-coloured).
- **Support machinery**: `is_ground_plant(627)` true
  (range 621–642), so placement in `zc-sim` interaction
  gates on `sapling_can_survive_on` below and
  `step_ground_plant` in `zc-behavior` pops it on support
  loss. Gaps shared with the whole flower family: support
  set is only the landed dirt-family subset (rooted dirt /
  farmland / mycelium / moss / pale moss join when those
  blocks/arms land — farmland exists as a block but is not
  in the survive set `[verify]`), and the support-loss pop
  drops **nothing** (only dead bush drops a stick) where
  Minecraft drops the flower itself.
- **Absent consumers/systems** (`grep` over `crates/`):
  no baby/aging model at all (`age_ticks` in `zc-entities`
  is item-drop despawn only; no `AgeLocked`, no baby flag,
  no per-mob use cooldown, no use-on-entity item path for
  this), no wandering trader/trading, no yellow-dye recipe
  from golden dandelion (only from dandelion), no
  suspicious stew / mooshroom / bowl / status effects, no
  composter (so the cannot-compost trap is currently
  vacuous), no bees/pollination/bee-nest sapling roll, no
  piglins, no flower pot / `potted_golden_dandelion`.
  Generation correctly absent — this block must never be
  added to any vegetation feature.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tile | 1 / stack 64 / cross | 627 / block item / tile 165 | landed |
| Hardness/blast/tool | 0 / 0 / any, instant | 0 / 0 / None | landed |
| Drops | self always; shears/silk/Fortune moot; lava none | self-drop default | pop-drop missing (family-wide) |
| Support | dirt-tag set incl. farmland/moss/mycelium | landed subset, placement-gated | subset + pop loot |
| Map/instrument/sound | 7 PLANT / harp / grass + item use sounds | 7 / no instrument field / Grass | shared fields |
| Crafting | shaped ring 8 nuggets + dandelion, table | count recipe, table | shape/unlock unmodelled |
| Trader | wandering trader 6%, 2 emeralds | no traders | system absent |
| Generation | none, ever; no bone-meal spread | none | correct — keep it that way |
| Age-lock | toggle `AgeLocked`, reset timer, no despawn, 2 s cooldown, particles/sounds, tag exclusions | no baby/aging system | **the** identity gap |
| Compost/bees | cannot compost; bees ignore it; bee-nest roll counts it | no composter/bees | traps to pin when systems land |
| Dye/stew/piglin/pot | yellow dye; stew + mooshroom; piglin-loved; potted form | none (dye only from dandelion) | consumer systems absent |

## 4. Plan (dependency-ordered, counts only)

1. **XS fixes on landed row** (0 new states/items/tiles):
   support-loss pop drops the flower (family-wide fix,
   dead-bush arm is the precedent); extend
   `sapling_can_survive_on` as rooted dirt/farmland/
   mycelium/moss arms land; add yellow-dye recipe
   (1 golden dandelion → 1, mirroring dandelion) once its
   shapeless form is dump-verified; pin tests: map 7,
   replaceable false, push Destroy, self-drop by hand.
2. **Baby/aging entity system** (shared wave, the long
   pole): baby flag + aging timer per mob kind (24000 /
   snifflet 48000), `AgeLocked` persisted flag, despawn
   suppression, use-on-entity item interaction with
   consumption, 2 s per-mob cooldown, `#cannot_be_age_locked`
   membership from dump `[verify]`, downward/upward green
   particles + use/unuse sounds. Golden dandelion is the
   proving consumer; breeding/scute consequences ride the
   same timer.
3. **Consumer systems as they land**, each with its trap
   pinned: composter table **excludes** it; bee flower
   data **excludes** it while sapling bee-nest roll
   **includes** it; suspicious stew + brown mooshroom
   (adult stew effect vs baby age-lock precedence);
   piglin-loved item tag; wandering-trader trade table
   (6% / 2 emeralds / 12 stock); flower pot +
   `potted_golden_dandelion` (separate block, own count).
4. **Shared fields**: note-block `instrument` (harp
   default), shaped-recipe arrangement + recipe-book
   unlocks, if/when those models land.

## 5. Owner questions

- `--` criteria: recommended held until the age-lock
  interaction works end-to-end (baby system + tag
  exclusions + cooldown); the placed-flower row alone is
  inert parity and must not be awarded `--` on that basis.
- Target version for `#cannot_be_age_locked` membership:
  26.1 final (no sulfur cube) or 26.2+ (small sulfur cubes
  age-lockable)? `[verify]` either way against dump.
- Land the XS yellow-dye recipe + pop-drop fix with the
  next flower-family touch, or batch with the baby system?
