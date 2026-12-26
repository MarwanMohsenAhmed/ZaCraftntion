//! Wave B deterministic item logic covering all 93 specialized items:
//! throwables & fireworks, bundles, mount & companion gear, minecarts & boats,
//! books & debug stick, navigation/maps/clock, and special utility/entity items.

use zc_registry::{builtin, BlockStateId, Registry};

use crate::{
    item_by_key, item_def, ActiveEffects, ArmorLoadout, ArmorSlot, ItemId, ItemStack,
    StatusEffectInstance, StatusEffectKind,
};

// ---------------------------------------------------------------------------
// 0. Unified Wave B Item Classifier (covers all 93 ITEM-LIST Wave B keys)
// ---------------------------------------------------------------------------

/// High-level logic category for the 93 Wave B specialized items.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum WaveBItemCategory {
    /// Snowball, egg variants, fire charge, wind charge.
    Throwable,
    /// Firework rocket or firework star.
    Firework,
    /// Default or dyed bundle (17 variants).
    Bundle,
    /// Saddle, wolf armor, horse armor, or dyed harness (23 variants).
    MountGear,
    /// Rail-bound minecart (6 variants).
    Minecart,
    /// Water-bound boat or bamboo raft (18 variants).
    BoatOrRaft,
    /// Writable, written, enchanted, or knowledge book.
    Book,
    /// Debug stick state cycler.
    DebugStick,
    /// Compass, recovery compass, clock, empty map, or filled map.
    Navigation,
    /// Totem of undying.
    Totem,
    /// Goat horn.
    GoatHorn,
    /// Placeable world entity item (armor stand, item frame, painting, end crystal).
    PlaceableEntity,
    /// Mob interaction utility (lead, name tag).
    MobUtility,
}

/// Returns the Wave B logic category for an item key (accepts `"zc:..."` or bare name).
#[must_use]
pub fn wave_b_item_category(key: &str) -> Option<WaveBItemCategory> {
    let bare = key.strip_prefix("zc:").unwrap_or(key);
    if is_bundle_key(bare) {
        return Some(WaveBItemCategory::Bundle);
    }
    if is_harness_key(bare) || horse_armor_defense(bare).is_some() {
        return Some(WaveBItemCategory::MountGear);
    }
    if minecart_kind_for_key(bare).is_some() {
        return Some(WaveBItemCategory::Minecart);
    }
    if boat_spec_for_key(bare).is_some() {
        return Some(WaveBItemCategory::BoatOrRaft);
    }
    match bare {
        "snowball" | "egg" | "blue_egg" | "brown_egg" | "fire_charge" | "wind_charge" => {
            Some(WaveBItemCategory::Throwable)
        }
        "firework_rocket" | "firework_star" => Some(WaveBItemCategory::Firework),
        "saddle" | "wolf_armor" => Some(WaveBItemCategory::MountGear),
        "writable_book" | "written_book" | "enchanted_book" | "knowledge_book" => {
            Some(WaveBItemCategory::Book)
        }
        "debug_stick" => Some(WaveBItemCategory::DebugStick),
        "compass" | "recovery_compass" | "clock" | "map" | "filled_map" => {
            Some(WaveBItemCategory::Navigation)
        }
        "totem_of_undying" => Some(WaveBItemCategory::Totem),
        "goat_horn" => Some(WaveBItemCategory::GoatHorn),
        "armor_stand" | "item_frame" | "glow_item_frame" | "painting" | "end_crystal" => {
            Some(WaveBItemCategory::PlaceableEntity)
        }
        "lead" | "name_tag" => Some(WaveBItemCategory::MobUtility),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 1. Throwables, Explosives & Fireworks (8 items)
// ---------------------------------------------------------------------------

/// Throwable non-pearl projectile or charge kind.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ThrowableKind {
    /// Snowball: knocks back entities, deals 3 damage to blazes.
    Snowball,
    /// Temperate chicken egg: 1/8 chance to hatch a temperate chick.
    Egg,
    /// Cold-biome blue egg: 1/8 chance to hatch a cold chick.
    BlueEgg,
    /// Warm-biome brown egg: 1/8 chance to hatch a warm chick.
    BrownEgg,
    /// Fire charge: ignites a targeted block face or launches a small fireball.
    FireCharge,
    /// Wind charge: launches a wind burst causing knockback and toggling redstone blocks.
    WindCharge,
}

/// Maps a throwable item key to its [`ThrowableKind`].
#[must_use]
pub fn throwable_kind_for_key(key: &str) -> Option<ThrowableKind> {
    match key.strip_prefix("zc:").unwrap_or(key) {
        "snowball" => Some(ThrowableKind::Snowball),
        "egg" => Some(ThrowableKind::Egg),
        "blue_egg" => Some(ThrowableKind::BlueEgg),
        "brown_egg" => Some(ThrowableKind::BrownEgg),
        "fire_charge" => Some(ThrowableKind::FireCharge),
        "wind_charge" => Some(ThrowableKind::WindCharge),
        _ => None,
    }
}

/// Deterministic outcome when a throwable hits an entity or block.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ThrowableImpact {
    /// Damage dealt to the hit entity (`0.0` for normal snowballs/eggs, `3.0` vs blaze, `1.0` for wind charge).
    pub entity_damage: f32,
    /// Knockback impulse magnitude.
    pub knockback: f32,
    /// Number of chicks spawned on impact (`0`, `1`, or `4` on 1/256 quad-hatch).
    pub hatched_chicks: u8,
    /// Chicken biome variant (`"temperate"`, `"cold"`, `"warm"`) if `hatched_chicks > 0`.
    pub chick_variant: Option<&'static str>,
    /// True if impact ignites the hit block face (`fire_charge`).
    pub ignites_block: bool,
    /// True if impact triggers nearby levers/buttons/doors/trapdoors/gates (`wind_charge`).
    pub triggers_redstone_burst: bool,
}

