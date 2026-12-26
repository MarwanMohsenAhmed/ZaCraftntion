# magma_block — deep analysis

State 694 landed. Dump-verified (26.1 id 671 / 1.21.11 id 669, single
state, no properties): hardness 0.5, blast 0.5, pickaxe-mineable,
**emitLight 3**, filterLight 15, stack 64, self-drop.

## Minecraft spec

- **Hot floor**: living entities standing on top take 1 HP fire damage
  per tick attempt (immunity window makes it ~1 HP per 10 ticks),
  even underwater. Side contact does nothing. Sneaking, Frost Walker
  boots, or Fire Resistance negate it; fire-immune mobs unaffected.
  Does not set entities on fire, does not destroy items, does not
  reduce netherite armour durability. Thin coverings (carpet, snow
  layer, repeater) do not block the damage.
- **Light 3**, does not melt ice/snow, smoke particles in rain.
- **Bubble column**: water source directly above creates a downward
  whirlpool column through contiguous source blocks — pulls entities/
  items/boats down, restores breath. (Soul sand is the upward twin.)
- Fire lit on top burns indefinitely (infiniburn, like netherrack).
- Mined by any pickaxe; without one drops nothing.
- Map colour **35 NETHER**. Recipe: 4 magma cream (2×2).
- Generation: Nether clusters near lava sea, basalt deltas, buried
  Y 27–36 replacing netherrack (Java); overworld ocean floors/ravines.
- Note-block instrument: bass drum (stone family) [verify].

## Current ZaCraftntion

- State 694 `opaque_cube` 0.5 pickaxe, blast 0.5, map 28, Stone sound,
  Faithful `magma` tile 235 both packs, stack-64 block item.
- **Emission 0** — `opaque_cube` hardcodes `emission: 0`, so the block
  is dark. Wrong vs light 3.
- **No harvest gate** — arm sets no `tool_tier`/`requires_correct_tool`,
  so hand-mining drops the block. Wrong: any pickaxe required.
- **Map colour 28** (COLOR_RED) vs Minecraft 35 NETHER. Wrong.
- No hot-floor damage: no standing-on-block damage hook exists for
  player or mobs (lava/suffocation damage exist, floor contact does
  not). Sneak state exists in sim input but nothing consumes it here.
- No bubble columns: no `bubble_column` block, no fluid-column entity
  force, no breath system to restore.
- No magma cream item, no recipe; no Nether dimension/generation;
  no fire engine for infiniburn top; no rain/particles.

## Gap table

| Aspect | Minecraft | Ours | Severity |
|---|---|---|---|
| Emission | 3 | 0 | data bug, XS |
| Harvest gate | any pickaxe | hand drops | data bug, XS |
| Map colour | 35 | 28 | data bug, XS |
| Hot-floor damage | 1 HP/10t, sneak-safe | none | identity, M |
| Bubble column down | whirlpool + breath | none | identity, L |
| Recipe | 4 magma cream | none (no cream) | S |
| Generation | Nether/ocean | none | deferred w/ dimensions |
| Infiniburn top | eternal fire | no fire engine | deferred |

## Plan (dependency order)

1. XS data pass in registry: emissive def (emission 3), gate
   `ToolTier::Wood` + `requires_correct_tool`, map 35. Pin tests.
2. Hot-floor hook: root/sim per-tick check of block under player feet
   (and mob feet in entities), 1 HP with existing hurt-cooldown,
   skipped while sneaking. Generalise as `hot_floor` props flag so
   future blocks reuse it; Frost Walker/Fire Resistance checks join
   when enchantments/effects exist.
3. Magma cream item + 2×2 recipe (cream source: magma cube mob /
   blaze powder + slimeball, both deferred).
4. Bubble column with soul-sand upward twin: column state derivation
   from source-water stacks, entity drag force, breath restore —
   needs drowning/breath system first.
5. Generation with Nether dimension; infiniburn with fire engine.

`--` held until emission/gate/map fixes + hot-floor damage land;
bubble column may stay a named deferral if owner agrees.
