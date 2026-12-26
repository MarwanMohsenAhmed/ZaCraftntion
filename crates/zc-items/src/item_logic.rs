//! Deterministic item gameplay logic: eating/hunger, bucket fill/empty,
//! bow charge & arrow launch, ender pearl teleport, armor equip & damage
//! reduction, shield block, elytra glide stub, fishing stub, potion effects
//! stub, and XP orbs/levels.

use zc_registry::{builtin, BlockStateId};

use crate::{item_by_key, item_def, Inventory, ItemId, ItemKind, ItemStack};

// ---------------------------------------------------------------------------
// 1. Equipment & Item Sub-Kinds
// ---------------------------------------------------------------------------

/// Armor equipment slot.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ArmorSlot {
    /// Head slot (helmet, turtle shell).
    Helmet = 0,
    /// Chest slot (chestplate, elytra).
    Chestplate = 1,
    /// Legs slot (leggings).
    Leggings = 2,
    /// Feet slot (boots).
    Boots = 3,
}

/// Fluid or mob payload carried by a bucket item.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum BucketContents {
    /// Empty bucket.
    Empty,
    /// Water source.
    Water,
    /// Lava source.
    Lava,
    /// Cow/goat milk (clears status effects).
    Milk,
    /// Powder snow block.
    PowderSnow,
    /// Water + aquatic mob (`"zc:axolotl"`, `"zc:cod"`, etc.).
    AquaticMob(&'static str),
}

/// Ranged weapon or castable tool kind.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum RangedKind {
    /// Standard bow.
    Bow,
    /// Crossbow (pre-loaded bolt/firework).
    Crossbow,
    /// Fishing rod.
    FishingRod,
}

/// Special wearable or utility equipment kind.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum EquipmentKind {
    /// Shield (blocks frontal melee/projectile hits).
    Shield,
    /// Elytra (chest-slot glider).
    Elytra,
    /// Flint and steel igniter.
    FlintAndSteel,
    /// Archaeology brush.
    Brush,
    /// Spyglass zoom item.
    Spyglass,
    /// Carrot on a stick (pig steering).
    CarrotOnAStick,
    /// Warped fungus on a stick (strider steering).
    WarpedFungusOnAStick,
}

/// Delivery form of a potion or brewable bottle item.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PotionForm {
    /// Drinkable potion.
    Drinkable,
    /// Throwable splash potion.
    Splash,
    /// Throwable area-effect lingering potion.
    Lingering,
    /// Tipped arrow carrying a potion effect.
    TippedArrow,
    /// Bottle o' Enchanting (grants XP orbs on impact).
    Experience,
    /// Ominous bottle (applies Bad Omen).
    Ominous,
}

// ---------------------------------------------------------------------------
// 2. Potion / Status Effects Stub
// ---------------------------------------------------------------------------

/// Core Minecraft status effects used by food, potions, and beacons.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum StatusEffectKind {
    /// Increases movement speed.
    Speed,
    /// Decreases movement speed.
    Slowness,
    /// Increases melee damage.
    Strength,
    /// Instant health restore.
    InstantHealth,
    /// Instant magic damage.
    InstantDamage,
    /// Higher jump height.
    JumpBoost,
    /// Regenerates health over time.
    Regeneration,
    /// Reduces all incoming damage.
    Resistance,
    /// Prevents fire and lava damage.
    FireResistance,
    /// Prevents drowning underwater.
    WaterBreathing,
    /// Renders entity invisible.
    Invisibility,
    /// Brightens dark environments.
    NightVision,
    /// Increases hunger exhaustion.
    Hunger,
    /// Reduces melee damage.
    Weakness,
    /// Deals non-lethal damage over time.
    Poison,
    /// Adds temporary absorption hearts.
    Absorption,
    /// Slows falling speed and negates fall damage.
    SlowFalling,
    /// Triggers raids or ominous trial events.
    BadOmen,
}

/// One active status effect instance on a player or mob.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct StatusEffectInstance {
    /// Effect kind.
    pub kind: StatusEffectKind,
    /// Remaining duration in 20 TPS ticks.
    pub duration_ticks: u32,
    /// Amplifier (`0` = level I, `1` = level II, etc.).
    pub amplifier: u8,
}

