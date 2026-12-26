//! Rich deterministic mob AI goals, spawning/despawning rules, baby growth,
//! breeding, taming, horse riding, bee pollination, axolotl play-dead, warden
//! vibration anger, villager gossip/professions, and boss stubs (Wither & Ender Dragon).

use zc_physics::Vec3;

use crate::mobs::{MobCategory, MobKind};

/// Baby-to-adult growth duration in ticks (20 minutes at 20 TPS).
pub const BABY_GROWTH_TICKS: i32 = -24_000;

/// Maximum leash distance before snapping.
pub const MOB_LEASH_MAX_DIST: f64 = 10.0;

/// Creeper fuse duration in ticks (1.5 seconds).
pub const CREEPER_FUSE_TICKS: u8 = 30;

/// Rich per-mob extended state stored alongside compact `Entity` records.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, PartialEq)]
pub struct MobExtra {
    /// Specific mob kind (`85` Minecraft Java 26.1 mobs).
    pub mob_kind: MobKind,
    /// Optional custom name applied via name tag (also sets `persistent = true`).
    pub custom_name: Option<String>,
    /// Prevents natural distance despawning when `true`.
    pub persistent: bool,
    /// Active leash anchor position (player or fence post).
    pub leashed_to: Option<Vec3>,
    /// Growth counter (`< 0` = baby, `0` = adult).
    pub baby_ticks: i32,
    /// Remaining love-mode ticks after feeding a breeding item.
    pub love_ticks: u16,
    /// Cooldown ticks before this mob can breed again.
    pub breed_cooldown: u16,
    /// True if tamed by a player (wolf, cat, horse, donkey, mule, parrot).
    pub tamed: bool,
    /// True if ordered to sit (wolf, cat, parrot).
    pub sitting: bool,
    /// Owner identifier (0 = none).
    pub owner_id: u64,
    /// True if wearing a saddle (pig, strider, horse, donkey, mule, camel).
    pub saddled: bool,
    /// Horse taming temper (`0..=100`).
    pub horse_temper: u8,
    /// Creeper active fuse (`0..=30`).
    pub creeper_fuse: u8,
    /// Cooldown ticks until next ranged attack (skeleton/stray/bogged/pillager/blaze/ghast/breeze/wither).
    pub ranged_cooldown: u16,
    /// Remaining anger ticks for neutral mobs.
    pub anger_ticks: u16,
    /// Warden vibration anger meter (`0..=150`; `>= 80` triggers pursuit & sonic boom).
    pub warden_anger: u8,
    /// True if bee is carrying pollen back to its hive.
    pub bee_has_nectar: bool,
    /// Linked beehive block coordinates for a bee.
    pub bee_hive_pos: Option<[i32; 3]>,
    /// Remaining ticks of Axolotl "playing dead" regeneration state.
    pub axolotl_play_dead_ticks: u16,
    /// Villager profession index (`0..=12`, matches `zc-items` `VillagerProfession`).
    pub villager_profession: u8,
    /// Villager gossip reputation score (`-100..=100`; positive = discount, negative = markup).
    pub villager_gossip: i32,
    /// Boss phase (`0` = normal/circling, `1` = half-health shield / dragon perched).
    pub boss_phase: u8,
    /// Procedural animation walk cycle phase (radians).
    pub walk_phase: f32,
    /// Procedural head yaw offset (radians).
    pub head_yaw: f32,
    /// Procedural head pitch (radians).
    pub head_pitch: f32,
}

impl MobExtra {
    /// Creates default extended state for `mob_kind`.
    #[must_use]
    pub const fn new(mob_kind: MobKind) -> Self {
        Self {
            mob_kind,
            custom_name: None,
            persistent: false,
            leashed_to: None,
            baby_ticks: 0,
            love_ticks: 0,
            breed_cooldown: 0,
            tamed: false,
            sitting: false,
            owner_id: 0,
            saddled: false,
            horse_temper: 0,
            creeper_fuse: 0,
            ranged_cooldown: 0,
            anger_ticks: 0,
            warden_anger: 0,
            bee_has_nectar: false,
            bee_hive_pos: None,
            axolotl_play_dead_ticks: 0,
            villager_profession: 0,
            villager_gossip: 0,
            boss_phase: 0,
            walk_phase: 0.0,
            head_yaw: 0.0,
            head_pitch: 0.0,
        }
    }

