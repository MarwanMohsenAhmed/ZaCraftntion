# copper_chest — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, items, textures, behavior, or
container GUI in `crates/`; BLOCK-LIST lines 1100–1107 unmarked). Java
Edition is the target. Sources: PrismarineJS minecraft-data 26.1 +
1.21.11 `blocks.json`/`items.json`/`recipes.json` (local
`~/workspace/minecraft-data-ref/`, read directly), Minecraft Wiki
"Copper Chest" (read 2026-12-26), sibling analyses `chest.md`,
`trapped_chest.md`, `copper_bars.md`, `copper_chain.md`, and the current
ZaCraftntion code cited inline. No state/tile/item ids are claimed —
allocation is the parent's serialised job; this file states counts only
(**192 states, 8 items**, plus entity-model texture sheets, §3.7).

## 0. Verdict in one paragraph

The copper chest is the wooden chest's container machine wearing the
copper weathering system, plus one consumer that defines it: the copper
golem empties it into nearby wooden/trapped chests. It is an 8-block
family (4 oxidation stages × waxed/unwaxed), each block repeating the
chest's 24-state layout (`facing` × `type` × `waterlogged`), so the
family is **192 states / 8 items**. Two rules make it more than a
reskin and both are identity, not decoration: (1) two copper chests of
*different* stages/wax merge into a large chest that takes the **least
oxidized** half's stage and is **unwaxed if either half is unwaxed** —
pairing mutates both blocks' identity, unlike any other chest; (2)
oxidation/wax/scrape transitions on one half of a large chest apply to
**both halves** (the `copper_chest` transform type), preserving
contents, facing, type, and waterlogged. Everything else — 27/54
slots, pairing algorithm, lid/GUI, spill, comparator fullness,
piston-immovable, piglin-guarded — is inherited from `chest.md`
unchanged, with a harder static row (3.0/6.0, stone-tier pickaxe gate
instead of axe/no-gate, stage map colours 15/44/56/55, harp instrument
instead of bass, copper sound type, not fuel). None of its substrates
exist: no block-entity store, no container GUI, no oxidation engine, no
use-on-block seam (wax/scrape), no copper ingot/honeycomb items, no
copper golem. Landing inert rows first would fake parity twice over
(container + weathering); land as a kind inside the chest wave plus a
member of the copper descriptor, or not at all. `--` held accordingly.

## 1. Minecraft spec

### 1.1 Identity and static properties

Eight blocks, dump-verified identical layout in 26.1 (blocks 1081–1088,
states 27095–27286) and 1.21.11 (blocks 1079–1086): `copper_chest`,
`exposed_`, `weathered_`, `oxidized_`, and the four `waxed_` twins.
Each is 24 states: `facing` ∈ {north, south, west, east} × `type` ∈
{single, left, right} × `waterlogged` — byte-identical shape to chest
(201) and trapped chest (470), so one kind-parameterised state helper
serves all three families (`chest.md` §1.1). Item stack 64, each stage
drops its own item (dump `drops` = own item id per block).

| Property | Value | vs wooden chest |
|---|---|---|
| Hardness / blast resistance | **3.0 / 6.0** | 2.5 / 2.5 — copper-cube row, not chest row |
| Tool | `mineable/pickaxe` + `needs_stone_tool`: stone/copper/iron/diamond/netherite pickaxe harvests (dump `harvestTools`); wooden/golden pickaxe and everything else drop **contents only** | axe-fastest, no gate, hand drops chest |
| Transparent / light | transparent, `filterLight` 0, emission 0, non-conductive | same |
| Shape | inset 14×14×14 box (1/16..15/16, 0..14/16), paired half flush to shared face `[verify double-half extents, as chest.md]` | same |
| Map colour | stage-keyed **15 / 44 / 56 / 55** (COLOR_ORANGE / TERRACOTTA_LIGHT_GRAY / WARPED_STEM / WARPED_NYLIUM), waxed = stage colour | 13 WOOD |
| Sound | `copper` sound type; dedicated open/close sounds, three variants (plain+exposed share, weathered, oxidized), volume 1.0 pitch 0.9–1.0 | wood + chest open/close |
| Note-block instrument | **harp** (default) | bass |
| Flammable / lava ignition | no / no | same |
| Fuel | **none** | 300 ticks — clone trap |
| Piston | immovable in Java (block entity), push reaction Block | same |
| Redstone | non-conductor, dust does not point at it; comparator reads fullness (chest formula) | same (trapped differs) |
| Waterlogging | yes, contained water is a source | same |
| Tags | `copper_chests`, `guarded_by_piglins` (opening/breaking angers piglins), `mineable/pickaxe`, `needs_stone_tool` | `guarded_by_piglins` only |
| Block entity | `minecraft:chest` — the *same* BE type as wooden chest | same |

