//! Deterministic Minecraft enchantments system: 42 main enchantments,
//! compatibility/applicability rules, enchanting table (bookshelf-scaled 3-slot
//! offers + lapis/XP), anvil combining/books/renaming/prior-work-penalty,
//! enchanted books, and combat/tool/armor modifiers.

use zc_registry::ToolTag;

use crate::{
    item_def, ArmorSlot, EquipmentKind, ItemDef, ItemId, ItemKind, ItemStack, RangedKind, XpState,
};

/// All 42 main Minecraft Java 26.1 enchantments.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Enchantment {
    /// Reduces most damage types (max IV).
    Protection = 0,
    /// Reduces fire/lava damage and burn time (max IV).
    FireProtection = 1,
    /// Reduces fall damage (max IV).
    FeatherFalling = 2,
    /// Reduces explosion damage and knockback (max IV).
    BlastProtection = 3,
    /// Reduces projectile damage (max IV).
    ProjectileProtection = 4,
    /// Extends underwater breathing (max III).
    Respiration = 5,
    /// Removes underwater mining speed penalty (max I).
    AquaAffinity = 6,
    /// Damages attackers (max III).
    Thorns = 7,
    /// Increases underwater movement speed (max III).
    DepthStrider = 8,
    /// Freezes water into frosted ice while walking (max II, treasure).
    FrostWalker = 9,
    /// Prevents unequipping armor (max I, curse/treasure).
    CurseOfBinding = 10,
    /// Increases speed on soul sand/soul soil (max III, treasure).
    SoulSpeed = 11,
    /// Increases crouch movement speed (max III, treasure).
    SwiftSneak = 12,
    /// Increases melee damage against all mobs (max V).
    Sharpness = 13,
    /// Increases melee damage against undead mobs (max V).
    Smite = 14,
    /// Increases melee damage against arthropods (max V).
    BaneOfArthropods = 15,
    /// Increases melee knockback (max II).
    Knockback = 16,
    /// Sets melee targets on fire (max II).
    FireAspect = 17,
    /// Increases mob loot drops (max III).
    Looting = 18,
    /// Increases sweep attack damage (max III).
    SweepingEdge = 19,
    /// Increases mining speed (max V).
    Efficiency = 20,
    /// Mines blocks intact instead of drops (max I).
    SilkTouch = 21,
    /// Chance to avoid durability loss (max III).
    Unbreaking = 22,
    /// Multiplies block drops (max III).
    Fortune = 23,
    /// Increases bow arrow damage (max V).
    Power = 24,
    /// Increases bow arrow knockback (max II).
    Punch = 25,
    /// Ignites bow arrows (max I).
    Flame = 26,
    /// Prevents arrow consumption on bow (max I).
    Infinity = 27,
    /// Increases treasure chance while fishing (max III).
    LuckOfTheSea = 28,
    /// Decreases fishing wait time (max III).
    Lure = 29,
    /// Trident returns after being thrown (max III).
    Loyalty = 30,
    /// Increases trident damage against aquatic mobs (max V).
    Impaling = 31,
    /// Launches player forward with trident in water/rain (max III).
    Riptide = 32,
    /// Summons lightning on trident hit during thunderstorm (max I).
    Channeling = 33,
    /// Fires 3 arrows/rockets from crossbow (max I).
    Multishot = 34,
    /// Speeds up crossbow reload (max III).
    QuickCharge = 35,
    /// Crossbow arrows pierce multiple entities (max IV).
    Piercing = 36,
    /// Increases mace smash damage per block fallen (max V).
    Density = 37,
    /// Reduces target armor effectiveness on mace hit (max IV).
    Breach = 38,
    /// Launches player upward on mace smash (max III, treasure).
    WindBurst = 39,
    /// Repairs item using collected XP orbs (max I, treasure).
    Mending = 40,
    /// Destroys item on player death (max I, curse/treasure).
    CurseOfVanishing = 41,
}

