# cut_sandstone — deep analysis and exact-parity plan

Block: `minecraft:cut_sandstone` → ZaCraftntion `zc:cut_sandstone`,
state **601**, side tile **140** (top `sandstone_top`, bottom
`sandstone_bottom`).
Analysed at HEAD `9186b24` (registry 604 states, tiles 142/256).
Sources: PrismarineJS minecraft-data 26.1 local dump (read
directly: block row + recipes), Minecraft Wiki `Sandstone` /
`Cut Sandstone` infobox data (map colour, sound, generation),
wave-20 report `docs/blocks/reports/wave-20-sandstone-note.md`.
Conflict order: official > structured dump > Wiki. The dump has
no map colours, so map colour is Wiki-sourced and flagged as such.

## 0. Verdict in one paragraph

The cube row is nearly exact — single state, hardness/blast
0.8/0.8, opaque, map 2 SAND, stone sound, Faithful top/side/bottom
tiles in both packs, stack-64 self-drop item, and the
dump-verified recipe (2×2 sandstone → 4 cut) present as data with
the survival chain sand → sandstone → cut actually closable today.
**Two live bugs, both family-wide:** (1) the shared sandstone props
arm never sets `requires_correct_tool`, so cut sandstone is
hand-harvestable — hand breaks it in 24 ticks and it drops itself,
where Minecraft takes 80 ticks by hand and drops nothing (any
pickaxe required; there is no tier gate beyond pickaxe-ness);
(2) the recipe is marked `needs_table: true` although the 2×2
pattern is inventory-legal in Minecraft, so the one-key craft
refuses away from a table (same over-gate on the 4-sand →
sandstone recipe feeding it). Everything else missing is a
consumer/family system, not the row: stonecutter (1 sandstone →
1 cut is the efficient route players actually use), cut sandstone
slab (BLOCK-LIST line 632), stairs/wall family, red sandstone
family (absent entirely — do not clone this row's map colour into
it), desert-temple/village generation, and the note-block
instrument field. `--` is justified at family criteria once the
harvest gate + recipe gate fixes and pin tests land, with
stonecutter/slab/structures as recorded deferrals.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1): block id 108, single state (state 580, no
properties), item id 200, hardness **0.8**, blast resistance
**0.8**, filterLight **15** (fully opaque), emitLight 0, stack 64,
bounding box full block, material `mineable/pickaxe`, drops itself
(item 200). Harvest tools in the dump are all seven pickaxes
(wooden through netherite incl. copper and golden) — i.e. the
gate is pickaxe-vs-not, with **no minimum tier**: a wooden pickaxe
harvests it, bare hands and wrong tools break it slowly and drop
nothing.

Wiki infobox: renewable yes (sand is renewable via wandering
trader / falling-block duplication is a bug, not a source —
renewability here is really "craftable from sand"), luminous no,
transparent no, flammable no, does not catch fire from lava,
**map colour 2 SAND**, sound type stone (`block.stone.*`).
Note-block instrument: stone-family blocks give **basedrum**
[verify against instrument table at note-block wave — do not
derive from the sound group; lapis_block proved stone sound ≠
basedrum, it is harp].

Identity facts a clone gets wrong:

1. **Pickaxe-required despite softness.** 0.8 hardness reads like
   dirt-class hand-minable, but sandstone is stone-class for
   harvest: hand = 80 ticks, no drop. This is exactly the bug
   currently in tree (§2).
2. **Top/bottom are plain sandstone tiles, only the sides are
   cut.** The model is `cube_bottom_top` with
   `sandstone_top` / `sandstone_bottom` / `cut_sandstone` side.
   A single-tile cube clone looks wrong from above; ours already
   has the three-tile split correct.
3. **Map 2 SAND is shared with sand/sandstone/chiseled/smooth** —
   correct here, but the red family is 15 COLOR_ORANGE; when red
   sandstone lands, copying this arm wholesale (the obvious move,
   since hardness/blast/sound are identical) silently ships the
   wrong map colour. Same underivable-constant class as
   `map_wood` and lapis 32.
4. **Not gravity-affected.** Sand falls, sandstone does not —
   the `props.gravity` flag must stay false even though the
   ingredient is a falling block. Ours is correct by default;
   pin it, because "sand-family → gravity" is a plausible
   future refactor.
5. **Smooth sandstone is a different hardness class** (2.0/6.0,
   smelted) while sandstone/chiseled/cut are 0.8/0.8. The family
   arm must not absorb smooth when the harvest-gate fix lands.

### 1.2 Breaking

Correct tool: any pickaxe. Break ticks (20 TPS, hardness 0.8,
factor 30 harvestable / 100 not):

