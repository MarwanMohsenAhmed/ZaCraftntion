# Lightning Rod — deep analysis

Scope note: `minecraft:lightning_rod` is the unoxidized, unwaxed
member of the 8-block lightning-rod family (4 oxidation stages ×
waxed/unwaxed) since Java 1.21.9 (25w31a) made rods oxidize like
every other copper block. BLOCK-LIST carries all eight as separate
entries, none marked studied. This file pins the shared rod spec
plus what is specific to the copper member. Headline up front: the
rod's identity is a **weather system** (thunderstorm strike
diversion), and ZaCraftntion has no weather, no lightning, and no
fire — a landed row today would be a decorative copper stick that
does the one thing the block exists to prevent nothing of. Hold or
label creative-only interim; do not fake parity.

## 1. Minecraft spec (Java, dump-verified 26.1 + 1.21.11)

- Static row (26.1 block id 1097, states 27543–27566, default
  27562; 1.21.11 id 1095, states 27341–27364 — identical values):
  hardness **3.0**, blast **6.0**, transparent, emission **0**,
  filterLight **0**, stack 64, self-drop (item 734 in 26.1).
  Material `incorrect_for_wooden_tool`: harvest gate is **stone-tier
  pickaxe or better** (five pickaxes in `harvestTools` — stone,
  copper, iron, diamond, netherite; wooden and golden drop
  nothing). This is the copper-cube gate class, unlike copper
  bars/chain (any pickaxe). Map colour per stage presumably
  15/44/56/55 like the copper cubes `[verify]`; dedicated copper
  sound group (no `SoundGroup::Copper` here); note-block
  instrument `[verify]`.
- States: `facing` (6: north/east/south/west/up/down) × `powered`
  (bool) × `waterlogged` (bool) = **24 states**, default
  `facing=up, powered=false, waterlogged=false`. Family total:
  8 blocks × 24 = **192 states**, 8 items, **4 tiles** (one per
  stage; waxed shares the stage tile — wax is invisible).
- Placement: **clicked face decides facing, pointing away from the
  clicked block** — click a top face → `facing=up` (the classic
  roof rod), click a wall → horizontal rod sticking out of the
  wall, click a ceiling → `facing=down`. This is the
  attachment-orientation pattern (torch/button class), **not** the
  piston look-facing arm (known inverted in our tree — do not
  copy) and not the log axis arm. No support requirement: the rod
  floats if its attachment block is removed; support loss never
  breaks it. Pin the float negative.
- Waterlogging is a real Java state: placing into a water source
  or bucketing water onto it sets `waterlogged=true`; the cell
  holds water (flows out, swimmable, bucket-retrievable).
- Shape/collision: a thin rod along the facing axis — a base
  collar plus a narrow shaft ending in a point, roughly 4/16
  cross-section at the base tapering to 2/16 `[verify exact
  boxes]`. Collision is real but slight: a horizontal rod at head
  height blocks passage only partially; players can jump onto a
  vertical rod and stand on its tip. Outline = collision.
- Model: multi-box (base + shaft + tip) rotated to the facing,
  one tile per oxidation stage. Faithful tiles verified
  single-frame in f32 (32×32) and f64 (64×64) clones:
  `lightning_rod.png`, `exposed_`, `weathered_`, `oxidized_`
  variants; waxed reuses stage art. Not bundled in either pack.
- **Strike diversion (the identity):** during a thunderstorm, a
  rod with **nothing but air above it in its column** (Java: any
  non-air block above disqualifies it, even a torch or string)
  redirects natural lightning strikes whose target falls within
  a **sphere of radius 128 blocks** centred on the rod (vertical
  distance included). If several rods qualify, the closest to
  the original strike point wins. The rod emits spark particles
  during thunderstorms as the "armed" indicator. A Channeling
  trident strike during a thunderstorm also targets the rod.