/// All 42 enchantments in deterministic enum order.
pub const ALL_ENCHANTMENTS: &[Enchantment] = &[
    Enchantment::Protection,
    Enchantment::FireProtection,
    Enchantment::FeatherFalling,
    Enchantment::BlastProtection,
    Enchantment::ProjectileProtection,
    Enchantment::Respiration,
    Enchantment::AquaAffinity,
    Enchantment::Thorns,
    Enchantment::DepthStrider,
    Enchantment::FrostWalker,
    Enchantment::CurseOfBinding,
    Enchantment::SoulSpeed,
    Enchantment::SwiftSneak,
    Enchantment::Sharpness,
    Enchantment::Smite,
    Enchantment::BaneOfArthropods,
    Enchantment::Knockback,
    Enchantment::FireAspect,
    Enchantment::Looting,
    Enchantment::SweepingEdge,
    Enchantment::Efficiency,
    Enchantment::SilkTouch,
    Enchantment::Unbreaking,
    Enchantment::Fortune,
    Enchantment::Power,
    Enchantment::Punch,
    Enchantment::Flame,
    Enchantment::Infinity,
    Enchantment::LuckOfTheSea,
    Enchantment::Lure,
    Enchantment::Loyalty,
    Enchantment::Impaling,
    Enchantment::Riptide,
    Enchantment::Channeling,
    Enchantment::Multishot,
    Enchantment::QuickCharge,
    Enchantment::Piercing,
    Enchantment::Density,
    Enchantment::Breach,
    Enchantment::WindBurst,
    Enchantment::Mending,
    Enchantment::CurseOfVanishing,
];

impl Enchantment {
    /// Maximum legal enchantment level.
    #[must_use]
    pub const fn max_level(self) -> u8 {
        match self {
            Self::AquaAffinity
            | Self::CurseOfBinding
            | Self::SilkTouch
            | Self::Flame
            | Self::Infinity
            | Self::Channeling
            | Self::Multishot
            | Self::Mending
            | Self::CurseOfVanishing => 1,
            Self::FrostWalker | Self::Knockback | Self::FireAspect | Self::Punch => 2,
            Self::Respiration
            | Self::Thorns
            | Self::DepthStrider
            | Self::SoulSpeed
            | Self::SwiftSneak
            | Self::Looting
            | Self::SweepingEdge
            | Self::Unbreaking
            | Self::Fortune
            | Self::LuckOfTheSea
            | Self::Lure
            | Self::Loyalty
            | Self::Riptide
            | Self::QuickCharge
            | Self::WindBurst => 3,
            Self::Protection
            | Self::FireProtection
            | Self::FeatherFalling
            | Self::BlastProtection
            | Self::ProjectileProtection
            | Self::Piercing
            | Self::Breach => 4,
            Self::Sharpness
            | Self::Smite
            | Self::BaneOfArthropods
            | Self::Efficiency
            | Self::Power
            | Self::Impaling
            | Self::Density => 5,
        }
    }

    /// Relative rarity weight for enchanting-table rolls (higher = more common).
    #[must_use]
    pub const fn weight(self) -> u8 {
        match self {
            Self::Protection
            | Self::Sharpness
            | Self::Efficiency
            | Self::Power
            | Self::Piercing => 10,
            Self::FireProtection
            | Self::FeatherFalling
            | Self::ProjectileProtection
            | Self::Smite
            | Self::BaneOfArthropods
            | Self::Knockback
            | Self::Unbreaking
            | Self::Loyalty
            | Self::QuickCharge
            | Self::Density => 5,
            Self::BlastProtection
            | Self::Respiration
            | Self::AquaAffinity
            | Self::DepthStrider
            | Self::FrostWalker
            | Self::FireAspect
            | Self::Looting
            | Self::SweepingEdge
            | Self::Fortune
            | Self::Punch
            | Self::Flame
            | Self::LuckOfTheSea
            | Self::Lure
            | Self::Impaling
            | Self::Riptide
            | Self::Multishot
            | Self::Breach
            | Self::WindBurst
            | Self::Mending => 2,
            Self::Thorns
            | Self::CurseOfBinding
            | Self::SoulSpeed
            | Self::SwiftSneak
            | Self::SilkTouch
            | Self::Infinity
            | Self::Channeling
            | Self::CurseOfVanishing => 1,
        }
    }