| Tool | Speed | Ticks | Drop |
|---|---:|---:|---|
| Hand / wrong tool | 1 | 80 | none |
| Wooden pickaxe | 2 | 12 | itself |
| Stone pickaxe | 4 | 6 | itself |
| Iron pickaxe | 6 | 4 | itself |
| Diamond pickaxe | 8 | 3 | itself |
| Golden pickaxe | 12 | 2 | itself |

Silk Touch and Fortune are both no-ops (self-drop is already the
loot; no counted roll). Explosion: blast 0.8 means TNT/creeper
destroys it readily; drop decay 1/power is the shared explosion
deferral. Piston push reaction normal; it is a full-cube spawn
surface and sight-opaque.

### 1.3 Recipes and uses

Dump-verified crafting: **2×2 sandstone → 4 cut sandstone**
(`inShape [[198,198],[198,198]] → {200, count 4}`). The pattern
fits the 2×2 inventory grid — no crafting table required in
Minecraft. The count model expresses it exactly
(`ingredients: [("zc:sandstone", 4)]`, count 4); only the
`needs_table` flag is wrong in ours (§2).

Stonecutter (absent system): 1 sandstone → 1 cut sandstone —
lossless per-block, versus crafting's 4→4 which is also lossless
but batch-only; the stonecutter route additionally unlocks
chiseled/smooth/slab/stairs/wall from the same input. Cut
sandstone itself stonecuts into 2 cut sandstone slabs, and
crafts 3 → 6 cut sandstone slabs. Both wait on the slab family
(connection-shape geometry) and the stonecutter block; do not
fake either as a crafting recipe (a 1→1 "crafting" row would
make the stonecutter pointless and misstate the grid rules).

No fuel, no compost, no smelting input/output (smooth comes from
smelting *sandstone*, not cut). Villager trades: mason sells
cut sandstone in some editions/levels [verify — do not wire
without the trading system anyway].

### 1.4 Generation and natural source

Desert temples use cut/chiseled/smooth sandstone in floors and
walls; desert villages use sandstone family in houses. Neither
structure system exists here. That does **not** block the
survival loop: sand generates (desert biome, red sand aside),
4 sand → sandstone → cut is fully craftable, so this is one of
the few wave-20 blocks whose survival source is already closed
end-to-end — provided the recipe table-gate bug is fixed,
otherwise the chain silently requires a table Minecraft does
not.

## 2. Current ZaCraftntion behaviour

Landed wave 20 (`125281c`), state 601:

- Registry: `opaque_cube("zc:cut_sandstone", 0.8, ToolTag::Pickaxe)`
  (`builtin.rs:2014`), const `CUT_SANDSTONE = 601`.
- Props arm shared with sandstone/chiseled (`builtin.rs:2290`):
  blast 0.8, map 2, `SoundGroup::Stone`. **It does not set
  `requires_correct_tool` or `tool_tier`** — defaults are
  `false` / `ToolTier::None` (`zc-registry/src/lib.rs:297-298`),
  and `can_harvest` returns true for everyone when the flag is
  false (`zc-items/src/lib.rs:492-495`). Consequences, live
  today: hand breaks in ⌈0.8×30⌉ = **24 ticks and drops the
  block** (Minecraft: 80, nothing); an axe/shovel also harvests
  at 24. Pickaxe timings are accidentally correct (12/6/4/3/2)
  because the harvestable factor applies. The same bug covers
  sandstone, chiseled, and smooth (its own arm, same omission) —
  fix the family in one pass, with smooth keeping 2.0/6.0.
  Contrast lapis arms directly above in the same match, which
  set both fields correctly — the sandstone arm was added by
  the generic cube script, which has no harvest-gate parameter;
  that script gap is the root cause and will recur for every
  future stone-class cube (dispenser, rails' bases, beds are
  axe-class, wool shears-class…) until the script grows a
  `requires` field or the props default flips for pickaxe cubes.
- Meshing: `CUT_SANDSTONE` tile 140 side, `SANDSTONE_TOP` up,
  `SANDSTONE_BOTTOM` down (`tiles.rs:583-587`) — exact model
  split. Faithful tiles bundled both packs, pack.toml +
  TILE_NAMES registered.
- Item: `block_item("zc:cut_sandstone", CUT_SANDSTONE)`
  (`zc-items/src/lib.rs:357`), stack 64, fuel 0. Drop defaults
  to base key — correct self-drop once the gate exists.
- Recipe: 4 sandstone → 4 cut, **`needs_table: true`**
  (`zc-items/src/lib.rs:922`) — over-gated vs the 2×2 pattern.
  The feeder recipe 4 sand → 1 sandstone has the identical
  over-gate. In `craft_first`, table recipes are skipped when
  no table is in reach, so away from a table the whole chain
  refuses; at a table it works, which is why it shipped green.
  Changing both to `needs_table: false` is safe: no competing
  recipe consumes sand/sandstone, so one-key priority does not
  shift (unlike the planks-vs-wood collision).
