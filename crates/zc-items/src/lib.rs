//! Item definitions, stacks, inventory, mining times, and block loot
//! for `ZaCraftntion`.
//!
//! One engine owns items (owner rule: additions get their own engine).
//! `zc-items` depends only on `zc-registry`: block rows carry drop keys
//! and tool requirements, this crate resolves them into items. Sim,
//! behavior, and the viewer compose it; behavior stays item-agnostic.
//!
//! Minecraft numbers: tool speeds wood 2 / stone 4 / copper 5 / iron 6
//! / diamond 8 / netherite 9 / gold 12; gold harvests at wood tier.
//! Mining ticks = ceil(hardness * 30 / speed) when the drop is
//! harvestable, ceil(hardness * 100 / speed) when it is not (hand on
//! stone: 150 ticks, no drop; wooden pickaxe: 23 ticks, cobblestone).

#![forbid(unsafe_code)]

use zc_registry::{builtin, BlockDef, BlockStateId, ToolTag, ToolTier};

/// Compact item identifier (index into [`ITEMS`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ItemId(pub u16);

/// What an item is.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum ItemKind {
    /// Places this block state.
    Block(BlockStateId),
    /// Mining tool.
    Tool {
        /// Tool category (matches block `tool` tag for speed).
        tag: ToolTag,
        /// Harvest tier.
        tier: ToolTier,
        /// Mining speed multiplier when the tag matches.
        speed: f32,
        /// Durability (uses before breaking).
        durability: u16,
    },
    /// Crafting material / food / misc (no placement, no mining bonus).
    Material,
}

/// Static item definition.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ItemDef {
    /// Namespaced key, e.g. `"zc:stone"`, `"zc:wooden_pickaxe"`.
    pub key: &'static str,
    /// Maximum stack size (64 blocks/materials, 1 tools).
    pub max_stack: u8,
    /// Item behaviour class.
    pub kind: ItemKind,
    /// Furnace fuel burn ticks (0 = not fuel). Planks/log 300, slab 150.
    pub fuel_ticks: u16,
}

const fn block_item(key: &'static str, state: BlockStateId) -> ItemDef {
    ItemDef {
        key,
        max_stack: 64,
        kind: ItemKind::Block(state),
        fuel_ticks: 0,
    }
}
const fn fuel_block(key: &'static str, state: BlockStateId, fuel_ticks: u16) -> ItemDef {
    ItemDef {
        key,
        max_stack: 64,
        kind: ItemKind::Block(state),
        fuel_ticks,
    }
}
const fn material(key: &'static str) -> ItemDef {
    ItemDef {
        key,
        max_stack: 64,
        kind: ItemKind::Material,
        fuel_ticks: 0,
    }
}
const fn tool(
    key: &'static str,
    tag: ToolTag,
    tier: ToolTier,
    speed: f32,
    durability: u16,
) -> ItemDef {
    ItemDef {
        key,
        max_stack: 1,
        kind: ItemKind::Tool {
            tag,
            tier,
            speed,
            durability,
        },
        fuel_ticks: 0,
    }
}