    /// True if treasure-only (cannot appear directly on an enchanting table).
    #[must_use]
    pub const fn is_treasure(self) -> bool {
        matches!(
            self,
            Self::FrostWalker
                | Self::CurseOfBinding
                | Self::SoulSpeed
                | Self::SwiftSneak
                | Self::WindBurst
                | Self::Mending
                | Self::CurseOfVanishing
        )
    }

    /// True if this enchantment is a curse.
    #[must_use]
    pub const fn is_curse(self) -> bool {
        matches!(self, Self::CurseOfBinding | Self::CurseOfVanishing)
    }

    /// Anvil cost multiplier per level (`from_book` halves vanilla multipliers, min 1).
    #[must_use]
    pub const fn anvil_multiplier(self, from_book: bool) -> u32 {
        let item_mult = match self.weight() {
            10 => 1,
            5 => 2,
            2 => 4,
            _ => 8,
        };
        if from_book {
            let half = item_mult / 2;
            if half == 0 {
                1
            } else {
                half
            }
        } else {
            item_mult
        }
    }

    /// Returns `true` if `self` and `other` are mutually exclusive on the same item.
    #[must_use]
    pub const fn conflicts_with(self, other: Self) -> bool {
        const fn is_prot(e: Enchantment) -> bool {
            matches!(
                e,
                Enchantment::Protection
                    | Enchantment::FireProtection
                    | Enchantment::BlastProtection
                    | Enchantment::ProjectileProtection
            )
        }
        const fn is_dmg(e: Enchantment) -> bool {
            matches!(
                e,
                Enchantment::Sharpness
                    | Enchantment::Smite
                    | Enchantment::BaneOfArthropods
                    | Enchantment::Density
                    | Enchantment::Breach
            )
        }
        if self as u8 == other as u8 {
            return false;
        }
        if is_prot(self) && is_prot(other) {
            return true;
        }
        if is_dmg(self) && is_dmg(other) {
            return true;
        }
        matches!(
            (self, other),
            (Self::SilkTouch, Self::Fortune)
                | (Self::Fortune, Self::SilkTouch)
                | (Self::DepthStrider, Self::FrostWalker)
                | (Self::FrostWalker, Self::DepthStrider)
                | (Self::Infinity, Self::Mending)
                | (Self::Mending, Self::Infinity)
                | (Self::Multishot, Self::Piercing)
                | (Self::Piercing, Self::Multishot)
                | (Self::Riptide, Self::Loyalty | Self::Channeling)
                | (Self::Loyalty | Self::Channeling, Self::Riptide)
        )
    }

