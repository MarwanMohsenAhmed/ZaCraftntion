# Exposed Copper Bulb — deep analysis

Block: `minecraft:exposed_copper_bulb`, stage 1 (of 4) of the
8-block copper-bulb oxidation/waxing family. The family system
analysis is in `copper_bulb.md` and is **not** re-derived here;
this file pins the exposed-stage deltas and the traps specific
to landing this row. ZaCraftntion: **absent entirely** — no
state, item, tile, recipe, or behaviour arm names any bulb
(grep `bulb` in `crates/` hits only a lighting test fixture).
Allocation, counts only, no ids claimed: **4 states / 1 item /
4 tiles** for this block; family total 32 states / 8 items /
16 tiles (waxed variants alias unwaxed tiles). Faithful tiles
verified present in both local clones:
`exposed_copper_bulb{,_lit,_powered,_lit_powered}.png`, f32 +
f64, single-frame.

## 1. Minecraft spec — exposed deltas (dump-verified)

Dump-verified identical rows in 26.1 (block 1074, states
27067–27070, default 27070) and 1.21.11 (block 1072, states
26865–26868): hardness 3.0, blast 6.0, stack 64,
`filterLight` 15 (opaque cube, full collision, suffocates),
material `incorrect_for_wooden_tool` with stone-tier pickaxe
harvest gate (golden excluded — clone trap), drops itself,
4 states `lit` × `powered`, default both false. Everything
else matches `copper_bulb.md`: rising-edge toggle with `lit`
persisting unpowered, instant in the neighbour update,
non-conductive despite opacity, comparator reads `lit` as
15/0, powered-dot texture, piston Normal, placed unlit.

Exposed-specific values:

- **Lit emission 12** (family ramp 15/12/8/4). The dump's
  `emitLight: 0` is the unlit default state, not the block —
  reading it as "emits nothing" is the data trap; emission is
  per-state and only the two `lit=true` states carry 12.
  Comparator output is still 15 while lit: it reads the bit,
  not the brightness, so a dimmer bulb is not a weaker signal.
- **Map colour 44 TERRACOTTA_LIGHT_GRAY** (family 15/44/56/55).
- **Recipe**: 3 **exposed** blocks of copper (same stage and
  same waxed state; cut/chiseled do not substitute) + 1 blaze
  rod + 1 redstone dust → 4 exposed bulbs, table required.
  Waxed twin: 3 waxed exposed copper blocks → 4 waxed exposed
  bulbs, or shapeless honeycomb waxing of this block.
- **Oxidation position**: unwaxed, it is both a product
  (copper bulb ages into it, `lit`/`powered` preserved, so a
  lit bulb visibly dims 15→12) and a feedstock (ages on to
  weathered, 12→8). Axe scrape steps it back to unoxidized
  (wax removed first on the waxed twin), bits preserved.
  Trial chambers generate lit waxed bulbs at random stages,
  exposed included.

## 2. Current ZaCraftntion behaviour

- **Absent**, with its recipe ingredient present:
  `zc:exposed_copper` and `zc:waxed_exposed_copper` landed as
  static cubes (waxed family states 908–923), so both recipe
  variants have their copper input in-tree. Blaze rod and
  honeycomb items do not exist; redstone dust does.
- **Substring props trap, live**: `builtin.rs:4121`
  `_ if key.contains("copper")` precedes the waxed-stage arms
  at ~4285. A naively added `zc:exposed_copper_bulb` key is
  captured by the substring arm: blast 6.0 and stone-tier gate
  happen to be right, but map colour 15 (should be 44) and
  `SoundGroup::Metal` (should be the dedicated bulb group) are
  wrong, and the explicit waxed-exposed arm (map 44) sits
  *after* the substring arm, so appending the bulb key there
  would never execute — match arms are first-match. The bulb
  needs an explicit arm placed ahead of the substring arm, or
  the copper descriptor/member-set fix several analyses have
  already recommended; pin with a map-colour test.