/// Deterministic container of active status effects (stub for full potion system).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveEffects {
    /// Active effects sorted by insertion / replaced when reapplied with stronger level or longer duration.
    pub effects: Vec<StatusEffectInstance>,
}

impl ActiveEffects {
    /// Applies or refreshes an effect instance.
    pub fn apply(&mut self, inst: StatusEffectInstance) {
        if let Some(existing) = self.effects.iter_mut().find(|e| e.kind == inst.kind) {
            if inst.amplifier > existing.amplifier
                || (inst.amplifier == existing.amplifier
                    && inst.duration_ticks > existing.duration_ticks)
            {
                *existing = inst;
            }
        } else {
            self.effects.push(inst);
        }
    }

    /// Advances all active effects by 1 tick, removing expired ones.
    pub fn tick(&mut self) {
        for e in &mut self.effects {
            e.duration_ticks = e.duration_ticks.saturating_sub(1);
        }
        self.effects.retain(|e| e.duration_ticks > 0);
    }

    /// Clears all active status effects (e.g. drinking a milk bucket).
    pub fn clear(&mut self) {
        self.effects.clear();
    }

    /// Returns whether `kind` is currently active.
    #[must_use]
    pub fn has(&self, kind: StatusEffectKind) -> bool {
        self.effects.iter().any(|e| e.kind == kind)
    }
}

/// Applies a potion stub effect for `kind` with `duration_ticks` and `amplifier`,
/// returning `Some("zc:glass_bottle")` for drinkable potions or `None` for thrown forms.
pub fn apply_potion_stub(
    form: PotionForm,
    effect: StatusEffectInstance,
    target: &mut ActiveEffects,
) -> Option<&'static str> {
    match form {
        PotionForm::Drinkable | PotionForm::Ominous => {
            target.apply(effect);
            Some("zc:glass_bottle")
        }
        PotionForm::Splash | PotionForm::Lingering | PotionForm::TippedArrow => {
            target.apply(effect);
            None
        }
        PotionForm::Experience => None,
    }
}

// ---------------------------------------------------------------------------
// 3. Eating & Hunger
// ---------------------------------------------------------------------------

/// Player hunger, saturation, and exhaustion state (Minecraft Java values).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct HungerState {
    /// Current food level (`0..=20`, where 20 = 10 full drumsticks).
    pub food_level: u8,
    /// Saturation buffer (`0.0..=food_level as f32`).
    pub saturation: f32,
    /// Accumulated exhaustion; every `4.0` drains `1.0` saturation or `1` food level.
    pub exhaustion: f32,
    /// Ticks since last natural regeneration or starvation tick.
    pub regen_timer: u16,
}

impl Default for HungerState {
    fn default() -> Self {
        Self {
            food_level: 20,
            saturation: 5.0,
            exhaustion: 0.0,
            regen_timer: 0,
        }
    }
}

impl HungerState {
    /// Adds exhaustion (e.g. sprinting, jumping, mining) and drains saturation/food every `4.0`.
    pub fn add_exhaustion(&mut self, amount: f32) {
        if !amount.is_finite() || amount <= 0.0 {
            return;
        }
        self.exhaustion = (self.exhaustion + amount).min(40.0);
        while self.exhaustion >= 4.0 {
            self.exhaustion -= 4.0;
            if self.saturation > 0.0 {
                self.saturation = (self.saturation - 1.0).max(0.0);
            } else if self.food_level > 0 {
                self.food_level -= 1;
            }
        }
    }
}

/// Outcome of eating a food item or drinking a milk bucket.
#[derive(Clone, Debug, PartialEq)]
pub struct EatResult {
    /// Food points restored.
    pub nutrition_added: u8,
    /// Saturation points restored.
    pub saturation_added: f32,
    /// Optional container returned to inventory (e.g. `"zc:bowl"`, `"zc:glass_bottle"`, `"zc:bucket"`).
    pub container_remainder: Option<&'static str>,
    /// Status effects applied by this food (e.g. golden apple, spider eye).
    pub applied_effects: Vec<StatusEffectInstance>,
    /// `true` if the item cleared all status effects (milk bucket).
    pub cleared_effects: bool,
}