/// Resolves a deterministic throwable impact given `kind`, whether the hit target
/// is a blaze, and a deterministic `roll` (`0..256`).
#[must_use]
pub const fn resolve_throwable_impact(
    kind: ThrowableKind,
    target_is_blaze: bool,
    roll_u8: u8,
) -> ThrowableImpact {
    match kind {
        ThrowableKind::Snowball => ThrowableImpact {
            entity_damage: if target_is_blaze { 3.0 } else { 0.0 },
            knockback: 0.4,
            hatched_chicks: 0,
            chick_variant: None,
            ignites_block: false,
            triggers_redstone_burst: false,
        },
        ThrowableKind::Egg | ThrowableKind::BlueEgg | ThrowableKind::BrownEgg => {
            let hatched_chicks = if roll_u8 == 0 {
                4
            } else if roll_u8 < 32 {
                1
            } else {
                0
            };
            let chick_variant = if hatched_chicks > 0 {
                Some(match kind {
                    ThrowableKind::BlueEgg => "cold",
                    ThrowableKind::BrownEgg => "warm",
                    _ => "temperate",
                })
            } else {
                None
            };
            ThrowableImpact {
                entity_damage: 0.0,
                knockback: 0.4,
                hatched_chicks,
                chick_variant,
                ignites_block: false,
                triggers_redstone_burst: false,
            }
        }
        ThrowableKind::FireCharge => ThrowableImpact {
            entity_damage: 5.0,
            knockback: 0.3,
            hatched_chicks: 0,
            chick_variant: None,
            ignites_block: true,
            triggers_redstone_burst: false,
        },
        ThrowableKind::WindCharge => ThrowableImpact {
            entity_damage: 1.0,
            knockback: 1.2,
            hatched_chicks: 0,
            chick_variant: None,
            ignites_block: false,
            triggers_redstone_burst: true,
        },
    }
}

/// Shape of a firework star explosion.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum FireworkShape {
    /// Small spherical burst.
    SmallBall,
    /// Large spherical burst.
    LargeBall,
    /// Star-shaped burst.
    Star,
    /// Creeper face burst.
    Creeper,
    /// Random directional burst.
    Burst,
}

/// Metadata for a crafted `firework_star`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FireworkStar {
    /// Burst shape.
    pub shape: FireworkShape,
    /// Primary RGB color (`0xRRGGBB`).
    pub color_rgb: u32,
    /// Optional fade RGB color.
    pub fade_rgb: Option<u32>,
    /// Flicker/twinkle flag.
    pub twinkle: bool,
    /// Trail flag.
    pub trail: bool,
}

/// Metadata for a `firework_rocket`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FireworkRocket {
    /// Flight duration tier (`1..=3`).
    pub flight_duration: u8,
    /// Attached firework stars (causes area burst damage if non-empty).
    pub stars: Vec<FireworkStar>,
}

/// Outcome of using a `firework_rocket`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FireworkUseResult {
    /// Forward elytra boost velocity added when gliding (0.0 if launched from block).
    pub elytra_boost_speed: f32,
    /// Flight fuse in ticks before burst (`10 * flight_duration + 10`).
    pub fuse_ticks: u16,
    /// Explosion damage dealt to nearby entities (5.0 + 2.0 per extra star; 0.0 if no stars).
    pub burst_damage: f32,
}

/// Uses a `firework_rocket`, either boosting an active elytra glide or launching into the air.
#[must_use]
pub fn use_firework_rocket(rocket: &FireworkRocket, is_gliding: bool) -> FireworkUseResult {
    let duration = rocket.flight_duration.clamp(1, 3);
    let fuse_ticks = u16::from(duration) * 10 + 10;
    let burst_damage = if rocket.stars.is_empty() {
        0.0
    } else {
        5.0 + 2.0
            * f32::from(u16::try_from(rocket.stars.len().saturating_sub(1)).unwrap_or(u16::MAX))
    };
    let elytra_boost_speed = if is_gliding {
        1.5 + 0.25 * f32::from(duration - 1)
    } else {
        0.0
    };
    FireworkUseResult {
        elytra_boost_speed,
        fuse_ticks,
        burst_damage,
    }
}

// ---------------------------------------------------------------------------
// 2. Bundles (17 items: bundle + 16 dyed bundles)
// ---------------------------------------------------------------------------

/// Maximum weight capacity of a bundle (equivalent to 64 full-stack items).
pub const BUNDLE_MAX_WEIGHT: u16 = 64;

/// Returns `true` if `key` is `bundle` or any of the 16 dyed `*_bundle` items.
#[must_use]
pub fn is_bundle_key(key: &str) -> bool {
    let bare = key.strip_prefix("zc:").unwrap_or(key);
    bare == "bundle"
        || matches!(
            bare,
            "white_bundle"
                | "orange_bundle"
                | "magenta_bundle"
                | "light_blue_bundle"
                | "yellow_bundle"
                | "lime_bundle"
                | "pink_bundle"
                | "gray_bundle"
                | "light_gray_bundle"
                | "cyan_bundle"
                | "purple_bundle"
                | "blue_bundle"
                | "brown_bundle"
                | "green_bundle"
                | "red_bundle"
                | "black_bundle"
        )
}

/// Per-unit weight of an item inside a bundle (`64 / max_stack`, min 1; nested bundle base = 4).
#[must_use]
pub fn bundle_unit_weight(item: ItemId) -> u16 {
    let Some(def) = item_def(item) else {
        return 1;
    };
    if is_bundle_key(def.key) {
        return 4;
    }
    let max_stack = u16::from(def.max_stack.max(1));
    (BUNDLE_MAX_WEIGHT / max_stack).max(1)
}