    /// Returns `true` if `self` can be applied to `def` (on table or anvil).
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn applies_to_item(self, def: &ItemDef) -> bool {
        if def.key == "zc:book" || def.key == "zc:enchanted_book" {
            return true;
        }
        let has_durability = matches!(
            def.kind,
            ItemKind::Tool { .. }
                | ItemKind::Weapon { .. }
                | ItemKind::Armor { .. }
                | ItemKind::Ranged { .. }
                | ItemKind::Equipment { .. }
        );
        match self {
            Self::Unbreaking | Self::Mending => has_durability,
            Self::CurseOfVanishing => has_durability || def.key == "zc:compass",
            Self::Protection
            | Self::FireProtection
            | Self::BlastProtection
            | Self::ProjectileProtection
            | Self::Thorns => matches!(def.kind, ItemKind::Armor { .. }),
            Self::CurseOfBinding => {
                matches!(
                    def.kind,
                    ItemKind::Armor { .. }
                        | ItemKind::Equipment {
                            kind: EquipmentKind::Elytra,
                            ..
                        }
                )
            }
            Self::Respiration | Self::AquaAffinity => matches!(
                def.kind,
                ItemKind::Armor {
                    slot: ArmorSlot::Helmet,
                    ..
                }
            ),
            Self::SwiftSneak => matches!(
                def.kind,
                ItemKind::Armor {
                    slot: ArmorSlot::Leggings,
                    ..
                }
            ),
            Self::FeatherFalling | Self::DepthStrider | Self::FrostWalker | Self::SoulSpeed => {
                matches!(
                    def.kind,
                    ItemKind::Armor {
                        slot: ArmorSlot::Boots,
                        ..
                    }
                )
            }
            Self::Sharpness | Self::Smite | Self::BaneOfArthropods => {
                (matches!(def.kind, ItemKind::Weapon { .. })
                    && def.key != "zc:trident"
                    && def.key != "zc:mace")
                    || matches!(
                        def.kind,
                        ItemKind::Tool {
                            tag: ToolTag::Axe,
                            ..
                        }
                    )
            }
            Self::Knockback | Self::FireAspect | Self::Looting | Self::SweepingEdge => {
                matches!(def.kind, ItemKind::Weapon { .. })
                    && def.key != "zc:trident"
                    && def.key != "zc:mace"
            }
            Self::Efficiency | Self::SilkTouch | Self::Fortune => {
                matches!(
                    def.kind,
                    ItemKind::Tool {
                        tag: ToolTag::Pickaxe | ToolTag::Axe | ToolTag::Shovel | ToolTag::Hoe,
                        ..
                    }
                ) || (self == Self::Efficiency
                    && matches!(
                        def.kind,
                        ItemKind::Tool {
                            tag: ToolTag::Shears,
                            ..
                        }
                    ))
            }
            Self::Power | Self::Punch | Self::Flame | Self::Infinity => matches!(
                def.kind,
                ItemKind::Ranged {
                    kind: RangedKind::Bow,
                    ..
                }
            ),
            Self::Multishot | Self::QuickCharge | Self::Piercing => matches!(
                def.kind,
                ItemKind::Ranged {
                    kind: RangedKind::Crossbow,
                    ..
                }
            ),
            Self::LuckOfTheSea | Self::Lure => matches!(
                def.kind,
                ItemKind::Ranged {
                    kind: RangedKind::FishingRod,
                    ..
                }
            ),
            Self::Loyalty | Self::Impaling | Self::Riptide | Self::Channeling => {
                def.key == "zc:trident"
            }
            Self::Density | Self::Breach | Self::WindBurst => def.key == "zc:mace",
        }
    }
}

/// Deterministic sorted map of `(Enchantment, level)` attached to an item or enchanted book.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemEnchantments {
    /// Active enchantments sorted by `Enchantment` discriminant, with `level >= 1`.
    pub entries: Vec<(Enchantment, u8)>,
}

impl ItemEnchantments {
    /// Returns the level of `ench` (`0` if absent).
    #[must_use]
    pub fn level_of(&self, ench: Enchantment) -> u8 {
        self.entries
            .iter()
            .find(|(e, _)| *e == ench)
            .map_or(0, |(_, lvl)| *lvl)
    }

    /// True if no enchantments are present.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// True if `ench` does not conflict with any existing enchantment.
    #[must_use]
    pub fn is_compatible_with(&self, ench: Enchantment) -> bool {
        !self.entries.iter().any(|(e, _)| e.conflicts_with(ench))
    }

    /// Adds or upgrades an enchantment (respecting `max_level()` and conflicts).
    /// Returns `true` if the enchantment list changed.
    pub fn add_or_upgrade(&mut self, ench: Enchantment, level: u8) -> bool {
        let clamped = level.clamp(1, ench.max_level());
        if let Some((_, existing)) = self.entries.iter_mut().find(|(e, _)| *e == ench) {
            let next = if *existing == clamped {
                (*existing + 1).min(ench.max_level())
            } else {
                (*existing).max(clamped)
            };
            if next != *existing {
                *existing = next;
                return true;
            }
            return false;
        }
        if !self.is_compatible_with(ench) {
            return false;
        }
        self.entries.push((ench, clamped));
        self.entries.sort_by_key(|(e, _)| *e);
        true
    }
}

/// Stored enchantments payload for an `enchanted_book`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnchantedBook {
    /// Stored enchantments ready to be applied on an anvil.
    pub stored: ItemEnchantments,
}

impl EnchantedBook {
    /// Creates an enchanted book with a single stored enchantment.
    #[must_use]
    pub fn single(ench: Enchantment, level: u8) -> Self {
        let mut stored = ItemEnchantments::default();
        stored.add_or_upgrade(ench, level);
        Self { stored }
    }
}

// ---------------------------------------------------------------------------
// Enchanting Table
// ---------------------------------------------------------------------------

