# moss_block — deep analysis

Status: landed in the current working tree as state 817,
Faithful tile 344, block-item row present. Static row is
exact; identity (bone-meal spread) and survival source
(lush caves) are absent, so today it is a creative-only
green cube. Allocation to finish: 0 states / 0 tiles /
0 items for the block itself; the spread needs the
use-on-block seam plus vegetation it can place.

Target baseline: local structured dump, Minecraft 26.1
cross-checked against 1.21.11 (identical for this block),
Wiki for behaviour.

## Minecraft spec (26.1, dump-verified; 1.21.11 identical)

- One block, one state, no properties. 26.1 block id 1116,
  state 27862; 1.21.11 block id 1114, state 27660.
- Full opaque cube: hardness 0.1, blast resistance 0.1,
  `filterLight` 15, `emitLight` 0, full-cube collision and
  face occlusion.
- Tool: `mineable/hoe`, hoe-fastest with **no harvest
  gate** — hand and any tool drop it (hand 0.15 s, wooden
  hoe 0.1 s, stone+ hoe 0.05 s). Self-drop ×1, stack 64,
  no XP, Fortune/Silk no-ops.
- Map colour **27 COLOR_GREEN**. Dedicated `moss` sound
  type. Note-block instrument: bass drum [verify].
- Non-flammable, does not catch fire from lava, not fuel,
  normal piston push (movable, sticky-pullable; piston
  push breaks nothing — it moves), redstone-conducting
  opaque cube, valid spawn surface, no gravity, no random
  tick, not replaceable, friction 0.6.
- Compost chance **65%** (item-side).
- Plant support: all plants can be placed on moss except
  cactus (Java); nether fungi allowed, mushrooms only at
  light ≤12. Azalea bushes grow on it; sniffer egg hatches
  twice as fast on top.
- Recipes consuming it: moss block + cobblestone → 2
  mossy cobblestone; moss block + stone bricks → 2 mossy
  stone bricks; 2 moss blocks → 3 moss carpet. All
  shapeless/inventory-legal class [verify table gate].
- **Bone-meal spread (identity):** using bone meal on a
  moss block with air directly above converts nearby
  `#base_stone_overworld` + `#dirt` + cave-vine blocks
  (stone, granite, diorite, andesite, tuff, deepslate,
  dirt, coarse dirt, rooted dirt, grass block, podzol,
  mycelium, mud [verify exact tag list]) into moss
  blocks. Java volume: corner-less 7×11×7 centred on the
  source; max X/Z radius each independently 2 or 3 (50%
  each); column conversion chance 0% corners, 75% edges,
  100% interior; per column a scan from one above the
  source finds a block with 2 air above [verify scan
  bounds]. Converted/new moss with air above may sprout
  vegetation: short grass 52.08%, moss carpet 26.04%,
  tall grass 10.42%, azalea 7.29%, flowering azalea
  4.17%. This is the renewable moss farm loop (bone meal
  in, ~27 moss + compostable vegetation out per use on a
  flat platform).
- Generation: lush caves floors and ceilings (with moss
  carpet, azalea, cave vines, dripleaf, glow berries);
  trial chambers decoration; shipwreck supply chest 1–4
  at 42.1%, trial-chamber supply chest 2–5 at 20.4%;
  wandering trader sells 2 for 1 emerald (6%).
- Pale moss block is the pale-garden sibling (same row,
  different spread vegetation: short grass 58.8%, pale
  moss carpet 29.4%, tall grass 11.8%, no azalea) —
  descriptor family, do not clone vegetation tables.

## Current ZaCraftntion behaviour

- State 817 `opaque_cube("zc:moss_block", 0.1, ToolTag::Hoe)`
  in `crates/zc-registry/src/builtin.rs`; props arm blast
  0.1, map 27, `SoundGroup::Grass`, no harvest gate —
  static row exact except sound group (generic Grass vs
  dedicated moss) and unrecorded instrument/compost.
- Tile 344 `MOSS_BLOCK`, Faithful `moss_block.png` in both
  packs; item row `block_item` stack 64, self-drop via
  schema default. Mining/loot correct.
- No recipes mention moss (mossy cobblestone/stone bricks
  exist as blocks but have no moss recipe; moss carpet
  absent entirely).
- Bone meal item exists (`zc:bone_meal`, from bone block
  recipe) but has **no use behaviour anywhere** — no
  use-on-block seam, so spread, vegetation sprouting, and
  every other bone-meal target are inert.
- Plant-support predicates do not name moss: saplings/
  flowers/mushrooms placement gates use soil/opaque rules
  that exclude or only accidentally include state 817
  [verify per predicate]; azalea bush block itself absent
  (only azalea leaves landed).
- Terrain has no lush caves biome, no cave vegetation, no
  trial chambers/shipwrecks/traders: survival-unobtainable.

## Gap table

| Area | Minecraft | Ours | Severity |
|---|---|---|---|
| Static row | 0.1/0.1 hoe no gate, map 27 | exact | — |
| Sound | dedicated moss | Grass generic | low |
| Bone-meal spread | 7×11×7 conversion + vegetation | absent (no use seam) | **identity** |
| Recipes | mossy cobble/bricks, moss carpet | absent; carpet block absent | medium |
| Plant support | all but cactus; mushroom light rule | predicates don't name moss | medium |
| Compost 65% | item field | no compost authority | low |
| Generation/source | lush caves, chests, trader | none | high |
| Instrument | bass drum [verify] | no field | shared |

## Plan (dependency order)

1. XS now: three recipes (mossy cobblestone, mossy stone
   bricks landable today; moss carpet waits on its block),
   pin tests for row/gate/map, dedicated `SoundGroup::Moss`
   when sound groups next expand.
2. Plant-support: add moss to soil/support predicates with
   cactus exclusion pinned; mushroom light ≤12 rule shared
   with mycelium analysis.
3. Use-on-block seam (shared: hoe till, axe strip, shears,
   bone meal): bone-meal-on-moss arm implementing the
   radius/column/scan algorithm above with caller-seeded
   RNG, conversion tag set as explicit data (never prefix
   matching), vegetation sprouting once azalea bush, tall
   grass, and moss carpet blocks exist; bone meal consumed
   only on success [verify], particles deferred.
4. Moss carpet block (1/16 thin, carpet-family machinery)
   + recipe; pale moss family as descriptor rows reusing
   spread with its own vegetation table.
5. Lush caves generation with azalea trees/cave vines/
   dripleaf/glow berries; chest loot and trader offers with
   those systems. Compost field with composter wave.

## Owner questions

- `--` criteria: recommended after spread + recipes +
  support land (generation/trader held as world systems),
  vs holding for lush caves.
- Bone-meal seam priority: moss spread is the cheapest
  proving case for use-on-block with area effects; land it
  with the seam or after hoe/axe arms?

Uncertainties flagged `[verify]`: exact conversion tag
membership (mud, grass path), scan vertical bounds,
recipe table gates, instrument, bone-meal consumption on
partial/no conversion.
