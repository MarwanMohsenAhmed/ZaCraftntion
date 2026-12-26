# deepslate — deep analysis and exact-parity plan

Status: studied. At analysis time the parent wave had landed the family
rows concurrently: `zc:deepslate` state 806, cobbled 807, polished 808,
bricks 809, tiles 810; tiles 332 (`deepslate_top`) / 333 (`deepslate`)
plus one tile per sibling. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki "Deepslate"
(accessed 2026-12-26), Faithful f32/f64 sparse clones, current
ZaCraftntion code.

## 0. Verdict in one paragraph

The static row is close — hardness 3.0, blast 6.0, opaque full cube,
map colour 59, dedicated `Deepslate` sound group, Faithful top/side
tiles in both packs, stack-64 item, and the defining drop rule already
landed (`p.drop = Some("zc:cobbled_deepslate")`, so mining pays cobbled
and only Silk Touch will pay the block itself) — but three things are
wrong or missing, and one of them is the block's whole reason to exist.
First, **the harvest gate is too strict**: the landed props require
`ToolTier::Stone`, but Minecraft accepts *any* pickaxe including wooden
and golden (dump `harvestTools` lists every pickaxe); a player who digs
down with a wooden pickaxe gets cobbled deepslate in Minecraft and
nothing here. The same Stone-tier error is on all four landed siblings
(cobbled/polished/bricks/tiles, all any-pickaxe in Minecraft). Second,
**axis is missing**: Minecraft deepslate has 3 states (`axis` x/y/z,
default y, clicked-face placement like logs); ours is one upright cube,
so lying deepslate — the ancient-city floor look — cannot be placed, and
the mesher has no rotated-side-tile path (shared hole with logs, basalt,
bone, hay, pillars). Third and biggest, **deepslate does not generate**:
it is not a decorative cube, it is the rock of the deep world — below
Y=0 it replaces stone entirely (gradual blend Y=8→0), it is the host
rock that decides whether an ore is the plain or deepslate variant, and
`zc-terrain` has no deepslate layer at all, so every deepslate ore
variant already landed is creative-only and the deep world is still
plain stone. Allocation to finish the block proper: **+2 states
(axis x/z, keeping 806 as axis=y), 0 tiles, 0 items**; the generation
layer is terrain work, not registry work.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:deepslate`, block + item, stack 64 | data (26.1 block 1123; 1.21.11 block 1121) |
| States | 3: `axis` x/y/z, default **y** | data (states 27923–27925 in 26.1) |
| Hardness / blast | 3.0 / 6.0 | data, both versions identical |
| Tool | pickaxe, **any tier** harvests (wooden/golden included) | data `harvestTools` = all 7 pickaxes |
| Opacity / emission | filterLight 15, emitLight 0, opaque full cube | data |
| Drop | cobbled deepslate; Silk Touch → itself; wrong tool → nothing | Wiki + data `drops` = cobbled item |
| Map colour | 59 (DEEPSLATE) `[verify vs generator]` | landed value, consistent with deepslate ores |
| Sound | dedicated deepslate sound type | Wiki |
| Flammability | non-flammable | Wiki |
| Instrument | bass drum `[verify]` | shared note-block field gap |

Mining times (Wiki): hand 15 s no drop, wooden 2.25 s, stone 1.15 s,
iron 0.75 s, diamond 0.6 s, golden 0.4 s — exactly twice stone's times,
which is the felt identity of deep mining.

### 1.2 Placement and orientation

Placed like a log: the axis follows the clicked face (top/bottom face →
axis y; east/west face → axis x; north/south face → axis z). The top
texture (`deepslate_top`) caps the two axis ends; the side texture wraps
the other four faces, rotated so its strata run along the axis.

### 1.3 Obtaining

- Mine with any pickaxe → cobbled deepslate. Silk Touch → deepslate.
- **Smelt cobbled deepslate → deepslate** (0.1 XP), the stone/cobblestone
  loop mirrored. No crafting recipe produces plain deepslate.
- Cobbled deepslate is the crafting feedstock: 4 cobbled → 4 polished
  (2×2), 4 polished → 4 bricks, 4 bricks → 4 tiles, each also via
  stonecutter at 1:1; cracked bricks/tiles by smelting; chiseled from
  2 polished slabs or stonecutter. Cobbled substitutes for cobblestone
  in stone-tool and furnace recipes (tag `stone_tool_materials` /
  `stone_crafting_materials` membership — exact recipe set `[verify]`,
  dispenser/piston-style exclusions apply as with blackstone).

### 1.4 Natural generation — the identity

- Deepslate is the majority solid block below Y=0 in the Overworld.
  Stone is gradually replaced from Y=8 down to Y=0 (noise-blended, not
  a clean line); at and below Y=0 the rock is deepslate (tuff blobs and
  ores excepted) down to bedrock.
- It is the **host rock** for ore variants: an ore feature replacing
  deepslate yields the deepslate ore variant, replacing stone yields the
  plain variant. This is why deepslate coal/copper exist despite coal
  and copper peaking above Y=0 (the Y=0–8 blend band), and why almost
  every diamond is deepslate diamond ore.
- Ancient cities are built largely of deepslate-family blocks; a furnace
  in one city-center template holds 24 deepslate.
- Infested deepslate (axis ×3, hardness 1.5, silverfish) generates in
  mountain biomes; reinforced deepslate (55/1200, unobtainable) frames
  ancient-city portals. Both are siblings, not this block.

## 2. Current ZaCraftntion behaviour

- Registry: single state 806, `opaque_cube(..., 3.0, ToolTag::Pickaxe)`;
  props arm sets blast 6.0, map 59, `SoundGroup::Deepslate`,
  `tool_tier = Stone`, `requires_correct_tool = true`,
  `drop = cobbled_deepslate`. Siblings 807–810 at hardness 3.5 with the
  same Stone-tier gate.
- Meshing: tile arm maps Up/Down → `DEEPSLATE_TOP` (332), sides →
  `DEEPSLATE` (333); Faithful tiles bundled for both packs. Correct for
  axis=y only.
- Items: block items for all five family members. No recipes mention
  cobbled/polished/bricks/tiles; no smelting (no furnace).
- Terrain: **no deepslate layer**. `zc-terrain` fills the deep world
  with stone; deepslate ores (gold/iron/coal/lapis/diamond/redstone/
  emerald/copper) exist as rows but generate nowhere — the exact
  inversion the lapis analysis warned about (a Y<0 emission hack would
  invert plain/deepslate ratios; the honest fix is the host-rock layer).
- No axis placement arm for deepslate (log arm exists and is generic by
  clicked face, but deepslate is not in the log descriptor), no
  side-tile UV rotation anywhere in the mesher.
- No Silk Touch, so the self-drop path is unreachable; cobbled drop is
  the only survival route and it is currently gated behind stone tier.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | No generation layer: deep world is stone, deepslate + all deepslate ores survival-unobtainable | **Identity** | Terrain wave |
| 2 | Harvest gate Stone tier vs Minecraft any-pickaxe (wooden/golden get nothing); same error on cobbled/polished/bricks/tiles | High, data bug | XS |
| 3 | Axis x/z states + clicked-face placement missing; lying deepslate impossible | High | S (+2 states) |
| 4 | Side-tile UV rotation absent (strata direction on lying axis) — shared with logs/basalt/bone/hay/pillars | Medium | Shared mesher wave |
| 5 | Smelting cobbled → deepslate (0.1 XP) absent; no furnace | Medium | Furnace wave |
| 6 | Family crafting absent: 4 cobbled→4 polished, 4 polished→4 bricks, 4 bricks→4 tiles (all 2×2, `needs_table: false`), stonecutter 1:1 ladder | Medium | XS recipes now |
| 7 | Cobbled-as-cobblestone substitution (stone tools, furnace) absent; needs tag-shaped `any_of` with pinned exclusions | Medium | S |
| 8 | Silk Touch self-drop absent (shared enchantment system) | Medium | Shared |
| 9 | Family shapes absent: stairs/slab/wall ×4 tiers, chiseled, cracked bricks/tiles | Deferred | Geometry + furnace |
| 10 | Infested deepslate + silverfish, reinforced deepslate, ancient cities | Deferred | Structures/mobs |
| 11 | Instrument field absent (bass drum); zero pin tests name deepslate props | Low | XS pins |

Clone traps pinned: deepslate hardness 3.0 but cobbled/polished/bricks/
tiles 3.5 (do not unify); mining pays cobbled, never itself without
Silk; the blend band is Y=8→0 noise, not a hard Y=0 cliff and not
Y=0→−8 (that was a pre-release snapshot); deepslate ores must come from
host-rock replacement, never from a depth-band ore table.

## 4. Plan (dependency order)

1. **XS data pass (now):** drop the gate to any-pickaxe
   (`ToolTier::Wood`) on deepslate + cobbled/polished/bricks/tiles;
   add the three 2×2 family recipes; pin tests for hardness split
   3.0/3.5, gate, drop, map 59. Owning crates: `zc-registry`,
   `zc-items`.
2. **Axis states:** append axis=x and axis=z keeping 806 as axis=y
   (append-only, item/default unchanged); reuse the log clicked-face
   placement logic via a small shared axis helper rather than joining
   the wood descriptor; tile arm selects cap tile on axis ends.
   Lying side strata stay unrotated until step 4 — label as known
   approximation, same decision as basalt/bone. Owning: `zc-registry`,
   `zc-sim`, `zc-meshing`.
3. **Generation layer (the identity):** in `zc-terrain`, rock selection
   becomes host-rock based: stone above the blend, noise-blended
   stone/deepslate Y=8→0, deepslate below Y=0 to bedrock; ore features
   then pick plain vs deepslate variant by the host cell they replace.
   This single change makes every landed deepslate ore survival-real
   and fixes plain/deepslate ratios by construction. Needs the ore
   batch parameters from the ore analyses, not invented bands.
   Owning: `zc-terrain`.
4. **UV rotation primitive** in the mesher (shared: lying logs, basalt,
   bone, hay, pillars, glazed terracotta patterns, deepslate strata).
5. **Furnace wave:** smelt cobbled → deepslate 0.1 XP; cracked
   bricks/tiles smelting; stonecutter ladder when that block lands.
6. **Substitution tags:** cobbled deepslate joins stone-tool/furnace
   `any_of` groups with the exclusion list pinned by test.
7. **Later:** family shapes with connection geometry, chiseled,
   infested + silverfish, reinforced + ancient cities, Silk Touch.

## 5. Owner questions

- `--` criteria: recommended held until generation layer + any-pickaxe
  gate + axis land; the cube row alone is an unobtainable block.
- Blend-band noise: exact Mojang density function vs a seeded
  approximation with the same Y=8→0 envelope — approximation is
  visually indistinguishable but changes ore-variant ratios at the
  margins; owner's call when the terrain wave is briefed.
- Axis landing with unrotated side UVs as labelled approximation vs
  waiting for the shared UV-rotation wave (same open question as
  basalt/bone/hay — decide once for the family).