/// All builtin items. Append-only: ids are indices, never renumber.
pub static ITEMS: &[ItemDef] = &[
    block_item("zc:stone", builtin::STONE),
    block_item("zc:dirt", builtin::DIRT),
    block_item("zc:grass_block", builtin::GRASS_BLOCK),
    block_item("zc:sand", builtin::SAND),
    block_item("zc:gravel", builtin::GRAVEL),
    block_item("zc:cobblestone", builtin::COBBLESTONE),
    fuel_block("zc:oak_log", builtin::OAK_LOG, 300),
    block_item("zc:oak_leaves", builtin::OAK_LEAVES),
    fuel_block("zc:oak_planks", builtin::OAK_PLANKS, 300),
    block_item("zc:glass", builtin::GLASS),
    block_item("zc:coal_ore", builtin::COAL_ORE),
    block_item("zc:iron_ore", builtin::IRON_ORE),
    block_item("zc:gold_ore", builtin::GOLD_ORE),
    block_item("zc:diamond_ore", builtin::DIAMOND_ORE),
    block_item("zc:torch", builtin::TORCH),
    block_item("zc:lantern", builtin::LANTERN),
    block_item("zc:glowstone", builtin::GLOWSTONE),
    fuel_block("zc:oak_slab", builtin::OAK_SLAB_BOTTOM, 150),
    block_item("zc:redstone_lamp", builtin::REDSTONE_LAMP),
    block_item("zc:obsidian", builtin::OBSIDIAN),
    block_item("zc:redstone", builtin::REDSTONE_WIRE_0),
    block_item("zc:redstone_torch", builtin::REDSTONE_TORCH),
    block_item("zc:lever", builtin::LEVER_OFF),
    block_item("zc:tnt", builtin::TNT),
    block_item("zc:piston", builtin::PISTON_BASE_FIRST),
    block_item("zc:sticky_piston", BlockStateId::new(70)),
    material("zc:coal"),
    material("zc:raw_iron"),
    material("zc:raw_gold"),
    material("zc:diamond"),
    material("zc:glowstone_dust"),
    material("zc:flint"),
    material("zc:stick"),
    material("zc:oak_sapling"),
    material("zc:apple"),
    // Tools: wood 2/59, stone 4/131, iron 6/250, diamond 8/1561,
    // gold 12/32 harvesting at wood tier.
    tool(
        "zc:wooden_pickaxe",
        ToolTag::Pickaxe,
        ToolTier::Wood,
        2.0,
        59,
    ),
    tool("zc:wooden_axe", ToolTag::Axe, ToolTier::Wood, 2.0, 59),
    tool("zc:wooden_shovel", ToolTag::Shovel, ToolTier::Wood, 2.0, 59),
    tool("zc:wooden_hoe", ToolTag::Hoe, ToolTier::Wood, 2.0, 59),
    tool(
        "zc:stone_pickaxe",
        ToolTag::Pickaxe,
        ToolTier::Stone,
        4.0,
        131,
    ),
    tool("zc:stone_axe", ToolTag::Axe, ToolTier::Stone, 4.0, 131),
    tool(
        "zc:stone_shovel",
        ToolTag::Shovel,
        ToolTier::Stone,
        4.0,
        131,
    ),
    tool("zc:stone_hoe", ToolTag::Hoe, ToolTier::Stone, 4.0, 131),
    tool(
        "zc:iron_pickaxe",
        ToolTag::Pickaxe,
        ToolTier::Iron,
        6.0,
        250,
    ),
    tool("zc:iron_axe", ToolTag::Axe, ToolTier::Iron, 6.0, 250),
    tool("zc:iron_shovel", ToolTag::Shovel, ToolTier::Iron, 6.0, 250),
    tool("zc:iron_hoe", ToolTag::Hoe, ToolTier::Iron, 6.0, 250),
    tool(
        "zc:diamond_pickaxe",
        ToolTag::Pickaxe,
        ToolTier::Diamond,
        8.0,
        1561,
    ),
    tool("zc:diamond_axe", ToolTag::Axe, ToolTier::Diamond, 8.0, 1561),
    tool(
        "zc:diamond_shovel",
        ToolTag::Shovel,
        ToolTier::Diamond,
        8.0,
        1561,
    ),
    tool("zc:diamond_hoe", ToolTag::Hoe, ToolTier::Diamond, 8.0, 1561),
    tool(
        "zc:golden_pickaxe",
        ToolTag::Pickaxe,
        ToolTier::Wood,
        12.0,
        32,
    ),
    tool("zc:golden_axe", ToolTag::Axe, ToolTier::Wood, 12.0, 32),
    tool(
        "zc:golden_shovel",
        ToolTag::Shovel,
        ToolTier::Wood,
        12.0,
        32,
    ),
    tool("zc:golden_hoe", ToolTag::Hoe, ToolTier::Wood, 12.0, 32),
];

/// Item definition by id.
#[must_use]
pub fn item_def(id: ItemId) -> Option<&'static ItemDef> {
    ITEMS.get(usize::from(id.0))
}

/// Item id by key.
#[must_use]
pub fn item_by_key(key: &str) -> Option<ItemId> {
    ITEMS
        .iter()
        .position(|d| d.key == key)
        .map(|i| ItemId(i as u16))
}

/// A stack of items in one inventory slot / item-drop entity.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ItemStack {
    /// Item kind.
    pub item: ItemId,
    /// Count (1..=`max_stack`).
    pub count: u8,
    /// Tool damage taken (0 for non-tools).
    pub damage: u16,
}

impl ItemStack {
    /// New stack.
    #[must_use]
    pub const fn new(item: ItemId, count: u8) -> Self {
        Self {
            item,
            count,
            damage: 0,
        }
    }
}

/// Player inventory: 9 hotbar + 27 main slots (Minecraft layout).
#[derive(Clone, Debug, PartialEq)]
pub struct Inventory {
    /// Slots 0..9 hotbar, 9..36 main.
    pub slots: [Option<ItemStack>; 36],
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new()
    }
}

impl Inventory {
    /// Empty inventory.
    #[must_use]
    pub const fn new() -> Self {
        Self { slots: [None; 36] }
    }