/// Returns `true` if `item` can currently be consumed given `hunger`.
#[must_use]
pub fn can_eat(item: ItemId, hunger: &HungerState) -> bool {
    let Some(def) = item_def(item) else {
        return false;
    };
    match def.kind {
        ItemKind::Food { always_edible, .. } => always_edible || hunger.food_level < 20,
        ItemKind::Bucket {
            contents: BucketContents::Milk,
        } => true,
        _ => false,
    }
}

/// Consumes one food item (or milk bucket), updating `hunger` and `effects`.
#[allow(clippy::too_many_lines)]
pub fn eat_food(
    item: ItemId,
    hunger: &mut HungerState,
    effects: &mut ActiveEffects,
) -> Option<EatResult> {
    let def = item_def(item)?;
    if matches!(
        def.kind,
        ItemKind::Bucket {
            contents: BucketContents::Milk
        }
    ) {
        effects.clear();
        return Some(EatResult {
            nutrition_added: 0,
            saturation_added: 0.0,
            container_remainder: Some("zc:bucket"),
            applied_effects: Vec::new(),
            cleared_effects: true,
        });
    }
    let ItemKind::Food {
        nutrition,
        saturation,
        always_edible,
        ..
    } = def.kind
    else {
        return None;
    };
    if !always_edible && hunger.food_level >= 20 {
        return None;
    }

    let before_food = hunger.food_level;
    let before_sat = hunger.saturation;
    hunger.food_level = hunger.food_level.saturating_add(nutrition).min(20);
    hunger.saturation = (hunger.saturation + saturation).min(f32::from(hunger.food_level));

    let container_remainder = match def.key {
        "zc:mushroom_stew" | "zc:beetroot_soup" | "zc:rabbit_stew" | "zc:suspicious_stew" => {
            Some("zc:bowl")
        }
        "zc:honey_bottle" => Some("zc:glass_bottle"),
        _ => None,
    };

    let mut applied_effects = Vec::new();
    match def.key {
        "zc:golden_apple" => {
            applied_effects.push(StatusEffectInstance {
                kind: StatusEffectKind::Regeneration,
                duration_ticks: 100,
                amplifier: 1,
            });
            applied_effects.push(StatusEffectInstance {
                kind: StatusEffectKind::Absorption,
                duration_ticks: 2400,
                amplifier: 0,
            });
        }
        "zc:enchanted_golden_apple" => {
            applied_effects.push(StatusEffectInstance {
                kind: StatusEffectKind::Regeneration,
                duration_ticks: 400,
                amplifier: 1,
            });
            applied_effects.push(StatusEffectInstance {
                kind: StatusEffectKind::Resistance,
                duration_ticks: 6000,
                amplifier: 0,
            });
            applied_effects.push(StatusEffectInstance {
                kind: StatusEffectKind::FireResistance,
                duration_ticks: 6000,
                amplifier: 0,
            });
            applied_effects.push(StatusEffectInstance {
                kind: StatusEffectKind::Absorption,
                duration_ticks: 2400,
                amplifier: 3,
            });
        }
        "zc:spider_eye" | "zc:poisonous_potato" | "zc:pufferfish" => {
            applied_effects.push(StatusEffectInstance {
                kind: StatusEffectKind::Poison,
                duration_ticks: 100,
                amplifier: 0,
            });
        }
        "zc:rotten_flesh" => {
            applied_effects.push(StatusEffectInstance {
                kind: StatusEffectKind::Hunger,
                duration_ticks: 600,
                amplifier: 0,
            });
        }
        "zc:honey_bottle" => {
            effects
                .effects
                .retain(|e| e.kind != StatusEffectKind::Poison);
        }
        _ => {}
    }
    for &inst in &applied_effects {
        effects.apply(inst);
    }

    Some(EatResult {
        nutrition_added: hunger.food_level - before_food,
        saturation_added: (hunger.saturation - before_sat).max(0.0),
        container_remainder,
        applied_effects,
        cleared_effects: false,
    })
}

