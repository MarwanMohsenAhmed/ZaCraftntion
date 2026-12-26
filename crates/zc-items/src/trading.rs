//! Deterministic villager and wandering trader trading stub:
//! 13 villager professions + wandering trader, Novice..Master levels,
//! deterministic offer tables, atomic inventory payment/payout, XP & level-up,
//! and offer restocking.

use crate::{item_by_key, Inventory, ItemStack};

/// Villager profession or wandering trader.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum VillagerProfession {
    /// Armorer (blast furnace).
    Armorer,
    /// Butcher (smoker).
    Butcher,
    /// Cartographer (cartography table).
    Cartographer,
    /// Cleric (brewing stand).
    Cleric,
    /// Farmer (composter).
    Farmer,
    /// Fisherman (barrel).
    Fisherman,
    /// Fletcher (fletching table).
    Fletcher,
    /// Leatherworker (cauldron).
    Leatherworker,
    /// Librarian (lectern).
    Librarian,
    /// Mason (stonecutter).
    Mason,
    /// Shepherd (loom).
    Shepherd,
    /// Toolsmith (smithing table).
    Toolsmith,
    /// Weaponsmith (grindstone).
    Weaponsmith,
    /// Wandering trader (no leveling, limited stock).
    WanderingTrader,
}

/// Villager trading tier (`1..=5`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum VillagerLevel {
    /// Level 1 (0 XP).
    Novice = 1,
    /// Level 2 (10 XP).
    Apprentice = 2,
    /// Level 3 (70 XP).
    Journeyman = 3,
    /// Level 4 (150 XP).
    Expert = 4,
    /// Level 5 (250 XP).
    Master = 5,
}

/// Cumulative villager XP thresholds for each level.
pub const VILLAGER_LEVEL_XP: [u32; 5] = [0, 10, 70, 150, 250];

impl VillagerLevel {
    /// Computes level from cumulative villager XP.
    #[must_use]
    pub const fn from_xp(xp: u32) -> Self {
        if xp >= VILLAGER_LEVEL_XP[4] {
            Self::Master
        } else if xp >= VILLAGER_LEVEL_XP[3] {
            Self::Expert
        } else if xp >= VILLAGER_LEVEL_XP[2] {
            Self::Journeyman
        } else if xp >= VILLAGER_LEVEL_XP[1] {
            Self::Apprentice
        } else {
            Self::Novice
        }
    }
}

/// A single merchant trade offer.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TradeOffer {
    /// Primary input `(item_key, count)`.
    pub cost_a: (&'static str, u8),
    /// Optional secondary input `(item_key, count)`.
    pub cost_b: Option<(&'static str, u8)>,
    /// Output `(item_key, count)`.
    pub result: (&'static str, u8),
    /// Maximum uses before restock is needed.
    pub max_uses: u8,
    /// Uses consumed since last restock.
    pub uses: u8,
    /// Villager XP granted per trade.
    pub villager_xp: u32,
    /// Player XP orbs granted per trade.
    pub player_xp: u32,
}

impl TradeOffer {
    /// True if this offer is sold out until restocked.
    #[must_use]
    pub const fn is_exhausted(&self) -> bool {
        self.uses >= self.max_uses
    }
}

/// Errors returned by [`VillagerMerchant::execute_trade`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TradeError {
    /// Offer index out of range.
    InvalidOffer,
    /// Offer has reached `max_uses` and must be restocked.
    OfferExhausted,
    /// Player inventory does not hold the required cost items.
    InsufficientPayment,
    /// Internal item key lookup failed.
    UnknownItem,
}

/// Outcome of a successful trade.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TradeResult {
    /// Result item key delivered.
    pub result_key: &'static str,
    /// Result item count delivered.
    pub result_count: u8,
    /// Overflow stack if player inventory was full.
    pub leftover: Option<ItemStack>,
    /// Player XP points granted.
    pub player_xp: u32,
    /// True if the villager leveled up and unlocked new offers.
    pub leveled_up: bool,
}

/// Deterministic villager or wandering trader merchant state.
#[derive(Clone, Debug, PartialEq)]
pub struct VillagerMerchant {
    /// Profession.
    pub profession: VillagerProfession,
    /// Current trading tier.
    pub level: VillagerLevel,
    /// Cumulative villager XP.
    pub xp: u32,
    /// Currently unlocked offers.
    pub offers: Vec<TradeOffer>,
    /// Deterministic seed for offer selection.
    pub seed: u64,
}