    /// Creates a baby mob (`baby_ticks = -24_000`).
    #[must_use]
    pub const fn new_baby(mob_kind: MobKind) -> Self {
        let mut e = Self::new(mob_kind);
        e.baby_ticks = BABY_GROWTH_TICKS;
        e
    }

    /// Returns `true` if this mob is currently a baby.
    #[must_use]
    pub const fn is_baby(&self) -> bool {
        self.baby_ticks < 0
    }

    /// Advances baby growth, love/breed timers, anger, and axolotl play-dead by 1 tick.
    pub fn tick_timers(&mut self) {
        if self.baby_ticks < 0 {
            self.baby_ticks += 1;
        }
        self.love_ticks = self.love_ticks.saturating_sub(1);
        self.breed_cooldown = self.breed_cooldown.saturating_sub(1);
        self.ranged_cooldown = self.ranged_cooldown.saturating_sub(1);
        self.anger_ticks = self.anger_ticks.saturating_sub(1);
        self.axolotl_play_dead_ticks = self.axolotl_play_dead_ticks.saturating_sub(1);
    }

    /// Feeds a breeding/tempt item: accelerates baby growth by 10% or enters love mode if adult.
    pub fn feed_breed_item(&mut self, item_key: &str) -> bool {
        let def = self.mob_kind.def();
        if !def.breed_items.contains(&item_key) {
            return false;
        }
        if self.baby_ticks < 0 {
            let accel = (-self.baby_ticks / 10).max(1);
            self.baby_ticks = (self.baby_ticks + accel).min(0);
            return true;
        }
        if self.breed_cooldown == 0 && self.love_ticks == 0 {
            self.love_ticks = 600;
            return true;
        }
        false
    }

    /// Attempts to tame this mob with `item_key` and deterministic `roll` (`0..100`).
    pub fn try_tame(&mut self, item_key: &str, owner_id: u64, roll_pct: u8) -> bool {
        if self.tamed {
            return false;
        }
        let def = self.mob_kind.def();
        if !def.tame_items.contains(&item_key) {
            return false;
        }
        if matches!(
            self.mob_kind,
            MobKind::Horse | MobKind::Donkey | MobKind::Mule
        ) {
            self.horse_temper = self.horse_temper.saturating_add(25).min(100);
            if self.horse_temper >= 100 || roll_pct < self.horse_temper {
                self.tamed = true;
                self.owner_id = owner_id;
                self.persistent = true;
                return true;
            }
            return false;
        }
        // Wolf / Cat / Parrot: 33% chance per item.
        if roll_pct < 33 {
            self.tamed = true;
            self.owner_id = owner_id;
            self.persistent = true;
            return true;
        }
        false
    }

    /// Applies a custom name tag, marking the mob persistent.
    ///
    /// # Errors
    /// Returns an error if `name` is empty or whitespace-only.
    pub fn apply_name_tag(&mut self, name: &str) -> Result<(), &'static str> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("name tag cannot be empty");
        }
        self.custom_name = Some(trimmed.to_owned());
        self.persistent = true;
        Ok(())
    }

    /// Updates villager gossip reputation (`-100..=100`) and returns the emerald price adjustment
    /// (negative = discount, positive = markup).
    pub fn record_villager_gossip(&mut self, delta: i32) -> i32 {
        self.villager_gossip = (self.villager_gossip + delta).clamp(-100, 100);
        -(self.villager_gossip / 10)
    }

    /// Registers a sculk vibration heard by a Warden, increasing `warden_anger` (`0..=150`).
    pub fn warden_hear_vibration(&mut self, is_projectile: bool) -> u8 {
        let gain = if is_projectile { 10 } else { 35 };
        self.warden_anger = self.warden_anger.saturating_add(gain).min(150);
        self.warden_anger
    }

    /// Checks leash tension against `mob_pos`; returns `true` if the leash snapped.
    pub fn check_leash_snap(&mut self, mob_pos: Vec3) -> bool {
        let Some(anchor) = self.leashed_to else {
            return false;
        };
        let dx = mob_pos.x - anchor.x;
        let dy = mob_pos.y - anchor.y;
        let dz = mob_pos.z - anchor.z;
        if (dx * dx + dy * dy + dz * dz).sqrt() > MOB_LEASH_MAX_DIST {
            self.leashed_to = None;
            return true;
        }
        false
    }
}

