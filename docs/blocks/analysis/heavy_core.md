# Heavy Core — deep analysis

Block: `minecraft:heavy_core`. ZaCraftntion: **absent entirely** —
no state, item, tile, recipe, or behaviour arm names it
(`grep heavy_core crates/` is empty; only
`docs/blocks/BLOCK-LIST.md` lists it, unmarked). Allocation
needed, counts only, no ids claimed: **2 states / 1 item /
1 tile**. Faithful tile verified present in both local clones
(`heavy_core.png`, f32 32×32 RGBA, f64 64×64, single frame —
not an animated strip, no cropping needed).

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **Identity**: a rare trophy/ingredient block, not a building
  cube. Its only uses are being placed as a small dense block
  and crafting the **mace** (heavy core above a breeze rod).
  It is not craftable, smeltable, or traded.
- **2 states**: `waterlogged` (bool), default `false`.
  Dump: 26.1 block 1159, states 29701–29702 (default 29702);
  1.21.11 block 1157, states 29499–29500. Identical rows in
  both versions. No orientation/facing state in current Java —
  the early-snapshot `orientation` property was removed before
  1.21 release; do not clone it.
- **Static row**: hardness **10.0**, blast resistance
  **1200.0** (obsidian-class; TNT/creeper-proof in practice),
  stack 64, emission 0, `filterLight` **0**, transparent,
  non-flammable, does not catch fire from lava, drops itself,
  epic rarity (item-form name colour).
- **Shape**: **not a full cube**. It is a small centred block
  (player-head-sized class) with a matching inset collision/
  outline shape, which is why it is transparent, lets light
  through (`filterLight` 0), does not suffocate, does not
  conduct redstone, and is waterloggable. Exact model/collision
  extents are `[verify]` against the Mojang block model /
  `HeavyCoreBlock` shape before landing — do not guess a
  fraction; the interim stretched-inset-box treatment used for
  torch/lantern/lever would need the real extents in both the
  meshing and physics extents tables, in lockstep.
- **Harvest**: pickaxe is the effective tool
  (`mineable/pickaxe`), but there is **no harvest gate** — it
  "always drops itself when mined", by hand or any tool. This
  is the clone trap in both directions: it is neither
  obsidian (diamond-tier gate, push Block) nor a gated ore.
  Breaking times (JE): hand 15 s, wooden pickaxe 7.5 s, stone
  3.75 s, copper 3 s, iron 2.5 s, diamond 1.9 s, netherite
  1.7 s, golden 1.25 s. (Hardness 10 with the no-gate 1.5×
  divisor family — pin ticks from our mining formula, do not
  hardcode seconds.)
- **Waterlogging**: placeable into water / water bucket on it
  sets `waterlogged=true`; the cell then contains a water
  source for flow, swimming, and bucket pickup, and breaking
  it leaves the water. Lava flow does not destroy it (it
  stops lava like a solid obstacle for flow purposes, despite
  the small shape) `[verify]` exact fluid-interaction edges
  when waterlogging lands.
- **Piston**: Java — normal push reaction: pushed **and**
  sticky-pulled, sticks to slime/honey. The Bedrock behaviour
  (push-only, no slime/honey stick, like glazed terracotta)
  is explicitly not to clone. Blast 1200 does not imply
  `PushReaction::Block` — crying obsidian needed that flag
  set explicitly; heavy core must not get it.
- **Map colour**: **6 METAL** (Java). Bedrock's 9 CLAY is not
  to clone.
- **Note-block instrument**: **snare drum** (shared with
  concrete powder class `[verify]` per-block when the
  `instrument` field lands).
- **Sound**: dedicated `heavy_core` sound type
  (break/place pitch 0.8, hit volume 0.25 pitch 0.5, step
  volume 0.15, fall volume 0.5 pitch 0.75). No generic Metal
  clone is exact.
- **Source (only)**: ominous vaults in trial chambers —
  **7.5%** chance of exactly 1 per ominous vault unlocking,
  requiring an ominous trial key from an ominous trial.
  Normal vaults never contain it. Not renewable by any other
  route; no terrain generation, no chest loot elsewhere.
- **Recipe consuming it**: mace = heavy core directly above
  breeze rod in one column (2×2 inventory grid legal) → 1
  mace. Breeze rods drop 1–2 from breeze mobs (trial
  chambers). No recipe produces a heavy core; no reverse.
