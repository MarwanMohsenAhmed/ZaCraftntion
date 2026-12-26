# frogspawn — deep analysis and exact-parity plan

Block: `minecraft:frogspawn` → proposed `zc:frogspawn`. Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps (read
directly), Minecraft Wiki `Frogspawn` (obtaining, hatching,
placement, sounds). Conflict order: official > structured dump >
Wiki. No ids are claimed here; allocation is the parent's to
serialise.

## 0. Verdict in one paragraph

Frogspawn is absent entirely — no state, item, tile, or behaviour
(`grep frogspawn crates/` is empty; only the BLOCK-LIST line
exists) — and it is a **timed hatching stage**, not a decoration
plane: **1 state, no properties**, hardness/blast **0/0**,
instant-break with anything, **drops nothing ever** (Silk Touch
included; the item exists in Java but is Creative/`/give`-only,
unobtainable in Survival), stack 64, filterLight **0**, emission
0, map colour **2 SAND**, not flammable, non-solid (empty
collision), thin plane model on the water surface. Its identity is
three behaviours, none of which exist here: (1) it is **laid by a
bred frog** (two frogs fed slimeballs; one travels to the nearest
water/waterlogged block with air above) — no frog, no breeding, no
slimeball item; (2) it **hatches after a delay picked at laying
time, uniformly 3600–12000 ticks (3–10 min)**, spawning **2–5
tadpoles**, explicitly *not* random-tick driven
(`randomTickSpeed` has no effect, MC-249308) — no tadpole entity,
and `BehaviorOutcome` has no mob-spawn channel; (3) it lives in
the cell **above a water source** (placement: only on top of a
water source block with air above) and is destroyed, dropping
nothing, when that support goes — the same place-on-water gesture
and fluid-below support predicate lily pad needs, neither built.
The row is cheap (1 state / 1 item / 1 Faithful tile, verified
single-frame 32×32 f32 / 64×64 f64, not bundled); everything that
makes it frogspawn rather than a grey plane is missing systems.
`--` held until lay → timed hatch → tadpoles works end-to-end in
Survival; an inert row now would fake parity and, worse, would be
placeable in Creative with no hatch — a visible lie. Recommend
holding the row for the frog/tadpole wave, or landing it only as
part of the shared place-on-water seam with lily pad, labelled
creative-only.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical in 26.1 (block 1153, item 1424, state
29591) and 1.21.11 (block 1151, item 1423, state 29389): single
state, **no block properties** (no age/hatch/waterlogged — the
hatch timer is scheduled-tick state, not a blockstate), hardness
**0**, resistance **0**, stack **64**, diggable, transparent,
emitLight **0**, filterLight **0**, boundingBox `empty`,
`drops: []`.

Wiki infobox: renewable yes (via breeding), tool any, blast 0,
hardness 0, not luminous, transparent yes, **flammable no, does
not catch fire from lava**, map colour **2 SAND**, note-block
instrument default (**harp** — record when the `instrument` field
lands). Breaking time 0.05 s with anything (hardness-0 floor).
Dedicated `frogspawn` sound type in Java
(`block.frogspawn.break/place/hit/step/fall`, plus unique
`entity.frog.lay_spawn` and `block.frogspawn.hatch`) — no
equivalent `SoundGroup` variant exists here; `Grass`/`WetGrass`
class is the honest interim, dedicated group deferred with audio.
Mojang samples must not be bundled (standing audio rule).

Clone traps pinned:

