# honey_block — deep analysis

## 1. Minecraft spec (Java)

Sources: local minecraft-data dumps 26.1 + 1.21.11 (identical row),
Minecraft Wiki "Honey Block". Honey is not a storage cube with a
texture; it is a movement + piston-adhesion machine. Every identity
behaviour is entity- or piston-side, none is in the block row.

### Static row (dump-verified both versions)

- 1 state, no properties. 26.1 block 913 / state 21816;
  1.21.11 block 911 / state 21614.
- Hardness **0.0**, blast resistance **0.0**: breaks instantly with
  anything, even under Mining Fatigue, and always drops itself.
  No harvest gate, no effective tool.
- Transparent, `filterLight` **1** (not 0, not 15), emission 0.
  Non-conductive in Java: redstone signal does not pass through it
  (repeater/observer into honey does nothing) — the opposite of
  slime block, which conducts. Bedrock conducts; do not clone.
- Map colour 15 COLOR_ORANGE `[verify]`; dedicated `honey_block`
  sound type (break/place pitch 0.8, step 0.15, slide event).
- Stack 64, self-drop. Not flammable, not fuel.
- **Collision/outline box is inset: 14×14×15 pixels** — 1/16 inset
  on all four sides, top at 15/16, bottom flush. Entities partly
  inside the cell but touching the inset box are what trigger
  sliding. Arrows pass through the 2px gap between two honey
  blocks. Vines/ladders/torches cannot be placed on it (Java).
- Note-block instrument: bass `[verify]`.

### Movement identity

- **On top:** walk speed 2.508 m/s (~60% reduction from 4.317),
  jump height ~3/16 block (~85% reduction from ~1¼). Stepping up
  is easier than jumping up. The effect reaches through blocks
  ≤ half height on top (carpet, bottom slab, daylight detector)
  and applies regardless of movement mode (elytra, swimming).
  Bottom surface does not slow.
- **Sliding:** entities pressed against a side slide down slowly
  (256 blocks in 74 s ≈ 3.46 blocks/s terminal-ish `[verify
  constants decompiled]`), take **no fall damage**, horizontal
  momentum decays gradually (Java) so wall-holding extends a jump
  ~2 blocks. Stacks with Slow Falling.
- **Falling on top:** fall damage reduced **80%** (10 → 2), same
  as hay bale. No bounce (slime cancels 100% and bounces).
- Bees near a hive/nest occasionally attach and "eat" for a few
  seconds (cosmetic AI behaviour).

### Piston adhesion (the redstone identity)

- When moved by a piston, honey drags **all adjacent blocks** in
  the same direction: anything a sticky piston can pull, **except
  glazed terracotta and slime blocks** (honey and slime never
  stick to each other — the separation trick flying machines rely
  on). Dragged blocks push further blocks as if piston-pushed.
  Adjacent honey propagates, so a 2×2×2 cube moves as one unit.
- Immobile neighbours are ignored; a movable neighbour blocked by
  an immobile block blocks the honey too. Liquids neither move
  nor block. 12-block limit includes the honey.
- Entities standing on top move with it, not launched (slime
  launches). Java: side/bottom-touching entities are NOT carried
  (Bedrock carries side-touching; do not clone).
- Honey is not pulled by a non-sticky piston and is not dragged
  when an adjacent non-honey block is piston-moved.

### Obtaining

- Craft: 4 honey bottles 2×2 → 1 honey block; empty bottles
  remain in the grid (remainder). Reverse: 4 glass bottles +
  honey block (3×3 table) → 4 honey bottles. Honey bottle stack
  16, food (6 hunger, removes poison) `[verify]`.
- Source chain: bees + beehive/bee nest honey level 5, bottle
  use-on-hive. No generation places honey blocks directly.

## 2. Current ZaCraftntion behaviour

Landed concurrently in the parent wave (audited, not claimed):
state **866**, tiles **395–397** (top/side/bottom, Faithful both
packs), stack-64 block item.

- Def is `glass_def("zc:honey_block")`: hardness **0.3** (wrong,
  Minecraft 0.0 instant), opacity **0** (wrong, filterLight 1),
  Cutout layer, FullCube shape (wrong, inset 14×14×15),
  no face occlusion.
