# Wave 2 report — gravel, oak_log, oak_leaves, oak_planks, glass

Date: 2026-12-25 night run. Batches of five, full English report per
batch (owner order). Studied 20/1168 after wave 4 analyses; `--` still
0 — see per-block deferred lists. Commits: `d7ec64c` falling entity,
`ac33512` log/leaves/crafting, `76941a4`/`372ca5f` wave 3/4 analyses.

## Verdict first

Wave 2's real work was three shared engines, now built: the
falling-block entity (gravel + sand), the 28-state leaves model with
distance maintenance and decay, and a recipe engine (planks finally
obtainable in survival: log -> 4 planks -> crafting table -> tools).
Oak log gained axis/stripped/wood variants with clicked-face placement
and axe stripping. Glass needed nothing new beyond wave 1's cutout /
spawn-surface / sight-opacity fixes. Registry 125 -> 164 states,
tiles 42 -> 47, all append-only.

## Per block

### gravel — core done
Exact row (0.6/0.6, shovel, gravity), flint loot 10% else itself
(exactly one item, Fortune/Silk hooks pending enchantments), falling
entity: converts when unsupported (bottom slab/lantern/torch do not
support), Minecraft motion (0.04 accel, 0.98 drag, ~39.2 b/s terminal,
10-block fall ~24 ticks asserted), lands as block in replaceable cell,
breaks into own item on torch/bottom slab with NO flint roll, occupant
survives. Deferred: suspicious_gravel, coarse-dirt/concrete recipes
(recipe engine ready, ingredients arrive with their waves), suffocation
done in viewer (eye in opaque cube, 1 HP/10 ticks, Survival).

### oak_log — family core done
12 states: log/stripped/wood/stripped-wood x axis x/y/z; legacy id 8
stays axis=y forever. Axis from clicked face (top/bottom y, E/W x,
S/N z), axe right-click strips same-axis with durability (use beats
place), per-axis end/side tiles, wood bark on all faces, stripped
Faithful tiles both packs, map colour 13 end / 34 lying bark,
flammability 5/5 data (fire engine deferred), fuel 300, drop per
family item. Deferred: bark UV rotation on lying logs (grain direction
on side faces), charcoal smelting (furnace wave).

### oak_leaves — state model + decay done
28 states distance 1-7 x persistent x waterlogged; legacy 9 =
d7/p0/w0, keys encode properties (`zc:oak_leaves/d3.p1.w0`) until save
v2. Distance recomputed 1 tick after neighbour change, propagating
1 step/tick; random-tick decay only d7 + non-persistent with
stale-distance guard; decay drops mined loot table (sapling 5%,
sticks 2% 1-2, apple 0.5%); player-placed leaves persistent; tint on
all states; push reaction Destroy; spawn-proof. Deferred:
waterlogging mechanics (states exist, no contained-water rules yet),
per-biome tint, shears/silk drop, Fast-graphics opaque mode.

### oak_planks — obtainable, family deferred
Row exact (2.0/3.0, axe, flammability 5/20, fuel 300). Recipe engine
in `zc-items`: any log/wood/stripped -> 4 planks (tag-group
ingredients), 4 planks -> crafting table (new block 163, Faithful
top/side/front), sticks, torch, oak slab 3->6, wooden tools; 3x3
recipes gated by crafting table within 4 blocks; viewer X crafts
first available (table recipes prioritised at a table) until grid UI.
Survival loop now closed without starter-tool deviation being required
(starter tools remain for convenience). Deferred: slab double/merge,
stairs/fence/gate/door/trapdoor/plate/button/sign family (connection
geometry engine), grid crafting UI, stonecutter.

### glass — core done, family deferred
Row/culling/lighting already parity; Java cutout layer, spawn-proof,
sight-opaque data, silk-only drop (no drop today). Deferred: 16
stained + tinted (per-quad transparency sorting), panes 17x32
(connection geometry + waterlogging), atlas growth past 64 tiles
(47/64 now — wave 5/6 will hit it; growth scheduled before then).

## Verification

fmt + clippy `--workspace --all-targets -D warnings` clean, full
workspace tests pass, including new exact assertions: falling
land/break/timing, conversion semantics replacing old cell-teleport
tests, crafting ratios and table gating, registry/UI/render counts.
Owner Windows/Vega verdict pending (feel of falling, decay pacing,
one-key crafting). Next: implement wave 3 (air props fix, granite,
polished_granite, diorite, polished_diorite), then wave 4, reports
per batch; wave 5 study in parallel.