/// Checks if two mobs in love mode can breed, resetting both and setting 5-minute cooldowns.
pub fn try_breed_pair(a: &mut MobExtra, b: &mut MobExtra) -> Option<MobExtra> {
    if a.mob_kind != b.mob_kind || a.is_baby() || b.is_baby() {
        return None;
    }
    if a.love_ticks == 0 || b.love_ticks == 0 {
        return None;
    }
    a.love_ticks = 0;
    b.love_ticks = 0;
    a.breed_cooldown = 6000;
    b.breed_cooldown = 6000;
    Some(MobExtra::new_baby(a.mob_kind))
}

/// Primary AI goal selected for one tick of a mob's brain.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum MobGoalAction {
    /// Standing idle.
    Idle,
    /// Wandering along current heading.
    Wander,
    /// Fleeing from attacker/threat.
    Flee,
    /// Following tamed owner.
    FollowOwner,
    /// Approaching player holding a tempt/breed item.
    Tempt,
    /// Moving to mate while in love mode.
    Breed,
    /// Moving in for melee attack (damage amount).
    MeleeAttack(f32),
    /// Firing a ranged projectile (arrow, snowball, fireball, wind charge, wither skull).
    RangedAttack(&'static str),
    /// Creeper fuse ignited (`fuse_ticks`), detonates when `explodes == true`.
    CreeperFuse {
        /// Current fuse ticks (`1..=30`).
        fuse: u8,
        /// True on the detonation tick (`fuse == 30`).
        explodes: bool,
    },
    /// Spider/cave spider climbing vertical wall.
    SpiderClimb,
    /// Enderman teleporting to a deterministic offset `(dx, dy, dz)`.
    EndermanTeleport([f64; 3]),
    /// Bee pollinating a flower or returning nectar to hive.
    BeePollinate {
        /// True when returning to hive with pollen.
        returning_to_hive: bool,
    },
    /// Axolotl playing dead in water (regenerates health).
    AxolotlPlayDead,
    /// Warden unleashing ranged Sonic Boom (10 magic damage).
    WardenSonicBoom,
    /// Boss special attack (Wither skull barrage / Ender Dragon breath or crystal heal).
    BossSpecial {
        /// Boss phase (`0` or `1`).
        phase: u8,
        /// Damage or heal value.
        magnitude: f32,
    },
    /// Controlled mount ride (horse/camel/pig/strider/happy ghast).
    MountRide {
        /// Forward speed.
        speed: f64,
        /// Jump impulse (`> 0.0` when jumping).
        jump: f64,
    },
}

