# Campfire — deep analysis

Block: `minecraft:campfire`. ZaCraftntion: **absent entirely** — no
state, item, tile, recipe, or behaviour arm names it
(`grep -rin campfire crates/` finds only a `#logs` doc comment in
`crates/zc-registry/src/builtin.rs:782`; `docs/blocks/BLOCK-LIST.md`
line 878 lists it unmarked, with `soul_campfire` at 879).
Allocation needed, counts only, no ids claimed: **32 states / 1 item /
2 tiles** for campfire, the same again for the soul sibling, plus a
block entity. Faithful tiles verified present in both local clones:
`campfire_log.png`, `campfire_log_lit.png` (animated strip, crop
first frame), `campfire_fire.png` (animated strip); soul set
likewise (`soul_campfire_fire.png`, `soul_campfire_log_lit.png`;
unlit soul logs reuse `campfire_log.png`).

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **32 states**: `facing` (north/south/west/east) × `lit` ×
  `signal_fire` × `waterlogged`. Dump: 26.1 block 859, states
  20877–20908; 1.21.11 block 857, states 20675–20706. Identical rows
  in both versions. Placed campfires default **lit** (unless placed
  in water, which waterlogs and extinguishes).
- **Static row**: hardness 2.0, blast resistance 2.0, stack 64,
  `filterLight` 0, transparent. Emission is state-driven: **15 lit,
  0 unlit** (dump `emitLight 15` is the lit maximum). Soul campfire:
  **10 lit, 0 unlit**, otherwise identical row (26.1 block 860).
- **Tool**: axe-fastest (`mineable/axe`), **no harvest gate** — but
  the drop is the trap: mining pays **2 charcoal**, not the block
  (dump `drops: [898]` = charcoal; soul campfire drops soul soil).
  Only **Silk Touch** pays the campfire item itself. Cloning the
  usual self-drop cube row would be wrong.
- **Shape**: a low log pile, not a full cube — collision/outline
  roughly the bottom half of the cell `[verify]` exact extents
  against the Mojang model; the fire is a separate animated plane
  pair above the logs. This is the multi-box/custom-model class
  (logs + fire planes, cropped UVs, rotation by `facing`) the owner
  already flagged for candle/lever; a stretched-tile inset box
  would fake it.
- **Cooking identity**: right-clicking a lit campfire with a
  cookable raw food places it on one of **4 slots** (one per side,
  rendered on the logs); each item cooks independently in
  **600 ticks (30 s)** — slower than a furnace's 200 — then pops
  off as a dropped item with a small XP payout `[verify]` per-item
  XP values. Cookables: raw beef/porkchop/chicken/mutton/rabbit/
  cod/salmon, potato, kelp. No fuel is consumed; the fire never
  burns out on its own. Unlit campfires accept nothing; items
  already cooking when it is extinguished stay put and resume on
  relight `[verify]`. Breaking the campfire spills stored items.
  The 4-slot contents + per-slot timers are **block-entity data**,
  not state properties.
- **Extinguish / ignite**: using a **shovel** on a lit campfire
  extinguishes it (no durability cost `[verify]`); waterlogging
  extinguishes; rain does not. Relight with flint and steel or a
  fire charge (also dispenser-fired), or by fire/lava contact
  `[verify]` exact ignition sources. Extinguishing is the only way
  to get the unlit state in Survival besides water placement.
- **Signal fire**: a hay bale directly below sets `signal_fire`,
  making the smoke column rise much higher (~24 blocks vs ~10
  `[verify]`) — a pure particle-visibility state, recomputed from
  the block below. Smoke calms bees (no sting while smoked).
- **Damage**: entities standing in a lit campfire take fire damage
  (1 HP per damage tick interval `[verify]` rate; negated by Fire
  Resistance, and sneaking does not help). It does not set entities
  on fire. Soul campfire damage is higher `[verify]`.
- **Recipe**: 3 sticks + coal-or-charcoal + 3 logs (any `#logs`),
  shaped. Soul campfire swaps the coal for soul sand or soul soil.
  Negatives pinned: no fuel burn-down, no redstone output, no
  comparator readout, piston push reaction normal `[verify]`,
  not a beacon base, waterlogged form holds water like other
  waterloggable blocks.

## 2. Current ZaCraftntion behaviour