/// Deterministic LIFO weight-capped container state for a bundle item.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BundleContents {
    /// Stored stacks in insertion order (last element is popped first).
    pub items: Vec<ItemStack>,
}

impl BundleContents {
    /// Current total weight used (`0..=64`).
    #[must_use]
    pub fn weight(&self) -> u16 {
        self.items
            .iter()
            .map(|s| bundle_unit_weight(s.item) * u16::from(s.count))
            .sum()
    }

    /// Remaining free weight (`0..=64`).
    #[must_use]
    pub fn remaining_weight(&self) -> u16 {
        BUNDLE_MAX_WEIGHT.saturating_sub(self.weight())
    }

    /// True if no items are stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// True if no additional item can fit.
    #[must_use]
    pub fn is_full(&self) -> bool {
        self.remaining_weight() == 0
    }

    /// Inserts as many units from `stack` as fit within the 64-weight cap.
    /// Returns the number of items inserted.
    pub fn insert(&mut self, stack: &mut ItemStack) -> u8 {
        if stack.count == 0 {
            return 0;
        }
        let unit = bundle_unit_weight(stack.item);
        let fit = (self.remaining_weight() / unit).min(u16::from(stack.count)) as u8;
        if fit == 0 {
            return 0;
        }
        let max_stack = item_def(stack.item).map_or(64, |d| d.max_stack);
        let mut left = fit;
        if max_stack > 1 && stack.damage == 0 {
            for existing in &mut self.items {
                if existing.item == stack.item && existing.damage == 0 && existing.count < max_stack
                {
                    let add = (max_stack - existing.count).min(left);
                    existing.count += add;
                    left -= add;
                    if left == 0 {
                        break;
                    }
                }
            }
        }
        if left > 0 {
            self.items.push(ItemStack {
                item: stack.item,
                count: left,
                damage: stack.damage,
            });
        }
        stack.count -= fit;
        fit
    }

    /// Removes and returns the most recently inserted stack (LIFO).
    pub fn remove_last(&mut self) -> Option<ItemStack> {
        self.items.pop()
    }
}

// ---------------------------------------------------------------------------
// 3. Mount & Companion Gear (23 items: saddle, wolf_armor, 5 horse armors, 16 harnesses)
// ---------------------------------------------------------------------------

/// Mount or companion entity kind that accepts Wave B gear.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum MountKind {
    /// Pig (saddle).
    Pig,
    /// Strider (saddle).
    Strider,
    /// Horse (saddle + horse armor).
    Horse,
    /// Camel (saddle).
    Camel,
    /// Tamed wolf (wolf armor).
    Wolf,
    /// Happy ghast (dyed harness).
    HappyGhast,
}

/// Returns `true` if `key` is one of the 16 dyed `*_harness` items.
#[must_use]
pub fn is_harness_key(key: &str) -> bool {
    let bare = key.strip_prefix("zc:").unwrap_or(key);
    matches!(
        bare,
        "white_harness"
            | "orange_harness"
            | "magenta_harness"
            | "light_blue_harness"
            | "yellow_harness"
            | "lime_harness"
            | "pink_harness"
            | "gray_harness"
            | "light_gray_harness"
            | "cyan_harness"
            | "purple_harness"
            | "blue_harness"
            | "brown_harness"
            | "green_harness"
            | "red_harness"
            | "black_harness"
    )
}

/// Returns the defense points for a horse armor key (vanilla: leather 3, copper 4, iron 5, golden 7, diamond 11).
#[must_use]
pub fn horse_armor_defense(key: &str) -> Option<u8> {
    match key.strip_prefix("zc:").unwrap_or(key) {
        "leather_horse_armor" => Some(3),
        "copper_horse_armor" => Some(4),
        "iron_horse_armor" => Some(5),
        "golden_horse_armor" => Some(7),
        "diamond_horse_armor" => Some(11),
        _ => None,
    }
}

/// Equipped gear state on a mount or companion entity.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct MountEquipment {
    /// Whether a saddle is equipped.
    pub saddle: bool,
    /// Equipped horse armor item, if any.
    pub horse_armor: Option<ItemId>,
    /// Equipped wolf armor stack (max durability 64), if any.
    pub wolf_armor: Option<ItemStack>,
    /// Equipped dyed harness for a happy ghast, if any.
    pub harness: Option<ItemId>,
}

/// Maximum durability of wolf armor.
pub const WOLF_ARMOR_MAX_DURABILITY: u16 = 64;

/// Attempts to equip `stack` onto a mount of `mount_kind`.
///
/// # Errors
/// Returns an error if the item is incompatible with `mount_kind` or the slot is already occupied.
pub fn equip_mount_gear(
    mount_kind: MountKind,
    gear: &mut MountEquipment,
    stack: ItemStack,
) -> Result<(), &'static str> {
    let key = item_def(stack.item).ok_or("unknown item")?.key;
    let bare = key.strip_prefix("zc:").unwrap_or(key);
    if bare == "saddle" {
        if !matches!(
            mount_kind,
            MountKind::Pig | MountKind::Strider | MountKind::Horse | MountKind::Camel
        ) {
            return Err("mount cannot wear a saddle");
        }
        if gear.saddle {
            return Err("mount already has a saddle");
        }
        gear.saddle = true;
        return Ok(());
    }
    if bare == "wolf_armor" {
        if mount_kind != MountKind::Wolf {
            return Err("only wolves can wear wolf armor");
        }
        if gear.wolf_armor.is_some() {
            return Err("wolf already wears armor");
        }
        gear.wolf_armor = Some(ItemStack {
            item: stack.item,
            count: 1,
            damage: stack.damage,
        });
        return Ok(());
    }
    if horse_armor_defense(bare).is_some() {
        if mount_kind != MountKind::Horse {
            return Err("only horses can wear horse armor");
        }
        if gear.horse_armor.is_some() {
            return Err("horse already wears armor");
        }
        gear.horse_armor = Some(stack.item);
        return Ok(());
    }
    if is_harness_key(bare) {
        if mount_kind != MountKind::HappyGhast {
            return Err("only happy ghasts can wear a harness");
        }
        if gear.harness.is_some() {
            return Err("happy ghast already wears a harness");
        }
        gear.harness = Some(stack.item);
        return Ok(());
    }
    Err("item is not mount gear")
}