- **On being struck:** `powered=true` for exactly **8 game ticks**
  (0.4 s), emitting redstone **15** to adjacent components and
  **strongly powering the block it is attached to** (the block
  opposite its facing) at 15 — the attachment-keyed strong-power
  profile shared with lever/button/pressure-plate/tripwire-hook,
  all currently wrong or absent here. The diverted bolt still
  damages mobs in a 6×12×6 volume centred 4 blocks above the
  rod's base (2 below, 9 above) and still tries to ignite fires
  in the 3×3×3 around the air block above the rod — a rod is
  protection, not immunity; flammables within ~2 blocks can
  still catch. Pin both negatives.
- **Oxidation:** unwaxed rods age through the four stages under
  the shared neighbour-aware random-tick engine (64/1125 gate,
  Manhattan-4 scan — pinned in `copper_block.md`). **Facing,
  powered and waterlogged survive every transition.** Waxed rods
  are frozen and scan-invisible. Axe scrape removes wax first,
  then one stage per use; honeycomb waxes in place. **A lightning
  strike on an unwaxed rod also removes one oxidation stage** —
  the only non-axe deoxidizer, and the reason a struck oxidized
  rod visibly cleans itself. Only the unoxidized unwaxed stage
  is craftable.
- Recipes (dump `recipes.json` verified 26.1 + 1.21.11):
  - Lightning rod: 3 copper ingots, vertical shaped column → 1
    (needs crafting table, 3 tall).
  - Waxed variants: matching unwaxed rod + honeycomb, shapeless
    → 1.
- Pistons push/pull it in any orientation (normal push reaction;
  `powered` state is carried, not reset `[verify]`). It does not
  conduct redstone as a solid (transparent, non-full) and emits
  nothing except during the 8-tick strike pulse. Comparator
  reads nothing from it.
- Generation: rods generate on some village rooftops `[verify
  which structures]`; otherwise player-crafted. No loot-table
  source of consequence.

## 2. Current ZaCraftntion behaviour

- **Absent entirely.** No states, item, tile, recipe or behaviour:
  `grep lightning crates/` hits only unrelated identifiers. The
  eight BLOCK-LIST entries are unmarked.
- **No weather system at all** — no rain, no thunderstorm state,
  no lightning entity/event, no sky-exposure strike targeting,
  no fire block for strikes to ignite. The diversion identity
  has no producer and no consumer. This is the largest gap and
  it is not rod-shaped: it is a weather wave (thunderstorm
  scheduling, strike selection, bolt entity/render, fire
  ignition, mob lightning conversions) for which the rod is one
  customer.
- **No oxidation engine** — deferred per Marwan's 2026-12-26
  «لا كمل بعدين» (registration first, systems later). Copper
  stages exist as static rows (states 845–860, waxed 908–923);
  nothing ages, waxes or scrapes. The rod must join the shared
  copper descriptor when that lands, not grow a rod-only arm.
- **Name trap, inverted:** the props arm
  `_ if key.contains("copper")` (`builtin.rs:4121`) that paints
  stone-tier gate / map 15 / Metal sound on every copper key
  does **not** match `zc:lightning_rod` — the key contains no
  "copper". A naively added row falls to defaults (blast 0,
  wrong sound, no harvest gate, wrong map) instead of inheriting
  the copper row it actually wants. The exposed/weathered/
  oxidized/waxed keys also miss the substring. Needs an explicit
  family arm (or the copper descriptor member set) plus a guard
  test — the mirror image of the copper_torch/copper_chain trap.
- **No attachment placement:** `try_place` places the hotbar
  state verbatim; clicked-face form selection exists only for
  logs (axis) and pistons (look facing, inverted). Rod facing =
  clicked-face normal is a third small arm, shared with
  wall torch/button/tripwire hook.
- **No pulse channel:** `source_powers_direction`
  (`zc-behavior/src/redstone.rs:27`) knows lever (all directions,
  the known defect), redstone block, and lit torch. A struck rod
  needs powered-state emission with strong-only-into-attachment
  plus an 8-tick self-schedule to clear `powered` — the same
  explicit-delay self-schedule the button analysis requires
  (20/30 ticks there, 8 here), which neighbour changes must
  never reschedule.
