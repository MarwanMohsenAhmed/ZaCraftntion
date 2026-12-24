# R6b2 Brief: TNT explosions + pistons in `zc-behavior`

You are Neon. Extend the REAL `crates/zc-behavior` in the package.
Registry/world/sim guides-only labelled doubles; viewer.rs read-only
context (it already batch-relights >24-edit outcomes and drains the sim
queue). Design note first, then implement. Repeater/button/observer/
command block are later; do not build them.

## Groundwork in the guides

TNT id 56, TNT_PRIMED 57. Piston bases 58..=81 via
`builtin::piston_state(sticky, extended, facing)`, heads 82..=87 via
`piston_head_state(facing)`; facing 0=Up 1=Down 2=South 3=North 4=East
5=West = `Direction::index`; helpers `is_piston_base`, `piston_facing`,
`piston_is_sticky`, `piston_is_extended`, `is_piston_head`. Redstone core
(R6b1) already computes sources/wire/strong/weak power in redstone.rs;
reuse its power queries, do not duplicate a second power model.

## TNT (pinned v1)

- Priming: unprimed TNT adjacent to power (source, wire power > 0, or
  strongly powered solid) becomes TNT_PRIMED and schedules its explosion
  after 80 ticks (4 s) at priority 0. Primed TNT ignores further power.
  Breaking primed TNT before the fuse ends cancels it (update finds air).
- Explosion at primed TNT update: remove the TNT, destroy every block in
  the sphere radius 4.0 around its centre whose hardness is in [0, 50)
  (bedrock -1 and obsidian 50 survive; fluids survive and shield nothing
  in v1; air skipped). Deterministic scan order (document it).
- Chain: TNT (unprimed) inside the radius becomes primed with a shorter
  deterministic fuse: 10 + (hash of position mod 21) ticks, documented
  hash, no RNG state. Primed TNT inside radius keeps its fuse.
- Wake-ups: schedule neighbours of every destroyed/primed cell so fluids
  flow in, sand falls, wire depowers, pistons react. Deduplicate.
- Bounds: explosion outcome edits <= 300, schedules <= 512 (document exact
  caps; sphere r=4 has at most 257 cells). Other updates keep R6a/R6b1
  caps. No entity damage/knockback/drops in v1 (entities stage).
- Unloaded chunks: never write/schedule across; explosion clips at border.

## Pistons (pinned v1)

- Power: piston base powered like a lamp (adjacent source / wire > 0 /
  strongly powered solid), except power arriving through its own head
  cell does not count. Delay 2 ticks, priority -4.
- Extend (retracted + powered): line of up to 12 movable blocks in facing
  direction shifts one cell; head placed in front; base becomes extended.
  Movable = hardness in [0, 50) full cubes and props; immovable =
  bedrock, obsidian, extended piston base, piston head, primed TNT.
  Fluids, wire, torch, lever in the line are destroyed (popped to air,
  no drops) rather than pushed, and do not count toward the 12. If the
  13th cell is occupied by a movable block or any immovable blocks the
  line, extension fails silently (no partial edits) and retries on next
  neighbour change.
- Retract (extended + unpowered): head removed, base retracted. Sticky:
  the block directly in front of the head (if movable, not immovable)
  is pulled one cell toward the base. Normal piston leaves it.
- Pushed/pulled blocks wake neighbours (fluids, falling, redstone, TNT
  priming check, other pistons). A piston pushed by another piston keeps
  its state; extended pistons are immovable so no head desync in v1.
- Determinism, borders, bounds as before; document per-call caps
  (extend max edits = 12 moves x2 + head + base, schedules bounded).

## Tests required (minimum)

- Lever powers TNT: primes, explodes after exactly 80 ticks, crater
  radius/hardness rules exact (stone destroyed, obsidian/bedrock/water
  survive), queue settles.
- Chain: second TNT in radius primes with documented short fuse and
  explodes later; TNT outside radius untouched.
- Breaking primed TNT cancels explosion.
- Piston extends pushing 1, 12 blocks; 13 blocks or obsidian in line =
  no move; pushes sand column then sand falls after; wire in line pops.
- Retract normal leaves block; sticky pulls it back; sticky with
  obsidian in front retracts without pulling.
- Piston powered through strong solid; depower retracts; head cell power
  does not self-power.
- Explosion wakes falling sand above crater and fluid beside it.
- Determinism: scripted sequence twice = identical edits.
- All existing fluid/falling/redstone tests pass unchanged.

## Deliverable

ONE zip `zacraftntion-r6b2-tnt-piston.zip`: `crates/zc-behavior`,
updated `docs/guides/zc-behavior.md`, design note, `R6B2-REPORT.md`
(rules as implemented, caps, exact fmt/clippy/test/bench, deferred, zip
size + SHA-256). Edition 2021, forbid unsafe, zero deps, English.
Delete target/, publish nothing. Bench one explosion and one 12-push.
