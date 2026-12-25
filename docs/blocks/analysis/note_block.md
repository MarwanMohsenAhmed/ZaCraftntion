# note_block — deep analysis and exact-parity plan

Status: studied; inert single-state cube landed in wave 20
(`125281c`, state 603). Java Edition is the target unless stated.
Sources: Minecraft Wiki "Note Block" (accessed 2026-12-25), the
wave-20 report `docs/blocks/reports/wave-20-sandstone-note.md`, and
the current ZaCraftntion code cited inline. HEAD at analysis time:
`9186b24`, with concurrent uncommitted parent work in the tree
(wool/plants) that this analysis does not touch.

## 0. Verdict in one paragraph

**The cube is present; the instrument is not.** State 603 is an
opaque full cube with the right hardness/blast (0.8/0.8), axe
efficiency without a harvest gate, wood sound group, self-drop,
stack-64 item, Faithful tile 141 in both packs, and the correct
8-planks + 1-redstone recipe. But Minecraft's note block is a
**1,350-state** block (`instrument` × `note` × `powered`), and
ZaCraftntion has exactly one of those states, inert: no tuning, no
attack playback, no redstone edge detection, no instrument
selection, no sound, no particle, no game event. Two static data
errors ride along: map colour is **10** where Java is **13 WOOD**,
and the item burns for **0** ticks where Java fuel is **300 ticks
(1.5 items)**. This is the largest state family studied so far —
larger than all eight leaves species combined — so the parity work
is mostly architecture (generated state rows/keys, an instrument
field on every block, an immediate neighbour/use outcome seam, an
audio/particle/game-event effect channel), not a behaviour arm.
It must not earn `--` until tuning, instrument selection, redstone
rising-edge playback, and audible output all work; a silent cube
with the right texture is not a note block.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value |
|---|---|
| Identifier | `minecraft:note_block`, block + item, stack 64 |
| Block states | **1,350** = 27 instruments × 25 notes × 2 powered |
| Default state | `instrument=harp, note=0, powered=false` |
| Hardness / blast resistance | 0.8 / 0.8 |
| Tool | `mineable/axe`; any tool or hand harvests, axe fastest |
| Light | opaque, emission 0 |
| Collision / shape | full cube; redstone conductor; spawnable top |
| Sound type | wood |
| Map colour | **13 WOOD** |
| Instrument when placed *below* another note block | **bass** (it is a wooden-type block) |
| Flammable | Wiki infobox: flammable **No**, catches fire from lava **Yes** — exact ignite/burn odds **[verify]** against decompiled fire table; do not invent 5/20 from the planks analogy |
| Fuel | **300 ticks** (15 s, smelts 1.5 items) |
| Renewable | yes (planks + redstone) |
| Natural generation | two note blocks in ancient-city `ice_box_1` |

Breaking: hand 1.2 s, wooden axe 0.6, stone 0.3, iron/diamond
0.2, golden 0.1 (standard 0.8-hardness axe table). Drop is always
one note-block item regardless of instrument/note/powered — the
tuning is **not** stored on the item; mining resets pitch to 0.
Explosion loot follows the generic 1/power decay. Silk Touch and
Fortune change nothing.

Crafting: shaped 3×3 — redstone dust in the centre, any planks
(`#planks` tag, species may mix per slot; bamboo planks count,
bamboo mosaic does not) in the eight surrounding slots, crafting
table required. The note block is not an ingredient in any other
recipe.

### 1.2 The three state properties

