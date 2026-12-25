# wet_sponge — deep analysis and exact-parity plan

Status: studied; inert block/item row landed in waves 17–19
(`b76b52d`, state 595). Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Sponge", "Wet Sponge", "Smelting", "Bucket" and "Water Bucket"
(accessed 2026-12-25), `docs/blocks/analysis/water.md`, and the
current ZaCraftntion code cited inline. HEAD at analysis time:
`30b2241`.

## 0. Verdict in one paragraph

**The static row is nearly exact; both drying identities are absent.**
Wet sponge is correctly a single-state, opaque, full-cube block at
595 with hardness/blast 0.6/0.6, hoe efficiency without a harvest
gate, self-drop, stack-64 item, Faithful tile 132 in both packs, and
map colour **18 COLOR_YELLOW — confirmed, the same as dry sponge**;
the `[verify wet]` comment in the props arm can be retired. What is
missing is everything that makes the block wet rather than brown:
there is no furnace/smelting system, no bucket or water-bucket item,
no XP store, no Nether or ultrawarm dimension context, no generic
placement (`onPlace`) hook, no steam/drip particles, and no audio
consumer. It also has no survival source (no ocean monument, elder
guardian, or dry-sponge absorption), so today it is creative/`/give`
only and, once placed, can never dry. One small data error rides
along: dry and wet sponge share `SoundGroup::Sponge`, but Java has a
distinct `wet_sponge` sound type (hit volume 0.25 vs dry 0.2). This
block should not earn `--` until at least the furnace and ultrawarm
drying paths exist; those are its identity, not optional consumers.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:wet_sponge`, block + item, stack 64 | dump + Wiki |
| Block states | one; no properties | dump (min=max=default state) |
| Hardness / blast resistance | 0.6 / 0.6 | dump + Wiki |
| Tool | `mineable/hoe`; hand/any tool harvests, hoe fastest | Wiki data values |
| Light | opaque, `filterLight = 15`, emission 0 | dump + Wiki |
| Collision / shape | full cube; redstone conductor; spawnable top | dump `boundingBox: block` + full-cube rules |
| Flammable | no; does not catch fire from lava | Wiki |
| Map colour | **18 COLOR_YELLOW** (RGB 229,229,51), same as dry | Wiki infobox |
| Note-block instrument | default (harp) | Wiki |
| Push reaction | normal (pistons push/pull it) | default block behaviour |
| Friction | default 0.6 | default |
| Renewable | no | Wiki |
| Tags | block: `mineable/hoe` | Wiki data values |

Dump rows (26.1 and 1.21.11 agree): block id 100, single state 561,
item id 194, hardness/resistance 0.6, material `mineable/hoe`,
`transparent: false`, `filterLight: 15`, drops `[194]`. Dry sponge is
the adjacent row (block 99, state 560, item 193) with identical static
values; the pair differs only in texture, sound type, particles, and
the absorption/drying state machine.

Breaking times (JE): hand 0.9 s, wooden hoe 0.45, stone 0.25, copper
0.2, iron/diamond/netherite 0.15, golden 0.1. There is no required
tool tier: a fist, a pickaxe, or a sword all drop the wet sponge
itself, just slower. Explosion loot follows the generic 1/power
decay; Silk Touch/Fortune change nothing (self-drop already).

### 1.2 Obtaining — the wet form is the natural form

Wet sponge is how sponge enters survival; dry sponge is manufactured
from it by drying (§1.3), never found naturally:

- **Ocean monument sponge rooms**: some monuments generate a sponge
  room whose walls/ceiling carry wet sponges, averaging ~30 per room;
  smaller clumps occur in upper side rooms.
- **Elder guardians**: each drops exactly 1 wet sponge on a
  player kill (100%, Looting does not increase it). Three elders per
  monument. Non-player deaths do not produce it.
- **Absorption**: a placed dry sponge that absorbs water becomes wet
  sponge in place (dry-sponge analysis owns the absorption rules:
  connected water, taxicab distance ≤ 6, ≤ 118 blocks, nearest
  first). Item-form sponges never absorb or become wet.
- No crafting recipe, no villager trade, no chest loot. Non-renewable:
  every sponge in a world traces back to a monument or an elder
  guardian, then cycles dry ⇄ wet forever without degradation.

### 1.3 Drying path 1 — furnace (the bucket rule)

Wet sponge is a **smelting recipe**: 1 wet sponge → 1 sponge,
200 ticks (10 s) in a regular furnace, **0.15 XP** stored in the
furnace and paid on manual output removal. Because the recipe type
is `smelting`, blast furnace (blasting), smoker (smoking), and
campfire (campfire cooking) **cannot** dry it — a common clone error
is registering it in a shared "cooking" table that all four consume.

The identity detail is the fuel-slot bucket:

- If an **empty bucket** occupies the fuel slot **at the moment
  smelting completes**, it becomes a **water bucket** in the fuel
  slot; otherwise the water evaporates. Timing is completion-time,
  not start-time: inserting the bucket mid-smelt (after other fuel
  started the cook) still catches the water; removing it before
  completion loses it.
- A **lava bucket** used as fuel leaves its empty bucket in the fuel
  slot when consumed, and that bucket then fills at completion — one
  lava bucket can therefore dry a sponge and return a water bucket.
- The furnace fuel slot accepts only **one** empty bucket (stack
  limit 1 there, vs 16 in inventory) precisely so a bucket stack
  cannot collapse into one water bucket; slot validation must encode
  that, not just the completion transform.
- Blocked output (full/mismatched output slot) means no completion,
  hence no drying and no bucket fill. Fuel keeps its normal burn
  semantics; the wet sponge itself is not fuel.
- This is furnace-block-entity logic, not a recipe remainder: the
  transformed item sits in the fuel slot, depends on slot contents
  at completion, and must not be modelled as crafting-grid remainder
  data on the recipe row.

### 1.4 Drying path 2 — ultrawarm placement (the Nether rule)

Placing a wet sponge in the Nether dries it **instantly** — same
placement action, no tick delay — into dry sponge, with a puff of
steam particles and the `block.wet_sponge.dries` sound (volume 1.0,
pitch 0.7–0.84, attenuation 16; renamed from `block.fire.extinguish`
in 1.20.5). The general JE rule is dimension-type driven: the check
is the dimension's **ultrawarm** flag (the Nether dimension type sets
it), so a datapack/custom ultrawarm dimension dries sponges too, and
a non-ultrawarm dimension named "nether" would not. Hard-coding a
dimension *name* is the clone trap; the environment flag is the data.

Consequences of it being a placement (`onPlace`) event rather than
ambient simulation:

- No random tick, no scheduled tick, no biome check in JE. The
  Bedrock rule (slow drying in dry Overworld biomes; instant dry
  after absorbing in a dry biome) must **not** be imported.
- Item-form wet sponge in the Nether does nothing; only the placed
  block converts. The player mines the resulting dry sponge back.
- A wet sponge that somehow already exists in an ultrawarm dimension
  without a placement event (chunk load, world conversion) is not
  continuously re-checked by an ambient rule. Which write paths
  count as placement in JE — player place, `/setblock`, `/fill`,
  `/clone`, structure placement, piston push/pull finalisation,
  falling-block landing — is **[verify]** against decompiled
  `WetSpongeBlock.onPlace` call sites before wiring; the safe design
  is one generic placement hook invoked by every normal block-write
  path, with load/worldgen explicitly suppressed, then pin the
  piston/command cases by test once verified.
- Drying does not absorb anything and produces no water block; the
  steam is purely cosmetic. The resulting dry sponge does not then
  absorb (there is no water to absorb in an ultrawarm dimension, and
  absorption triggers on its own placement/neighbour rules).

### 1.5 Particles and sound

- **Dripping**: placed wet sponge emits small blue dripping-water
  particles (client `animateTick` ambience). This is not server
  random ticking: `random_tick` must stay false in the schema, or
  every wet sponge becomes a behaviour wake-up for a cosmetic effect.
  Exact spawn probability/offset is **[verify]** from decompiled
  client code when a particle system lands; do not guess constants.
- **Sound type** is the dedicated `wet_sponge` type, distinct from
  dry `sponge` since 1.20.2: break/place volume 1.0 pitch 0.8, hit
  **0.25**/0.5 (dry: 0.2/0.5), fall 0.5/0.75, step 0.15/1.0,
  attenuation 16. Plus the unique `block.wet_sponge.dries` event
  above. No audio consumer exists yet, but the data distinction is
  free to record now.

### 1.6 Negative identity (what wet sponge does not do)

- Does not absorb water, ever, until dried and re-placed as dry.
- Does not hydrate farmland, fill cauldrons, extinguish fire/lava,
  or leak water into neighbours despite the dripping particles.
- Does not dry near lava, fire, magma, or in hot Overworld biomes
  in JE; only furnace smelting and ultrawarm placement.
- Is not fuel, not compostable, not a dye/crafting ingredient.
- Waterlogging does not apply (full cube, no `waterlogged` state);
  placed into water it simply displaces/replaces per normal rules
  and stays wet.

## 2. Current ZaCraftntion behaviour

Landed in `b76b52d` (waves 17–19) as an inert cube, honestly
reported as such ("Absorption and furnace drying deferred"):

- **Registry**: `WET_SPONGE = 595` (`builtin.rs:132`), def
  `opaque_cube("zc:wet_sponge", 0.6, ToolTag::Hoe)` — opacity 15,
  emission 0, full cube, collision, opaque layer. Props arm
  (`builtin.rs:2242`, shared with dry) sets blast 0.6, map 18,
  `SoundGroup::Sponge`. Everything else is schema default and
  happens to be correct: friction 0.6, push Normal, ignite/burn 0,
  random_tick false, gravity false, replaceable false, tier None,
  requires_correct_tool false, spawn_surface/sight_opaque true via
  the shape defaults, and drop `zc:wet_sponge` via the base-key
  default at `builtin.rs:2061`.
- **Mining/loot**: `break_ticks` gives hand 18 ticks (0.9 s), wooden
  hoe 9, stone 5, iron 3, diamond 3, golden 2 — exactly the JE table
  for the tools that exist (copper/netherite hoes absent globally).
  `resolve_loot` falls through to the schema drop: self, any tool.
- **Item**: `block_item("zc:wet_sponge", WET_SPONGE)` — stack 64,
  fuel 0. Correct; no bucket/water-bucket items exist at all.
- **Meshing/render**: tile 132 on all faces, Faithful 32×32 and
  64×64 PNGs bundled and registered in both `pack.toml`s. No tint.
  No particles of any kind in the renderer; `SoundGroup` has no
  audio consumer.
- **Behaviour**: no arm anywhere. `update_delay`/`scheduled_update`/
  `random_tick` in `zc-behavior` do not mention sponge; placement in
  `zc-sim/src/interaction.rs` (`try_place`) special-cases command
  blocks, pistons, logs, leaves, saplings — no sponge, and there is
  no placement-hook abstraction to add it to. Dry sponge (594) is
  equally inert: no absorption, so wet sponge cannot even be
  produced by gameplay.
- **Environment**: `World` (`zc-world`) is a bare chunk store — no
  dimension id, no ultrawarm flag, no biome-at-position service for
  behaviour (`zc-terrain` biomes are generation-time classification
  only: Ocean/Plains/Forest/Desert/RockyHills). Save format has no
  dimension field. There is literally nowhere for "is this the
  Nether?" to be answered today.
- **Furnace/XP**: no furnace block, block entity, smelting recipe
  table, fuel consumption, or XP system. `ItemDef.fuel_ticks` data
  exists (logs/planks 300, coal 1600) with no consumer; `RECIPES` in
  `zc-items` is crafting-only. No tests name wet sponge.

## 3. Gap table

| # | Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|---|
| 1 | Static row | 0.6/0.6, hoe, opaque cube, map 18, self-drop | exact (map `[verify]` comment now stale) | — |
| 2 | Sound type | dedicated `wet_sponge`, hit 0.25 | shared `SoundGroup::Sponge` with dry | Low (data) |
| 3 | Furnace drying | smelting 200 t, 0.15 XP, regular furnace only | no furnace/smelting/XP at all | **Identity** |
| 4 | Bucket rule | empty bucket in fuel slot at completion → water bucket; fuel-slot bucket stack limit 1; lava-bucket remainder fills | no bucket items, no furnace slots | **Identity** |
| 5 | Ultrawarm drying | instant on placement in ultrawarm dimension, steam + `block.wet_sponge.dries` | no dimension/environment context, no placement hook | **Identity** |
| 6 | Drip particles | client animate-tick dripping | no particle system | Low (cosmetic) |
| 7 | Survival source | monument sponge rooms (~30), elder guardian 1/player-kill, dry absorption | none; creative/`/give` only; dry sponge inert | High (loop open) |
| 8 | Write-path semantics | placement-event drying; piston/command/clone cases defined by `onPlace` call sites | all writes are raw `set_block`; no hook to pin | Medium (arch.) |
| 9 | Tests | — | zero tests name wet sponge | Low |

## 4. Exact-parity plan (dependency order)

1. **XS data fix (any time)**: add `SoundGroup::WetSponge`, assign it
   to `zc:wet_sponge` only (split the shared props arm), delete the
   `[verify wet]` map comment — 18 is confirmed for both forms. Pin
   the row with assertions (§5). No state/tile/item changes.
2. **Environment context (architecture, before dimensions)**:
   introduce a dimension/environment descriptor owned by the
   composition root and threaded into behaviour/sim — minimum field
   `ultrawarm: bool`, keyed by dimension type, not name. `World`
   itself can stay a chunk store if the sim/behaviour layer carries
   the environment beside it, but save format needs a dimension field
   in the same wave so a Nether save cannot reload as Overworld.
   Lava's ultrawarm tick delay (10 vs 30, already noted at
   `zc-behavior/src/lib.rs:64`) is the second consumer proving the
   flag is shared data, not a sponge hack.
3. **Generic placement hook**: one `on_place` dispatch in
   `zc-behavior` (env, world, registry, pos, state) →
   `BehaviorOutcome`, invoked after every normal placement write:
   player place (`zc-sim`), `/setblock` + `/fill` (`zc-commands`
   outcomes already enumerate edits), and later structure/dispenser
   placement. Wet sponge arm: if `env.ultrawarm`, commit edit
   595 → 594 in the same action (never a 1-tick schedule — a
   scheduled dry would let the player mine a wet sponge out of the
   Nether), schedule neighbours, and emit an effect event. That
   needs a small `effects` channel on `BehaviorOutcome`
   (steam particles + `block.wet_sponge.dries` sound at pos) since
   behaviour must not touch render/audio directly. Dry-sponge
   absorption belongs in the same hook (its own analysis), which is
   why the hook must be generic rather than a viewer special-case.
   Piston-finalisation and falling-block landing call sites:
   **[verify]** JE `onPlace` coverage, then pin by test; do not
   silently include or exclude them.
4. **Furnace system (shared, large)**: furnace block + block entity
   (input/fuel/output slots, burn time, cook progress, stored XP),
   smelting recipe table separate from crafting `RECIPES`
   (`wet_sponge → sponge`, 200 ticks, 0.15 XP, type `smelting` so
   blast furnace/smoker/campfire reject it by construction), fuel
   consumption from `fuel_ticks`, lit-state block swap, hopper IO
   when hoppers land. Bucket items (`zc:bucket` stack 16,
   `zc:water_bucket` stack 1, lava bucket as fuel with remainder)
   and the two slot rules: fuel-slot bucket stack limit 1, and
   completion-time transform empty bucket → water bucket when the
   finished recipe is wet-sponge drying. Model the transform in the
   furnace tick, not as recipe remainder data. XP store/release on
   manual output take (fractional accumulation: 0.15 × count,
   integer part + fractional chance) waits for the XP core; until
   then record the 0.15 in the recipe row so it is not lost.
5. **Survival source (shared, large)**: ocean monument structure
   (prismarine family, sponge room ~30 wet, elder guardians ×3 with
   player-kill wet-sponge drop) and/or dry-sponge absorption via
   step 3's hook. Either closes the loop; absorption is the smaller
   half and makes creative-fed dry sponges fully cyclable in
   survival. Monument generation must place wet sponges through the
   suppressed-load path (they are in the Overworld, so ultrawarm
   drying must not fire — a free regression test for step 3's
   suppression rule if a monument ever generates in a custom
   ultrawarm dimension, where JE behaviour is **[verify]**).
6. **Cosmetics**: client ambient particle sampler emitting dripping
   water under wet sponge (constants from decompiled client, not
   guessed), steam burst + dries sound consuming step 3's effect
   channel, wet/dry sound-type playback when audio lands.

Explicitly not planned: Bedrock dry-biome drying, random/scheduled
drying ticks, biome-temperature checks, blast-furnace/smoker/campfire
drying, bucket-as-recipe-remainder, name-based Nether detection.

## 5. Tests to pin

- Row: state 595, key, hardness/blast 0.6, hoe, opacity 15, full
  cube, map 18, push Normal, ignite/burn 0, random_tick false,
  drop `zc:wet_sponge`, item stack 64 fuel 0, sound `WetSponge`
  distinct from dry `Sponge`; break ticks hand 18 / wood hoe 9 /
  stone 5 / iron 3 / diamond 3 / gold 2; loot self with hand and
  with a wrong tool.
- Ultrawarm: place wet in ultrawarm env → dry in the same action,
  one edit 595 → 594, steam+dries effect emitted, neighbours
  scheduled; place wet in normal env → stays wet indefinitely (no
  schedule, no random tick); item-form and chunk-load paths never
  convert; dry sponge placed in ultrawarm is untouched.
- Furnace: 200-tick cook, output sponge, 0.15 XP recorded; bucket
  present at completion → water bucket; bucket inserted mid-cook →
  fills; bucket removed before completion → evaporates; lava-bucket
  fuel → water bucket at completion; fuel slot refuses a second
  bucket; blocked output → no completion, no fill; blast furnace /
  smoker / campfire reject the recipe.
- Negatives: wet sponge beside water absorbs nothing; near lava/
  fire in Overworld stays wet; dry-biome (desert) placement stays
  wet (Bedrock rule absent); piston push/pull moves it normally
  (drying on piston finalisation per §4.3 verification).

## 6. Owner questions

1. **`--` scope**: recommend holding `--` until both drying paths
   (furnace + ultrawarm) work — they are the block's identity, and
   the static row alone is a brown cube. Source loop (monument/
   absorption) and drip particles as recorded deferrals after that.
   Decide once with dry sponge, since the pair shares every system.
2. **Environment model timing**: introduce the ultrawarm/dimension
   descriptor now (sponge + lava delay as first consumers) or wait
   for the full dimensions wave and leave wet sponge inert until
   then? Recommend the descriptor early; it is small and prevents
   name-based hacks from calcifying.
3. **Write-path verification**: piston/clone/setblock drying cases
   need a decompiled-JE check before step 3 pins them — accept
   `[verify]` until that pull, or treat all normal writes as
   placement (simpler, possibly over-dries vs JE)?
4. **Furnace order**: wet sponge is the only smelting recipe whose
   side effect touches the fuel slot; landing furnace with the
   bucket rule from day one (recommended) vs retrofitting it after
   generic smelting works.
