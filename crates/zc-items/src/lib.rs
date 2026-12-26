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

pub mod enchanting;
pub mod item_logic;
pub mod item_logic_b;
pub mod trading;
pub use enchanting::*;
pub use item_logic::*;
pub use item_logic_b::*;
pub use trading::*;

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
    /// Melee weapon (swords, trident, mace).
    Weapon {
        /// Base attack damage in half-hearts.
        damage: f32,
        /// Durability (uses before breaking).
        durability: u16,
        /// Attack speed (attacks per second).
        attack_speed: f32,
    },
    /// Wearable armor piece.
    Armor {
        /// Equipment slot.
        slot: ArmorSlot,
        /// Armor defense points.
        defense: u8,
        /// Armor toughness.
        toughness: f32,
        /// Knockback resistance (`0.0..=0.1` per piece).
        knockback_resistance: f32,
        /// Durability.
        durability: u16,
    },
    /// Edible food item.
    Food {
        /// Food points restored (`0..=20`).
        nutrition: u8,
        /// Saturation restored.
        saturation: f32,
        /// Whether edible even at full hunger (golden apples, chorus fruit, honey).
        always_edible: bool,
        /// Ticks to consume (standard 32, fast 16).
        eat_ticks: u16,
    },
    /// Empty or filled bucket.
    Bucket {
        /// Payload carried by the bucket.
        contents: BucketContents,
    },
    /// Ranged weapon or castable rod.
    Ranged {
        /// Bow, crossbow, or fishing rod.
        kind: RangedKind,
        /// Durability.
        durability: u16,
    },
    /// Special wearable/utility equipment with durability (shield, elytra, flint & steel, brush, spyglass).
    Equipment {
        /// Equipment sub-kind.
        kind: EquipmentKind,
        /// Durability.
        durability: u16,
    },
    /// Potion, splash/lingering potion, tipped arrow, ominous bottle, or XP bottle.
    Potion {
        /// Delivery form.
        form: PotionForm,
    },
    /// Mob spawn egg.
    SpawnEgg {
        /// Target mob key (e.g. `"zc:zombie"`).
        mob_key: &'static str,
    },
    /// Crafting material / misc (no placement, no mining bonus).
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
const fn fuel_material(key: &'static str, fuel_ticks: u16) -> ItemDef {
    ItemDef {
        key,
        max_stack: 64,
        kind: ItemKind::Material,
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
const fn material_stack(key: &'static str, max_stack: u8) -> ItemDef {
    ItemDef {
        key,
        max_stack,
        kind: ItemKind::Material,
        fuel_ticks: 0,
    }
}
const fn weapon(key: &'static str, damage: f32, durability: u16, attack_speed: f32) -> ItemDef {
    ItemDef {
        key,
        max_stack: 1,
        kind: ItemKind::Weapon {
            damage,
            durability,
            attack_speed,
        },
        fuel_ticks: 0,
    }
}
const fn armor(
    key: &'static str,
    slot: ArmorSlot,
    defense: u8,
    toughness: f32,
    knockback_resistance: f32,
    durability: u16,
) -> ItemDef {
    ItemDef {
        key,
        max_stack: 1,
        kind: ItemKind::Armor {
            slot,
            defense,
            toughness,
            knockback_resistance,
            durability,
        },
        fuel_ticks: 0,
    }
}
const fn food(
    key: &'static str,
    max_stack: u8,
    nutrition: u8,
    saturation: f32,
    always_edible: bool,
    eat_ticks: u16,
) -> ItemDef {
    ItemDef {
        key,
        max_stack,
        kind: ItemKind::Food {
            nutrition,
            saturation,
            always_edible,
            eat_ticks,
        },
        fuel_ticks: 0,
    }
}
const fn bucket_item(
    key: &'static str,
    max_stack: u8,
    contents: BucketContents,
    fuel_ticks: u16,
) -> ItemDef {
    ItemDef {
        key,
        max_stack,
        kind: ItemKind::Bucket { contents },
        fuel_ticks,
    }
}
const fn ranged(key: &'static str, kind: RangedKind, durability: u16) -> ItemDef {
    ItemDef {
        key,
        max_stack: 1,
        kind: ItemKind::Ranged { kind, durability },
        fuel_ticks: 0,
    }
}
const fn equipment(key: &'static str, kind: EquipmentKind, durability: u16) -> ItemDef {
    ItemDef {
        key,
        max_stack: 1,
        kind: ItemKind::Equipment { kind, durability },
        fuel_ticks: 0,
    }
}
const fn potion_item(key: &'static str, max_stack: u8, form: PotionForm) -> ItemDef {
    ItemDef {
        key,
        max_stack,
        kind: ItemKind::Potion { form },
        fuel_ticks: 0,
    }
}
const fn spawn_egg(key: &'static str, mob_key: &'static str) -> ItemDef {
    ItemDef {
        key,
        max_stack: 64,
        kind: ItemKind::SpawnEgg { mob_key },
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
    fuel_block("zc:stripped_oak_log", builtin::STRIPPED_OAK_LOG, 300),
    fuel_block("zc:oak_wood", builtin::OAK_WOOD, 300),
    fuel_block("zc:stripped_oak_wood", builtin::STRIPPED_OAK_WOOD, 300),
    block_item("zc:crafting_table", builtin::CRAFTING_TABLE),
    fuel_block("zc:dark_oak_planks", builtin::DARK_OAK_PLANKS, 300),
    fuel_block("zc:cherry_planks", builtin::CHERRY_PLANKS, 300),
    fuel_block("zc:acacia_planks", builtin::ACACIA_PLANKS, 300),
    fuel_block("zc:jungle_planks", builtin::JUNGLE_PLANKS, 300),
    fuel_block("zc:birch_planks", builtin::BIRCH_PLANKS, 300),
    fuel_block("zc:spruce_planks", builtin::SPRUCE_PLANKS, 300),
    block_item("zc:podzol", builtin::PODZOL),
    block_item("zc:coarse_dirt", builtin::COARSE_DIRT),
    block_item("zc:polished_andesite", builtin::POLISHED_ANDESITE),
    block_item("zc:andesite", builtin::ANDESITE),
    block_item("zc:polished_diorite", builtin::POLISHED_DIORITE),
    block_item("zc:diorite", builtin::DIORITE),
    block_item("zc:polished_granite", builtin::POLISHED_GRANITE),
    block_item("zc:granite", builtin::GRANITE),
    block_item("zc:glass", builtin::GLASS),
    block_item("zc:coal_ore", builtin::COAL_ORE),
    block_item("zc:iron_ore", builtin::IRON_ORE),
    block_item("zc:gold_ore", builtin::GOLD_ORE),
    block_item("zc:diamond_ore", builtin::DIAMOND_ORE),
    block_item("zc:torch", builtin::TORCH),
    block_item("zc:lantern", builtin::LANTERN),
    block_item("zc:glowstone", builtin::GLOWSTONE),
    fuel_block("zc:oak_slab", builtin::OAK_SLAB_BOTTOM, 150),
    fuel_block("zc:pale_oak_planks", builtin::PALE_OAK_PLANKS, 300),
    fuel_block("zc:mangrove_planks", builtin::MANGROVE_PLANKS, 300),
    fuel_block("zc:bamboo_planks", builtin::BAMBOO_PLANKS, 300),
    block_item("zc:redstone_lamp", builtin::REDSTONE_LAMP),
    block_item("zc:obsidian", builtin::OBSIDIAN),
    block_item("zc:redstone", builtin::REDSTONE_WIRE_0),
    block_item("zc:redstone_torch", builtin::REDSTONE_TORCH),
    block_item("zc:lever", builtin::LEVER_OFF),
    block_item("zc:tnt", builtin::TNT),
    block_item("zc:piston", builtin::PISTON_BASE_FIRST),
    fuel_block("zc:cherry_sapling", builtin::CHERRY_SAPLING, 100),
    fuel_block("zc:dark_oak_sapling", builtin::DARK_OAK_SAPLING, 100),
    fuel_block("zc:pale_oak_sapling", builtin::PALE_OAK_SAPLING, 100),
    fuel_block("zc:mangrove_propagule", builtin::MANGROVE_PROPAGULE, 100),
    fuel_block("zc:spruce_sapling", builtin::SPRUCE_SAPLING, 100),
    fuel_block("zc:birch_sapling", builtin::BIRCH_SAPLING, 100),
    fuel_block("zc:jungle_sapling", builtin::JUNGLE_SAPLING, 100),
    fuel_block("zc:acacia_sapling", builtin::ACACIA_SAPLING, 100),
    fuel_block("zc:bamboo_mosaic", builtin::BAMBOO_MOSAIC, 300),
    fuel_block("zc:pale_oak_wood", builtin::PALE_OAK_WOOD, 300),
    fuel_block("zc:pale_oak_log", builtin::PALE_OAK_LOG, 300),
    fuel_block(
        "zc:stripped_pale_oak_log",
        builtin::STRIPPED_PALE_OAK_LOG,
        300,
    ),
    fuel_block(
        "zc:stripped_pale_oak_wood",
        builtin::STRIPPED_PALE_OAK_WOOD,
        300,
    ),
    fuel_block("zc:spruce_log", builtin::SPRUCE_LOG, 300),
    fuel_block("zc:stripped_spruce_log", builtin::STRIPPED_SPRUCE_LOG, 300),
    fuel_block("zc:spruce_wood", builtin::SPRUCE_WOOD, 300),
    fuel_block(
        "zc:stripped_spruce_wood",
        builtin::STRIPPED_SPRUCE_WOOD,
        300,
    ),
    block_item("zc:bedrock", builtin::BEDROCK),
    block_item("zc:red_sand", builtin::RED_SAND),
    block_item("zc:deepslate_gold_ore", builtin::DEEPSLATE_GOLD_ORE),
    block_item("zc:deepslate_iron_ore", builtin::DEEPSLATE_IRON_ORE),
    block_item("zc:deepslate_coal_ore", builtin::DEEPSLATE_COAL_ORE),
    block_item("zc:nether_gold_ore", builtin::NETHER_GOLD_ORE),
    block_item("zc:sticky_piston", BlockStateId::new(70)),
    fuel_material("zc:coal", 1600),
    material("zc:raw_iron"),
    material("zc:raw_gold"),
    material("zc:gold_nugget"),
    material("zc:diamond"),
    material("zc:quartz"),
    material("zc:glowstone_dust"),
    material("zc:flint"),
    material("zc:stick"),
    fuel_block("zc:oak_sapling", builtin::OAK_SAPLING, 100),
    food("zc:apple", 64, 4, 2.4, false, 32),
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
    // Wave-12 species items appended (append-only ids; the
    // species-adder anchored insert silently no-opped).
    fuel_block("zc:birch_log", builtin::BIRCH_LOG, 300),
    fuel_block("zc:stripped_birch_log", builtin::STRIPPED_BIRCH_LOG, 300),
    fuel_block("zc:birch_wood", builtin::BIRCH_WOOD, 300),
    fuel_block("zc:stripped_birch_wood", builtin::STRIPPED_BIRCH_WOOD, 300),
    fuel_block("zc:jungle_log", builtin::JUNGLE_LOG, 300),
    fuel_block("zc:stripped_jungle_log", builtin::STRIPPED_JUNGLE_LOG, 300),
    fuel_block("zc:jungle_wood", builtin::JUNGLE_WOOD, 300),
    fuel_block(
        "zc:stripped_jungle_wood",
        builtin::STRIPPED_JUNGLE_WOOD,
        300,
    ),
    fuel_block("zc:acacia_log", builtin::ACACIA_LOG, 300),
    fuel_block("zc:stripped_acacia_log", builtin::STRIPPED_ACACIA_LOG, 300),
    fuel_block("zc:acacia_wood", builtin::ACACIA_WOOD, 300),
    fuel_block(
        "zc:stripped_acacia_wood",
        builtin::STRIPPED_ACACIA_WOOD,
        300,
    ),
    fuel_block("zc:cherry_log", builtin::CHERRY_LOG, 300),
    fuel_block("zc:stripped_cherry_log", builtin::STRIPPED_CHERRY_LOG, 300),
    fuel_block("zc:cherry_wood", builtin::CHERRY_WOOD, 300),
    fuel_block(
        "zc:stripped_cherry_wood",
        builtin::STRIPPED_CHERRY_WOOD,
        300,
    ),
    fuel_block("zc:dark_oak_log", builtin::DARK_OAK_LOG, 300),
    fuel_block(
        "zc:stripped_dark_oak_log",
        builtin::STRIPPED_DARK_OAK_LOG,
        300,
    ),
    fuel_block("zc:dark_oak_wood", builtin::DARK_OAK_WOOD, 300),
    fuel_block(
        "zc:stripped_dark_oak_wood",
        builtin::STRIPPED_DARK_OAK_WOOD,
        300,
    ),
    fuel_block("zc:mangrove_log", builtin::MANGROVE_LOG, 300),
    fuel_block(
        "zc:stripped_mangrove_log",
        builtin::STRIPPED_MANGROVE_LOG,
        300,
    ),
    fuel_block("zc:mangrove_wood", builtin::MANGROVE_WOOD, 300),
    fuel_block(
        "zc:stripped_mangrove_wood",
        builtin::STRIPPED_MANGROVE_WOOD,
        300,
    ),
    fuel_block("zc:bamboo_block", builtin::BAMBOO_BLOCK, 300),
    fuel_block(
        "zc:stripped_bamboo_block",
        builtin::STRIPPED_BAMBOO_BLOCK,
        300,
    ),
    material("zc:bamboo"),
    fuel_block("zc:mangrove_roots", builtin::MANGROVE_ROOTS, 300),
    block_item("zc:muddy_mangrove_roots", builtin::MUDDY_MANGROVE_ROOTS),
    block_item("zc:mud", builtin::MUD),
    block_item("zc:spruce_leaves", builtin::SPRUCE_LEAVES),
    block_item("zc:birch_leaves", builtin::BIRCH_LEAVES),
    block_item("zc:jungle_leaves", builtin::JUNGLE_LEAVES),
    block_item("zc:acacia_leaves", builtin::ACACIA_LEAVES),
    block_item("zc:cherry_leaves", builtin::CHERRY_LEAVES),
    block_item("zc:dark_oak_leaves", builtin::DARK_OAK_LEAVES),
    block_item("zc:pale_oak_leaves", builtin::PALE_OAK_LEAVES),
    block_item("zc:mangrove_leaves", builtin::MANGROVE_LEAVES),
    block_item("zc:azalea_leaves", builtin::AZALEA_LEAVES),
    block_item(
        "zc:flowering_azalea_leaves",
        builtin::FLOWERING_AZALEA_LEAVES,
    ),
    material("zc:azalea"),
    material("zc:flowering_azalea"),
    block_item("zc:sponge", builtin::SPONGE),
    block_item("zc:wet_sponge", builtin::WET_SPONGE),
    material("zc:lapis_lazuli"),
    block_item("zc:lapis_block", builtin::LAPIS_BLOCK),
    block_item("zc:sandstone", builtin::SANDSTONE),
    block_item("zc:chiseled_sandstone", builtin::CHISELED_SANDSTONE),
    block_item("zc:cut_sandstone", builtin::CUT_SANDSTONE),
    block_item("zc:smooth_sandstone", builtin::SMOOTH_SANDSTONE),
    fuel_block("zc:note_block", builtin::NOTE_BLOCK, 300),
    block_item("zc:lapis_ore", builtin::LAPIS_ORE),
    block_item("zc:deepslate_lapis_ore", builtin::DEEPSLATE_LAPIS_ORE),
    fuel_block("zc:white_wool", builtin::WHITE_WOOL, 100),
    fuel_block("zc:orange_wool", builtin::ORANGE_WOOL, 100),
    fuel_block("zc:magenta_wool", builtin::MAGENTA_WOOL, 100),
    fuel_block("zc:light_blue_wool", builtin::LIGHT_BLUE_WOOL, 100),
    fuel_block("zc:yellow_wool", builtin::YELLOW_WOOL, 100),
    fuel_block("zc:lime_wool", builtin::LIME_WOOL, 100),
    fuel_block("zc:pink_wool", builtin::PINK_WOOL, 100),
    fuel_block("zc:gray_wool", builtin::GRAY_WOOL, 100),
    fuel_block("zc:light_gray_wool", builtin::LIGHT_GRAY_WOOL, 100),
    fuel_block("zc:cyan_wool", builtin::CYAN_WOOL, 100),
    fuel_block("zc:purple_wool", builtin::PURPLE_WOOL, 100),
    fuel_block("zc:blue_wool", builtin::BLUE_WOOL, 100),
    fuel_block("zc:brown_wool", builtin::BROWN_WOOL, 100),
    fuel_block("zc:green_wool", builtin::GREEN_WOOL, 100),
    fuel_block("zc:red_wool", builtin::RED_WOOL, 100),
    fuel_block("zc:black_wool", builtin::BLACK_WOOL, 100),
    block_item("zc:cobweb", builtin::COBWEB),
    block_item("zc:short_grass", builtin::SHORT_GRASS),
    block_item("zc:fern", builtin::FERN),
    fuel_block("zc:dead_bush", builtin::DEAD_BUSH, 100),
    block_item("zc:bush", builtin::BUSH),
    block_item("zc:short_dry_grass", builtin::SHORT_DRY_GRASS),
    material("zc:string"),
    block_item("zc:wheat_seeds", builtin::WHEAT),
    block_item("zc:dandelion", builtin::DANDELION),
    block_item("zc:golden_dandelion", builtin::GOLDEN_DANDELION),
    block_item("zc:torchflower", builtin::TORCHFLOWER),
    block_item("zc:poppy", builtin::POPPY),
    block_item("zc:blue_orchid", builtin::BLUE_ORCHID),
    block_item("zc:allium", builtin::ALLIUM),
    block_item("zc:azure_bluet", builtin::AZURE_BLUET),
    block_item("zc:red_tulip", builtin::RED_TULIP),
    block_item("zc:orange_tulip", builtin::ORANGE_TULIP),
    block_item("zc:white_tulip", builtin::WHITE_TULIP),
    block_item("zc:pink_tulip", builtin::PINK_TULIP),
    block_item("zc:oxeye_daisy", builtin::OXEYE_DAISY),
    block_item("zc:cornflower", builtin::CORNFLOWER),
    block_item("zc:wither_rose", builtin::WITHER_ROSE),
    block_item("zc:lily_of_the_valley", builtin::LILY_OF_THE_VALLEY),
    block_item("zc:brown_mushroom", builtin::BROWN_MUSHROOM),
    block_item("zc:red_mushroom", builtin::RED_MUSHROOM),
    block_item("zc:gold_block", builtin::GOLD_BLOCK),
    block_item("zc:iron_block", builtin::IRON_BLOCK),
    block_item("zc:bricks", builtin::BRICKS),
    fuel_block("zc:bookshelf", builtin::BOOKSHELF, 300),
    block_item("zc:mossy_cobblestone", builtin::MOSSY_COBBLESTONE),
    block_item("zc:diamond_block", builtin::DIAMOND_BLOCK),
    block_item("zc:deepslate_diamond_ore", builtin::DEEPSLATE_DIAMOND_ORE),
    material("zc:gold_ingot"),
    material("zc:iron_ingot"),
    material("zc:book"),
    material("zc:brick"),
    material("zc:paper"),
    material("zc:leather"),
    material("zc:yellow_dye"),
    material("zc:red_dye"),
    material("zc:wheat"),
    food("zc:bread", 64, 5, 6.0, false, 32),
    block_item("zc:stone_bricks", builtin::STONE_BRICKS),
    block_item("zc:mossy_stone_bricks", builtin::MOSSY_STONE_BRICKS),
    block_item("zc:cracked_stone_bricks", builtin::CRACKED_STONE_BRICKS),
    block_item("zc:chiseled_stone_bricks", builtin::CHISELED_STONE_BRICKS),
    block_item("zc:clay", builtin::CLAY),
    block_item("zc:terracotta", builtin::TERRACOTTA),
    material("zc:clay_ball"),
    block_item("zc:netherrack", builtin::NETHERRACK),
    block_item("zc:soul_sand", builtin::SOUL_SAND),
    block_item("zc:pumpkin", builtin::PUMPKIN),
    block_item("zc:carved_pumpkin", builtin::CARVED_PUMPKIN),
    block_item("zc:melon", builtin::MELON),
    block_item("zc:mycelium", builtin::MYCELIUM),
    block_item("zc:nether_bricks", builtin::NETHER_BRICKS),
    food("zc:melon_slice", 64, 2, 1.2, false, 32),
    block_item("zc:end_stone", builtin::END_STONE),
    block_item("zc:end_stone_bricks", builtin::END_STONE_BRICKS),
    block_item("zc:prismarine", builtin::PRISMARINE),
    block_item("zc:prismarine_bricks", builtin::PRISMARINE_BRICKS),
    block_item("zc:dark_prismarine", builtin::DARK_PRISMARINE),
    block_item("zc:hay_block", builtin::HAY_BLOCK),
    block_item("zc:bone_block", builtin::BONE_BLOCK),
    material("zc:bone_meal"),
    block_item("zc:purpur_block", builtin::PURPUR_BLOCK),
    block_item("zc:purpur_pillar", builtin::PURPUR_PILLAR),
    block_item("zc:quartz_block", builtin::QUARTZ_BLOCK),
    block_item("zc:chiseled_quartz_block", builtin::CHISELED_QUARTZ_BLOCK),
    block_item("zc:quartz_pillar", builtin::QUARTZ_PILLAR),
    block_item("zc:smooth_quartz", builtin::SMOOTH_QUARTZ),
    block_item("zc:magma_block", builtin::MAGMA_BLOCK),
    block_item("zc:nether_wart_block", builtin::NETHER_WART_BLOCK),
    block_item("zc:white_concrete", builtin::WHITE_CONCRETE),
    block_item("zc:orange_concrete", builtin::ORANGE_CONCRETE),
    block_item("zc:magenta_concrete", builtin::MAGENTA_CONCRETE),
    block_item("zc:light_blue_concrete", builtin::LIGHT_BLUE_CONCRETE),
    block_item("zc:yellow_concrete", builtin::YELLOW_CONCRETE),
    block_item("zc:lime_concrete", builtin::LIME_CONCRETE),
    block_item("zc:pink_concrete", builtin::PINK_CONCRETE),
    block_item("zc:gray_concrete", builtin::GRAY_CONCRETE),
    block_item("zc:light_gray_concrete", builtin::LIGHT_GRAY_CONCRETE),
    block_item("zc:cyan_concrete", builtin::CYAN_CONCRETE),
    block_item("zc:purple_concrete", builtin::PURPLE_CONCRETE),
    block_item("zc:blue_concrete", builtin::BLUE_CONCRETE),
    block_item("zc:brown_concrete", builtin::BROWN_CONCRETE),
    block_item("zc:green_concrete", builtin::GREEN_CONCRETE),
    block_item("zc:red_concrete", builtin::RED_CONCRETE),
    block_item("zc:black_concrete", builtin::BLACK_CONCRETE),
    block_item("zc:white_concrete_powder", builtin::WHITE_CONCRETE_POWDER),
    block_item("zc:orange_concrete_powder", builtin::ORANGE_CONCRETE_POWDER),
    block_item(
        "zc:magenta_concrete_powder",
        builtin::MAGENTA_CONCRETE_POWDER,
    ),
    block_item(
        "zc:light_blue_concrete_powder",
        builtin::LIGHT_BLUE_CONCRETE_POWDER,
    ),
    block_item("zc:yellow_concrete_powder", builtin::YELLOW_CONCRETE_POWDER),
    block_item("zc:lime_concrete_powder", builtin::LIME_CONCRETE_POWDER),
    block_item("zc:pink_concrete_powder", builtin::PINK_CONCRETE_POWDER),
    block_item("zc:gray_concrete_powder", builtin::GRAY_CONCRETE_POWDER),
    block_item(
        "zc:light_gray_concrete_powder",
        builtin::LIGHT_GRAY_CONCRETE_POWDER,
    ),
    block_item("zc:cyan_concrete_powder", builtin::CYAN_CONCRETE_POWDER),
    block_item("zc:purple_concrete_powder", builtin::PURPLE_CONCRETE_POWDER),
    block_item("zc:blue_concrete_powder", builtin::BLUE_CONCRETE_POWDER),
    block_item("zc:brown_concrete_powder", builtin::BROWN_CONCRETE_POWDER),
    block_item("zc:green_concrete_powder", builtin::GREEN_CONCRETE_POWDER),
    block_item("zc:red_concrete_powder", builtin::RED_CONCRETE_POWDER),
    block_item("zc:black_concrete_powder", builtin::BLACK_CONCRETE_POWDER),
    block_item("zc:white_terracotta", builtin::WHITE_TERRACOTTA),
    block_item("zc:orange_terracotta", builtin::ORANGE_TERRACOTTA),
    block_item("zc:magenta_terracotta", builtin::MAGENTA_TERRACOTTA),
    block_item("zc:light_blue_terracotta", builtin::LIGHT_BLUE_TERRACOTTA),
    block_item("zc:yellow_terracotta", builtin::YELLOW_TERRACOTTA),
    block_item("zc:lime_terracotta", builtin::LIME_TERRACOTTA),
    block_item("zc:pink_terracotta", builtin::PINK_TERRACOTTA),
    block_item("zc:gray_terracotta", builtin::GRAY_TERRACOTTA),
    block_item("zc:light_gray_terracotta", builtin::LIGHT_GRAY_TERRACOTTA),
    block_item("zc:cyan_terracotta", builtin::CYAN_TERRACOTTA),
    block_item("zc:purple_terracotta", builtin::PURPLE_TERRACOTTA),
    block_item("zc:blue_terracotta", builtin::BLUE_TERRACOTTA),
    block_item("zc:brown_terracotta", builtin::BROWN_TERRACOTTA),
    block_item("zc:green_terracotta", builtin::GREEN_TERRACOTTA),
    block_item("zc:red_terracotta", builtin::RED_TERRACOTTA),
    block_item("zc:black_terracotta", builtin::BLACK_TERRACOTTA),
    block_item(
        "zc:white_glazed_terracotta",
        builtin::WHITE_GLAZED_TERRACOTTA,
    ),
    block_item(
        "zc:orange_glazed_terracotta",
        builtin::ORANGE_GLAZED_TERRACOTTA,
    ),
    block_item(
        "zc:magenta_glazed_terracotta",
        builtin::MAGENTA_GLAZED_TERRACOTTA,
    ),
    block_item(
        "zc:light_blue_glazed_terracotta",
        builtin::LIGHT_BLUE_GLAZED_TERRACOTTA,
    ),
    block_item(
        "zc:yellow_glazed_terracotta",
        builtin::YELLOW_GLAZED_TERRACOTTA,
    ),
    block_item("zc:lime_glazed_terracotta", builtin::LIME_GLAZED_TERRACOTTA),
    block_item("zc:pink_glazed_terracotta", builtin::PINK_GLAZED_TERRACOTTA),
    block_item("zc:gray_glazed_terracotta", builtin::GRAY_GLAZED_TERRACOTTA),
    block_item(
        "zc:light_gray_glazed_terracotta",
        builtin::LIGHT_GRAY_GLAZED_TERRACOTTA,
    ),
    block_item("zc:cyan_glazed_terracotta", builtin::CYAN_GLAZED_TERRACOTTA),
    block_item(
        "zc:purple_glazed_terracotta",
        builtin::PURPLE_GLAZED_TERRACOTTA,
    ),
    block_item("zc:blue_glazed_terracotta", builtin::BLUE_GLAZED_TERRACOTTA),
    block_item(
        "zc:brown_glazed_terracotta",
        builtin::BROWN_GLAZED_TERRACOTTA,
    ),
    block_item(
        "zc:green_glazed_terracotta",
        builtin::GREEN_GLAZED_TERRACOTTA,
    ),
    block_item("zc:red_glazed_terracotta", builtin::RED_GLAZED_TERRACOTTA),
    block_item(
        "zc:black_glazed_terracotta",
        builtin::BLACK_GLAZED_TERRACOTTA,
    ),
    block_item("zc:white_stained_glass", builtin::WHITE_STAINED_GLASS),
    block_item("zc:orange_stained_glass", builtin::ORANGE_STAINED_GLASS),
    block_item("zc:magenta_stained_glass", builtin::MAGENTA_STAINED_GLASS),
    block_item(
        "zc:light_blue_stained_glass",
        builtin::LIGHT_BLUE_STAINED_GLASS,
    ),
    block_item("zc:yellow_stained_glass", builtin::YELLOW_STAINED_GLASS),
    block_item("zc:lime_stained_glass", builtin::LIME_STAINED_GLASS),
    block_item("zc:pink_stained_glass", builtin::PINK_STAINED_GLASS),
    block_item("zc:gray_stained_glass", builtin::GRAY_STAINED_GLASS),
    block_item(
        "zc:light_gray_stained_glass",
        builtin::LIGHT_GRAY_STAINED_GLASS,
    ),
    block_item("zc:cyan_stained_glass", builtin::CYAN_STAINED_GLASS),
    block_item("zc:purple_stained_glass", builtin::PURPLE_STAINED_GLASS),
    block_item("zc:blue_stained_glass", builtin::BLUE_STAINED_GLASS),
    block_item("zc:brown_stained_glass", builtin::BROWN_STAINED_GLASS),
    block_item("zc:green_stained_glass", builtin::GREEN_STAINED_GLASS),
    block_item("zc:red_stained_glass", builtin::RED_STAINED_GLASS),
    block_item("zc:black_stained_glass", builtin::BLACK_STAINED_GLASS),
    block_item("zc:white_carpet", builtin::WHITE_CARPET),
    block_item("zc:orange_carpet", builtin::ORANGE_CARPET),
    block_item("zc:magenta_carpet", builtin::MAGENTA_CARPET),
    block_item("zc:light_blue_carpet", builtin::LIGHT_BLUE_CARPET),
    block_item("zc:yellow_carpet", builtin::YELLOW_CARPET),
    block_item("zc:lime_carpet", builtin::LIME_CARPET),
    block_item("zc:pink_carpet", builtin::PINK_CARPET),
    block_item("zc:gray_carpet", builtin::GRAY_CARPET),
    block_item("zc:light_gray_carpet", builtin::LIGHT_GRAY_CARPET),
    block_item("zc:cyan_carpet", builtin::CYAN_CARPET),
    block_item("zc:purple_carpet", builtin::PURPLE_CARPET),
    block_item("zc:blue_carpet", builtin::BLUE_CARPET),
    block_item("zc:brown_carpet", builtin::BROWN_CARPET),
    block_item("zc:green_carpet", builtin::GREEN_CARPET),
    block_item("zc:red_carpet", builtin::RED_CARPET),
    block_item("zc:black_carpet", builtin::BLACK_CARPET),
    fuel_block("zc:coal_block", builtin::COAL_BLOCK, 16000),
    block_item("zc:redstone_block", builtin::REDSTONE_BLOCK),
    block_item("zc:emerald_ore", builtin::EMERALD_ORE),
    block_item("zc:deepslate_emerald_ore", builtin::DEEPSLATE_EMERALD_ORE),
    block_item("zc:emerald_block", builtin::EMERALD_BLOCK),
    block_item("zc:blackstone", builtin::BLACKSTONE),
    block_item("zc:polished_blackstone", builtin::POLISHED_BLACKSTONE),
    block_item(
        "zc:polished_blackstone_bricks",
        builtin::POLISHED_BLACKSTONE_BRICKS,
    ),
    block_item("zc:gilded_blackstone", builtin::GILDED_BLACKSTONE),
    block_item("zc:basalt", builtin::BASALT),
    block_item("zc:smooth_basalt", builtin::SMOOTH_BASALT),
    material("zc:emerald"),
    block_item("zc:copper_ore", builtin::COPPER_ORE),
    block_item("zc:deepslate_copper_ore", builtin::DEEPSLATE_COPPER_ORE),
    block_item("zc:raw_copper_block", builtin::RAW_COPPER_BLOCK),
    block_item("zc:deepslate", builtin::DEEPSLATE),
    block_item("zc:cobbled_deepslate", builtin::COBBLED_DEEPSLATE),
    block_item("zc:polished_deepslate", builtin::POLISHED_DEEPSLATE),
    block_item("zc:deepslate_bricks", builtin::DEEPSLATE_BRICKS),
    block_item("zc:deepslate_tiles", builtin::DEEPSLATE_TILES),
    block_item("zc:tuff", builtin::TUFF),
    block_item("zc:polished_tuff", builtin::POLISHED_TUFF),
    block_item("zc:tuff_bricks", builtin::TUFF_BRICKS),
    block_item("zc:calcite", builtin::CALCITE),
    block_item("zc:amethyst_block", builtin::AMETHYST_BLOCK),
    block_item("zc:budding_amethyst", builtin::BUDDING_AMETHYST),
    material("zc:raw_copper"),
    block_item("zc:moss_block", builtin::MOSS_BLOCK),
    block_item("zc:dripstone_block", builtin::DRIPSTONE_BLOCK),
    block_item("zc:packed_mud", builtin::PACKED_MUD),
    block_item("zc:mud_bricks", builtin::MUD_BRICKS),
    block_item("zc:sculk", builtin::SCULK),
    block_item("zc:snow_block", builtin::SNOW_BLOCK),
    block_item("zc:packed_ice", builtin::PACKED_ICE),
    block_item("zc:blue_ice", builtin::BLUE_ICE),
    block_item("zc:powder_snow", builtin::POWDER_SNOW),
    block_item("zc:ice", builtin::ICE),
    block_item("zc:soul_soil", builtin::SOUL_SOIL),
    block_item("zc:warped_wart_block", builtin::WARPED_WART_BLOCK),
    block_item("zc:shroomlight", builtin::SHROOMLIGHT),
    block_item("zc:crying_obsidian", builtin::CRYING_OBSIDIAN),
    block_item("zc:ancient_debris", builtin::ANCIENT_DEBRIS),
    block_item("zc:netherite_block", builtin::NETHERITE_BLOCK),
    block_item("zc:lodestone", builtin::LODESTONE),
    block_item("zc:sea_lantern", builtin::SEA_LANTERN),
    block_item("zc:tube_coral_block", builtin::TUBE_CORAL_BLOCK),
    block_item("zc:brain_coral_block", builtin::BRAIN_CORAL_BLOCK),
    block_item("zc:bubble_coral_block", builtin::BUBBLE_CORAL_BLOCK),
    block_item("zc:fire_coral_block", builtin::FIRE_CORAL_BLOCK),
    block_item("zc:horn_coral_block", builtin::HORN_CORAL_BLOCK),
    block_item("zc:dead_tube_coral_block", builtin::DEAD_TUBE_CORAL_BLOCK),
    block_item("zc:dead_brain_coral_block", builtin::DEAD_BRAIN_CORAL_BLOCK),
    block_item(
        "zc:dead_bubble_coral_block",
        builtin::DEAD_BUBBLE_CORAL_BLOCK,
    ),
    block_item("zc:dead_fire_coral_block", builtin::DEAD_FIRE_CORAL_BLOCK),
    block_item("zc:dead_horn_coral_block", builtin::DEAD_HORN_CORAL_BLOCK),
    block_item("zc:copper_block", builtin::COPPER_BLOCK),
    block_item("zc:cut_copper", builtin::CUT_COPPER),
    block_item("zc:chiseled_copper", builtin::CHISELED_COPPER),
    block_item("zc:copper_grate", builtin::COPPER_GRATE),
    block_item("zc:exposed_copper", builtin::EXPOSED_COPPER),
    block_item("zc:exposed_cut_copper", builtin::EXPOSED_CUT_COPPER),
    block_item(
        "zc:exposed_chiseled_copper",
        builtin::EXPOSED_CHISELED_COPPER,
    ),
    block_item("zc:exposed_copper_grate", builtin::EXPOSED_COPPER_GRATE),
    block_item("zc:weathered_copper", builtin::WEATHERED_COPPER),
    block_item("zc:weathered_cut_copper", builtin::WEATHERED_CUT_COPPER),
    block_item(
        "zc:weathered_chiseled_copper",
        builtin::WEATHERED_CHISELED_COPPER,
    ),
    block_item("zc:weathered_copper_grate", builtin::WEATHERED_COPPER_GRATE),
    block_item("zc:oxidized_copper", builtin::OXIDIZED_COPPER),
    block_item("zc:oxidized_cut_copper", builtin::OXIDIZED_CUT_COPPER),
    block_item(
        "zc:oxidized_chiseled_copper",
        builtin::OXIDIZED_CHISELED_COPPER,
    ),
    block_item("zc:oxidized_copper_grate", builtin::OXIDIZED_COPPER_GRATE),
    block_item("zc:resin_block", builtin::RESIN_BLOCK),
    block_item("zc:resin_bricks", builtin::RESIN_BRICKS),
    block_item("zc:pale_moss_block", builtin::PALE_MOSS_BLOCK),
    block_item("zc:creaking_heart", builtin::CREAKING_HEART),
    block_item("zc:slime_block", builtin::SLIME_BLOCK),
    block_item("zc:honey_block", builtin::HONEY_BLOCK),
    block_item("zc:target", builtin::TARGET),
    block_item("zc:cartography_table", builtin::CARTOGRAPHY_TABLE),
    block_item("zc:fletching_table", builtin::FLETCHING_TABLE),
    block_item("zc:smithing_table", builtin::SMITHING_TABLE),
    block_item("zc:loom", builtin::LOOM),
    block_item("zc:barrel", builtin::BARREL),
    block_item("zc:cactus", builtin::CACTUS),
    block_item("zc:rooted_dirt", builtin::ROOTED_DIRT),
    block_item("zc:smooth_stone", builtin::SMOOTH_STONE),
    block_item("zc:red_sandstone", builtin::RED_SANDSTONE),
    block_item("zc:chiseled_red_sandstone", builtin::CHISELED_RED_SANDSTONE),
    block_item("zc:cut_red_sandstone", builtin::CUT_RED_SANDSTONE),
    block_item("zc:smooth_red_sandstone", builtin::SMOOTH_RED_SANDSTONE),
    block_item("zc:crimson_nylium", builtin::CRIMSON_NYLIUM),
    block_item("zc:warped_nylium", builtin::WARPED_NYLIUM),
    block_item("zc:chiseled_nether_bricks", builtin::CHISELED_NETHER_BRICKS),
    block_item("zc:cracked_nether_bricks", builtin::CRACKED_NETHER_BRICKS),
    block_item("zc:red_nether_bricks", builtin::RED_NETHER_BRICKS),
    block_item("zc:crimson_planks", builtin::CRIMSON_PLANKS),
    block_item("zc:warped_planks", builtin::WARPED_PLANKS),
    block_item("zc:polished_basalt", builtin::POLISHED_BASALT),
    block_item("zc:quartz_bricks", builtin::QUARTZ_BRICKS),
    block_item("zc:infested_stone", builtin::INFESTED_STONE),
    block_item("zc:infested_cobblestone", builtin::INFESTED_COBBLESTONE),
    block_item("zc:infested_stone_bricks", builtin::INFESTED_STONE_BRICKS),
    block_item(
        "zc:infested_mossy_stone_bricks",
        builtin::INFESTED_MOSSY_STONE_BRICKS,
    ),
    block_item(
        "zc:infested_cracked_stone_bricks",
        builtin::INFESTED_CRACKED_STONE_BRICKS,
    ),
    block_item(
        "zc:infested_chiseled_stone_bricks",
        builtin::INFESTED_CHISELED_STONE_BRICKS,
    ),
    block_item("zc:infested_deepslate", builtin::INFESTED_DEEPSLATE),
    block_item("zc:chiseled_deepslate", builtin::CHISELED_DEEPSLATE),
    block_item(
        "zc:cracked_deepslate_bricks",
        builtin::CRACKED_DEEPSLATE_BRICKS,
    ),
    block_item(
        "zc:cracked_deepslate_tiles",
        builtin::CRACKED_DEEPSLATE_TILES,
    ),
    block_item("zc:reinforced_deepslate", builtin::REINFORCED_DEEPSLATE),
    block_item("zc:raw_iron_block", builtin::RAW_IRON_BLOCK),
    block_item("zc:raw_gold_block", builtin::RAW_GOLD_BLOCK),
    block_item("zc:dried_kelp_block", builtin::DRIED_KELP_BLOCK),
    block_item("zc:honeycomb_block", builtin::HONEYCOMB_BLOCK),
    block_item(
        "zc:cracked_polished_blackstone_bricks",
        builtin::CRACKED_POLISHED_BLACKSTONE_BRICKS,
    ),
    block_item("zc:chiseled_tuff_bricks", builtin::CHISELED_TUFF_BRICKS),
    block_item("zc:chiseled_resin_bricks", builtin::CHISELED_RESIN_BRICKS),
    block_item("zc:nether_quartz_ore", builtin::NETHER_QUARTZ_ORE),
    block_item("zc:waxed_copper_block", builtin::WAXED_COPPER_BLOCK),
    block_item("zc:waxed_exposed_copper", builtin::WAXED_EXPOSED_COPPER),
    block_item("zc:waxed_weathered_copper", builtin::WAXED_WEATHERED_COPPER),
    block_item("zc:waxed_oxidized_copper", builtin::WAXED_OXIDIZED_COPPER),
    block_item("zc:waxed_cut_copper", builtin::WAXED_CUT_COPPER),
    block_item(
        "zc:waxed_exposed_cut_copper",
        builtin::WAXED_EXPOSED_CUT_COPPER,
    ),
    block_item(
        "zc:waxed_weathered_cut_copper",
        builtin::WAXED_WEATHERED_CUT_COPPER,
    ),
    block_item(
        "zc:waxed_oxidized_cut_copper",
        builtin::WAXED_OXIDIZED_CUT_COPPER,
    ),
    block_item("zc:waxed_chiseled_copper", builtin::WAXED_CHISELED_COPPER),
    block_item(
        "zc:waxed_exposed_chiseled_copper",
        builtin::WAXED_EXPOSED_CHISELED_COPPER,
    ),
    block_item(
        "zc:waxed_weathered_chiseled_copper",
        builtin::WAXED_WEATHERED_CHISELED_COPPER,
    ),
    block_item(
        "zc:waxed_oxidized_chiseled_copper",
        builtin::WAXED_OXIDIZED_CHISELED_COPPER,
    ),
    block_item("zc:waxed_copper_grate", builtin::WAXED_COPPER_GRATE),
    block_item(
        "zc:waxed_exposed_copper_grate",
        builtin::WAXED_EXPOSED_COPPER_GRATE,
    ),
    block_item(
        "zc:waxed_weathered_copper_grate",
        builtin::WAXED_WEATHERED_COPPER_GRATE,
    ),
    block_item(
        "zc:waxed_oxidized_copper_grate",
        builtin::WAXED_OXIDIZED_COPPER_GRATE,
    ),
    block_item("zc:brown_mushroom_block", builtin::BROWN_MUSHROOM_BLOCK),
    block_item("zc:red_mushroom_block", builtin::RED_MUSHROOM_BLOCK),
    block_item("zc:mushroom_stem", builtin::MUSHROOM_STEM),
    block_item("zc:resin_brick_slab", builtin::RESIN_BRICK_SLAB_BOTTOM),
    block_item("zc:prismarine_slab", builtin::PRISMARINE_SLAB_BOTTOM),
    block_item(
        "zc:prismarine_brick_slab",
        builtin::PRISMARINE_BRICK_SLAB_BOTTOM,
    ),
    block_item(
        "zc:dark_prismarine_slab",
        builtin::DARK_PRISMARINE_SLAB_BOTTOM,
    ),
    block_item("zc:spruce_slab", builtin::SPRUCE_SLAB_BOTTOM),
    block_item("zc:birch_slab", builtin::BIRCH_SLAB_BOTTOM),
    block_item("zc:jungle_slab", builtin::JUNGLE_SLAB_BOTTOM),
    block_item("zc:acacia_slab", builtin::ACACIA_SLAB_BOTTOM),
    block_item("zc:cherry_slab", builtin::CHERRY_SLAB_BOTTOM),
    block_item("zc:dark_oak_slab", builtin::DARK_OAK_SLAB_BOTTOM),
    block_item("zc:pale_oak_slab", builtin::PALE_OAK_SLAB_BOTTOM),
    block_item("zc:mangrove_slab", builtin::MANGROVE_SLAB_BOTTOM),
    block_item("zc:bamboo_slab", builtin::BAMBOO_SLAB_BOTTOM),
    block_item("zc:bamboo_mosaic_slab", builtin::BAMBOO_MOSAIC_SLAB_BOTTOM),
    block_item("zc:stone_slab", builtin::STONE_SLAB_BOTTOM),
    block_item("zc:smooth_stone_slab", builtin::SMOOTH_STONE_SLAB_BOTTOM),
    block_item("zc:sandstone_slab", builtin::SANDSTONE_SLAB_BOTTOM),
    block_item("zc:cut_sandstone_slab", builtin::CUT_SANDSTONE_SLAB_BOTTOM),
    block_item("zc:petrified_oak_slab", builtin::PETRIFIED_OAK_SLAB_BOTTOM),
    block_item("zc:cobblestone_slab", builtin::COBBLESTONE_SLAB_BOTTOM),
    block_item("zc:brick_slab", builtin::BRICK_SLAB_BOTTOM),
    block_item("zc:stone_brick_slab", builtin::STONE_BRICK_SLAB_BOTTOM),
    block_item("zc:mud_brick_slab", builtin::MUD_BRICK_SLAB_BOTTOM),
    block_item("zc:nether_brick_slab", builtin::NETHER_BRICK_SLAB_BOTTOM),
    block_item("zc:quartz_slab", builtin::QUARTZ_SLAB_BOTTOM),
    block_item("zc:red_sandstone_slab", builtin::RED_SANDSTONE_SLAB_BOTTOM),
    block_item(
        "zc:cut_red_sandstone_slab",
        builtin::CUT_RED_SANDSTONE_SLAB_BOTTOM,
    ),
    block_item("zc:purpur_slab", builtin::PURPUR_SLAB_BOTTOM),
    block_item(
        "zc:polished_granite_slab",
        builtin::POLISHED_GRANITE_SLAB_BOTTOM,
    ),
    block_item(
        "zc:smooth_red_sandstone_slab",
        builtin::SMOOTH_RED_SANDSTONE_SLAB_BOTTOM,
    ),
    block_item(
        "zc:mossy_stone_brick_slab",
        builtin::MOSSY_STONE_BRICK_SLAB_BOTTOM,
    ),
    block_item(
        "zc:polished_diorite_slab",
        builtin::POLISHED_DIORITE_SLAB_BOTTOM,
    ),
    block_item(
        "zc:mossy_cobblestone_slab",
        builtin::MOSSY_COBBLESTONE_SLAB_BOTTOM,
    ),
    block_item(
        "zc:end_stone_brick_slab",
        builtin::END_STONE_BRICK_SLAB_BOTTOM,
    ),
    block_item(
        "zc:smooth_sandstone_slab",
        builtin::SMOOTH_SANDSTONE_SLAB_BOTTOM,
    ),
    block_item("zc:smooth_quartz_slab", builtin::SMOOTH_QUARTZ_SLAB_BOTTOM),
    block_item("zc:granite_slab", builtin::GRANITE_SLAB_BOTTOM),
    block_item("zc:andesite_slab", builtin::ANDESITE_SLAB_BOTTOM),
    block_item(
        "zc:red_nether_brick_slab",
        builtin::RED_NETHER_BRICK_SLAB_BOTTOM,
    ),
    block_item(
        "zc:polished_andesite_slab",
        builtin::POLISHED_ANDESITE_SLAB_BOTTOM,
    ),
    block_item("zc:diorite_slab", builtin::DIORITE_SLAB_BOTTOM),
    block_item("zc:crimson_slab", builtin::CRIMSON_SLAB_BOTTOM),
    block_item("zc:warped_slab", builtin::WARPED_SLAB_BOTTOM),
    block_item("zc:blackstone_slab", builtin::BLACKSTONE_SLAB_BOTTOM),
    block_item(
        "zc:polished_blackstone_brick_slab",
        builtin::POLISHED_BLACKSTONE_BRICK_SLAB_BOTTOM,
    ),
    block_item(
        "zc:polished_blackstone_slab",
        builtin::POLISHED_BLACKSTONE_SLAB_BOTTOM,
    ),
    block_item("zc:tuff_slab", builtin::TUFF_SLAB_BOTTOM),
    block_item("zc:polished_tuff_slab", builtin::POLISHED_TUFF_SLAB_BOTTOM),
    block_item("zc:tuff_brick_slab", builtin::TUFF_BRICK_SLAB_BOTTOM),
    block_item(
        "zc:oxidized_cut_copper_slab",
        builtin::OXIDIZED_CUT_COPPER_SLAB_BOTTOM,
    ),
    block_item(
        "zc:weathered_cut_copper_slab",
        builtin::WEATHERED_CUT_COPPER_SLAB_BOTTOM,
    ),
    block_item(
        "zc:exposed_cut_copper_slab",
        builtin::EXPOSED_CUT_COPPER_SLAB_BOTTOM,
    ),
    block_item("zc:cut_copper_slab", builtin::CUT_COPPER_SLAB_BOTTOM),
    block_item(
        "zc:waxed_oxidized_cut_copper_slab",
        builtin::WAXED_OXIDIZED_CUT_COPPER_SLAB_BOTTOM,
    ),
    block_item(
        "zc:waxed_weathered_cut_copper_slab",
        builtin::WAXED_WEATHERED_CUT_COPPER_SLAB_BOTTOM,
    ),
    block_item(
        "zc:waxed_exposed_cut_copper_slab",
        builtin::WAXED_EXPOSED_CUT_COPPER_SLAB_BOTTOM,
    ),
    block_item(
        "zc:waxed_cut_copper_slab",
        builtin::WAXED_CUT_COPPER_SLAB_BOTTOM,
    ),
    block_item(
        "zc:cobbled_deepslate_slab",
        builtin::COBBLED_DEEPSLATE_SLAB_BOTTOM,
    ),
    block_item(
        "zc:polished_deepslate_slab",
        builtin::POLISHED_DEEPSLATE_SLAB_BOTTOM,
    ),
    block_item(
        "zc:deepslate_tile_slab",
        builtin::DEEPSLATE_TILE_SLAB_BOTTOM,
    ),
    block_item(
        "zc:deepslate_brick_slab",
        builtin::DEEPSLATE_BRICK_SLAB_BOTTOM,
    ),
    block_item("zc:chiseled_tuff", builtin::CHISELED_TUFF),
    block_item("zc:ochre_froglight", builtin::OCHRE_FROGLIGHT),
    block_item("zc:verdant_froglight", builtin::VERDANT_FROGLIGHT),
    block_item("zc:pearlescent_froglight", builtin::PEARLESCENT_FROGLIGHT),
    material("zc:bone_meal"),
    material("zc:honeycomb"),
    tool("zc:shears", ToolTag::Shears, ToolTier::Iron, 5.0, 238),
    block_item("zc:oak_stairs", builtin::OAK_STAIRS),
    block_item("zc:cobblestone_stairs", builtin::COBBLESTONE_STAIRS),
    block_item("zc:brick_stairs", builtin::BRICK_STAIRS),
    block_item("zc:stone_brick_stairs", builtin::STONE_BRICK_STAIRS),
    block_item("zc:mud_brick_stairs", builtin::MUD_BRICK_STAIRS),
    block_item("zc:resin_brick_stairs", builtin::RESIN_BRICK_STAIRS),
    block_item("zc:nether_brick_stairs", builtin::NETHER_BRICK_STAIRS),
    block_item("zc:sandstone_stairs", builtin::SANDSTONE_STAIRS),
    block_item("zc:spruce_stairs", builtin::SPRUCE_STAIRS),
    block_item("zc:birch_stairs", builtin::BIRCH_STAIRS),
    block_item("zc:jungle_stairs", builtin::JUNGLE_STAIRS),
    block_item("zc:quartz_stairs", builtin::QUARTZ_STAIRS),
    block_item("zc:acacia_stairs", builtin::ACACIA_STAIRS),
    block_item("zc:cherry_stairs", builtin::CHERRY_STAIRS),
    block_item("zc:dark_oak_stairs", builtin::DARK_OAK_STAIRS),
    block_item("zc:pale_oak_stairs", builtin::PALE_OAK_STAIRS),
    block_item("zc:mangrove_stairs", builtin::MANGROVE_STAIRS),
    block_item("zc:bamboo_stairs", builtin::BAMBOO_STAIRS),
    block_item("zc:bamboo_mosaic_stairs", builtin::BAMBOO_MOSAIC_STAIRS),
    block_item("zc:prismarine_stairs", builtin::PRISMARINE_STAIRS),
    block_item(
        "zc:prismarine_brick_stairs",
        builtin::PRISMARINE_BRICK_STAIRS,
    ),
    block_item("zc:dark_prismarine_stairs", builtin::DARK_PRISMARINE_STAIRS),
    block_item("zc:red_sandstone_stairs", builtin::RED_SANDSTONE_STAIRS),
    block_item("zc:purpur_stairs", builtin::PURPUR_STAIRS),
    block_item(
        "zc:polished_granite_stairs",
        builtin::POLISHED_GRANITE_STAIRS,
    ),
    block_item(
        "zc:smooth_red_sandstone_stairs",
        builtin::SMOOTH_RED_SANDSTONE_STAIRS,
    ),
    block_item(
        "zc:mossy_stone_brick_stairs",
        builtin::MOSSY_STONE_BRICK_STAIRS,
    ),
    block_item(
        "zc:polished_diorite_stairs",
        builtin::POLISHED_DIORITE_STAIRS,
    ),
    block_item(
        "zc:mossy_cobblestone_stairs",
        builtin::MOSSY_COBBLESTONE_STAIRS,
    ),
    block_item("zc:end_stone_brick_stairs", builtin::END_STONE_BRICK_STAIRS),
    block_item("zc:stone_stairs", builtin::STONE_STAIRS),
    block_item(
        "zc:smooth_sandstone_stairs",
        builtin::SMOOTH_SANDSTONE_STAIRS,
    ),
    block_item("zc:smooth_quartz_stairs", builtin::SMOOTH_QUARTZ_STAIRS),
    block_item("zc:granite_stairs", builtin::GRANITE_STAIRS),
    block_item("zc:andesite_stairs", builtin::ANDESITE_STAIRS),
    block_item(
        "zc:red_nether_brick_stairs",
        builtin::RED_NETHER_BRICK_STAIRS,
    ),
    block_item(
        "zc:polished_andesite_stairs",
        builtin::POLISHED_ANDESITE_STAIRS,
    ),
    block_item("zc:diorite_stairs", builtin::DIORITE_STAIRS),
    block_item("zc:crimson_stairs", builtin::CRIMSON_STAIRS),
    block_item("zc:warped_stairs", builtin::WARPED_STAIRS),
    block_item("zc:blackstone_stairs", builtin::BLACKSTONE_STAIRS),
    block_item(
        "zc:polished_blackstone_brick_stairs",
        builtin::POLISHED_BLACKSTONE_BRICK_STAIRS,
    ),
    block_item(
        "zc:polished_blackstone_stairs",
        builtin::POLISHED_BLACKSTONE_STAIRS,
    ),
    block_item("zc:tuff_stairs", builtin::TUFF_STAIRS),
    block_item("zc:polished_tuff_stairs", builtin::POLISHED_TUFF_STAIRS),
    block_item("zc:tuff_brick_stairs", builtin::TUFF_BRICK_STAIRS),
    block_item(
        "zc:oxidized_cut_copper_stairs",
        builtin::OXIDIZED_CUT_COPPER_STAIRS,
    ),
    block_item(
        "zc:weathered_cut_copper_stairs",
        builtin::WEATHERED_CUT_COPPER_STAIRS,
    ),
    block_item(
        "zc:exposed_cut_copper_stairs",
        builtin::EXPOSED_CUT_COPPER_STAIRS,
    ),
    block_item("zc:cut_copper_stairs", builtin::CUT_COPPER_STAIRS),
    block_item(
        "zc:waxed_oxidized_cut_copper_stairs",
        builtin::WAXED_OXIDIZED_CUT_COPPER_STAIRS,
    ),
    block_item(
        "zc:waxed_weathered_cut_copper_stairs",
        builtin::WAXED_WEATHERED_CUT_COPPER_STAIRS,
    ),
    block_item(
        "zc:waxed_exposed_cut_copper_stairs",
        builtin::WAXED_EXPOSED_CUT_COPPER_STAIRS,
    ),
    block_item(
        "zc:waxed_cut_copper_stairs",
        builtin::WAXED_CUT_COPPER_STAIRS,
    ),
    block_item(
        "zc:cobbled_deepslate_stairs",
        builtin::COBBLED_DEEPSLATE_STAIRS,
    ),
    block_item(
        "zc:polished_deepslate_stairs",
        builtin::POLISHED_DEEPSLATE_STAIRS,
    ),
    block_item("zc:deepslate_tile_stairs", builtin::DEEPSLATE_TILE_STAIRS),
    block_item("zc:deepslate_brick_stairs", builtin::DEEPSLATE_BRICK_STAIRS),
    block_item("zc:resin_brick_wall", builtin::RESIN_BRICK_WALL),
    block_item("zc:cobblestone_wall", builtin::COBBLESTONE_WALL),
    block_item("zc:mossy_cobblestone_wall", builtin::MOSSY_COBBLESTONE_WALL),
    block_item("zc:brick_wall", builtin::BRICK_WALL),
    block_item("zc:prismarine_wall", builtin::PRISMARINE_WALL),
    block_item("zc:red_sandstone_wall", builtin::RED_SANDSTONE_WALL),
    block_item("zc:mossy_stone_brick_wall", builtin::MOSSY_STONE_BRICK_WALL),
    block_item("zc:granite_wall", builtin::GRANITE_WALL),
    block_item("zc:stone_brick_wall", builtin::STONE_BRICK_WALL),
    block_item("zc:mud_brick_wall", builtin::MUD_BRICK_WALL),
    block_item("zc:nether_brick_wall", builtin::NETHER_BRICK_WALL),
    block_item("zc:andesite_wall", builtin::ANDESITE_WALL),
    block_item("zc:red_nether_brick_wall", builtin::RED_NETHER_BRICK_WALL),
    block_item("zc:sandstone_wall", builtin::SANDSTONE_WALL),
    block_item("zc:end_stone_brick_wall", builtin::END_STONE_BRICK_WALL),
    block_item("zc:diorite_wall", builtin::DIORITE_WALL),
    block_item("zc:blackstone_wall", builtin::BLACKSTONE_WALL),
    block_item(
        "zc:polished_blackstone_brick_wall",
        builtin::POLISHED_BLACKSTONE_BRICK_WALL,
    ),
    block_item(
        "zc:polished_blackstone_wall",
        builtin::POLISHED_BLACKSTONE_WALL,
    ),
    block_item("zc:tuff_wall", builtin::TUFF_WALL),
    block_item("zc:polished_tuff_wall", builtin::POLISHED_TUFF_WALL),
    block_item("zc:tuff_brick_wall", builtin::TUFF_BRICK_WALL),
    block_item("zc:cobbled_deepslate_wall", builtin::COBBLED_DEEPSLATE_WALL),
    block_item(
        "zc:polished_deepslate_wall",
        builtin::POLISHED_DEEPSLATE_WALL,
    ),
    block_item("zc:deepslate_tile_wall", builtin::DEEPSLATE_TILE_WALL),
    block_item("zc:deepslate_brick_wall", builtin::DEEPSLATE_BRICK_WALL),
    block_item("zc:oak_fence", builtin::OAK_FENCE),
    block_item("zc:nether_brick_fence", builtin::NETHER_BRICK_FENCE),
    block_item("zc:spruce_fence", builtin::SPRUCE_FENCE),
    block_item("zc:birch_fence", builtin::BIRCH_FENCE),
    block_item("zc:jungle_fence", builtin::JUNGLE_FENCE),
    block_item("zc:acacia_fence", builtin::ACACIA_FENCE),
    block_item("zc:cherry_fence", builtin::CHERRY_FENCE),
    block_item("zc:dark_oak_fence", builtin::DARK_OAK_FENCE),
    block_item("zc:pale_oak_fence", builtin::PALE_OAK_FENCE),
    block_item("zc:mangrove_fence", builtin::MANGROVE_FENCE),
    block_item("zc:bamboo_fence", builtin::BAMBOO_FENCE),
    block_item("zc:crimson_fence", builtin::CRIMSON_FENCE),
    block_item("zc:warped_fence", builtin::WARPED_FENCE),
    block_item("zc:oak_door", builtin::OAK_DOOR),
    block_item("zc:iron_door", builtin::IRON_DOOR),
    block_item("zc:spruce_door", builtin::SPRUCE_DOOR),
    block_item("zc:birch_door", builtin::BIRCH_DOOR),
    block_item("zc:jungle_door", builtin::JUNGLE_DOOR),
    block_item("zc:acacia_door", builtin::ACACIA_DOOR),
    block_item("zc:cherry_door", builtin::CHERRY_DOOR),
    block_item("zc:dark_oak_door", builtin::DARK_OAK_DOOR),
    block_item("zc:pale_oak_door", builtin::PALE_OAK_DOOR),
    block_item("zc:mangrove_door", builtin::MANGROVE_DOOR),
    block_item("zc:bamboo_door", builtin::BAMBOO_DOOR),
    block_item("zc:crimson_door", builtin::CRIMSON_DOOR),
    block_item("zc:warped_door", builtin::WARPED_DOOR),
    block_item("zc:copper_door", builtin::COPPER_DOOR),
    block_item("zc:exposed_copper_door", builtin::EXPOSED_COPPER_DOOR),
    block_item("zc:oxidized_copper_door", builtin::OXIDIZED_COPPER_DOOR),
    block_item("zc:weathered_copper_door", builtin::WEATHERED_COPPER_DOOR),
    block_item("zc:waxed_copper_door", builtin::WAXED_COPPER_DOOR),
    block_item(
        "zc:waxed_exposed_copper_door",
        builtin::WAXED_EXPOSED_COPPER_DOOR,
    ),
    block_item(
        "zc:waxed_oxidized_copper_door",
        builtin::WAXED_OXIDIZED_COPPER_DOOR,
    ),
    block_item(
        "zc:waxed_weathered_copper_door",
        builtin::WAXED_WEATHERED_COPPER_DOOR,
    ),
    block_item("zc:oak_trapdoor", builtin::OAK_TRAPDOOR),
    block_item("zc:spruce_trapdoor", builtin::SPRUCE_TRAPDOOR),
    block_item("zc:birch_trapdoor", builtin::BIRCH_TRAPDOOR),
    block_item("zc:jungle_trapdoor", builtin::JUNGLE_TRAPDOOR),
    block_item("zc:acacia_trapdoor", builtin::ACACIA_TRAPDOOR),
    block_item("zc:cherry_trapdoor", builtin::CHERRY_TRAPDOOR),
    block_item("zc:dark_oak_trapdoor", builtin::DARK_OAK_TRAPDOOR),
    block_item("zc:pale_oak_trapdoor", builtin::PALE_OAK_TRAPDOOR),
    block_item("zc:mangrove_trapdoor", builtin::MANGROVE_TRAPDOOR),
    block_item("zc:bamboo_trapdoor", builtin::BAMBOO_TRAPDOOR),
    block_item("zc:iron_trapdoor", builtin::IRON_TRAPDOOR),
    block_item("zc:crimson_trapdoor", builtin::CRIMSON_TRAPDOOR),
    block_item("zc:warped_trapdoor", builtin::WARPED_TRAPDOOR),
    block_item("zc:copper_trapdoor", builtin::COPPER_TRAPDOOR),
    block_item(
        "zc:exposed_copper_trapdoor",
        builtin::EXPOSED_COPPER_TRAPDOOR,
    ),
    block_item(
        "zc:oxidized_copper_trapdoor",
        builtin::OXIDIZED_COPPER_TRAPDOOR,
    ),
    block_item(
        "zc:weathered_copper_trapdoor",
        builtin::WEATHERED_COPPER_TRAPDOOR,
    ),
    block_item("zc:waxed_copper_trapdoor", builtin::WAXED_COPPER_TRAPDOOR),
    block_item(
        "zc:waxed_exposed_copper_trapdoor",
        builtin::WAXED_EXPOSED_COPPER_TRAPDOOR,
    ),
    block_item(
        "zc:waxed_oxidized_copper_trapdoor",
        builtin::WAXED_OXIDIZED_COPPER_TRAPDOOR,
    ),
    block_item(
        "zc:waxed_weathered_copper_trapdoor",
        builtin::WAXED_WEATHERED_COPPER_TRAPDOOR,
    ),
    block_item("zc:stone_button", builtin::STONE_BUTTON),
    block_item("zc:oak_button", builtin::OAK_BUTTON),
    block_item("zc:spruce_button", builtin::SPRUCE_BUTTON),
    block_item("zc:birch_button", builtin::BIRCH_BUTTON),
    block_item("zc:jungle_button", builtin::JUNGLE_BUTTON),
    block_item("zc:acacia_button", builtin::ACACIA_BUTTON),
    block_item("zc:cherry_button", builtin::CHERRY_BUTTON),
    block_item("zc:dark_oak_button", builtin::DARK_OAK_BUTTON),
    block_item("zc:pale_oak_button", builtin::PALE_OAK_BUTTON),
    block_item("zc:mangrove_button", builtin::MANGROVE_BUTTON),
    block_item("zc:bamboo_button", builtin::BAMBOO_BUTTON),
    block_item("zc:crimson_button", builtin::CRIMSON_BUTTON),
    block_item("zc:warped_button", builtin::WARPED_BUTTON),
    block_item(
        "zc:polished_blackstone_button",
        builtin::POLISHED_BLACKSTONE_BUTTON,
    ),
    block_item("zc:stone_pressure_plate", builtin::STONE_PRESSURE_PLATE),
    block_item("zc:oak_pressure_plate", builtin::OAK_PRESSURE_PLATE),
    block_item("zc:spruce_pressure_plate", builtin::SPRUCE_PRESSURE_PLATE),
    block_item("zc:birch_pressure_plate", builtin::BIRCH_PRESSURE_PLATE),
    block_item("zc:jungle_pressure_plate", builtin::JUNGLE_PRESSURE_PLATE),
    block_item("zc:acacia_pressure_plate", builtin::ACACIA_PRESSURE_PLATE),
    block_item("zc:cherry_pressure_plate", builtin::CHERRY_PRESSURE_PLATE),
    block_item(
        "zc:dark_oak_pressure_plate",
        builtin::DARK_OAK_PRESSURE_PLATE,
    ),
    block_item(
        "zc:pale_oak_pressure_plate",
        builtin::PALE_OAK_PRESSURE_PLATE,
    ),
    block_item(
        "zc:mangrove_pressure_plate",
        builtin::MANGROVE_PRESSURE_PLATE,
    ),
    block_item("zc:bamboo_pressure_plate", builtin::BAMBOO_PRESSURE_PLATE),
    block_item(
        "zc:light_weighted_pressure_plate",
        builtin::LIGHT_WEIGHTED_PRESSURE_PLATE,
    ),
    block_item(
        "zc:heavy_weighted_pressure_plate",
        builtin::HEAVY_WEIGHTED_PRESSURE_PLATE,
    ),
    block_item("zc:crimson_pressure_plate", builtin::CRIMSON_PRESSURE_PLATE),
    block_item("zc:warped_pressure_plate", builtin::WARPED_PRESSURE_PLATE),
    block_item(
        "zc:polished_blackstone_pressure_plate",
        builtin::POLISHED_BLACKSTONE_PRESSURE_PLATE,
    ),
    block_item("zc:oak_hanging_sign", builtin::OAK_HANGING_SIGN),
    block_item("zc:spruce_hanging_sign", builtin::SPRUCE_HANGING_SIGN),
    block_item("zc:birch_hanging_sign", builtin::BIRCH_HANGING_SIGN),
    block_item("zc:acacia_hanging_sign", builtin::ACACIA_HANGING_SIGN),
    block_item("zc:cherry_hanging_sign", builtin::CHERRY_HANGING_SIGN),
    block_item("zc:jungle_hanging_sign", builtin::JUNGLE_HANGING_SIGN),
    block_item("zc:dark_oak_hanging_sign", builtin::DARK_OAK_HANGING_SIGN),
    block_item("zc:pale_oak_hanging_sign", builtin::PALE_OAK_HANGING_SIGN),
    block_item("zc:crimson_hanging_sign", builtin::CRIMSON_HANGING_SIGN),
    block_item("zc:warped_hanging_sign", builtin::WARPED_HANGING_SIGN),
    block_item("zc:mangrove_hanging_sign", builtin::MANGROVE_HANGING_SIGN),
    block_item("zc:bamboo_hanging_sign", builtin::BAMBOO_HANGING_SIGN),
    block_item("zc:oak_wall_hanging_sign", builtin::OAK_WALL_HANGING_SIGN),
    block_item(
        "zc:spruce_wall_hanging_sign",
        builtin::SPRUCE_WALL_HANGING_SIGN,
    ),
    block_item(
        "zc:birch_wall_hanging_sign",
        builtin::BIRCH_WALL_HANGING_SIGN,
    ),
    block_item(
        "zc:acacia_wall_hanging_sign",
        builtin::ACACIA_WALL_HANGING_SIGN,
    ),
    block_item(
        "zc:cherry_wall_hanging_sign",
        builtin::CHERRY_WALL_HANGING_SIGN,
    ),
    block_item(
        "zc:jungle_wall_hanging_sign",
        builtin::JUNGLE_WALL_HANGING_SIGN,
    ),
    block_item(
        "zc:dark_oak_wall_hanging_sign",
        builtin::DARK_OAK_WALL_HANGING_SIGN,
    ),
    block_item(
        "zc:pale_oak_wall_hanging_sign",
        builtin::PALE_OAK_WALL_HANGING_SIGN,
    ),
    block_item(
        "zc:mangrove_wall_hanging_sign",
        builtin::MANGROVE_WALL_HANGING_SIGN,
    ),
    block_item(
        "zc:crimson_wall_hanging_sign",
        builtin::CRIMSON_WALL_HANGING_SIGN,
    ),
    block_item(
        "zc:warped_wall_hanging_sign",
        builtin::WARPED_WALL_HANGING_SIGN,
    ),
    block_item(
        "zc:bamboo_wall_hanging_sign",
        builtin::BAMBOO_WALL_HANGING_SIGN,
    ),
    block_item("zc:oak_sign", builtin::OAK_SIGN),
    block_item("zc:spruce_sign", builtin::SPRUCE_SIGN),
    block_item("zc:birch_sign", builtin::BIRCH_SIGN),
    block_item("zc:acacia_sign", builtin::ACACIA_SIGN),
    block_item("zc:cherry_sign", builtin::CHERRY_SIGN),
    block_item("zc:jungle_sign", builtin::JUNGLE_SIGN),
    block_item("zc:dark_oak_sign", builtin::DARK_OAK_SIGN),
    block_item("zc:pale_oak_sign", builtin::PALE_OAK_SIGN),
    block_item("zc:mangrove_sign", builtin::MANGROVE_SIGN),
    block_item("zc:bamboo_sign", builtin::BAMBOO_SIGN),
    block_item("zc:oak_wall_sign", builtin::OAK_WALL_SIGN),
    block_item("zc:spruce_wall_sign", builtin::SPRUCE_WALL_SIGN),
    block_item("zc:birch_wall_sign", builtin::BIRCH_WALL_SIGN),
    block_item("zc:acacia_wall_sign", builtin::ACACIA_WALL_SIGN),
    block_item("zc:cherry_wall_sign", builtin::CHERRY_WALL_SIGN),
    block_item("zc:jungle_wall_sign", builtin::JUNGLE_WALL_SIGN),
    block_item("zc:dark_oak_wall_sign", builtin::DARK_OAK_WALL_SIGN),
    block_item("zc:pale_oak_wall_sign", builtin::PALE_OAK_WALL_SIGN),
    block_item("zc:mangrove_wall_sign", builtin::MANGROVE_WALL_SIGN),
    block_item("zc:bamboo_wall_sign", builtin::BAMBOO_WALL_SIGN),
    block_item("zc:crimson_sign", builtin::CRIMSON_SIGN),
    block_item("zc:warped_sign", builtin::WARPED_SIGN),
    block_item("zc:crimson_wall_sign", builtin::CRIMSON_WALL_SIGN),
    block_item("zc:warped_wall_sign", builtin::WARPED_WALL_SIGN),
    block_item("zc:white_candle", builtin::WHITE_CANDLE),
    block_item("zc:orange_candle", builtin::ORANGE_CANDLE),
    block_item("zc:magenta_candle", builtin::MAGENTA_CANDLE),
    block_item("zc:light_blue_candle", builtin::LIGHT_BLUE_CANDLE),
    block_item("zc:yellow_candle", builtin::YELLOW_CANDLE),
    block_item("zc:lime_candle", builtin::LIME_CANDLE),
    block_item("zc:pink_candle", builtin::PINK_CANDLE),
    block_item("zc:gray_candle", builtin::GRAY_CANDLE),
    block_item("zc:light_gray_candle", builtin::LIGHT_GRAY_CANDLE),
    block_item("zc:cyan_candle", builtin::CYAN_CANDLE),
    block_item("zc:purple_candle", builtin::PURPLE_CANDLE),
    block_item("zc:blue_candle", builtin::BLUE_CANDLE),
    block_item("zc:brown_candle", builtin::BROWN_CANDLE),
    block_item("zc:green_candle", builtin::GREEN_CANDLE),
    block_item("zc:red_candle", builtin::RED_CANDLE),
    block_item("zc:black_candle", builtin::BLACK_CANDLE),
    block_item("zc:white_banner", builtin::WHITE_BANNER),
    block_item("zc:orange_banner", builtin::ORANGE_BANNER),
    block_item("zc:magenta_banner", builtin::MAGENTA_BANNER),
    block_item("zc:light_blue_banner", builtin::LIGHT_BLUE_BANNER),
    block_item("zc:yellow_banner", builtin::YELLOW_BANNER),
    block_item("zc:lime_banner", builtin::LIME_BANNER),
    block_item("zc:pink_banner", builtin::PINK_BANNER),
    block_item("zc:gray_banner", builtin::GRAY_BANNER),
    block_item("zc:light_gray_banner", builtin::LIGHT_GRAY_BANNER),
    block_item("zc:cyan_banner", builtin::CYAN_BANNER),
    block_item("zc:purple_banner", builtin::PURPLE_BANNER),
    block_item("zc:blue_banner", builtin::BLUE_BANNER),
    block_item("zc:brown_banner", builtin::BROWN_BANNER),
    block_item("zc:green_banner", builtin::GREEN_BANNER),
    block_item("zc:red_banner", builtin::RED_BANNER),
    block_item("zc:black_banner", builtin::BLACK_BANNER),
    block_item("zc:white_wall_banner", builtin::WHITE_WALL_BANNER),
    block_item("zc:orange_wall_banner", builtin::ORANGE_WALL_BANNER),
    block_item("zc:magenta_wall_banner", builtin::MAGENTA_WALL_BANNER),
    block_item("zc:light_blue_wall_banner", builtin::LIGHT_BLUE_WALL_BANNER),
    block_item("zc:yellow_wall_banner", builtin::YELLOW_WALL_BANNER),
    block_item("zc:lime_wall_banner", builtin::LIME_WALL_BANNER),
    block_item("zc:pink_wall_banner", builtin::PINK_WALL_BANNER),
    block_item("zc:gray_wall_banner", builtin::GRAY_WALL_BANNER),
    block_item("zc:light_gray_wall_banner", builtin::LIGHT_GRAY_WALL_BANNER),
    block_item("zc:cyan_wall_banner", builtin::CYAN_WALL_BANNER),
    block_item("zc:purple_wall_banner", builtin::PURPLE_WALL_BANNER),
    block_item("zc:blue_wall_banner", builtin::BLUE_WALL_BANNER),
    block_item("zc:brown_wall_banner", builtin::BROWN_WALL_BANNER),
    block_item("zc:green_wall_banner", builtin::GREEN_WALL_BANNER),
    block_item("zc:red_wall_banner", builtin::RED_WALL_BANNER),
    block_item("zc:black_wall_banner", builtin::BLACK_WALL_BANNER),
    block_item("zc:white_shulker_box", builtin::WHITE_SHULKER_BOX),
    block_item("zc:orange_shulker_box", builtin::ORANGE_SHULKER_BOX),
    block_item("zc:magenta_shulker_box", builtin::MAGENTA_SHULKER_BOX),
    block_item("zc:light_blue_shulker_box", builtin::LIGHT_BLUE_SHULKER_BOX),
    block_item("zc:yellow_shulker_box", builtin::YELLOW_SHULKER_BOX),
    block_item("zc:lime_shulker_box", builtin::LIME_SHULKER_BOX),
    block_item("zc:pink_shulker_box", builtin::PINK_SHULKER_BOX),
    block_item("zc:gray_shulker_box", builtin::GRAY_SHULKER_BOX),
    block_item("zc:light_gray_shulker_box", builtin::LIGHT_GRAY_SHULKER_BOX),
    block_item("zc:cyan_shulker_box", builtin::CYAN_SHULKER_BOX),
    block_item("zc:purple_shulker_box", builtin::PURPLE_SHULKER_BOX),
    block_item("zc:blue_shulker_box", builtin::BLUE_SHULKER_BOX),
    block_item("zc:brown_shulker_box", builtin::BROWN_SHULKER_BOX),
    block_item("zc:green_shulker_box", builtin::GREEN_SHULKER_BOX),
    block_item("zc:red_shulker_box", builtin::RED_SHULKER_BOX),
    block_item("zc:black_shulker_box", builtin::BLACK_SHULKER_BOX),
    block_item("zc:white_bed", builtin::WHITE_BED),
    block_item("zc:orange_bed", builtin::ORANGE_BED),
    block_item("zc:magenta_bed", builtin::MAGENTA_BED),
    block_item("zc:light_blue_bed", builtin::LIGHT_BLUE_BED),
    block_item("zc:yellow_bed", builtin::YELLOW_BED),
    block_item("zc:lime_bed", builtin::LIME_BED),
    block_item("zc:pink_bed", builtin::PINK_BED),
    block_item("zc:gray_bed", builtin::GRAY_BED),
    block_item("zc:light_gray_bed", builtin::LIGHT_GRAY_BED),
    block_item("zc:cyan_bed", builtin::CYAN_BED),
    block_item("zc:purple_bed", builtin::PURPLE_BED),
    block_item("zc:blue_bed", builtin::BLUE_BED),
    block_item("zc:brown_bed", builtin::BROWN_BED),
    block_item("zc:green_bed", builtin::GREEN_BED),
    block_item("zc:red_bed", builtin::RED_BED),
    block_item("zc:black_bed", builtin::BLACK_BED),
    block_item("zc:acacia_shelf", builtin::ACACIA_SHELF),
    block_item("zc:bamboo_shelf", builtin::BAMBOO_SHELF),
    block_item("zc:birch_shelf", builtin::BIRCH_SHELF),
    block_item("zc:cherry_shelf", builtin::CHERRY_SHELF),
    block_item("zc:crimson_shelf", builtin::CRIMSON_SHELF),
    block_item("zc:dark_oak_shelf", builtin::DARK_OAK_SHELF),
    block_item("zc:jungle_shelf", builtin::JUNGLE_SHELF),
    block_item("zc:mangrove_shelf", builtin::MANGROVE_SHELF),
    block_item("zc:oak_shelf", builtin::OAK_SHELF),
    block_item("zc:pale_oak_shelf", builtin::PALE_OAK_SHELF),
    block_item("zc:spruce_shelf", builtin::SPRUCE_SHELF),
    block_item("zc:warped_shelf", builtin::WARPED_SHELF),
    block_item("zc:jack_o_lantern", builtin::JACK_O_LANTERN),
    block_item("zc:soul_lantern", builtin::SOUL_LANTERN),
    block_item("zc:copper_lantern", builtin::COPPER_LANTERN),
    block_item("zc:exposed_copper_lantern", builtin::EXPOSED_COPPER_LANTERN),
    block_item(
        "zc:weathered_copper_lantern",
        builtin::WEATHERED_COPPER_LANTERN,
    ),
    block_item(
        "zc:oxidized_copper_lantern",
        builtin::OXIDIZED_COPPER_LANTERN,
    ),
    block_item("zc:waxed_copper_lantern", builtin::WAXED_COPPER_LANTERN),
    block_item(
        "zc:waxed_exposed_copper_lantern",
        builtin::WAXED_EXPOSED_COPPER_LANTERN,
    ),
    block_item(
        "zc:waxed_weathered_copper_lantern",
        builtin::WAXED_WEATHERED_COPPER_LANTERN,
    ),
    block_item(
        "zc:waxed_oxidized_copper_lantern",
        builtin::WAXED_OXIDIZED_COPPER_LANTERN,
    ),
    block_item("zc:suspicious_sand", builtin::SUSPICIOUS_SAND),
    block_item("zc:suspicious_gravel", builtin::SUSPICIOUS_GRAVEL),
    block_item("zc:dispenser", builtin::DISPENSER),
    block_item("zc:powered_rail", builtin::POWERED_RAIL),
    block_item("zc:detector_rail", builtin::DETECTOR_RAIL),
    block_item("zc:tall_dry_grass", builtin::TALL_DRY_GRASS),
    block_item("zc:seagrass", builtin::SEAGRASS),
    block_item("zc:tall_seagrass", builtin::TALL_SEAGRASS),
    block_item("zc:moving_piston", builtin::MOVING_PISTON),
    block_item("zc:chiseled_bookshelf", builtin::CHISELED_BOOKSHELF),
    block_item("zc:wall_torch", builtin::WALL_TORCH),
    block_item("zc:fire", builtin::FIRE),
    block_item("zc:soul_fire", builtin::SOUL_FIRE),
    block_item("zc:spawner", builtin::SPAWNER),
    block_item("zc:chest", builtin::CHEST),
    block_item("zc:furnace", builtin::FURNACE),
    block_item("zc:ladder", builtin::LADDER),
    block_item("zc:rail", builtin::RAIL),
    block_item("zc:redstone_wall_torch", builtin::REDSTONE_WALL_TORCH),
    block_item("zc:snow", builtin::SNOW),
    block_item("zc:cactus_flower", builtin::CACTUS_FLOWER),
    block_item("zc:sugar_cane", builtin::SUGAR_CANE),
    block_item("zc:jukebox", builtin::JUKEBOX),
    block_item("zc:soul_torch", builtin::SOUL_TORCH),
    block_item("zc:soul_wall_torch", builtin::SOUL_WALL_TORCH),
    block_item("zc:copper_torch", builtin::COPPER_TORCH),
    block_item("zc:copper_wall_torch", builtin::COPPER_WALL_TORCH),
    block_item("zc:nether_portal", builtin::NETHER_PORTAL),
    block_item("zc:cake", builtin::CAKE),
    block_item("zc:repeater", builtin::REPEATER),
    block_item("zc:iron_bars", builtin::IRON_BARS),
    block_item("zc:copper_bars", builtin::COPPER_BARS),
    block_item("zc:exposed_copper_bars", builtin::EXPOSED_COPPER_BARS),
    block_item("zc:weathered_copper_bars", builtin::WEATHERED_COPPER_BARS),
    block_item("zc:oxidized_copper_bars", builtin::OXIDIZED_COPPER_BARS),
    block_item("zc:waxed_copper_bars", builtin::WAXED_COPPER_BARS),
    block_item(
        "zc:waxed_exposed_copper_bars",
        builtin::WAXED_EXPOSED_COPPER_BARS,
    ),
    block_item(
        "zc:waxed_weathered_copper_bars",
        builtin::WAXED_WEATHERED_COPPER_BARS,
    ),
    block_item(
        "zc:waxed_oxidized_copper_bars",
        builtin::WAXED_OXIDIZED_COPPER_BARS,
    ),
    block_item("zc:iron_chain", builtin::IRON_CHAIN),
    block_item("zc:copper_chain", builtin::COPPER_CHAIN),
    block_item("zc:exposed_copper_chain", builtin::EXPOSED_COPPER_CHAIN),
    block_item("zc:weathered_copper_chain", builtin::WEATHERED_COPPER_CHAIN),
    block_item("zc:oxidized_copper_chain", builtin::OXIDIZED_COPPER_CHAIN),
    block_item("zc:waxed_copper_chain", builtin::WAXED_COPPER_CHAIN),
    block_item(
        "zc:waxed_exposed_copper_chain",
        builtin::WAXED_EXPOSED_COPPER_CHAIN,
    ),
    block_item(
        "zc:waxed_weathered_copper_chain",
        builtin::WAXED_WEATHERED_COPPER_CHAIN,
    ),
    block_item(
        "zc:waxed_oxidized_copper_chain",
        builtin::WAXED_OXIDIZED_COPPER_CHAIN,
    ),
    block_item("zc:glass_pane", builtin::GLASS_PANE),
    block_item("zc:attached_pumpkin_stem", builtin::ATTACHED_PUMPKIN_STEM),
    block_item("zc:attached_melon_stem", builtin::ATTACHED_MELON_STEM),
    block_item("zc:pumpkin_stem", builtin::PUMPKIN_STEM),
    block_item("zc:melon_stem", builtin::MELON_STEM),
    block_item("zc:vine", builtin::VINE),
    block_item("zc:glow_lichen", builtin::GLOW_LICHEN),
    block_item("zc:resin_clump", builtin::RESIN_CLUMP),
    block_item("zc:oak_fence_gate", builtin::OAK_FENCE_GATE),
    block_item("zc:lily_pad", builtin::LILY_PAD),
    block_item("zc:nether_wart", builtin::NETHER_WART),
    block_item("zc:enchanting_table", builtin::ENCHANTING_TABLE),
    block_item("zc:brewing_stand", builtin::BREWING_STAND),
    block_item("zc:cauldron", builtin::CAULDRON),
    block_item("zc:water_cauldron", builtin::WATER_CAULDRON),
    block_item("zc:lava_cauldron", builtin::LAVA_CAULDRON),
    block_item("zc:powder_snow_cauldron", builtin::POWDER_SNOW_CAULDRON),
    block_item("zc:end_portal", builtin::END_PORTAL),
    block_item("zc:end_portal_frame", builtin::END_PORTAL_FRAME),
    block_item("zc:dragon_egg", builtin::DRAGON_EGG),
    block_item("zc:cocoa", builtin::COCOA),
    block_item("zc:ender_chest", builtin::ENDER_CHEST),
    block_item("zc:tripwire_hook", builtin::TRIPWIRE_HOOK),
    block_item("zc:tripwire", builtin::TRIPWIRE),
    block_item("zc:command_block", builtin::COMMAND_BLOCK),
    block_item("zc:beacon", builtin::BEACON),
    block_item("zc:flower_pot", builtin::FLOWER_POT),
    block_item("zc:potted_torchflower", builtin::POTTED_TORCHFLOWER),
    block_item("zc:potted_oak_sapling", builtin::POTTED_OAK_SAPLING),
    block_item("zc:potted_spruce_sapling", builtin::POTTED_SPRUCE_SAPLING),
    block_item("zc:potted_birch_sapling", builtin::POTTED_BIRCH_SAPLING),
    block_item("zc:potted_jungle_sapling", builtin::POTTED_JUNGLE_SAPLING),
    block_item("zc:potted_acacia_sapling", builtin::POTTED_ACACIA_SAPLING),
    block_item("zc:potted_cherry_sapling", builtin::POTTED_CHERRY_SAPLING),
    block_item(
        "zc:potted_dark_oak_sapling",
        builtin::POTTED_DARK_OAK_SAPLING,
    ),
    block_item(
        "zc:potted_pale_oak_sapling",
        builtin::POTTED_PALE_OAK_SAPLING,
    ),
    block_item(
        "zc:potted_mangrove_propagule",
        builtin::POTTED_MANGROVE_PROPAGULE,
    ),
    block_item("zc:potted_fern", builtin::POTTED_FERN),
    block_item("zc:potted_dandelion", builtin::POTTED_DANDELION),
    block_item(
        "zc:potted_golden_dandelion",
        builtin::POTTED_GOLDEN_DANDELION,
    ),
    block_item("zc:potted_poppy", builtin::POTTED_POPPY),
    block_item("zc:potted_blue_orchid", builtin::POTTED_BLUE_ORCHID),
    block_item("zc:potted_allium", builtin::POTTED_ALLIUM),
    block_item("zc:potted_azure_bluet", builtin::POTTED_AZURE_BLUET),
    block_item("zc:potted_red_tulip", builtin::POTTED_RED_TULIP),
    block_item("zc:potted_orange_tulip", builtin::POTTED_ORANGE_TULIP),
    block_item("zc:potted_white_tulip", builtin::POTTED_WHITE_TULIP),
    block_item("zc:potted_pink_tulip", builtin::POTTED_PINK_TULIP),
    block_item("zc:potted_oxeye_daisy", builtin::POTTED_OXEYE_DAISY),
    block_item("zc:potted_cornflower", builtin::POTTED_CORNFLOWER),
    block_item(
        "zc:potted_lily_of_the_valley",
        builtin::POTTED_LILY_OF_THE_VALLEY,
    ),
    block_item("zc:potted_wither_rose", builtin::POTTED_WITHER_ROSE),
    block_item("zc:potted_red_mushroom", builtin::POTTED_RED_MUSHROOM),
    block_item("zc:potted_brown_mushroom", builtin::POTTED_BROWN_MUSHROOM),
    block_item("zc:potted_dead_bush", builtin::POTTED_DEAD_BUSH),
    block_item("zc:potted_cactus", builtin::POTTED_CACTUS),
    block_item("zc:carrots", builtin::CARROTS),
    block_item("zc:potatoes", builtin::POTATOES),
    block_item("zc:skeleton_skull", builtin::SKELETON_SKULL),
    block_item("zc:skeleton_wall_skull", builtin::SKELETON_WALL_SKULL),
    block_item("zc:wither_skeleton_skull", builtin::WITHER_SKELETON_SKULL),
    block_item(
        "zc:wither_skeleton_wall_skull",
        builtin::WITHER_SKELETON_WALL_SKULL,
    ),
    block_item("zc:zombie_head", builtin::ZOMBIE_HEAD),
    block_item("zc:zombie_wall_head", builtin::ZOMBIE_WALL_HEAD),
    block_item("zc:player_head", builtin::PLAYER_HEAD),
    block_item("zc:player_wall_head", builtin::PLAYER_WALL_HEAD),
    block_item("zc:creeper_head", builtin::CREEPER_HEAD),
    block_item("zc:creeper_wall_head", builtin::CREEPER_WALL_HEAD),
    block_item("zc:dragon_head", builtin::DRAGON_HEAD),
    block_item("zc:dragon_wall_head", builtin::DRAGON_WALL_HEAD),
    block_item("zc:piglin_head", builtin::PIGLIN_HEAD),
    block_item("zc:piglin_wall_head", builtin::PIGLIN_WALL_HEAD),
    block_item("zc:anvil", builtin::ANVIL),
    block_item("zc:chipped_anvil", builtin::CHIPPED_ANVIL),
    block_item("zc:damaged_anvil", builtin::DAMAGED_ANVIL),
    block_item("zc:trapped_chest", builtin::TRAPPED_CHEST),
    block_item("zc:comparator", builtin::COMPARATOR),
    block_item("zc:daylight_detector", builtin::DAYLIGHT_DETECTOR),
    block_item("zc:hopper", builtin::HOPPER),
    block_item("zc:activator_rail", builtin::ACTIVATOR_RAIL),
    block_item("zc:dropper", builtin::DROPPER),
    block_item(
        "zc:white_stained_glass_pane",
        builtin::WHITE_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:orange_stained_glass_pane",
        builtin::ORANGE_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:magenta_stained_glass_pane",
        builtin::MAGENTA_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:light_blue_stained_glass_pane",
        builtin::LIGHT_BLUE_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:yellow_stained_glass_pane",
        builtin::YELLOW_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:lime_stained_glass_pane",
        builtin::LIME_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:pink_stained_glass_pane",
        builtin::PINK_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:gray_stained_glass_pane",
        builtin::GRAY_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:light_gray_stained_glass_pane",
        builtin::LIGHT_GRAY_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:cyan_stained_glass_pane",
        builtin::CYAN_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:purple_stained_glass_pane",
        builtin::PURPLE_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:blue_stained_glass_pane",
        builtin::BLUE_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:brown_stained_glass_pane",
        builtin::BROWN_STAINED_GLASS_PANE,
    ),
    block_item(
        "zc:green_stained_glass_pane",
        builtin::GREEN_STAINED_GLASS_PANE,
    ),
    block_item("zc:red_stained_glass_pane", builtin::RED_STAINED_GLASS_PANE),
    block_item(
        "zc:black_stained_glass_pane",
        builtin::BLACK_STAINED_GLASS_PANE,
    ),
    block_item("zc:barrier", builtin::BARRIER),
    block_item("zc:light", builtin::LIGHT),
    block_item("zc:sunflower", builtin::SUNFLOWER),
    block_item("zc:lilac", builtin::LILAC),
    block_item("zc:rose_bush", builtin::ROSE_BUSH),
    block_item("zc:peony", builtin::PEONY),
    block_item("zc:tall_grass", builtin::TALL_GRASS),
    block_item("zc:large_fern", builtin::LARGE_FERN),
    block_item("zc:spruce_fence_gate", builtin::SPRUCE_FENCE_GATE),
    block_item("zc:birch_fence_gate", builtin::BIRCH_FENCE_GATE),
    block_item("zc:jungle_fence_gate", builtin::JUNGLE_FENCE_GATE),
    block_item("zc:acacia_fence_gate", builtin::ACACIA_FENCE_GATE),
    block_item("zc:cherry_fence_gate", builtin::CHERRY_FENCE_GATE),
    block_item("zc:dark_oak_fence_gate", builtin::DARK_OAK_FENCE_GATE),
    block_item("zc:pale_oak_fence_gate", builtin::PALE_OAK_FENCE_GATE),
    block_item("zc:mangrove_fence_gate", builtin::MANGROVE_FENCE_GATE),
    block_item("zc:bamboo_fence_gate", builtin::BAMBOO_FENCE_GATE),
    block_item("zc:end_rod", builtin::END_ROD),
    block_item("zc:chorus_plant", builtin::CHORUS_PLANT),
    block_item("zc:chorus_flower", builtin::CHORUS_FLOWER),
    block_item("zc:torchflower_crop", builtin::TORCHFLOWER_CROP),
    block_item("zc:pitcher_crop", builtin::PITCHER_CROP),
    block_item("zc:pitcher_plant", builtin::PITCHER_PLANT),
    block_item("zc:beetroots", builtin::BEETROOTS),
    block_item("zc:dirt_path", builtin::DIRT_PATH),
    block_item("zc:end_gateway", builtin::END_GATEWAY),
    block_item(
        "zc:repeating_command_block",
        builtin::REPEATING_COMMAND_BLOCK,
    ),
    block_item("zc:chain_command_block", builtin::CHAIN_COMMAND_BLOCK),
    block_item("zc:frosted_ice", builtin::FROSTED_ICE),
    block_item("zc:structure_void", builtin::STRUCTURE_VOID),
    block_item("zc:observer", builtin::OBSERVER),
    block_item("zc:shulker_box", builtin::SHULKER_BOX),
    block_item("zc:kelp", builtin::KELP),
    block_item("zc:kelp_plant", builtin::KELP_PLANT),
    block_item("zc:turtle_egg", builtin::TURTLE_EGG),
    block_item("zc:sniffer_egg", builtin::SNIFFER_EGG),
    block_item("zc:dried_ghast", builtin::DRIED_GHAST),
    block_item("zc:dead_tube_coral", builtin::DEAD_TUBE_CORAL),
    block_item("zc:dead_brain_coral", builtin::DEAD_BRAIN_CORAL),
    block_item("zc:dead_bubble_coral", builtin::DEAD_BUBBLE_CORAL),
    block_item("zc:dead_fire_coral", builtin::DEAD_FIRE_CORAL),
    block_item("zc:dead_horn_coral", builtin::DEAD_HORN_CORAL),
    block_item("zc:tube_coral", builtin::TUBE_CORAL),
    block_item("zc:brain_coral", builtin::BRAIN_CORAL),
    block_item("zc:bubble_coral", builtin::BUBBLE_CORAL),
    block_item("zc:fire_coral", builtin::FIRE_CORAL),
    block_item("zc:horn_coral", builtin::HORN_CORAL),
    block_item("zc:dead_tube_coral_fan", builtin::DEAD_TUBE_CORAL_FAN),
    block_item("zc:dead_brain_coral_fan", builtin::DEAD_BRAIN_CORAL_FAN),
    block_item("zc:dead_bubble_coral_fan", builtin::DEAD_BUBBLE_CORAL_FAN),
    block_item("zc:dead_fire_coral_fan", builtin::DEAD_FIRE_CORAL_FAN),
    block_item("zc:dead_horn_coral_fan", builtin::DEAD_HORN_CORAL_FAN),
    block_item("zc:tube_coral_fan", builtin::TUBE_CORAL_FAN),
    block_item("zc:brain_coral_fan", builtin::BRAIN_CORAL_FAN),
    block_item("zc:bubble_coral_fan", builtin::BUBBLE_CORAL_FAN),
    block_item("zc:fire_coral_fan", builtin::FIRE_CORAL_FAN),
    block_item("zc:horn_coral_fan", builtin::HORN_CORAL_FAN),
    block_item(
        "zc:dead_tube_coral_wall_fan",
        builtin::DEAD_TUBE_CORAL_WALL_FAN,
    ),
    block_item(
        "zc:dead_brain_coral_wall_fan",
        builtin::DEAD_BRAIN_CORAL_WALL_FAN,
    ),
    block_item(
        "zc:dead_bubble_coral_wall_fan",
        builtin::DEAD_BUBBLE_CORAL_WALL_FAN,
    ),
    block_item(
        "zc:dead_fire_coral_wall_fan",
        builtin::DEAD_FIRE_CORAL_WALL_FAN,
    ),
    block_item(
        "zc:dead_horn_coral_wall_fan",
        builtin::DEAD_HORN_CORAL_WALL_FAN,
    ),
    block_item("zc:tube_coral_wall_fan", builtin::TUBE_CORAL_WALL_FAN),
    block_item("zc:brain_coral_wall_fan", builtin::BRAIN_CORAL_WALL_FAN),
    block_item("zc:bubble_coral_wall_fan", builtin::BUBBLE_CORAL_WALL_FAN),
    block_item("zc:fire_coral_wall_fan", builtin::FIRE_CORAL_WALL_FAN),
    block_item("zc:horn_coral_wall_fan", builtin::HORN_CORAL_WALL_FAN),
    block_item("zc:sea_pickle", builtin::SEA_PICKLE),
    block_item("zc:conduit", builtin::CONDUIT),
    block_item("zc:bamboo_sapling", builtin::BAMBOO_SAPLING),
    block_item("zc:bamboo", builtin::BAMBOO),
    block_item("zc:potted_bamboo", builtin::POTTED_BAMBOO),
    block_item("zc:void_air", builtin::VOID_AIR),
    block_item("zc:cave_air", builtin::CAVE_AIR),
    block_item("zc:bubble_column", builtin::BUBBLE_COLUMN),
    block_item("zc:scaffolding", builtin::SCAFFOLDING),
    block_item("zc:smoker", builtin::SMOKER),
    block_item("zc:blast_furnace", builtin::BLAST_FURNACE),
    block_item("zc:grindstone", builtin::GRINDSTONE),
    block_item("zc:lectern", builtin::LECTERN),
    block_item("zc:stonecutter", builtin::STONECUTTER),
    block_item("zc:bell", builtin::BELL),
    block_item("zc:campfire", builtin::CAMPFIRE),
    block_item("zc:soul_campfire", builtin::SOUL_CAMPFIRE),
    block_item("zc:sweet_berry_bush", builtin::SWEET_BERRY_BUSH),
    block_item("zc:warped_stem", builtin::WARPED_STEM),
    block_item("zc:stripped_warped_stem", builtin::STRIPPED_WARPED_STEM),
    block_item("zc:warped_hyphae", builtin::WARPED_HYPHAE),
    block_item("zc:stripped_warped_hyphae", builtin::STRIPPED_WARPED_HYPHAE),
    block_item("zc:warped_fungus", builtin::WARPED_FUNGUS),
    block_item("zc:warped_roots", builtin::WARPED_ROOTS),
    block_item("zc:nether_sprouts", builtin::NETHER_SPROUTS),
    block_item("zc:crimson_stem", builtin::CRIMSON_STEM),
    block_item("zc:stripped_crimson_stem", builtin::STRIPPED_CRIMSON_STEM),
    block_item("zc:crimson_hyphae", builtin::CRIMSON_HYPHAE),
    block_item(
        "zc:stripped_crimson_hyphae",
        builtin::STRIPPED_CRIMSON_HYPHAE,
    ),
    block_item("zc:crimson_fungus", builtin::CRIMSON_FUNGUS),
    block_item("zc:weeping_vines", builtin::WEEPING_VINES),
    block_item("zc:weeping_vines_plant", builtin::WEEPING_VINES_PLANT),
    block_item("zc:twisting_vines", builtin::TWISTING_VINES),
    block_item("zc:twisting_vines_plant", builtin::TWISTING_VINES_PLANT),
    block_item("zc:crimson_roots", builtin::CRIMSON_ROOTS),
    block_item("zc:crimson_fence_gate", builtin::CRIMSON_FENCE_GATE),
    block_item("zc:warped_fence_gate", builtin::WARPED_FENCE_GATE),
    block_item("zc:structure_block", builtin::STRUCTURE_BLOCK),
    block_item("zc:jigsaw", builtin::JIGSAW),
    block_item("zc:test_block", builtin::TEST_BLOCK),
    block_item("zc:test_instance_block", builtin::TEST_INSTANCE_BLOCK),
    block_item("zc:composter", builtin::COMPOSTER),
    block_item("zc:bee_nest", builtin::BEE_NEST),
    block_item("zc:beehive", builtin::BEEHIVE),
    block_item("zc:respawn_anchor", builtin::RESPAWN_ANCHOR),
    block_item("zc:potted_crimson_fungus", builtin::POTTED_CRIMSON_FUNGUS),
    block_item("zc:potted_warped_fungus", builtin::POTTED_WARPED_FUNGUS),
    block_item("zc:potted_crimson_roots", builtin::POTTED_CRIMSON_ROOTS),
    block_item("zc:potted_warped_roots", builtin::POTTED_WARPED_ROOTS),
    block_item(
        "zc:chiseled_polished_blackstone",
        builtin::CHISELED_POLISHED_BLACKSTONE,
    ),
    block_item("zc:candle", builtin::CANDLE),
    block_item("zc:candle_cake", builtin::CANDLE_CAKE),
    block_item("zc:white_candle_cake", builtin::WHITE_CANDLE_CAKE),
    block_item("zc:orange_candle_cake", builtin::ORANGE_CANDLE_CAKE),
    block_item("zc:magenta_candle_cake", builtin::MAGENTA_CANDLE_CAKE),
    block_item("zc:light_blue_candle_cake", builtin::LIGHT_BLUE_CANDLE_CAKE),
    block_item("zc:yellow_candle_cake", builtin::YELLOW_CANDLE_CAKE),
    block_item("zc:lime_candle_cake", builtin::LIME_CANDLE_CAKE),
    block_item("zc:pink_candle_cake", builtin::PINK_CANDLE_CAKE),
    block_item("zc:gray_candle_cake", builtin::GRAY_CANDLE_CAKE),
    block_item("zc:light_gray_candle_cake", builtin::LIGHT_GRAY_CANDLE_CAKE),
    block_item("zc:cyan_candle_cake", builtin::CYAN_CANDLE_CAKE),
    block_item("zc:purple_candle_cake", builtin::PURPLE_CANDLE_CAKE),
    block_item("zc:blue_candle_cake", builtin::BLUE_CANDLE_CAKE),
    block_item("zc:brown_candle_cake", builtin::BROWN_CANDLE_CAKE),
    block_item("zc:green_candle_cake", builtin::GREEN_CANDLE_CAKE),
    block_item("zc:red_candle_cake", builtin::RED_CANDLE_CAKE),
    block_item("zc:black_candle_cake", builtin::BLACK_CANDLE_CAKE),
    block_item("zc:amethyst_cluster", builtin::AMETHYST_CLUSTER),
    block_item("zc:large_amethyst_bud", builtin::LARGE_AMETHYST_BUD),
    block_item("zc:medium_amethyst_bud", builtin::MEDIUM_AMETHYST_BUD),
    block_item("zc:small_amethyst_bud", builtin::SMALL_AMETHYST_BUD),
    block_item("zc:tinted_glass", builtin::TINTED_GLASS),
    block_item("zc:sculk_sensor", builtin::SCULK_SENSOR),
    block_item(
        "zc:calibrated_sculk_sensor",
        builtin::CALIBRATED_SCULK_SENSOR,
    ),
    block_item("zc:sculk_vein", builtin::SCULK_VEIN),
    block_item("zc:sculk_catalyst", builtin::SCULK_CATALYST),
    block_item("zc:sculk_shrieker", builtin::SCULK_SHRIEKER),
    block_item("zc:copper_bulb", builtin::COPPER_BULB),
    block_item("zc:exposed_copper_bulb", builtin::EXPOSED_COPPER_BULB),
    block_item("zc:weathered_copper_bulb", builtin::WEATHERED_COPPER_BULB),
    block_item("zc:oxidized_copper_bulb", builtin::OXIDIZED_COPPER_BULB),
    block_item("zc:waxed_copper_bulb", builtin::WAXED_COPPER_BULB),
    block_item(
        "zc:waxed_exposed_copper_bulb",
        builtin::WAXED_EXPOSED_COPPER_BULB,
    ),
    block_item(
        "zc:waxed_weathered_copper_bulb",
        builtin::WAXED_WEATHERED_COPPER_BULB,
    ),
    block_item(
        "zc:waxed_oxidized_copper_bulb",
        builtin::WAXED_OXIDIZED_COPPER_BULB,
    ),
    block_item("zc:copper_chest", builtin::COPPER_CHEST),
    block_item("zc:exposed_copper_chest", builtin::EXPOSED_COPPER_CHEST),
    block_item("zc:weathered_copper_chest", builtin::WEATHERED_COPPER_CHEST),
    block_item("zc:oxidized_copper_chest", builtin::OXIDIZED_COPPER_CHEST),
    block_item("zc:waxed_copper_chest", builtin::WAXED_COPPER_CHEST),
    block_item(
        "zc:waxed_exposed_copper_chest",
        builtin::WAXED_EXPOSED_COPPER_CHEST,
    ),
    block_item(
        "zc:waxed_weathered_copper_chest",
        builtin::WAXED_WEATHERED_COPPER_CHEST,
    ),
    block_item(
        "zc:waxed_oxidized_copper_chest",
        builtin::WAXED_OXIDIZED_COPPER_CHEST,
    ),
    block_item("zc:copper_golem_statue", builtin::COPPER_GOLEM_STATUE),
    block_item(
        "zc:exposed_copper_golem_statue",
        builtin::EXPOSED_COPPER_GOLEM_STATUE,
    ),
    block_item(
        "zc:weathered_copper_golem_statue",
        builtin::WEATHERED_COPPER_GOLEM_STATUE,
    ),
    block_item(
        "zc:oxidized_copper_golem_statue",
        builtin::OXIDIZED_COPPER_GOLEM_STATUE,
    ),
    block_item(
        "zc:waxed_copper_golem_statue",
        builtin::WAXED_COPPER_GOLEM_STATUE,
    ),
    block_item(
        "zc:waxed_exposed_copper_golem_statue",
        builtin::WAXED_EXPOSED_COPPER_GOLEM_STATUE,
    ),
    block_item(
        "zc:waxed_weathered_copper_golem_statue",
        builtin::WAXED_WEATHERED_COPPER_GOLEM_STATUE,
    ),
    block_item(
        "zc:waxed_oxidized_copper_golem_statue",
        builtin::WAXED_OXIDIZED_COPPER_GOLEM_STATUE,
    ),
    block_item("zc:lightning_rod", builtin::LIGHTNING_ROD),
    block_item("zc:exposed_lightning_rod", builtin::EXPOSED_LIGHTNING_ROD),
    block_item(
        "zc:weathered_lightning_rod",
        builtin::WEATHERED_LIGHTNING_ROD,
    ),
    block_item("zc:oxidized_lightning_rod", builtin::OXIDIZED_LIGHTNING_ROD),
    block_item("zc:waxed_lightning_rod", builtin::WAXED_LIGHTNING_ROD),
    block_item(
        "zc:waxed_exposed_lightning_rod",
        builtin::WAXED_EXPOSED_LIGHTNING_ROD,
    ),
    block_item(
        "zc:waxed_weathered_lightning_rod",
        builtin::WAXED_WEATHERED_LIGHTNING_ROD,
    ),
    block_item(
        "zc:waxed_oxidized_lightning_rod",
        builtin::WAXED_OXIDIZED_LIGHTNING_ROD,
    ),
    block_item("zc:pointed_dripstone", builtin::POINTED_DRIPSTONE),
    block_item("zc:cave_vines", builtin::CAVE_VINES),
    block_item("zc:cave_vines_plant", builtin::CAVE_VINES_PLANT),
    block_item("zc:spore_blossom", builtin::SPORE_BLOSSOM),
    block_item("zc:moss_carpet", builtin::MOSS_CARPET),
    block_item("zc:pink_petals", builtin::PINK_PETALS),
    block_item("zc:wildflowers", builtin::WILDFLOWERS),
    block_item("zc:leaf_litter", builtin::LEAF_LITTER),
    block_item("zc:big_dripleaf", builtin::BIG_DRIPLEAF),
    block_item("zc:big_dripleaf_stem", builtin::BIG_DRIPLEAF_STEM),
    block_item("zc:small_dripleaf", builtin::SMALL_DRIPLEAF),
    block_item("zc:hanging_roots", builtin::HANGING_ROOTS),
    block_item("zc:potted_azalea_bush", builtin::POTTED_AZALEA_BUSH),
    block_item(
        "zc:potted_flowering_azalea_bush",
        builtin::POTTED_FLOWERING_AZALEA_BUSH,
    ),
    block_item("zc:frogspawn", builtin::FROGSPAWN),
    block_item("zc:decorated_pot", builtin::DECORATED_POT),
    block_item("zc:crafter", builtin::CRAFTER),
    block_item("zc:trial_spawner", builtin::TRIAL_SPAWNER),
    block_item("zc:vault", builtin::VAULT),
    block_item("zc:heavy_core", builtin::HEAVY_CORE),
    block_item("zc:pale_moss_carpet", builtin::PALE_MOSS_CARPET),
    block_item("zc:pale_hanging_moss", builtin::PALE_HANGING_MOSS),
    block_item("zc:open_eyeblossom", builtin::OPEN_EYEBLOSSOM),
    block_item("zc:closed_eyeblossom", builtin::CLOSED_EYEBLOSSOM),
    block_item("zc:potted_open_eyeblossom", builtin::POTTED_OPEN_EYEBLOSSOM),
    block_item(
        "zc:potted_closed_eyeblossom",
        builtin::POTTED_CLOSED_EYEBLOSSOM,
    ),
    block_item("zc:firefly_bush", builtin::FIREFLY_BUSH),
    // Wave A: all remaining Minecraft 26.1 items (append-only).
    weapon("zc:wooden_sword", 4.0, 59, 1.6),
    weapon("zc:stone_sword", 5.0, 131, 1.6),
    weapon("zc:copper_sword", 5.5, 190, 1.6),
    weapon("zc:iron_sword", 6.0, 250, 1.6),
    weapon("zc:golden_sword", 4.0, 32, 1.6),
    weapon("zc:diamond_sword", 7.0, 1561, 1.6),
    weapon("zc:netherite_sword", 8.0, 2031, 1.6),
    weapon("zc:trident", 9.0, 250, 1.1),
    weapon("zc:mace", 6.0, 500, 0.6),
    tool(
        "zc:copper_pickaxe",
        ToolTag::Pickaxe,
        ToolTier::Stone,
        5.0,
        190,
    ),
    tool("zc:copper_axe", ToolTag::Axe, ToolTier::Stone, 5.0, 190),
    tool(
        "zc:copper_shovel",
        ToolTag::Shovel,
        ToolTier::Stone,
        5.0,
        190,
    ),
    tool("zc:copper_hoe", ToolTag::Hoe, ToolTier::Stone, 5.0, 190),
    tool(
        "zc:netherite_pickaxe",
        ToolTag::Pickaxe,
        ToolTier::Netherite,
        9.0,
        2031,
    ),
    tool(
        "zc:netherite_axe",
        ToolTag::Axe,
        ToolTier::Netherite,
        9.0,
        2031,
    ),
    tool(
        "zc:netherite_shovel",
        ToolTag::Shovel,
        ToolTier::Netherite,
        9.0,
        2031,
    ),
    tool(
        "zc:netherite_hoe",
        ToolTag::Hoe,
        ToolTier::Netherite,
        9.0,
        2031,
    ),
    ranged("zc:bow", RangedKind::Bow, 384),
    ranged("zc:crossbow", RangedKind::Crossbow, 465),
    ranged("zc:fishing_rod", RangedKind::FishingRod, 64),
    equipment("zc:shield", EquipmentKind::Shield, 336),
    equipment("zc:elytra", EquipmentKind::Elytra, 432),
    equipment("zc:flint_and_steel", EquipmentKind::FlintAndSteel, 64),
    equipment("zc:brush", EquipmentKind::Brush, 64),
    equipment("zc:spyglass", EquipmentKind::Spyglass, 1),
    equipment("zc:carrot_on_a_stick", EquipmentKind::CarrotOnAStick, 25),
    equipment(
        "zc:warped_fungus_on_a_stick",
        EquipmentKind::WarpedFungusOnAStick,
        100,
    ),
    armor("zc:leather_helmet", ArmorSlot::Helmet, 1, 0.0, 0.0, 55),
    armor(
        "zc:leather_chestplate",
        ArmorSlot::Chestplate,
        3,
        0.0,
        0.0,
        80,
    ),
    armor("zc:leather_leggings", ArmorSlot::Leggings, 2, 0.0, 0.0, 75),
    armor("zc:leather_boots", ArmorSlot::Boots, 1, 0.0, 0.0, 65),
    armor("zc:chainmail_helmet", ArmorSlot::Helmet, 2, 0.0, 0.0, 165),
    armor(
        "zc:chainmail_chestplate",
        ArmorSlot::Chestplate,
        5,
        0.0,
        0.0,
        240,
    ),
    armor(
        "zc:chainmail_leggings",
        ArmorSlot::Leggings,
        4,
        0.0,
        0.0,
        225,
    ),
    armor("zc:chainmail_boots", ArmorSlot::Boots, 1, 0.0, 0.0, 195),
    armor("zc:copper_helmet", ArmorSlot::Helmet, 2, 0.0, 0.0, 121),
    armor(
        "zc:copper_chestplate",
        ArmorSlot::Chestplate,
        4,
        0.0,
        0.0,
        176,
    ),
    armor("zc:copper_leggings", ArmorSlot::Leggings, 3, 0.0, 0.0, 165),
    armor("zc:copper_boots", ArmorSlot::Boots, 1, 0.0, 0.0, 143),
    armor("zc:iron_helmet", ArmorSlot::Helmet, 2, 0.0, 0.0, 165),
    armor(
        "zc:iron_chestplate",
        ArmorSlot::Chestplate,
        6,
        0.0,
        0.0,
        240,
    ),
    armor("zc:iron_leggings", ArmorSlot::Leggings, 5, 0.0, 0.0, 225),
    armor("zc:iron_boots", ArmorSlot::Boots, 2, 0.0, 0.0, 195),
    armor("zc:golden_helmet", ArmorSlot::Helmet, 2, 0.0, 0.0, 77),
    armor(
        "zc:golden_chestplate",
        ArmorSlot::Chestplate,
        5,
        0.0,
        0.0,
        112,
    ),
    armor("zc:golden_leggings", ArmorSlot::Leggings, 3, 0.0, 0.0, 105),
    armor("zc:golden_boots", ArmorSlot::Boots, 1, 0.0, 0.0, 91),
    armor("zc:diamond_helmet", ArmorSlot::Helmet, 3, 2.0, 0.0, 363),
    armor(
        "zc:diamond_chestplate",
        ArmorSlot::Chestplate,
        8,
        2.0,
        0.0,
        528,
    ),
    armor("zc:diamond_leggings", ArmorSlot::Leggings, 6, 2.0, 0.0, 495),
    armor("zc:diamond_boots", ArmorSlot::Boots, 3, 2.0, 0.0, 429),
    armor("zc:netherite_helmet", ArmorSlot::Helmet, 3, 3.0, 0.1, 407),
    armor(
        "zc:netherite_chestplate",
        ArmorSlot::Chestplate,
        8,
        3.0,
        0.1,
        592,
    ),
    armor(
        "zc:netherite_leggings",
        ArmorSlot::Leggings,
        6,
        3.0,
        0.1,
        555,
    ),
    armor("zc:netherite_boots", ArmorSlot::Boots, 3, 3.0, 0.1, 481),
    armor("zc:turtle_helmet", ArmorSlot::Helmet, 2, 0.0, 0.0, 275),
    food("zc:golden_apple", 64, 4, 9.6, true, 32),
    food("zc:enchanted_golden_apple", 64, 4, 9.6, true, 32),
    food("zc:mushroom_stew", 1, 6, 7.2, false, 32),
    food("zc:beetroot_soup", 1, 6, 7.2, false, 32),
    food("zc:rabbit_stew", 1, 10, 12.0, false, 32),
    food("zc:suspicious_stew", 1, 6, 7.2, true, 32),
    food("zc:porkchop", 64, 3, 1.8, false, 32),
    food("zc:cooked_porkchop", 64, 8, 12.8, false, 32),
    food("zc:beef", 64, 3, 1.8, false, 32),
    food("zc:cooked_beef", 64, 8, 12.8, false, 32),
    food("zc:chicken", 64, 2, 1.2, false, 32),
    food("zc:cooked_chicken", 64, 6, 7.2, false, 32),
    food("zc:mutton", 64, 2, 1.2, false, 32),
    food("zc:cooked_mutton", 64, 6, 9.6, false, 32),
    food("zc:rabbit", 64, 3, 1.8, false, 32),
    food("zc:cooked_rabbit", 64, 5, 6.0, false, 32),
    food("zc:cod", 64, 2, 0.4, false, 32),
    food("zc:cooked_cod", 64, 5, 6.0, false, 32),
    food("zc:salmon", 64, 2, 0.4, false, 32),
    food("zc:cooked_salmon", 64, 6, 9.6, false, 32),
    food("zc:tropical_fish", 64, 1, 0.2, false, 32),
    food("zc:pufferfish", 64, 1, 0.2, false, 32),
    food("zc:carrot", 64, 3, 3.6, false, 32),
    food("zc:golden_carrot", 64, 6, 14.4, false, 32),
    food("zc:potato", 64, 1, 0.6, false, 32),
    food("zc:baked_potato", 64, 5, 6.0, false, 32),
    food("zc:poisonous_potato", 64, 2, 1.2, false, 32),
    food("zc:beetroot", 64, 1, 1.2, false, 32),
    food("zc:cookie", 64, 2, 0.4, false, 32),
    food("zc:pumpkin_pie", 64, 8, 4.8, false, 32),
    food("zc:rotten_flesh", 64, 4, 0.8, false, 32),
    food("zc:spider_eye", 64, 2, 3.2, false, 32),
    food("zc:chorus_fruit", 64, 4, 2.4, true, 32),
    food("zc:dried_kelp", 64, 1, 0.6, false, 16),
    food("zc:sweet_berries", 64, 2, 0.4, false, 32),
    food("zc:glow_berries", 64, 2, 0.4, false, 32),
    food("zc:honey_bottle", 16, 6, 1.2, true, 40),
    bucket_item("zc:bucket", 16, BucketContents::Empty, 0),
    bucket_item("zc:water_bucket", 1, BucketContents::Water, 0),
    bucket_item("zc:lava_bucket", 1, BucketContents::Lava, 20000),
    bucket_item("zc:milk_bucket", 1, BucketContents::Milk, 0),
    bucket_item("zc:powder_snow_bucket", 1, BucketContents::PowderSnow, 0),
    bucket_item(
        "zc:axolotl_bucket",
        1,
        BucketContents::AquaticMob("zc:axolotl"),
        0,
    ),
    bucket_item("zc:cod_bucket", 1, BucketContents::AquaticMob("zc:cod"), 0),
    bucket_item(
        "zc:pufferfish_bucket",
        1,
        BucketContents::AquaticMob("zc:pufferfish"),
        0,
    ),
    bucket_item(
        "zc:salmon_bucket",
        1,
        BucketContents::AquaticMob("zc:salmon"),
        0,
    ),
    bucket_item(
        "zc:tadpole_bucket",
        1,
        BucketContents::AquaticMob("zc:tadpole"),
        0,
    ),
    bucket_item(
        "zc:tropical_fish_bucket",
        1,
        BucketContents::AquaticMob("zc:tropical_fish"),
        0,
    ),
    potion_item("zc:potion", 1, PotionForm::Drinkable),
    potion_item("zc:splash_potion", 1, PotionForm::Splash),
    potion_item("zc:lingering_potion", 1, PotionForm::Lingering),
    potion_item("zc:tipped_arrow", 64, PotionForm::TippedArrow),
    potion_item("zc:experience_bottle", 64, PotionForm::Experience),
    potion_item("zc:ominous_bottle", 64, PotionForm::Ominous),
    material_stack("zc:ender_pearl", 16),
    material_stack("zc:snowball", 16),
    material_stack("zc:egg", 16),
    material_stack("zc:blue_egg", 16),
    material_stack("zc:brown_egg", 16),
    material_stack("zc:armor_stand", 16),
    material_stack("zc:totem_of_undying", 1),
    material_stack("zc:goat_horn", 1),
    material_stack("zc:saddle", 1),
    material_stack("zc:wolf_armor", 1),
    material_stack("zc:leather_horse_armor", 1),
    material_stack("zc:copper_horse_armor", 1),
    material_stack("zc:iron_horse_armor", 1),
    material_stack("zc:golden_horse_armor", 1),
    material_stack("zc:diamond_horse_armor", 1),
    material_stack("zc:writable_book", 1),
    material_stack("zc:written_book", 16),
    material_stack("zc:enchanted_book", 1),
    material_stack("zc:knowledge_book", 1),
    material_stack("zc:debug_stick", 1),
    material_stack("zc:bundle", 1),
    material_stack("zc:white_bundle", 1),
    material_stack("zc:white_harness", 1),
    material("zc:white_dye"),
    material_stack("zc:orange_bundle", 1),
    material_stack("zc:orange_harness", 1),
    material("zc:orange_dye"),
    material_stack("zc:magenta_bundle", 1),
    material_stack("zc:magenta_harness", 1),
    material("zc:magenta_dye"),
    material_stack("zc:light_blue_bundle", 1),
    material_stack("zc:light_blue_harness", 1),
    material("zc:light_blue_dye"),
    material_stack("zc:yellow_bundle", 1),
    material_stack("zc:yellow_harness", 1),
    material_stack("zc:lime_bundle", 1),
    material_stack("zc:lime_harness", 1),
    material("zc:lime_dye"),
    material_stack("zc:pink_bundle", 1),
    material_stack("zc:pink_harness", 1),
    material("zc:pink_dye"),
    material_stack("zc:gray_bundle", 1),
    material_stack("zc:gray_harness", 1),
    material("zc:gray_dye"),
    material_stack("zc:light_gray_bundle", 1),
    material_stack("zc:light_gray_harness", 1),
    material("zc:light_gray_dye"),
    material_stack("zc:cyan_bundle", 1),
    material_stack("zc:cyan_harness", 1),
    material("zc:cyan_dye"),
    material_stack("zc:purple_bundle", 1),
    material_stack("zc:purple_harness", 1),
    material("zc:purple_dye"),
    material_stack("zc:blue_bundle", 1),
    material_stack("zc:blue_harness", 1),
    material("zc:blue_dye"),
    material_stack("zc:brown_bundle", 1),
    material_stack("zc:brown_harness", 1),
    material("zc:brown_dye"),
    material_stack("zc:green_bundle", 1),
    material_stack("zc:green_harness", 1),
    material("zc:green_dye"),
    material_stack("zc:red_bundle", 1),
    material_stack("zc:red_harness", 1),
    material_stack("zc:black_bundle", 1),
    material_stack("zc:black_harness", 1),
    material("zc:black_dye"),
    material_stack("zc:minecart", 1),
    material_stack("zc:chest_minecart", 1),
    material_stack("zc:furnace_minecart", 1),
    material_stack("zc:tnt_minecart", 1),
    material_stack("zc:hopper_minecart", 1),
    material_stack("zc:command_block_minecart", 1),
    material_stack("zc:oak_boat", 1),
    material_stack("zc:oak_chest_boat", 1),
    material_stack("zc:spruce_boat", 1),
    material_stack("zc:spruce_chest_boat", 1),
    material_stack("zc:birch_boat", 1),
    material_stack("zc:birch_chest_boat", 1),
    material_stack("zc:jungle_boat", 1),
    material_stack("zc:jungle_chest_boat", 1),
    material_stack("zc:acacia_boat", 1),
    material_stack("zc:acacia_chest_boat", 1),
    material_stack("zc:dark_oak_boat", 1),
    material_stack("zc:dark_oak_chest_boat", 1),
    material_stack("zc:mangrove_boat", 1),
    material_stack("zc:mangrove_chest_boat", 1),
    material_stack("zc:cherry_boat", 1),
    material_stack("zc:cherry_chest_boat", 1),
    material_stack("zc:pale_oak_boat", 1),
    material_stack("zc:pale_oak_chest_boat", 1),
    material_stack("zc:bamboo_raft", 1),
    material_stack("zc:bamboo_chest_raft", 1),
    material_stack("zc:music_disc_13", 1),
    material_stack("zc:music_disc_cat", 1),
    material_stack("zc:music_disc_blocks", 1),
    material_stack("zc:music_disc_chirp", 1),
    material_stack("zc:music_disc_far", 1),
    material_stack("zc:music_disc_mall", 1),
    material_stack("zc:music_disc_mellohi", 1),
    material_stack("zc:music_disc_stal", 1),
    material_stack("zc:music_disc_strad", 1),
    material_stack("zc:music_disc_ward", 1),
    material_stack("zc:music_disc_11", 1),
    material_stack("zc:music_disc_wait", 1),
    material_stack("zc:music_disc_otherside", 1),
    material_stack("zc:music_disc_5", 1),
    material_stack("zc:music_disc_pigstep", 1),
    material_stack("zc:music_disc_relic", 1),
    material_stack("zc:music_disc_creator", 1),
    material_stack("zc:music_disc_creator_music_box", 1),
    material_stack("zc:music_disc_precipice", 1),
    material_stack("zc:music_disc_tears", 1),
    material_stack("zc:music_disc_lava_chicken", 1),
    material_stack("zc:flower_banner_pattern", 1),
    material_stack("zc:creeper_banner_pattern", 1),
    material_stack("zc:skull_banner_pattern", 1),
    material_stack("zc:mojang_banner_pattern", 1),
    material_stack("zc:globe_banner_pattern", 1),
    material_stack("zc:piglin_banner_pattern", 1),
    material_stack("zc:flow_banner_pattern", 1),
    material_stack("zc:guster_banner_pattern", 1),
    material_stack("zc:field_masoned_banner_pattern", 1),
    material_stack("zc:bordure_indented_banner_pattern", 1),
    material("zc:netherite_upgrade_smithing_template"),
    material("zc:ward_armor_trim_smithing_template"),
    material("zc:spire_armor_trim_smithing_template"),
    material("zc:coast_armor_trim_smithing_template"),
    material("zc:eye_armor_trim_smithing_template"),
    material("zc:dune_armor_trim_smithing_template"),
    material("zc:wild_armor_trim_smithing_template"),
    material("zc:rib_armor_trim_smithing_template"),
    material("zc:tide_armor_trim_smithing_template"),
    material("zc:sentry_armor_trim_smithing_template"),
    material("zc:vex_armor_trim_smithing_template"),
    material("zc:snout_armor_trim_smithing_template"),
    material("zc:wayfinder_armor_trim_smithing_template"),
    material("zc:shaper_armor_trim_smithing_template"),
    material("zc:silence_armor_trim_smithing_template"),
    material("zc:raiser_armor_trim_smithing_template"),
    material("zc:host_armor_trim_smithing_template"),
    material("zc:flow_armor_trim_smithing_template"),
    material("zc:bolt_armor_trim_smithing_template"),
    material("zc:angler_pottery_sherd"),
    material("zc:archer_pottery_sherd"),
    material("zc:arms_up_pottery_sherd"),
    material("zc:blade_pottery_sherd"),
    material("zc:brewer_pottery_sherd"),
    material("zc:burn_pottery_sherd"),
    material("zc:danger_pottery_sherd"),
    material("zc:explorer_pottery_sherd"),
    material("zc:flow_pottery_sherd"),
    material("zc:friend_pottery_sherd"),
    material("zc:guster_pottery_sherd"),
    material("zc:heart_pottery_sherd"),
    material("zc:heartbreak_pottery_sherd"),
    material("zc:howl_pottery_sherd"),
    material("zc:miner_pottery_sherd"),
    material("zc:mourner_pottery_sherd"),
    material("zc:plenty_pottery_sherd"),
    material("zc:prize_pottery_sherd"),
    material("zc:scrape_pottery_sherd"),
    material("zc:sheaf_pottery_sherd"),
    material("zc:shelter_pottery_sherd"),
    material("zc:skull_pottery_sherd"),
    material("zc:snort_pottery_sherd"),
    fuel_material("zc:charcoal", 1600),
    material("zc:copper_ingot"),
    material("zc:copper_nugget"),
    material("zc:iron_nugget"),
    material("zc:netherite_scrap"),
    material("zc:netherite_ingot"),
    material("zc:amethyst_shard"),
    material("zc:prismarine_shard"),
    material("zc:prismarine_crystals"),
    material("zc:nether_brick"),
    material("zc:resin_brick"),
    material("zc:nether_star"),
    material("zc:heart_of_the_sea"),
    material("zc:nautilus_shell"),
    material("zc:echo_shard"),
    material("zc:disc_fragment_5"),
    material("zc:turtle_scute"),
    material("zc:armadillo_scute"),
    material("zc:shulker_shell"),
    material("zc:popped_chorus_fruit"),
    material("zc:arrow"),
    material("zc:spectral_arrow"),
    material("zc:ender_eye"),
    material("zc:fire_charge"),
    material("zc:wind_charge"),
    material("zc:firework_rocket"),
    material("zc:firework_star"),
    material("zc:compass"),
    material("zc:recovery_compass"),
    material("zc:clock"),
    material("zc:map"),
    material("zc:filled_map"),
    material("zc:lead"),
    material("zc:name_tag"),
    material("zc:glass_bottle"),
    material("zc:bowl"),
    material("zc:dragon_breath"),
    material("zc:fermented_spider_eye"),
    material("zc:glistering_melon_slice"),
    material("zc:blaze_powder"),
    material("zc:magma_cream"),
    material("zc:ghast_tear"),
    material("zc:rabbit_foot"),
    material("zc:phantom_membrane"),
    material("zc:sugar"),
    material("zc:feather"),
    material("zc:gunpowder"),
    material("zc:bone"),
    material("zc:slime_ball"),
    material("zc:ink_sac"),
    material("zc:glow_ink_sac"),
    material("zc:cocoa_beans"),
    material("zc:rabbit_hide"),
    material("zc:breeze_rod"),
    material("zc:trial_key"),
    material("zc:ominous_trial_key"),
    material("zc:pumpkin_seeds"),
    material("zc:melon_seeds"),
    material("zc:beetroot_seeds"),
    material("zc:torchflower_seeds"),
    material("zc:pitcher_pod"),
    material("zc:item_frame"),
    material("zc:glow_item_frame"),
    material("zc:painting"),
    material("zc:end_crystal"),
    fuel_material("zc:blaze_rod", 2400),
    spawn_egg("zc:allay_spawn_egg", "zc:allay"),
    spawn_egg("zc:armadillo_spawn_egg", "zc:armadillo"),
    spawn_egg("zc:axolotl_spawn_egg", "zc:axolotl"),
    spawn_egg("zc:bat_spawn_egg", "zc:bat"),
    spawn_egg("zc:bee_spawn_egg", "zc:bee"),
    spawn_egg("zc:blaze_spawn_egg", "zc:blaze"),
    spawn_egg("zc:bogged_spawn_egg", "zc:bogged"),
    spawn_egg("zc:breeze_spawn_egg", "zc:breeze"),
    spawn_egg("zc:camel_spawn_egg", "zc:camel"),
    spawn_egg("zc:cat_spawn_egg", "zc:cat"),
    spawn_egg("zc:cave_spider_spawn_egg", "zc:cave_spider"),
    spawn_egg("zc:chicken_spawn_egg", "zc:chicken"),
    spawn_egg("zc:cod_spawn_egg", "zc:cod"),
    spawn_egg("zc:copper_golem_spawn_egg", "zc:copper_golem"),
    spawn_egg("zc:cow_spawn_egg", "zc:cow"),
    spawn_egg("zc:creaking_spawn_egg", "zc:creaking"),
    spawn_egg("zc:creeper_spawn_egg", "zc:creeper"),
    spawn_egg("zc:dolphin_spawn_egg", "zc:dolphin"),
    spawn_egg("zc:donkey_spawn_egg", "zc:donkey"),
    spawn_egg("zc:drowned_spawn_egg", "zc:drowned"),
    spawn_egg("zc:elder_guardian_spawn_egg", "zc:elder_guardian"),
    spawn_egg("zc:ender_dragon_spawn_egg", "zc:ender_dragon"),
    spawn_egg("zc:enderman_spawn_egg", "zc:enderman"),
    spawn_egg("zc:endermite_spawn_egg", "zc:endermite"),
    spawn_egg("zc:evoker_spawn_egg", "zc:evoker"),
    spawn_egg("zc:fox_spawn_egg", "zc:fox"),
    spawn_egg("zc:frog_spawn_egg", "zc:frog"),
    spawn_egg("zc:ghast_spawn_egg", "zc:ghast"),
    spawn_egg("zc:glow_squid_spawn_egg", "zc:glow_squid"),
    spawn_egg("zc:goat_spawn_egg", "zc:goat"),
    spawn_egg("zc:guardian_spawn_egg", "zc:guardian"),
    spawn_egg("zc:happy_ghast_spawn_egg", "zc:happy_ghast"),
    spawn_egg("zc:hoglin_spawn_egg", "zc:hoglin"),
    spawn_egg("zc:horse_spawn_egg", "zc:horse"),
    spawn_egg("zc:husk_spawn_egg", "zc:husk"),
    spawn_egg("zc:iron_golem_spawn_egg", "zc:iron_golem"),
    spawn_egg("zc:llama_spawn_egg", "zc:llama"),
    spawn_egg("zc:magma_cube_spawn_egg", "zc:magma_cube"),
    spawn_egg("zc:mooshroom_spawn_egg", "zc:mooshroom"),
    spawn_egg("zc:mule_spawn_egg", "zc:mule"),
    spawn_egg("zc:ocelot_spawn_egg", "zc:ocelot"),
    spawn_egg("zc:panda_spawn_egg", "zc:panda"),
    spawn_egg("zc:parrot_spawn_egg", "zc:parrot"),
    spawn_egg("zc:phantom_spawn_egg", "zc:phantom"),
    spawn_egg("zc:pig_spawn_egg", "zc:pig"),
    spawn_egg("zc:piglin_spawn_egg", "zc:piglin"),
    spawn_egg("zc:piglin_brute_spawn_egg", "zc:piglin_brute"),
    spawn_egg("zc:pillager_spawn_egg", "zc:pillager"),
    spawn_egg("zc:polar_bear_spawn_egg", "zc:polar_bear"),
    spawn_egg("zc:pufferfish_spawn_egg", "zc:pufferfish"),
    spawn_egg("zc:rabbit_spawn_egg", "zc:rabbit"),
    spawn_egg("zc:ravager_spawn_egg", "zc:ravager"),
    spawn_egg("zc:salmon_spawn_egg", "zc:salmon"),
    spawn_egg("zc:sheep_spawn_egg", "zc:sheep"),
    spawn_egg("zc:shulker_spawn_egg", "zc:shulker"),
    spawn_egg("zc:silverfish_spawn_egg", "zc:silverfish"),
    spawn_egg("zc:skeleton_spawn_egg", "zc:skeleton"),
    spawn_egg("zc:skeleton_horse_spawn_egg", "zc:skeleton_horse"),
    spawn_egg("zc:slime_spawn_egg", "zc:slime"),
    spawn_egg("zc:sniffer_spawn_egg", "zc:sniffer"),
    spawn_egg("zc:snow_golem_spawn_egg", "zc:snow_golem"),
    spawn_egg("zc:spider_spawn_egg", "zc:spider"),
    spawn_egg("zc:squid_spawn_egg", "zc:squid"),
    spawn_egg("zc:stray_spawn_egg", "zc:stray"),
    spawn_egg("zc:strider_spawn_egg", "zc:strider"),
    spawn_egg("zc:tadpole_spawn_egg", "zc:tadpole"),
    spawn_egg("zc:trader_llama_spawn_egg", "zc:trader_llama"),
    spawn_egg("zc:tropical_fish_spawn_egg", "zc:tropical_fish"),
    spawn_egg("zc:turtle_spawn_egg", "zc:turtle"),
    spawn_egg("zc:vex_spawn_egg", "zc:vex"),
    spawn_egg("zc:villager_spawn_egg", "zc:villager"),
    spawn_egg("zc:vindicator_spawn_egg", "zc:vindicator"),
    spawn_egg("zc:wandering_trader_spawn_egg", "zc:wandering_trader"),
    spawn_egg("zc:warden_spawn_egg", "zc:warden"),
    spawn_egg("zc:witch_spawn_egg", "zc:witch"),
    spawn_egg("zc:wither_spawn_egg", "zc:wither"),
    spawn_egg("zc:wither_skeleton_spawn_egg", "zc:wither_skeleton"),
    spawn_egg("zc:wolf_spawn_egg", "zc:wolf"),
    spawn_egg("zc:zoglin_spawn_egg", "zc:zoglin"),
    spawn_egg("zc:zombie_spawn_egg", "zc:zombie"),
    spawn_egg("zc:zombie_horse_spawn_egg", "zc:zombie_horse"),
    spawn_egg("zc:zombie_villager_spawn_egg", "zc:zombie_villager"),
    spawn_egg("zc:zombified_piglin_spawn_egg", "zc:zombified_piglin"),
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
        let durability = match item_def(stack.item).map(|d| d.kind) {
            Some(
                ItemKind::Tool { durability, .. }
                | ItemKind::Weapon { durability, .. }
                | ItemKind::Ranged { durability, .. },
            ) => durability,
            Some(ItemKind::Equipment { kind, durability }) if kind != EquipmentKind::Elytra => {
                durability
            }
            _ => return false,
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
        Some(ItemKind::Tool {
            tag: ToolTag::Shears,
            ..
        }) if def.key.contains("_leaves") => 15.0,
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
#[allow(clippy::too_many_lines)] // loot table
pub fn resolve_loot(
    def: &BlockDef,
    held: Option<&ItemDef>,
    next_bounded: &mut dyn FnMut(u64) -> u64,
) -> Vec<(ItemId, u8)> {
    if !can_harvest(def, held) {
        return Vec::new();
    }
    let is_shears = matches!(
        held.map(|d| d.kind),
        Some(ItemKind::Tool {
            tag: ToolTag::Shears,
            ..
        })
    );
    match def.key {
        key if key.ends_with("_slab_double") => def
            .props
            .drop
            .and_then(item_by_key)
            .map_or_else(Vec::new, |id| vec![(id, 2)]),
        "zc:gravel" => {
            let key = if next_bounded(10) == 0 {
                "zc:flint"
            } else {
                "zc:gravel"
            };
            item_by_key(key).map_or_else(Vec::new, |id| vec![(id, 1)])
        }
        "zc:nether_gold_ore" => {
            // 2-6 nuggets uniform (Fortune widens later).
            let count = 2 + (next_bounded(5) as u8);
            item_by_key("zc:gold_nugget").map_or_else(Vec::new, |id| vec![(id, count)])
        }
        "zc:lapis_ore" | "zc:deepslate_lapis_ore" => {
            // 4-9 lapis lazuli uniform (Fortune later).
            let count = 4 + (next_bounded(6) as u8);
            item_by_key("zc:lapis_lazuli").map_or_else(Vec::new, |id| vec![(id, count)])
        }
        "zc:clay" => item_by_key("zc:clay_ball").map_or_else(Vec::new, |id| vec![(id, 4)]),
        "zc:redstone_ore" | "zc:deepslate_redstone_ore" => {
            let count = 4 + (next_bounded(2) as u8);
            item_by_key("zc:redstone").map_or_else(Vec::new, |id| vec![(id, count)])
        }
        key if key.starts_with("zc:wheat/") => {
            if key == "zc:wheat/a7" {
                let mut out = Vec::new();
                if let Some(id) = item_by_key("zc:wheat") {
                    out.push((id, 1));
                }
                // 1 + Binomial(3, 4/7) seeds, mean 2 5/7.
                let mut seeds = 1_u8;
                for _ in 0..3 {
                    if next_bounded(7) < 4 {
                        seeds += 1;
                    }
                }
                if let Some(id) = item_by_key("zc:wheat_seeds") {
                    out.push((id, seeds));
                }
                out
            } else {
                item_by_key("zc:wheat_seeds").map_or_else(Vec::new, |id| vec![(id, 1)])
            }
        }
        "zc:glowstone" => {
            let count = 2 + (next_bounded(3) as u8);
            item_by_key("zc:glowstone_dust").map_or_else(Vec::new, |id| vec![(id, count)])
        }
        "zc:melon" => {
            let count = 3 + (next_bounded(5) as u8);
            item_by_key("zc:melon_slice").map_or_else(Vec::new, |id| vec![(id, count)])
        }
        "zc:copper_ore" | "zc:deepslate_copper_ore" => {
            let count = 2 + (next_bounded(4) as u8);
            item_by_key("zc:raw_copper").map_or_else(Vec::new, |id| vec![(id, count)])
        }
        "zc:bookshelf" => item_by_key("zc:book").map_or_else(Vec::new, |id| vec![(id, 3)]),
        "zc:short_grass" | "zc:fern" => {
            if is_shears {
                return item_by_key(def.key).map_or_else(Vec::new, |id| vec![(id, 1)]);
            }
            // Wheat seeds 12.5% (1/8).
            if next_bounded(8) == 0 {
                item_by_key("zc:wheat_seeds").map_or_else(Vec::new, |id| vec![(id, 1)])
            } else {
                Vec::new()
            }
        }
        "zc:dead_bush" => {
            if is_shears {
                return item_by_key("zc:dead_bush").map_or_else(Vec::new, |id| vec![(id, 1)]);
            }
            // Sticks 0-2 uniform.
            let count = next_bounded(3) as u8;
            if count == 0 {
                Vec::new()
            } else {
                item_by_key("zc:stick").map_or_else(Vec::new, |id| vec![(id, count)])
            }
        }
        key if key.contains("_leaves") => {
            if is_shears {
                let base = key.split('/').next().unwrap_or(key);
                return item_by_key(base).map_or_else(Vec::new, |id| vec![(id, 1)]);
            }
            // Species loot: sapling 5% (jungle 2.5%, mangrove
            // propagule), sticks 2%, apple oak-only 0.5%.
            let species = builtin::LEAVES_SPECIES
                .iter()
                .find(|sp| key.starts_with(&format!("zc:{}_leaves", sp.name)));
            let mut out = Vec::new();
            if let Some(sp) = species {
                if sp.sapling_denom > 0 && next_bounded(sp.sapling_denom) == 0 {
                    if let Some(id) = item_by_key(sp.sapling_item) {
                        out.push((id, 1));
                    }
                }
            }
            if next_bounded(50) == 0 {
                if let Some(id) = item_by_key("zc:stick") {
                    out.push((id, 1 + (next_bounded(2) as u8)));
                }
            }
            if species.is_some_and(|sp| sp.apple) && next_bounded(200) == 0 {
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

/// One crafting recipe: ingredient counts by item key, result, and
/// whether it needs a crafting table (3x3) vs inventory 2x2/shapeless.
/// Tag ingredients (`#minecraft:planks`) are represented by listing
/// every accepted item key in `any_of` groups until a tag system lands.
#[derive(Copy, Clone, Debug)]
pub struct Recipe {
    /// Result item key.
    pub result: &'static str,
    /// Result count.
    pub result_count: u8,
    /// Required ingredients `(key, count)`; all must be present.
    pub ingredients: &'static [(&'static str, u8)],
    /// Alternative single-ingredient groups: one key from the group
    /// satisfies `count` (e.g. any log -> planks).
    pub any_of: &'static [(&'static [&'static str], u8)],
    /// True when a crafting table must be in reach (3x3 shaped).
    pub needs_table: bool,
}

/// `#minecraft:planks` tag group (bamboo mosaic is NOT a member).
pub const PLANKS: &[&str] = &[
    "zc:oak_planks",
    "zc:spruce_planks",
    "zc:birch_planks",
    "zc:jungle_planks",
    "zc:acacia_planks",
    "zc:cherry_planks",
    "zc:dark_oak_planks",
    "zc:pale_oak_planks",
    "zc:mangrove_planks",
    "zc:bamboo_planks",
];

const LOGS: &[&str] = &[
    "zc:oak_log",
    "zc:stripped_oak_log",
    "zc:oak_wood",
    "zc:stripped_oak_wood",
];

/// Species-exact: spruce forms craft spruce planks, never oak.
const SPRUCE_LOGS: &[&str] = &[
    "zc:spruce_log",
    "zc:stripped_spruce_log",
    "zc:spruce_wood",
    "zc:stripped_spruce_wood",
];

const BIRCH_LOGS: &[&str] = &[
    "zc:birch_log",
    "zc:stripped_birch_log",
    "zc:birch_wood",
    "zc:stripped_birch_wood",
];

const JUNGLE_LOGS: &[&str] = &[
    "zc:jungle_log",
    "zc:stripped_jungle_log",
    "zc:jungle_wood",
    "zc:stripped_jungle_wood",
];

const ACACIA_LOGS: &[&str] = &[
    "zc:acacia_log",
    "zc:stripped_acacia_log",
    "zc:acacia_wood",
    "zc:stripped_acacia_wood",
];

const CHERRY_LOGS: &[&str] = &[
    "zc:cherry_log",
    "zc:stripped_cherry_log",
    "zc:cherry_wood",
    "zc:stripped_cherry_wood",
];

const DARK_OAK_LOGS: &[&str] = &[
    "zc:dark_oak_log",
    "zc:stripped_dark_oak_log",
    "zc:dark_oak_wood",
    "zc:stripped_dark_oak_wood",
];

const MANGROVE_LOGS: &[&str] = &[
    "zc:mangrove_log",
    "zc:stripped_mangrove_log",
    "zc:mangrove_wood",
    "zc:stripped_mangrove_wood",
];

const PALE_OAK_LOGS: &[&str] = &[
    "zc:pale_oak_log",
    "zc:stripped_pale_oak_log",
    "zc:pale_oak_wood",
    "zc:stripped_pale_oak_wood",
];

const BAMBOO_BLOCKS: &[&str] = &["zc:bamboo_block", "zc:stripped_bamboo_block"];

/// Builtin recipes (Minecraft ratios). Order is craft priority for
/// the viewer's one-key crafting until a grid UI exists.
pub static RECIPES: &[Recipe] = &[
    Recipe {
        result: "zc:oak_planks",
        result_count: 4,
        ingredients: &[],
        any_of: &[(LOGS, 1)],
        needs_table: false,
    },
    Recipe {
        result: "zc:spruce_planks",
        result_count: 4,
        ingredients: &[],
        any_of: &[(SPRUCE_LOGS, 1)],
        needs_table: false,
    },
    Recipe {
        result: "zc:birch_planks",
        result_count: 4,
        ingredients: &[],
        any_of: &[(BIRCH_LOGS, 1)],
        needs_table: false,
    },
    Recipe {
        result: "zc:jungle_planks",
        result_count: 4,
        ingredients: &[],
        any_of: &[(JUNGLE_LOGS, 1)],
        needs_table: false,
    },
    Recipe {
        result: "zc:acacia_planks",
        result_count: 4,
        ingredients: &[],
        any_of: &[(ACACIA_LOGS, 1)],
        needs_table: false,
    },
    Recipe {
        result: "zc:cherry_planks",
        result_count: 4,
        ingredients: &[],
        any_of: &[(CHERRY_LOGS, 1)],
        needs_table: false,
    },
    Recipe {
        result: "zc:dark_oak_planks",
        result_count: 4,
        ingredients: &[],
        any_of: &[(DARK_OAK_LOGS, 1)],
        needs_table: false,
    },
    Recipe {
        result: "zc:mangrove_planks",
        result_count: 4,
        ingredients: &[],
        any_of: &[(MANGROVE_LOGS, 1)],
        needs_table: false,
    },
    Recipe {
        result: "zc:pale_oak_planks",
        result_count: 4,
        ingredients: &[],
        any_of: &[(PALE_OAK_LOGS, 1)],
        needs_table: false,
    },
    // 4 log -> 3 wood / 4 stripped -> 3 stripped wood, exact form
    // (mixed forms refuse). After planks recipes: one-key craft
    // picks planks first until a grid/chooser exists (documented).
    Recipe {
        result: "zc:oak_wood",
        result_count: 3,
        ingredients: &[("zc:oak_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:stripped_oak_wood",
        result_count: 3,
        ingredients: &[("zc:stripped_oak_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:spruce_wood",
        result_count: 3,
        ingredients: &[("zc:spruce_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:stripped_spruce_wood",
        result_count: 3,
        ingredients: &[("zc:stripped_spruce_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:birch_wood",
        result_count: 3,
        ingredients: &[("zc:birch_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:stripped_birch_wood",
        result_count: 3,
        ingredients: &[("zc:stripped_birch_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:jungle_wood",
        result_count: 3,
        ingredients: &[("zc:jungle_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:stripped_jungle_wood",
        result_count: 3,
        ingredients: &[("zc:stripped_jungle_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:acacia_wood",
        result_count: 3,
        ingredients: &[("zc:acacia_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:stripped_acacia_wood",
        result_count: 3,
        ingredients: &[("zc:stripped_acacia_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:cherry_wood",
        result_count: 3,
        ingredients: &[("zc:cherry_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:stripped_cherry_wood",
        result_count: 3,
        ingredients: &[("zc:stripped_cherry_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:dark_oak_wood",
        result_count: 3,
        ingredients: &[("zc:dark_oak_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:stripped_dark_oak_wood",
        result_count: 3,
        ingredients: &[("zc:stripped_dark_oak_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:mangrove_wood",
        result_count: 3,
        ingredients: &[("zc:mangrove_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:stripped_mangrove_wood",
        result_count: 3,
        ingredients: &[("zc:stripped_mangrove_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:pale_oak_wood",
        result_count: 3,
        ingredients: &[("zc:pale_oak_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:stripped_pale_oak_wood",
        result_count: 3,
        ingredients: &[("zc:stripped_pale_oak_log", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:bamboo_planks",
        result_count: 2,
        ingredients: &[],
        any_of: &[(BAMBOO_BLOCKS, 1)],
        needs_table: false,
    },
    Recipe {
        result: "zc:bamboo_block",
        result_count: 1,
        ingredients: &[("zc:bamboo", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:muddy_mangrove_roots",
        result_count: 1,
        ingredients: &[("zc:mud", 1), ("zc:mangrove_roots", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:lapis_block",
        result_count: 1,
        ingredients: &[("zc:lapis_lazuli", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:lapis_lazuli",
        result_count: 9,
        ingredients: &[("zc:lapis_block", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:sandstone",
        result_count: 1,
        ingredients: &[("zc:sand", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:cut_sandstone",
        result_count: 4,
        ingredients: &[("zc:sandstone", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:note_block",
        result_count: 1,
        ingredients: &[("zc:redstone", 1)],
        any_of: &[(PLANKS, 8)],
        needs_table: true,
    },
    Recipe {
        result: "zc:gold_block",
        result_count: 1,
        ingredients: &[("zc:gold_ingot", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:gold_ingot",
        result_count: 9,
        ingredients: &[("zc:gold_block", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:iron_block",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:iron_ingot",
        result_count: 9,
        ingredients: &[("zc:iron_block", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:diamond_block",
        result_count: 1,
        ingredients: &[("zc:diamond", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:diamond",
        result_count: 9,
        ingredients: &[("zc:diamond_block", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:bricks",
        result_count: 1,
        ingredients: &[("zc:brick", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:book",
        result_count: 1,
        ingredients: &[("zc:paper", 3), ("zc:leather", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:bookshelf",
        result_count: 1,
        ingredients: &[("zc:book", 3)],
        any_of: &[(PLANKS, 6)],
        needs_table: true,
    },
    Recipe {
        result: "zc:yellow_dye",
        result_count: 1,
        ingredients: &[("zc:dandelion", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:red_dye",
        result_count: 1,
        ingredients: &[("zc:poppy", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:golden_dandelion",
        result_count: 1,
        ingredients: &[("zc:dandelion", 1), ("zc:gold_nugget", 8)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:gold_ingot",
        result_count: 1,
        ingredients: &[("zc:gold_nugget", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:gold_nugget",
        result_count: 9,
        ingredients: &[("zc:gold_ingot", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:bread",
        result_count: 1,
        ingredients: &[("zc:wheat", 3)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:stone_bricks",
        result_count: 4,
        ingredients: &[("zc:stone", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:clay",
        result_count: 1,
        ingredients: &[("zc:clay_ball", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:glowstone",
        result_count: 1,
        ingredients: &[("zc:glowstone_dust", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:hay_block",
        result_count: 1,
        ingredients: &[("zc:wheat", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:bone_block",
        result_count: 1,
        ingredients: &[("zc:bone_meal", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:coal_block",
        result_count: 1,
        ingredients: &[("zc:coal", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:redstone_block",
        result_count: 1,
        ingredients: &[("zc:redstone", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:emerald_block",
        result_count: 1,
        ingredients: &[("zc:emerald", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:coal",
        result_count: 9,
        ingredients: &[("zc:coal_block", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:redstone",
        result_count: 9,
        ingredients: &[("zc:redstone_block", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:emerald",
        result_count: 9,
        ingredients: &[("zc:emerald_block", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:crafting_table",
        result_count: 1,
        ingredients: &[],
        any_of: &[(PLANKS, 4)],
        needs_table: false,
    },
    Recipe {
        result: "zc:polished_granite",
        result_count: 4,
        ingredients: &[("zc:granite", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:polished_diorite",
        result_count: 4,
        ingredients: &[("zc:diorite", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:polished_andesite",
        result_count: 4,
        ingredients: &[("zc:andesite", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:coarse_dirt",
        result_count: 4,
        ingredients: &[("zc:dirt", 2), ("zc:gravel", 2)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:andesite",
        result_count: 2,
        ingredients: &[("zc:diorite", 1), ("zc:cobblestone", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:stick",
        result_count: 4,
        ingredients: &[],
        any_of: &[(PLANKS, 2)],
        needs_table: false,
    },
    Recipe {
        result: "zc:torch",
        result_count: 4,
        ingredients: &[("zc:coal", 1), ("zc:stick", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:oak_slab",
        result_count: 6,
        ingredients: &[],
        any_of: &[(PLANKS, 3)],
        needs_table: true,
    },
    Recipe {
        result: "zc:wooden_pickaxe",
        result_count: 1,
        ingredients: &[("zc:stick", 2)],
        any_of: &[(PLANKS, 3)],
        needs_table: true,
    },
    Recipe {
        result: "zc:wooden_axe",
        result_count: 1,
        ingredients: &[("zc:stick", 2)],
        any_of: &[(PLANKS, 3)],
        needs_table: true,
    },
    Recipe {
        result: "zc:wooden_shovel",
        result_count: 1,
        ingredients: &[("zc:stick", 2)],
        any_of: &[(PLANKS, 1)],
        needs_table: true,
    },
    Recipe {
        result: "zc:wooden_hoe",
        result_count: 1,
        ingredients: &[("zc:stick", 2)],
        any_of: &[(PLANKS, 2)],
        needs_table: true,
    },
    Recipe {
        result: "zc:bamboo_mosaic",
        result_count: 1,
        ingredients: &[("zc:bamboo_planks", 2)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:shears",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 2)],
        any_of: &[],
        needs_table: false,
    },
    // Wave A: craftable item recipes.
    Recipe {
        result: "zc:wooden_sword",
        result_count: 1,
        ingredients: &[("zc:stick", 1)],
        any_of: &[(PLANKS, 2)],
        needs_table: true,
    },
    Recipe {
        result: "zc:stone_sword",
        result_count: 1,
        ingredients: &[("zc:cobblestone", 2), ("zc:stick", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:stone_pickaxe",
        result_count: 1,
        ingredients: &[("zc:cobblestone", 3), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:stone_axe",
        result_count: 1,
        ingredients: &[("zc:cobblestone", 3), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:stone_shovel",
        result_count: 1,
        ingredients: &[("zc:cobblestone", 1), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:stone_hoe",
        result_count: 1,
        ingredients: &[("zc:cobblestone", 2), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:copper_sword",
        result_count: 1,
        ingredients: &[("zc:copper_ingot", 2), ("zc:stick", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:copper_pickaxe",
        result_count: 1,
        ingredients: &[("zc:copper_ingot", 3), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:copper_axe",
        result_count: 1,
        ingredients: &[("zc:copper_ingot", 3), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:copper_shovel",
        result_count: 1,
        ingredients: &[("zc:copper_ingot", 1), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:copper_hoe",
        result_count: 1,
        ingredients: &[("zc:copper_ingot", 2), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:iron_sword",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 2), ("zc:stick", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:iron_pickaxe",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 3), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:iron_axe",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 3), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:iron_shovel",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 1), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:iron_hoe",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 2), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:golden_sword",
        result_count: 1,
        ingredients: &[("zc:gold_ingot", 2), ("zc:stick", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:golden_pickaxe",
        result_count: 1,
        ingredients: &[("zc:gold_ingot", 3), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:golden_axe",
        result_count: 1,
        ingredients: &[("zc:gold_ingot", 3), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:golden_shovel",
        result_count: 1,
        ingredients: &[("zc:gold_ingot", 1), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:golden_hoe",
        result_count: 1,
        ingredients: &[("zc:gold_ingot", 2), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:diamond_sword",
        result_count: 1,
        ingredients: &[("zc:diamond", 2), ("zc:stick", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:diamond_pickaxe",
        result_count: 1,
        ingredients: &[("zc:diamond", 3), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:diamond_axe",
        result_count: 1,
        ingredients: &[("zc:diamond", 3), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:diamond_shovel",
        result_count: 1,
        ingredients: &[("zc:diamond", 1), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:diamond_hoe",
        result_count: 1,
        ingredients: &[("zc:diamond", 2), ("zc:stick", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:leather_helmet",
        result_count: 1,
        ingredients: &[("zc:leather", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:leather_chestplate",
        result_count: 1,
        ingredients: &[("zc:leather", 8)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:leather_leggings",
        result_count: 1,
        ingredients: &[("zc:leather", 7)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:leather_boots",
        result_count: 1,
        ingredients: &[("zc:leather", 4)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:copper_helmet",
        result_count: 1,
        ingredients: &[("zc:copper_ingot", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:copper_chestplate",
        result_count: 1,
        ingredients: &[("zc:copper_ingot", 8)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:copper_leggings",
        result_count: 1,
        ingredients: &[("zc:copper_ingot", 7)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:copper_boots",
        result_count: 1,
        ingredients: &[("zc:copper_ingot", 4)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:iron_helmet",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:iron_chestplate",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 8)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:iron_leggings",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 7)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:iron_boots",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 4)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:golden_helmet",
        result_count: 1,
        ingredients: &[("zc:gold_ingot", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:golden_chestplate",
        result_count: 1,
        ingredients: &[("zc:gold_ingot", 8)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:golden_leggings",
        result_count: 1,
        ingredients: &[("zc:gold_ingot", 7)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:golden_boots",
        result_count: 1,
        ingredients: &[("zc:gold_ingot", 4)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:diamond_helmet",
        result_count: 1,
        ingredients: &[("zc:diamond", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:diamond_chestplate",
        result_count: 1,
        ingredients: &[("zc:diamond", 8)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:diamond_leggings",
        result_count: 1,
        ingredients: &[("zc:diamond", 7)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:diamond_boots",
        result_count: 1,
        ingredients: &[("zc:diamond", 4)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:turtle_helmet",
        result_count: 1,
        ingredients: &[("zc:turtle_scute", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:bow",
        result_count: 1,
        ingredients: &[("zc:stick", 3), ("zc:string", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:crossbow",
        result_count: 1,
        ingredients: &[
            ("zc:stick", 3),
            ("zc:string", 2),
            ("zc:iron_ingot", 1),
            ("zc:tripwire_hook", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:arrow",
        result_count: 4,
        ingredients: &[("zc:flint", 1), ("zc:stick", 1), ("zc:feather", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:fishing_rod",
        result_count: 1,
        ingredients: &[("zc:stick", 3), ("zc:string", 2)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:flint_and_steel",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 1), ("zc:flint", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:bucket",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:shield",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 1)],
        any_of: &[(PLANKS, 6)],
        needs_table: true,
    },
    Recipe {
        result: "zc:compass",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 4), ("zc:redstone", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:recovery_compass",
        result_count: 1,
        ingredients: &[("zc:compass", 1), ("zc:echo_shard", 8)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:clock",
        result_count: 1,
        ingredients: &[("zc:gold_ingot", 4), ("zc:redstone", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:spyglass",
        result_count: 1,
        ingredients: &[("zc:copper_ingot", 2), ("zc:amethyst_shard", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:brush",
        result_count: 1,
        ingredients: &[("zc:feather", 1), ("zc:copper_ingot", 1), ("zc:stick", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:bundle",
        result_count: 1,
        ingredients: &[("zc:string", 1), ("zc:leather", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:lead",
        result_count: 2,
        ingredients: &[("zc:string", 4), ("zc:slime_ball", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:mace",
        result_count: 1,
        ingredients: &[("zc:heavy_core", 1), ("zc:breeze_rod", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:ender_eye",
        result_count: 1,
        ingredients: &[("zc:ender_pearl", 1), ("zc:blaze_powder", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:fire_charge",
        result_count: 3,
        ingredients: &[("zc:blaze_powder", 1), ("zc:coal", 1), ("zc:gunpowder", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:firework_rocket",
        result_count: 3,
        ingredients: &[("zc:paper", 1), ("zc:gunpowder", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:glass_bottle",
        result_count: 3,
        ingredients: &[("zc:glass", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:bowl",
        result_count: 4,
        ingredients: &[],
        any_of: &[(PLANKS, 3)],
        needs_table: true,
    },
    Recipe {
        result: "zc:sugar",
        result_count: 1,
        ingredients: &[("zc:sugar_cane", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:paper",
        result_count: 3,
        ingredients: &[("zc:sugar_cane", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:writable_book",
        result_count: 1,
        ingredients: &[("zc:book", 1), ("zc:ink_sac", 1), ("zc:feather", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:item_frame",
        result_count: 1,
        ingredients: &[("zc:stick", 8), ("zc:leather", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:glow_item_frame",
        result_count: 1,
        ingredients: &[("zc:item_frame", 1), ("zc:glow_ink_sac", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:painting",
        result_count: 1,
        ingredients: &[("zc:stick", 8), ("zc:white_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:armor_stand",
        result_count: 1,
        ingredients: &[("zc:stick", 6), ("zc:smooth_stone_slab", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:end_crystal",
        result_count: 1,
        ingredients: &[("zc:glass", 7), ("zc:ender_eye", 1), ("zc:ghast_tear", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:carrot_on_a_stick",
        result_count: 1,
        ingredients: &[("zc:fishing_rod", 1), ("zc:carrot", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:warped_fungus_on_a_stick",
        result_count: 1,
        ingredients: &[("zc:fishing_rod", 1), ("zc:warped_fungus", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:map",
        result_count: 1,
        ingredients: &[("zc:paper", 8), ("zc:compass", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:cookie",
        result_count: 8,
        ingredients: &[("zc:wheat", 2), ("zc:cocoa_beans", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:pumpkin_pie",
        result_count: 1,
        ingredients: &[("zc:pumpkin", 1), ("zc:sugar", 1), ("zc:egg", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:mushroom_stew",
        result_count: 1,
        ingredients: &[
            ("zc:bowl", 1),
            ("zc:red_mushroom", 1),
            ("zc:brown_mushroom", 1),
        ],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:beetroot_soup",
        result_count: 1,
        ingredients: &[("zc:bowl", 1), ("zc:beetroot", 6)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:golden_apple",
        result_count: 1,
        ingredients: &[("zc:apple", 1), ("zc:gold_ingot", 8)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:golden_carrot",
        result_count: 1,
        ingredients: &[("zc:carrot", 1), ("zc:gold_nugget", 8)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:glistering_melon_slice",
        result_count: 1,
        ingredients: &[("zc:melon_slice", 1), ("zc:gold_nugget", 8)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:fermented_spider_eye",
        result_count: 1,
        ingredients: &[
            ("zc:spider_eye", 1),
            ("zc:brown_mushroom", 1),
            ("zc:sugar", 1),
        ],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:blaze_powder",
        result_count: 2,
        ingredients: &[("zc:blaze_rod", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:magma_cream",
        result_count: 1,
        ingredients: &[("zc:blaze_powder", 1), ("zc:slime_ball", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:iron_nugget",
        result_count: 9,
        ingredients: &[("zc:iron_ingot", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:iron_ingot",
        result_count: 1,
        ingredients: &[("zc:iron_nugget", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:copper_nugget",
        result_count: 9,
        ingredients: &[("zc:copper_ingot", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:copper_ingot",
        result_count: 1,
        ingredients: &[("zc:copper_nugget", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:netherite_ingot",
        result_count: 1,
        ingredients: &[("zc:netherite_scrap", 4), ("zc:gold_ingot", 4)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:bone_meal",
        result_count: 3,
        ingredients: &[("zc:bone", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:leather",
        result_count: 1,
        ingredients: &[("zc:rabbit_hide", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:minecart",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:chest_minecart",
        result_count: 1,
        ingredients: &[("zc:chest", 1), ("zc:minecart", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:furnace_minecart",
        result_count: 1,
        ingredients: &[("zc:furnace", 1), ("zc:minecart", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:tnt_minecart",
        result_count: 1,
        ingredients: &[("zc:tnt", 1), ("zc:minecart", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:hopper_minecart",
        result_count: 1,
        ingredients: &[("zc:hopper", 1), ("zc:minecart", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:oak_boat",
        result_count: 1,
        ingredients: &[("zc:oak_planks", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:oak_chest_boat",
        result_count: 1,
        ingredients: &[("zc:chest", 1), ("zc:oak_boat", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:spruce_boat",
        result_count: 1,
        ingredients: &[("zc:spruce_planks", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:spruce_chest_boat",
        result_count: 1,
        ingredients: &[("zc:chest", 1), ("zc:spruce_boat", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:birch_boat",
        result_count: 1,
        ingredients: &[("zc:birch_planks", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:birch_chest_boat",
        result_count: 1,
        ingredients: &[("zc:chest", 1), ("zc:birch_boat", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:jungle_boat",
        result_count: 1,
        ingredients: &[("zc:jungle_planks", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:jungle_chest_boat",
        result_count: 1,
        ingredients: &[("zc:chest", 1), ("zc:jungle_boat", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:acacia_boat",
        result_count: 1,
        ingredients: &[("zc:acacia_planks", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:acacia_chest_boat",
        result_count: 1,
        ingredients: &[("zc:chest", 1), ("zc:acacia_boat", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:dark_oak_boat",
        result_count: 1,
        ingredients: &[("zc:dark_oak_planks", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:dark_oak_chest_boat",
        result_count: 1,
        ingredients: &[("zc:chest", 1), ("zc:dark_oak_boat", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:mangrove_boat",
        result_count: 1,
        ingredients: &[("zc:mangrove_planks", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:mangrove_chest_boat",
        result_count: 1,
        ingredients: &[("zc:chest", 1), ("zc:mangrove_boat", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:cherry_boat",
        result_count: 1,
        ingredients: &[("zc:cherry_planks", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:cherry_chest_boat",
        result_count: 1,
        ingredients: &[("zc:chest", 1), ("zc:cherry_boat", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:pale_oak_boat",
        result_count: 1,
        ingredients: &[("zc:pale_oak_planks", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:pale_oak_chest_boat",
        result_count: 1,
        ingredients: &[("zc:chest", 1), ("zc:pale_oak_boat", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:bamboo_raft",
        result_count: 1,
        ingredients: &[("zc:bamboo_planks", 5)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:bamboo_chest_raft",
        result_count: 1,
        ingredients: &[("zc:chest", 1), ("zc:bamboo_raft", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:white_dye",
        result_count: 1,
        ingredients: &[("zc:bone_meal", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:black_dye",
        result_count: 1,
        ingredients: &[("zc:ink_sac", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:blue_dye",
        result_count: 1,
        ingredients: &[("zc:lapis_lazuli", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:brown_dye",
        result_count: 1,
        ingredients: &[("zc:cocoa_beans", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:light_blue_dye",
        result_count: 1,
        ingredients: &[("zc:blue_orchid", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:magenta_dye",
        result_count: 1,
        ingredients: &[("zc:allium", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:light_gray_dye",
        result_count: 1,
        ingredients: &[("zc:azure_bluet", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:orange_dye",
        result_count: 1,
        ingredients: &[("zc:orange_tulip", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:pink_dye",
        result_count: 1,
        ingredients: &[("zc:pink_tulip", 1)],
        any_of: &[],
        needs_table: false,
    },
    // Wave B recipes
    Recipe {
        result: "zc:white_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:white_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:orange_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:orange_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:magenta_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:magenta_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:light_blue_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:light_blue_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:yellow_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:yellow_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:lime_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:lime_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:pink_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:pink_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:gray_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:gray_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:light_gray_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:light_gray_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:cyan_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:cyan_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:purple_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:purple_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:blue_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:blue_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:brown_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:brown_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:green_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:green_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:red_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:red_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:black_bundle",
        result_count: 1,
        ingredients: &[("zc:bundle", 1), ("zc:black_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:white_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:white_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:orange_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:orange_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:magenta_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:magenta_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:light_blue_harness",
        result_count: 1,
        ingredients: &[
            ("zc:leather", 3),
            ("zc:glass", 2),
            ("zc:light_blue_wool", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:yellow_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:yellow_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:lime_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:lime_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:pink_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:pink_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:gray_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:gray_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:light_gray_harness",
        result_count: 1,
        ingredients: &[
            ("zc:leather", 3),
            ("zc:glass", 2),
            ("zc:light_gray_wool", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:cyan_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:cyan_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:purple_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:purple_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:blue_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:blue_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:brown_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:brown_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:green_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:green_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:red_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:red_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:black_harness",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:glass", 2), ("zc:black_wool", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:wolf_armor",
        result_count: 1,
        ingredients: &[("zc:armadillo_scute", 6)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:leather_horse_armor",
        result_count: 1,
        ingredients: &[("zc:leather", 7)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:saddle",
        result_count: 1,
        ingredients: &[("zc:leather", 3), ("zc:iron_ingot", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:firework_star",
        result_count: 1,
        ingredients: &[("zc:gunpowder", 1), ("zc:red_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:spectral_arrow",
        result_count: 2,
        ingredients: &[("zc:glowstone_dust", 4), ("zc:arrow", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:wind_charge",
        result_count: 4,
        ingredients: &[("zc:breeze_rod", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:rabbit_stew",
        result_count: 1,
        ingredients: &[
            ("zc:cooked_rabbit", 1),
            ("zc:carrot", 1),
            ("zc:baked_potato", 1),
            ("zc:brown_mushroom", 1),
            ("zc:bowl", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:suspicious_stew",
        result_count: 1,
        ingredients: &[
            ("zc:red_mushroom", 1),
            ("zc:brown_mushroom", 1),
            ("zc:bowl", 1),
            ("zc:dandelion", 1),
        ],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:cake",
        result_count: 1,
        ingredients: &[
            ("zc:wheat", 3),
            ("zc:sugar", 2),
            ("zc:egg", 1),
            ("zc:milk_bucket", 3),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:slime_block",
        result_count: 1,
        ingredients: &[("zc:slime_ball", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:slime_ball",
        result_count: 9,
        ingredients: &[("zc:slime_block", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:dried_kelp_block",
        result_count: 1,
        ingredients: &[("zc:dried_kelp", 9)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:dried_kelp",
        result_count: 9,
        ingredients: &[("zc:dried_kelp_block", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:wheat",
        result_count: 9,
        ingredients: &[("zc:hay_block", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:honey_block",
        result_count: 1,
        ingredients: &[("zc:honey_bottle", 4)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:candle",
        result_count: 1,
        ingredients: &[("zc:string", 1), ("zc:honeycomb", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:tinted_glass",
        result_count: 2,
        ingredients: &[("zc:amethyst_shard", 4), ("zc:glass", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:lightning_rod",
        result_count: 1,
        ingredients: &[("zc:copper_ingot", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:calibrated_sculk_sensor",
        result_count: 1,
        ingredients: &[("zc:amethyst_shard", 3), ("zc:sculk_sensor", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:decorated_pot",
        result_count: 1,
        ingredients: &[("zc:brick", 4)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:flower_pot",
        result_count: 1,
        ingredients: &[("zc:brick", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:iron_bars",
        result_count: 16,
        ingredients: &[("zc:iron_ingot", 6)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:ladder",
        result_count: 3,
        ingredients: &[("zc:stick", 7)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:scaffolding",
        result_count: 6,
        ingredients: &[("zc:bamboo", 6), ("zc:string", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:chest",
        result_count: 1,
        ingredients: &[],
        any_of: &[(PLANKS, 8)],
        needs_table: true,
    },
    Recipe {
        result: "zc:furnace",
        result_count: 1,
        ingredients: &[("zc:cobblestone", 8)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:enchanting_table",
        result_count: 1,
        ingredients: &[("zc:book", 1), ("zc:diamond", 2), ("zc:obsidian", 4)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:anvil",
        result_count: 1,
        ingredients: &[("zc:iron_block", 3), ("zc:iron_ingot", 4)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:brewing_stand",
        result_count: 1,
        ingredients: &[("zc:blaze_rod", 1), ("zc:cobblestone", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:cauldron",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 7)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:grindstone",
        result_count: 1,
        ingredients: &[("zc:stick", 2), ("zc:stone_slab", 1)],
        any_of: &[(PLANKS, 2)],
        needs_table: true,
    },
    Recipe {
        result: "zc:smithing_table",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 2)],
        any_of: &[(PLANKS, 4)],
        needs_table: true,
    },
    Recipe {
        result: "zc:cartography_table",
        result_count: 1,
        ingredients: &[("zc:paper", 2)],
        any_of: &[(PLANKS, 4)],
        needs_table: true,
    },
    Recipe {
        result: "zc:fletching_table",
        result_count: 1,
        ingredients: &[("zc:flint", 2)],
        any_of: &[(PLANKS, 4)],
        needs_table: true,
    },
    Recipe {
        result: "zc:loom",
        result_count: 1,
        ingredients: &[("zc:string", 2)],
        any_of: &[(PLANKS, 2)],
        needs_table: true,
    },
    Recipe {
        result: "zc:stonecutter",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 1), ("zc:stone", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:lectern",
        result_count: 1,
        ingredients: &[("zc:oak_slab", 4), ("zc:bookshelf", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:composter",
        result_count: 1,
        ingredients: &[("zc:oak_slab", 7)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:barrel",
        result_count: 1,
        ingredients: &[("zc:oak_slab", 2)],
        any_of: &[(PLANKS, 6)],
        needs_table: true,
    },
    Recipe {
        result: "zc:chiseled_bookshelf",
        result_count: 1,
        ingredients: &[("zc:oak_slab", 3)],
        any_of: &[(PLANKS, 6)],
        needs_table: true,
    },
    Recipe {
        result: "zc:blast_furnace",
        result_count: 1,
        ingredients: &[
            ("zc:iron_ingot", 5),
            ("zc:furnace", 1),
            ("zc:smooth_stone", 3),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:smoker",
        result_count: 1,
        ingredients: &[("zc:oak_log", 4), ("zc:furnace", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:campfire",
        result_count: 1,
        ingredients: &[("zc:stick", 3), ("zc:coal", 1), ("zc:oak_log", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:soul_campfire",
        result_count: 1,
        ingredients: &[("zc:stick", 3), ("zc:soul_soil", 1), ("zc:oak_log", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:lantern",
        result_count: 1,
        ingredients: &[("zc:iron_nugget", 8), ("zc:torch", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:soul_lantern",
        result_count: 1,
        ingredients: &[("zc:iron_nugget", 8), ("zc:soul_torch", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:beacon",
        result_count: 1,
        ingredients: &[("zc:glass", 5), ("zc:nether_star", 1), ("zc:obsidian", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:conduit",
        result_count: 1,
        ingredients: &[("zc:nautilus_shell", 8), ("zc:heart_of_the_sea", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:lodestone",
        result_count: 1,
        ingredients: &[("zc:chiseled_stone_bricks", 8), ("zc:iron_ingot", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:respawn_anchor",
        result_count: 1,
        ingredients: &[("zc:crying_obsidian", 6), ("zc:glowstone", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:ender_chest",
        result_count: 1,
        ingredients: &[("zc:obsidian", 8), ("zc:ender_eye", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:shulker_box",
        result_count: 1,
        ingredients: &[("zc:shulker_shell", 2), ("zc:chest", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:jukebox",
        result_count: 1,
        ingredients: &[("zc:diamond", 1)],
        any_of: &[(PLANKS, 8)],
        needs_table: true,
    },
    Recipe {
        result: "zc:tnt",
        result_count: 1,
        ingredients: &[("zc:gunpowder", 5), ("zc:sand", 4)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:hopper",
        result_count: 1,
        ingredients: &[("zc:iron_ingot", 5), ("zc:chest", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:piston",
        result_count: 1,
        ingredients: &[
            ("zc:cobblestone", 4),
            ("zc:iron_ingot", 1),
            ("zc:redstone", 1),
        ],
        any_of: &[(PLANKS, 3)],
        needs_table: true,
    },
    Recipe {
        result: "zc:sticky_piston",
        result_count: 1,
        ingredients: &[("zc:piston", 1), ("zc:slime_ball", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:observer",
        result_count: 1,
        ingredients: &[("zc:cobblestone", 6), ("zc:redstone", 2), ("zc:quartz", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:dispenser",
        result_count: 1,
        ingredients: &[("zc:cobblestone", 7), ("zc:bow", 1), ("zc:redstone", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:dropper",
        result_count: 1,
        ingredients: &[("zc:cobblestone", 7), ("zc:redstone", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:repeater",
        result_count: 1,
        ingredients: &[
            ("zc:redstone_torch", 2),
            ("zc:redstone", 1),
            ("zc:stone", 3),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:comparator",
        result_count: 1,
        ingredients: &[("zc:redstone_torch", 3), ("zc:quartz", 1), ("zc:stone", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:daylight_detector",
        result_count: 1,
        ingredients: &[("zc:glass", 3), ("zc:quartz", 3), ("zc:oak_slab", 3)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:redstone_lamp",
        result_count: 1,
        ingredients: &[("zc:redstone", 4), ("zc:glowstone", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:target",
        result_count: 1,
        ingredients: &[("zc:redstone", 4), ("zc:hay_block", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:crafter",
        result_count: 1,
        ingredients: &[
            ("zc:iron_ingot", 5),
            ("zc:crafting_table", 1),
            ("zc:redstone", 2),
            ("zc:dropper", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:rail",
        result_count: 16,
        ingredients: &[("zc:iron_ingot", 6), ("zc:stick", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:powered_rail",
        result_count: 6,
        ingredients: &[("zc:gold_ingot", 6), ("zc:stick", 1), ("zc:redstone", 1)],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:detector_rail",
        result_count: 6,
        ingredients: &[
            ("zc:iron_ingot", 6),
            ("zc:stone_pressure_plate", 1),
            ("zc:redstone", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:activator_rail",
        result_count: 6,
        ingredients: &[
            ("zc:iron_ingot", 6),
            ("zc:stick", 2),
            ("zc:redstone_torch", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:cyan_dye",
        result_count: 2,
        ingredients: &[("zc:blue_dye", 1), ("zc:green_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:gray_dye",
        result_count: 2,
        ingredients: &[("zc:black_dye", 1), ("zc:white_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:green_dye",
        result_count: 1,
        ingredients: &[("zc:cactus", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:lime_dye",
        result_count: 2,
        ingredients: &[("zc:green_dye", 1), ("zc:white_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:purple_dye",
        result_count: 2,
        ingredients: &[("zc:blue_dye", 1), ("zc:red_dye", 1)],
        any_of: &[],
        needs_table: false,
    },
    Recipe {
        result: "zc:netherite_sword",
        result_count: 1,
        ingredients: &[
            ("zc:netherite_upgrade_smithing_template", 1),
            ("zc:diamond_sword", 1),
            ("zc:netherite_ingot", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:netherite_pickaxe",
        result_count: 1,
        ingredients: &[
            ("zc:netherite_upgrade_smithing_template", 1),
            ("zc:diamond_pickaxe", 1),
            ("zc:netherite_ingot", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:netherite_axe",
        result_count: 1,
        ingredients: &[
            ("zc:netherite_upgrade_smithing_template", 1),
            ("zc:diamond_axe", 1),
            ("zc:netherite_ingot", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:netherite_shovel",
        result_count: 1,
        ingredients: &[
            ("zc:netherite_upgrade_smithing_template", 1),
            ("zc:diamond_shovel", 1),
            ("zc:netherite_ingot", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:netherite_hoe",
        result_count: 1,
        ingredients: &[
            ("zc:netherite_upgrade_smithing_template", 1),
            ("zc:diamond_hoe", 1),
            ("zc:netherite_ingot", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:netherite_helmet",
        result_count: 1,
        ingredients: &[
            ("zc:netherite_upgrade_smithing_template", 1),
            ("zc:diamond_helmet", 1),
            ("zc:netherite_ingot", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:netherite_chestplate",
        result_count: 1,
        ingredients: &[
            ("zc:netherite_upgrade_smithing_template", 1),
            ("zc:diamond_chestplate", 1),
            ("zc:netherite_ingot", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:netherite_leggings",
        result_count: 1,
        ingredients: &[
            ("zc:netherite_upgrade_smithing_template", 1),
            ("zc:diamond_leggings", 1),
            ("zc:netherite_ingot", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
    Recipe {
        result: "zc:netherite_boots",
        result_count: 1,
        ingredients: &[
            ("zc:netherite_upgrade_smithing_template", 1),
            ("zc:diamond_boots", 1),
            ("zc:netherite_ingot", 1),
        ],
        any_of: &[],
        needs_table: true,
    },
];

impl Inventory {
    /// Removes `count` of `item` across slots; false (no change) if short.
    pub fn remove_items(&mut self, item: ItemId, count: u8) -> bool {
        if self.count_of(item) < u32::from(count) {
            return false;
        }
        let mut left = count;
        for slot in &mut self.slots {
            if left == 0 {
                break;
            }
            if let Some(stack) = slot.as_mut() {
                if stack.item == item {
                    let take = stack.count.min(left);
                    stack.count -= take;
                    left -= take;
                    if stack.count == 0 {
                        *slot = None;
                    }
                }
            }
        }
        true
    }

    /// Crafts the first recipe whose ingredients are present
    /// (`table_in_reach` gates 3x3 recipes). Returns result key/count.
    /// Ingredients are consumed only on success; result overflow is
    /// returned as leftover stack for the caller to drop.
    pub fn craft_first(
        &mut self,
        table_in_reach: bool,
    ) -> Option<(&'static str, u8, Option<ItemStack>)> {
        // Table recipes first when a table is in reach (3 planks at a
        // table means slab/tools, not sticks); then 2x2 recipes.
        for pass_table in [true, false] {
            for recipe in RECIPES {
                if recipe.needs_table != pass_table {
                    continue;
                }
                if recipe.needs_table && !table_in_reach {
                    continue;
                }
                // Resolve ingredient plan first (no mutation on failure).
                let mut plan: Vec<(ItemId, u8)> = Vec::new();
                let mut ok = true;
                for (key, count) in recipe.ingredients {
                    match item_by_key(key) {
                        Some(id) if self.count_of(id) >= u32::from(*count) => {
                            plan.push((id, *count));
                        }
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    continue;
                }
                for (group, count) in recipe.any_of {
                    // Tag-group: sum across members (mixed #planks),
                    // drain in group order.
                    let mut left = u32::from(*count);
                    let mut entries: Vec<(ItemId, u8)> = Vec::new();
                    for key in *group {
                        if left == 0 {
                            break;
                        }
                        if let Some(id) = item_by_key(key) {
                            let have = self.count_of(id);
                            if have > 0 {
                                let take = have.min(left);
                                entries.push((id, u8::try_from(take).unwrap_or(u8::MAX)));
                                left -= take;
                            }
                        }
                    }
                    if left == 0 {
                        plan.extend(entries);
                    } else {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    continue;
                }
                for (id, count) in plan {
                    let removed = self.remove_items(id, count);
                    debug_assert!(removed);
                }
                let result_id = item_by_key(recipe.result)?;
                let leftover = self.add(ItemStack::new(result_id, recipe.result_count));
                return Some((recipe.result, recipe.result_count, leftover));
            }
        }
        None
    }
}
