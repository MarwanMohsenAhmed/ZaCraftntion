# powder_snow — deep analysis

Status: landed concurrently in the current working tree as
state 825, Faithful tile 351, with a block-item row. The
static numbers hardness/blast/map colour are right, but the
block's identity is inverted: it is registered through
`opaque_cube`, so it currently collides, occludes, and
conducts like a solid cube. Minecraft powder snow is a
non-solid entity medium — entities sink into it, slow down,
freeze, and take no fall damage — obtainable only as a
powder snow bucket. Almost none of that exists yet; there
are no buckets, no armour, no freezing state, no weather,
and no snowy biomes in the tree.

Target baseline is the local structured dump: Minecraft
26.1, cross-checked against 1.21.11. Both agree exactly
for this block. Later-version changes visible on the live
Wiki (26.4 freezing effect/frostbite conversion) are
outside the 26.1 target and recorded at the end, not
counted as gaps.

## Minecraft spec (26.1, dump-verified; 1.21.11 identical)

- One block, one state, no properties. 26.1 block id 1000,
  state 24689; 1.21.11 block id 998, state 24487.
- Hardness 0.25, blast resistance 0.25, `emitLight` 0,
  `filterLight` 1, transparent, **empty bounding box**:
  no collision shape for ordinary entities, no face
  occlusion, does not suffocate, not a redstone conductor,
  not a valid spawn surface. Map colour 8 SNOW. Dedicated
  `powder_snow` sound type. Note-block instrument harp
  (default). Non-flammable, does not catch fire from lava,
  not fuel, no gravity, no random tick.
- **No item form in Java Edition.** The dump row's
  `stackSize: 1` and empty `drops` describe the powder
  snow *bucket*: the only survival form is
  `powder_snow_bucket` (stack 1), filled from the block or
  a full cauldron with an empty bucket (stack 16), and
  emptied to place the block. Dispensers can place and
  retrieve it — the only block both dispenser-retrievable
  and piston-pushable.
- Breaking: no tool accelerates it (material `default`, no
  `mineable/*` tag); every tool and bare hands break it in
  0.4 s (8 ticks at hardness 0.25 with the incorrect-tool
  factor). It drops nothing, Silk Touch included.
  Explosion likewise yields nothing. Water or lava flowing
  into/onto it destroys it (it melts); a burning entity
  touching it breaks the block and is extinguished.
- Movement medium: most entities fall through and move
  much slower inside, cobweb-like; exact velocity
  multipliers are `[verify decompiled]` before coding —
  the Wiki gives no constants. Exceptions that walk on
  top: rabbits, endermites, silverfish, shulkers, vexes,
  foxes (and later frostbites, post-26.1). Entities
  wearing **leather boots** (players, mobs, armour stands)
  stand on top and can climb through it scaffolding-style:
  sneak/crouch on top to descend, jump while inside to
  rise. Without leather boots there is no climbing out by
  jumping. Leather boots do not speed movement inside.
  A carpet placed on top also prevents falling through.
  Snowflake particles appear while moving through it;
  being fully inside gives thick fog, spectator exempt.
- Fall damage: completely negated — falling into or onto
  powder snow resets fall distance like water, including
  for leather-boot wearers and through a carpet on top.
  Usable in the Nether, unlike water.
- Freezing: an entity inside accumulates frozen ticks
  +1/tick to a cap of 140 (7 s); outside, the counter
  decays 2/tick. At the cap the entity shivers, the
  player sees a frost vignette and frozen hearts, movement
  slows, and damage starts: 1 HP every 40 ticks for most
  entities, 5 HP every 40 ticks for blaze/magma cube/
  strider. Wearing **any** leather armour piece (including
  leather horse armour) stops accumulation and reverses
  it as if outside. Immune: snow golems, strays, polar
  bears, withers, ender dragons (creakings also listed on
  current Wiki — `[verify]` against 26.1). Skeletons take
  no freeze damage; instead, after 140 frozen ticks they
  shake, and after a further 300 ticks inside (440 total,
  22 s) convert to a stray at full health, keeping held/
  worn items; bogged/parched do not convert. Player damage
  respects the `freezeDamage` gamerule. Death message:
  "[entity] froze to death".
