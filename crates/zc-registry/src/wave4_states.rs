//! Wave 4 append-only block states (stairs orientation, candles count/lit, cake bites,
//! lanterns hanging, chains axis, ladder/rod facings, dripstone, segmented cover, snow layers).

use crate::builtin::HorizontalFacing;
use crate::{face_mask, BlockDef, BlockProps, BlockShape, BlockStateId, RenderLayer, ToolTag};

/// First `BlockStateId` reserved for Wave 4 states (`4497`, immediately after Wave 3).
pub const WAVE4_STATE_FIRST: u16 = 4497;
/// Total number of Wave 4 appended states (`644`).
pub const WAVE4_STATE_COUNT: usize = 644;

const STAIRS_FIRST: u16 = 4497;
const CANDLE_FIRST: u16 = 4903;
const CANDLE_CAKE_FIRST: u16 = 5022;
const CAKE_FIRST: u16 = 5039;
const LANTERN_FIRST: u16 = 5045;
const CHAIN_FIRST: u16 = 5055;
const LADDER_FIRST: u16 = 5073;
const ROD_FIRST: u16 = 5076;
const DRIPSTONE_FIRST: u16 = 5121;
const COVER_FIRST: u16 = 5125;
const SNOW_FIRST: u16 = 5134;

const fn w4_nonfull(
    key: &'static str,
    emission: u8,
    has_collision: bool,
    render_layer: RenderLayer,
) -> BlockDef {
    BlockDef {
        key,
        opacity: 0,
        emission,
        face_occlusion: face_mask::NONE,
        render_layer,
        shape: BlockShape::NonFull,
        has_collision,
        hardness: 1.5,
        tool: ToolTag::None,
        props: BlockProps::DEFAULT,
    }
}

