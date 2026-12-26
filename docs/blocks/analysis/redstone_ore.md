# redstone_ore — deep analysis and exact-parity plan

Status: state 666 landed (wave 24), deepslate pair 667. Java target.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Redstone Ore" (accessed 2026-12-26), current code cited inline.

## 0. Verdict

Static row exact: hardness 3.0 (deepslate 4.5), blast 3.0, iron-tier
pickaxe gate, map 11 STONE (deepslate 59), stone/deepslate sound,
Faithful tiles 198/199 both packs, loot 4-5 dust uniform. The
identity behaviour is entirely missing: Minecraft redstone ore has
**two states** (`lit` bool, dump-verified both versions: 26.1 states
6881-6882, default unlit) and ZaCraftntion has one inert state.
Touching/clicking/stepping on it lights it at **light level 9** with
red particles until a random tick turns it off (mean ~68 s). No lit
state, no emission, no contact hook, no particles exist. Also: no
ore block-item rows (`/give redstone_ore` unresolvable, Silk Touch
has no target), no XP, no generation.

## 1. Minecraft spec

| Property | Value |
|---|---|
| States | `lit=false` default, `lit=true` |
| Hardness/blast | 3.0/3.0 (deepslate 4.5/3.0) |
| Tool | iron pickaxe or better (`needs_iron_tool`); harvestTools dump = iron/diamond/netherite |
| Drops | 4-5 redstone dust; Fortune I/II/III widens to 4-6/4-7/4-8 (mean 6 at III); Silk Touch drops ore itself |
| XP | 1-5 uniform, non-Silk only |
| Lit emission | **9** while lit, 0 unlit; red powered particles |
| Lit triggers | player break/use click (not middle-click), entity contact on top side, block update; exceptions: sneaking player, projectiles, shulkers/bullets, ender dragon |
| Lit expiry | next random block tick (mean 68.27 s at default randomTickSpeed) |
| Redstone power | **none** — lit change is observer-detectable only; never a signal source |
| Map colour | 11 STONE (deepslate variant 59) [verify deepslate] |
| Sound | stone (deepslate variant deepslate) |
| Instrument | bass drum (stone family) |
| Generation | 2 batches/chunk: 4 attempts blobs 0-10 uniform y -64..15; 8 attempts blobs 0-10 y -63..-32 denser downward; replaces stone/andesite/diorite/granite/tuff/deepslate, deepslate host -> deepslate variant; no air-exposure reduction |
| Smelting | ore -> 1 dust + 0.7 XP (furnace/blast) |

## 2. Current ZaCraftntion

- `builtin.rs:300` REDSTONE_ORE=666, DEEPSLATE=667, opaque cubes
  3.0/4.5 pickaxe; props arm blast 3.0, map 11/59, sound
  Stone/Deepslate, iron tier + requires_correct_tool, drop dust.
- `zc-items` loot arm: 4 + bounded(2) dust. No Fortune/Silk/XP
  channel exists anywhere.
- Tiles 198/199 Faithful both packs; single texture (Minecraft lit
  uses same texture, brighter via emission; no second tile needed).
- No `zc:redstone_ore`/`zc:deepslate_redstone_ore` item rows — only
  dust `zc:redstone` (wire item). Creative inventory shows states
  via registry, but `/give` by key fails and Silk has no drop target.
- No contact/step hook in sim/entities, no interact-on-block seam,
  `random_tick` false on the row, no particle system, no observer.
- Terrain generates no redstone ore (no deepslate layer either).

## 3. Gaps

1. **Lit state absent (identity)** — needs 2 appended states
   (lit plain + lit deepslate) with emission 9, `random_tick=true`
   on lit only, expiry on random tick. Append-only: 666/667 stay
   unlit defaults, matching Minecraft default.
2. **Trigger hooks absent** — entity-top-contact (player + mobs,
   sneak exception), break/use click. Needs sim/entity contact
   query + use-on-block seam shared with door/bed/torch work.
   Clicking must still attempt placement (ore is not interactable
   in the consuming sense).
3. **Particles absent** — red burst on trigger + ambient while lit;
   shared particle system, not ore-specific.
4. **Block items missing** — append 2 item rows (stack 64) so
   `/give` resolves and Silk Touch has a target.
5. **XP 1-5 absent** — shared XP channel with lapis (2-5).
6. **Fortune widening absent** — loot formula is `4..=5+fortune`;
   needs enchantment context in `resolve_loot`.
7. **Generation absent** — two-batch distribution above; deepslate
   host layer prerequisite. Do not fake with a depth band.
8. **Observer/BUD detection** — lit toggle must emit neighbour
   update; observer block absent. Pin negative: never emits power.
9. Instrument field missing (shared), smelting deferred (furnace).

## 4. Plan (dependency order)

1. XS: append 2 block-item rows; pin tests (gate, loot bounds).
2. Append lit states 668+ (parent allocates; do not claim here)
   emission 9, random_tick expiry in behavior, tile reuse.
3. Contact/click triggers via sim seam; sneak/projectile exceptions
   as data; neighbour update on toggle for future observer.
4. Particles when system lands; XP/Fortune/Silk with enchanting
   wave; generation with deepslate stratification.

`--` held until lit behaviour + items land; generation/XP may be
family-deferred by owner call.