- **Drops nothing, Silk included.** `drops: []` is correct here
  (unlike the dump's known-wrong empty drops elsewhere). Cloning
  lily pad / ground-plant self-drop invents a Survival item
  Minecraft deliberately withholds. Interim and final loot are the
  same: `drop = None`, no loot arm.
- **Item exists but is unobtainable in Survival.** Java has the
  item form (Creative inventory, `/give`, pick-block); it is not
  craftable and never drops. The item row must exist for Creative
  parity, but no recipe, loot, or trade may ever produce it.
- **Not flammable** (0/0) despite being organic. Cloning the
  flower arm (60/100) or ground-plant arm makes it burn.
- **Non-solid, empty collision.** Entities fall/swim through the
  cell; it is not standable (the inverse of lily pad's 1.5/16
  standable box — cloning lily pad geometry is wrong on the axis
  that defines each block). Outline is a thin full-footprint
  plane at the cell bottom `[verify Mojang model extents]`.
- **Push reaction Destroy** `[verify]` — Wiki: "cannot be moved
  by a piston"; piston push destroys it with no drop. Pin against
  the plant family at implementation; do not default to Normal
  (pushable) or Block (immovable wall).
- **Not `#replaceable`, not waterloggable.** It occupies the air
  cell above water; it has no waterlogged state and is not placed
  *in* water. Water flowing onto/into its cell destroys it
  (support/wash rule, §1.3), which is not replaceability.
- **No spawn surface**, no conduction (transparent, filterLight
  0), `spawn_surface = false` explicitly.

### 1.2 Obtaining: frog breeding is the only producer

Frogspawn is produced by one frog bred with another: feed each of
two frogs a slimeball; one then travels to the nearest water
block or waterlogged block with air above and lays one frogspawn
block there (`entity.frog.lay_spawn` sound). There is no other
Survival source: no crafting, no generation, no loot, no trade.
Renewable only through that loop.

### 1.3 Placement and support

- Item placement (Creative): **only on top of a water source
  block with air above it** — the place-on-water item gesture
  shared with lily pad (aim at the water, block lands in the cell
  above). Java bug MC-206807 lets Adventure players place it (and
  lily pads) on water; record, do not necessarily reproduce.
- Support: the water source below is the support. Removing it
  (bucket, flow change to non-source, freeze, piston) destroys
  the frogspawn, dropping nothing `[verify exact Java trigger
  set: source→flowing, waterlogged-below loss, falling block
  landing on it — Bedrock history lists all three; Java parity
  to pin at implementation]`.
- It cannot be placed above solid ground or underwater by item;
  command-placed (`/setblock`) frogspawn above non-water is
  destroyed by the same support rule on neighbour update
  `[verify]`.

### 1.4 Hatching

- On laying/placement, a delay is picked uniformly at random
  between **3600 and 12000 ticks** (3–10 minutes) and scheduled.
  It is a scheduled tick, **not** random tick: `randomTickSpeed`
  does not affect it (MC-249308, kept bug — reproduce, since
  farms and timing expectations depend on it).
- When the delay elapses, the block is removed and **2–5
  tadpoles** spawn at its position (`block.frogspawn.hatch`
  sound). Count uniform 2–5 `[verify distribution]`.
- Breaking/support loss before the delay cancels the hatch; no
  partial progress, no crack stages (unlike turtle egg's
  `hatch` 0–2 — frogspawn has no visual ageing at all).
- Tadpoles then grow into frogs (variant by biome temperature);
  that lifecycle is the tadpole/frog mob wave, recorded here only
  as the consumer that makes hatching meaningful.

### 1.5 Rendering

Single cutout plane, one tile (`frogspawn.png`, verified
single-frame in Faithful f32 32×32 and f64 64×64 clones, not
bundled in either pack). No tint, no emissive overlay, no
animation strip. Item sprite is the same tile. Allocation:
**1 state / 1 item / 1 tile**.

## 2. Current state in ZaCraftntion

- **Absent entirely.** No `zc:frogspawn` state, item, tile,
  recipe, or behaviour arm. No frog or tadpole in `EntityKind`
  (pig/zombie/villager/item-drop/falling-block only), no
  slimeball item, no breeding system.
- **Placement gesture inexpressible.** `try_place`
  (`crates/zc-sim/src/interaction.rs`) is face-adjacent only and
  the raycast cannot target fluids (`is_targetable` excludes
  water), so aiming at water to place above it — the canonical
  gesture, shared with lily pad — cannot be expressed. A naive
  row would be placeable against any solid face, floating over
  land: observably wrong in Creative, the only mode that can
  hold the item.
- **No fluid-below support predicate.** Existing support
  machinery is soil-keyed (`sapling_can_survive_on`,
  `is_ground_plant` hard-coded id range) and pop is
  delay-scheduled and (for ground plants) lootless. Frogspawn
  needs: support = water source (or waterlogged block) below,
  pop-with-no-drop on loss. The lootless part accidentally
  matches; the predicate and timing do not.
- **No hatch host.** The scheduled-update queue exists
  (`BehaviorOutcome::schedule`), but nothing schedules on
  placement, and `BehaviorOutcome` has no mob-spawn channel
  (edits/schedule/triggers/falling-spawns/item-drops only) — a
  hatch could remove the block but could not spawn tadpoles.
  Whether scheduled ticks survive save/load and replay must be
  verified before a 3–10-minute timer is entrusted to the queue
  `[verify]`.
- **Geometry fake class risk.** `BlockShape` has no thin-plane
  form; `NonFull` falls to the centred 8/16 box in the duplicated
  meshing/physics extents tables — the stretched-box fake class.
  Frogspawn needs a bottom plane outline with **empty collision**
  (outline ≠ collision split, shared with snow/tripwire).
- **Producer chain absent.** Slimeball item, frog mob, breeding
  (feed → love mode → seek water → lay), tadpole mob and growth:
  none exist. Even a perfect row + hatch timer is Creative-only
  until the frog wave.

## 3. Gap table

| Axis | Minecraft | ZaCraftntion today | Severity |
|---|---|---|---|
| State/item/tile | 1 / 1 / 1 | absent | XS row |
| Loot | nothing, Silk included | n/a (no row); self-drop clone trap | pin `drop=None` |
| Placement | on water source, air above, aim-at-water | face-adjacent only, fluids untargetable | seam (shared lily pad) |
| Support | water source below; loss destroys, no drop | soil-keyed pop only | seam |
| Hatch timer | scheduled 3600–12000t, ignores randomTickSpeed | queue exists, no schedule-on-place | medium |
| Hatch output | 2–5 tadpoles | no tadpole, no mob-spawn channel | system |
| Producer | bred frog lays it | no frog/breeding/slimeball | system |
| Geometry | thin plane, empty collision | 8/16 centred fallback | model seam |
| Push | Destroy, no drop `[verify]` | schema field exists | pin test |
| Sound | dedicated `frogspawn` group + lay/hatch | no group, no audio | defer |

## 4. Dependency-ordered plan

1. **Shared place-on-water seam** (with lily pad): item-class
   keyed placement aiming at a water source, landing in the cell
   above, refusing side-face gestures; fluid-below support
   predicate (water source / waterlogged) + pop-on-loss with
   per-block drop policy (lily pad drops itself, frogspawn drops
   nothing — same seam, opposite loot, pin both).
2. **Row**: 1 state, `drop=None`, map 2, 0/0, filterLight 0,
   non-flammable, push Destroy, `spawn_surface=false`, item row
   (Creative-only, no recipe/loot/trade producer — guard test:
   no recipe resolves to `zc:frogspawn`), Faithful tile into both
   packs. Thin-plane outline + empty collision via the
   outline/collision split; never the 8/16 fallback.
3. **Hatch scheduling**: schedule-on-place/lay with delay uniform
   3600–12000 ticks from the seeded RNG (deterministic replay);
   verify queue persistence across save/load first — if scheduled
   ticks don't persist, that fix precedes this block, since a
   10-minute timer that forgets on reload is worse than none.
   Random-tick speed must not affect it (pin test).
4. **Mob-spawn channel + tadpole**: `BehaviorOutcome` gains a
   mob-spawn intent executed at the composition root (shared with
   turtle egg / spawner); tadpole entity (swim, growth to frog
   variant by temperature) is its own mob analysis.
5. **Frog + breeding**: frog mob, slimeball item (slime mob or
   other source), feed/breed/seek-water/lay behaviour. This is
   the step that makes frogspawn Survival-real; until it lands
   the block is Creative-only and must be labelled as such.
6. **Pins**: support-loss matrix (bucket/flow/freeze/piston/
   falling block), hatch count 2–5, delay bounds, break-before-
   hatch cancels, Silk drops nothing, Adventure-placement bug
   decision recorded.

`--` held until steps 1–5 work end-to-end: breed → lay on water →
3–10 min → 2–5 tadpoles, with support-loss and no-drop pins
passing.

## 5. Owner questions

1. **Row now or hold?** Landing the row with the lily-pad
   place-on-water seam gives Creative frogspawn that never
   hatches (no tadpole channel) — acceptable labelled interim, or
   hold entirely for the frog wave? Recommendation: hold; the
   hatch is the identity, and a non-hatching plane teaches the
   wrong block.
2. **Scheduled-tick persistence**: does the queue survive
   save/load and replay today? If not, is that fix queued ahead
   of frogspawn/turtle-egg timers generally?
3. **Mob-spawn channel shape**: behaviour intent executed at the
   composition root (recommended, mirrors falling-spawns/drops)
   vs entities visible to `zc-behavior` — shared decision with
   turtle egg, spawner, and sculk shrieker; frogspawn is a clean
   proving case (single spawn event, no AI coupling).
4. **MC-206807 Adventure placement bug**: reproduce or fix?
   (Shared with lily pad; fixing is a named deviation.)