/// Advances natural health regeneration (`food >= 18`) and starvation (`food == 0`) by 1 tick.
/// Returns signed health delta (`+1.0` heal, `-1.0` starve, or `0.0`).
pub fn tick_hunger_regen(hunger: &mut HungerState, health: &mut f32, max_health: f32) -> f32 {
    if hunger.food_level >= 20 && hunger.saturation > 0.0 && *health < max_health {
        hunger.regen_timer += 1;
        if hunger.regen_timer >= 10 {
            hunger.regen_timer = 0;
            let heal = 1.0_f32.min(max_health - *health);
            *health += heal;
            hunger.add_exhaustion(6.0);
            return heal;
        }
    } else if hunger.food_level >= 18 && *health < max_health {
        hunger.regen_timer += 1;
        if hunger.regen_timer >= 80 {
            hunger.regen_timer = 0;
            let heal = 1.0_f32.min(max_health - *health);
            *health += heal;
            hunger.add_exhaustion(6.0);
            return heal;
        }
    } else if hunger.food_level == 0 {
        hunger.regen_timer += 1;
        if hunger.regen_timer >= 80 {
            hunger.regen_timer = 0;
            if *health > 1.0 {
                *health = (*health - 1.0).max(1.0);
                return -1.0;
            }
        }
    } else {
        hunger.regen_timer = 0;
    }
    0.0
}

// ---------------------------------------------------------------------------
// 4. Bucket Fill & Empty
// ---------------------------------------------------------------------------

/// Result of using an empty or filled bucket on a world block.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BucketAction {
    /// Resulting bucket item key (e.g. `"zc:water_bucket"` or `"zc:bucket"`).
    pub result_item: &'static str,
    /// Resulting block state to write into the target cell.
    pub new_block_state: BlockStateId,
}

/// Attempts to fill an empty bucket from `target_state` (water source, waterlogged block, lava source, or powder snow).
#[must_use]
pub fn bucket_fill_from_block(target_state: BlockStateId) -> Option<BucketAction> {
    if target_state == builtin::WATER {
        return Some(BucketAction {
            result_item: "zc:water_bucket",
            new_block_state: builtin::AIR,
        });
    }
    if builtin::is_waterlogged(target_state) {
        let drained = builtin::waterlog_state(target_state, false)?;
        return Some(BucketAction {
            result_item: "zc:water_bucket",
            new_block_state: drained,
        });
    }
    if target_state == builtin::LAVA {
        return Some(BucketAction {
            result_item: "zc:lava_bucket",
            new_block_state: builtin::AIR,
        });
    }
    if target_state == builtin::POWDER_SNOW {
        return Some(BucketAction {
            result_item: "zc:powder_snow_bucket",
            new_block_state: builtin::AIR,
        });
    }
    None
}