    /// Adds a stack, merging into existing stacks first (hotbar order
    /// for pickup feel), returns the leftover that did not fit.
    pub fn add(&mut self, mut stack: ItemStack) -> Option<ItemStack> {
        let max = item_def(stack.item).map_or(64, |d| d.max_stack);
        if max > 1 {
            for slot in self.slots.iter_mut().flatten() {
                if slot.item == stack.item && slot.count < max {
                    let take = (max - slot.count).min(stack.count);
                    slot.count += take;
                    stack.count -= take;
                    if stack.count == 0 {
                        return None;
                    }
                }
            }
        }
        for slot in &mut self.slots {
            if slot.is_none() {
                *slot = Some(stack);
                return None;
            }
        }
        Some(stack)
    }

    /// Total count of an item across all slots.
    #[must_use]
    pub fn count_of(&self, item: ItemId) -> u32 {
        self.slots
            .iter()
            .flatten()
            .filter(|s| s.item == item)
            .map(|s| u32::from(s.count))
            .sum()
    }

    /// Consumes one from a slot (placement); clears empty slots.
    /// Returns false when the slot was already empty.
    pub fn consume_one(&mut self, slot: usize) -> bool {
        let Some(stack) = self.slots.get_mut(slot).and_then(Option::as_mut) else {
            return false;
        };
        stack.count = stack.count.saturating_sub(1);
        if stack.count == 0 {
            self.slots[slot] = None;
        }
        true
    }

    /// Damages a tool in a slot by 1; breaks (clears) at durability.
    /// Returns true when the tool broke.
    pub fn damage_tool(&mut self, slot: usize) -> bool {
        let Some(stack) = self.slots.get_mut(slot).and_then(Option::as_mut) else {
            return false;
        };
        let Some(ItemKind::Tool { durability, .. }) = item_def(stack.item).map(|d| d.kind) else {
            return false;
        };
        stack.damage += 1;
        if stack.damage >= durability {
            self.slots[slot] = None;
            return true;
        }
        false
    }
}

/// True when `held` harvests `def`'s drop: correct tool tag at or
/// above the required tier, or the block needs no correct tool.
#[must_use]
pub fn can_harvest(def: &BlockDef, held: Option<&ItemDef>) -> bool {
    if !def.props.requires_correct_tool {
        return true;
    }
    match held.map(|d| d.kind) {
        Some(ItemKind::Tool { tag, tier, .. }) => tag == def.tool && tier >= def.props.tool_tier,
        _ => false,
    }
}

/// Mining time in 20 TPS ticks, or `None` when unbreakable.
/// Instant-break blocks (hardness 0) take 1 tick of holding.
#[must_use]
pub fn break_ticks(def: &BlockDef, held: Option<&ItemDef>) -> Option<u32> {
    if def.hardness < 0.0 {
        return None;
    }
    if def.hardness == 0.0 {
        return Some(1);
    }
    let speed = match held.map(|d| d.kind) {
        Some(ItemKind::Tool { tag, speed, .. }) if tag == def.tool => speed,
        _ => 1.0,
    };
    let factor = if can_harvest(def, held) { 30.0 } else { 100.0 };
    Some((def.hardness * factor / speed).ceil() as u32)
}

/// Resolves mining loot for a broken block. `next_bounded` is the
/// caller's seeded RNG (deterministic replays). Probabilistic tables:
/// gravel 10% flint else itself (exactly one item), oak leaves
/// independent sapling 5% / sticks 2% (1-2) / apple 0.5%.
/// Fortune/Silk Touch layer on later via enchantment context.
pub fn resolve_loot(
    def: &BlockDef,
    held: Option<&ItemDef>,
    next_bounded: &mut dyn FnMut(u64) -> u64,
) -> Vec<(ItemId, u8)> {
    if !can_harvest(def, held) {
        return Vec::new();
    }
    match def.key {
        "zc:gravel" => {
            let key = if next_bounded(10) == 0 {
                "zc:flint"
            } else {
                "zc:gravel"
            };
            item_by_key(key).map_or_else(Vec::new, |id| vec![(id, 1)])
        }
        "zc:oak_leaves" => {
            let mut out = Vec::new();
            if next_bounded(20) == 0 {
                if let Some(id) = item_by_key("zc:oak_sapling") {
                    out.push((id, 1));
                }
            }
            if next_bounded(50) == 0 {
                if let Some(id) = item_by_key("zc:stick") {
                    out.push((id, 1 + (next_bounded(2) as u8)));
                }
            }
            if next_bounded(200) == 0 {
                if let Some(id) = item_by_key("zc:apple") {
                    out.push((id, 1));
                }
            }
            out
        }
        _ => match def.props.drop.and_then(item_by_key) {
            Some(id) => vec![(id, 1)],
            None => Vec::new(),
        },
    }
}