- Piston interaction: despite being non-solid, push
  reaction is normal — pushed and pulled like a solid
  block. This is the trap for a naive "no collision =
  destroy on push" implementation.
- Placement/support: needs no support and does not fall;
  it can float. A snow layer cannot be placed on it.
  Powder snow above grass/mycelium/podzol switches the
  block below to its snowy texture (observer-detectable),
  reverting on removal — same derivation as snow layers.
- Pathfinding: most walking mobs treat it as solid while
  pathfinding (trapdoor-like) and voluntarily walk in,
  but do not jump up onto it; goats avoid it but are not
  immune.
- Generation: strip formations in grove and snowy slopes
  biomes; also in trial-chamber room `chamber_2`.
  Renewable via cauldrons: a cauldron under open sky in a
  snowy biome fills in 3 layers during snowfall; a full
  cauldron plus empty bucket yields a powder snow bucket.
  Entities standing in a powder-snow cauldron do not
  freeze, and leather boots do not stop them sinking in
  the cauldron.

## What is exact today

- Hardness 0.25, blast resistance 0.25, map colour 8,
  emission 0, Faithful tile 351 on all faces (present in
  both bundled 32x/64x packs; `powder_snow.png` verified
  in both Faithful clones).
- Drop is `None` by schema default, so mining/explosion
  yield nothing — correct, though unpinned and for the
  wrong stated reason (no comment records the bucket-only
  rule).
- Push reaction Normal (schema default) — correct and
  load-bearing; do not "fix" it when collision is removed.
- Defaults matching vanilla negatives: non-flammable
  0/0, not fuel, no gravity, no random tick, not
  replaceable.

## Gaps