/// Attempts to empty a filled bucket (`contents`) into `target_state` (air or waterloggable block).
#[must_use]
pub fn bucket_empty_to_block(
    contents: BucketContents,
    target_state: BlockStateId,
) -> Option<BucketAction> {
    match contents {
        BucketContents::Water | BucketContents::AquaticMob(_) => {
            if let Some(wl) = builtin::waterlog_state(target_state, true) {
                return Some(BucketAction {
                    result_item: "zc:bucket",
                    new_block_state: wl,
                });
            }
            if target_state.is_air() {
                return Some(BucketAction {
                    result_item: "zc:bucket",
                    new_block_state: builtin::WATER,
                });
            }
            None
        }
        BucketContents::Lava if target_state.is_air() => Some(BucketAction {
            result_item: "zc:bucket",
            new_block_state: builtin::LAVA,
        }),
        BucketContents::PowderSnow if target_state.is_air() => Some(BucketAction {
            result_item: "zc:bucket",
            new_block_state: builtin::POWDER_SNOW,
        }),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 5. Bow Charge & Arrow Launch
// ---------------------------------------------------------------------------

/// Launch parameters produced when releasing a charged bow.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ArrowLaunch {
    /// Normalized draw power (`0.0..=1.0`, `1.0` at `>= 20` ticks).
    pub power: f32,
    /// Launch speed in blocks per tick (`power * 3.0`, up to `3.0`).
    pub speed_blocks_per_tick: f32,
    /// Base arrow damage (`2.0..=6.0`, plus crit bonus at full draw).
    pub damage: f32,
    /// Whether the shot is a full-draw critical arrow.
    pub critical: bool,
    /// Ammo item key consumed (`"zc:arrow"`, `"zc:spectral_arrow"`, or `"zc:tipped_arrow"`).
    pub ammo_key: &'static str,
}

/// Minecraft bow draw power curve (`charge_ticks` in 20 TPS ticks -> `0.0..=1.0`).
#[must_use]
pub fn bow_charge_power(charge_ticks: u16) -> f32 {
    let t = f32::from(charge_ticks) / 20.0;
    let v = (t * t + 2.0 * t) / 3.0;
    v.clamp(0.0, 1.0)
}

/// Computes an arrow launch from `charge_ticks` and consumes 1 arrow from `inventory`
/// (unless `creative` is `true`). Returns `None` if under-drawn (`< 3` ticks) or out of arrows.
pub fn compute_arrow_launch(
    charge_ticks: u16,
    inventory: &mut Inventory,
    creative: bool,
) -> Option<ArrowLaunch> {
    if charge_ticks < 3 {
        return None;
    }
    let ammo_key = if creative {
        "zc:arrow"
    } else {
        let candidates = ["zc:arrow", "zc:spectral_arrow", "zc:tipped_arrow"];
        let mut found = None;
        for key in candidates {
            if let Some(id) = item_by_key(key) {
                if inventory.remove_items(id, 1) {
                    found = Some(key);
                    break;
                }
            }
        }
        found?
    };

    let power = bow_charge_power(charge_ticks);
    let critical = power >= 1.0;
    let speed_blocks_per_tick = power * 3.0;
    let base_damage = (power * 2.0).mul_add(3.0, 0.0).clamp(1.0, 6.0);
    let damage = if critical {
        base_damage + 3.0
    } else {
        base_damage
    };
    Some(ArrowLaunch {
        power,
        speed_blocks_per_tick,
        damage,
        critical,
        ammo_key,
    })
}

// ---------------------------------------------------------------------------
// 6. Ender Pearl Teleport
// ---------------------------------------------------------------------------

/// Outcome of an ender pearl landing at `impact_pos`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct EnderPearlImpact {
    /// Safe destination feet coordinates `[x, y, z]`.
    pub teleport_pos: [f64; 3],
    /// Self-damage dealt to the thrower (`5.0` HP = 2.5 hearts).
    pub fall_damage: f32,
    /// `true` on a 5% roll (`roll_0_to_99 < 5`) to spawn an Endermite (stub).
    pub spawn_endermite: bool,
}

/// Resolves an ender pearl impact at `impact_pos` with a deterministic `roll_0_to_99`.
#[must_use]
pub const fn ender_pearl_impact(impact_pos: [f64; 3], roll_0_to_99: u8) -> EnderPearlImpact {
    EnderPearlImpact {
        teleport_pos: impact_pos,
        fall_damage: 5.0,
        spawn_endermite: roll_0_to_99 < 5,
    }
}

// ---------------------------------------------------------------------------
// 7. Armor Equip & Damage Reduction
// ---------------------------------------------------------------------------

/// 4-slot equipped armor loadout (`Helmet`, `Chestplate`, `Leggings`, `Boots`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArmorLoadout {
    /// Equipped armor stacks indexed by [`ArmorSlot`] (`0..4`).
    pub slots: [Option<ItemStack>; 4],
}

impl ArmorLoadout {
    /// Equips `stack` into its matching armor slot (or `Chestplate` for `Elytra`),
    /// returning the previously equipped stack (if any).
    ///
    /// # Errors
    /// Returns `Err(stack)` unchanged if the item is not wearable armor or an elytra.
    pub fn equip(&mut self, stack: ItemStack) -> Result<Option<ItemStack>, ItemStack> {
        let Some(def) = item_def(stack.item) else {
            return Err(stack);
        };
        let slot_idx = match def.kind {
            ItemKind::Armor { slot, .. } => slot as usize,
            ItemKind::Equipment {
                kind: EquipmentKind::Elytra,
                ..
            } => ArmorSlot::Chestplate as usize,
            _ => return Err(stack),
        };
        Ok(self.slots[slot_idx].replace(stack))
    }