/// Absorbs incoming damage on a wolf wearing `wolf_armor`, returning residual damage to the wolf
/// and whether the armor broke.
pub fn absorb_wolf_armor_damage(gear: &mut MountEquipment, incoming_damage: u16) -> (u16, bool) {
    let Some(mut armor) = gear.wolf_armor else {
        return (incoming_damage, false);
    };
    let remaining_dur = WOLF_ARMOR_MAX_DURABILITY.saturating_sub(armor.damage);
    if incoming_damage >= remaining_dur {
        gear.wolf_armor = None;
        (incoming_damage - remaining_dur, true)
    } else {
        armor.damage += incoming_damage;
        gear.wolf_armor = Some(armor);
        (0, false)
    }
}

// ---------------------------------------------------------------------------
// 4. Vehicles: Minecarts (6 items) & Boats / Rafts (18 items)
// ---------------------------------------------------------------------------

/// Minecart variant.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum MinecartKind {
    /// Rideable standard minecart.
    Standard,
    /// Minecart with 27-slot chest.
    Chest,
    /// Fuel-powered furnace minecart.
    Furnace,
    /// Explosive TNT minecart.
    Tnt,
    /// Item-sucking hopper minecart.
    Hopper,
    /// Repeating command block minecart.
    CommandBlock,
}

/// Maps a minecart item key to its [`MinecartKind`].
#[must_use]
pub fn minecart_kind_for_key(key: &str) -> Option<MinecartKind> {
    match key.strip_prefix("zc:").unwrap_or(key) {
        "minecart" => Some(MinecartKind::Standard),
        "chest_minecart" => Some(MinecartKind::Chest),
        "furnace_minecart" => Some(MinecartKind::Furnace),
        "tnt_minecart" => Some(MinecartKind::Tnt),
        "hopper_minecart" => Some(MinecartKind::Hopper),
        "command_block_minecart" => Some(MinecartKind::CommandBlock),
        _ => None,
    }
}

/// Deterministic rail-vehicle state for a placed minecart.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MinecartState {
    /// Variant.
    pub kind: MinecartKind,
    /// World position.
    pub pos: [f32; 3],
    /// Velocity (blocks/tick).
    pub vel: [f32; 3],
    /// Remaining coal fuel ticks (furnace minecart only).
    pub fuel_ticks: u32,
    /// Active fuse ticks (TNT minecart only; `None` if unprimed).
    pub fuse_ticks: Option<u16>,
    /// Container slot count (27 for chest, 5 for hopper, 0 otherwise).
    pub cargo_slots: u8,
}

/// Returns `true` if `state` is any rail block suitable for minecart placement.
#[must_use]
pub fn is_rail_block(registry: &Registry, state: BlockStateId) -> bool {
    let Some(def) = registry.get(state) else {
        return false;
    };
    let base = def.key.split('/').next().unwrap_or(def.key);
    matches!(
        base,
        "zc:rail" | "zc:powered_rail" | "zc:detector_rail" | "zc:activator_rail"
    )
}

/// Places a minecart on a rail block.
///
/// # Errors
/// Returns an error if the item is not a minecart or `target_block` is not a rail.
pub fn place_minecart_on_rail(
    registry: &Registry,
    item_key: &str,
    target_block: BlockStateId,
    pos: [f32; 3],
) -> Result<MinecartState, &'static str> {
    let kind = minecart_kind_for_key(item_key).ok_or("item is not a minecart")?;
    if !is_rail_block(registry, target_block) {
        return Err("minecart must be placed on a rail");
    }
    let cargo_slots = match kind {
        MinecartKind::Chest => 27,
        MinecartKind::Hopper => 5,
        _ => 0,
    };
    Ok(MinecartState {
        kind,
        pos,
        vel: [0.0, 0.0, 0.0],
        fuel_ticks: 0,
        fuse_ticks: None,
        cargo_slots,
    })
}

/// Advances a minecart by one tick along its velocity vector (returns `true` if TNT detonates).
pub fn step_minecart(cart: &mut MinecartState, on_powered_rail: bool) -> bool {
    if on_powered_rail {
        let speed = (cart.vel[0] * cart.vel[0] + cart.vel[2] * cart.vel[2]).sqrt();
        if speed > 0.001 {
            let boost = (speed + 0.06).min(0.4);
            cart.vel[0] = cart.vel[0] / speed * boost;
            cart.vel[2] = cart.vel[2] / speed * boost;
        }
    }
    if cart.kind == MinecartKind::Furnace && cart.fuel_ticks > 0 {
        cart.fuel_ticks -= 1;
        cart.vel[0] = (cart.vel[0] + 0.02).clamp(-0.2, 0.2);
    }
    cart.pos[0] += cart.vel[0];
    cart.pos[1] += cart.vel[1];
    cart.pos[2] += cart.vel[2];
    cart.vel[0] *= 0.96;
    cart.vel[2] *= 0.96;
    if let Some(fuse) = cart.fuse_ticks.as_mut() {
        if *fuse <= 1 {
            cart.fuse_ticks = Some(0);
            return true;
        }
        *fuse -= 1;
    }
    false
}