- **Negatives pinned**: not a beacon base, not fuel, not
  compostable `[verify]`, no XP on mine, Fortune/Silk Touch
  irrelevant (self-drop always), not spawnable-on top
  (non-full shape) `[verify]`, does not conduct redstone,
  dust cannot be supported by its top face `[verify]`
  (sturdy-face rules), explosion-immune in practice but the
  item form in lava/fire behaves as a normal item `[verify]`
  (it is not netherite-class fire-immune).

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:heavy_core` in
  `crates/zc-registry/src/builtin.rs`, `crates/zc-items`,
  `crates/zc-meshing` tiles, behaviour, or recipes. No breeze
  rod, mace, ominous vault, trial chamber, breeze mob, or
  trial key exists either — the whole acquisition/consumption
  chain is missing, so a landed row today is creative-only.
- **Nearest relatives**: obsidian (state 35, blast 1200,
  push Block, diamond gate) and crying obsidian / ancient
  debris / netherite block (blast-1200 family landed wave
  39) — all full opaque cubes with harvest gates, i.e. the
  wrong template in shape, gate, and push reaction. The
  inset-box class (torch/lantern/lever via
  `non_full_extents` in `crates/zc-meshing/src/mesher.rs`,
  duplicated in physics) is the right shape home but
  stretches the tile over the box face.
- **Waterlogging**: only leaves (28-state families) and
  mangrove roots carry a waterlogged bit today; there is no
  general waterlogging convention for placement into water,
  bucket interaction, or fluid emission from a waterlogged
  cell. Allocating heavy core dry-only now vs 2 states is
  the append-only one-way choice shared with
  slab/stairs/door/ladder/rail/sign/pane/fence families —
  record, don't decide per-block.
- **No `instrument` field** on `BlockProps`, no rarity field
  on items, no dedicated sound group slot for `heavy_core`
  (generic `Metal` would be the interim clone), no
  sturdy-face/support predicate to pin dust-on-top or spawn
  rules against.
- **Structures/loot**: no structure generation at all
  (`zc-structures` unbuilt), no vault/trial-spawner system,
  no per-player loot-claim state — the 7.5% source has
  nowhere to land.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 2 (`waterlogged`) | 0 | absent |
| Item/tile | stack 64, epic, Faithful tile | none | absent |
| Hardness/blast | 10.0 / 1200.0 | — | row data trivial |
| Harvest | pickaxe-fastest, **no gate**, always self-drop | — | gate-clone trap |
| Shape | small centred inset, transparent, `filterLight` 0 | full-cube templates only / stretched inset boxes | extents `[verify]` + both tables |
| Waterlogging | full (flow/swim/bucket/break-leaves-water) | leaves/roots only, no convention | shared system |
| Piston | Java normal push+pull, slime/honey stick | push reactions exist; slime/honey absent | don't set Block |
| Map/instrument/sound | 6 METAL / snare / dedicated type | no instrument field; generic sound | shared fields |
| Source | ominous vault 7.5% only | no structures/vaults | survival-unobtainable |
| Consumer | mace recipe (breeze rod) | no breeze rod/mace/weapon system | identity dead-end |
| Rarity | epic item name | no rarity field | cosmetic, shared |

## 4. Plan (dependency-ordered)

1. **XS row** (creative-only, labelled): 2 states if the
   waterlogging convention is decided, else 1 dry state with
   the deviation recorded; `NonFull` shape with
   model-verified extents added to meshing + physics tables
   together; hardness 10 / blast 1200 / map 6 / pickaxe
   tool tag with **no** `requires_correct_tool`; self-drop;
   stack-64 item; Faithful tile both packs; pin tests for
   no-gate drop, blast class, piston push+pull, and
   non-conduction. Owner call: land creative-only now (the
   purpur/quartz precedent) or hold for the mace chain.
2. **Waterlogging convention** (shared wave): placement into
   water, bucket fill/empty, fluid source emission, break
   leaves water — heavy core as a small proving case
   alongside slab/stairs.
3. **Mace chain**: breeze rod item + mace item/recipe
   (inventory-legal column) — but a mace without smash-attack
   mechanics (fall-distance damage, fall-damage reset, wind
   burst/density/breach enchantments) is a labelled partial;
   weapon system is its own wave.
4. **Trial chambers**: structure generation, trial spawners,
   ominous trials/keys, vault loot with per-player claim
   state and the exact 7.5% heavy-core roll; breeze mob for
   rods. This is the survival source and the long pole.
5. **Shared fields**: `instrument` (snare), dedicated sound
   group, item rarity (epic), sturdy-face predicate pins.

## 5. Owner questions

- Land the creative-only row now, or hold heavy core until
  at least the mace recipe can resolve?
- Waterlogged allocation: 2 states now (append-only bet on
  the convention) or dry-only interim?
- `--` criteria: recommended held until shape extents are
  model-verified + waterlogging works + a survival source
  (ominous vault) exists; the mace consumer is arguably
  item-system scope, not this block's `--` gate.