    /// Unequips and returns the item in `slot`.
    pub fn unequip(&mut self, slot: ArmorSlot) -> Option<ItemStack> {
        self.slots[slot as usize].take()
    }

    /// Total armor defense points (`0..=20+`).
    #[must_use]
    pub fn total_defense(&self) -> u8 {
        self.slots
            .iter()
            .filter_map(|s| s.and_then(|st| item_def(st.item)))
            .map(|d| match d.kind {
                ItemKind::Armor { defense, .. } => defense,
                _ => 0,
            })
            .fold(0u8, u8::saturating_add)
    }

    /// Total armor toughness.
    #[must_use]
    pub fn total_toughness(&self) -> f32 {
        self.slots
            .iter()
            .filter_map(|s| s.and_then(|st| item_def(st.item)))
            .map(|d| match d.kind {
                ItemKind::Armor { toughness, .. } => toughness,
                _ => 0.0,
            })
            .sum()
    }

    /// Total knockback resistance (`0.0..=1.0`).
    #[must_use]
    pub fn total_knockback_resistance(&self) -> f32 {
        self.slots
            .iter()
            .filter_map(|s| s.and_then(|st| item_def(st.item)))
            .map(|d| match d.kind {
                ItemKind::Armor {
                    knockback_resistance,
                    ..
                } => knockback_resistance,
                _ => 0.0,
            })
            .sum::<f32>()
            .min(1.0)
    }

    /// Applies `wear` durability damage to every equipped armor piece, breaking any that reach max durability.
    /// Returns the number of pieces that broke.
    pub fn damage_all(&mut self, wear: u16) -> u8 {
        let mut broken = 0u8;
        for slot in &mut self.slots {
            if let Some(st) = slot.as_mut() {
                if let Some(ItemKind::Armor { durability, .. }) = item_def(st.item).map(|d| d.kind)
                {
                    st.damage = st.damage.saturating_add(wear);
                    if st.damage >= durability {
                        *slot = None;
                        broken += 1;
                    }
                }
            }
        }
        broken
    }
}

/// Exact Minecraft 1.9+ armor damage reduction formula.
#[must_use]
pub fn armor_damage_reduction(raw_damage: f32, defense: u8, toughness: f32) -> f32 {
    if !raw_damage.is_finite() || raw_damage <= 0.0 {
        return 0.0;
    }
    let def = f32::from(defense);
    let effective = (def - 4.0 * raw_damage / (toughness + 8.0))
        .max(def / 5.0)
        .min(20.0);
    raw_damage * (1.0 - effective / 25.0)
}

// ---------------------------------------------------------------------------
// 8. Shield Block
// ---------------------------------------------------------------------------

/// Runtime state of a player's shield.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct ShieldState {
    /// `true` while the player is holding right-click to raise the shield.
    pub raising: bool,
    /// Ticks remaining while disabled by an axe hit (`100` ticks = 5s).
    pub disable_ticks: u16,
}

impl ShieldState {
    /// Advances shield disable cooldown by 1 tick.
    pub fn tick(&mut self) {
        self.disable_ticks = self.disable_ticks.saturating_sub(1);
    }

    /// Returns `true` if the shield can currently block attacks.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.raising && self.disable_ticks == 0
    }
}

/// Outcome of resolving an incoming hit against a shield.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ShieldBlockResult {
    /// `true` if the hit was blocked.
    pub blocked: bool,
    /// Remaining damage passed through to the player (`0.0` when blocked).
    pub remaining_damage: f32,
    /// Durability wear applied to the shield (`0` if not blocked or damage < 3.0).
    pub shield_wear: u16,
    /// `true` if the attacker's axe disabled the shield for 100 ticks.
    pub disabled_by_axe: bool,
}