/// Wood/material species for boats and rafts.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum BoatWood {
    /// Oak boat.
    Oak,
    /// Spruce boat.
    Spruce,
    /// Birch boat.
    Birch,
    /// Jungle boat.
    Jungle,
    /// Acacia boat.
    Acacia,
    /// Dark oak boat.
    DarkOak,
    /// Mangrove boat.
    Mangrove,
    /// Cherry boat.
    Cherry,
    /// Pale oak boat.
    PaleOak,
    /// Bamboo raft.
    Bamboo,
}

/// Specification parsed from a boat or raft item key.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct BoatSpec {
    /// Wood species.
    pub wood: BoatWood,
    /// Whether this boat includes a 27-slot chest.
    pub has_chest: bool,
    /// Whether this is a flat bamboo raft.
    pub is_raft: bool,
}

/// Maps any of the 18 boat/raft item keys to its [`BoatSpec`].
#[must_use]
pub fn boat_spec_for_key(key: &str) -> Option<BoatSpec> {
    let bare = key.strip_prefix("zc:").unwrap_or(key);
    let (wood, has_chest, is_raft) = match bare {
        "oak_boat" => (BoatWood::Oak, false, false),
        "oak_chest_boat" => (BoatWood::Oak, true, false),
        "spruce_boat" => (BoatWood::Spruce, false, false),
        "spruce_chest_boat" => (BoatWood::Spruce, true, false),
        "birch_boat" => (BoatWood::Birch, false, false),
        "birch_chest_boat" => (BoatWood::Birch, true, false),
        "jungle_boat" => (BoatWood::Jungle, false, false),
        "jungle_chest_boat" => (BoatWood::Jungle, true, false),
        "acacia_boat" => (BoatWood::Acacia, false, false),
        "acacia_chest_boat" => (BoatWood::Acacia, true, false),
        "dark_oak_boat" => (BoatWood::DarkOak, false, false),
        "dark_oak_chest_boat" => (BoatWood::DarkOak, true, false),
        "mangrove_boat" => (BoatWood::Mangrove, false, false),
        "mangrove_chest_boat" => (BoatWood::Mangrove, true, false),
        "cherry_boat" => (BoatWood::Cherry, false, false),
        "cherry_chest_boat" => (BoatWood::Cherry, true, false),
        "pale_oak_boat" => (BoatWood::PaleOak, false, false),
        "pale_oak_chest_boat" => (BoatWood::PaleOak, true, false),
        "bamboo_raft" => (BoatWood::Bamboo, false, true),
        "bamboo_chest_raft" => (BoatWood::Bamboo, true, true),
        _ => return None,
    };
    Some(BoatSpec {
        wood,
        has_chest,
        is_raft,
    })
}

/// Deterministic boat or raft runtime state.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BoatState {
    /// Boat specification.
    pub spec: BoatSpec,
    /// World position.
    pub pos: [f32; 3],
    /// Facing yaw in radians.
    pub yaw: f32,
    /// Horizontal velocity.
    pub vel_xz: [f32; 2],
    /// Maximum rider seats (1 if chest boat, 2 otherwise).
    pub max_passengers: u8,
}

/// Places a boat or raft at `pos` facing `yaw`.
///
/// # Errors
/// Returns an error if `item_key` is not a boat or raft.
pub fn place_boat(item_key: &str, pos: [f32; 3], yaw: f32) -> Result<BoatState, &'static str> {
    let spec = boat_spec_for_key(item_key).ok_or("item is not a boat or raft")?;
    Ok(BoatState {
        spec,
        pos,
        yaw,
        vel_xz: [0.0, 0.0],
        max_passengers: if spec.has_chest { 1 } else { 2 },
    })
}

/// Advances a boat/raft by one tick given rowing inputs (`forward` in `-1..=1`, `turn` in `-1..=1`).
pub fn step_boat(boat: &mut BoatState, forward: f32, turn: f32, on_water: bool) {
    boat.yaw += turn * 0.08;
    let accel = if on_water { 0.04 } else { 0.015 };
    boat.vel_xz[0] += boat.yaw.sin() * forward * accel;
    boat.vel_xz[1] += boat.yaw.cos() * forward * accel;
    let drag = if on_water { 0.90 } else { 0.50 };
    boat.vel_xz[0] *= drag;
    boat.vel_xz[1] *= drag;
    boat.pos[0] += boat.vel_xz[0];
    boat.pos[2] += boat.vel_xz[1];
}

// ---------------------------------------------------------------------------
// 5. Books & Debug Stick (5 items)
// ---------------------------------------------------------------------------

/// Maximum number of pages in a writable/written book.
pub const BOOK_MAX_PAGES: usize = 100;

/// Editable Book and Quill (`writable_book`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WritableBook {
    /// Pages of text (0..=100).
    pub pages: Vec<String>,
}

impl WritableBook {
    /// Writes or replaces `page_index` (capped at [`BOOK_MAX_PAGES`]).
    ///
    /// # Errors
    /// Returns an error if `page_index >= BOOK_MAX_PAGES`.
    pub fn set_page(&mut self, page_index: usize, text: String) -> Result<(), &'static str> {
        if page_index >= BOOK_MAX_PAGES {
            return Err("page index exceeds book limit");
        }
        if self.pages.len() <= page_index {
            self.pages.resize(page_index + 1, String::new());
        }
        self.pages[page_index] = text;
        Ok(())
    }

    /// Signs the book into an immutable [`WrittenBook`] (`generation = 0` original).
    ///
    /// # Errors
    /// Returns an error if `title` is empty or longer than 32 characters.
    pub fn sign(self, title: String, author: String) -> Result<WrittenBook, &'static str> {
        if title.is_empty() || title.chars().count() > 32 {
            return Err("book title must be 1..=32 characters");
        }
        Ok(WrittenBook {
            title,
            author,
            generation: 0,
            pages: self.pages,
        })
    }
}