- **Feedstock absent:** no `zc:copper_ingot` item, no honeycomb
  item, no smelting — raw copper dead-ends. Recipe unlandable;
  creative-only until the copper item chain lands (shared with
  copper bars/chain/lantern/bulb).
- **Geometry fake class:** single-box `NonFull` extents live in
  two duplicated tables (`zc-meshing` mesher.rs, `zc-physics`
  shapes.rs) with a centred 8/16-cube fallback. A rod landed
  today renders/collides/targets as a floating half-cube in all
  six facings — the lever/candle fake Marwan already rejected.
  Needs the multi-box model seam (base+shaft+tip, cropped UVs,
  facing rotation) shared with torch/lever/lantern/chain.
- Waterlogging: flag precedent only (leaves/roots hand-paired
  keys), no fluid-in-cell semantics. Allocate all 24 states per
  variant now (append-only) or 12 dry — shared owner decision;
  full 24 recommended, consistent with bars/chain analyses.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Existence | 8 blocks, 192 states | absent | — |
| Strike diversion | 128-radius sphere, sky-clear column | no weather/lightning | identity |
| Strike pulse | powered 15, 8 ticks, strong into attachment | no pulse channel, lever-profile defect | identity |
| Oxidation/wax/scrape | 4 stages, strike deoxidizes | static copper rows only | deferred (owner) |
| Placement | clicked-face facing, floats | verbatim hotbar state | medium |
| Props row | 3.0/6.0, stone-tier gate | defaults (name misses copper arm) | trap |
| Recipe | 3 copper ingots column | no copper ingot item | medium |
| Model/collision | thin multi-box rod, 6 rotations | 8/16 centred fallback cube | fake class |
| Particles | thunderstorm spark indicator | no particle system | low |
| Fire/mob strike effects | ignition 3×3×3, mob damage volume | no fire, no bolt | weather wave |

## 4. Plan (dependency-ordered)

1. **Copper descriptor first** (shared): explicit member set
   replacing the `contains("copper")` substring arm, carrying
   stage/waxed/props per family — rod joins as a member, which
   fixes the name trap by construction. Guard test: every
   family key resolves its pinned props row.
2. **Static rows:** 8 blocks × 24 states, 8 items, 4 Faithful
   tiles (crop nothing — single-frame verified), explicit props
   arm (3.0/6.0, stone-tier gate, stage map colours, copper
   sound when the group exists). Label creative-only until
   feedstock lands; do not claim diversion.
3. **Attachment placement arm:** clicked-face normal → facing,
   shared with wall-torch/button/hook wave; float negative pin.
4. **Multi-box geometry:** base+shaft+tip extents in one shared
   table (kill the meshing/physics duplication for this family),
   facing rotation, cropped UVs.
5. **Pulse:** powered-state emission (weak adjacent, strong
   into attachment) + 8-tick self-schedule; pin test that
   neighbour changes never extend the pulse.
6. **Weather wave** (the identity): thunderstorm state, strike
   targeting with 128-sphere rod diversion + sky-clear column
   check + closest-rod tiebreak, bolt damage volume, fire
   ignition, spark particles, strike deoxidation. Rod is a
   customer, not the owner, of this wave.
7. **Oxidation engine** (owner-deferred): ageing/wax/scrape
   preserving facing/powered/waterlogged; recipe once copper
   ingot + honeycomb items exist.

`--` held until diversion + pulse + placement + model work
end-to-end in a thunderstorm; static rows alone earn nothing.

## 5. Owner questions

- Land static rows now (registration-first, creative-only,
  visibly inert) or hold the whole family for the weather wave?
  Recommendation: rows with the copper-descriptor wave, since
  the descriptor needs the member anyway — but never present
  the rod as functional before weather exists.
- Weather wave queue position: it also gates fire spread,
  snow/rain filling (cauldron), snow accumulation, and mob
  lightning conversions. Rod alone does not justify it; the
  bundle might.
- Waterlogged allocation 24 vs 12 states per variant (192 vs 96
  family states), append-only — same decision as bars/chain.
- Spark-particle indicator: defer with the particle system, or
  is a visible "armed" cue part of `--` for this block?