/// Resolves an incoming hit of `raw_damage` from horizontal direction `dot_front`
/// (`>= 0.0` means attack came from in front of the defender).
pub fn resolve_shield_block(
    shield: &mut ShieldState,
    raw_damage: f32,
    dot_front: f32,
    attacker_uses_axe: bool,
) -> ShieldBlockResult {
    if !shield.is_active() || dot_front < 0.0 {
        return ShieldBlockResult {
            blocked: false,
            remaining_damage: raw_damage.max(0.0),
            shield_wear: 0,
            disabled_by_axe: false,
        };
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let shield_wear = if raw_damage >= 3.0 {
        1 + (raw_damage.floor() as u16)
    } else {
        0
    };
    let disabled_by_axe = attacker_uses_axe;
    if disabled_by_axe {
        shield.disable_ticks = 100;
        shield.raising = false;
    }
    ShieldBlockResult {
        blocked: true,
        remaining_damage: 0.0,
        shield_wear,
        disabled_by_axe,
    }
}

// ---------------------------------------------------------------------------
// 9. Elytra Glide Stub
// ---------------------------------------------------------------------------

/// Runtime state for elytra gliding (stubbed aerodynamics, vanilla durability rule).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct ElytraState {
    /// `true` while actively gliding.
    pub gliding: bool,
    /// Ticks spent gliding since last durability tick (`20` ticks = 1 wear).
    pub flight_ticks: u32,
}

/// Output of one elytra glide tick.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ElytraStep {
    /// Whether the player remains gliding.
    pub gliding: bool,
    /// Horizontal speed multiplier (blocks/tick).
    pub forward_speed: f32,
    /// Vertical velocity (blocks/tick, negative = descending).
    pub vertical_speed: f32,
    /// Durability consumed on this tick (`0` or `1`; stops at `durability - 1` so elytra never breaks completely).
    pub durability_used: u16,
}

/// Advances elytra glide by 1 tick given equipped `chest_stack`, `on_ground`, `pitch_rad`,
/// and whether a `firework_boost` was triggered this tick.
pub fn step_elytra_glide(
    state: &mut ElytraState,
    chest_stack: Option<&mut ItemStack>,
    on_ground: bool,
    pitch_rad: f32,
    firework_boost: bool,
) -> ElytraStep {
    let Some(stack) = chest_stack else {
        state.gliding = false;
        return ElytraStep {
            gliding: false,
            forward_speed: 0.0,
            vertical_speed: 0.0,
            durability_used: 0,
        };
    };
    let Some(ItemKind::Equipment {
        kind: EquipmentKind::Elytra,
        durability,
    }) = item_def(stack.item).map(|d| d.kind)
    else {
        state.gliding = false;
        return ElytraStep {
            gliding: false,
            forward_speed: 0.0,
            vertical_speed: 0.0,
            durability_used: 0,
        };
    };
    // Vanilla: elytra stops working at 1 durability remaining (damage >= durability - 1).
    if on_ground || stack.damage + 1 >= durability {
        state.gliding = false;
        return ElytraStep {
            gliding: false,
            forward_speed: 0.0,
            vertical_speed: 0.0,
            durability_used: 0,
        };
    }

    state.gliding = true;
    state.flight_ticks += 1;
    let mut durability_used = 0u16;
    if state.flight_ticks.is_multiple_of(20) {
        stack.damage = (stack.damage + 1).min(durability - 1);
        durability_used = 1;
    }

    let base_forward = if firework_boost { 1.5 } else { 0.85 };
    let vertical = if firework_boost {
        pitch_rad.sin() * 0.7
    } else {
        (-0.08 + pitch_rad.sin() * 0.25).clamp(-0.6, 0.3)
    };

    ElytraStep {
        gliding: true,
        forward_speed: base_forward,
        vertical_speed: vertical,
        durability_used,
    }
}

// ---------------------------------------------------------------------------
// 10. Fishing Rod Stub
// ---------------------------------------------------------------------------

/// Lifecycle phase of a cast fishing bobber.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum FishingPhase {
    /// Rod is not cast.
    #[default]
    Idle,
    /// Bobber is in water waiting for a fish.
    Waiting,
    /// A fish is biting (player can reel in for loot).
    Biting,
}

/// Deterministic fishing rod state (stubbed bobber physics).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct FishingRodState {
    /// Current phase.
    pub phase: FishingPhase,
    /// Remaining ticks in `Waiting` (`100..=600`) or `Biting` (`40`).
    pub timer_ticks: u16,
}

