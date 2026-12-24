//! Built-in seed block set and stable ID constants for [`Registry::builtin`].

use crate::{
    face_mask, BlockDef, BlockShape, BlockStateId, Registry, RegistryBuilder, RenderLayer, ToolTag,
};

/// Total number of block states in [`Registry::builtin`] (air + 24 blocks).
pub const BUILTIN_COUNT: usize = 25;

/// Air (`"zc:air"`).
pub const AIR: BlockStateId = BlockStateId::AIR;
/// Stone (`"zc:stone"`).
pub const STONE: BlockStateId = BlockStateId::new(1);
/// Dirt (`"zc:dirt"`).
pub const DIRT: BlockStateId = BlockStateId::new(2);
/// Grass block (`"zc:grass_block"`).
pub const GRASS_BLOCK: BlockStateId = BlockStateId::new(3);
/// Sand (`"zc:sand"`).
pub const SAND: BlockStateId = BlockStateId::new(4);
/// Gravel (`"zc:gravel"`).
pub const GRAVEL: BlockStateId = BlockStateId::new(5);
/// Bedrock (`"zc:bedrock"`).
pub const BEDROCK: BlockStateId = BlockStateId::new(6);
/// Cobblestone (`"zc:cobblestone"`).
pub const COBBLESTONE: BlockStateId = BlockStateId::new(7);
/// Oak log (`"zc:oak_log"`).
pub const OAK_LOG: BlockStateId = BlockStateId::new(8);
/// Oak leaves (`"zc:oak_leaves"`).
pub const OAK_LEAVES: BlockStateId = BlockStateId::new(9);
/// Oak planks (`"zc:oak_planks"`).
pub const OAK_PLANKS: BlockStateId = BlockStateId::new(10);
/// Glass (`"zc:glass"`).
pub const GLASS: BlockStateId = BlockStateId::new(11);
/// Water (`"zc:water"`).
pub const WATER: BlockStateId = BlockStateId::new(12);
/// Lava (`"zc:lava"`).
pub const LAVA: BlockStateId = BlockStateId::new(13);
/// Coal ore (`"zc:coal_ore"`).
pub const COAL_ORE: BlockStateId = BlockStateId::new(14);
/// Iron ore (`"zc:iron_ore"`).
pub const IRON_ORE: BlockStateId = BlockStateId::new(15);
/// Gold ore (`"zc:gold_ore"`).
pub const GOLD_ORE: BlockStateId = BlockStateId::new(16);
/// Diamond ore (`"zc:diamond_ore"`).
pub const DIAMOND_ORE: BlockStateId = BlockStateId::new(17);
/// Torch (`"zc:torch"`).
pub const TORCH: BlockStateId = BlockStateId::new(18);
/// Lantern (`"zc:lantern"`).
pub const LANTERN: BlockStateId = BlockStateId::new(19);
/// Glowstone (`"zc:glowstone"`).
pub const GLOWSTONE: BlockStateId = BlockStateId::new(20);
/// Oak slab, bottom half (`"zc:oak_slab_bottom"`).
pub const OAK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(21);
/// Oak slab, top half (`"zc:oak_slab_top"`).
pub const OAK_SLAB_TOP: BlockStateId = BlockStateId::new(22);
/// Redstone lamp, unlit (`"zc:redstone_lamp"`).
pub const REDSTONE_LAMP: BlockStateId = BlockStateId::new(23);
/// Redstone lamp, lit (`"zc:redstone_lamp_lit"`).
pub const REDSTONE_LAMP_LIT: BlockStateId = BlockStateId::new(24);

const fn opaque_cube(key: &'static str, hardness: f32, tool: ToolTag) -> BlockDef {
    BlockDef {
        key,
        opacity: 15,
        emission: 0,
        face_occlusion: face_mask::ALL,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::FullCube,
        has_collision: true,
        hardness,
        tool,
    }
}

const BUILTIN_DEFS: [BlockDef; 24] = [
    opaque_cube("zc:stone", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:dirt", 0.5, ToolTag::Shovel),
    opaque_cube("zc:grass_block", 0.6, ToolTag::Shovel),
    opaque_cube("zc:sand", 0.5, ToolTag::Shovel),
    opaque_cube("zc:gravel", 0.6, ToolTag::Shovel),
    opaque_cube("zc:bedrock", -1.0, ToolTag::None),
    opaque_cube("zc:cobblestone", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:oak_log", 2.0, ToolTag::Axe),
    BlockDef {
        key: "zc:oak_leaves",
        opacity: 1,
        emission: 0,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Cutout,
        shape: BlockShape::FullCube,
        has_collision: true,
        hardness: 0.2,
        tool: ToolTag::Hoe,
    },
    opaque_cube("zc:oak_planks", 2.0, ToolTag::Axe),
    BlockDef {
        key: "zc:glass",
        opacity: 0,
        emission: 0,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Translucent,
        shape: BlockShape::FullCube,
        has_collision: true,
        hardness: 0.3,
        tool: ToolTag::None,
    },
    BlockDef {
        key: "zc:water",
        opacity: 1,
        emission: 0,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Fluid,
        shape: BlockShape::Empty,
        has_collision: false,
        hardness: 100.0,
        tool: ToolTag::None,
    },
    BlockDef {
        key: "zc:lava",
        opacity: 15,
        emission: 15,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Fluid,
        shape: BlockShape::Empty,
        has_collision: false,
        hardness: 100.0,
        tool: ToolTag::None,
    },
    opaque_cube("zc:coal_ore", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:iron_ore", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:gold_ore", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:diamond_ore", 3.0, ToolTag::Pickaxe),
    BlockDef {
        key: "zc:torch",
        opacity: 0,
        emission: 14,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Cutout,
        shape: BlockShape::NonFull,
        has_collision: false,
        hardness: 0.0,
        tool: ToolTag::None,
    },
    BlockDef {
        key: "zc:lantern",
        opacity: 0,
        emission: 15,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Cutout,
        shape: BlockShape::NonFull,
        has_collision: true,
        hardness: 3.5,
        tool: ToolTag::Pickaxe,
    },
    BlockDef {
        key: "zc:glowstone",
        opacity: 15,
        emission: 15,
        face_occlusion: face_mask::ALL,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::FullCube,
        has_collision: true,
        hardness: 0.3,
        tool: ToolTag::None,
    },
    BlockDef {
        key: "zc:oak_slab_bottom",
        opacity: 0,
        emission: 0,
        face_occlusion: face_mask::NEG_Y,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::SlabBottom,
        has_collision: true,
        hardness: 2.0,
        tool: ToolTag::Axe,
    },
    BlockDef {
        key: "zc:oak_slab_top",
        opacity: 0,
        emission: 0,
        face_occlusion: face_mask::POS_Y,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::SlabTop,
        has_collision: true,
        hardness: 2.0,
        tool: ToolTag::Axe,
    },
    opaque_cube("zc:redstone_lamp", 0.3, ToolTag::None),
    BlockDef {
        key: "zc:redstone_lamp_lit",
        opacity: 15,
        emission: 15,
        face_occlusion: face_mask::ALL,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::FullCube,
        has_collision: true,
        hardness: 0.3,
        tool: ToolTag::None,
    },
];

const _: () = assert!(BUILTIN_DEFS.len() + 1 == BUILTIN_COUNT);

pub(crate) fn build_builtin_registry() -> Registry {
    let mut b = RegistryBuilder::with_capacity(BUILTIN_COUNT);
    for def in BUILTIN_DEFS {
        b.register(def)
            .expect("built-in block definitions are statically valid");
    }
    b.build()
}