/// Immutable signed book (`written_book`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenBook {
    /// Book title.
    pub title: String,
    /// Signing author name.
    pub author: String,
    /// Copy generation (`0` = Original, `1` = Copy of Original, `2` = Copy of a Copy).
    pub generation: u8,
    /// Immutable page contents.
    pub pages: Vec<String>,
}

impl WrittenBook {
    /// Creates a copy of this written book with `generation + 1`.
    ///
    /// # Errors
    /// Returns an error if `generation >= 2` (tattered copies cannot be copied further).
    pub fn copy_book(&self) -> Result<Self, &'static str> {
        if self.generation >= 2 {
            return Err("tattered written book cannot be copied");
        }
        Ok(Self {
            title: self.title.clone(),
            author: self.author.clone(),
            generation: self.generation + 1,
            pages: self.pages.clone(),
        })
    }
}

/// Recipe-unlocking `knowledge_book`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnowledgeBook {
    /// Recipe result keys to unlock when consumed.
    pub recipes: Vec<&'static str>,
}

/// Uses a `knowledge_book`, appending any newly unlocked recipe keys to `unlocked`
/// and returning the number of new recipes unlocked.
pub fn use_knowledge_book(book: &KnowledgeBook, unlocked: &mut Vec<&'static str>) -> usize {
    let mut added = 0;
    for &recipe in &book.recipes {
        if !unlocked.contains(&recipe) {
            unlocked.push(recipe);
            added += 1;
        }
    }
    added
}

/// Cycles a block to the next sibling [`BlockStateId`] sharing the same base key
/// (the deterministic `debug_stick` right-click operation).
#[must_use]
pub fn debug_stick_cycle_state(registry: &Registry, current: BlockStateId) -> Option<BlockStateId> {
    let def = registry.get(current)?;
    let base = def.key.split('/').next().unwrap_or(def.key);
    let mut siblings = Vec::new();
    for raw in 0..u16::try_from(registry.len()).unwrap_or(u16::MAX) {
        let id = BlockStateId::new(raw);
        if let Some(cand) = registry.get(id) {
            let cand_base = cand.key.split('/').next().unwrap_or(cand.key);
            if cand_base == base {
                siblings.push(id);
            }
        }
    }
    if siblings.len() <= 1 {
        return None;
    }
    let pos = siblings.iter().position(|&id| id == current)?;
    Some(siblings[(pos + 1) % siblings.len()])
}

// ---------------------------------------------------------------------------
// 6. Navigation, Maps & Clock (5 items)
// ---------------------------------------------------------------------------

/// Computes the clockwise bearing in radians (`-PI..=PI`) from `observer_xz` to `target_xz`
/// for a `compass` (spawn or lodestone target).
#[must_use]
pub fn compass_angle_rad(observer_xz: [f32; 2], target_xz: [f32; 2]) -> f32 {
    let dx = target_xz[0] - observer_xz[0];
    let dz = target_xz[1] - observer_xz[1];
    dx.atan2(dz)
}

/// Computes the bearing for a `recovery_compass` pointing to the player's last death location.
/// Returns `None` if there is no recorded death or the player is in a different dimension.
#[must_use]
pub fn recovery_compass_angle_rad(
    observer_dim: u8,
    observer_xz: [f32; 2],
    last_death: Option<(u8, [f32; 2])>,
) -> Option<f32> {
    let (death_dim, death_xz) = last_death?;
    if death_dim != observer_dim {
        return None;
    }
    Some(compass_angle_rad(observer_xz, death_xz))
}

/// Day phase shown by a `clock`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ClockPhase {
    /// Daytime (`0..12000`).
    Day,
    /// Sunset (`12000..13000`).
    Sunset,
    /// Nighttime (`13000..23000`).
    Night,
    /// Sunrise (`23000..24000`).
    Sunrise,
}

/// Normalizes a Minecraft `day_tick` (`0..24000`) to a `clock` dial fraction in `[0.0, 1.0)`
/// and its [`ClockPhase`].
#[must_use]
pub fn clock_dial(day_tick: u64) -> (f32, ClockPhase) {
    let t = (day_tick % 24_000) as u16;
    let angle = f32::from(t) / 24_000.0;
    let phase = match t {
        0..=11_999 => ClockPhase::Day,
        12_000..=12_999 => ClockPhase::Sunset,
        13_000..=22_999 => ClockPhase::Night,
        _ => ClockPhase::Sunrise,
    };
    (angle, phase)
}

/// Explored map data for a `filled_map`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FilledMap {
    /// Unique map ID.
    pub map_id: u32,
    /// World X center aligned to map grid.
    pub center_x: i32,
    /// World Z center aligned to map grid.
    pub center_z: i32,
    /// Zoom scale (`0..=4`, covering `128 * 2^scale` blocks per side).
    pub scale: u8,
    /// Locked via cartography table (glass pane) — prevents further exploration updates.
    pub locked: bool,
    /// Number of explored 8x8 sectors recorded on this map.
    pub explored_sectors: u16,
}

/// Activates an empty `map` at `(x, z)` into a scale-0 [`FilledMap`].
#[must_use]
pub const fn activate_empty_map(map_id: u32, x: i32, z: i32) -> FilledMap {
    let center_x = ((x + 64).div_euclid(128)) * 128;
    let center_z = ((z + 64).div_euclid(128)) * 128;
    FilledMap {
        map_id,
        center_x,
        center_z,
        scale: 0,
        locked: false,
        explored_sectors: 1,
    }
}

impl FilledMap {
    /// Zooms out the map by 1 level (up to scale 4) unless locked.
    ///
    /// # Errors
    /// Returns an error if the map is locked or already at maximum scale 4.
    pub fn zoom_out(&mut self) -> Result<(), &'static str> {
        if self.locked {
            return Err("locked map cannot be zoomed out");
        }
        if self.scale >= 4 {
            return Err("map is already at maximum scale");
        }
        self.scale += 1;
        Ok(())
    }

    /// Locks the map permanently (cartography table + glass pane).
    pub const fn lock(&mut self) {
        self.locked = true;
    }
}