/// Fishing loot table (fish, treasure, junk).
pub const FISHING_LOOT_TABLE: &[&str] = &[
    "zc:cod",
    "zc:cod",
    "zc:cod",
    "zc:salmon",
    "zc:salmon",
    "zc:tropical_fish",
    "zc:pufferfish",
    "zc:name_tag",
    "zc:saddle",
    "zc:nautilus_shell",
    "zc:enchanted_book",
    "zc:leather_boots",
];

/// Casts the fishing rod into water with deterministic wait timer `100..=600`.
pub fn cast_fishing_rod(state: &mut FishingRodState, next_bounded: &mut dyn FnMut(u64) -> u64) {
    state.phase = FishingPhase::Waiting;
    #[allow(clippy::cast_possible_truncation)]
    let wait = 100 + (next_bounded(501) as u16);
    state.timer_ticks = wait;
}

/// Advances the fishing rod state by 1 tick; if `reel_in` is `true` during `Biting`,
/// returns `Some(loot_key)` and resets to `Idle`.
pub fn step_fishing_stub(
    state: &mut FishingRodState,
    reel_in: bool,
    next_bounded: &mut dyn FnMut(u64) -> u64,
) -> Option<&'static str> {
    if reel_in {
        let caught = if state.phase == FishingPhase::Biting {
            #[allow(clippy::cast_possible_truncation)]
            let idx =
                (next_bounded(FISHING_LOOT_TABLE.len() as u64) as usize) % FISHING_LOOT_TABLE.len();
            Some(FISHING_LOOT_TABLE[idx])
        } else {
            None
        };
        state.phase = FishingPhase::Idle;
        state.timer_ticks = 0;
        return caught;
    }
    match state.phase {
        FishingPhase::Idle => None,
        FishingPhase::Waiting => {
            state.timer_ticks = state.timer_ticks.saturating_sub(1);
            if state.timer_ticks == 0 {
                state.phase = FishingPhase::Biting;
                state.timer_ticks = 40;
            }
            None
        }
        FishingPhase::Biting => {
            state.timer_ticks = state.timer_ticks.saturating_sub(1);
            if state.timer_ticks == 0 {
                cast_fishing_rod(state, next_bounded);
            }
            None
        }
    }
}

// ---------------------------------------------------------------------------
// 11. XP Orbs & Levels
// ---------------------------------------------------------------------------

/// Exact Minecraft XP required to advance from `level` to `level + 1`.
#[must_use]
pub const fn xp_for_next_level(level: u32) -> u32 {
    if level <= 15 {
        2 * level + 7
    } else if level <= 30 {
        5 * level - 38
    } else {
        9 * level - 158
    }
}

/// Cumulative XP required to reach `level` from level `0`.
#[must_use]
pub fn total_xp_for_level(level: u32) -> u32 {
    (0..level).map(xp_for_next_level).sum()
}

/// Player experience level and progress state.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct XpState {
    /// Current integer XP level.
    pub level: u32,
    /// XP accumulated within the current level (`0..xp_for_next_level(level)`).
    pub xp_in_level: u32,
    /// Total lifetime XP points earned.
    pub total_xp: u32,
}

impl XpState {
    /// Adds `points` of XP (e.g. from collected XP orbs or furnace smelting) and levels up.
    pub fn add_xp(&mut self, mut points: u32) {
        self.total_xp = self.total_xp.saturating_add(points);
        while points > 0 {
            let need = xp_for_next_level(self.level).saturating_sub(self.xp_in_level);
            if points >= need {
                points -= need;
                self.level = self.level.saturating_add(1);
                self.xp_in_level = 0;
            } else {
                self.xp_in_level += points;
                points = 0;
            }
        }
    }

    /// Deducts `levels` (e.g. enchanting or anvil repair); returns `false` if insufficient.
    pub fn spend_levels(&mut self, levels: u32) -> bool {
        if self.level < levels {
            return false;
        }
        self.level -= levels;
        let cap = xp_for_next_level(self.level);
        if self.xp_in_level >= cap {
            self.xp_in_level = cap - 1;
        }
        true
    }

    /// Normalized progress bar fill (`0.0..1.0`).
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn progress(&self) -> f32 {
        let need = xp_for_next_level(self.level).max(1);
        (self.xp_in_level as f32 / need as f32).clamp(0.0, 1.0)
    }
}