- Defaults correct by construction: opacity 15, sight-opaque,
  spawn surface, push Normal, gravity false, flammability 0,
  random_tick false.
- Zero tests name cut_sandstone (or any sandstone) — the
  hand-harvest bug and recipe gate both shipped under green
  tests for exactly that reason; the key-resolution guard
  covers item existence only.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Hand/wrong-tool harvests + drops (24 ticks) vs MC 80/no-drop; family-wide incl. smooth | **Live bug, S** | zc-registry props arms |
| 2 | Recipe `needs_table: true` vs inventory-legal 2×2; feeder sandstone recipe same | **Live bug, XS** | zc-items RECIPES |
| 3 | Cube-adder script has no harvest-gate parameter — bug class recurs per stone-class cube | Process, S | /tmp script + checklist |
| 4 | No stonecutter (1→1 route + family conversions) | System absent | future block-entity-lite/UI wave |
| 5 | Cut sandstone slab / stairs / wall absent (connection geometry) | System absent | shape-geometry wave |
| 6 | Red sandstone family absent; map-15 clone trap recorded | Family absent | cube batch when reached |
| 7 | Desert temple/village generation absent | Structures absent | zc-structures |
| 8 | Note instrument field absent (basedrum [verify]) | Data field | props schema + audio |
| 9 | Zero tests name the block | Test hole | pin list §4 |
| 10 | Explosion drop decay 1/power | Shared deferral | explosion parity |

## 4. Exact-parity plan

1. **Harvest gate (one commit, family-wide).** In the shared
   sandstone/chiseled/cut arm and the smooth arm add
   `p.requires_correct_tool = true; p.tool_tier = ToolTier::Wood;`
   (wood tier = any pickaxe, matching the dump's seven-tool
   set; golden is tier Wood in our table and correctly passes).
   Verify no other cube-script arms share the omission:
   grep props arms for pickaxe cubes without the flag
   (sponge is hoe/no-gate in MC — correct as-is; lapis already
   gated).
2. **Recipe gate.** `needs_table: false` on cut sandstone and
   sandstone recipes. Assert in test: craft 4 sand → sandstone
   and 4 sandstone → 4 cut with `table_in_reach = false`.
3. **Pin tests** (the anti-clone set):
   - `break_ticks(cut, None) == 80`, loot empty by hand;
     wooden pickaxe 12 + self-drop; golden pickaxe 2 + drop
     (tier-wood passes — distinguishes from lapis stone gate);
     axe 80/no-drop.
   - Map colour == 2, blast == 0.8, hardness == 0.8; smooth
     sibling still 2.0/6.0 (family-arm merge guard).
   - Tiles: up = SANDSTONE_TOP, down = SANDSTONE_BOTTOM,
     side = CUT_SANDSTONE (140) — catches single-tile clone.
   - Recipe: 4 sandstone → exactly 4 cut, no table; 3 sandstone
     refuses; sand does not substitute for sandstone.
   - `props.gravity == false` (sand-family refactor guard).
4. **Script fix.** Add a harvest-gate field to the cube-batch
   script spec (e.g. `gate:Wood|Stone|None`) so the next
   stone-class batch cannot repeat gap 1; beds/wool/rails
   batches are next in BLOCK-LIST and each has its own gate
   truth (beds/wool: no gate, shears-fast; rails: pickaxe gate).
5. Deferrals recorded, not faked: stonecutter, slab/stairs/wall,
   red family (map 15), structures, instrument, explosion decay.

## 5. Owner questions

1. `--` after gaps 1+2+pin tests at family criteria
   (recommended — survival loop is genuinely closed, unlike
   most siblings), or hold for stonecutter/slab?
2. Cube-script gate field now (recommended, before beds/wool/
   rails batches) vs per-batch manual arm edits?
3. Accept Wiki map 2 / basedrum [verify] pending a Mojang
   data-generator pull, consistent with prior waves?

## 6. Uncertainty

Map colour 2 and sound type are Wiki-sourced (dump has neither);
both are uncontroversial and consistent across the family.
Note instrument basedrum is inferred from stone-family
membership and explicitly **not** asserted — lapis (stone sound,
harp instrument) proves derivation unsafe; verify from the
instrument table when note_block gets its field. Mason trade
availability unverified and irrelevant until trading exists.
Stonecutter conversion list (sandstone → cut/chiseled/smooth/
slab/stairs/wall; cut → 2 slabs) is Wiki-standard but should be
dump-checked when the stonecutter wave scopes its recipe table.