/// One of the 3 slots offered by an enchanting table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnchantingOffer {
    /// Slot index (`0` = top, `1` = middle, `2` = bottom).
    pub slot: u8,
    /// Minimum player XP level required to select this offer.
    pub required_level: u32,
    /// Lapis lazuli consumed (`1`, `2`, or `3`).
    pub lapis_cost: u8,
    /// Player XP levels deducted (`1`, `2`, or `3`).
    pub xp_level_cost: u32,
    /// Visible clue enchantment shown in the UI.
    pub clue: (Enchantment, u8),
    /// Full deterministic enchantment set granted when selected.
    pub enchantments: ItemEnchantments,
}

/// Errors returned by enchanting table operations.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EnchantError {
    /// Player XP level is below `offer.required_level`.
    InsufficientLevel,
    /// Not enough lapis lazuli available.
    InsufficientLapis,
}

/// Vanilla enchantability value for an item (0 = cannot be enchanted on a table).
#[must_use]
pub fn item_enchantability(def: &ItemDef) -> u32 {
    if def.key == "zc:book" {
        return 1;
    }
    if def.key.starts_with("zc:golden_") {
        return if matches!(def.kind, ItemKind::Armor { .. }) {
            25
        } else {
            22
        };
    }
    if def.key.starts_with("zc:wooden_") || def.key.starts_with("zc:leather_") {
        return 15;
    }
    if def.key.starts_with("zc:netherite_") {
        return 15;
    }
    if def.key.starts_with("zc:iron_") {
        return if matches!(def.kind, ItemKind::Armor { .. }) {
            9
        } else {
            14
        };
    }
    if def.key.starts_with("zc:chainmail_") {
        return 12;
    }
    if def.key.starts_with("zc:copper_") || def.key.starts_with("zc:diamond_") {
        return 10;
    }
    if def.key.starts_with("zc:stone_") {
        return 5;
    }
    match def.kind {
        ItemKind::Ranged { .. } | ItemKind::Weapon { .. } | ItemKind::Armor { .. } => 1,
        _ => 0,
    }
}

const fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Deterministically generates the 3 enchanting table offers for `item` given
/// `bookshelves` (clamped to `0..=15`) and `table_seed`.
#[must_use]
pub fn generate_table_offers(
    item: ItemId,
    bookshelves: u8,
    table_seed: u64,
) -> [Option<EnchantingOffer>; 3] {
    let Some(def) = item_def(item) else {
        return [None, None, None];
    };
    let enchantability = item_enchantability(def);
    if enchantability == 0 {
        return [None, None, None];
    }
    let eligible: Vec<Enchantment> = ALL_ENCHANTMENTS
        .iter()
        .copied()
        .filter(|e| !e.is_treasure() && e.applies_to_item(def))
        .collect();
    if eligible.is_empty() {
        return [None, None, None];
    }
    let books = u32::from(bookshelves.min(15));
    let mut rng = table_seed ^ u64::from(item.0).wrapping_mul(0x517C_C1B7_2722_0A95);
    let base = (splitmix64(&mut rng) % 8) as u32
        + 1
        + (books / 2)
        + (splitmix64(&mut rng) % u64::from(books + 1)) as u32;
    let slot_levels = [
        (base / 3).max(1),
        (base * 2) / 3 + 1,
        base.max(books * 2).max(1),
    ];

    let mut out: [Option<EnchantingOffer>; 3] = [None, None, None];
    for slot in 0..3_usize {
        let req = slot_levels[slot];
        let mut modified = req
            + 1
            + (splitmix64(&mut rng) % u64::from(enchantability / 4 + 1)) as u32
            + (splitmix64(&mut rng) % u64::from(enchantability / 4 + 1)) as u32;
        let mut rolled = ItemEnchantments::default();
        // Pick primary enchantment weighted by rarity.
        let mut pool = eligible.clone();
        while !pool.is_empty() {
            let total_w: u64 = pool.iter().map(|e| u64::from(e.weight())).sum();
            let mut pick = splitmix64(&mut rng) % total_w;
            let mut chosen = pool[0];
            for &cand in &pool {
                let w = u64::from(cand.weight());
                if pick < w {
                    chosen = cand;
                    break;
                }
                pick -= w;
            }
            let max_l = chosen.max_level();
            let level = (((modified.min(30) * u32::from(max_l)) / 30).max(1) as u8).min(max_l);
            rolled.add_or_upgrade(chosen, level);
            pool.retain(|e| *e != chosen && !e.conflicts_with(chosen));
            // Chance for bonus enchantment decreases as modified level halves.
            let continue_roll = (splitmix64(&mut rng) % 50) as u32;
            if continue_roll > modified {
                break;
            }
            modified /= 2;
        }
        if let Some(&clue) = rolled.entries.first() {
            let slot_u8 = slot as u8;
            out[slot] = Some(EnchantingOffer {
                slot: slot_u8,
                required_level: req,
                lapis_cost: slot_u8 + 1,
                xp_level_cost: u32::from(slot_u8 + 1),
                clue,
                enchantments: rolled,
            });
        }
    }
    out
}