- Props arm: blast 0.0 ✓, map 15, generic Grass sound (wrong,
  dedicated type), `friction = 0.8` — copied from slime and
  **dead data**: nothing in sim/physics/entities reads
  `props.friction` (flat `GROUND_FRICTION` constant), and honey's
  slowdown is not friction anyway (it caps speed and jump).
- No movement effect: walking/jumping on honey is normal, no
  slide, no fall-damage reduction (no landing-surface query).
- Piston code (`zc-behavior/src/piston.rs`) has no adhesion
  concept at all: push lines are linear, classify is
  Empty/Poppable/Movable/Immovable by push reaction. Honey is
  Movable and moves alone; neighbours and standing entities are
  left behind. Slime block (865) has the identical hole.
- No honey bottle / glass bottle items, no recipes either
  direction, no bees/hive. Creative-only.
- Redstone non-conduction happens to hold only because opacity 0
  derives non-conductor; unpinned, and the pending explicit
  conductor field must keep honey/slime opposite.

## 3. Gap table

| Aspect | Minecraft | Ours | Severity |
|---|---|---|---|
| Hardness | 0.0 instant, always drops | 0.3 glass clone | XS data |
| Light | filterLight 1 | opacity 0 | XS data |
| Shape | inset 14×14×15, shared mesh/physics/raycast | FullCube | model wave |
| Top slow/jump | 2.508 m/s, jump 3/16, through ≤½ blocks | none; friction 0.8 unread | identity |
| Slide | slow descent, no fall damage, momentum decay | none | identity |
| Fall on top | −80% damage | none | identity |
| Piston adhesion | drags neighbours, not slime/glazed, 12 cap, carries top entities | linear push only | identity |
| Conduction | non-conductive (Java) | derived, unpinned | pin |
| Recipes | 4 bottles ⇄ block, bottle remainder | absent, no bottle items | chain |
| Source | bees/hive/bottle | absent | chain |
| Sound/instrument | dedicated type + slide event | Grass, no field | shared |

## 4. Plan (dependency-ordered)

1. **XS row fix:** hardness 0.0 def variant (transparent,
   opacity 1, no tool), drop friction clone, pin tests
   (instant break, self-drop, non-conductor vs slime conductor).
2. **Inset shape:** 14×14×15 extents in the shared multi-box
   geometry (meshing + physics + raycast in lockstep; extents
   tables are currently duplicated and drifting). Translucent
   sorting vs water needs the Vega verdict (stained-glass class).
3. **Movement medium query:** ground/side contact query in
   `zc-sim`/`zc-physics` shared with soul sand, cobweb, slime,
   powder snow: speed cap + jump-velocity scale on top
   (incl. through ≤½-height cover), side-slide clamp + fall
   reset, landing fall-damage multiplier field (hay shares ×0.2).
   Constants `[verify decompiled]`, acceptance: walk 2.508 m/s,
   jump ≈3/16, slide 256 blocks ≈74 s, 10-damage fall → 2.
4. **Piston adhesion engine:** structure solver replacing the
   linear push line — BFS from moved honey/slime, exclusion pair
   (honey↔slime, glazed PushOnly), immobile-ignore vs
   blocked-propagation, 12 cap, entity carry on top (behaviour
   cannot see entities today — needs the entity seam). This is
   the same solver slime needs; land once for both, with the
   non-stick pair as the proving test.
5. **Bottle chain:** glass bottle + honey bottle items (stack
   16), remainder support in crafting, both recipes; bees/hive
   honey level + use-on-block seam for the survival source.
6. Sound group + slide event, instrument field (shared).

## 5. Owner questions

- `--` criteria: recommended held until movement identity
  (slow/jump/slide/fall) + piston adhesion land; row-only parity
  would fake it. Bottle chain required for full `--`?
- Adhesion solver timing: it rewrites piston push for slime too —
  land as its own wave before more redstone, or after?
- Translucent render sorting verdict on Vega (with ice/stained
  glass) before inset-shape work.

Uncertainties flagged `[verify]`, not invented: map colour,
instrument, slide velocity constants, honey bottle food values.
