# tinted_glass — deep analysis

## 1. Minecraft spec (Java)

Dump-verified identical in 26.1 (block id 999, single state 24688)
and 1.21.11 (block id 997, state 24486):

- **1 state**, no properties, stack 64, full-cube collision,
  hardness 0.3, blast resistance 0.3, no effective tool (every
  tool and bare hand break it at the same speed, 9 ticks / 0.45 s
  by hand), no harvest gate.
- **Identity: `filterLight 15` with a see-through model.** It is
  the only glass that blocks light completely — sky light and
  block light both stop dead, exactly like an opaque cube — while
  the player can still see through it. Clear and stained glass
  are `filterLight 0`; tinted glass is their exact inverse on the
  light axis. Emission 0. This is what makes dark rooms / mob
  farms with viewing windows possible: the room behind it stays
  at light 0 in full daylight.
- **Drop: itself, always** (dump `drops: [196]`, item 196 =
  tinted_glass). Unique among glass: clear/stained glass drop
  nothing without Silk Touch; tinted glass drops itself even
  broken bare-handed. Explosion drop follows the normal
  decay rule [verify always-drop is not special-cased].
- Render: **translucent blended**, dark grey tint over the whole
  face (not just a frame). Faithful tile verified in both f32
  (32×32) and f64 (64×64) clones, single frame, no `.mcmeta`:
  alpha is 110/255 over the pane area (900 of 1024 texels at
  32x) and 200/255 on the border/streaks — i.e. the pane area
  is *below* the 0.5 alpha-test threshold. Faces between two
  tinted glass blocks are culled (same-block rule, like stained
  glass); faces against any other block, including clear/stained
  glass, are drawn.
- **Beacon beam: blocked.** A tinted glass block above a beacon
  stops the beam entirely (it does not tint it — that is stained
  glass's job; tinted glass is the beam *off switch*).
- **Daylight detector:** reads darkness through it (consequence
  of filterLight 15) [verify detector uses sky-light channel
  directly].
- Map colour: COLOR_BLACK family (29 in our table) [verify
  against map-colour table at landing]. Sound: glass.
  Note-block instrument: hat (glass family) [verify — no
  instrument field exists yet].
- Redstone: **non-conductor** despite being light-opaque;
  pistons push it normally, slime/honey stick normally.
  Not flammable, not fuel, push reaction normal.
- Mobs: cannot spawn on it (transparent surface rule), and
  cannot see through it for line-of-sight targeting (glass
  family behaviour — sight-opaque even though players see
  through) [verify LOS rule is family-wide, not tinted-only].
  Endermen cannot pick it up. No suffocation inside it
  (transparent block).
- Recipe (dump-verified shaped): **4 amethyst shards + 1 glass
  → 2 tinted glass**, shards in the plus positions (N/S/E/W of
  the glass), corners empty. No pane variant exists — tinted
  glass cannot be made into panes (negative pinned; do not
  invent one in the pane wave).
- Generation: none natural. Crafting only, and the shard supply
  chain (geodes → budding amethyst → clusters → shards) is the
  real source gate. No other consumer recipes.

## 2. ZaCraftntion today

- **Absent entirely:** no state, item, tile, or recipe.
  (`zc:tinted_glass` appears only as a synthetic fixture name in
  `crates/zc-lighting/tests/lighting_tests.rs:1161`, opacity 4 —
  a test prop, not the block; do not mistake it for a row.)
- The two obvious templates are both traps:
  - `glass_def` (`builtin.rs:1875`, used by clear glass and all
    16 stained colours) sets **opacity 0** and
    `RenderLayer::Cutout`. Cloning it inverts the identity:
    light would pour through (filterLight 0), and with the
    cutout alpha test at `>= 0.5` (`atlas.rs:349`) the pane
    area (alpha 110/255 ≈ 0.43) would be discarded entirely —
    it would render as a bare frame, visually clear glass.
    The stained-glass props arm also sets `drop = None`
    (silk-only), which is wrong here: tinted drops itself.
  - `emissive_cube` / opaque-cube hosts get opacity 15 right
    but set `face_occlusion: ALL` + `RenderLayer::Opaque`:
    neighbours' faces against it would be culled (invisible
    wall backing), it would render as a solid dark cube, and
    `is_redstone_conductor` (`redstone.rs:49`, full cube +
    collision + Opaque layer) would wrongly make it conduct.