/// Applies a selected [`EnchantingOffer`], validating and deducting XP levels and lapis count
/// (bypassed in Creative mode).
///
/// # Errors
/// Returns [`EnchantError::InsufficientLevel`] or [`EnchantError::InsufficientLapis`] in Survival.
pub fn apply_table_offer(
    offer: &EnchantingOffer,
    xp: &mut XpState,
    lapis_available: &mut u8,
    creative_mode: bool,
) -> Result<ItemEnchantments, EnchantError> {
    if !creative_mode {
        if xp.level < offer.required_level {
            return Err(EnchantError::InsufficientLevel);
        }
        if *lapis_available < offer.lapis_cost {
            return Err(EnchantError::InsufficientLapis);
        }
        xp.level = xp.level.saturating_sub(offer.xp_level_cost);
        *lapis_available -= offer.lapis_cost;
    }
    Ok(offer.enchantments.clone())
}

// ---------------------------------------------------------------------------
// Anvil
// ---------------------------------------------------------------------------

/// Input slot for an anvil operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnvilInput {
    /// Item stack in the slot.
    pub item: ItemStack,
    /// Enchantments on the item (or stored enchantments if `enchanted_book`).
    pub enchantments: ItemEnchantments,
    /// Prior work penalty (`0`, `1`, `3`, `7`, `15`, `31`, ...).
    pub prior_work_penalty: u32,
    /// Optional existing custom name.
    pub custom_name: Option<String>,
}

/// Output of a successful anvil operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnvilOutput {
    /// Resulting item stack (possibly repaired).
    pub result: ItemStack,
    /// Resulting enchantments.
    pub enchantments: ItemEnchantments,
    /// Updated prior work penalty (`max(left, right) * 2 + 1`, unchanged on pure rename).
    pub prior_work_penalty: u32,
    /// Resulting custom name.
    pub custom_name: Option<String>,
    /// XP level cost required to take the output.
    pub level_cost: u32,
}

/// Errors returned by [`anvil_combine`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AnvilError {
    /// Left and right inputs cannot be combined and no rename was requested.
    Incompatible,
    /// Cost exceeds the Survival 39-level cap ("Too Expensive!").
    TooExpensive(u32),
}

/// Returns the base repair material key for a tool, weapon, or armor key.
#[must_use]
fn repair_material_key(item_key: &str) -> Option<&'static str> {
    if item_key.starts_with("zc:iron_") {
        Some("zc:iron_ingot")
    } else if item_key.starts_with("zc:diamond_") {
        Some("zc:diamond")
    } else if item_key.starts_with("zc:golden_") {
        Some("zc:gold_ingot")
    } else if item_key.starts_with("zc:netherite_") {
        Some("zc:netherite_ingot")
    } else if item_key.starts_with("zc:copper_") {
        Some("zc:copper_ingot")
    } else if item_key.starts_with("zc:leather_") {
        Some("zc:leather")
    } else if item_key.starts_with("zc:stone_") {
        Some("zc:cobblestone")
    } else if item_key == "zc:elytra" {
        Some("zc:phantom_membrane")
    } else {
        None
    }
}

/// Returns the maximum durability of an item if it is damageable.
#[must_use]
pub fn item_max_durability(def: &ItemDef) -> Option<u16> {
    match def.kind {
        ItemKind::Tool { durability, .. }
        | ItemKind::Weapon { durability, .. }
        | ItemKind::Armor { durability, .. }
        | ItemKind::Ranged { durability, .. }
        | ItemKind::Equipment { durability, .. } => Some(durability),
        _ => None,
    }
}