/// Evaluates one deterministic AI decision tick for a mob.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn step_mob_goal(
    extra: &mut MobExtra,
    pos: Vec3,
    target_pos: Option<Vec3>,
    blocked_horizontally: bool,
    in_water: bool,
    took_damage_this_tick: bool,
    held_item_key: Option<&str>,
    health: f32,
    rng_roll: u64,
) -> MobGoalAction {
    let kind = extra.mob_kind;
    let def = kind.def();
    let dist_sq = target_pos.map_or(f64::INFINITY, |t| {
        let dx = t.x - pos.x;
        let dy = t.y - pos.y;
        let dz = t.z - pos.z;
        dx * dx + dy * dy + dz * dz
    });

    // Bosses: Wither & Ender Dragon.
    if kind == MobKind::Wither {
        extra.boss_phase = u8::from(health <= def.max_health * 0.5);
        if dist_sq <= 32.0 * 32.0 && extra.ranged_cooldown == 0 {
            extra.ranged_cooldown = 40;
            return MobGoalAction::BossSpecial {
                phase: extra.boss_phase,
                magnitude: 8.0,
            };
        }
        return MobGoalAction::Wander;
    }
    if kind == MobKind::EnderDragon {
        extra.boss_phase = u8::from(rng_roll.is_multiple_of(5));
        if dist_sq <= 40.0 * 40.0 {
            return MobGoalAction::BossSpecial {
                phase: extra.boss_phase,
                magnitude: if extra.boss_phase == 1 { 6.0 } else { 10.0 },
            };
        }
        return MobGoalAction::Wander;
    }

    // Warden vibration anger & Sonic Boom.
    if kind == MobKind::Warden {
        if extra.warden_anger >= 80 && dist_sq <= 15.0 * 15.0 {
            if dist_sq <= 2.5 * 2.5 {
                return MobGoalAction::MeleeAttack(def.attack_damage);
            }
            if extra.ranged_cooldown == 0 {
                extra.ranged_cooldown = 60;
                return MobGoalAction::WardenSonicBoom;
            }
        }
        return MobGoalAction::Wander;
    }

    // Creeper fuse & explosion.
    if kind == MobKind::Creeper {
        if dist_sq <= 3.0 * 3.0 || (extra.creeper_fuse > 0 && dist_sq <= 7.0 * 7.0) {
            extra.creeper_fuse = extra.creeper_fuse.saturating_add(1).min(CREEPER_FUSE_TICKS);
            return MobGoalAction::CreeperFuse {
                fuse: extra.creeper_fuse,
                explodes: extra.creeper_fuse >= CREEPER_FUSE_TICKS,
            };
        }
        extra.creeper_fuse = extra.creeper_fuse.saturating_sub(1);
        return MobGoalAction::Wander;
    }

    // Enderman teleport on water contact or damage.
    if kind == MobKind::Enderman && (in_water || took_damage_this_tick) {
        let dx = f64::from((rng_roll & 0x1F) as u8) - 16.0;
        let dz = f64::from(((rng_roll >> 5) & 0x1F) as u8) - 16.0;
        return MobGoalAction::EndermanTeleport([dx, 0.0, dz]);
    }

    // Spider / Cave Spider wall climb when horizontally blocked.
    if matches!(kind, MobKind::Spider | MobKind::CaveSpider)
        && blocked_horizontally
        && dist_sq <= 16.0 * 16.0
    {
        return MobGoalAction::SpiderClimb;
    }

    // Axolotl play dead when damaged in water.
    if kind == MobKind::Axolotl {
        if took_damage_this_tick && in_water {
            extra.axolotl_play_dead_ticks = 200;
        }
        if extra.axolotl_play_dead_ticks > 0 {
            return MobGoalAction::AxolotlPlayDead;
        }
    }

    // Bee pollination cycle.
    if kind == MobKind::Bee && extra.anger_ticks == 0 {
        if extra.bee_has_nectar {
            return MobGoalAction::BeePollinate {
                returning_to_hive: true,
            };
        }
        if rng_roll.is_multiple_of(8) {
            extra.bee_has_nectar = true;
            return MobGoalAction::BeePollinate {
                returning_to_hive: false,
            };
        }
    }

    // Ranged hostiles (Skeleton, Stray, Bogged, Pillager, Blaze, Ghast, Breeze, Witch, Illusioner).
    if matches!(
        kind,
        MobKind::Skeleton
            | MobKind::Stray
            | MobKind::Bogged
            | MobKind::Pillager
            | MobKind::Blaze
            | MobKind::Ghast
            | MobKind::Breeze
            | MobKind::Witch
            | MobKind::Illusioner
    ) && dist_sq <= 16.0 * 16.0
    {
        if extra.ranged_cooldown == 0 {
            extra.ranged_cooldown = 40;
            let proj = match kind {
                MobKind::Blaze | MobKind::Ghast => "zc:fire_charge",
                MobKind::Breeze => "zc:wind_charge",
                MobKind::Witch => "zc:splash_potion",
                _ => "zc:arrow",
            };
            return MobGoalAction::RangedAttack(proj);
        }
        return MobGoalAction::Wander;
    }

    // Tamed sit / follow owner.
    if extra.tamed {
        if extra.sitting {
            return MobGoalAction::Idle;
        }
        if dist_sq > 10.0 * 10.0 && dist_sq < 64.0 * 64.0 {
            return MobGoalAction::FollowOwner;
        }
    }

    // Love mode breeding.
    if extra.love_ticks > 0 {
        return MobGoalAction::Breed;
    }

    // Tempted by player holding breed item.
    if let Some(held) = held_item_key {
        if dist_sq <= 10.0 * 10.0 && def.breed_items.contains(&held) {
            return MobGoalAction::Tempt;
        }
    }

    // Hostile or provoked Neutral (including Iron Golem & Wolf) melee attack.
    let hostile_active = def.category == MobCategory::Hostile
        || (def.category == MobCategory::Neutral && extra.anger_ticks > 0);
    if hostile_active && def.attack_damage > 0.0 && dist_sq <= 16.0 * 16.0 {
        return MobGoalAction::MeleeAttack(def.attack_damage);
    }

    // Passive flee when damaged.
    if def.category == MobCategory::Passive && took_damage_this_tick {
        return MobGoalAction::Flee;
    }

    MobGoalAction::Wander
}