- The correct row is a combination no existing host expresses:
  **opacity 15 + `face_occlusion: NONE` + `RenderLayer::Translucent`
  + FullCube + collision**. Each piece is individually supported:
  - Lighting transfer cost is `max(1, opacity)`
    (`transfer.rs:64,99`), so opacity 15 stops both channels
    dead, and the sky-straight-down special case already
    requires `opacity == 0`, so a tinted skylight correctly
    darkens the room below. No lighting change needed.
  - Mesher culling for Cutout/Translucent is
    `!n_occ && neighbor_id != block_id` (`mesher.rs:412`):
    same-block faces cull, faces against clear/stained glass
    draw — exactly Minecraft's rule, for free. With
    `face_occlusion: NONE`, opaque neighbours still draw their
    faces against it.
  - Conductor derivation keys on the Opaque layer, so a
    Translucent tinted glass is automatically a non-conductor.
    Correct by construction — but only if the layer is right.
  - `apply_minecraft_props` defaults `sight_opaque =
    opacity == 15` (`builtin.rs:3159`), which gives the
    correct mob-LOS behaviour with no arm. But the same
    default sets `spawn_surface = true` for a colliding full
    cube — wrong: mobs must not spawn on it. The props arm
    must explicitly clear `spawn_surface` (clear/stained arms
    already do; a new arm must too).
- Drop: schema default `drop = Some(key)` is already correct
  (self-drop); the arm must simply *not* copy the stained
  arm's `drop = None`.
- Recipe feedstock: glass item exists; **amethyst shard item
  does not** (`amethyst_block`/`budding_amethyst` rows exist,
  states 815/816, but no shard, no cluster, no geode). The
  recipe cannot resolve until the amethyst family lands its
  shard item; shaped-plus pattern also rides the counts-only
  recipe approximation until grid UI.
- No beacon, no daylight detector, no Silk Touch — the beam
  block and detector darkness are consumers that arrive with
  those systems; the opacity-15 row is what they will read.
- Translucent-cube rendering: stained glass landed as Cutout
  in wave 33, so tinted glass would be the first true
  Translucent cube; per-section buffer with no per-face sort.
  Overlapping tinted faces + water behind glass need a visual
  check on Vega (same open question as stained glass).

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| State/item/tile | 1 / 1 / 1 | absent | S (mechanical) |
| Light blocking (filterLight 15) | total, both channels | lighting engine ready; row absent | identity |
| See-through dark tint | blended alpha 110/200 | Cutout template would discard pane area | H (clone trap) |
| Self-drop without Silk | yes, unique in glass family | schema default correct; stained arm trap | S |
| Same-block face cull | yes | mesher rule already exact | — |
| Redstone non-conductor | yes despite opacity 15 | automatic iff Translucent layer | S (clone trap) |
| Spawn-proof top | yes | default would allow spawns; arm must clear | S |
| Mob sight opaque | yes | derived from opacity 15, automatic | — |
| Recipe 4 shards + glass → 2 | shaped plus | shard item absent, counts-only recipes | M |
| Beacon beam block | stops beam | no beacon | consumer |
| Daylight detector darkness | reads 0 | no detector | consumer |
| Map colour / instrument | black 29 / hat [verify] | unset / no field | S |

## 4. Plan (dependency order)

1. Row: append 1 state, custom def (not `glass_def`, not
   opaque host): hardness 0.3, opacity **15**, emission 0,
   `face_occlusion: NONE`, `RenderLayer::Translucent`,
   FullCube, collision, tool None. Props arm: blast 0.3,
   map 29 [verify], Glass sound, `spawn_surface = false`,
   drop left as schema self-drop, sight-opaque left derived.
   Pin tests: light 15 → 0 across it on both channels
   (including straight-down skylight), conductor false,
   spawn_surface false, drop self, same-block face cull.
2. Tile: copy Faithful `tinted_glass.png` into both packs
   (verified f32+f64, single frame — no strip cropping).
   1 atlas tile.
3. Item: stack-64 block item.
4. Visual verification on Vega: dark tint at alpha 110,
   two-layer wall darkening, water/glass overlap sorting,
   Marwan's screenshot verdict. (Also settles whether stained
   glass should move Cutout → Translucent.)
5. Recipe when amethyst shard item lands (cluster family):
   4 shards + 1 glass → 2, counts-approximated until shaped
   grid; label creative-only until then.
6. Consumers later: beacon beam stop, daylight detector —
   both read the opacity-15 row; no extra field needed
   [verify beacon checks light opacity vs a block tag].

## 5. Architecture notes

- This block is the proof that **light opacity, face
  occlusion, render layer, sight opacity, and spawn surface
  are five independent axes** — tinted glass is the one row
  that splits all of them (15 / NONE / Translucent / opaque /
  no-spawn). The schema already carries them separately;
  the risk is purely template cloning. A named
  `tinted_glass_def` with a comment pinning the split is
  cheaper than a descriptor field.
- `--` criteria: row + tile + item + light/conductor/spawn/
  drop pins + visual verdict could earn it under a
  cube-family criterion, with recipe/beacon/detector as named
  deferrals — but the recipe is the only survival source, so
  holding `--` until the shard chain lands is the stricter
  reading. Owner call, as with other families.

## 6. Owner questions

1. Land now creative-only (recipe waits on amethyst shard),
   or with the amethyst cluster family?
2. `--` after row + pins + visual verdict, or hold for the
   shard recipe chain?
3. Move stained glass to Translucent in the same wave if the
   Vega check shows tinted blending looks right?