/// All Wave 4 appended [`BlockDef`] rows in exact `BlockStateId` order (`4497..5141`).
#[allow(clippy::large_const_arrays)]
pub const WAVE4_DEFS: [BlockDef; WAVE4_STATE_COUNT] = [
    w4_nonfull("zc:oak_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:oak_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:oak_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:oak_stairs/south_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:oak_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:oak_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:oak_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:cobblestone_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobblestone_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobblestone_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobblestone_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobblestone_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobblestone_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobblestone_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:brick_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:brick_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:brick_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:brick_stairs/south_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:brick_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:brick_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:brick_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:stone_brick_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:stone_brick_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:stone_brick_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:stone_brick_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:stone_brick_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:stone_brick_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:stone_brick_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mud_brick_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mud_brick_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:mud_brick_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:mud_brick_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mud_brick_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mud_brick_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:mud_brick_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:resin_brick_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:resin_brick_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:resin_brick_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:resin_brick_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:resin_brick_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:resin_brick_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:resin_brick_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:nether_brick_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:nether_brick_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:nether_brick_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:nether_brick_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:nether_brick_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:nether_brick_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:nether_brick_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:sandstone_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:sandstone_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:sandstone_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:sandstone_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:sandstone_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:sandstone_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:sandstone_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:spruce_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:spruce_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:spruce_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:spruce_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:spruce_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:spruce_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:spruce_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:birch_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:birch_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:birch_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:birch_stairs/south_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:birch_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:birch_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:birch_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:jungle_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:jungle_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:jungle_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:jungle_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:jungle_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:jungle_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:jungle_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:quartz_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:quartz_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:quartz_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:quartz_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:quartz_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:quartz_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:quartz_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:acacia_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:acacia_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:acacia_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:acacia_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:acacia_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:acacia_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:acacia_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cherry_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cherry_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cherry_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:cherry_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:cherry_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cherry_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cherry_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:dark_oak_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:dark_oak_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:dark_oak_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:dark_oak_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:dark_oak_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:dark_oak_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:dark_oak_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:pale_oak_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:pale_oak_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:pale_oak_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:pale_oak_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:pale_oak_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:pale_oak_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:pale_oak_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:mangrove_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:mangrove_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:mangrove_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:mangrove_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:mangrove_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:mangrove_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:mangrove_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:bamboo_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:bamboo_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:bamboo_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:bamboo_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:bamboo_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:bamboo_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:bamboo_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:bamboo_mosaic_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:bamboo_mosaic_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:bamboo_mosaic_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:bamboo_mosaic_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:bamboo_mosaic_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:bamboo_mosaic_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:bamboo_mosaic_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_brick_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_brick_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_brick_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_brick_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_brick_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_brick_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:prismarine_brick_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:dark_prismarine_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:dark_prismarine_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:dark_prismarine_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:dark_prismarine_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:dark_prismarine_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:dark_prismarine_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:dark_prismarine_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_sandstone_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_sandstone_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_sandstone_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_sandstone_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_sandstone_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_sandstone_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_sandstone_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:purpur_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:purpur_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:purpur_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:purpur_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:purpur_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:purpur_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:purpur_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:polished_granite_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_granite_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_granite_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_granite_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_granite_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_granite_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_granite_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_red_sandstone_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_red_sandstone_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_red_sandstone_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_red_sandstone_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_red_sandstone_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_red_sandstone_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_red_sandstone_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_stone_brick_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_stone_brick_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_stone_brick_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_stone_brick_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_stone_brick_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_stone_brick_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_stone_brick_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_diorite_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_diorite_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_diorite_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_diorite_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_diorite_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_diorite_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_diorite_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_cobblestone_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_cobblestone_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_cobblestone_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_cobblestone_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_cobblestone_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_cobblestone_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:mossy_cobblestone_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:end_stone_brick_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:end_stone_brick_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:end_stone_brick_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:end_stone_brick_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:end_stone_brick_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:end_stone_brick_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:end_stone_brick_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:stone_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:stone_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:stone_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:stone_stairs/south_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:stone_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:stone_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:stone_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:smooth_sandstone_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_sandstone_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_sandstone_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_sandstone_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_sandstone_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_sandstone_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_sandstone_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_quartz_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_quartz_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_quartz_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_quartz_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_quartz_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_quartz_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:smooth_quartz_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:granite_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:granite_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:granite_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:granite_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:granite_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:granite_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:granite_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:andesite_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:andesite_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:andesite_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:andesite_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:andesite_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:andesite_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:andesite_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:red_nether_brick_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_nether_brick_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_nether_brick_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_nether_brick_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_nether_brick_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_nether_brick_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:red_nether_brick_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_andesite_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_andesite_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_andesite_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_andesite_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_andesite_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_andesite_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_andesite_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:diorite_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:diorite_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:diorite_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:diorite_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:diorite_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:diorite_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:diorite_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:crimson_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:crimson_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:crimson_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:crimson_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:crimson_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:crimson_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:crimson_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:warped_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:warped_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:warped_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:warped_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:warped_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:warped_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:warped_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:blackstone_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:blackstone_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:blackstone_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:blackstone_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:blackstone_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:blackstone_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:blackstone_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_brick_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_brick_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_brick_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_brick_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_brick_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_brick_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_brick_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_blackstone_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:tuff_stairs/north_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:tuff_stairs/east_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:tuff_stairs/east_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:tuff_stairs/south_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:tuff_stairs/south_top", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:tuff_stairs/west_bottom", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:tuff_stairs/west_top", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:polished_tuff_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_tuff_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_tuff_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_tuff_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_tuff_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_tuff_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_tuff_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:tuff_brick_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:tuff_brick_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:tuff_brick_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:tuff_brick_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:tuff_brick_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:tuff_brick_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:tuff_brick_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:oxidized_cut_copper_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:oxidized_cut_copper_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:oxidized_cut_copper_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:oxidized_cut_copper_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:oxidized_cut_copper_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:oxidized_cut_copper_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:oxidized_cut_copper_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:weathered_cut_copper_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:weathered_cut_copper_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:weathered_cut_copper_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:weathered_cut_copper_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:weathered_cut_copper_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:weathered_cut_copper_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:weathered_cut_copper_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:exposed_cut_copper_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:exposed_cut_copper_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:exposed_cut_copper_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:exposed_cut_copper_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:exposed_cut_copper_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:exposed_cut_copper_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:exposed_cut_copper_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cut_copper_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cut_copper_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cut_copper_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cut_copper_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cut_copper_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cut_copper_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cut_copper_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_cut_copper_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_cut_copper_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_cut_copper_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_cut_copper_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_cut_copper_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_cut_copper_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_cut_copper_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_weathered_cut_copper_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_weathered_cut_copper_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_weathered_cut_copper_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_weathered_cut_copper_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_weathered_cut_copper_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_weathered_cut_copper_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_weathered_cut_copper_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_exposed_cut_copper_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_exposed_cut_copper_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_exposed_cut_copper_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_exposed_cut_copper_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_exposed_cut_copper_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_exposed_cut_copper_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_exposed_cut_copper_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_cut_copper_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_cut_copper_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_cut_copper_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_cut_copper_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_cut_copper_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_cut_copper_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_cut_copper_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobbled_deepslate_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobbled_deepslate_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobbled_deepslate_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobbled_deepslate_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobbled_deepslate_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobbled_deepslate_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:cobbled_deepslate_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_deepslate_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_deepslate_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_deepslate_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_deepslate_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_deepslate_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_deepslate_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:polished_deepslate_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_tile_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_tile_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_tile_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_tile_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_tile_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_tile_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_tile_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_brick_stairs/north_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_brick_stairs/east_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_brick_stairs/east_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_brick_stairs/south_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_brick_stairs/south_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_brick_stairs/west_bottom",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:deepslate_brick_stairs/west_top",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:white_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:white_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:white_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:white_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:white_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:white_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:white_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:orange_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:orange_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:orange_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:orange_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:orange_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:orange_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:orange_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:magenta_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:magenta_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:magenta_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:magenta_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:magenta_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:magenta_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:magenta_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:light_blue_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:light_blue_candle/c2_unlit",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:light_blue_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:light_blue_candle/c3_unlit",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:light_blue_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:light_blue_candle/c4_unlit",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:light_blue_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:yellow_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:yellow_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:yellow_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:yellow_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:yellow_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:yellow_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:yellow_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:lime_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:lime_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:lime_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:lime_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:lime_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:lime_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:lime_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:pink_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:pink_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:pink_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:pink_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:pink_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:pink_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:pink_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:gray_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:gray_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:gray_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:gray_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:gray_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:gray_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:gray_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:light_gray_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:light_gray_candle/c2_unlit",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:light_gray_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:light_gray_candle/c3_unlit",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:light_gray_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:light_gray_candle/c4_unlit",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:light_gray_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:cyan_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:cyan_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cyan_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:cyan_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cyan_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:cyan_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cyan_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:purple_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:purple_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:purple_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:purple_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:purple_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:purple_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:purple_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:blue_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:blue_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:blue_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:blue_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:blue_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:blue_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:blue_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:brown_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:brown_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:brown_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:brown_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:brown_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:brown_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:brown_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:green_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:green_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:green_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:green_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:green_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:green_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:green_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:red_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:red_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:red_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:red_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:red_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:red_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:red_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:black_candle/c1_lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:black_candle/c2_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:black_candle/c2_lit", 6, true, RenderLayer::Opaque),
    w4_nonfull("zc:black_candle/c3_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:black_candle/c3_lit", 9, true, RenderLayer::Opaque),
    w4_nonfull("zc:black_candle/c4_unlit", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:black_candle/c4_lit", 12, true, RenderLayer::Opaque),
    w4_nonfull("zc:candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:white_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:orange_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:magenta_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:light_blue_candle_cake/lit",
        3,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:yellow_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:lime_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:pink_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:gray_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:light_gray_candle_cake/lit",
        3,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:cyan_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:purple_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:blue_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:brown_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:green_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:red_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:black_candle_cake/lit", 3, true, RenderLayer::Opaque),
    w4_nonfull("zc:cake/bites_1", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cake/bites_2", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cake/bites_3", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cake/bites_4", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cake/bites_5", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:cake/bites_6", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:lantern/standing", 15, true, RenderLayer::Cutout),
    w4_nonfull("zc:soul_lantern/hanging", 10, true, RenderLayer::Cutout),
    w4_nonfull("zc:copper_lantern/hanging", 15, true, RenderLayer::Cutout),
    w4_nonfull(
        "zc:exposed_copper_lantern/hanging",
        15,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:weathered_copper_lantern/hanging",
        15,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:oxidized_copper_lantern/hanging",
        15,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:waxed_copper_lantern/hanging",
        15,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:waxed_exposed_copper_lantern/hanging",
        15,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:waxed_weathered_copper_lantern/hanging",
        15,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_copper_lantern/hanging",
        15,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull("zc:iron_chain/axis_x", 0, true, RenderLayer::Cutout),
    w4_nonfull("zc:iron_chain/axis_z", 0, true, RenderLayer::Cutout),
    w4_nonfull("zc:copper_chain/axis_x", 0, true, RenderLayer::Cutout),
    w4_nonfull("zc:copper_chain/axis_z", 0, true, RenderLayer::Cutout),
    w4_nonfull(
        "zc:exposed_copper_chain/axis_x",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:exposed_copper_chain/axis_z",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:weathered_copper_chain/axis_x",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:weathered_copper_chain/axis_z",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:oxidized_copper_chain/axis_x",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:oxidized_copper_chain/axis_z",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull("zc:waxed_copper_chain/axis_x", 0, true, RenderLayer::Cutout),
    w4_nonfull("zc:waxed_copper_chain/axis_z", 0, true, RenderLayer::Cutout),
    w4_nonfull(
        "zc:waxed_exposed_copper_chain/axis_x",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:waxed_exposed_copper_chain/axis_z",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:waxed_weathered_copper_chain/axis_x",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:waxed_weathered_copper_chain/axis_z",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_copper_chain/axis_x",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_copper_chain/axis_z",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull("zc:ladder/east", 0, false, RenderLayer::Cutout),
    w4_nonfull("zc:ladder/south", 0, false, RenderLayer::Cutout),
    w4_nonfull("zc:ladder/west", 0, false, RenderLayer::Cutout),
    w4_nonfull("zc:end_rod/down", 14, true, RenderLayer::Opaque),
    w4_nonfull("zc:end_rod/south", 14, true, RenderLayer::Opaque),
    w4_nonfull("zc:end_rod/north", 14, true, RenderLayer::Opaque),
    w4_nonfull("zc:end_rod/east", 14, true, RenderLayer::Opaque),
    w4_nonfull("zc:end_rod/west", 14, true, RenderLayer::Opaque),
    w4_nonfull("zc:lightning_rod/down", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:lightning_rod/south", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:lightning_rod/north", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:lightning_rod/east", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:lightning_rod/west", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:exposed_lightning_rod/down",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:exposed_lightning_rod/south",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:exposed_lightning_rod/north",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:exposed_lightning_rod/east",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:exposed_lightning_rod/west",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:weathered_lightning_rod/down",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:weathered_lightning_rod/south",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:weathered_lightning_rod/north",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:weathered_lightning_rod/east",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:weathered_lightning_rod/west",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:oxidized_lightning_rod/down",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:oxidized_lightning_rod/south",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:oxidized_lightning_rod/north",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:oxidized_lightning_rod/east",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:oxidized_lightning_rod/west",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull("zc:waxed_lightning_rod/down", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:waxed_lightning_rod/south", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:waxed_lightning_rod/north", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:waxed_lightning_rod/east", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:waxed_lightning_rod/west", 0, true, RenderLayer::Opaque),
    w4_nonfull(
        "zc:waxed_exposed_lightning_rod/down",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_exposed_lightning_rod/south",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_exposed_lightning_rod/north",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_exposed_lightning_rod/east",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_exposed_lightning_rod/west",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_weathered_lightning_rod/down",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_weathered_lightning_rod/south",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_weathered_lightning_rod/north",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_weathered_lightning_rod/east",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_weathered_lightning_rod/west",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_lightning_rod/down",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_lightning_rod/south",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_lightning_rod/north",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_lightning_rod/east",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:waxed_oxidized_lightning_rod/west",
        0,
        true,
        RenderLayer::Opaque,
    ),
    w4_nonfull(
        "zc:pointed_dripstone/down_frustum",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull(
        "zc:pointed_dripstone/down_middle",
        0,
        true,
        RenderLayer::Cutout,
    ),
    w4_nonfull("zc:pointed_dripstone/up_tip", 0, true, RenderLayer::Cutout),
    w4_nonfull("zc:pointed_dripstone/up_base", 0, true, RenderLayer::Cutout),
    w4_nonfull("zc:pink_petals/c2", 0, false, RenderLayer::Cutout),
    w4_nonfull("zc:pink_petals/c3", 0, false, RenderLayer::Cutout),
    w4_nonfull("zc:pink_petals/c4", 0, false, RenderLayer::Cutout),
    w4_nonfull("zc:wildflowers/c2", 0, false, RenderLayer::Cutout),
    w4_nonfull("zc:wildflowers/c3", 0, false, RenderLayer::Cutout),
    w4_nonfull("zc:wildflowers/c4", 0, false, RenderLayer::Cutout),
    w4_nonfull("zc:leaf_litter/c2", 0, false, RenderLayer::Cutout),
    w4_nonfull("zc:leaf_litter/c3", 0, false, RenderLayer::Cutout),
    w4_nonfull("zc:leaf_litter/c4", 0, false, RenderLayer::Cutout),
    w4_nonfull("zc:snow/layers_2", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:snow/layers_3", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:snow/layers_4", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:snow/layers_5", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:snow/layers_6", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:snow/layers_7", 0, true, RenderLayer::Opaque),
    w4_nonfull("zc:snow/layers_8", 0, true, RenderLayer::Opaque),
];

/// Returns `true` if `id` is any of the 58 built-in stair families (any facing/half).
#[must_use]
pub const fn is_stairs(id: BlockStateId) -> bool {
    stairs_props(id).is_some()
}

/// Decodes a stair state into `(base_id, facing, is_top)`.
#[must_use]
pub const fn stairs_props(id: BlockStateId) -> Option<(u16, HorizontalFacing, bool)> {
    let raw = id.get();
    if raw >= 1053 && raw <= 1110 {
        return Some((raw, HorizontalFacing::North, false));
    }
    if raw >= STAIRS_FIRST && raw < STAIRS_FIRST + 58 * 7 {
        let off = raw - STAIRS_FIRST;
        let idx = off / 7;
        let sub = off % 7;
        let base = 1053 + idx;
        let (facing, is_top) = match sub {
            0 => (HorizontalFacing::North, true),
            1 => (HorizontalFacing::East, false),
            2 => (HorizontalFacing::East, true),
            3 => (HorizontalFacing::South, false),
            4 => (HorizontalFacing::South, true),
            5 => (HorizontalFacing::West, false),
            _ => (HorizontalFacing::West, true),
        };
        return Some((base, facing, is_top));
    }
    None
}

/// Encodes `(base_id, facing, is_top)` into its stair [`BlockStateId`].
#[must_use]
pub const fn stairs_state(
    base_id: u16,
    facing: HorizontalFacing,
    is_top: bool,
) -> Option<BlockStateId> {
    if base_id < 1053 || base_id > 1110 {
        return None;
    }
    if matches!(facing, HorizontalFacing::North) && !is_top {
        return Some(BlockStateId::new(base_id));
    }
    let sub = match (facing, is_top) {
        (HorizontalFacing::East, false) => 1,
        (HorizontalFacing::East, true) => 2,
        (HorizontalFacing::South, false) => 3,
        (HorizontalFacing::South, true) => 4,
        (HorizontalFacing::West, false) => 5,
        (HorizontalFacing::West, true) => 6,
        (HorizontalFacing::North, _) => 0,
    };
    Some(BlockStateId::new(STAIRS_FIRST + (base_id - 1053) * 7 + sub))
}

const fn candle_index(base_id: u16) -> Option<u16> {
    if base_id == 1634 {
        Some(0)
    } else if base_id >= 1270 && base_id <= 1285 {
        Some(1 + (base_id - 1270))
    } else {
        None
    }
}

const fn candle_base_from_index(idx: u16) -> u16 {
    if idx == 0 {
        1634
    } else {
        1270 + (idx - 1)
    }
}

/// Decodes a candle state into `(base_id, count 1..=4, lit)`.
#[must_use]
pub const fn candle_props(id: BlockStateId) -> Option<(u16, u8, bool)> {
    let raw = id.get();
    if candle_index(raw).is_some() {
        return Some((raw, 1, false));
    }
    if raw >= CANDLE_FIRST && raw < CANDLE_FIRST + 17 * 7 {
        let off = raw - CANDLE_FIRST;
        let idx = off / 7;
        let sub = (off % 7) as u8;
        let base = candle_base_from_index(idx);
        let (count, lit) = match sub {
            0 => (1, true),
            1 => (2, false),
            2 => (2, true),
            3 => (3, false),
            4 => (3, true),
            5 => (4, false),
            _ => (4, true),
        };
        return Some((base, count, lit));
    }
    None
}

/// Encodes `(base_id, count 1..=4, lit)` into a candle [`BlockStateId`].
#[must_use]
pub const fn candle_state(base_id: u16, count: u8, lit: bool) -> Option<BlockStateId> {
    let Some(idx) = candle_index(base_id) else {
        return None;
    };
    let c = if count < 1 {
        1
    } else if count > 4 {
        4
    } else {
        count
    };
    if c == 1 && !lit {
        return Some(BlockStateId::new(base_id));
    }
    let sub: u16 = match (c, lit) {
        (1, true) => 0,
        (2, false) => 1,
        (2, true) => 2,
        (3, false) => 3,
        (3, true) => 4,
        (4, false) => 5,
        _ => 6,
    };
    Some(BlockStateId::new(CANDLE_FIRST + idx * 7 + sub))
}

/// Decodes a candle-cake state into `(base_id, lit)`.
#[must_use]
pub const fn candle_cake_props(id: BlockStateId) -> Option<(u16, bool)> {
    let raw = id.get();
    if raw >= 1635 && raw <= 1651 {
        return Some((raw, false));
    }
    if raw >= CANDLE_CAKE_FIRST && raw < CANDLE_CAKE_FIRST + 17 {
        return Some((1635 + (raw - CANDLE_CAKE_FIRST), true));
    }
    None
}

/// Encodes `(base_id, lit)` into a candle-cake [`BlockStateId`].
#[must_use]
pub const fn candle_cake_state(base_id: u16, lit: bool) -> Option<BlockStateId> {
    if base_id < 1635 || base_id > 1651 {
        return None;
    }
    if lit {
        Some(BlockStateId::new(CANDLE_CAKE_FIRST + (base_id - 1635)))
    } else {
        Some(BlockStateId::new(base_id))
    }
}

/// Returns the bite count (`0..=6`) for a cake block state.
#[must_use]
pub const fn cake_bites(id: BlockStateId) -> Option<u8> {
    let raw = id.get();
    if raw == 1400 {
        return Some(0);
    }
    if raw >= CAKE_FIRST && raw < CAKE_FIRST + 6 {
        return Some((raw - CAKE_FIRST + 1) as u8);
    }
    None
}

/// Returns the cake [`BlockStateId`] for `bites` (`0..=6`).
#[must_use]
pub const fn cake_state(bites: u8) -> BlockStateId {
    if bites == 0 {
        BlockStateId::new(1400)
    } else {
        let b = if bites > 6 { 6 } else { bites };
        BlockStateId::new(CAKE_FIRST + (b as u16) - 1)
    }
}

const fn lantern_index(base_id: u16) -> Option<u16> {
    if base_id == 19 {
        Some(0)
    } else if base_id >= 1363 && base_id <= 1371 {
        Some(1 + (base_id - 1363))
    } else {
        None
    }
}

const fn lantern_base_from_index(idx: u16) -> u16 {
    if idx == 0 {
        19
    } else {
        1363 + (idx - 1)
    }
}

/// Decodes a lantern state into `(base_id, hanging)`.
/// Note: `builtin::LANTERN` (`19`) is preserved as hanging (`true`) for backward compatibility.
#[must_use]
pub const fn lantern_props(id: BlockStateId) -> Option<(u16, bool)> {
    let raw = id.get();
    if raw == 19 {
        return Some((19, true));
    }
    if raw >= 1363 && raw <= 1371 {
        return Some((raw, false));
    }
    if raw >= LANTERN_FIRST && raw < LANTERN_FIRST + 10 {
        let idx = raw - LANTERN_FIRST;
        let base = lantern_base_from_index(idx);
        let hanging = base != 19;
        return Some((base, hanging));
    }
    None
}

/// Encodes `(base_id, hanging)` into a lantern [`BlockStateId`].
#[must_use]
pub const fn lantern_state(base_id: u16, hanging: bool) -> Option<BlockStateId> {
    let Some(idx) = lantern_index(base_id) else {
        return None;
    };
    let is_base = if base_id == 19 { hanging } else { !hanging };
    if is_base {
        Some(BlockStateId::new(base_id))
    } else {
        Some(BlockStateId::new(LANTERN_FIRST + idx))
    }
}

/// Decodes a chain state into `(base_id, axis)` where `axis` is `0=X, 1=Y, 2=Z`.
#[must_use]
pub const fn chain_props(id: BlockStateId) -> Option<(u16, u8)> {
    let raw = id.get();
    if raw >= 1411 && raw <= 1419 {
        return Some((raw, 1));
    }
    if raw >= CHAIN_FIRST && raw < CHAIN_FIRST + 9 * 2 {
        let off = raw - CHAIN_FIRST;
        let base = 1411 + off / 2;
        let axis = if off.is_multiple_of(2) { 0 } else { 2 };
        return Some((base, axis));
    }
    None
}

/// Encodes `(base_id, axis)` (`0=X, 1=Y, 2=Z`) into a chain [`BlockStateId`].
#[must_use]
pub const fn chain_state(base_id: u16, axis: u8) -> Option<BlockStateId> {
    if base_id < 1411 || base_id > 1419 {
        return None;
    }
    let idx = base_id - 1411;
    match axis {
        0 => Some(BlockStateId::new(CHAIN_FIRST + idx * 2)),
        2 => Some(BlockStateId::new(CHAIN_FIRST + idx * 2 + 1)),
        _ => Some(BlockStateId::new(base_id)),
    }
}

/// Decodes a ladder state into its outward horizontal facing.
#[must_use]
pub const fn ladder_facing(id: BlockStateId) -> Option<HorizontalFacing> {
    let raw = id.get();
    if raw == 1388 {
        return Some(HorizontalFacing::North);
    }
    if raw >= LADDER_FIRST && raw < LADDER_FIRST + 3 {
        return Some(match raw - LADDER_FIRST {
            0 => HorizontalFacing::East,
            1 => HorizontalFacing::South,
            _ => HorizontalFacing::West,
        });
    }
    None
}

/// Encodes a ladder [`HorizontalFacing`] into its [`BlockStateId`].
#[must_use]
pub const fn ladder_state(facing: HorizontalFacing) -> BlockStateId {
    match facing {
        HorizontalFacing::North => BlockStateId::new(1388),
        HorizontalFacing::East => BlockStateId::new(LADDER_FIRST),
        HorizontalFacing::South => BlockStateId::new(LADDER_FIRST + 1),
        HorizontalFacing::West => BlockStateId::new(LADDER_FIRST + 2),
    }
}

const fn rod_index(base_id: u16) -> Option<u16> {
    if base_id == 1534 {
        Some(0)
    } else if base_id >= 1686 && base_id <= 1693 {
        Some(1 + (base_id - 1686))
    } else {
        None
    }
}

const fn rod_base_from_index(idx: u16) -> u16 {
    if idx == 0 {
        1534
    } else {
        1686 + (idx - 1)
    }
}

/// Decodes an end-rod or lightning-rod state into `(base_id, dir_index 0..=5)`.
#[must_use]
pub const fn rod_props(id: BlockStateId) -> Option<(u16, u8)> {
    let raw = id.get();
    if rod_index(raw).is_some() {
        return Some((raw, 0));
    }
    if raw >= ROD_FIRST && raw < ROD_FIRST + 9 * 5 {
        let off = raw - ROD_FIRST;
        let base = rod_base_from_index(off / 5);
        let dir = ((off % 5) + 1) as u8;
        return Some((base, dir));
    }
    None
}

/// Encodes `(base_id, dir_index 0..=5)` into a rod [`BlockStateId`].
#[must_use]
pub const fn rod_state(base_id: u16, dir_idx: u8) -> Option<BlockStateId> {
    let Some(idx) = rod_index(base_id) else {
        return None;
    };
    if dir_idx == 0 || dir_idx > 5 {
        Some(BlockStateId::new(base_id))
    } else {
        Some(BlockStateId::new(
            ROD_FIRST + idx * 5 + (dir_idx as u16) - 1,
        ))
    }
}

/// Decodes a pointed-dripstone state into `(thickness 0..=3, pointing_up)`.
#[must_use]
pub const fn dripstone_props(id: BlockStateId) -> Option<(u8, bool)> {
    let raw = id.get();
    if raw == 1694 {
        return Some((0, false));
    }
    if raw >= DRIPSTONE_FIRST && raw < DRIPSTONE_FIRST + 4 {
        return Some(match raw - DRIPSTONE_FIRST {
            0 => (1, false),
            1 => (2, false),
            2 => (0, true),
            _ => (3, true),
        });
    }
    None
}

/// Decodes a segmented floor cover (`pink_petals`, `wildflowers`, `leaf_litter`)
/// into `(base_id, count 1..=4)`.
#[must_use]
pub const fn segmented_cover_props(id: BlockStateId) -> Option<(u16, u8)> {
    let raw = id.get();
    if raw >= 1699 && raw <= 1701 {
        return Some((raw, 1));
    }
    if raw >= COVER_FIRST && raw < COVER_FIRST + 9 {
        let off = raw - COVER_FIRST;
        let base = 1699 + off / 3;
        let count = ((off % 3) + 2) as u8;
        return Some((base, count));
    }
    None
}

/// Encodes `(base_id, count 1..=4)` for `pink_petals`, `wildflowers`, or `leaf_litter`.
#[must_use]
pub const fn segmented_cover_state(base_id: u16, count: u8) -> Option<BlockStateId> {
    if base_id < 1699 || base_id > 1701 {
        return None;
    }
    let c = if count < 1 {
        1
    } else if count > 4 {
        4
    } else {
        count
    };
    if c == 1 {
        Some(BlockStateId::new(base_id))
    } else {
        Some(BlockStateId::new(
            COVER_FIRST + (base_id - 1699) * 3 + (c as u16) - 2,
        ))
    }
}

/// Decodes a snow-layer block state into `layers` (`1..=8`).
#[must_use]
pub const fn snow_layers(id: BlockStateId) -> Option<u8> {
    let raw = id.get();
    if raw == 1391 {
        return Some(1);
    }
    if raw >= SNOW_FIRST && raw < SNOW_FIRST + 7 {
        return Some((raw - SNOW_FIRST + 2) as u8);
    }
    None
}

/// Encodes snow `layers` (`1..=8`) into its [`BlockStateId`].
#[must_use]
pub const fn snow_layer_state(layers: u8) -> BlockStateId {
    let l = if layers < 1 {
        1
    } else if layers > 8 {
        8
    } else {
        layers
    };
    if l == 1 {
        BlockStateId::new(1391)
    } else {
        BlockStateId::new(SNOW_FIRST + (l as u16) - 2)
    }
}

/// Returns `true` if `id` is any of the 26 built-in wall blocks.
#[must_use]
pub const fn is_wall(id: BlockStateId) -> bool {
    let r = id.get();
    r >= 1111 && r <= 1136
}

/// Returns `true` if `id` is any of the 13 built-in fence blocks.
#[must_use]
pub const fn is_fence(id: BlockStateId) -> bool {
    let r = id.get();
    r >= 1137 && r <= 1149
}

/// Returns `true` if `id` is a nether-brick fence (connects only to nether-brick fences/gates/solids).
#[must_use]
pub const fn is_nether_brick_fence(id: BlockStateId) -> bool {
    id.get() == 1138
}

/// Returns `true` if `id` is any glass pane or iron/copper bars block.
#[must_use]
pub const fn is_pane_or_bars(id: BlockStateId) -> bool {
    let r = id.get();
    r == 1420 || (r >= 1501 && r <= 1516) || (r >= 1402 && r <= 1410)
}

/// Returns `true` if `id` is a flower pot or potted plant.
#[must_use]
pub const fn is_potted_or_pot(id: BlockStateId) -> bool {
    let r = id.get();
    (r >= 1446 && r <= 1475)
        || r == 1588
        || (r >= 1629 && r <= 1632)
        || r == 1706
        || r == 1707
        || r == 1718
        || r == 1719
}

/// Returns `true` if `id` is a standing or wall mob head / skull.
#[must_use]
pub const fn is_head_or_skull(id: BlockStateId) -> bool {
    let r = id.get();
    r >= 1478 && r <= 1491
}

/// Returns `true` if `id` is a wall-mounted mob head / skull.
#[must_use]
pub const fn is_wall_head_or_skull(id: BlockStateId) -> bool {
    let r = id.get();
    matches!(r, 1479 | 1481 | 1483 | 1485 | 1487 | 1489 | 1491)
}

/// Returns `true` if `id` is a shelf block (`*_shelf` or `chiseled_bookshelf`).
#[must_use]
pub const fn is_shelf(id: BlockStateId) -> bool {
    let r = id.get();
    (r >= 1350 && r <= 1361) || r == 1381
}

/// Returns `true` if `id` is an amethyst bud or cluster.
#[must_use]
pub const fn is_amethyst_bud(id: BlockStateId) -> bool {
    let r = id.get();
    r >= 1652 && r <= 1655
}

/// Returns `true` if `id` is a vine, glow lichen, sculk vein, or resin clump surface cling block.
#[must_use]
pub const fn is_surface_cling(id: BlockStateId) -> bool {
    matches!(id.get(), 1425 | 1426 | 1427 | 1659)
}

/// Returns `true` if `id` is a non-block coral or coral fan.
#[must_use]
pub const fn is_coral_fan_or_plant(id: BlockStateId) -> bool {
    let r = id.get();
    r >= 1554 && r <= 1583
}

/// Maps any Wave 4 appended state back to its canonical base state for tile/material lookup.
#[must_use]
pub const fn wave4_base_state(id: BlockStateId) -> BlockStateId {
    if let Some((base, _, _)) = stairs_props(id) {
        return BlockStateId::new(base);
    }
    if let Some((base, _, _)) = candle_props(id) {
        return BlockStateId::new(base);
    }
    if let Some((base, _)) = candle_cake_props(id) {
        return BlockStateId::new(base);
    }
    if cake_bites(id).is_some() {
        return BlockStateId::new(1400);
    }
    if let Some((base, _)) = lantern_props(id) {
        return BlockStateId::new(base);
    }
    if let Some((base, _)) = chain_props(id) {
        return BlockStateId::new(base);
    }
    if ladder_facing(id).is_some() {
        return BlockStateId::new(1388);
    }
    if let Some((base, _)) = rod_props(id) {
        return BlockStateId::new(base);
    }
    if dripstone_props(id).is_some() {
        return BlockStateId::new(1694);
    }
    if let Some((base, _)) = segmented_cover_props(id) {
        return BlockStateId::new(base);
    }
    if snow_layers(id).is_some() {
        return BlockStateId::new(1391);
    }
    id
}