Breaking times (Wiki): hand 15 s, wooden pickaxe 7.5 s (both no drop),
stone 1.15 s, copper 0.9 s, iron 0.75 s, diamond 0.6 s, netherite
0.5 s, golden 1.3 s (no drop). These reproduce from hardness 3.0 with
the harvestable rate `ceil(3.0·30/speed)` for stone+ pickaxes and the
no-drop rate for the rest — no mining-code change, but the row is
`ToolTag::Pickaxe`, tier Stone, `requires_correct_tool = true`, the
exact inverse of the wooden chest row. Cloning either the chest row
(axe, no gate, fuel 300, map 13, bass) or the copper-cube row
(opaque full cube, conducts, filterLight 15) is wrong on five-plus
axes each; §2 pins both traps.

### 1.2 Obtaining

- Crafting (dump-verified): **8 copper ingots ringed around 1 chest**
  → 1 `copper_chest` (unoxidized only; exposed/weathered/oxidized have
  no recipe — dump `recipes.json` returns null for all three, they are
  reached only by oxidation, scraping down is the reverse). Waxed
  twins: matching unwaxed chest + honeycomb, shapeless (dump-verified
  ×4). Note the ingredient is the wooden chest *item*, so this recipe
  cannot resolve until the chest wave lands its item, and copper ingot
  + honeycomb items do not exist yet either (§2).
- Copper golem creation: carved pumpkin/jack o'lantern placed last on a
  block of copper (any stage, waxed or not) replaces the copper block
  with a copper chest at the block's oxidation stage, **never waxed**
  even from a waxed block, facing matching the pumpkin; the golem
  spawns in the pumpkin's cell. If that chest lands beside a same-facing
  copper chest it merges immediately, including the stage/wax
  normalisation of §1.3. This is the family's signature producer and it
  is a mob-creation system, not a recipe.
- Natural generation: oxidized copper chest in abandoned camps
  (structure loot; Wiki flags the camp content as in-development for a
  later drop — treat generation as structure scope, `[verify]` against
  26.1 data before promising it).
- Mining: stone-tier pickaxe or better drops the chest item (stage/wax
  preserved) **and spills contents**; any other tool drops contents
  only — the chest itself is destroyed. Contents never ride inside the
  item (no shulker nesting). Explosion/creative/setblock spill follows
  the chest rules (`chest.md` §1.2).

### 1.3 Placement, pairing, and stage normalisation (identity)

Placement and the pairing algorithm are the wooden chest's: horizontal
facing, latch toward the placer; non-sneak placement merges with an
adjacent single same-facing chest (left neighbour tried before right),
sneak merges only with the clicked chest, different facing never
merges; breaking one half spills only that half and demotes the
survivor to single. Copper adds three deltas, all pinned:

1. **Cross-stage/wax merging.** Any two copper chests merge regardless
   of stage or wax. The resulting large chest takes the **least
   oxidized** half's stage for *both* halves, and is **waxed only if
   both halves were waxed** (unwaxed if either was). Pairing therefore
   rewrites the more-oxidized half's block identity — a free
   de-oxidation, and the reason a freshly crafted chest beside an
   oxidized one "cleans" it. Contents of both halves are preserved.
   Normal/trapped/copper never merge with each other (kind must match,
   as `chest.md`); stage/wax are *not* part of kind.