1. **Solid cube instead of a medium (identity bug).**
   `opaque_cube("zc:powder_snow", 0.25, Shovel)` sets
   opacity 15 (Minecraft `filterLight` 1), full face
   occlusion, opaque render layer, `FullCube` shape, and
   `has_collision = true`. Consequences today: entities
   stand on it, light is fully blocked, neighbouring
   faces are culled, it counts as motion-blocking, and
   `is_redstone_conductor` (full cube + opaque) relays
   power like stone. The cobweb row (`cobweb_def`: full
   shape, no collision, opacity 1, no occlusion) is the
   existing template; powder snow additionally needs
   entity-conditional collision (leather boots / exempt
   species stand on top), which no current shape expresses
   — physics has no per-entity collision query, and the
   cobweb slowdown itself is still deferred ("movement
   slowdown deferred to physics medium query"). One shared
   medium query should serve cobweb, powder snow, soul
   sand, and fluids.
2. **Wrong item form.** `block_item("zc:powder_snow", …)`
   creates a stack-64 placeable block item that does not
   exist in Java. The real items are `bucket` (stack 16)
   and `powder_snow_bucket` (stack 1, places the block,
   returns empty bucket); neither exists, and there is no
   held-item use-on-block seam to fill/empty them, no
   item remainder concept, and no dispenser. Until buckets
   land the block is creative-only — but via an item
   Minecraft does not have, which also pollutes the
   creative inventory and `/give`.
3. **Shovel accelerates mining (bug).** `ToolTag::Shovel`
   makes shovels mine at tool speed; Minecraft has no
   effective tool — 8 ticks for everything. Fix is
   `ToolTag::None` with the pin that break ticks are
   tool-independent. Same clone-trap class as snow_block
   (which *is* shovel-mined and drops 4 snowballs —
   powder snow is the exception in its own family).
4. **No freezing system.** No frozen-tick counter on
   player or entities, no damage cadence, no leather
   armour (leather material exists; no armour items,
   equipment slots, or horse armour), no immunity set, no
   skeleton→stray conversion (no skeleton/stray mobs), no
   vignette/fog/shiver presentation, no `freezeDamage`
   gamerule, no death message. This is an entity-status
   system, not a block row; powder snow is its only 26.1
   source, so the block wave and the status wave are the
   same work.
5. **No fall-damage negation / slowdown.** Mob fall
   damage (`compute_fall_damage`) only knows water
   landing resets; the player takes no fall damage yet at
   all. Powder snow must reset fall distance on entry
   (including carpet-over-powder and leather boots), and
   the in-medium movement model (sink rate, horizontal
   slow, jump behaviour with/without boots) needs the
   medium query from gap 1 plus decompiled constants.
6. **No melt/extinguish interactions.** Water/lava contact
   does not destroy it (fluid behaviour knows
   cobble/obsidian/stone contact only; concrete-powder
   hardening is the sibling missing contact rule), and
   burning entities neither break it nor get extinguished
   (no `fire_ticks` on entities). Both need the immediate
   neighbour-update/contact seam already owed to sponge,
   dispenser, and concrete powder.
7. **No survival source.** Biome set is
   Ocean/Plains/Forest/Desert/RockyHills — no grove, no
   snowy slopes, no temperature/snowfall weather, no
   cauldron block, no trial chambers. Do not scatter it
   on RockyHills as parity: wrong biome, wrong formation
   (strips on slopes), and no renewable cauldron loop.
8. **Snowy-below derivation absent.** Grass/podzol snowy
   states exist (124/173) but nothing derives them from
   powder snow above; mycelium has no snowy state at all.
   Shared with the snow-layer wave.
9. **Sound group generic.** Landed `SoundGroup::Snow`;
   Minecraft has a dedicated `powder_snow` sound type.
   Data placeholder until the sound-variant wave; samples
   must be original/licensed.
10. **No pin tests.** Nothing names powder snow; the
    opaque-cube guard passes precisely because the wrong
    constructor was used. Pins must cover opacity,
    collision, tool-independence, no-drop, push reaction,
    and non-conduction.

## Plan (dependency order)

1. XS row correction in `zc-registry`: dedicated
   `powder_snow_def` (opacity 1, no occlusion, no
   collision, `ToolTag::None`), props arm records
   `drop = None` with the bucket-only comment,
   `spawn_surface = false`, pin tests. Keep push Normal.
   Decide with the owner whether the stack-64 block item
   is removed now (creative placement then needs
   `/setblock` until buckets) or kept as a labelled
   interim deviation — do not silently keep it.
2. Medium query in `zc-physics` (shared cobweb/powder
   snow/soul sand): per-entity inside-medium detection,
   velocity multipliers from decompiled constants
   `[verify]`, conditional top collision for leather
   boots and exempt species, fall-distance reset on
   entry. Player and mob movement both consume it.
3. Freezing status in `zc-sim`/`zc-entities`: frozen
   ticks +1/−2, cap 140, damage 1 HP/40 ticks (5 HP
   fire-mob set), immunity set, leather-armour negation,
   skeleton conversion timers, gamerule, presentation
   hooks (vignette/fog/hearts) in render/UI.
4. Buckets + use-on-block seam: `bucket`/`powder_snow_bucket`
   items with remainder handling, fill from block, place
   from bucket, dispenser behaviour with the dispenser
   wave. Armour items/equipment (leather set first) gate
   gaps 2–3's boot/armour rules.
5. Contact rules on the immediate-update seam: water/lava
   melt, burning-entity extinguish+break; snowy-below
   derivation with snow layers.
6. Generation with biomes/weather: grove + snowy slopes
   strip formations, cauldron snowfall filling (3 layers)
   as the renewable loop, trial-chamber room with
   structures.

`--` recommended held until at least steps 1–4 land
(medium movement + freezing + bucket loop); a white cube
that entities stand on is the opposite of this block.
Owner questions: interim block item keep/remove, and
whether freezing lands as its own status wave ahead of
the cauldron/biome work.

## Later-version record (outside the 26.1 target)

Live-Wiki material from 26.4 (Deep Freeze) must not be
back-ported: a general Freezing status effect/potion,
zombie→frostbite conversion in powder snow (440 ticks),
frostbites walking on powder snow, and revised immunity
lists. None exist in the 26.1 dump or BLOCK-LIST; they
arrive with the list extension when newer data is pulled.