/// Combines `left` with optional `right` (same item, `enchanted_book`, or repair material)
/// and optional `rename` on an anvil.
///
/// # Errors
/// Returns [`AnvilError::Incompatible`] if no valid change occurred, or
/// [`AnvilError::TooExpensive`] if cost exceeds 39 levels in Survival mode.
#[allow(clippy::too_many_lines)]
pub fn anvil_combine(
    left: &AnvilInput,
    right: Option<&AnvilInput>,
    rename: Option<&str>,
    creative_mode: bool,
) -> Result<AnvilOutput, AnvilError> {
    let left_def = item_def(left.item.item).ok_or(AnvilError::Incompatible)?;
    let mut result_stack = left.item;
    let mut result_ench = left.enchantments.clone();
    let mut work_cost = 0_u32;
    let mut did_work = false;
    let mut right_pwp = 0_u32;

    if let Some(r) = right {
        let right_def = item_def(r.item.item).ok_or(AnvilError::Incompatible)?;
        right_pwp = r.prior_work_penalty;
        let is_book = right_def.key == "zc:enchanted_book";
        let is_same = r.item.item == left.item.item;
        let is_repair_mat = repair_material_key(left_def.key) == Some(right_def.key);

        if is_repair_mat {
            let max_dur = item_max_durability(left_def).ok_or(AnvilError::Incompatible)?;
            if result_stack.damage == 0 {
                return Err(AnvilError::Incompatible);
            }
            let per_unit = (max_dur / 4).max(1);
            let units_needed = result_stack.damage.div_ceil(per_unit);
            let units_used = units_needed.min(u16::from(r.item.count));
            result_stack.damage = result_stack.damage.saturating_sub(units_used * per_unit);
            work_cost += u32::from(units_used);
            did_work = true;
        } else if is_same || is_book {
            if is_same && !is_book {
                if let Some(max_dur) = item_max_durability(left_def) {
                    if result_stack.damage > 0 {
                        let left_rem = max_dur.saturating_sub(result_stack.damage);
                        let right_rem = max_dur.saturating_sub(r.item.damage);
                        let bonus = (max_dur * 12) / 100;
                        let combined_rem = (left_rem + right_rem + bonus).min(max_dur);
                        result_stack.damage = max_dur.saturating_sub(combined_rem);
                        work_cost += 2;
                        did_work = true;
                    }
                }
            }
            let mut applied_any = false;
            for &(ench, r_lvl) in &r.enchantments.entries {
                if !ench.applies_to_item(left_def) {
                    continue;
                }
                if !result_ench.is_compatible_with(ench) && result_ench.level_of(ench) == 0 {
                    work_cost += 1;
                    continue;
                }
                let before = result_ench.level_of(ench);
                let changed = result_ench.add_or_upgrade(ench, r_lvl);
                let after = result_ench.level_of(ench);
                if changed || before > 0 {
                    work_cost += u32::from(after) * ench.anvil_multiplier(is_book);
                    if changed {
                        applied_any = true;
                        did_work = true;
                    }
                }
            }
            if is_book && !applied_any {
                return Err(AnvilError::Incompatible);
            }
        } else {
            return Err(AnvilError::Incompatible);
        }
    }

    let mut custom_name = left.custom_name.clone();
    let mut renamed = false;
    if let Some(new_name) = rename {
        let trimmed = new_name.trim();
        let next_name = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        };
        if next_name != custom_name {
            custom_name = next_name;
            work_cost += 1;
            renamed = true;
        }
    }

    if !did_work && !renamed {
        return Err(AnvilError::Incompatible);
    }

    let total_cost = left.prior_work_penalty + right_pwp + work_cost;
    if !creative_mode && total_cost > 39 {
        return Err(AnvilError::TooExpensive(total_cost));
    }
    let next_pwp = if did_work {
        left.prior_work_penalty.max(right_pwp) * 2 + 1
    } else {
        left.prior_work_penalty
    };

    Ok(AnvilOutput {
        result: result_stack,
        enchantments: result_ench,
        prior_work_penalty: next_pwp,
        custom_name,
        level_cost: total_cost.max(1),
    })
}