/// Computes ridden mount motion when a player rides a tamed/saddled horse, camel, or pig.
#[must_use]
pub fn compute_mount_ride(
    extra: &MobExtra,
    forward_input: f64,
    jump_charge: f32,
) -> Option<MobGoalAction> {
    if !extra.saddled {
        return None;
    }
    let speed = extra.mob_kind.def().walk_speed * 1.6 * forward_input.clamp(-0.5, 1.0);
    let jump = if jump_charge > 0.0
        && matches!(
            extra.mob_kind,
            MobKind::Horse | MobKind::Donkey | MobKind::Mule | MobKind::Camel
        ) {
        f64::from(jump_charge.clamp(0.0, 1.0)) * 0.95
    } else {
        0.0
    };
    Some(MobGoalAction::MountRide { speed, jump })
}

// ---------------------------------------------------------------------------
// Spawning & Despawning Rules
// ---------------------------------------------------------------------------

/// Vanilla per-category mob spawn caps (single-player chunk sphere).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SpawnCapConfig {
    /// Hostile monster cap (vanilla 70).
    pub monster: usize,
    /// Passive creature cap (vanilla 10).
    pub creature: usize,
    /// Ambient bat cap (vanilla 15).
    pub ambient: usize,
    /// Water creature cap (vanilla 5).
    pub water_creature: usize,
    /// Water ambient fish cap (vanilla 20).
    pub water_ambient: usize,
}

impl Default for SpawnCapConfig {
    fn default() -> Self {
        Self {
            monster: 70,
            creature: 10,
            ambient: 15,
            water_creature: 5,
            water_ambient: 20,
        }
    }
}

/// Evaluates vanilla spawning rules (category cap, light level, biome eligibility).
#[must_use]
pub fn can_spawn_mob(
    kind: MobKind,
    block_light: u8,
    sky_light: u8,
    biome: &str,
    current_category_count: usize,
    caps: SpawnCapConfig,
) -> bool {
    let def = kind.def();
    let cap = match def.category {
        MobCategory::Hostile => caps.monster,
        MobCategory::Passive | MobCategory::Neutral => caps.creature,
        MobCategory::Ambient => caps.ambient,
        MobCategory::WaterCreature => caps.water_creature,
        MobCategory::WaterAmbient => caps.water_ambient,
        MobCategory::Boss => return false, // Bosses never spawn naturally.
    };
    if current_category_count >= cap {
        return false;
    }
    if !def.biomes.is_empty() && !def.biomes.contains(&biome) {
        return false;
    }
    match def.category {
        MobCategory::Hostile => block_light == 0 && sky_light <= 7,
        MobCategory::Passive => block_light.max(sky_light) >= 9,
        MobCategory::Ambient => block_light.max(sky_light) <= 3,
        MobCategory::Neutral | MobCategory::WaterCreature | MobCategory::WaterAmbient => true,
        MobCategory::Boss => false,
    }
}

/// Natural despawn check outcome.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DespawnOutcome {
    /// Keep entity alive.
    Keep,
    /// Despawn entity immediately.
    Despawn,
}

/// Evaluates vanilla distance-based despawning rules.
///
/// - Persistent, tamed, or custom-named mobs never despawn.
/// - Beyond 128 blocks: instant despawn.
/// - Between 32 and 128 blocks after 600 idle ticks: 1/800 chance per tick (`rng_roll % 800 == 0`).
#[must_use]
pub fn check_despawn(
    distance_to_player: f64,
    extra: &MobExtra,
    age_ticks: u64,
    rng_roll: u64,
) -> DespawnOutcome {
    if extra.persistent
        || extra.tamed
        || extra.custom_name.is_some()
        || extra.mob_kind.def().category == MobCategory::Boss
    {
        return DespawnOutcome::Keep;
    }
    if distance_to_player > 128.0 {
        return DespawnOutcome::Despawn;
    }
    if distance_to_player > 32.0 && age_ticks >= 600 && rng_roll.is_multiple_of(800) {
        return DespawnOutcome::Despawn;
    }
    DespawnOutcome::Keep
}