// ---------------------------------------------------------------------------
// 7. Special Survival / Utility / World-Placeable Entities (11 items)
// ---------------------------------------------------------------------------

/// Outcome of a `totem_of_undying` check on lethal damage.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TotemRescueResult {
    /// True if the totem triggered and saved the player.
    pub triggered: bool,
    /// Resulting player health (`1.0` on rescue, `0.0` otherwise).
    pub resulting_health: f32,
}

/// Checks if `held_slot` holds a `totem_of_undying` when `incoming_damage >= health`.
/// On trigger: consumes the totem, clears negative/existing effects, sets health to `1.0`,
/// and grants Regeneration II (45s), Absorption II (5s), and Fire Resistance I (40s).
pub fn try_trigger_totem_of_undying(
    held_slot: &mut Option<ItemStack>,
    health: f32,
    incoming_damage: f32,
    effects: &mut ActiveEffects,
) -> TotemRescueResult {
    if incoming_damage < health {
        return TotemRescueResult {
            triggered: false,
            resulting_health: (health - incoming_damage).max(0.0),
        };
    }
    let is_totem = held_slot
        .and_then(|s| item_def(s.item))
        .is_some_and(|d| d.key == "zc:totem_of_undying");
    if !is_totem {
        return TotemRescueResult {
            triggered: false,
            resulting_health: 0.0,
        };
    }
    if let Some(stack) = held_slot.as_mut() {
        stack.count = stack.count.saturating_sub(1);
        if stack.count == 0 {
            *held_slot = None;
        }
    }
    effects.clear();
    effects.apply(StatusEffectInstance {
        kind: StatusEffectKind::Regeneration,
        duration_ticks: 900,
        amplifier: 1,
    });
    effects.apply(StatusEffectInstance {
        kind: StatusEffectKind::Absorption,
        duration_ticks: 100,
        amplifier: 1,
    });
    effects.apply(StatusEffectInstance {
        kind: StatusEffectKind::FireResistance,
        duration_ticks: 800,
        amplifier: 0,
    });
    TotemRescueResult {
        triggered: true,
        resulting_health: 1.0,
    }
}

/// The 8 canonical `goat_horn` instrument variants.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum GoatHornVariant {
    /// Ponder.
    Ponder,
    /// Sing.
    Sing,
    /// Seek.
    Seek,
    /// Feel.
    Feel,
    /// Admire (screaming goat).
    Admire,
    /// Call (screaming goat).
    Call,
    /// Yearn (screaming goat).
    Yearn,
    /// Dream (screaming goat).
    Dream,
}

/// Cooldown duration in ticks after blowing a goat horn (7 seconds).
pub const GOAT_HORN_COOLDOWN_TICKS: u16 = 140;

/// State for blowing a `goat_horn`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GoatHornState {
    /// Horn instrument variant.
    pub variant: GoatHornVariant,
    /// Remaining cooldown ticks.
    pub cooldown_ticks: u16,
}

impl GoatHornState {
    /// Blows the horn if off cooldown, setting the 140-tick cooldown and returning
    /// the sculk vibration frequency (`3`, Instrument Play).
    pub fn blow(&mut self) -> Option<u8> {
        if self.cooldown_ticks > 0 {
            return None;
        }
        self.cooldown_ticks = GOAT_HORN_COOLDOWN_TICKS;
        Some(3)
    }

    /// Ticks down cooldown by 1 tick.
    pub const fn tick(&mut self) {
        self.cooldown_ticks = self.cooldown_ticks.saturating_sub(1);
    }
}

/// Placed `armor_stand` entity state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArmorStandState {
    /// World position.
    pub pos: [f32; 3],
    /// Facing yaw in radians.
    pub yaw: f32,
    /// 4 wearable armor slots.
    pub armor: ArmorLoadout,
    /// Main-hand held item.
    pub main_hand: Option<ItemStack>,
    /// Off-hand held item.
    pub off_hand: Option<ItemStack>,
}

impl ArmorStandState {
    /// Equips an armor piece onto the matching slot, returning any previously equipped piece.
    ///
    /// # Errors
    /// Returns an error if `stack` is not wearable armor.
    pub fn equip_armor(&mut self, stack: ItemStack) -> Result<Option<ItemStack>, &'static str> {
        self.armor
            .equip(stack)
            .map_err(|_| "item is not wearable armor")
    }

    /// Swaps an armor slot directly.
    pub fn take_armor(&mut self, slot: ArmorSlot) -> Option<ItemStack> {
        self.armor.unequip(slot)
    }
}

/// Maximum leash distance before a `lead` snaps.
pub const LEAD_MAX_DISTANCE: f32 = 10.0;

/// Active `lead` connection between a mob and an anchor (player or fence post).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct LeadState {
    /// Target entity identifier.
    pub entity_id: u32,
    /// Anchor world position.
    pub anchor_pos: [f32; 3],
    /// True if still attached.
    pub active: bool,
}

impl LeadState {
    /// Creates an active lead attachment.
    #[must_use]
    pub const fn attach(entity_id: u32, anchor_pos: [f32; 3]) -> Self {
        Self {
            entity_id,
            anchor_pos,
            active: true,
        }
    }

    /// Checks lead tension against `entity_pos`; snaps and returns `true` if distance exceeds 10 blocks.
    pub fn step_check_snap(&mut self, entity_pos: [f32; 3]) -> bool {
        if !self.active {
            return false;
        }
        let dx = entity_pos[0] - self.anchor_pos[0];
        let dy = entity_pos[1] - self.anchor_pos[1];
        let dz = entity_pos[2] - self.anchor_pos[2];
        if (dx * dx + dy * dy + dz * dz).sqrt() > LEAD_MAX_DISTANCE {
            self.active = false;
            return true;
        }
        false
    }
}