- `instrument`: 27 values — `banjo`, `basedrum`, `bass`, `bell`,
  `bit`, `chime`, `cow_bell`, `creeper`, `custom_head`,
  `didgeridoo`, `dragon`, `flute`, `guitar`, `harp`, `hat`,
  `iron_xylophone`, `piglin`, `pling`, `skeleton`, `snare`,
  `trumpet`, `trumpet_exposed`, `trumpet_oxidized`,
  `trumpet_weathered`, `wither_skeleton`, `xylophone`, `zombie`.
  Excluding heads there are **20 block instruments** (copper
  contributes four trumpet oxidation stages; older "16
  instruments" sources predate the trumpet variants). The other
  seven are six mob heads plus `custom_head` (player head).
- `note`: integer **0–24**, semitone steps over two octaves.
- `powered`: boolean mirroring whether a neighbour signal is
  currently present (see §1.5).

All 1,350 combinations are real, addressable block states:
`/setblock … minecraft:note_block[instrument=banjo,note=1,powered=false]`
works, observers see property changes, pistons move the state
intact, and resource packs famously reskin individual states as
custom blocks. Any design that hides note/instrument/powered in a
block-entity side table breaks setblock properties, observer
updates, save-palette translation, and future Anvil import. This
must be genuine block states (§4.1).

### 1.3 Pitch

Playback pitch multiplier is `2 ^ ((note - 12) / 12)`:

- note 0 → 0.5, note 12 → 1.0, note 24 → 2.0.
- The base samples are tuned so harp/pling span F♯3–F♯5.
- Instrument base-octave offsets: bass and didgeridoo sound two
  octaves below harp, guitar one octave below, flute one octave
  above, bell/chime/xylophone two octaves above. These offsets
  live in the sample tuning, not in a second pitch formula — the
  multiplier above is the only runtime math.
- Head instruments ignore `note` entirely (pitch 1.0) and spawn
  **no** note particle.
- The eighth-note particle colour depends only on `note`, 0–24:
  `#59E800 #82CE00 #ACAC00 #CE8400 #E85900 #F92E00 #FF0606
  #F9002E #E80059 #CE0082 #AC00AC #8200CE #5900E8 #2E00F9
  #0606FF #002EF9 #0059E8 #0082CE #00ACAC #00CE82 #00E859
  #00F92E #06FF06 #2EF900 #59E800` (note 24 wraps to note 0's
  colour, one octave up).

### 1.4 Triggers

Three triggers, all immediate (no scheduled tick):

1. **Use (right-click):** increments `note` by one semitone,
   wrapping 24 → 0, **then** plays the *new* pitch. If the block
   is silenced (see below), the pitch still changes; only the
   sound/particle are suppressed. Use beats block placement
   against the note block unless the player is sneaking (the
   generic sneak-bypass rule for interactive blocks); it does not
   consume the held item.
2. **Attack (left-click):** in Survival, plays the *current*
   pitch without retuning. This is an attack-start edge, not a
   per-tick mining repeat. In Creative, attack breaks the block
   instantly and is not a note trigger.
3. **Redstone:** rising edge plays once (§1.5).

Silencing rule: the space directly above must be **air or a mob
head** for sound. Any other block above (including water, a
torch, redstone dust, a pressure plate) silences playback while
state changes (tuning, `powered` flips, instrument recompute)
still happen. This is why powering from directly above never
sounds.

Audibility and consumers:

- Players hear notes up to **48 blocks**, volume falling with
  distance, under the **Jukebox/Note Blocks** volume slider.
- Each audible play emits the `note_block_play` game event:
  wardens and allays hear within **16 blocks**, sculk sensors
  detect within **8**; a calibrated sculk sensor outputs signal
  strength **10** for note play.
- An allay that hears a note block pathfinds to it and spends
  **30 seconds** dropping collected items near it instead of at
  its player; wool between the allay and the note block blocks
  the vibration. Silent note blocks are ignored, with a noted
  exception for player-head (`custom_head`) note blocks.
- Java observers/BUDs detect the *state changes* from use,
  redstone powering, and instrument/pitch changes. Attack
  playback with no state change must not be assumed to trigger
  an observer.
- **[verify]** whether a silenced trigger (block above) or a
  silent `custom_head` still emits `note_block_play`. The allay
  player-head exception suggests the game event can fire without
  audible sound; do not assert either way without a decompiled
  check.

### 1.5 Redstone behaviour

- `powered` mirrors the current neighbour signal. A rising edge
  (signal appears while `powered=false`) sets `powered=true`
  and plays once. Holding the signal does **not** repeat. The
  falling edge sets `powered=false` silently. A 1-tick pulse
  therefore plays exactly once, and pulse trains play per pulse.
- Timing is **immediate neighbour-update** (`neighborChanged`),
  not a scheduled tick: the note sounds in the same update that
  delivers the signal, which is what makes note-block songs and
  observer chains line up. Routing this through ZaCraftntion's
  current 1-tick scheduled redstone path would add a tick of
  latency and can collapse short pulses — a parity deviation,
  not an implementation detail (§4.3).
- The note block is a full opaque cube and **conducts** redstone:
  when directly (strongly) powered it activates adjacent blocks,
  including other note blocks — the classic chained-note-block
  circuit. It has no redstone output of its own; conduction is
  the generic opaque-cube rule, not a source.
- **[verify]** placement into an existing signal: whether
  `getStateForPlacement` initialises `powered` from the current
  signal (silent) or placement leaves `powered=false` and the
  first neighbour update plays a note. Same question for piston
  movement into/out of a signal and for `/setblock` with an
  explicit `powered` value that disagrees with the neighbourhood.
  Pin from decompiled `NoteBlock` before wiring; these decide
  whether building next to a live wire chirps.

### 1.6 Instrument selection

Normally the instrument is determined by the block **directly
below**. A mob/player head **directly above** takes priority over
the block below. Changing the block below, or adding/removing the
head above, recomputes `instrument` immediately (an
observer-visible state change). The `note` and `powered`
properties are untouched by instrument recompute.

Block-instrument mapping (Java; per-block data in Mojang's
registry, **not** derivable from material/sound group — lapis
block has stone sounds but is harp):

| Instrument | Blocks below (families; exact list is per-block data) |
|---|---|
| bass | wood-related: logs/wood/stripped forms, stems/hyphae, planks, bamboo block forms + bamboo mosaic, mangrove roots (Java), mushroom blocks/stem, bee nest, beehive, chest/trapped chest, barrel, crafting/cartography/fletching/smithing tables, loom, campfires, composter, **note block**, jukebox, bookshelf/chiseled bookshelf, lectern, banners, wooden/bamboo stairs/slabs/doors/trapdoors/pressure plates/fences/fence gates/signs/hanging signs/shelves |
| snare | sand, red sand, suspicious sand/gravel, gravel, concrete powder (all colours), heavy core |
| hat | glass, glass panes, tinted/stained glass + panes, sea lantern, beacon, conduit (Java) |
| basedrum | the large stone family: stone/cobble/smooth stone, granite/diorite/andesite (+polished), deepslate family, tuff family, sandstone/red sandstone families, prismarine, netherrack, basalt, blackstone, end stone, bricks of all kinds, quartz family, concrete, terracotta, dripstone, magma, obsidian, bedrock, coral blocks, ores (stone + deepslate + nether), raw metal blocks, furnace/blast furnace/smoker, dispenser, dropper, observer, respawn anchor, ender chest, stonecutter, enchanting table, vault, spawners, moving piston — the Wiki table is much longer; implementation must carry per-block data, not this summary |
| bell | gold block (only — not gold ore, not raw gold block) |
| flute | clay (Java). Honeycomb/infested/resin rows on the Wiki are Bedrock-only for this instrument; do not import without verification |
| chime | packed ice family |
| guitar | wool (all colours), wool slab/stairs |
| xylophone | bone block |
| iron_xylophone | iron block |
| cow_bell | soul sand (not soul soil) |
| didgeridoo | pumpkin |
| bit | emerald block |
| banjo | hay bale |
| pling | glowstone |
| trumpet / trumpet_exposed / trumpet_weathered / trumpet_oxidized | copper block family by oxidation stage; waxed variants keep their stage's instrument |
| harp | **everything else**, including air below, dirt, leaves, lapis block, diamond/netherite blocks, sponge, wool-adjacent exceptions not listed above |

Head instruments (head directly above): skeleton, wither
skeleton, zombie, creeper, piglin, and dragon heads play that
mob's ambient sound — except creeper, which plays the primed/hiss
sound. A player head gives `custom_head`: silent by default, but
player-head `note_block_sound` data can assign a sound. That
custom-sound datum is block-entity/item data attached to the
head, the one exception to the otherwise pure block-state design;
it belongs with the heads/block-entity wave, not the core note
family.

Sound events: `block.note_block.<instrument>` for block
instruments (`basedrum` is one word), and
`block.note_block.imitate.skeleton` / `.imitate.wither_skeleton`
/ `.imitate.zombie` / `.imitate.creeper` / `.imitate.piglin` /
`.imitate.ender_dragon` for heads.

**Audio assets are a licensing problem, not a coding problem.**
Faithful covers textures only; Mojang's note samples are not
bundled and must not be copied/extracted. Exact-parity *behaviour*
(sound-event ids, pitch math, range, slider category) can land
with original or properly licensed samples, or with a
user-supplied resource pack providing the sounds. Which route is
an owner decision (§6); the engine must not silently ship
extracted Mojang audio.

## 2. Current ZaCraftntion behaviour

Landed in wave 20 (`125281c`) as an inert cube, honestly reported
as such ("behaviour/audio deferred"):

- **Registry**: `NOTE_BLOCK = 603` (`builtin.rs:197`), def
  `opaque_cube("zc:note_block", 0.8, ToolTag::Axe)` — opacity 15,
  emission 0, full cube, collision. Props arm
  (`builtin.rs:2417`) sets blast 0.8, **`map_color = 10` (wrong;
  Java 13)**, `SoundGroup::Wood`. Defaults happen to be right for
  friction 0.6, push Normal, random_tick false, gravity false,
  replaceable false, tier None, requires_correct_tool false,
  spawn surface and sight opacity true, drop `zc:note_block` via
  base-key default. Ignite/burn default 0/0 — possibly right for
  fire spread, unverified for lava (§1.1).
- **States**: one. There is no instrument/note/powered family, no
  encode/decode helpers, and `BlockProps` has **no instrument
  field at all** — fields are blast, friction, push,
  ignite/burn odds, random tick, gravity, replaceable, map
  colour, sound group, tool tier, correct-tool requirement, drop,
  spawn surface, sight opacity. Every prior analysis that noted
  "instrument metadata absent" (stone/cobble/ores → basedrum,
  sand/gravel → snare, glass → hat, planks/logs → bass,
  dirt/leaves/lapis block → harp) is still waiting on this field.
  Instrument must not be derived from `SoundGroup`: lapis block
  (stone sound, harp) is the standing counterexample.
- **Item/recipe**: `block_item("zc:note_block", NOTE_BLOCK)` —
  stack 64 but **fuel 0 (wrong; Java 300)**. Recipe exists and is
  correct in counts: 8 from the `PLANKS` any-of group + 1
  redstone, table-required. Exact shaped pattern waits for the
  crafting-grid wave, as with every recipe.
- **Meshing/render**: tile 141 on all faces, Faithful 32× and 64×
  PNGs bundled. No particles anywhere in the renderer; no audio
  engine; `SoundGroup` has no consumer.
- **Behaviour**: no arm anywhere. `zc-behavior`'s
  `neighbor_changed` is schedule-only and never triggers
  directly; note block is in neither `is_redstone_block` nor
  `is_redstone_reactive` and has no update delay/priority.
  `BehaviorOutcome` carries edits, schedules, triggers, falling
  spawns, and drops — **no sound/note/game-event output channel**
  for a play event to travel through.
- **Redstone conduction**: already correct by accident of the
  generic rule — an opaque full cube with collision conducts, so
  a strongly powered note block would activate neighbours today.
  It has no output of its own, also correct. What is missing is
  only the *input* edge: nothing reads neighbour signal into a
  `powered` property because the property does not exist.
- **Interaction**: `zc-sim` special-cases only lever right-click
  use before placement; there is no generic use-on-block path for
  tuning, no sneak-bypass rule, and no attack-start hook (viewer
  survival mining is timed progress; creative break is instant
  through sim). Right-clicking a note block today places a block
  against it; left-clicking just mines.
- **Consumers**: no allay, warden, sculk sensor, observer, head
  blocks, or game-event channel exists. Ancient-city generation
  does not exist, so the two natural note blocks have no source;
  crafting is the survival route and it works.

## 3. Gap table

| # | Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|---|
| 1 | State family | 1,350 states (27×25×2), default harp/0/false | 1 inert state (603) | **Identity** |
| 2 | Tuning (use) | +1 semitone, wrap 24→0, plays new pitch; silenced still tunes; sneak bypasses | right-click places a block | **Identity** |
| 3 | Attack playback | Survival attack-start plays current pitch; Creative breaks | no attack hook; mining only | **Identity** |
| 4 | Redstone input | immediate neighbour update; rising edge plays once; `powered` mirrors signal; held signal silent | no `powered`, no edge detection; scheduled path would add 1 tick | **Identity** |
| 5 | Instrument selection | block below decides; head above overrides; recompute on vertical neighbour change | no instrument field on any block | **Identity** |
| 6 | Sound | 20 block instruments + 7 head variants, pitch `2^((n-12)/12)`, 48-block range, Jukebox/Note Blocks slider | no audio engine, no samples, licensing route undecided | **Identity** |
| 7 | Particle | eighth-note, colour by note (§1.3), none for heads | no particle system | Medium |
| 8 | Game event | `note_block_play`; sculk 8 / calibrated strength 10; allay/warden 16; allay 30 s drop-off, wool blocks | no game-event channel or consumers | Medium (shared) |
| 9 | Observer visibility | use/power/instrument state changes are block updates | no observer; state changes don't exist yet | Medium (shared) |
| 10 | Map colour | 13 WOOD | **10** | Low (data, wrong now) |
| 11 | Fuel | 300 ticks | **0** (`block_item`, not `fuel_block`) | Low (data, wrong now) |
| 12 | Static row otherwise | 0.8/0.8, axe, opaque cube, wood sound, self-drop, stack 64, tile both packs, recipe counts | exact | — |
| 13 | Conduction | opaque cube conducts when strongly powered; no own output | exact via generic rule | — |
| 14 | Heads / custom sound | 6 mob heads + player-head `note_block_sound` data | no head blocks, no block entities | Deferred (family) |
| 15 | Natural source | 2 in ancient-city `ice_box_1` | no structures; crafting route works | Deferred (shared) |
| 16 | Flammability | infobox No / lava Yes, odds unverified | 0/0 default | Low `[verify]` |
| 17 | Tests | — | no tests name note block behaviour | Low |

## 4. Exact-parity plan (dependency order)

### 4.1 State family without breaking append-only IDs

Keep **603 as the exact default state** (`harp, note=0,
powered=false`) so existing saves/worlds/replays keep their
meaning, and append the other **1,349 states** at the
then-current registry end (parent serialises allocation; this
analysis claims no IDs). Real block states, not a block-entity
side table — setblock properties, observer updates, piston
movement, save palette, replay, and Anvil translation all assume
states (§1.2).

The blocker is mechanical: `BlockDef.key` is `&'static str` and
`BUILTIN_DEFS` is a hand-written static array. 1,349 literal rows
are unmaintainable and a silent-anchor script failure at that
scale is guaranteed. Pick one, explicitly, as an architecture
decision:

- **Generated source table**: a build-time or checked-in
  generated `.rs` with the 1,349 defs/keys, regenerated by a
  script that asserts row count and key uniqueness; or
- **Macro-generated statics**: a `macro_rules!` expansion over
  instrument × note × powered producing the defs and `concat!`
  keys; or
- **Registry-builder-owned interned keys**: relax `&'static str`
  to an interned key type — the same change runtime datapack
  placeholders already need, so note block may be the forcing
  function for doing it once.

Key convention must be stable for save/replay/Anvil: keep
`zc:note_block` for the default (603) and encode variants as e.g.
`zc:note_block/instrument=<value>.note=<0-24>.powered=<0|1>`, so
existing base-key drop logic (split at `/`) still resolves every
state's drop to the single note-block item. Whatever format is
chosen, pin it with round-trip tests before allocating.

Registry helpers: `is_note_block(state)`,
`note_block_parts(state) -> (Instrument, note, powered)`,
`note_block_state(instrument, note, powered)` (with 603 returned
for the default triple), `cycle_note`, `with_powered`,
`with_instrument`. Meshing maps every note state to tile 141.
Creative inventory shows only default 603 (semantic variant
hiding, as leaves/logs already do). Loot for every state resolves
to the one item. Item row becomes `fuel_block(..., 300)` and map
colour becomes 13 in the same wave — both are one-line data fixes
that should not wait for the full family if a smaller wave lands
first.

### 4.2 Instrument metadata on every block

Add a `NoteBlockInstrument` enum (27 variants, Java property
names as the canonical strings) and an `instrument` field on
`BlockProps`, default `Harp`. Populate existing families from
§1.6 — bass: logs/wood/planks/bamboo forms/mangrove roots/note
block/crafting table; snare: sand/red sand/suspicious
sand+gravel/gravel; hat: glass; basedrum: stone family, ores,
sandstone family, obsidian, bedrock; pling: glowstone; guitar:
wool (landing concurrently); harp: dirt, leaves, lapis block,
sponge, air, and everything unlisted. Require every future block
analysis/row to state its instrument, the same way map colour is
stated now. **Never derive instrument from sound group, map
colour, hardness, or material heuristics** — lapis block is the
counterexample that kills every shortcut. Head instruments are
not a below-block property; they come from the head block above
(§4.5) and the enum values exist so the state can hold them.

### 4.3 Immediate neighbour/use seam and the play-event channel

Note block cannot ride the 1-tick scheduled redstone path (§1.5).
Add an immediate neighbour-update hook in `zc-behavior` —
`neighbor_changed_immediate(world, registry, pos, state) ->
BehaviorOutcome` or a generalisation of edit application that
invokes block neighbour hooks synchronously in deterministic
order — shared with sponge absorption and concrete powder, which
need the same seam. Existing scheduled redstone behaviour keeps
its delays; only blocks whose Java semantics are
`neighborChanged`-immediate use the new path.

Extend `BehaviorOutcome` with an effect channel, e.g.
`note_events: Vec<NotePlay { pos, instrument, note, custom_sound }>`
plus a separate game-event emission flag if the silenced/
`custom_head` verification (§1.4) shows audibility and game-event
emission can differ. Behaviour decides *whether* a play is
audible (air/head above) and emits the event; the composition
root/render/audio layer plays the sound and spawns the particle.
Behaviour must not touch audio or rendering directly — the same
boundary the wet-sponge steam effect needs, so design the channel
once for both.

Behaviour arms, in a dedicated `note_block` module:

- **Placement**: `note=0`; instrument from block below / head
  above; `powered` initialisation per the §1.5 verification.
- **Vertical neighbour change** (above or below): recompute
  instrument; edit state only if it changed (observer-visible).
- **Redstone neighbour change**: read neighbour signal through
  the eventual general `has_neighbor_signal` query (not the
  lamp-specific `is_lamp_powered`); if signal ≠ `powered`, flip
  `powered`, and play only on the rising edge.
- **Use**: `note = (note + 1) % 25`, commit edit, emit play
  event for the new note if audible.
- **Attack** (Survival only): emit play event for the current
  note if audible; no state edit.
- **Piston/setblock/load**: state moves intact, then the same
  neighbour recomputation rules apply per §1.5 verification;
  chunk load/worldgen must not chirp.

### 4.4 Interaction plumbing in sim

A generic use-on-block intent in `zc-sim` (not the viewer):
right-click raycast hit → if target block has a use handler and
player is not sneaking (sneak-bypass), run it and suppress
placement; held item is not consumed by note tuning. Lever
toggle and axe-strip migrate onto this path instead of remaining
special cases (strip is currently viewer-side and survival-gated,
which is also the known Creative-strip bug). Attack needs a
distinct attack-start edge (click press / target change while
held) so survival mining progress does not retrigger the note
every tick; Creative attack stays instant break with no play
event.

### 4.5 Consumers, in the order they can exist

1. **Audio**: sound-event ids `block.note_block.*`, pitch
   multiplier from §1.3, 48-block attenuation, Jukebox/Note
   Blocks volume category. Samples: original/licensed or
   user-supplied resource pack only — never extracted Mojang
   audio (§1.6, §6).
2. **Particles**: eighth-note above the block, colour table
   §1.3, suppressed for head instruments and silenced plays.
3. **Game events**: `note_block_play` emission with the
   audibility semantics pinned by verification; sculk sensor
   (8 blocks, calibrated strength 10), warden/allay hearing
   (16), allay 30-second drop-off with wool occlusion — each
   lands with its own system, consuming the event, not
   re-deriving it.
4. **Observer**: state edits from use/power/instrument are
   ordinary block updates once observers exist; attack-only
   playback produces no edit and must not pulse an observer.
5. **Heads**: mob/player head blocks above override instrument;
   head ambient/primed sounds; `custom_head` silent default plus
   `note_block_sound` data with the block-entity wave.
6. **Ancient city**: two note blocks in `ice_box_1` with the
   structures wave; crafting already closes the survival loop.

Explicitly not planned: Bedrock instrument-sound components,
Bedrock observer blindness (Java observers *do* see note state
changes), scheduled-tick playback, block-entity note storage,
item-carried tuning, deriving instrument from sound group,
bundling Mojang samples.

## 5. Tests to pin

- **Family**: all 1,350 `(instrument, note, powered)` triples
  encode/decode round-trip; default triple is exactly state 603
  with key `zc:note_block`; every variant key's base resolves to
  the note-block item; creative inventory contains 603 once and
  no variants; meshing tile 141 for sampled states from each
  instrument.
- **Static row**: hardness/blast 0.8, axe, opaque full cube,
  map colour **13**, wood sound, instrument-below bass, item
  stack 64, **fuel 300**, recipe 8 planks (mixed species allowed,
  bamboo planks yes, bamboo mosaic no) + 1 redstone, table
  required; drop from non-default states is the plain item.
- **Instrument mapping** (representative current blocks): air /
  dirt / leaves / lapis block / sponge → harp; planks / log /
  note block / crafting table / mangrove roots → bass; sand /
  red sand / gravel / suspicious sand → snare; glass → hat;
  stone / cobblestone / sandstone / ore / obsidian / bedrock →
  basedrum; glowstone → pling; wool → guitar. Changing the
  block below updates `instrument` and nothing else.
- **Use**: increments and plays the *new* pitch; 24 → 0 wrap;
  silenced (block above) still increments, emits no audible
  play; use does not place or consume; sneaking places against
  it instead.
- **Attack**: Survival attack-start plays current pitch once,
  no retune, holding to mine does not retrigger per tick;
  Creative attack breaks instantly with no play event.
- **Redstone**: rising edge plays once in the same update (no
  1-tick delay); held signal never repeats; falling edge flips
  `powered` silently; 1-tick pulses play per pulse; strongly
  powered note block conducts into an adjacent note block/device;
  note block emits no signal of its own; placement-into-signal
  and piston-into-signal behaviour per §1.5 verification.
- **Silencing/heads**: any non-air non-head block above silences
  sound and particle but not state changes; head above overrides
  below-block instrument, ignores pitch, spawns no particle;
  removing the head restores the below instrument; creeper head
  plays primed sound; `custom_head` silent by default.
- **Pitch/particle**: multiplier 0.5 / 1.0 / 2.0 at notes
  0 / 12 / 24; particle colours match §1.3 table including the
  note-24 wrap.
- **Persistence/commands**: save/load and replay preserve all
  three properties; `/setblock` with explicit properties and
  `/give` default behave; future Anvil translation maps
  `minecraft:note_block[instrument,note,powered]` ↔ `zc:` keys
  losslessly, `custom_head` sound data kept separate.
- **Observer/game event** (when those systems land): use, power
  flip, and instrument change pulse an observer; attack-only
  playback does not; `note_block_play` radius/strength values
  16 / 8 / 10; silenced and `custom_head` emission per §1.4
  verification.

## 6. Owner questions

1. **State-row generation route** (§4.1): generated source table,
   macro-generated statics, or interned registry keys? 1,349 rows
   force the choice; interned keys also unblock datapack
   placeholders but touch every `&'static str` consumer.
   Recommend deciding once, before allocation, since keys are
   save/replay-stable forever.
2. **Audio sample route** (§1.6): original/licensed samples
   bundled, user-supplied resource-pack sounds only, or silent
   event channel until a pack provides audio? Mojang samples
   cannot be extracted/bundled. Behaviour parity does not depend
   on the answer; `--` arguably does.
3. **`--` scope**: recommend holding `--` until the state family,
   tuning, attack, redstone edge, instrument selection, and
   audible playback all work. Particles, game-event consumers
   (sculk/allay/warden), heads, and ancient-city generation as
   recorded deferrals after that — or does the owner want heads/
   sculk inside the bar?
4. **Immediate-update seam scope** (§4.3): build the generic
   immediate neighbour hook now (note block + sponge + concrete
   powder as first consumers), or a note-block-only path that the
   others later generalise? Recommend generic; three known
   consumers already.
5. **Verification pulls**: placement/piston-into-signal chirp
   (§1.5), silenced/`custom_head` game-event emission (§1.4),
   and flammability odds (§1.1) need a decompiled-Java check
   before those arms are pinned — accept `[verify]` until that
   pull, as with sponge constants?