- Nothing exists: no states/item/tiles, so no placement, light,
  cooking, or smoke. The only campfire mention in the tree is the
  `#logs` membership comment anticipating the recipe.
- Ingredients partially exist: `zc:stick`, `zc:coal`, the full log
  family, hay block (state 686), soul sand/soil — but **charcoal
  does not exist** as an item, so even the mining drop and the
  charcoal recipe variant cannot resolve today. No raw/cooked food
  items exist either (no hunger/food system; bread is inert).
- No use-on-block seam: `try_place` in
  `crates/zc-sim/src/interaction.rs` hard-codes only the lever
  toggle; placing food, shovel-extinguish, and flint-ignite are all
  inexpressible, and there is no sneak-bypass. Flint and steel and
  fire charge items do not exist; shovels exist as tools but have
  no use behaviour.
- No block-entity store or save section (shared with
  chest/dispenser/furnace/jukebox): the 4 cooking slots have
  nowhere to live, and per-tick active-BE ticking (600-tick timers)
  does not exist.
- No particle system: smoke column, signal-fire height, crackle
  particles, and bee calming (no bees) are all absent. No fire
  engine either, so ignition-by-fire and entity fire damage have
  no host; entity damage exists only as mob melee/lava/suffocation
  paths.
- Waterlogging convention is still undecided project-wide (leaves/
  roots only today), so the `waterlogged` half of the 32 states is
  the shared append-only bet, not a campfire-local choice.
- Emission-by-state has precedent (redstone lamp lit/unlit pair,
  copper bulb analysis), so lit 15 / unlit 0 is representable once
  states exist; `facing` placement toward/away from placer needs
  the same placement-context work as carved pumpkin/loom.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 32 (facing×lit×signal×waterlogged) | none | allocation + waterlogging decision |
| Emission | 15 lit / 0 unlit (soul 10/0) | n/a | state-driven, precedent exists |
| Drop | 2 charcoal; Silk Touch → block | n/a | charcoal item absent; no Silk |
| Cooking | 4 slots, 600 ticks, XP, pop-off | absent | BE store + active tick + food items + XP |
| Extinguish/ignite | shovel / water; flint & steel | absent | use-on-block seam + items |
| Signal fire | hay below → tall smoke | absent | particle system |
| Damage | lit fire damage standing in it | absent | entity-medium/damage hook |
| Model | log pile + fire planes, rotated | n/a | multi-box geometry wave |
| Recipe | sticks+coal/charcoal+logs | unresolvable | charcoal + shaped/any-of recipe |

## 4. Dependency-ordered plan

1. **XS data**: charcoal item; campfire + soul campfire rows
   (32 states each, or 16 dry states if waterlogging is deferred by
   owner decision), axe tool, 2.0/2.0, lit emission 15/10, drop =
   2 charcoal / soul soil, tiles cropped from animated strips,
   recipe with coal (charcoal variant once the item lands).
2. **Use-on-block seam** (shared proving case with composter/door):
   held-item dispatch + sneak-bypass; shovel-extinguish and
   flint-and-steel ignite as the first two verbs, food placement
   third.
3. **Block-entity store + save v2** (shared): 4 slots ×
   (item, ticks remaining), spill on break, resume-after-relight.
4. **Cooking table**: campfire recipe set separate from furnace
   smelting (same outputs, 600-tick time, XP values), pop-off drop
   with XP once the XP core exists; raw/cooked food items land with
   the hunger system, not before.
5. **Multi-box model**: log pile + fire planes with cropped UVs,
   facing rotation, lit/unlit log tiles; interim inset box only as
   a labelled deviation.
6. **Particles + signal fire**: smoke column, hay-bale-below
   recompute on neighbour change, bee calming when bees exist.
7. **Damage hook**: standing-in-lit-campfire damage via the shared
   entity-medium query (soul sand/cobweb/powder snow class).

## 5. Owner questions

- Land the inert lit cube row now (creative light source, charcoal
  drop) or hold until cooking works, per the jukebox/vault
  precedent of not faking identity blocks?
- Waterlogged states: allocate all 32 now, or 16 dry and append
  later (append-only cost either way)?
- `--` criteria: recommended only after cook/extinguish/ignite +
  signal smoke + damage work end-to-end; recipe and charcoal drop
  are prerequisites, not the finish line.
