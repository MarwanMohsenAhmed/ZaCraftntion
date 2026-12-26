# Jukebox — deep analysis

Block: `minecraft:jukebox`. ZaCraftntion: **absent entirely** — no
state, item, tile, recipe, or behaviour arm names it
(`grep -rin jukebox crates/` is empty; `docs/blocks/BLOCK-LIST.md`
line 302 lists it unmarked). Allocation needed, counts only, no
ids claimed: **2 states / 1 item / 2 tiles** for the block, plus
**21 music-disc items** and one block entity. Faithful tiles
verified present in both local clones (`jukebox_top.png`,
`jukebox_side.png`, f32 + f64); the bottom face reuses the side
tile in vanilla's model `[verify]`.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **2 states**: `has_record` (bool), default `false`. The state
  bit is only a render/observer hint — *which* disc is inside
  lives in the block entity, so two jukeboxes in the same state
  can hold different discs and give different comparator output.
  (Newer snapshots reportedly add a `playlist_mode` property;
  the 26.1 dump pinned here has only `has_record` — do not
  allocate for the snapshot property until the target version
  moves `[verify]`.)
- **Static row**: hardness 2.0, blast resistance 6.0, stack 64,
  `filterLight` 15 (fully opaque cube, full collision,
  suffocates, spawnable top), emission 0, drops itself. Dump:
  26.1 block 283, states 6963–6964; 1.21.11 block 282, states
  6762–6763. Identical rows in both versions.
- **Tool**: axe-fastest (`mineable/axe`), **no harvest gate** —
  hand mining still drops the block (and the disc, below).
  Breaking times (JE): hand 3.0 s, wooden axe 1.5 s, stone
  0.75 s, iron 0.5 s, diamond 0.4 s, netherite 0.35 s, golden
  0.75 s `[verify]` exact tick table.
- **Insert / eject identity**: using a music disc on an empty
  jukebox consumes one disc (not in Creative), sets
  `has_record=true`, stores the disc in the block entity, and
  starts playback immediately. Using an empty hand (or any
  non-disc item `[verify]` sneak rules) on a loaded jukebox
  ejects the disc as a dropped item with a small pop-out
  velocity and stops playback. Inserting into an occupied
  jukebox does nothing — no swap.
- **Playback**: the track plays once, positional, audible to
  roughly 64 blocks with distance attenuation, mono source at
  the block centre. When the track ends the disc **stays
  inserted** (`has_record` remains true) but playback stops —
  there is no auto-replay or loop in 26.1; looping is a
  hopper-automation trick (extract + reinsert). Track lengths
  are per-disc data (about 1:11 for `11` up to about 5:45 for
  `blocks`); exact per-disc durations and the playback-end
  tick must come from the jukebox-song data registry, not be
  guessed `[verify]`.
- **Redstone source while playing**: a jukebox that is
  actively playing emits signal strength **15** to adjacent
  wire/repeaters/components. The signal drops when the track
  ends or the disc is ejected. This is a *playing* signal, not
  a *loaded* signal — conflating the two is the classic bug:
  a finished-but-loaded jukebox powers nothing directly.
- **Comparator read**: a comparator reading the jukebox
  outputs a per-disc analog strength **1–15 while a disc is
  stored, even after playback has ended**, and 0 when empty.
  The mapping is fixed per disc (13→1, cat→2, blocks→3,
  chirp→4, far→5, mall→6, mellohi→7, stal→8, strad→9,
  ward→10, 11→11, wait→12, otherside→13, pigstep→14,
  relic→15 in the classic table); newer discs (5, creator,
  creator_music_box, precipice, lava_chicken, tears) share
  the 1–15 range, so values collide — the exact current table
  must be pinned from data before implementation `[verify]`,
  not extended by guessing the next integer.
- **Hopper automation**: a hopper above can insert a disc
  (starting playback), a hopper below can extract the disc
  (stopping playback). This is the only vanilla looping
  mechanism and makes the jukebox a one-slot container for
  automation purposes, with insert/eject side rules.
- **Breaking**: mining drops the jukebox item **and** the
  stored disc as separate item drops. Explosion likewise
  spills the disc `[verify]` decay rules. Piston push/pull is
  normal and the disc travels inside the block entity —
  playback continues after a piston move `[verify]`.
- **Mob consumers**: parrots within range dance while a disc
  plays; an allay that hears a jukebox while holding / given
  an amethyst shard duplicates (with cooldown). Both key off
  the *playing* state, not mere loading.
- **Particles**: coloured note particles rise from the top
  face while playing.
- **Recipe**: shaped, crafting table — 8 planks of any species
  (mixed species allowed, `#planks` tag incl. bamboo and
  crimson/warped) surrounding 1 diamond in the centre →
  1 jukebox. The note block is the same ring with redstone
  dust in the centre; the two recipes must not collide.
- **Fuel / fire**: wooden block — furnace fuel 300 ticks
  (1.5 items) `[verify]`, flammable like planks
  (ignite/burn `[verify]` exact values, do not clone planks
  blindly), catches fire from lava `[verify]`.
- **Map colour / instrument / sound**: map colour `[verify]`
  (brown family; pin from data, do not clone note block),
  note-block instrument bass `[verify]`, dedicated `jukebox`
  sound type for break/place/step/hit/fall. Disc insert/eject
  have no dedicated block sound beyond playback start/stop
  `[verify]`.