const fn offer(
    cost_a: (&'static str, u8),
    cost_b: Option<(&'static str, u8)>,
    result: (&'static str, u8),
    max_uses: u8,
    villager_xp: u32,
) -> TradeOffer {
    TradeOffer {
        cost_a,
        cost_b,
        result,
        max_uses,
        uses: 0,
        villager_xp,
        player_xp: 3,
    }
}

#[allow(clippy::too_many_lines)]
fn offers_for_tier(profession: VillagerProfession, level: VillagerLevel) -> Vec<TradeOffer> {
    match (profession, level) {
        (VillagerProfession::Farmer, VillagerLevel::Novice) => vec![
            offer(("zc:wheat", 20), None, ("zc:emerald", 1), 16, 2),
            offer(("zc:emerald", 1), None, ("zc:bread", 6), 16, 1),
        ],
        (VillagerProfession::Farmer, VillagerLevel::Apprentice) => vec![
            offer(("zc:pumpkin", 6), None, ("zc:emerald", 1), 12, 10),
            offer(("zc:emerald", 1), None, ("zc:pumpkin_pie", 4), 12, 5),
        ],
        (VillagerProfession::Farmer, _) => vec![offer(
            ("zc:emerald", 3),
            None,
            ("zc:golden_carrot", 3),
            12,
            30,
        )],
        (VillagerProfession::Librarian, VillagerLevel::Novice) => vec![
            offer(("zc:paper", 24), None, ("zc:emerald", 1), 16, 2),
            offer(
                ("zc:emerald", 12),
                Some(("zc:book", 1)),
                ("zc:enchanted_book", 1),
                12,
                1,
            ),
        ],
        (VillagerProfession::Librarian, VillagerLevel::Apprentice) => vec![
            offer(("zc:book", 4), None, ("zc:emerald", 1), 12, 10),
            offer(("zc:emerald", 1), None, ("zc:lantern", 1), 12, 5),
        ],
        (VillagerProfession::Librarian, _) => {
            vec![offer(("zc:emerald", 20), None, ("zc:name_tag", 1), 12, 30)]
        }
        (VillagerProfession::Fletcher, VillagerLevel::Novice) => vec![
            offer(("zc:stick", 32), None, ("zc:emerald", 1), 16, 2),
            offer(("zc:emerald", 1), None, ("zc:arrow", 16), 12, 1),
        ],
        (VillagerProfession::Fletcher, _) => {
            vec![offer(("zc:emerald", 2), None, ("zc:bow", 1), 3, 10)]
        }
        (VillagerProfession::Cleric, VillagerLevel::Novice) => vec![
            offer(("zc:rotten_flesh", 32), None, ("zc:emerald", 1), 16, 2),
            offer(("zc:emerald", 1), None, ("zc:redstone", 2), 12, 1),
        ],
        (VillagerProfession::Cleric, VillagerLevel::Apprentice) => vec![
            offer(("zc:gold_ingot", 3), None, ("zc:emerald", 1), 12, 10),
            offer(("zc:emerald", 1), None, ("zc:lapis_lazuli", 1), 12, 5),
        ],
        (VillagerProfession::Cleric, _) => vec![offer(
            ("zc:emerald", 5),
            None,
            ("zc:ender_pearl", 1),
            12,
            15,
        )],
        (VillagerProfession::Armorer, VillagerLevel::Novice) => vec![
            offer(("zc:coal", 15), None, ("zc:emerald", 1), 16, 2),
            offer(("zc:emerald", 5), None, ("zc:iron_helmet", 1), 12, 1),
        ],
        (VillagerProfession::Armorer, _) => vec![offer(
            ("zc:emerald", 14),
            None,
            ("zc:diamond_chestplate", 1),
            3,
            30,
        )],
        (VillagerProfession::Toolsmith, VillagerLevel::Novice) => vec![
            offer(("zc:coal", 15), None, ("zc:emerald", 1), 16, 2),
            offer(("zc:emerald", 1), None, ("zc:stone_pickaxe", 1), 12, 1),
        ],
        (VillagerProfession::Toolsmith, _) => vec![offer(
            ("zc:emerald", 13),
            None,
            ("zc:diamond_pickaxe", 1),
            3,
            30,
        )],
        (VillagerProfession::Weaponsmith, VillagerLevel::Novice) => vec![
            offer(("zc:coal", 15), None, ("zc:emerald", 1), 16, 2),
            offer(("zc:emerald", 3), None, ("zc:iron_axe", 1), 12, 1),
        ],
        (VillagerProfession::Weaponsmith, _) => vec![offer(
            ("zc:emerald", 12),
            None,
            ("zc:diamond_sword", 1),
            3,
            30,
        )],
        (VillagerProfession::Cartographer, VillagerLevel::Novice) => vec![
            offer(("zc:paper", 24), None, ("zc:emerald", 1), 16, 2),
            offer(("zc:emerald", 7), None, ("zc:map", 1), 12, 1),
        ],
        (VillagerProfession::Cartographer, _) => {
            vec![offer(("zc:emerald", 7), None, ("zc:item_frame", 1), 12, 15)]
        }
        (VillagerProfession::Butcher, _) => vec![
            offer(("zc:porkchop", 7), None, ("zc:emerald", 1), 16, 2),
            offer(("zc:emerald", 1), None, ("zc:cooked_porkchop", 5), 16, 1),
        ],
        (VillagerProfession::Fisherman, _) => vec![
            offer(("zc:string", 20), None, ("zc:emerald", 1), 16, 2),
            offer(("zc:emerald", 1), None, ("zc:cooked_cod", 6), 16, 1),
        ],
        (VillagerProfession::Leatherworker, _) => vec![
            offer(("zc:leather", 6), None, ("zc:emerald", 1), 16, 2),
            offer(("zc:emerald", 6), None, ("zc:saddle", 1), 12, 15),
        ],
        (VillagerProfession::Mason, _) => vec![
            offer(("zc:clay_ball", 10), None, ("zc:emerald", 1), 16, 2),
            offer(("zc:emerald", 1), None, ("zc:brick", 10), 16, 1),
        ],
        (VillagerProfession::Shepherd, _) => vec![
            offer(("zc:white_wool", 18), None, ("zc:emerald", 1), 16, 2),
            offer(("zc:emerald", 2), None, ("zc:shears", 1), 12, 1),
        ],
        (VillagerProfession::WanderingTrader, _) => vec![
            offer(("zc:emerald", 5), None, ("zc:nautilus_shell", 1), 5, 0),
            offer(("zc:emerald", 4), None, ("zc:slime_ball", 1), 5, 0),
            offer(("zc:emerald", 3), None, ("zc:blue_ice", 1), 6, 0),
            offer(("zc:emerald", 5), None, ("zc:oak_sapling", 1), 8, 0),
        ],
    }
}

impl VillagerMerchant {
    /// Spawns a Novice merchant with deterministic initial offers.
    #[must_use]
    pub fn new(profession: VillagerProfession, seed: u64) -> Self {
        Self {
            profession,
            level: VillagerLevel::Novice,
            xp: 0,
            offers: offers_for_tier(profession, VillagerLevel::Novice),
            seed,
        }
    }

    /// Executes trade `offer_index` atomically against `inv`.
    ///
    /// # Errors
    /// Returns [`TradeError`] if the offer index is invalid, exhausted, or the player lacks items.
    pub fn execute_trade(
        &mut self,
        offer_index: usize,
        inv: &mut Inventory,
    ) -> Result<TradeResult, TradeError> {
        let trade = *self
            .offers
            .get(offer_index)
            .ok_or(TradeError::InvalidOffer)?;
        if trade.is_exhausted() {
            return Err(TradeError::OfferExhausted);
        }
        let id_a = item_by_key(trade.cost_a.0).ok_or(TradeError::UnknownItem)?;
        if inv.count_of(id_a) < u32::from(trade.cost_a.1) {
            return Err(TradeError::InsufficientPayment);
        }
        let id_b = if let Some((key_b, count_b)) = trade.cost_b {
            let id = item_by_key(key_b).ok_or(TradeError::UnknownItem)?;
            let needed = if id == id_a {
                u32::from(trade.cost_a.1) + u32::from(count_b)
            } else {
                u32::from(count_b)
            };
            if inv.count_of(id) < needed {
                return Err(TradeError::InsufficientPayment);
            }
            Some((id, count_b))
        } else {
            None
        };
        let result_id = item_by_key(trade.result.0).ok_or(TradeError::UnknownItem)?;

        // Commit deductions atomically after validation.
        let ok_a = inv.remove_items(id_a, trade.cost_a.1);
        debug_assert!(ok_a);
        if let Some((id, count_b)) = id_b {
            let ok_b = inv.remove_items(id, count_b);
            debug_assert!(ok_b);
        }
        let leftover = inv.add(ItemStack::new(result_id, trade.result.1));

        self.offers[offer_index].uses += 1;
        let mut leveled_up = false;
        if self.profession != VillagerProfession::WanderingTrader {
            self.xp = self.xp.saturating_add(trade.villager_xp);
            let next_level = VillagerLevel::from_xp(self.xp);
            if next_level > self.level {
                self.level = next_level;
                self.offers
                    .extend(offers_for_tier(self.profession, next_level));
                leveled_up = true;
            }
        }

        Ok(TradeResult {
            result_key: trade.result.0,
            result_count: trade.result.1,
            leftover,
            player_xp: trade.player_xp,
            leveled_up,
        })
    }

    /// Restocks all offers (villager workstation visit; no-op for wandering trader).
    pub fn restock(&mut self) {
        if self.profession == VillagerProfession::WanderingTrader {
            return;
        }
        for offer in &mut self.offers {
            offer.uses = 0;
        }
    }
}