2. **Whole-pair weathering transitions.** Oxidation advancing, axe
   scrape (sneak-use, §1.5), honeycomb wax, axe wax-off, and lightning
   de-oxidation each apply to **both halves** of a large copper chest
   atomically (Wiki block-transformer `transform_type: copper_chest`,
   `update_from_neighbors: false` for chests). A large chest can never
   have halves at different stages after formation. Facing/type/
   waterlogged and both inventories survive every transition.
3. **Golem-created merge** obeys the same normalisation (§1.2).

### 1.4 Container behaviour (inherited)

27 slots single, 54 large; GUI rows left-half-then-right-half in Java;
cannot open with a conductive block above (glass/ice/slabs/stairs and
another copper chest above are fine — it is non-conductive); cat
sitting on top blocks opening; custom name from anvil-renamed item
labels the GUI (named half wins, northernmost/westernmost if both);
`lock` NBT supported. Hoppers/droppers insert and extract normally;
comparator reads fullness with the chest formula. All of this is
`chest.md` §1.4–1.6 verbatim — implement once, parameterise by kind.
The one consumer that is copper-only is §1.6.

### 1.5 Oxidation, wax, scrape

Standard copper weathering (shared engine, `copper_bars.md` §1.5 /
oxidation analysis): unwaxed chests random-tick through
unoxidized → exposed → weathered → oxidized with the 64/1125
pre-oxidation gate and Manhattan-4 neighbour scan (lone block ≈67 min
per stage on average; grouped blocks far slower — a large chest's two
halves count in each other's scan `[verify]`). Rain/water do not
accelerate; covering does not prevent. Honeycomb use waxes in place
(also craftable, §1.2); axe use while sneaking scrapes one stage (or
removes wax first) at 1 durability; lightning strips oxidation in
radius. Waxed chests never oxidize and are invisible to neighbours'
scans. Every transition preserves the block entity contents — this is
the first weathering family member whose identity swap must carry a
container payload, which is why the oxidation descriptor must swap
block identity *around* the BE, never recreate it.

### 1.6 Copper golem consumer (identity)

An empty-handed copper golem searches copper chests (any stage/wax)
within 32 blocks horizontal / 8 vertical `[verify exact box]`, opens
one, and takes up to **16 of the first item stack** it finds; it tries
up to 10 copper chests in sequence if empty, then carries the items to
nearby wooden/trapped chests (never copper, barrel, shulker, ender, or
hopper), depositing only into a chest that is empty or already holds
that item. This input/output asymmetry is the block's purpose: copper
chest = golem input buffer, wooden chest = sorted output. It needs the
golem mob, pathfinding, container-open-by-mob (lid animation, viewer
count, blocked-above rule), and item-carry state — none exist. Named
deferral, but the chest kind flag must distinguish copper from day one
or the golem wave forces a registry migration.

## 2. Current ZaCraftntion state and gaps

Absent entirely: `grep -rn chest crates/` is empty — no wooden, trapped,
ender, or copper chest states, items, tiles, or behaviour. The gaps
are therefore the chest wave's gaps plus the copper wave's gaps, plus
the two identity rules where they intersect:

1. **No block-entity store / container GUI / spill centralisation** —
   shared with chest/trapped/ender/barrel/dispenser (`chest.md` §2).
   Copper chest should be a `ChestKind::Copper{stage, waxed}` row in
   that machine, sharing the `minecraft:chest` BE type exactly as
   Java does — never a second store. Save format must persist stage/wax
   implicitly via block key (it does, if save v2 stores keys) and
   contents per half.
2. **No oxidation engine / copper descriptor** — stages are separate
   hand rows today (copper cubes 845–860, waxed 908–923) with no
   ageing, wax, scrape, or lightning (Marwan's 2026-12-26
   registration-first decision, recorded not faked). The chest family
   must join the explicit descriptor member set when it lands; ageing
   must preserve `facing/type/waterlogged` *and* the BE, and apply to
   both halves (§1.3 rule 2) — the descriptor's transition function
   needs a pair-aware hook no cube family required.
3. **Substring-arm trap, loaded** — `_ if key.contains("copper")` at
   `crates/zc-registry/src/builtin.rs:4121` already assigns blast 6.0,
   map 15, Metal sound, Stone tier, requires-correct-tool. For copper
   chest that is accidentally right on blast/tier/gate and wrong on
   map colour for 6 of 8 blocks (44/56/55 stages), sound group (no
   `SoundGroup::Copper` exists; Metal is the interim), and silent on
   everything chest-specific (transparency, filterLight 0, push Block,
   non-conduction, harp, no fuel). Worse, a naive `opaque_cube` row
   (the copper-cube template) inverts opacity/conduction/collision.
   Explicit per-stage arms ahead of the substring arm + pin tests,
   same prescription as `copper_bars.md`/`copper_chain.md`.
4. **No use-on-block seam** — wax (honeycomb), scrape/wax-off (axe +
   sneak), and open-GUI dispatch are all inexpressible; `try_place`
   hard-codes the lever toggle, no sneak-bypass. Scrape is sneak-gated
   specifically so a plain axe click opens the chest — the seam must
   carry sneak state or the two actions collide.
5. **Feedstock absent** — no `zc:copper_ingot`, no `zc:honeycomb`, no
   wooden chest item; raw copper dead-ends without smelting. Recipe
   (8 ingots + chest) and waxed recipes unresolvable until furnace +
   chest wave + honeycomb source land. Creative-only until then.
6. **No entity-model rendering or texture sheets** — hinged lid +
   latch inset model per stage (single/left/right sheets × 4 stages;
   waxed reuses stage art), none in the Faithful sparse clones
   (block textures only, verified — no `entity/chest/*`, no
   `*copper*chest*` file in f32/f64). Sourcing shared with
   chest/trapped/ender; 0 atlas tiles should be spent.
7. **No copper golem** — mob, creation ritual (§1.2), sorting AI
   (§1.6), statue oxidation all absent. The chest half of the ritual
   (copper block → chest at matching stage, unwaxed, merge-on-create)
   must be designed with the golem wave, not bolted on.
8. **Waterlogged half** — 96 of 192 states; full-vs-dry allocation is
   the shared append-only decision, full recommended (chest precedent).

## 3. Exact-parity plan (dependency-ordered)

1. **Chest machine first** (`chest.md` §3): BE store, container GUI,
   pairing solver, spill, lid model — kind-parameterised
   (`Normal | Trapped | Copper{stage, waxed}`) so copper is a row,
   not a fork. Pairing solver takes a kind-equality predicate where
   copper stage/wax compare equal, plus the §1.3 normalisation hook
   (least stage, wax = AND) applied to both halves on merge.
2. **Copper descriptor + oxidation engine** (shared wave): explicit
   member set replacing the substring arm; chest family registered
   with transition = identity swap preserving state bits + BE +
   partner half. Pin: contents survive oxidation/wax/scrape/lightning;
   large chest halves never diverge.
3. **Rows/items/recipes**: 192 states / 8 items / 0 atlas tiles;
   per-stage props arms (3.0/6.0, Pickaxe/Stone/gate, maps
   15/44/56/55, filterLight 0, push Block, non-conductive, harp, no
   fuel, `SoundGroup::Copper` when it exists); recipes 8 ingots +
   chest and 4× waxed shapeless once feedstock exists.
4. **Use seam**: open vs sneak-axe scrape vs honeycomb wax dispatch
   with sneak-bypass; whole-pair application; durability cost 1.
5. **Golem wave**: creation ritual chest-spawn (stage match, unwaxed,
   merge normalisation), sorting consumer (§1.6), statue cycle.
6. **Generation**: oxidized chest + camp loot with structures
   `[verify 26.1 camp status first]`.

`--` held until container + pairing normalisation + whole-pair
weathering + recipe work end-to-end in Survival; golem sorting and
camp generation are named deferrals the owner may or may not include
in `--`.

## 4. Owner questions

- Land copper chest inside the chest wave (recommended) or register
  inert rows early under registration-first, accepting a fake container
  that also cannot oxidize?
- Does `--` require the copper golem consumer, or is container +
  weathering parity enough with golem as named deferral?
- Waterlogged allocation: full 192 states now (recommended) vs 96 dry?
- Oxidation descriptor: does the pair-aware transition hook land with
  the first oxidation wave or wait until chests exist (risk: descriptor
  shape locks without its hardest member)?