// ---------------------------------------------------------------------------
// Gameplay Modifiers (Combat, Protection, Mining, Unbreaking, Fortune, Bow)
// ---------------------------------------------------------------------------

/// Incoming damage category for Protection EPF calculation.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum DamageKind {
    /// Generic melee/contact damage.
    Generic,
    /// Fire or lava damage.
    Fire,
    /// Fall damage.
    Fall,
    /// Explosion damage.
    Explosion,
    /// Arrow/trident/fireball projectile damage.
    Projectile,
}

/// Computes melee damage bonus from Sharpness, Smite, and Bane of Arthropods.
#[must_use]
pub fn melee_enchant_damage_bonus(
    enchants: &ItemEnchantments,
    target_is_undead: bool,
    target_is_arthropod: bool,
) -> f32 {
    let mut bonus = 0.0_f32;
    let sharp = enchants.level_of(Enchantment::Sharpness);
    if sharp > 0 {
        bonus += 0.5 * f32::from(sharp) + 0.5;
    }
    if target_is_undead {
        bonus += 2.5 * f32::from(enchants.level_of(Enchantment::Smite));
    }
    if target_is_arthropod {
        bonus += 2.5 * f32::from(enchants.level_of(Enchantment::BaneOfArthropods));
    }
    bonus
}

/// Computes total Enchantment Protection Factor (capped at 20 = 80% reduction) across worn armor.
#[must_use]
pub fn protection_epf(armor_enchants: &[&ItemEnchantments], kind: DamageKind) -> u8 {
    let mut epf = 0_u16;
    for ench in armor_enchants {
        epf += u16::from(ench.level_of(Enchantment::Protection));
        match kind {
            DamageKind::Fire => epf += u16::from(ench.level_of(Enchantment::FireProtection)) * 2,
            DamageKind::Fall => epf += u16::from(ench.level_of(Enchantment::FeatherFalling)) * 3,
            DamageKind::Explosion => {
                epf += u16::from(ench.level_of(Enchantment::BlastProtection)) * 2;
            }
            DamageKind::Projectile => {
                epf += u16::from(ench.level_of(Enchantment::ProjectileProtection)) * 2;
            }
            DamageKind::Generic => {}
        }
    }
    epf.min(20) as u8
}

/// Applies Protection EPF damage reduction (`damage * (1 - epf / 25)`).
#[must_use]
pub fn apply_protection_epf(damage: f32, epf: u8) -> f32 {
    let capped = f32::from(epf.min(20));
    damage * (1.0 - capped / 25.0)
}

/// Vanilla Efficiency mining speed bonus (`level^2 + 1` when `level > 0`).
#[must_use]
pub fn efficiency_speed_bonus(level: u8) -> f32 {
    if level == 0 {
        0.0
    } else {
        f32::from(level) * f32::from(level) + 1.0
    }
}

/// Deterministic Unbreaking check: returns `true` if durability loss is skipped.
#[must_use]
pub const fn unbreaking_skips_damage(level: u8, is_armor: bool, roll: u64) -> bool {
    if level == 0 {
        return false;
    }
    let denom = (level as u64) + 1;
    if is_armor {
        // Armor: 60% + 40%/(level+1) chance to take damage -> skip when roll%100 >= threshold.
        let take_pct = 60 + 40 / denom;
        (roll % 100) >= take_pct
    } else {
        // Tools/weapons: 1/(level+1) chance to take damage.
        !roll.is_multiple_of(denom)
    }
}

/// Deterministic Fortune bonus drops (`0..=level` extra drops on standard ore/crop blocks).
#[must_use]
pub const fn fortune_bonus_drops(level: u8, roll: u64) -> u8 {
    if level == 0 {
        return 0;
    }
    let span = (level as u64) + 2;
    let r = (roll % span) as u8;
    r.saturating_sub(1)
}

/// Vanilla Power bow damage multiplier (`1.0 + 0.25 * (level + 1)` when `level > 0`).
#[must_use]
pub fn power_bow_damage_multiplier(level: u8) -> f32 {
    if level == 0 {
        1.0
    } else {
        1.0 + 0.25 * f32::from(level + 1)
    }
}