- **Generation**: none in terrain; village houses can contain
  a jukebox `[verify]` structure loot/placement. Discs
  themselves come from dungeon/stronghold/ancient-city/trial
  loot, creeper-killed-by-skeleton drops, disc fragments
  (disc `5`), and similar — none of which exist here yet.
- **Disc items**: 21 in the 26.1 dump — 13, cat, blocks,
  chirp, creator, creator_music_box, far, lava_chicken, mall,
  mellohi, stal, strad, ward, 11, wait, otherside, relic, 5,
  pigstep, precipice, tears (names as listed in the items dump
  including ordering; count pinned at implementation from the
  dump, not from memory). Stack size 1, rarity varies
  (common/uncommon/rare/epic by disc `[verify]`).

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:jukebox` in `crates/zc-registry/src/builtin.rs`,
  `crates/zc-items`, tiles, or behaviour. No music-disc items
  exist at all.
- **Nearest relative, note block** (state 603): inert single
  state, no instrument field, no audio. It proves the
  top/side-tile cube pattern but none of the jukebox identity:
  no stored item, no playback clock, no analog output.
- **No block-entity store**: nothing in `zc-world`/`zc-save`
  can hold "which disc is in this cell", so even the
  `has_record` bit would be a lie — ejecting could not return
  the same disc, and save/load would silently eat it. The
  command-block text map in the viewer example is the only
  per-position side table and is not a BE system.
- **No use-on-block seam**: `try_place` hard-codes the lever
  toggle; there is no general "use held item on block" path
  for insert/eject, and no sneak-bypass rule to hang it on.
- **No audio engine**: no crate plays positional sound; the
  `SoundGroup` enum is data only. Mojang's disc recordings
  must **not** be bundled (licensing) — playback needs
  original/licensed tracks or a silent-but-timed placeholder,
  an owner decision shared with the note block.
- **No comparator / analog channel**: redstone has no
  comparator block and no per-block analog-output query, so
  the 1–15 disc readout cannot be expressed. The playing→15
  direct signal also has no home: behaviour has no
  "this cell is a timed power source" concept beyond
  lever/torch/redstone-block arms.
- **Recipe ingredients partly exist**: planks (all species)
  and `zc:diamond` item exist, so the crafting row is
  landable once shaped/tag recipes support the ring pattern;
  the note-block recipe collision must be checked then.
- **No hopper, parrot, allay, or particle system** — every
  consumer of the playing state is absent.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Block row | 2 states, 2.0/6.0, axe, opaque | absent | XS to land |
| Stored disc | block entity, survives save/piston | no BE store | **identity blocker** |
| Insert/eject | use-on-block, pop-out drop | no use seam | **identity blocker** |
| Playback | timed positional track, ends loaded | no audio engine | **identity blocker** |
| Playing signal | 15 while playing only | no timed source | high |
| Comparator | per-disc 1–15 while stored | no comparator/analog | high |
| Disc items | 21, stack 1 | absent | high |
| Hopper insert/extract | side rules, looping | no hopper | medium |
| Break spill | block + disc drop | no container spill | medium |
| Parrot/allay | dance / duplicate on playing | no such mobs | medium |
| Particles | note particles while playing | no particle system | low |
| Recipe | 8 planks + diamond ring | ingredients exist, pattern pending | low |
| Fuel/flammability/map/instrument | pinned data | unrecorded `[verify]` | low |

## 4. Dependency-ordered plan

1. **XS row + recipe** (`zc-registry`, `zc-meshing` tiles,
   `zc-items`): 2 states (`has_record` false/true), top/side
   Faithful tiles, axe tool, no gate, self-drop, ring recipe
   once shaped recipes land. Label creative-only/inert until
   step 2 — an inert jukebox that eats discs would be worse
   than none, so insert must not be faked before the BE.
2. **Block-entity-lite store** (`zc-world` + `zc-save` v2):
   per-position payload (disc item id + playback start tick),
   shared with chest/dispenser/furnace/sign. Save format must
   round-trip the disc; piston move carries the payload.
3. **Use-on-block seam** (`zc-sim`): insert (consume outside
   Creative, start clock), eject (pop-out item drop), occupied
   refusal, sneak-bypass. Proving case alongside axe-strip
   and door toggle.
4. **Playback clock + playing signal** (`zc-behavior`):
   per-disc duration table from data, playing→15 source arm,
   end-of-track transition that keeps `has_record=true`,
   observer-visible state flips on insert/eject only.
5. **Comparator + analog query** (`zc-behavior`): per-disc
   1–15 table pinned from data, read while stored regardless
   of playing.
6. **Audio** (new crate or `zc-render` side): positional
   playback with 64-block attenuation; track content is an
   owner/licensing decision — original compositions or
   user-supplied files, never bundled Mojang recordings.
   Silent timed placeholder is acceptable interim if labelled.
7. **Consumers**: hopper side rules, container spill on
   break/explosion, note particles, parrot dance, allay
   duplication — each with its own system wave.

## 5. Owner questions

- Land the inert row + recipe now (creative decoration,
  disc insert refused) or hold until BE + use seam land
  together? Recommendation: hold insert, land row only if
  labelled inert.
- Audio content: original tracks, user-supplied files, or
  silent placeholder? (Licensing forbids bundling Mojang
  disc recordings; same question as note-block samples.)
- `--` criteria: recommended held until insert/eject +
  playback clock + playing signal + comparator readout +
  save round-trip all land; hopper/parrot/allay may trail.