/// Applies a renamed `name_tag` to a mob, returning `(name, persistence_required)`.
///
/// # Errors
/// Returns an error if the name tag has an empty or whitespace-only custom name.
pub fn apply_name_tag(custom_name: &str) -> Result<(String, bool), &'static str> {
    let trimmed = custom_name.trim();
    if trimmed.is_empty() {
        return Err("name tag requires a non-empty custom name");
    }
    Ok((trimmed.to_owned(), true))
}

/// Placed `item_frame` or `glow_item_frame` state.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ItemFrameState {
    /// True for `glow_item_frame`.
    pub glowing: bool,
    /// Displayed item stack (count 1).
    pub item: Option<ItemStack>,
    /// 45-degree rotation step (`0..8`).
    pub rotation: u8,
}

impl ItemFrameState {
    /// New empty frame.
    #[must_use]
    pub const fn new(glowing: bool) -> Self {
        Self {
            glowing,
            item: None,
            rotation: 0,
        }
    }

    /// Inserts an item if empty, otherwise rotates the displayed item by 45 degrees (`0..8`).
    /// Returns `true` if an item was consumed from the player's hand.
    pub fn interact(&mut self, hand_item: Option<ItemStack>) -> bool {
        if self.item.is_none() {
            if let Some(stack) = hand_item {
                self.item = Some(ItemStack {
                    item: stack.item,
                    count: 1,
                    damage: stack.damage,
                });
                self.rotation = 0;
                return true;
            }
            return false;
        }
        self.rotation = (self.rotation + 1) % 8;
        false
    }

    /// Comparator redstone signal output (`0` if empty, `1..=8` based on rotation).
    #[must_use]
    pub const fn comparator_signal(&self) -> u8 {
        if self.item.is_some() {
            self.rotation + 1
        } else {
            0
        }
    }
}

/// Canonical `painting` motif with width & height in blocks.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PaintingMotif {
    /// Motif identifier.
    pub name: &'static str,
    /// Width in blocks (`1..=4`).
    pub width: u8,
    /// Height in blocks (`1..=4`).
    pub height: u8,
}

/// Representative set of Minecraft painting motifs.
pub const PAINTING_MOTIFS: &[PaintingMotif] = &[
    PaintingMotif {
        name: "kebab",
        width: 1,
        height: 1,
    },
    PaintingMotif {
        name: "aztec",
        width: 1,
        height: 1,
    },
    PaintingMotif {
        name: "alban",
        width: 1,
        height: 1,
    },
    PaintingMotif {
        name: "courbet",
        width: 2,
        height: 1,
    },
    PaintingMotif {
        name: "sunset",
        width: 2,
        height: 1,
    },
    PaintingMotif {
        name: "wanderer",
        width: 1,
        height: 2,
    },
    PaintingMotif {
        name: "match",
        width: 2,
        height: 2,
    },
    PaintingMotif {
        name: "skull_and_roses",
        width: 2,
        height: 2,
    },
    PaintingMotif {
        name: "fighters",
        width: 4,
        height: 2,
    },
    PaintingMotif {
        name: "burning_skull",
        width: 4,
        height: 4,
    },
];

/// Placed `painting` state.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PaintingState {
    /// Selected motif.
    pub motif: PaintingMotif,
    /// Anchor block coordinate.
    pub pos: [i32; 3],
    /// Cardinal facing (`0=N, 1=E, 2=S, 3=W`).
    pub facing: u8,
}

/// Deterministically selects the largest fitting painting motif for available wall space.
#[must_use]
pub fn select_painting_motif(avail_w: u8, avail_h: u8, seed: u64) -> Option<PaintingMotif> {
    let mut best_area = 0_u8;
    let mut candidates = Vec::new();
    for &m in PAINTING_MOTIFS {
        if m.width <= avail_w && m.height <= avail_h {
            let area = m.width * m.height;
            if area > best_area {
                best_area = area;
                candidates.clear();
                candidates.push(m);
            } else if area == best_area {
                candidates.push(m);
            }
        }
    }
    if candidates.is_empty() {
        return None;
    }
    let idx = usize::try_from(seed % (candidates.len() as u64)).unwrap_or(0);
    Some(candidates[idx])
}

/// Returns `true` if `base_block` supports placing an `end_crystal` (obsidian or bedrock only).
#[must_use]
pub fn can_place_end_crystal(base_block: BlockStateId) -> bool {
    base_block == builtin::OBSIDIAN || base_block == builtin::BEDROCK
}

/// Placed `end_crystal` state.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct EndCrystalState {
    /// World position.
    pub pos: [f32; 3],
    /// Whether the crystal shows its bedrock base plate.
    pub show_bottom: bool,
    /// Explosion power when hit (`6.0`, stronger than TNT's `4.0`).
    pub explosion_power: f32,
}

/// Places an `end_crystal` on `base_block`.
///
/// # Errors
/// Returns an error if `base_block` is neither obsidian nor bedrock.
pub fn place_end_crystal(
    base_block: BlockStateId,
    pos: [f32; 3],
) -> Result<EndCrystalState, &'static str> {
    if !can_place_end_crystal(base_block) {
        return Err("end crystal can only be placed on obsidian or bedrock");
    }
    Ok(EndCrystalState {
        pos,
        show_bottom: false,
        explosion_power: 6.0,
    })
}

/// Helper resolving an item key into a fresh 1-count stack (convenience for Wave B items).
#[must_use]
pub fn single_stack_by_key(key: &str) -> Option<ItemStack> {
    item_by_key(key).map(|id| ItemStack::new(id, 1))
}