- **No toggle host**: behaviour is schedule-only
  (`neighbor_changed` returns `ScheduleRequest`s), so the
  instant rising-edge flip has no seam; a delay-1 step can
  swallow 1-tick pulses entirely. The redstone lamp arm
  (states 23/24) is level-triggered — the inverse semantics —
  and must not be cloned. `is_lamp_powered` is the right input
  query, inherited caveats included (lever strong-powers all
  directions, wire pointing).
- **Conductor derivation would relay**: conductivity is
  derived from opaque full cube (lamp/piston/command
  hard-excluded); a bulb row would conduct like stone, which
  Minecraft forbids. Needs the explicit non-conductor set —
  and the pending lamp-conductivity fix must not sweep it in.
- **No oxidation/wax/scrape**: landed copper stages are static
  rows; no random-tick weathering dispatch, no honeycomb/axe
  use-on-block seam (axe strip is viewer-side, logs only,
  Creative-broken), no lightning. Exposed is unreachable by
  ageing and cannot age onward — creative/recipe-only stage.
- **No comparator/observer**: the `lit`-bit analog read (15
  despite emission 12) and powered-edge observation have no
  channel or block.

## 3. Gap table

| # | Aspect | Minecraft | ZaCraftntion | Severity |
|---|--------|-----------|--------------|----------|
| 1 | Existence | 4 states, lit emission 12 | absent | H |
| 2 | Toggle | instant rising-edge flip, persists | no arm; schedule-only seam | H |
| 3 | Oxidation | ages in/out, bits preserved, dims | static stages, no weathering | H |
| 4 | Props row | map 44, bulb sound, stone gate | substring arm gives map 15/Metal | M |
| 5 | Conductivity | non-conductive opaque cube | opaque ⇒ conducts | M |
| 6 | Recipe | 3 exposed copper + rod + dust → 4 | copper present; blaze rod absent | M |
| 7 | Wax/scrape | honeycomb wax, axe step-back | no items/seam | M |
| 8 | Comparator | 15 lit (not 12) / 0 unlit | no analog channel | M |

## 4. Implementation plan (dependency-ordered)

1. **Family descriptor rows** per `copper_bulb.md` §4.1 — all
   8 blocks together, never exposed alone; exposed row:
   emission 12 on lit states only, map 44, hardness 3.0,
   blast 6.0, stone-tier pickaxe gate, drop self from all
   4 states. Explicit props arm **ahead of** the
   `contains("copper")` substring arm (or the descriptor
   member-set replacing it), with pin tests for map 44,
   emission matrix, and golden-pickaxe no-drop.
2. **Tiles**: 4 exposed Faithful tiles; waxed exposed aliases
   them. Family 16 tiles total.
3. **Edge behaviour** on the immediate neighbour-update seam
   (`powered` := input; rising edge flips `lit`); delay-1
   interim only if labelled an approximation with the
   swallowed-pulse case named.
4. **Non-conductor exclusion** with lamp/bulb both-direction
   pin tests in the same commit.
5. **Items + recipes**: 8 items; 8 stage/wax-matched recipes
   once `zc:blaze_rod` exists, waxing once `zc:honeycomb`
   exists; creative-only until then, stated not faked.
6. **Shared copper oxidation wave**: weathering dispatch
   preserving `lit`/`powered`; acceptance test is the lit
   bulb dimming 15→12→8→4 across stages without toggling,
   exposed as the middle step. Axe scrape/honeycomb via the
   use-on-block seam.
7. **Comparator/observer** consumers with the analog channel;
   pin comparator 15 at exposed stage explicitly (emission
   12 must not leak into the signal).

## 5. Owner questions

- Same as `copper_bulb.md` §5: land rows before the
  immediate-update seam or hold as its proving case;
  creative-only ahead of blaze rod/honeycomb; `--` after
  edge toggle + oxidation + wax/scrape + comparator.
- Exposed-specific: none beyond confirming the family lands
  as one descriptor wave — a single-stage landing would strand
  the oxidation chain mid-ramp.
