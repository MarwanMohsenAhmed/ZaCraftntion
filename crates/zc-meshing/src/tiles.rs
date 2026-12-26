//! Texture tile ID assignment table and per-face material selection for builtin blocks.

use zc_registry::{builtin, BlockStateId};
use zc_world::Direction;

use crate::vertex::TintChannel;

/// Total number of builtin tile IDs (`0..=39`; tint mask is 64-bit, atlas 8x8).
pub const BUILTIN_TILE_COUNT: usize = 479;

/// Fallback / missing texture tile (`0`).
pub const MISSING: u16 = 0;
/// Stone (`zc:stone`).
pub const STONE: u16 = 1;
/// Dirt (`zc:dirt`, and `zc:grass_block` bottom).
pub const DIRT: u16 = 2;
/// Grass top (`zc:grass_block` `+Y`, tint-eligible).
pub const GRASS_TOP: u16 = 3;
/// Grass side (`zc:grass_block` horizontal faces).
pub const GRASS_SIDE: u16 = 4;
/// Sand (`zc:sand`).
pub const SAND: u16 = 5;
/// Gravel (`zc:gravel`).
pub const GRAVEL: u16 = 6;
/// Bedrock (`zc:bedrock`).
pub const BEDROCK: u16 = 7;
/// Cobblestone (`zc:cobblestone`).
pub const COBBLESTONE: u16 = 8;
/// Oak log end grain (`zc:oak_log` `+Y`/`-Y`).
pub const OAK_LOG_END: u16 = 9;
/// Oak log bark (`zc:oak_log` horizontal faces).
pub const OAK_LOG_SIDE: u16 = 10;
/// Oak leaves (`zc:oak_leaves`, tint-eligible).
pub const OAK_LEAVES: u16 = 11;
/// Oak planks (`zc:oak_planks`, `zc:oak_slab_bottom`, `zc:oak_slab_top`).
pub const OAK_PLANKS: u16 = 12;
/// Glass (`zc:glass`).
pub const GLASS: u16 = 13;
/// Water (`zc:water`, tint-eligible).
pub const WATER: u16 = 14;
/// Lava (`zc:lava`).
pub const LAVA: u16 = 15;
/// Coal ore (`zc:coal_ore`).
pub const COAL_ORE: u16 = 16;
/// Iron ore (`zc:iron_ore`).
pub const IRON_ORE: u16 = 17;
/// Gold ore (`zc:gold_ore`).
pub const GOLD_ORE: u16 = 18;
/// Diamond ore (`zc:diamond_ore`).
pub const DIAMOND_ORE: u16 = 19;
/// Torch flame tip (`zc:torch` `+Y`).
pub const TORCH_TOP: u16 = 20;
/// Torch shaft side (`zc:torch` horizontal faces).
pub const TORCH_SIDE: u16 = 21;
/// Torch base (`zc:torch` `-Y`).
pub const TORCH_BOTTOM: u16 = 22;
/// Lantern cap/base (`zc:lantern` `+Y`/`-Y`).
pub const LANTERN_CAP: u16 = 23;
/// Lantern glowing side (`zc:lantern` horizontal faces).
pub const LANTERN_SIDE: u16 = 24;
/// Glowstone (`zc:glowstone`).
pub const GLOWSTONE: u16 = 25;
/// Unlit redstone lamp (`zc:redstone_lamp`).
pub const REDSTONE_LAMP_OFF: u16 = 26;
/// Lit redstone lamp (`zc:redstone_lamp_lit`).
pub const REDSTONE_LAMP_ON: u16 = 27;
/// Obsidian (`zc:obsidian`).
pub const OBSIDIAN: u16 = 28;
/// Redstone wire dust (`zc:redstone_wire_*`, emissive above power 0).
pub const REDSTONE_WIRE: u16 = 29;
/// Redstone torch (`zc:redstone_torch` / `_off`).
pub const REDSTONE_TORCH: u16 = 30;
/// Lever (`zc:lever_off` / `zc:lever_on`).
pub const LEVER: u16 = 31;
/// TNT side (`zc:tnt` / `zc:tnt_primed` horizontal faces).
pub const TNT_SIDE: u16 = 32;
/// TNT top/bottom (`zc:tnt` vertical faces).
pub const TNT_TOP: u16 = 33;
/// Piston base side (all faces except the facing face).
pub const PISTON_SIDE: u16 = 34;
/// Piston base facing face.
pub const PISTON_TOP: u16 = 35;
/// Piston head.
pub const PISTON_HEAD: u16 = 36;
/// Impulse command block tile.
pub const COMMAND_BLOCK: u16 = 37;
/// Chain command block tile.
pub const CHAIN_COMMAND_BLOCK: u16 = 38;
/// Repeat command block tile.
pub const REPEAT_COMMAND_BLOCK: u16 = 39;
/// Snowy grass side (`zc:grass_block_snowy` horizontal faces).
pub const GRASS_SNOW_SIDE: u16 = 40;
/// Snow top (`zc:grass_block_snowy` `+Y`; snow layer/block later).
pub const SNOW: u16 = 41;
/// Stripped oak log end grain.
pub const STRIPPED_OAK_LOG_END: u16 = 42;
/// Stripped oak log side.
pub const STRIPPED_OAK_LOG_SIDE: u16 = 43;
/// Crafting table top.
pub const CRAFTING_TABLE_TOP: u16 = 44;
/// Crafting table side.
pub const CRAFTING_TABLE_SIDE: u16 = 45;
/// Crafting table front.
pub const CRAFTING_TABLE_FRONT: u16 = 46;

/// `granite` tile.
pub const GRANITE: u16 = 47;

/// `polished_granite` tile.
pub const POLISHED_GRANITE: u16 = 48;

/// `diorite` tile.
pub const DIORITE: u16 = 49;

/// `polished_diorite` tile.
pub const POLISHED_DIORITE: u16 = 50;

/// `andesite` tile.
pub const ANDESITE: u16 = 51;

/// `polished_andesite` tile.
pub const POLISHED_ANDESITE: u16 = 52;

/// `coarse_dirt` tile.
pub const COARSE_DIRT: u16 = 53;

/// `podzol_top` tile.
pub const PODZOL_TOP: u16 = 54;

/// `podzol_side` tile.
pub const PODZOL_SIDE: u16 = 55;

/// `spruce_planks` tile.
pub const SPRUCE_PLANKS: u16 = 56;

/// `birch_planks` tile.
pub const BIRCH_PLANKS: u16 = 57;

/// `jungle_planks` tile.
pub const JUNGLE_PLANKS: u16 = 58;

/// `acacia_planks` tile.
pub const ACACIA_PLANKS: u16 = 59;

/// `cherry_planks` tile.
pub const CHERRY_PLANKS: u16 = 60;

/// `dark_oak_planks` tile.
pub const DARK_OAK_PLANKS: u16 = 61;
/// `pale_oak_planks` tile.
pub const PALE_OAK_PLANKS: u16 = 62;
/// `mangrove_planks` tile.
pub const MANGROVE_PLANKS: u16 = 63;
/// `bamboo_planks` tile.
pub const BAMBOO_PLANKS: u16 = 64;
/// `bamboo_mosaic` tile.
pub const BAMBOO_MOSAIC: u16 = 65;
/// `pale_oak_log` bark tile.
pub const PALE_OAK_WOOD: u16 = 66;
/// Pale oak log end grain.
pub const PALE_OAK_LOG_END: u16 = 109;
/// Stripped pale oak log end grain.
pub const STRIPPED_PALE_OAK_LOG_END: u16 = 110;
/// Stripped pale oak log side.
pub const STRIPPED_PALE_OAK_LOG_SIDE: u16 = 111;
/// Spruce log end grain.
pub const SPRUCE_LOG_END: u16 = 81;
/// Spruce log bark.
pub const SPRUCE_LOG_SIDE: u16 = 82;
/// Stripped spruce log end grain.
pub const STRIPPED_SPRUCE_LOG_END: u16 = 83;
/// Stripped spruce log side.
pub const STRIPPED_SPRUCE_LOG_SIDE: u16 = 84;

/// Per-species log tiles `[end, side, stripped_end, stripped_side]`,
/// parallel to `builtin::WOOD_SPECIES` (oak, pale oak, spruce).
/// Pale wood is bark on every face until its log form lands.
/// birch log end grain.
pub const BIRCH_LOG_END: u16 = 85;
/// birch log bark.
pub const BIRCH_LOG_SIDE: u16 = 86;
/// Stripped birch log end grain.
pub const STRIPPED_BIRCH_LOG_END: u16 = 87;
/// Stripped birch log side.
pub const STRIPPED_BIRCH_LOG_SIDE: u16 = 88;

/// jungle log end grain.
pub const JUNGLE_LOG_END: u16 = 89;
/// jungle log bark.
pub const JUNGLE_LOG_SIDE: u16 = 90;
/// Stripped jungle log end grain.
pub const STRIPPED_JUNGLE_LOG_END: u16 = 91;
/// Stripped jungle log side.
pub const STRIPPED_JUNGLE_LOG_SIDE: u16 = 92;

/// acacia log end grain.
pub const ACACIA_LOG_END: u16 = 93;
/// acacia log bark.
pub const ACACIA_LOG_SIDE: u16 = 94;
/// Stripped acacia log end grain.
pub const STRIPPED_ACACIA_LOG_END: u16 = 95;
/// Stripped acacia log side.
pub const STRIPPED_ACACIA_LOG_SIDE: u16 = 96;

/// cherry log end grain.
pub const CHERRY_LOG_END: u16 = 97;
/// cherry log bark.
pub const CHERRY_LOG_SIDE: u16 = 98;
/// Stripped cherry log end grain.
pub const STRIPPED_CHERRY_LOG_END: u16 = 99;
/// Stripped cherry log side.
pub const STRIPPED_CHERRY_LOG_SIDE: u16 = 100;

/// `dark_oak` log end grain.
pub const DARK_OAK_LOG_END: u16 = 101;
/// `dark_oak` log bark.
pub const DARK_OAK_LOG_SIDE: u16 = 102;
/// Stripped `dark_oak` log end grain.
pub const STRIPPED_DARK_OAK_LOG_END: u16 = 103;
/// Stripped `dark_oak` log side.
pub const STRIPPED_DARK_OAK_LOG_SIDE: u16 = 104;

/// mangrove log end grain.
pub const MANGROVE_LOG_END: u16 = 105;
/// mangrove log bark.
pub const MANGROVE_LOG_SIDE: u16 = 106;
/// Stripped mangrove log end grain.
pub const STRIPPED_MANGROVE_LOG_END: u16 = 107;
/// Stripped mangrove log side.
pub const STRIPPED_MANGROVE_LOG_SIDE: u16 = 108;

/// Bamboo block end.
pub const BAMBOO_BLOCK_END: u16 = 112;
/// Bamboo block side.
pub const BAMBOO_BLOCK_SIDE: u16 = 113;
/// Stripped bamboo block end.
pub const STRIPPED_BAMBOO_BLOCK_END: u16 = 114;
/// Stripped bamboo block side.
pub const STRIPPED_BAMBOO_BLOCK_SIDE: u16 = 115;
/// Mangrove roots top/bottom.
pub const MANGROVE_ROOTS_TOP: u16 = 116;
/// Mangrove roots side.
pub const MANGROVE_ROOTS_SIDE: u16 = 117;
/// Muddy mangrove roots end.
pub const MUDDY_MANGROVE_ROOTS_TOP: u16 = 118;
/// Muddy mangrove roots side.
pub const MUDDY_MANGROVE_ROOTS_SIDE: u16 = 119;
/// Mud.
pub const MUD: u16 = 120;

/// `spruce_leaves` tile.
pub const SPRUCE_LEAVES: u16 = 121;
/// `birch_leaves` tile.
pub const BIRCH_LEAVES: u16 = 122;
/// `jungle_leaves` tile.
pub const JUNGLE_LEAVES: u16 = 123;
/// `acacia_leaves` tile.
pub const ACACIA_LEAVES: u16 = 124;
/// `cherry_leaves` tile.
pub const CHERRY_LEAVES: u16 = 125;
/// `dark_oak_leaves` tile.
pub const DARK_OAK_LEAVES: u16 = 126;
/// `pale_oak_leaves` tile.
pub const PALE_OAK_LEAVES: u16 = 127;
/// `mangrove_leaves` tile.
pub const MANGROVE_LEAVES: u16 = 128;

/// Tile `azalea_leaves`.
pub const AZALEA_LEAVES: u16 = 129;
/// Tile `flowering_azalea_leaves`.
pub const FLOWERING_AZALEA_LEAVES: u16 = 130;
/// Tile `sponge`.
pub const SPONGE: u16 = 131;
/// Tile `wet_sponge`.
pub const WET_SPONGE: u16 = 132;
/// Tile `lapis_ore`.
pub const LAPIS_ORE: u16 = 133;
/// Tile `deepslate_lapis_ore`.
pub const DEEPSLATE_LAPIS_ORE: u16 = 134;
/// Tile `lapis_block`.
pub const LAPIS_BLOCK: u16 = 135;

/// Tile `sandstone_top`.
pub const SANDSTONE_TOP: u16 = 136;
/// Tile `sandstone`.
pub const SANDSTONE: u16 = 137;
/// Tile `sandstone_bottom`.
pub const SANDSTONE_BOTTOM: u16 = 138;
/// Tile `chiseled_sandstone`.
pub const CHISELED_SANDSTONE: u16 = 139;
/// Tile `cut_sandstone`.
pub const CUT_SANDSTONE: u16 = 140;
/// Tile `note_block`.
pub const NOTE_BLOCK: u16 = 141;

/// Tile `white_wool`.
pub const WHITE_WOOL: u16 = 142;
/// Tile `orange_wool`.
pub const ORANGE_WOOL: u16 = 143;
/// Tile `magenta_wool`.
pub const MAGENTA_WOOL: u16 = 144;
/// Tile `light_blue_wool`.
pub const LIGHT_BLUE_WOOL: u16 = 145;
/// Tile `yellow_wool`.
pub const YELLOW_WOOL: u16 = 146;
/// Tile `lime_wool`.
pub const LIME_WOOL: u16 = 147;
/// Tile `pink_wool`.
pub const PINK_WOOL: u16 = 148;
/// Tile `gray_wool`.
pub const GRAY_WOOL: u16 = 149;
/// Tile `light_gray_wool`.
pub const LIGHT_GRAY_WOOL: u16 = 150;
/// Tile `cyan_wool`.
pub const CYAN_WOOL: u16 = 151;
/// Tile `purple_wool`.
pub const PURPLE_WOOL: u16 = 152;
/// Tile `blue_wool`.
pub const BLUE_WOOL: u16 = 153;
/// Tile `brown_wool`.
pub const BROWN_WOOL: u16 = 154;
/// Tile `green_wool`.
pub const GREEN_WOOL: u16 = 155;
/// Tile `red_wool`.
pub const RED_WOOL: u16 = 156;
/// Tile `black_wool`.
pub const BLACK_WOOL: u16 = 157;

/// Tile `cobweb`.
pub const COBWEB: u16 = 158;
/// Tile `short_grass`.
pub const SHORT_GRASS: u16 = 159;
/// Tile `fern`.
pub const FERN: u16 = 160;
/// Tile `dead_bush`.
pub const DEAD_BUSH: u16 = 161;
/// Tile `bush`.
pub const BUSH: u16 = 162;
/// Tile `short_dry_grass`.
pub const SHORT_DRY_GRASS: u16 = 163;

/// Tile `dandelion`.
pub const DANDELION: u16 = 164;
/// Tile `golden_dandelion`.
pub const GOLDEN_DANDELION: u16 = 165;
/// Tile `torchflower`.
pub const TORCHFLOWER: u16 = 166;
/// Tile `poppy`.
pub const POPPY: u16 = 167;
/// Tile `blue_orchid`.
pub const BLUE_ORCHID: u16 = 168;
/// Tile `allium`.
pub const ALLIUM: u16 = 169;
/// Tile `azure_bluet`.
pub const AZURE_BLUET: u16 = 170;
/// Tile `red_tulip`.
pub const RED_TULIP: u16 = 171;
/// Tile `orange_tulip`.
pub const ORANGE_TULIP: u16 = 172;
/// Tile `white_tulip`.
pub const WHITE_TULIP: u16 = 173;
/// Tile `pink_tulip`.
pub const PINK_TULIP: u16 = 174;
/// Tile `oxeye_daisy`.
pub const OXEYE_DAISY: u16 = 175;
/// Tile `cornflower`.
pub const CORNFLOWER: u16 = 176;
/// Tile `wither_rose`.
pub const WITHER_ROSE: u16 = 177;
/// Tile `lily_of_the_valley`.
pub const LILY_OF_THE_VALLEY: u16 = 178;
/// Tile `brown_mushroom`.
pub const BROWN_MUSHROOM: u16 = 179;
/// Tile `red_mushroom`.
pub const RED_MUSHROOM: u16 = 180;

/// Tile `gold_block`.
pub const GOLD_BLOCK: u16 = 181;
/// Tile `iron_block`.
pub const IRON_BLOCK: u16 = 182;
/// Tile `bricks`.
pub const BRICKS: u16 = 183;
/// Tile `bookshelf`.
pub const BOOKSHELF: u16 = 184;
/// Tile `mossy_cobblestone`.
pub const MOSSY_COBBLESTONE: u16 = 185;
/// Tile `diamond_block`.
pub const DIAMOND_BLOCK: u16 = 186;
/// Tile `deepslate_diamond_ore`.
pub const DEEPSLATE_DIAMOND_ORE: u16 = 187;

/// Tile `farmland`.
pub const FARMLAND: u16 = 188;
/// Tile `farmland_moist`.
pub const FARMLAND_MOIST: u16 = 189;
/// Tile `wheat_stage0`.
pub const WHEAT_STAGE0: u16 = 190;
/// Tile `wheat_stage1`.
pub const WHEAT_STAGE1: u16 = 191;
/// Tile `wheat_stage2`.
pub const WHEAT_STAGE2: u16 = 192;
/// Tile `wheat_stage3`.
pub const WHEAT_STAGE3: u16 = 193;
/// Tile `wheat_stage4`.
pub const WHEAT_STAGE4: u16 = 194;
/// Tile `wheat_stage5`.
pub const WHEAT_STAGE5: u16 = 195;
/// Tile `wheat_stage6`.
pub const WHEAT_STAGE6: u16 = 196;
/// Tile `wheat_stage7`.
pub const WHEAT_STAGE7: u16 = 197;
/// Tile `redstone_ore`.
pub const REDSTONE_ORE: u16 = 198;
/// Tile `deepslate_redstone_ore`.
pub const DEEPSLATE_REDSTONE_ORE: u16 = 199;

/// Tile `stone_bricks`.
pub const STONE_BRICKS: u16 = 200;
/// Tile `mossy_stone_bricks`.
pub const MOSSY_STONE_BRICKS: u16 = 201;
/// Tile `cracked_stone_bricks`.
pub const CRACKED_STONE_BRICKS: u16 = 202;
/// Tile `chiseled_stone_bricks`.
pub const CHISELED_STONE_BRICKS: u16 = 203;
/// Tile `clay`.
pub const CLAY: u16 = 204;
/// Tile `terracotta`.
pub const TERRACOTTA: u16 = 205;

/// Tile `netherrack`.
pub const NETHERRACK: u16 = 206;
/// Tile `soul_sand`.
pub const SOUL_SAND: u16 = 207;
/// Tile `pumpkin_top`.
pub const PUMPKIN_TOP: u16 = 208;
/// Tile `pumpkin_side`.
pub const PUMPKIN_SIDE: u16 = 209;
/// Tile `carved_pumpkin`.
pub const CARVED_PUMPKIN: u16 = 210;
/// Tile `melon_top`.
pub const MELON_TOP: u16 = 211;
/// Tile `melon_side`.
pub const MELON_SIDE: u16 = 212;
/// Tile `mycelium_top`.
pub const MYCELIUM_TOP: u16 = 213;
/// Tile `mycelium_side`.
pub const MYCELIUM_SIDE: u16 = 214;
/// Tile `nether_bricks`.
pub const NETHER_BRICKS: u16 = 215;

/// Tile `end_stone`.
pub const END_STONE: u16 = 216;
/// Tile `end_stone_bricks`.
pub const END_STONE_BRICKS: u16 = 217;
/// Tile `prismarine`.
pub const PRISMARINE: u16 = 218;
/// Tile `prismarine_bricks`.
pub const PRISMARINE_BRICKS: u16 = 219;
/// Tile `dark_prismarine`.
pub const DARK_PRISMARINE: u16 = 220;
/// Tile `hay_block_top`.
pub const HAY_BLOCK_TOP: u16 = 221;
/// Tile `hay_block_side`.
pub const HAY_BLOCK_SIDE: u16 = 222;
/// Tile `bone_block_top`.
pub const BONE_BLOCK_TOP: u16 = 223;
/// Tile `bone_block_side`.
pub const BONE_BLOCK_SIDE: u16 = 224;

/// Tile `purpur_block`.
pub const PURPUR_BLOCK: u16 = 225;
/// Tile `purpur_pillar_top`.
pub const PURPUR_PILLAR_TOP: u16 = 226;
/// Tile `purpur_pillar_side`.
pub const PURPUR_PILLAR_SIDE: u16 = 227;
/// Tile `quartz_block_top`.
pub const QUARTZ_BLOCK_TOP: u16 = 228;
/// Tile `quartz_block_side`.
pub const QUARTZ_BLOCK_SIDE: u16 = 229;
/// Tile `quartz_block_bottom`.
pub const QUARTZ_BLOCK_BOTTOM: u16 = 230;
/// Tile `chiseled_quartz_block_top`.
pub const CHISELED_QUARTZ_BLOCK_TOP: u16 = 231;
/// Tile `chiseled_quartz_block`.
pub const CHISELED_QUARTZ_BLOCK: u16 = 232;
/// Tile `quartz_pillar_top`.
pub const QUARTZ_PILLAR_TOP: u16 = 233;
/// Tile `quartz_pillar_side`.
pub const QUARTZ_PILLAR_SIDE: u16 = 234;
/// Tile `magma`.
pub const MAGMA: u16 = 235;
/// Tile `nether_wart_block`.
pub const NETHER_WART_BLOCK: u16 = 236;

/// Tile `white_concrete`.
pub const WHITE_CONCRETE: u16 = 237;
/// Tile `orange_concrete`.
pub const ORANGE_CONCRETE: u16 = 238;
/// Tile `magenta_concrete`.
pub const MAGENTA_CONCRETE: u16 = 239;
/// Tile `light_blue_concrete`.
pub const LIGHT_BLUE_CONCRETE: u16 = 240;
/// Tile `yellow_concrete`.
pub const YELLOW_CONCRETE: u16 = 241;
/// Tile `lime_concrete`.
pub const LIME_CONCRETE: u16 = 242;
/// Tile `pink_concrete`.
pub const PINK_CONCRETE: u16 = 243;
/// Tile `gray_concrete`.
pub const GRAY_CONCRETE: u16 = 244;
/// Tile `light_gray_concrete`.
pub const LIGHT_GRAY_CONCRETE: u16 = 245;
/// Tile `cyan_concrete`.
pub const CYAN_CONCRETE: u16 = 246;
/// Tile `purple_concrete`.
pub const PURPLE_CONCRETE: u16 = 247;
/// Tile `blue_concrete`.
pub const BLUE_CONCRETE: u16 = 248;
/// Tile `brown_concrete`.
pub const BROWN_CONCRETE: u16 = 249;
/// Tile `green_concrete`.
pub const GREEN_CONCRETE: u16 = 250;
/// Tile `red_concrete`.
pub const RED_CONCRETE: u16 = 251;
/// Tile `black_concrete`.
pub const BLACK_CONCRETE: u16 = 252;

/// Tile `white_concrete_powder`.
pub const WHITE_CONCRETE_POWDER: u16 = 253;
/// Tile `orange_concrete_powder`.
pub const ORANGE_CONCRETE_POWDER: u16 = 254;
/// Tile `magenta_concrete_powder`.
pub const MAGENTA_CONCRETE_POWDER: u16 = 255;
/// Tile `light_blue_concrete_powder`.
pub const LIGHT_BLUE_CONCRETE_POWDER: u16 = 256;
/// Tile `yellow_concrete_powder`.
pub const YELLOW_CONCRETE_POWDER: u16 = 257;
/// Tile `lime_concrete_powder`.
pub const LIME_CONCRETE_POWDER: u16 = 258;
/// Tile `pink_concrete_powder`.
pub const PINK_CONCRETE_POWDER: u16 = 259;
/// Tile `gray_concrete_powder`.
pub const GRAY_CONCRETE_POWDER: u16 = 260;
/// Tile `light_gray_concrete_powder`.
pub const LIGHT_GRAY_CONCRETE_POWDER: u16 = 261;
/// Tile `cyan_concrete_powder`.
pub const CYAN_CONCRETE_POWDER: u16 = 262;
/// Tile `purple_concrete_powder`.
pub const PURPLE_CONCRETE_POWDER: u16 = 263;
/// Tile `blue_concrete_powder`.
pub const BLUE_CONCRETE_POWDER: u16 = 264;
/// Tile `brown_concrete_powder`.
pub const BROWN_CONCRETE_POWDER: u16 = 265;
/// Tile `green_concrete_powder`.
pub const GREEN_CONCRETE_POWDER: u16 = 266;
/// Tile `red_concrete_powder`.
pub const RED_CONCRETE_POWDER: u16 = 267;
/// Tile `black_concrete_powder`.
pub const BLACK_CONCRETE_POWDER: u16 = 268;

/// Tile `white_terracotta`.
pub const WHITE_TERRACOTTA: u16 = 269;
/// Tile `orange_terracotta`.
pub const ORANGE_TERRACOTTA: u16 = 270;
/// Tile `magenta_terracotta`.
pub const MAGENTA_TERRACOTTA: u16 = 271;
/// Tile `light_blue_terracotta`.
pub const LIGHT_BLUE_TERRACOTTA: u16 = 272;
/// Tile `yellow_terracotta`.
pub const YELLOW_TERRACOTTA: u16 = 273;
/// Tile `lime_terracotta`.
pub const LIME_TERRACOTTA: u16 = 274;
/// Tile `pink_terracotta`.
pub const PINK_TERRACOTTA: u16 = 275;
/// Tile `gray_terracotta`.
pub const GRAY_TERRACOTTA: u16 = 276;
/// Tile `light_gray_terracotta`.
pub const LIGHT_GRAY_TERRACOTTA: u16 = 277;
/// Tile `cyan_terracotta`.
pub const CYAN_TERRACOTTA: u16 = 278;
/// Tile `purple_terracotta`.
pub const PURPLE_TERRACOTTA: u16 = 279;
/// Tile `blue_terracotta`.
pub const BLUE_TERRACOTTA: u16 = 280;
/// Tile `brown_terracotta`.
pub const BROWN_TERRACOTTA: u16 = 281;
/// Tile `green_terracotta`.
pub const GREEN_TERRACOTTA: u16 = 282;
/// Tile `red_terracotta`.
pub const RED_TERRACOTTA: u16 = 283;
/// Tile `black_terracotta`.
pub const BLACK_TERRACOTTA: u16 = 284;

/// Tile `white_glazed_terracotta`.
pub const WHITE_GLAZED_TERRACOTTA: u16 = 285;
/// Tile `orange_glazed_terracotta`.
pub const ORANGE_GLAZED_TERRACOTTA: u16 = 286;
/// Tile `magenta_glazed_terracotta`.
pub const MAGENTA_GLAZED_TERRACOTTA: u16 = 287;
/// Tile `light_blue_glazed_terracotta`.
pub const LIGHT_BLUE_GLAZED_TERRACOTTA: u16 = 288;
/// Tile `yellow_glazed_terracotta`.
pub const YELLOW_GLAZED_TERRACOTTA: u16 = 289;
/// Tile `lime_glazed_terracotta`.
pub const LIME_GLAZED_TERRACOTTA: u16 = 290;
/// Tile `pink_glazed_terracotta`.
pub const PINK_GLAZED_TERRACOTTA: u16 = 291;
/// Tile `gray_glazed_terracotta`.
pub const GRAY_GLAZED_TERRACOTTA: u16 = 292;
/// Tile `light_gray_glazed_terracotta`.
pub const LIGHT_GRAY_GLAZED_TERRACOTTA: u16 = 293;
/// Tile `cyan_glazed_terracotta`.
pub const CYAN_GLAZED_TERRACOTTA: u16 = 294;
/// Tile `purple_glazed_terracotta`.
pub const PURPLE_GLAZED_TERRACOTTA: u16 = 295;
/// Tile `blue_glazed_terracotta`.
pub const BLUE_GLAZED_TERRACOTTA: u16 = 296;
/// Tile `brown_glazed_terracotta`.
pub const BROWN_GLAZED_TERRACOTTA: u16 = 297;
/// Tile `green_glazed_terracotta`.
pub const GREEN_GLAZED_TERRACOTTA: u16 = 298;
/// Tile `red_glazed_terracotta`.
pub const RED_GLAZED_TERRACOTTA: u16 = 299;
/// Tile `black_glazed_terracotta`.
pub const BLACK_GLAZED_TERRACOTTA: u16 = 300;

/// Tile `white_stained_glass`.
pub const WHITE_STAINED_GLASS: u16 = 301;
/// Tile `orange_stained_glass`.
pub const ORANGE_STAINED_GLASS: u16 = 302;
/// Tile `magenta_stained_glass`.
pub const MAGENTA_STAINED_GLASS: u16 = 303;
/// Tile `light_blue_stained_glass`.
pub const LIGHT_BLUE_STAINED_GLASS: u16 = 304;
/// Tile `yellow_stained_glass`.
pub const YELLOW_STAINED_GLASS: u16 = 305;
/// Tile `lime_stained_glass`.
pub const LIME_STAINED_GLASS: u16 = 306;
/// Tile `pink_stained_glass`.
pub const PINK_STAINED_GLASS: u16 = 307;
/// Tile `gray_stained_glass`.
pub const GRAY_STAINED_GLASS: u16 = 308;
/// Tile `light_gray_stained_glass`.
pub const LIGHT_GRAY_STAINED_GLASS: u16 = 309;
/// Tile `cyan_stained_glass`.
pub const CYAN_STAINED_GLASS: u16 = 310;
/// Tile `purple_stained_glass`.
pub const PURPLE_STAINED_GLASS: u16 = 311;
/// Tile `blue_stained_glass`.
pub const BLUE_STAINED_GLASS: u16 = 312;
/// Tile `brown_stained_glass`.
pub const BROWN_STAINED_GLASS: u16 = 313;
/// Tile `green_stained_glass`.
pub const GREEN_STAINED_GLASS: u16 = 314;
/// Tile `red_stained_glass`.
pub const RED_STAINED_GLASS: u16 = 315;
/// Tile `black_stained_glass`.
pub const BLACK_STAINED_GLASS: u16 = 316;

/// Tile `coal_block`.
pub const COAL_BLOCK: u16 = 317;
/// Tile `redstone_block`.
pub const REDSTONE_BLOCK: u16 = 318;
/// Tile `emerald_ore`.
pub const EMERALD_ORE: u16 = 319;
/// Tile `deepslate_emerald_ore`.
pub const DEEPSLATE_EMERALD_ORE: u16 = 320;
/// Tile `emerald_block`.
pub const EMERALD_BLOCK: u16 = 321;
/// Tile `blackstone`.
pub const BLACKSTONE: u16 = 322;
/// Tile `polished_blackstone`.
pub const POLISHED_BLACKSTONE: u16 = 323;
/// Tile `polished_blackstone_bricks`.
pub const POLISHED_BLACKSTONE_BRICKS: u16 = 324;
/// Tile `gilded_blackstone`.
pub const GILDED_BLACKSTONE: u16 = 325;
/// Tile `basalt_top`.
pub const BASALT_TOP: u16 = 326;
/// Tile `basalt_side`.
pub const BASALT_SIDE: u16 = 327;
/// Tile `smooth_basalt`.
pub const SMOOTH_BASALT: u16 = 328;

/// Tile `copper_ore`.
pub const COPPER_ORE: u16 = 329;
/// Tile `deepslate_copper_ore`.
pub const DEEPSLATE_COPPER_ORE: u16 = 330;
/// Tile `raw_copper_block`.
pub const RAW_COPPER_BLOCK: u16 = 331;
/// Tile `deepslate_top`.
pub const DEEPSLATE_TOP: u16 = 332;
/// Tile `deepslate`.
pub const DEEPSLATE: u16 = 333;
/// Tile `cobbled_deepslate`.
pub const COBBLED_DEEPSLATE: u16 = 334;
/// Tile `polished_deepslate`.
pub const POLISHED_DEEPSLATE: u16 = 335;
/// Tile `deepslate_bricks`.
pub const DEEPSLATE_BRICKS: u16 = 336;
/// Tile `deepslate_tiles`.
pub const DEEPSLATE_TILES: u16 = 337;
/// Tile `tuff`.
pub const TUFF: u16 = 338;
/// Tile `polished_tuff`.
pub const POLISHED_TUFF: u16 = 339;
/// Tile `tuff_bricks`.
pub const TUFF_BRICKS: u16 = 340;
/// Tile `calcite`.
pub const CALCITE: u16 = 341;
/// Tile `amethyst_block`.
pub const AMETHYST_BLOCK: u16 = 342;
/// Tile `budding_amethyst`.
pub const BUDDING_AMETHYST: u16 = 343;

/// Tile `moss_block`.
pub const MOSS_BLOCK: u16 = 344;
/// Tile `dripstone_block`.
pub const DRIPSTONE_BLOCK: u16 = 345;
/// Tile `packed_mud`.
pub const PACKED_MUD: u16 = 346;
/// Tile `mud_bricks`.
pub const MUD_BRICKS: u16 = 347;
/// Tile `sculk`.
pub const SCULK: u16 = 348;

/// Tile `packed_ice`.
pub const PACKED_ICE: u16 = 349;
/// Tile `blue_ice`.
pub const BLUE_ICE: u16 = 350;
/// Tile `powder_snow`.
pub const POWDER_SNOW: u16 = 351;

/// Tile `ice`.
pub const ICE: u16 = 352;

/// Tile `soul_soil`.
pub const SOUL_SOIL: u16 = 353;
/// Tile `warped_wart_block`.
pub const WARPED_WART_BLOCK: u16 = 354;
/// Tile `shroomlight`.
pub const SHROOMLIGHT: u16 = 355;
/// Tile `crying_obsidian`.
pub const CRYING_OBSIDIAN: u16 = 356;
/// Tile `ancient_debris_top`.
pub const ANCIENT_DEBRIS_TOP: u16 = 357;
/// Tile `ancient_debris_side`.
pub const ANCIENT_DEBRIS_SIDE: u16 = 358;
/// Tile `netherite_block`.
pub const NETHERITE_BLOCK: u16 = 359;
/// Tile `lodestone_top`.
pub const LODESTONE_TOP: u16 = 360;
/// Tile `lodestone_side`.
pub const LODESTONE_SIDE: u16 = 361;

/// Tile `sea_lantern`.
pub const SEA_LANTERN: u16 = 362;
/// Tile `tube_coral_block`.
pub const TUBE_CORAL_BLOCK: u16 = 363;
/// Tile `brain_coral_block`.
pub const BRAIN_CORAL_BLOCK: u16 = 364;
/// Tile `bubble_coral_block`.
pub const BUBBLE_CORAL_BLOCK: u16 = 365;
/// Tile `fire_coral_block`.
pub const FIRE_CORAL_BLOCK: u16 = 366;
/// Tile `horn_coral_block`.
pub const HORN_CORAL_BLOCK: u16 = 367;
/// Tile `dead_tube_coral_block`.
pub const DEAD_TUBE_CORAL_BLOCK: u16 = 368;
/// Tile `dead_brain_coral_block`.
pub const DEAD_BRAIN_CORAL_BLOCK: u16 = 369;
/// Tile `dead_bubble_coral_block`.
pub const DEAD_BUBBLE_CORAL_BLOCK: u16 = 370;
/// Tile `dead_fire_coral_block`.
pub const DEAD_FIRE_CORAL_BLOCK: u16 = 371;
/// Tile `dead_horn_coral_block`.
pub const DEAD_HORN_CORAL_BLOCK: u16 = 372;

/// Tile `copper_block`.
pub const COPPER_BLOCK: u16 = 373;
/// Tile `cut_copper`.
pub const CUT_COPPER: u16 = 374;
/// Tile `chiseled_copper`.
pub const CHISELED_COPPER: u16 = 375;
/// Tile `copper_grate`.
pub const COPPER_GRATE: u16 = 376;
/// Tile `exposed_copper`.
pub const EXPOSED_COPPER: u16 = 377;
/// Tile `exposed_cut_copper`.
pub const EXPOSED_CUT_COPPER: u16 = 378;
/// Tile `exposed_chiseled_copper`.
pub const EXPOSED_CHISELED_COPPER: u16 = 379;
/// Tile `exposed_copper_grate`.
pub const EXPOSED_COPPER_GRATE: u16 = 380;
/// Tile `weathered_copper`.
pub const WEATHERED_COPPER: u16 = 381;
/// Tile `weathered_cut_copper`.
pub const WEATHERED_CUT_COPPER: u16 = 382;
/// Tile `weathered_chiseled_copper`.
pub const WEATHERED_CHISELED_COPPER: u16 = 383;
/// Tile `weathered_copper_grate`.
pub const WEATHERED_COPPER_GRATE: u16 = 384;
/// Tile `oxidized_copper`.
pub const OXIDIZED_COPPER: u16 = 385;
/// Tile `oxidized_cut_copper`.
pub const OXIDIZED_CUT_COPPER: u16 = 386;
/// Tile `oxidized_chiseled_copper`.
pub const OXIDIZED_CHISELED_COPPER: u16 = 387;
/// Tile `oxidized_copper_grate`.
pub const OXIDIZED_COPPER_GRATE: u16 = 388;

/// Tile `resin_block`.
pub const RESIN_BLOCK: u16 = 389;
/// Tile `resin_bricks`.
pub const RESIN_BRICKS: u16 = 390;
/// Tile `pale_moss_block`.
pub const PALE_MOSS_BLOCK: u16 = 391;
/// Tile `creaking_heart_top`.
pub const CREAKING_HEART_TOP: u16 = 392;
/// Tile `creaking_heart`.
pub const CREAKING_HEART: u16 = 393;

/// Tile `slime_block`.
pub const SLIME_BLOCK: u16 = 394;
/// Tile `honey_block_top`.
pub const HONEY_BLOCK_TOP: u16 = 395;
/// Tile `honey_block_side`.
pub const HONEY_BLOCK_SIDE: u16 = 396;
/// Tile `honey_block_bottom`.
pub const HONEY_BLOCK_BOTTOM: u16 = 397;
/// Tile `target_top`.
pub const TARGET_TOP: u16 = 398;
/// Tile `target_side`.
pub const TARGET_SIDE: u16 = 399;

/// Tile `cartography_table_top`.
pub const CARTOGRAPHY_TABLE_TOP: u16 = 400;
/// Tile `cartography_table_side1`.
pub const CARTOGRAPHY_TABLE_SIDE1: u16 = 401;
/// Tile `fletching_table_top`.
pub const FLETCHING_TABLE_TOP: u16 = 402;
/// Tile `fletching_table_side`.
pub const FLETCHING_TABLE_SIDE: u16 = 403;
/// Tile `smithing_table_top`.
pub const SMITHING_TABLE_TOP: u16 = 404;
/// Tile `smithing_table_side`.
pub const SMITHING_TABLE_SIDE: u16 = 405;
/// Tile `smithing_table_bottom`.
pub const SMITHING_TABLE_BOTTOM: u16 = 406;
/// Tile `loom_top`.
pub const LOOM_TOP: u16 = 407;
/// Tile `loom_side`.
pub const LOOM_SIDE: u16 = 408;

/// Tile `barrel_top`.
pub const BARREL_TOP: u16 = 409;
/// Tile `barrel_side`.
pub const BARREL_SIDE: u16 = 410;
/// Tile `barrel_bottom`.
pub const BARREL_BOTTOM: u16 = 411;

/// Tile `cactus_top`.
pub const CACTUS_TOP: u16 = 412;
/// Tile `cactus_side`.
pub const CACTUS_SIDE: u16 = 413;
/// Tile `cactus_bottom`.
pub const CACTUS_BOTTOM: u16 = 414;

/// Tile `rooted_dirt`.
pub const ROOTED_DIRT: u16 = 415;

/// Tile `smooth_stone`.
pub const SMOOTH_STONE: u16 = 416;
/// Tile `red_sandstone_top`.
pub const RED_SANDSTONE_TOP: u16 = 417;
/// Tile `red_sandstone`.
pub const RED_SANDSTONE: u16 = 418;
/// Tile `red_sandstone_bottom`.
pub const RED_SANDSTONE_BOTTOM: u16 = 419;
/// Tile `chiseled_red_sandstone`.
pub const CHISELED_RED_SANDSTONE: u16 = 420;
/// Tile `cut_red_sandstone`.
pub const CUT_RED_SANDSTONE: u16 = 421;

/// Tile `crimson_nylium`.
pub const CRIMSON_NYLIUM: u16 = 422;
/// Tile `crimson_nylium_side`.
pub const CRIMSON_NYLIUM_SIDE: u16 = 423;
/// Tile `warped_nylium`.
pub const WARPED_NYLIUM: u16 = 424;
/// Tile `warped_nylium_side`.
pub const WARPED_NYLIUM_SIDE: u16 = 425;
/// Tile `chiseled_nether_bricks`.
pub const CHISELED_NETHER_BRICKS: u16 = 426;
/// Tile `cracked_nether_bricks`.
pub const CRACKED_NETHER_BRICKS: u16 = 427;
/// Tile `red_nether_bricks`.
pub const RED_NETHER_BRICKS: u16 = 428;

/// Tile `crimson_planks`.
pub const CRIMSON_PLANKS: u16 = 429;
/// Tile `warped_planks`.
pub const WARPED_PLANKS: u16 = 430;
/// Tile `polished_basalt_top`.
pub const POLISHED_BASALT_TOP: u16 = 431;
/// Tile `polished_basalt_side`.
pub const POLISHED_BASALT_SIDE: u16 = 432;
/// Tile `quartz_bricks`.
pub const QUARTZ_BRICKS: u16 = 433;

/// Tile `chiseled_deepslate`.
pub const CHISELED_DEEPSLATE: u16 = 434;
/// Tile `cracked_deepslate_bricks`.
pub const CRACKED_DEEPSLATE_BRICKS: u16 = 435;
/// Tile `cracked_deepslate_tiles`.
pub const CRACKED_DEEPSLATE_TILES: u16 = 436;
/// Tile `reinforced_deepslate_top`.
pub const REINFORCED_DEEPSLATE_TOP: u16 = 437;
/// Tile `reinforced_deepslate_side`.
pub const REINFORCED_DEEPSLATE_SIDE: u16 = 438;
/// Tile `reinforced_deepslate_bottom`.
pub const REINFORCED_DEEPSLATE_BOTTOM: u16 = 439;

/// Tile `raw_iron_block`.
pub const RAW_IRON_BLOCK: u16 = 440;
/// Tile `raw_gold_block`.
pub const RAW_GOLD_BLOCK: u16 = 441;

/// Tile `dried_kelp_top`.
pub const DRIED_KELP_TOP: u16 = 442;
/// Tile `dried_kelp_side`.
pub const DRIED_KELP_SIDE: u16 = 443;
/// Tile `dried_kelp_bottom`.
pub const DRIED_KELP_BOTTOM: u16 = 444;
/// Tile `honeycomb_block`.
pub const HONEYCOMB_BLOCK: u16 = 445;

/// Tile `cracked_polished_blackstone_bricks`.
pub const CRACKED_POLISHED_BLACKSTONE_BRICKS: u16 = 446;
/// Tile `chiseled_tuff_bricks_top`.
pub const CHISELED_TUFF_BRICKS_TOP: u16 = 447;
/// Tile `chiseled_tuff_bricks`.
pub const CHISELED_TUFF_BRICKS: u16 = 448;
/// Tile `chiseled_resin_bricks`.
pub const CHISELED_RESIN_BRICKS: u16 = 449;
/// Tile `nether_quartz_ore`.
pub const NETHER_QUARTZ_ORE: u16 = 450;

/// Tile `brown_mushroom_block`.
pub const BROWN_MUSHROOM_BLOCK: u16 = 451;
/// Tile `red_mushroom_block`.
pub const RED_MUSHROOM_BLOCK: u16 = 452;
/// Tile `mushroom_stem`.
pub const MUSHROOM_STEM: u16 = 453;

/// Tile `chiseled_tuff_top`.
pub const CHISELED_TUFF_TOP: u16 = 454;
/// Tile `chiseled_tuff`.
pub const CHISELED_TUFF: u16 = 455;
/// Tile `ochre_froglight_top`.
pub const OCHRE_FROGLIGHT_TOP: u16 = 456;
/// Tile `ochre_froglight_side`.
pub const OCHRE_FROGLIGHT_SIDE: u16 = 457;
/// Tile `verdant_froglight_top`.
pub const VERDANT_FROGLIGHT_TOP: u16 = 458;
/// Tile `verdant_froglight_side`.
pub const VERDANT_FROGLIGHT_SIDE: u16 = 459;
/// Tile `pearlescent_froglight_top`.
pub const PEARLESCENT_FROGLIGHT_TOP: u16 = 460;
/// Tile `pearlescent_froglight_side`.
pub const PEARLESCENT_FROGLIGHT_SIDE: u16 = 461;

/// Tile `candle`.
pub const CANDLE: u16 = 462;
/// Tile `white_candle`.
pub const WHITE_CANDLE: u16 = 463;
/// Tile `orange_candle`.
pub const ORANGE_CANDLE: u16 = 464;
/// Tile `magenta_candle`.
pub const MAGENTA_CANDLE: u16 = 465;
/// Tile `light_blue_candle`.
pub const LIGHT_BLUE_CANDLE: u16 = 466;
/// Tile `yellow_candle`.
pub const YELLOW_CANDLE: u16 = 467;
/// Tile `lime_candle`.
pub const LIME_CANDLE: u16 = 468;
/// Tile `pink_candle`.
pub const PINK_CANDLE: u16 = 469;
/// Tile `gray_candle`.
pub const GRAY_CANDLE: u16 = 470;
/// Tile `light_gray_candle`.
pub const LIGHT_GRAY_CANDLE: u16 = 471;
/// Tile `cyan_candle`.
pub const CYAN_CANDLE: u16 = 472;
/// Tile `purple_candle`.
pub const PURPLE_CANDLE: u16 = 473;
/// Tile `blue_candle`.
pub const BLUE_CANDLE: u16 = 474;
/// Tile `brown_candle`.
pub const BROWN_CANDLE: u16 = 475;
/// Tile `green_candle`.
pub const GREEN_CANDLE: u16 = 476;
/// Tile `red_candle`.
pub const RED_CANDLE: u16 = 477;
/// Tile `black_candle`.
pub const BLACK_CANDLE: u16 = 478;

/// Leaves tile per species (index matches `LEAVES_SPECIES`).
const LEAVES_TILES: [u16; 11] = [
    OAK_LEAVES,
    SPRUCE_LEAVES,
    BIRCH_LEAVES,
    JUNGLE_LEAVES,
    ACACIA_LEAVES,
    CHERRY_LEAVES,
    DARK_OAK_LEAVES,
    PALE_OAK_LEAVES,
    MANGROVE_LEAVES,
    AZALEA_LEAVES,
    FLOWERING_AZALEA_LEAVES,
];

const LOG_TILES: [[u16; 4]; 10] = [
    [
        OAK_LOG_END,
        OAK_LOG_SIDE,
        STRIPPED_OAK_LOG_END,
        STRIPPED_OAK_LOG_SIDE,
    ],
    [
        PALE_OAK_LOG_END,
        PALE_OAK_WOOD,
        STRIPPED_PALE_OAK_LOG_END,
        STRIPPED_PALE_OAK_LOG_SIDE,
    ],
    [
        SPRUCE_LOG_END,
        SPRUCE_LOG_SIDE,
        STRIPPED_SPRUCE_LOG_END,
        STRIPPED_SPRUCE_LOG_SIDE,
    ],
    [
        BIRCH_LOG_END,
        BIRCH_LOG_SIDE,
        STRIPPED_BIRCH_LOG_END,
        STRIPPED_BIRCH_LOG_SIDE,
    ],
    [
        JUNGLE_LOG_END,
        JUNGLE_LOG_SIDE,
        STRIPPED_JUNGLE_LOG_END,
        STRIPPED_JUNGLE_LOG_SIDE,
    ],
    [
        ACACIA_LOG_END,
        ACACIA_LOG_SIDE,
        STRIPPED_ACACIA_LOG_END,
        STRIPPED_ACACIA_LOG_SIDE,
    ],
    [
        CHERRY_LOG_END,
        CHERRY_LOG_SIDE,
        STRIPPED_CHERRY_LOG_END,
        STRIPPED_CHERRY_LOG_SIDE,
    ],
    [
        DARK_OAK_LOG_END,
        DARK_OAK_LOG_SIDE,
        STRIPPED_DARK_OAK_LOG_END,
        STRIPPED_DARK_OAK_LOG_SIDE,
    ],
    [
        MANGROVE_LOG_END,
        MANGROVE_LOG_SIDE,
        STRIPPED_MANGROVE_LOG_END,
        STRIPPED_MANGROVE_LOG_SIDE,
    ],
    [
        BAMBOO_BLOCK_END,
        BAMBOO_BLOCK_SIDE,
        STRIPPED_BAMBOO_BLOCK_END,
        STRIPPED_BAMBOO_BLOCK_SIDE,
    ],
];
/// `oak_sapling` tile.
pub const OAK_SAPLING: u16 = 67;
/// `spruce_sapling` tile.
pub const SPRUCE_SAPLING: u16 = 68;
/// `birch_sapling` tile.
pub const BIRCH_SAPLING: u16 = 69;
/// `jungle_sapling` tile.
pub const JUNGLE_SAPLING: u16 = 70;
/// `acacia_sapling` tile.
pub const ACACIA_SAPLING: u16 = 71;
/// `cherry_sapling` tile.
pub const CHERRY_SAPLING: u16 = 72;
/// `dark_oak_sapling` tile.
pub const DARK_OAK_SAPLING: u16 = 73;
/// `pale_oak_sapling` tile.
pub const PALE_OAK_SAPLING: u16 = 74;
/// `mangrove_propagule` tile.
pub const MANGROVE_PROPAGULE: u16 = 75;
/// `red_sand` tile.
pub const RED_SAND: u16 = 76;
/// `deepslate_gold_ore` tile.
pub const DEEPSLATE_GOLD_ORE: u16 = 77;
/// `deepslate_iron_ore` tile.
pub const DEEPSLATE_IRON_ORE: u16 = 78;
/// `deepslate_coal_ore` tile.
pub const DEEPSLATE_COAL_ORE: u16 = 79;
/// `nether_gold_ore` tile.
pub const NETHER_GOLD_ORE: u16 = 80;

/// Resolves the texture tile ID for a block state and outward face direction.
///
/// Unknown/custom block states outside the 124 builtin IDs return [`MISSING`].
#[must_use]
#[allow(clippy::too_many_lines)] // one flat tile table, grows per block wave
#[allow(clippy::match_same_arms)] // slab arms share parent tiles
pub const fn tile_for_face(id: BlockStateId, dir: Direction) -> u16 {
    let id = match builtin::wave2_base_state(id) {
        Some(base) => base,
        None => match builtin::wave3_base_state(id) {
            Some(base) => base,
            None => {
                builtin::wave4_base_state(builtin::wave5_base_state(builtin::wave6_base_state(id)))
            }
        },
    };
    match id {
        builtin::STONE => STONE,
        builtin::DIRT => DIRT,
        builtin::GRASS_BLOCK => match dir {
            Direction::Up => GRASS_TOP,
            Direction::Down => DIRT,
            Direction::South | Direction::North | Direction::East | Direction::West => GRASS_SIDE,
        },
        // Snowy grass: snow top, snow-strip side, dirt bottom.
        builtin::GRASS_BLOCK_SNOWY => match dir {
            Direction::Up => SNOW,
            Direction::Down => DIRT,
            Direction::South | Direction::North | Direction::East | Direction::West => {
                GRASS_SNOW_SIDE
            }
        },
        builtin::SAND => SAND,
        builtin::GRAVEL => GRAVEL,
        builtin::BEDROCK => BEDROCK,
        builtin::COBBLESTONE => COBBLESTONE,
        id if builtin::is_leaves(id) => LEAVES_TILES[builtin::leaves_species_index(id)],
        id if builtin::log_family(id).is_some() => {
            let (species, form, axis) = match builtin::log_family(id) {
                Some(v) => v,
                None => (0, 0, 1),
            };
            let stripped = form % 2 == 1;
            let wood = form >= 2;
            let end_face = !wood
                && matches!(
                    (axis, dir),
                    (1, Direction::Up | Direction::Down)
                        | (0, Direction::East | Direction::West)
                        | (2, Direction::South | Direction::North)
                );
            let tiles = LOG_TILES[species];
            match (stripped, end_face) {
                (false, true) => tiles[0],
                (false, false) => tiles[1],
                (true, true) => tiles[2],
                (true, false) => tiles[3],
            }
        }
        builtin::CRAFTING_TABLE => match dir {
            Direction::Up => CRAFTING_TABLE_TOP,
            Direction::Down => OAK_PLANKS,
            Direction::South => CRAFTING_TABLE_FRONT,
            Direction::North | Direction::East | Direction::West => CRAFTING_TABLE_SIDE,
        },
        builtin::OAK_PLANKS
        | builtin::OAK_SLAB_BOTTOM
        | builtin::OAK_SLAB_DOUBLE
        | builtin::OAK_SLAB_TOP => OAK_PLANKS,
        builtin::GLASS => GLASS,
        builtin::WATER
        | builtin::WATER_LEVEL_7
        | builtin::WATER_LEVEL_6
        | builtin::WATER_LEVEL_5
        | builtin::WATER_LEVEL_4
        | builtin::WATER_LEVEL_3
        | builtin::WATER_LEVEL_2
        | builtin::WATER_LEVEL_1 => WATER,
        builtin::LAVA | builtin::LAVA_LEVEL_3 | builtin::LAVA_LEVEL_2 | builtin::LAVA_LEVEL_1 => {
            LAVA
        }
        builtin::COAL_ORE => COAL_ORE,
        builtin::IRON_ORE => IRON_ORE,
        builtin::GOLD_ORE => GOLD_ORE,
        builtin::DIAMOND_ORE => DIAMOND_ORE,
        builtin::TORCH => match dir {
            Direction::Up => TORCH_TOP,
            Direction::Down => TORCH_BOTTOM,
            Direction::South | Direction::North | Direction::East | Direction::West => TORCH_SIDE,
        },
        builtin::LANTERN => match dir {
            Direction::Up | Direction::Down => LANTERN_CAP,
            Direction::South | Direction::North | Direction::East | Direction::West => LANTERN_SIDE,
        },
        builtin::GLOWSTONE => GLOWSTONE,
        builtin::REDSTONE_LAMP => REDSTONE_LAMP_OFF,
        builtin::REDSTONE_LAMP_LIT => REDSTONE_LAMP_ON,
        builtin::OBSIDIAN => OBSIDIAN,
        builtin::REDSTONE_TORCH | builtin::REDSTONE_TORCH_OFF => REDSTONE_TORCH,
        builtin::LEVER_OFF | builtin::LEVER_ON => LEVER,
        id if builtin::is_redstone_wire(id) => REDSTONE_WIRE,
        builtin::TNT | builtin::TNT_PRIMED => match dir {
            Direction::Up | Direction::Down => TNT_TOP,
            Direction::South | Direction::North | Direction::East | Direction::West => TNT_SIDE,
        },
        id if builtin::is_piston_base(id) => {
            #[allow(clippy::cast_possible_truncation)] // Direction::index is 0..=5
            let dir_index = dir.index() as u8;
            match builtin::piston_facing(id) {
                Some(facing) if facing == dir_index => PISTON_TOP,
                _ => PISTON_SIDE,
            }
        }
        id if builtin::is_piston_head(id) => PISTON_HEAD,
        id if builtin::is_command_block(id) => match builtin::command_block_kind(id) {
            Some(builtin::COMMAND_KIND_CHAIN) => CHAIN_COMMAND_BLOCK,
            Some(builtin::COMMAND_KIND_REPEAT) => REPEAT_COMMAND_BLOCK,
            _ => COMMAND_BLOCK,
        },
        builtin::GRANITE => GRANITE,
        builtin::POLISHED_GRANITE => POLISHED_GRANITE,
        builtin::DIORITE => DIORITE,
        builtin::POLISHED_DIORITE => POLISHED_DIORITE,
        builtin::ANDESITE => ANDESITE,
        builtin::POLISHED_ANDESITE => POLISHED_ANDESITE,
        builtin::COARSE_DIRT => COARSE_DIRT,
        builtin::PODZOL => match dir {
            Direction::Up => PODZOL_TOP,
            Direction::Down => DIRT,
            Direction::South | Direction::North | Direction::East | Direction::West => PODZOL_SIDE,
        },
        builtin::SPRUCE_PLANKS => SPRUCE_PLANKS,
        builtin::PODZOL_SNOWY => match dir {
            Direction::Up => SNOW,
            Direction::Down => DIRT,
            Direction::South | Direction::North | Direction::East | Direction::West => {
                GRASS_SNOW_SIDE
            }
        },
        builtin::BIRCH_PLANKS => BIRCH_PLANKS,
        builtin::JUNGLE_PLANKS => JUNGLE_PLANKS,
        builtin::ACACIA_PLANKS => ACACIA_PLANKS,
        builtin::CHERRY_PLANKS => CHERRY_PLANKS,
        builtin::DARK_OAK_PLANKS => DARK_OAK_PLANKS,
        builtin::PALE_OAK_PLANKS => PALE_OAK_PLANKS,
        builtin::MANGROVE_PLANKS => MANGROVE_PLANKS,
        builtin::BAMBOO_PLANKS => BAMBOO_PLANKS,
        builtin::BAMBOO_MOSAIC => BAMBOO_MOSAIC,
        builtin::RED_SAND => RED_SAND,
        builtin::DEEPSLATE_GOLD_ORE => DEEPSLATE_GOLD_ORE,
        builtin::DEEPSLATE_IRON_ORE => DEEPSLATE_IRON_ORE,
        builtin::DEEPSLATE_COAL_ORE => DEEPSLATE_COAL_ORE,
        builtin::NETHER_GOLD_ORE => NETHER_GOLD_ORE,
        builtin::CHERRY_SAPLING | builtin::CHERRY_SAPLING_STAGE1 => CHERRY_SAPLING,
        builtin::DARK_OAK_SAPLING | builtin::DARK_OAK_SAPLING_STAGE1 => DARK_OAK_SAPLING,
        builtin::PALE_OAK_SAPLING | builtin::PALE_OAK_SAPLING_STAGE1 => PALE_OAK_SAPLING,
        builtin::MANGROVE_PROPAGULE | builtin::MANGROVE_PROPAGULE_STAGE1 => MANGROVE_PROPAGULE,
        builtin::OAK_SAPLING | builtin::OAK_SAPLING_STAGE1 => OAK_SAPLING,
        builtin::SPRUCE_SAPLING | builtin::SPRUCE_SAPLING_STAGE1 => SPRUCE_SAPLING,
        builtin::BIRCH_SAPLING | builtin::BIRCH_SAPLING_STAGE1 => BIRCH_SAPLING,
        builtin::JUNGLE_SAPLING | builtin::JUNGLE_SAPLING_STAGE1 => JUNGLE_SAPLING,
        builtin::ACACIA_SAPLING | builtin::ACACIA_SAPLING_STAGE1 => ACACIA_SAPLING,
        builtin::MANGROVE_ROOTS | builtin::MANGROVE_ROOTS_WATERLOGGED => match dir {
            Direction::Up | Direction::Down => MANGROVE_ROOTS_TOP,
            _ => MANGROVE_ROOTS_SIDE,
        },
        builtin::MUDDY_MANGROVE_ROOTS => match dir {
            Direction::Up | Direction::Down => MUDDY_MANGROVE_ROOTS_TOP,
            _ => MUDDY_MANGROVE_ROOTS_SIDE,
        },
        id if id.get() == 311 => match dir {
            Direction::East | Direction::West => MUDDY_MANGROVE_ROOTS_TOP,
            _ => MUDDY_MANGROVE_ROOTS_SIDE,
        },
        id if id.get() == 312 => match dir {
            Direction::South | Direction::North => MUDDY_MANGROVE_ROOTS_TOP,
            _ => MUDDY_MANGROVE_ROOTS_SIDE,
        },
        builtin::MUD => MUD,
        builtin::SPONGE => SPONGE,
        builtin::WET_SPONGE => WET_SPONGE,
        builtin::LAPIS_ORE => LAPIS_ORE,
        builtin::DEEPSLATE_LAPIS_ORE => DEEPSLATE_LAPIS_ORE,
        builtin::LAPIS_BLOCK => LAPIS_BLOCK,
        builtin::SANDSTONE => match dir {
            Direction::Up => SANDSTONE_TOP,
            Direction::Down => SANDSTONE_BOTTOM,
            _ => SANDSTONE,
        },
        builtin::CHISELED_SANDSTONE => match dir {
            Direction::Up => SANDSTONE_TOP,
            Direction::Down => SANDSTONE_BOTTOM,
            _ => CHISELED_SANDSTONE,
        },
        builtin::CUT_SANDSTONE => match dir {
            Direction::Up => SANDSTONE_TOP,
            Direction::Down => SANDSTONE_BOTTOM,
            _ => CUT_SANDSTONE,
        },
        builtin::SMOOTH_SANDSTONE => SANDSTONE_TOP,
        builtin::NOTE_BLOCK | builtin::NOTE_BLOCK_POWERED => NOTE_BLOCK,
        builtin::WHITE_WOOL => WHITE_WOOL,
        builtin::ORANGE_WOOL => ORANGE_WOOL,
        builtin::MAGENTA_WOOL => MAGENTA_WOOL,
        builtin::LIGHT_BLUE_WOOL => LIGHT_BLUE_WOOL,
        builtin::YELLOW_WOOL => YELLOW_WOOL,
        builtin::LIME_WOOL => LIME_WOOL,
        builtin::PINK_WOOL => PINK_WOOL,
        builtin::GRAY_WOOL => GRAY_WOOL,
        builtin::LIGHT_GRAY_WOOL => LIGHT_GRAY_WOOL,
        builtin::CYAN_WOOL => CYAN_WOOL,
        builtin::PURPLE_WOOL => PURPLE_WOOL,
        builtin::BLUE_WOOL => BLUE_WOOL,
        builtin::BROWN_WOOL => BROWN_WOOL,
        builtin::GREEN_WOOL => GREEN_WOOL,
        builtin::RED_WOOL => RED_WOOL,
        builtin::BLACK_WOOL => BLACK_WOOL,
        builtin::COBWEB => COBWEB,
        builtin::SHORT_GRASS => SHORT_GRASS,
        builtin::FERN => FERN,
        builtin::DEAD_BUSH => DEAD_BUSH,
        builtin::BUSH => BUSH,
        builtin::SHORT_DRY_GRASS => SHORT_DRY_GRASS,
        builtin::DANDELION => DANDELION,
        builtin::GOLDEN_DANDELION => GOLDEN_DANDELION,
        builtin::TORCHFLOWER => TORCHFLOWER,
        builtin::POPPY => POPPY,
        builtin::BLUE_ORCHID => BLUE_ORCHID,
        builtin::ALLIUM => ALLIUM,
        builtin::AZURE_BLUET => AZURE_BLUET,
        builtin::RED_TULIP => RED_TULIP,
        builtin::ORANGE_TULIP => ORANGE_TULIP,
        builtin::WHITE_TULIP => WHITE_TULIP,
        builtin::PINK_TULIP => PINK_TULIP,
        builtin::OXEYE_DAISY => OXEYE_DAISY,
        builtin::CORNFLOWER => CORNFLOWER,
        builtin::WITHER_ROSE => WITHER_ROSE,
        builtin::LILY_OF_THE_VALLEY => LILY_OF_THE_VALLEY,
        builtin::BROWN_MUSHROOM => BROWN_MUSHROOM,
        builtin::RED_MUSHROOM => RED_MUSHROOM,
        builtin::GOLD_BLOCK => GOLD_BLOCK,
        builtin::IRON_BLOCK => IRON_BLOCK,
        builtin::BRICKS => BRICKS,
        builtin::BOOKSHELF => match dir {
            Direction::Up | Direction::Down => OAK_PLANKS,
            _ => BOOKSHELF,
        },
        builtin::MOSSY_COBBLESTONE => MOSSY_COBBLESTONE,
        builtin::DIAMOND_BLOCK => DIAMOND_BLOCK,
        builtin::DEEPSLATE_DIAMOND_ORE => DEEPSLATE_DIAMOND_ORE,
        id if builtin::farmland_moisture(id).is_some() => match dir {
            Direction::Up => match builtin::farmland_moisture(id) {
                Some(7) => FARMLAND_MOIST,
                _ => FARMLAND,
            },
            _ => DIRT,
        },
        id if builtin::wheat_age(id).is_some() => match builtin::wheat_age(id) {
            Some(0) => WHEAT_STAGE0,
            Some(1) => WHEAT_STAGE1,
            Some(2) => WHEAT_STAGE2,
            Some(3) => WHEAT_STAGE3,
            Some(4) => WHEAT_STAGE4,
            Some(5) => WHEAT_STAGE5,
            Some(6) => WHEAT_STAGE6,
            _ => WHEAT_STAGE7,
        },
        builtin::REDSTONE_ORE => REDSTONE_ORE,
        builtin::DEEPSLATE_REDSTONE_ORE => DEEPSLATE_REDSTONE_ORE,
        builtin::STONE_BRICKS | builtin::INFESTED_STONE_BRICKS => STONE_BRICKS,
        builtin::MOSSY_STONE_BRICKS | builtin::INFESTED_MOSSY_STONE_BRICKS => MOSSY_STONE_BRICKS,
        builtin::CRACKED_STONE_BRICKS | builtin::INFESTED_CRACKED_STONE_BRICKS => {
            CRACKED_STONE_BRICKS
        }
        builtin::CHISELED_STONE_BRICKS | builtin::INFESTED_CHISELED_STONE_BRICKS => {
            CHISELED_STONE_BRICKS
        }
        builtin::CLAY => CLAY,
        builtin::TERRACOTTA => TERRACOTTA,
        builtin::NETHERRACK => NETHERRACK,
        builtin::SOUL_SAND => SOUL_SAND,
        builtin::PUMPKIN => match dir {
            Direction::Up | Direction::Down => PUMPKIN_TOP,
            _ => PUMPKIN_SIDE,
        },
        builtin::CARVED_PUMPKIN => match dir {
            Direction::Up | Direction::Down => PUMPKIN_TOP,
            _ => CARVED_PUMPKIN,
        },
        builtin::MELON => match dir {
            Direction::Up | Direction::Down => MELON_TOP,
            _ => MELON_SIDE,
        },
        builtin::MYCELIUM => match dir {
            Direction::Up => MYCELIUM_TOP,
            Direction::Down => DIRT,
            _ => MYCELIUM_SIDE,
        },
        builtin::NETHER_BRICKS => NETHER_BRICKS,
        builtin::END_STONE => END_STONE,
        builtin::END_STONE_BRICKS => END_STONE_BRICKS,
        builtin::PRISMARINE => PRISMARINE,
        builtin::PRISMARINE_BRICKS => PRISMARINE_BRICKS,
        builtin::DARK_PRISMARINE => DARK_PRISMARINE,
        builtin::HAY_BLOCK => match dir {
            Direction::Up | Direction::Down => HAY_BLOCK_TOP,
            _ => HAY_BLOCK_SIDE,
        },
        builtin::BONE_BLOCK => match dir {
            Direction::Up | Direction::Down => BONE_BLOCK_TOP,
            _ => BONE_BLOCK_SIDE,
        },
        builtin::PURPUR_BLOCK => PURPUR_BLOCK,
        builtin::PURPUR_PILLAR => match dir {
            Direction::Up | Direction::Down => PURPUR_PILLAR_TOP,
            _ => PURPUR_PILLAR_SIDE,
        },
        builtin::QUARTZ_BLOCK => match dir {
            Direction::Up => QUARTZ_BLOCK_TOP,
            Direction::Down => QUARTZ_BLOCK_BOTTOM,
            _ => QUARTZ_BLOCK_SIDE,
        },
        builtin::CHISELED_QUARTZ_BLOCK => match dir {
            Direction::Up | Direction::Down => CHISELED_QUARTZ_BLOCK_TOP,
            _ => CHISELED_QUARTZ_BLOCK,
        },
        builtin::QUARTZ_PILLAR => match dir {
            Direction::Up | Direction::Down => QUARTZ_PILLAR_TOP,
            _ => QUARTZ_PILLAR_SIDE,
        },
        builtin::SMOOTH_QUARTZ => QUARTZ_BLOCK_BOTTOM,
        builtin::MAGMA_BLOCK => MAGMA,
        builtin::NETHER_WART_BLOCK => NETHER_WART_BLOCK,
        builtin::WHITE_CONCRETE => WHITE_CONCRETE,
        builtin::ORANGE_CONCRETE => ORANGE_CONCRETE,
        builtin::MAGENTA_CONCRETE => MAGENTA_CONCRETE,
        builtin::LIGHT_BLUE_CONCRETE => LIGHT_BLUE_CONCRETE,
        builtin::YELLOW_CONCRETE => YELLOW_CONCRETE,
        builtin::LIME_CONCRETE => LIME_CONCRETE,
        builtin::PINK_CONCRETE => PINK_CONCRETE,
        builtin::GRAY_CONCRETE => GRAY_CONCRETE,
        builtin::LIGHT_GRAY_CONCRETE => LIGHT_GRAY_CONCRETE,
        builtin::CYAN_CONCRETE => CYAN_CONCRETE,
        builtin::PURPLE_CONCRETE => PURPLE_CONCRETE,
        builtin::BLUE_CONCRETE => BLUE_CONCRETE,
        builtin::BROWN_CONCRETE => BROWN_CONCRETE,
        builtin::GREEN_CONCRETE => GREEN_CONCRETE,
        builtin::RED_CONCRETE => RED_CONCRETE,
        builtin::BLACK_CONCRETE => BLACK_CONCRETE,
        builtin::WHITE_CONCRETE_POWDER => WHITE_CONCRETE_POWDER,
        builtin::ORANGE_CONCRETE_POWDER => ORANGE_CONCRETE_POWDER,
        builtin::MAGENTA_CONCRETE_POWDER => MAGENTA_CONCRETE_POWDER,
        builtin::LIGHT_BLUE_CONCRETE_POWDER => LIGHT_BLUE_CONCRETE_POWDER,
        builtin::YELLOW_CONCRETE_POWDER => YELLOW_CONCRETE_POWDER,
        builtin::LIME_CONCRETE_POWDER => LIME_CONCRETE_POWDER,
        builtin::PINK_CONCRETE_POWDER => PINK_CONCRETE_POWDER,
        builtin::GRAY_CONCRETE_POWDER => GRAY_CONCRETE_POWDER,
        builtin::LIGHT_GRAY_CONCRETE_POWDER => LIGHT_GRAY_CONCRETE_POWDER,
        builtin::CYAN_CONCRETE_POWDER => CYAN_CONCRETE_POWDER,
        builtin::PURPLE_CONCRETE_POWDER => PURPLE_CONCRETE_POWDER,
        builtin::BLUE_CONCRETE_POWDER => BLUE_CONCRETE_POWDER,
        builtin::BROWN_CONCRETE_POWDER => BROWN_CONCRETE_POWDER,
        builtin::GREEN_CONCRETE_POWDER => GREEN_CONCRETE_POWDER,
        builtin::RED_CONCRETE_POWDER => RED_CONCRETE_POWDER,
        builtin::BLACK_CONCRETE_POWDER => BLACK_CONCRETE_POWDER,
        builtin::WHITE_TERRACOTTA => WHITE_TERRACOTTA,
        builtin::ORANGE_TERRACOTTA => ORANGE_TERRACOTTA,
        builtin::MAGENTA_TERRACOTTA => MAGENTA_TERRACOTTA,
        builtin::LIGHT_BLUE_TERRACOTTA => LIGHT_BLUE_TERRACOTTA,
        builtin::YELLOW_TERRACOTTA => YELLOW_TERRACOTTA,
        builtin::LIME_TERRACOTTA => LIME_TERRACOTTA,
        builtin::PINK_TERRACOTTA => PINK_TERRACOTTA,
        builtin::GRAY_TERRACOTTA => GRAY_TERRACOTTA,
        builtin::LIGHT_GRAY_TERRACOTTA => LIGHT_GRAY_TERRACOTTA,
        builtin::CYAN_TERRACOTTA => CYAN_TERRACOTTA,
        builtin::PURPLE_TERRACOTTA => PURPLE_TERRACOTTA,
        builtin::BLUE_TERRACOTTA => BLUE_TERRACOTTA,
        builtin::BROWN_TERRACOTTA => BROWN_TERRACOTTA,
        builtin::GREEN_TERRACOTTA => GREEN_TERRACOTTA,
        builtin::RED_TERRACOTTA => RED_TERRACOTTA,
        builtin::BLACK_TERRACOTTA => BLACK_TERRACOTTA,
        builtin::WHITE_GLAZED_TERRACOTTA => WHITE_GLAZED_TERRACOTTA,
        builtin::ORANGE_GLAZED_TERRACOTTA => ORANGE_GLAZED_TERRACOTTA,
        builtin::MAGENTA_GLAZED_TERRACOTTA => MAGENTA_GLAZED_TERRACOTTA,
        builtin::LIGHT_BLUE_GLAZED_TERRACOTTA => LIGHT_BLUE_GLAZED_TERRACOTTA,
        builtin::YELLOW_GLAZED_TERRACOTTA => YELLOW_GLAZED_TERRACOTTA,
        builtin::LIME_GLAZED_TERRACOTTA => LIME_GLAZED_TERRACOTTA,
        builtin::PINK_GLAZED_TERRACOTTA => PINK_GLAZED_TERRACOTTA,
        builtin::GRAY_GLAZED_TERRACOTTA => GRAY_GLAZED_TERRACOTTA,
        builtin::LIGHT_GRAY_GLAZED_TERRACOTTA => LIGHT_GRAY_GLAZED_TERRACOTTA,
        builtin::CYAN_GLAZED_TERRACOTTA => CYAN_GLAZED_TERRACOTTA,
        builtin::PURPLE_GLAZED_TERRACOTTA => PURPLE_GLAZED_TERRACOTTA,
        builtin::BLUE_GLAZED_TERRACOTTA => BLUE_GLAZED_TERRACOTTA,
        builtin::BROWN_GLAZED_TERRACOTTA => BROWN_GLAZED_TERRACOTTA,
        builtin::GREEN_GLAZED_TERRACOTTA => GREEN_GLAZED_TERRACOTTA,
        builtin::RED_GLAZED_TERRACOTTA => RED_GLAZED_TERRACOTTA,
        builtin::BLACK_GLAZED_TERRACOTTA => BLACK_GLAZED_TERRACOTTA,
        builtin::WHITE_STAINED_GLASS => WHITE_STAINED_GLASS,
        builtin::ORANGE_STAINED_GLASS => ORANGE_STAINED_GLASS,
        builtin::MAGENTA_STAINED_GLASS => MAGENTA_STAINED_GLASS,
        builtin::LIGHT_BLUE_STAINED_GLASS => LIGHT_BLUE_STAINED_GLASS,
        builtin::YELLOW_STAINED_GLASS => YELLOW_STAINED_GLASS,
        builtin::LIME_STAINED_GLASS => LIME_STAINED_GLASS,
        builtin::PINK_STAINED_GLASS => PINK_STAINED_GLASS,
        builtin::GRAY_STAINED_GLASS => GRAY_STAINED_GLASS,
        builtin::LIGHT_GRAY_STAINED_GLASS => LIGHT_GRAY_STAINED_GLASS,
        builtin::CYAN_STAINED_GLASS => CYAN_STAINED_GLASS,
        builtin::PURPLE_STAINED_GLASS => PURPLE_STAINED_GLASS,
        builtin::BLUE_STAINED_GLASS => BLUE_STAINED_GLASS,
        builtin::BROWN_STAINED_GLASS => BROWN_STAINED_GLASS,
        builtin::GREEN_STAINED_GLASS => GREEN_STAINED_GLASS,
        builtin::RED_STAINED_GLASS => RED_STAINED_GLASS,
        builtin::BLACK_STAINED_GLASS => BLACK_STAINED_GLASS,
        builtin::WHITE_CARPET => WHITE_WOOL,
        builtin::ORANGE_CARPET => ORANGE_WOOL,
        builtin::MAGENTA_CARPET => MAGENTA_WOOL,
        builtin::LIGHT_BLUE_CARPET => LIGHT_BLUE_WOOL,
        builtin::YELLOW_CARPET => YELLOW_WOOL,
        builtin::LIME_CARPET => LIME_WOOL,
        builtin::PINK_CARPET => PINK_WOOL,
        builtin::GRAY_CARPET => GRAY_WOOL,
        builtin::LIGHT_GRAY_CARPET => LIGHT_GRAY_WOOL,
        builtin::CYAN_CARPET => CYAN_WOOL,
        builtin::PURPLE_CARPET => PURPLE_WOOL,
        builtin::BLUE_CARPET => BLUE_WOOL,
        builtin::BROWN_CARPET => BROWN_WOOL,
        builtin::GREEN_CARPET => GREEN_WOOL,
        builtin::RED_CARPET => RED_WOOL,
        builtin::BLACK_CARPET => BLACK_WOOL,
        builtin::COAL_BLOCK => COAL_BLOCK,
        builtin::REDSTONE_BLOCK => REDSTONE_BLOCK,
        builtin::EMERALD_ORE => EMERALD_ORE,
        builtin::DEEPSLATE_EMERALD_ORE => DEEPSLATE_EMERALD_ORE,
        builtin::EMERALD_BLOCK => EMERALD_BLOCK,
        builtin::BLACKSTONE => BLACKSTONE,
        builtin::POLISHED_BLACKSTONE => POLISHED_BLACKSTONE,
        builtin::POLISHED_BLACKSTONE_BRICKS => POLISHED_BLACKSTONE_BRICKS,
        builtin::GILDED_BLACKSTONE => GILDED_BLACKSTONE,
        builtin::BASALT => match dir {
            Direction::Up | Direction::Down => BASALT_TOP,
            _ => BASALT_SIDE,
        },
        builtin::SMOOTH_BASALT => SMOOTH_BASALT,
        builtin::COPPER_ORE => COPPER_ORE,
        builtin::DEEPSLATE_COPPER_ORE => DEEPSLATE_COPPER_ORE,
        builtin::RAW_COPPER_BLOCK => RAW_COPPER_BLOCK,
        builtin::DEEPSLATE => match dir {
            Direction::Up | Direction::Down => DEEPSLATE_TOP,
            _ => DEEPSLATE,
        },
        builtin::COBBLED_DEEPSLATE => COBBLED_DEEPSLATE,
        builtin::POLISHED_DEEPSLATE => POLISHED_DEEPSLATE,
        builtin::DEEPSLATE_BRICKS => DEEPSLATE_BRICKS,
        builtin::DEEPSLATE_TILES => DEEPSLATE_TILES,
        builtin::TUFF => TUFF,
        builtin::POLISHED_TUFF => POLISHED_TUFF,
        builtin::TUFF_BRICKS => TUFF_BRICKS,
        builtin::CALCITE => CALCITE,
        builtin::AMETHYST_BLOCK => AMETHYST_BLOCK,
        builtin::BUDDING_AMETHYST => BUDDING_AMETHYST,
        builtin::MOSS_BLOCK => MOSS_BLOCK,
        builtin::DRIPSTONE_BLOCK => DRIPSTONE_BLOCK,
        builtin::PACKED_MUD => PACKED_MUD,
        builtin::MUD_BRICKS => MUD_BRICKS,
        builtin::SCULK => SCULK,
        builtin::SNOW_BLOCK => SNOW,
        builtin::PACKED_ICE => PACKED_ICE,
        builtin::BLUE_ICE => BLUE_ICE,
        builtin::POWDER_SNOW => POWDER_SNOW,
        builtin::ICE => ICE,
        builtin::SOUL_SOIL => SOUL_SOIL,
        builtin::WARPED_WART_BLOCK => WARPED_WART_BLOCK,
        builtin::SHROOMLIGHT => SHROOMLIGHT,
        builtin::CRYING_OBSIDIAN => CRYING_OBSIDIAN,
        builtin::ANCIENT_DEBRIS => match dir {
            Direction::Up | Direction::Down => ANCIENT_DEBRIS_TOP,
            _ => ANCIENT_DEBRIS_SIDE,
        },
        builtin::NETHERITE_BLOCK => NETHERITE_BLOCK,
        builtin::LODESTONE => match dir {
            Direction::Up | Direction::Down => LODESTONE_TOP,
            _ => LODESTONE_SIDE,
        },
        builtin::SEA_LANTERN => SEA_LANTERN,
        builtin::TUBE_CORAL_BLOCK => TUBE_CORAL_BLOCK,
        builtin::BRAIN_CORAL_BLOCK => BRAIN_CORAL_BLOCK,
        builtin::BUBBLE_CORAL_BLOCK => BUBBLE_CORAL_BLOCK,
        builtin::FIRE_CORAL_BLOCK => FIRE_CORAL_BLOCK,
        builtin::HORN_CORAL_BLOCK => HORN_CORAL_BLOCK,
        builtin::DEAD_TUBE_CORAL_BLOCK => DEAD_TUBE_CORAL_BLOCK,
        builtin::DEAD_BRAIN_CORAL_BLOCK => DEAD_BRAIN_CORAL_BLOCK,
        builtin::DEAD_BUBBLE_CORAL_BLOCK => DEAD_BUBBLE_CORAL_BLOCK,
        builtin::DEAD_FIRE_CORAL_BLOCK => DEAD_FIRE_CORAL_BLOCK,
        builtin::DEAD_HORN_CORAL_BLOCK => DEAD_HORN_CORAL_BLOCK,
        builtin::COPPER_BLOCK | builtin::WAXED_COPPER_BLOCK => COPPER_BLOCK,
        builtin::CUT_COPPER | builtin::WAXED_CUT_COPPER => CUT_COPPER,
        builtin::CHISELED_COPPER | builtin::WAXED_CHISELED_COPPER => CHISELED_COPPER,
        builtin::COPPER_GRATE | builtin::WAXED_COPPER_GRATE => COPPER_GRATE,
        builtin::EXPOSED_COPPER | builtin::WAXED_EXPOSED_COPPER => EXPOSED_COPPER,
        builtin::EXPOSED_CUT_COPPER | builtin::WAXED_EXPOSED_CUT_COPPER => EXPOSED_CUT_COPPER,
        builtin::EXPOSED_CHISELED_COPPER | builtin::WAXED_EXPOSED_CHISELED_COPPER => {
            EXPOSED_CHISELED_COPPER
        }
        builtin::EXPOSED_COPPER_GRATE | builtin::WAXED_EXPOSED_COPPER_GRATE => EXPOSED_COPPER_GRATE,
        builtin::WEATHERED_COPPER | builtin::WAXED_WEATHERED_COPPER => WEATHERED_COPPER,
        builtin::WEATHERED_CUT_COPPER | builtin::WAXED_WEATHERED_CUT_COPPER => WEATHERED_CUT_COPPER,
        builtin::WEATHERED_CHISELED_COPPER | builtin::WAXED_WEATHERED_CHISELED_COPPER => {
            WEATHERED_CHISELED_COPPER
        }
        builtin::WEATHERED_COPPER_GRATE | builtin::WAXED_WEATHERED_COPPER_GRATE => {
            WEATHERED_COPPER_GRATE
        }
        builtin::OXIDIZED_COPPER | builtin::WAXED_OXIDIZED_COPPER => OXIDIZED_COPPER,
        builtin::OXIDIZED_CUT_COPPER | builtin::WAXED_OXIDIZED_CUT_COPPER => OXIDIZED_CUT_COPPER,
        builtin::OXIDIZED_CHISELED_COPPER | builtin::WAXED_OXIDIZED_CHISELED_COPPER => {
            OXIDIZED_CHISELED_COPPER
        }
        builtin::OXIDIZED_COPPER_GRATE | builtin::WAXED_OXIDIZED_COPPER_GRATE => {
            OXIDIZED_COPPER_GRATE
        }
        builtin::RESIN_BLOCK => RESIN_BLOCK,
        builtin::RESIN_BRICKS => RESIN_BRICKS,
        builtin::PALE_MOSS_BLOCK => PALE_MOSS_BLOCK,
        builtin::CREAKING_HEART => match dir {
            Direction::Up | Direction::Down => CREAKING_HEART_TOP,
            _ => CREAKING_HEART,
        },
        builtin::SLIME_BLOCK => SLIME_BLOCK,
        builtin::HONEY_BLOCK => match dir {
            Direction::Up => HONEY_BLOCK_TOP,
            Direction::Down => HONEY_BLOCK_BOTTOM,
            _ => HONEY_BLOCK_SIDE,
        },
        builtin::TARGET => match dir {
            Direction::Up | Direction::Down => TARGET_TOP,
            _ => TARGET_SIDE,
        },
        builtin::CARTOGRAPHY_TABLE => match dir {
            Direction::Up => CARTOGRAPHY_TABLE_TOP,
            Direction::Down => OAK_PLANKS,
            _ => CARTOGRAPHY_TABLE_SIDE1,
        },
        builtin::FLETCHING_TABLE => match dir {
            Direction::Up => FLETCHING_TABLE_TOP,
            Direction::Down => OAK_PLANKS,
            _ => FLETCHING_TABLE_SIDE,
        },
        builtin::SMITHING_TABLE => match dir {
            Direction::Up => SMITHING_TABLE_TOP,
            Direction::Down => SMITHING_TABLE_BOTTOM,
            _ => SMITHING_TABLE_SIDE,
        },
        builtin::LOOM => match dir {
            Direction::Up => LOOM_TOP,
            Direction::Down => OAK_PLANKS,
            _ => LOOM_SIDE,
        },
        builtin::BARREL => match dir {
            Direction::Up => BARREL_TOP,
            Direction::Down => BARREL_BOTTOM,
            _ => BARREL_SIDE,
        },
        builtin::CACTUS => match dir {
            Direction::Up => CACTUS_TOP,
            Direction::Down => CACTUS_BOTTOM,
            _ => CACTUS_SIDE,
        },
        builtin::ROOTED_DIRT => ROOTED_DIRT,
        builtin::SMOOTH_STONE => SMOOTH_STONE,
        builtin::RED_SANDSTONE => match dir {
            Direction::Up => RED_SANDSTONE_TOP,
            Direction::Down => RED_SANDSTONE_BOTTOM,
            _ => RED_SANDSTONE,
        },
        builtin::CHISELED_RED_SANDSTONE => match dir {
            Direction::Up => RED_SANDSTONE_TOP,
            Direction::Down => RED_SANDSTONE_BOTTOM,
            _ => CHISELED_RED_SANDSTONE,
        },
        builtin::CUT_RED_SANDSTONE => match dir {
            Direction::Up => RED_SANDSTONE_TOP,
            Direction::Down => RED_SANDSTONE_BOTTOM,
            _ => CUT_RED_SANDSTONE,
        },
        builtin::SMOOTH_RED_SANDSTONE => RED_SANDSTONE_TOP,
        builtin::CRIMSON_NYLIUM => match dir {
            Direction::Up => CRIMSON_NYLIUM,
            Direction::Down => NETHERRACK,
            _ => CRIMSON_NYLIUM_SIDE,
        },
        builtin::WARPED_NYLIUM => match dir {
            Direction::Up => WARPED_NYLIUM,
            Direction::Down => NETHERRACK,
            _ => WARPED_NYLIUM_SIDE,
        },
        builtin::CHISELED_NETHER_BRICKS => CHISELED_NETHER_BRICKS,
        builtin::CRACKED_NETHER_BRICKS => CRACKED_NETHER_BRICKS,
        builtin::RED_NETHER_BRICKS => RED_NETHER_BRICKS,
        builtin::CRIMSON_PLANKS => CRIMSON_PLANKS,
        builtin::WARPED_PLANKS => WARPED_PLANKS,
        builtin::POLISHED_BASALT => match dir {
            Direction::Up | Direction::Down => POLISHED_BASALT_TOP,
            _ => POLISHED_BASALT_SIDE,
        },
        builtin::QUARTZ_BRICKS => QUARTZ_BRICKS,
        builtin::INFESTED_STONE => STONE,
        builtin::INFESTED_COBBLESTONE => COBBLESTONE,
        builtin::INFESTED_DEEPSLATE => DEEPSLATE,
        builtin::CHISELED_DEEPSLATE => CHISELED_DEEPSLATE,
        builtin::CRACKED_DEEPSLATE_BRICKS => CRACKED_DEEPSLATE_BRICKS,
        builtin::CRACKED_DEEPSLATE_TILES => CRACKED_DEEPSLATE_TILES,
        builtin::REINFORCED_DEEPSLATE => match dir {
            Direction::Up => REINFORCED_DEEPSLATE_TOP,
            Direction::Down => REINFORCED_DEEPSLATE_BOTTOM,
            _ => REINFORCED_DEEPSLATE_SIDE,
        },
        builtin::RAW_IRON_BLOCK => RAW_IRON_BLOCK,
        builtin::RAW_GOLD_BLOCK => RAW_GOLD_BLOCK,
        builtin::DRIED_KELP_BLOCK => match dir {
            Direction::Up => DRIED_KELP_TOP,
            Direction::Down => DRIED_KELP_BOTTOM,
            _ => DRIED_KELP_SIDE,
        },
        builtin::HONEYCOMB_BLOCK => HONEYCOMB_BLOCK,
        builtin::CRACKED_POLISHED_BLACKSTONE_BRICKS => CRACKED_POLISHED_BLACKSTONE_BRICKS,
        builtin::CHISELED_TUFF_BRICKS => match dir {
            Direction::Up | Direction::Down => CHISELED_TUFF_BRICKS_TOP,
            _ => CHISELED_TUFF_BRICKS,
        },
        builtin::CHISELED_RESIN_BRICKS => CHISELED_RESIN_BRICKS,
        builtin::NETHER_QUARTZ_ORE => NETHER_QUARTZ_ORE,
        builtin::BROWN_MUSHROOM_BLOCK => BROWN_MUSHROOM_BLOCK,
        builtin::RED_MUSHROOM_BLOCK => RED_MUSHROOM_BLOCK,
        builtin::MUSHROOM_STEM => MUSHROOM_STEM,
        builtin::CHISELED_TUFF => match dir {
            Direction::Up | Direction::Down => CHISELED_TUFF_TOP,
            _ => CHISELED_TUFF,
        },
        builtin::OCHRE_FROGLIGHT => match dir {
            Direction::Up | Direction::Down => OCHRE_FROGLIGHT_TOP,
            _ => OCHRE_FROGLIGHT_SIDE,
        },
        builtin::VERDANT_FROGLIGHT => match dir {
            Direction::Up | Direction::Down => VERDANT_FROGLIGHT_TOP,
            _ => VERDANT_FROGLIGHT_SIDE,
        },
        builtin::PEARLESCENT_FROGLIGHT => match dir {
            Direction::Up | Direction::Down => PEARLESCENT_FROGLIGHT_TOP,
            _ => PEARLESCENT_FROGLIGHT_SIDE,
        },
        builtin::PRISMARINE_BRICK_SLAB_BOTTOM
        | builtin::PRISMARINE_BRICK_SLAB_DOUBLE
        | builtin::PRISMARINE_BRICK_SLAB_TOP => PRISMARINE_BRICKS,
        builtin::CUT_RED_SANDSTONE_SLAB_BOTTOM
        | builtin::CUT_RED_SANDSTONE_SLAB_DOUBLE
        | builtin::CUT_RED_SANDSTONE_SLAB_TOP => CUT_RED_SANDSTONE,
        builtin::POLISHED_GRANITE_SLAB_BOTTOM
        | builtin::POLISHED_GRANITE_SLAB_DOUBLE
        | builtin::POLISHED_GRANITE_SLAB_TOP => POLISHED_GRANITE,
        builtin::SMOOTH_RED_SANDSTONE_SLAB_BOTTOM
        | builtin::SMOOTH_RED_SANDSTONE_SLAB_DOUBLE
        | builtin::SMOOTH_RED_SANDSTONE_SLAB_TOP => RED_SANDSTONE_TOP,
        builtin::MOSSY_STONE_BRICK_SLAB_BOTTOM
        | builtin::MOSSY_STONE_BRICK_SLAB_DOUBLE
        | builtin::MOSSY_STONE_BRICK_SLAB_TOP => MOSSY_STONE_BRICKS,
        builtin::POLISHED_DIORITE_SLAB_BOTTOM
        | builtin::POLISHED_DIORITE_SLAB_DOUBLE
        | builtin::POLISHED_DIORITE_SLAB_TOP => POLISHED_DIORITE,
        builtin::MOSSY_COBBLESTONE_SLAB_BOTTOM
        | builtin::MOSSY_COBBLESTONE_SLAB_DOUBLE
        | builtin::MOSSY_COBBLESTONE_SLAB_TOP => MOSSY_COBBLESTONE,
        builtin::END_STONE_BRICK_SLAB_BOTTOM
        | builtin::END_STONE_BRICK_SLAB_DOUBLE
        | builtin::END_STONE_BRICK_SLAB_TOP => END_STONE_BRICKS,
        builtin::RED_NETHER_BRICK_SLAB_BOTTOM
        | builtin::RED_NETHER_BRICK_SLAB_DOUBLE
        | builtin::RED_NETHER_BRICK_SLAB_TOP => RED_NETHER_BRICKS,
        builtin::POLISHED_ANDESITE_SLAB_BOTTOM
        | builtin::POLISHED_ANDESITE_SLAB_DOUBLE
        | builtin::POLISHED_ANDESITE_SLAB_TOP => POLISHED_ANDESITE,
        builtin::POLISHED_BLACKSTONE_BRICK_SLAB_BOTTOM
        | builtin::POLISHED_BLACKSTONE_BRICK_SLAB_DOUBLE
        | builtin::POLISHED_BLACKSTONE_BRICK_SLAB_TOP => POLISHED_BLACKSTONE_BRICKS,
        builtin::POLISHED_BLACKSTONE_SLAB_BOTTOM
        | builtin::POLISHED_BLACKSTONE_SLAB_DOUBLE
        | builtin::POLISHED_BLACKSTONE_SLAB_TOP => POLISHED_BLACKSTONE,
        builtin::OXIDIZED_CUT_COPPER_SLAB_BOTTOM
        | builtin::OXIDIZED_CUT_COPPER_SLAB_DOUBLE
        | builtin::OXIDIZED_CUT_COPPER_SLAB_TOP => OXIDIZED_CUT_COPPER,
        builtin::WEATHERED_CUT_COPPER_SLAB_BOTTOM
        | builtin::WEATHERED_CUT_COPPER_SLAB_DOUBLE
        | builtin::WEATHERED_CUT_COPPER_SLAB_TOP => WEATHERED_CUT_COPPER,
        builtin::EXPOSED_CUT_COPPER_SLAB_BOTTOM
        | builtin::EXPOSED_CUT_COPPER_SLAB_DOUBLE
        | builtin::EXPOSED_CUT_COPPER_SLAB_TOP => EXPOSED_CUT_COPPER,
        builtin::WAXED_OXIDIZED_CUT_COPPER_SLAB_BOTTOM
        | builtin::WAXED_OXIDIZED_CUT_COPPER_SLAB_DOUBLE
        | builtin::WAXED_OXIDIZED_CUT_COPPER_SLAB_TOP => OXIDIZED_CUT_COPPER,
        builtin::WAXED_WEATHERED_CUT_COPPER_SLAB_BOTTOM
        | builtin::WAXED_WEATHERED_CUT_COPPER_SLAB_DOUBLE
        | builtin::WAXED_WEATHERED_CUT_COPPER_SLAB_TOP => WEATHERED_CUT_COPPER,
        builtin::WAXED_EXPOSED_CUT_COPPER_SLAB_BOTTOM
        | builtin::WAXED_EXPOSED_CUT_COPPER_SLAB_DOUBLE
        | builtin::WAXED_EXPOSED_CUT_COPPER_SLAB_TOP => EXPOSED_CUT_COPPER,
        builtin::COBBLED_DEEPSLATE_SLAB_BOTTOM
        | builtin::COBBLED_DEEPSLATE_SLAB_DOUBLE
        | builtin::COBBLED_DEEPSLATE_SLAB_TOP => COBBLED_DEEPSLATE,
        builtin::POLISHED_DEEPSLATE_SLAB_BOTTOM
        | builtin::POLISHED_DEEPSLATE_SLAB_DOUBLE
        | builtin::POLISHED_DEEPSLATE_SLAB_TOP => POLISHED_DEEPSLATE,
        builtin::DEEPSLATE_BRICK_SLAB_BOTTOM
        | builtin::DEEPSLATE_BRICK_SLAB_DOUBLE
        | builtin::DEEPSLATE_BRICK_SLAB_TOP => DEEPSLATE_BRICKS,
        builtin::RESIN_BRICK_SLAB_BOTTOM
        | builtin::RESIN_BRICK_SLAB_DOUBLE
        | builtin::RESIN_BRICK_SLAB_TOP => RESIN_BRICKS,
        builtin::PRISMARINE_SLAB_BOTTOM
        | builtin::PRISMARINE_SLAB_DOUBLE
        | builtin::PRISMARINE_SLAB_TOP => PRISMARINE,
        builtin::DARK_PRISMARINE_SLAB_BOTTOM
        | builtin::DARK_PRISMARINE_SLAB_DOUBLE
        | builtin::DARK_PRISMARINE_SLAB_TOP => DARK_PRISMARINE,
        builtin::SPRUCE_SLAB_BOTTOM | builtin::SPRUCE_SLAB_DOUBLE | builtin::SPRUCE_SLAB_TOP => {
            SPRUCE_PLANKS
        }
        builtin::BIRCH_SLAB_BOTTOM | builtin::BIRCH_SLAB_DOUBLE | builtin::BIRCH_SLAB_TOP => {
            BIRCH_PLANKS
        }
        builtin::JUNGLE_SLAB_BOTTOM | builtin::JUNGLE_SLAB_DOUBLE | builtin::JUNGLE_SLAB_TOP => {
            JUNGLE_PLANKS
        }
        builtin::ACACIA_SLAB_BOTTOM | builtin::ACACIA_SLAB_DOUBLE | builtin::ACACIA_SLAB_TOP => {
            ACACIA_PLANKS
        }
        builtin::CHERRY_SLAB_BOTTOM | builtin::CHERRY_SLAB_DOUBLE | builtin::CHERRY_SLAB_TOP => {
            CHERRY_PLANKS
        }
        builtin::DARK_OAK_SLAB_BOTTOM
        | builtin::DARK_OAK_SLAB_DOUBLE
        | builtin::DARK_OAK_SLAB_TOP => DARK_OAK_PLANKS,
        builtin::PALE_OAK_SLAB_BOTTOM
        | builtin::PALE_OAK_SLAB_DOUBLE
        | builtin::PALE_OAK_SLAB_TOP => PALE_OAK_PLANKS,
        builtin::MANGROVE_SLAB_BOTTOM
        | builtin::MANGROVE_SLAB_DOUBLE
        | builtin::MANGROVE_SLAB_TOP => MANGROVE_PLANKS,
        builtin::BAMBOO_SLAB_BOTTOM | builtin::BAMBOO_SLAB_DOUBLE | builtin::BAMBOO_SLAB_TOP => {
            BAMBOO_PLANKS
        }
        builtin::BAMBOO_MOSAIC_SLAB_BOTTOM
        | builtin::BAMBOO_MOSAIC_SLAB_DOUBLE
        | builtin::BAMBOO_MOSAIC_SLAB_TOP => BAMBOO_MOSAIC,
        builtin::STONE_SLAB_BOTTOM | builtin::STONE_SLAB_DOUBLE | builtin::STONE_SLAB_TOP => STONE,
        builtin::SMOOTH_STONE_SLAB_BOTTOM
        | builtin::SMOOTH_STONE_SLAB_DOUBLE
        | builtin::SMOOTH_STONE_SLAB_TOP => SMOOTH_STONE,
        builtin::SANDSTONE_SLAB_BOTTOM
        | builtin::SANDSTONE_SLAB_DOUBLE
        | builtin::SANDSTONE_SLAB_TOP => SANDSTONE,
        builtin::CUT_SANDSTONE_SLAB_BOTTOM
        | builtin::CUT_SANDSTONE_SLAB_DOUBLE
        | builtin::CUT_SANDSTONE_SLAB_TOP => CUT_SANDSTONE,
        builtin::PETRIFIED_OAK_SLAB_BOTTOM
        | builtin::PETRIFIED_OAK_SLAB_DOUBLE
        | builtin::PETRIFIED_OAK_SLAB_TOP => OAK_PLANKS,
        builtin::COBBLESTONE_SLAB_BOTTOM
        | builtin::COBBLESTONE_SLAB_DOUBLE
        | builtin::COBBLESTONE_SLAB_TOP => COBBLESTONE,
        builtin::BRICK_SLAB_BOTTOM | builtin::BRICK_SLAB_DOUBLE | builtin::BRICK_SLAB_TOP => BRICKS,
        builtin::STONE_BRICK_SLAB_BOTTOM
        | builtin::STONE_BRICK_SLAB_DOUBLE
        | builtin::STONE_BRICK_SLAB_TOP => STONE_BRICKS,
        builtin::MUD_BRICK_SLAB_BOTTOM
        | builtin::MUD_BRICK_SLAB_DOUBLE
        | builtin::MUD_BRICK_SLAB_TOP => MUD_BRICKS,
        builtin::NETHER_BRICK_SLAB_BOTTOM
        | builtin::NETHER_BRICK_SLAB_DOUBLE
        | builtin::NETHER_BRICK_SLAB_TOP => NETHER_BRICKS,
        builtin::QUARTZ_SLAB_BOTTOM | builtin::QUARTZ_SLAB_DOUBLE | builtin::QUARTZ_SLAB_TOP => {
            QUARTZ_BLOCK_SIDE
        }
        builtin::RED_SANDSTONE_SLAB_BOTTOM
        | builtin::RED_SANDSTONE_SLAB_DOUBLE
        | builtin::RED_SANDSTONE_SLAB_TOP => RED_SANDSTONE,
        builtin::PURPUR_SLAB_BOTTOM | builtin::PURPUR_SLAB_DOUBLE | builtin::PURPUR_SLAB_TOP => {
            PURPUR_BLOCK
        }
        builtin::SMOOTH_SANDSTONE_SLAB_BOTTOM
        | builtin::SMOOTH_SANDSTONE_SLAB_DOUBLE
        | builtin::SMOOTH_SANDSTONE_SLAB_TOP => SANDSTONE_TOP,
        builtin::SMOOTH_QUARTZ_SLAB_BOTTOM
        | builtin::SMOOTH_QUARTZ_SLAB_DOUBLE
        | builtin::SMOOTH_QUARTZ_SLAB_TOP => QUARTZ_BLOCK_BOTTOM,
        builtin::GRANITE_SLAB_BOTTOM | builtin::GRANITE_SLAB_DOUBLE | builtin::GRANITE_SLAB_TOP => {
            GRANITE
        }
        builtin::ANDESITE_SLAB_BOTTOM
        | builtin::ANDESITE_SLAB_DOUBLE
        | builtin::ANDESITE_SLAB_TOP => ANDESITE,
        builtin::DIORITE_SLAB_BOTTOM | builtin::DIORITE_SLAB_DOUBLE | builtin::DIORITE_SLAB_TOP => {
            DIORITE
        }
        builtin::CRIMSON_SLAB_BOTTOM | builtin::CRIMSON_SLAB_DOUBLE | builtin::CRIMSON_SLAB_TOP => {
            CRIMSON_PLANKS
        }
        builtin::WARPED_SLAB_BOTTOM | builtin::WARPED_SLAB_DOUBLE | builtin::WARPED_SLAB_TOP => {
            WARPED_PLANKS
        }
        builtin::BLACKSTONE_SLAB_BOTTOM
        | builtin::BLACKSTONE_SLAB_DOUBLE
        | builtin::BLACKSTONE_SLAB_TOP => BLACKSTONE,
        builtin::TUFF_SLAB_BOTTOM | builtin::TUFF_SLAB_DOUBLE | builtin::TUFF_SLAB_TOP => TUFF,
        builtin::POLISHED_TUFF_SLAB_BOTTOM
        | builtin::POLISHED_TUFF_SLAB_DOUBLE
        | builtin::POLISHED_TUFF_SLAB_TOP => POLISHED_TUFF,
        builtin::TUFF_BRICK_SLAB_BOTTOM
        | builtin::TUFF_BRICK_SLAB_DOUBLE
        | builtin::TUFF_BRICK_SLAB_TOP => TUFF_BRICKS,
        builtin::CUT_COPPER_SLAB_BOTTOM
        | builtin::CUT_COPPER_SLAB_DOUBLE
        | builtin::CUT_COPPER_SLAB_TOP
        | builtin::WAXED_CUT_COPPER_SLAB_BOTTOM
        | builtin::WAXED_CUT_COPPER_SLAB_DOUBLE
        | builtin::WAXED_CUT_COPPER_SLAB_TOP => CUT_COPPER,
        builtin::DEEPSLATE_TILE_SLAB_BOTTOM
        | builtin::DEEPSLATE_TILE_SLAB_DOUBLE
        | builtin::DEEPSLATE_TILE_SLAB_TOP => DEEPSLATE_TILES,
        builtin::OAK_STAIRS => OAK_PLANKS,
        builtin::COBBLESTONE_STAIRS => COBBLESTONE,
        builtin::BRICK_STAIRS => BRICKS,
        builtin::STONE_BRICK_STAIRS => STONE_BRICKS,
        builtin::MUD_BRICK_STAIRS => MUD_BRICKS,
        builtin::RESIN_BRICK_STAIRS => RESIN_BRICKS,
        builtin::NETHER_BRICK_STAIRS => NETHER_BRICKS,
        builtin::SANDSTONE_STAIRS => SANDSTONE,
        builtin::SPRUCE_STAIRS => SPRUCE_PLANKS,
        builtin::BIRCH_STAIRS => BIRCH_PLANKS,
        builtin::JUNGLE_STAIRS => JUNGLE_PLANKS,
        builtin::QUARTZ_STAIRS => QUARTZ_BRICKS,
        builtin::ACACIA_STAIRS => ACACIA_PLANKS,
        builtin::CHERRY_STAIRS => CHERRY_PLANKS,
        builtin::DARK_OAK_STAIRS => DARK_OAK_PLANKS,
        builtin::PALE_OAK_STAIRS => PALE_OAK_PLANKS,
        builtin::MANGROVE_STAIRS => MANGROVE_PLANKS,
        builtin::BAMBOO_STAIRS => BAMBOO_PLANKS,
        builtin::BAMBOO_MOSAIC_STAIRS => BAMBOO_MOSAIC,
        builtin::PRISMARINE_STAIRS => PRISMARINE,
        builtin::PRISMARINE_BRICK_STAIRS => PRISMARINE_BRICKS,
        builtin::DARK_PRISMARINE_STAIRS => DARK_PRISMARINE,
        builtin::RED_SANDSTONE_STAIRS => RED_SANDSTONE,
        builtin::PURPUR_STAIRS => PURPUR_BLOCK,
        builtin::POLISHED_GRANITE_STAIRS => POLISHED_GRANITE,
        builtin::MOSSY_STONE_BRICK_STAIRS => MOSSY_STONE_BRICKS,
        builtin::POLISHED_DIORITE_STAIRS => POLISHED_DIORITE,
        builtin::MOSSY_COBBLESTONE_STAIRS => MOSSY_COBBLESTONE,
        builtin::END_STONE_BRICK_STAIRS => END_STONE_BRICKS,
        builtin::STONE_STAIRS => STONE,
        builtin::GRANITE_STAIRS => GRANITE,
        builtin::ANDESITE_STAIRS => ANDESITE,
        builtin::RED_NETHER_BRICK_STAIRS => RED_NETHER_BRICKS,
        builtin::POLISHED_ANDESITE_STAIRS => POLISHED_ANDESITE,
        builtin::DIORITE_STAIRS => DIORITE,
        builtin::CRIMSON_STAIRS => CRIMSON_PLANKS,
        builtin::WARPED_STAIRS => WARPED_PLANKS,
        builtin::BLACKSTONE_STAIRS => BLACKSTONE,
        builtin::POLISHED_BLACKSTONE_BRICK_STAIRS => POLISHED_BLACKSTONE_BRICKS,
        builtin::POLISHED_BLACKSTONE_STAIRS => POLISHED_BLACKSTONE,
        builtin::TUFF_STAIRS => TUFF,
        builtin::POLISHED_TUFF_STAIRS => POLISHED_TUFF,
        builtin::TUFF_BRICK_STAIRS => TUFF_BRICKS,
        builtin::OXIDIZED_CUT_COPPER_STAIRS => OXIDIZED_CUT_COPPER,
        builtin::WEATHERED_CUT_COPPER_STAIRS => WEATHERED_CUT_COPPER,
        builtin::EXPOSED_CUT_COPPER_STAIRS => EXPOSED_CUT_COPPER,
        builtin::CUT_COPPER_STAIRS => CUT_COPPER,
        builtin::COBBLED_DEEPSLATE_STAIRS => COBBLED_DEEPSLATE,
        builtin::POLISHED_DEEPSLATE_STAIRS => POLISHED_DEEPSLATE,
        builtin::DEEPSLATE_TILE_STAIRS => DEEPSLATE_TILES,
        builtin::DEEPSLATE_BRICK_STAIRS => DEEPSLATE_BRICKS,
        builtin::SMOOTH_RED_SANDSTONE_STAIRS => RED_SANDSTONE_TOP,
        builtin::SMOOTH_SANDSTONE_STAIRS => SANDSTONE_TOP,
        builtin::SMOOTH_QUARTZ_STAIRS => QUARTZ_BLOCK_BOTTOM,
        builtin::WAXED_OXIDIZED_CUT_COPPER_STAIRS => OXIDIZED_CUT_COPPER,
        builtin::WAXED_WEATHERED_CUT_COPPER_STAIRS => WEATHERED_CUT_COPPER,
        builtin::WAXED_EXPOSED_CUT_COPPER_STAIRS => EXPOSED_CUT_COPPER,
        builtin::WAXED_CUT_COPPER_STAIRS => CUT_COPPER,
        builtin::RESIN_BRICK_WALL => RESIN_BRICKS,
        builtin::COBBLESTONE_WALL => COBBLESTONE,
        builtin::MOSSY_COBBLESTONE_WALL => MOSSY_COBBLESTONE,
        builtin::BRICK_WALL => BRICKS,
        builtin::PRISMARINE_WALL => PRISMARINE,
        builtin::RED_SANDSTONE_WALL => RED_SANDSTONE,
        builtin::MOSSY_STONE_BRICK_WALL => MOSSY_STONE_BRICKS,
        builtin::GRANITE_WALL => GRANITE,
        builtin::STONE_BRICK_WALL => STONE_BRICKS,
        builtin::MUD_BRICK_WALL => MUD_BRICKS,
        builtin::NETHER_BRICK_WALL => NETHER_BRICKS,
        builtin::ANDESITE_WALL => ANDESITE,
        builtin::RED_NETHER_BRICK_WALL => RED_NETHER_BRICKS,
        builtin::SANDSTONE_WALL => SANDSTONE,
        builtin::END_STONE_BRICK_WALL => END_STONE_BRICKS,
        builtin::DIORITE_WALL => DIORITE,
        builtin::BLACKSTONE_WALL => BLACKSTONE,
        builtin::POLISHED_BLACKSTONE_BRICK_WALL => POLISHED_BLACKSTONE_BRICKS,
        builtin::POLISHED_BLACKSTONE_WALL => POLISHED_BLACKSTONE,
        builtin::TUFF_WALL => TUFF,
        builtin::POLISHED_TUFF_WALL => POLISHED_TUFF,
        builtin::TUFF_BRICK_WALL => TUFF_BRICKS,
        builtin::COBBLED_DEEPSLATE_WALL => COBBLED_DEEPSLATE,
        builtin::POLISHED_DEEPSLATE_WALL => POLISHED_DEEPSLATE,
        builtin::DEEPSLATE_TILE_WALL => DEEPSLATE_TILES,
        builtin::DEEPSLATE_BRICK_WALL => DEEPSLATE_BRICKS,
        builtin::OAK_FENCE => OAK_PLANKS,
        builtin::NETHER_BRICK_FENCE => NETHER_BRICKS,
        builtin::SPRUCE_FENCE => SPRUCE_PLANKS,
        builtin::BIRCH_FENCE => BIRCH_PLANKS,
        builtin::JUNGLE_FENCE => JUNGLE_PLANKS,
        builtin::ACACIA_FENCE => ACACIA_PLANKS,
        builtin::CHERRY_FENCE => CHERRY_PLANKS,
        builtin::DARK_OAK_FENCE => DARK_OAK_PLANKS,
        builtin::PALE_OAK_FENCE => PALE_OAK_PLANKS,
        builtin::MANGROVE_FENCE => MANGROVE_PLANKS,
        builtin::BAMBOO_FENCE => BAMBOO_PLANKS,
        builtin::CRIMSON_FENCE => CRIMSON_PLANKS,
        builtin::WARPED_FENCE => WARPED_PLANKS,
        builtin::OAK_DOOR => OAK_PLANKS,
        builtin::IRON_DOOR => IRON_BLOCK,
        builtin::SPRUCE_DOOR => SPRUCE_PLANKS,
        builtin::BIRCH_DOOR => BIRCH_PLANKS,
        builtin::JUNGLE_DOOR => JUNGLE_PLANKS,
        builtin::ACACIA_DOOR => ACACIA_PLANKS,
        builtin::CHERRY_DOOR => CHERRY_PLANKS,
        builtin::DARK_OAK_DOOR => DARK_OAK_PLANKS,
        builtin::PALE_OAK_DOOR => PALE_OAK_PLANKS,
        builtin::MANGROVE_DOOR => MANGROVE_PLANKS,
        builtin::BAMBOO_DOOR => BAMBOO_PLANKS,
        builtin::CRIMSON_DOOR => CRIMSON_PLANKS,
        builtin::WARPED_DOOR => WARPED_PLANKS,
        builtin::COPPER_DOOR => COPPER_BLOCK,
        builtin::EXPOSED_COPPER_DOOR => EXPOSED_COPPER,
        builtin::OXIDIZED_COPPER_DOOR => OXIDIZED_COPPER,
        builtin::WEATHERED_COPPER_DOOR => WEATHERED_COPPER,
        builtin::OAK_TRAPDOOR => OAK_PLANKS,
        builtin::SPRUCE_TRAPDOOR => SPRUCE_PLANKS,
        builtin::BIRCH_TRAPDOOR => BIRCH_PLANKS,
        builtin::JUNGLE_TRAPDOOR => JUNGLE_PLANKS,
        builtin::ACACIA_TRAPDOOR => ACACIA_PLANKS,
        builtin::CHERRY_TRAPDOOR => CHERRY_PLANKS,
        builtin::DARK_OAK_TRAPDOOR => DARK_OAK_PLANKS,
        builtin::PALE_OAK_TRAPDOOR => PALE_OAK_PLANKS,
        builtin::MANGROVE_TRAPDOOR => MANGROVE_PLANKS,
        builtin::BAMBOO_TRAPDOOR => BAMBOO_PLANKS,
        builtin::IRON_TRAPDOOR => IRON_BLOCK,
        builtin::CRIMSON_TRAPDOOR => CRIMSON_PLANKS,
        builtin::WARPED_TRAPDOOR => WARPED_PLANKS,
        builtin::COPPER_TRAPDOOR => COPPER_BLOCK,
        builtin::EXPOSED_COPPER_TRAPDOOR => EXPOSED_COPPER,
        builtin::OXIDIZED_COPPER_TRAPDOOR => OXIDIZED_COPPER,
        builtin::WEATHERED_COPPER_TRAPDOOR => WEATHERED_COPPER,
        builtin::STONE_BUTTON => STONE,
        builtin::OAK_BUTTON => OAK_PLANKS,
        builtin::SPRUCE_BUTTON => SPRUCE_PLANKS,
        builtin::BIRCH_BUTTON => BIRCH_PLANKS,
        builtin::JUNGLE_BUTTON => JUNGLE_PLANKS,
        builtin::ACACIA_BUTTON => ACACIA_PLANKS,
        builtin::CHERRY_BUTTON => CHERRY_PLANKS,
        builtin::DARK_OAK_BUTTON => DARK_OAK_PLANKS,
        builtin::PALE_OAK_BUTTON => PALE_OAK_PLANKS,
        builtin::MANGROVE_BUTTON => MANGROVE_PLANKS,
        builtin::BAMBOO_BUTTON => BAMBOO_PLANKS,
        builtin::CRIMSON_BUTTON => CRIMSON_PLANKS,
        builtin::WARPED_BUTTON => WARPED_PLANKS,
        builtin::POLISHED_BLACKSTONE_BUTTON => POLISHED_BLACKSTONE,
        builtin::STONE_PRESSURE_PLATE => STONE,
        builtin::OAK_PRESSURE_PLATE => OAK_PLANKS,
        builtin::SPRUCE_PRESSURE_PLATE => SPRUCE_PLANKS,
        builtin::BIRCH_PRESSURE_PLATE => BIRCH_PLANKS,
        builtin::JUNGLE_PRESSURE_PLATE => JUNGLE_PLANKS,
        builtin::ACACIA_PRESSURE_PLATE => ACACIA_PLANKS,
        builtin::CHERRY_PRESSURE_PLATE => CHERRY_PLANKS,
        builtin::DARK_OAK_PRESSURE_PLATE => DARK_OAK_PLANKS,
        builtin::PALE_OAK_PRESSURE_PLATE => PALE_OAK_PLANKS,
        builtin::MANGROVE_PRESSURE_PLATE => MANGROVE_PLANKS,
        builtin::BAMBOO_PRESSURE_PLATE => BAMBOO_PLANKS,
        builtin::CRIMSON_PRESSURE_PLATE => CRIMSON_PLANKS,
        builtin::WARPED_PRESSURE_PLATE => WARPED_PLANKS,
        builtin::POLISHED_BLACKSTONE_PRESSURE_PLATE => POLISHED_BLACKSTONE,
        builtin::OAK_HANGING_SIGN => OAK_PLANKS,
        builtin::SPRUCE_HANGING_SIGN => SPRUCE_PLANKS,
        builtin::BIRCH_HANGING_SIGN => BIRCH_PLANKS,
        builtin::ACACIA_HANGING_SIGN => ACACIA_PLANKS,
        builtin::CHERRY_HANGING_SIGN => CHERRY_PLANKS,
        builtin::JUNGLE_HANGING_SIGN => JUNGLE_PLANKS,
        builtin::DARK_OAK_HANGING_SIGN => DARK_OAK_PLANKS,
        builtin::PALE_OAK_HANGING_SIGN => PALE_OAK_PLANKS,
        builtin::CRIMSON_HANGING_SIGN => CRIMSON_PLANKS,
        builtin::WARPED_HANGING_SIGN => WARPED_PLANKS,
        builtin::MANGROVE_HANGING_SIGN => MANGROVE_PLANKS,
        builtin::BAMBOO_HANGING_SIGN => BAMBOO_PLANKS,
        builtin::OAK_SIGN => OAK_PLANKS,
        builtin::SPRUCE_SIGN => SPRUCE_PLANKS,
        builtin::BIRCH_SIGN => BIRCH_PLANKS,
        builtin::ACACIA_SIGN => ACACIA_PLANKS,
        builtin::CHERRY_SIGN => CHERRY_PLANKS,
        builtin::JUNGLE_SIGN => JUNGLE_PLANKS,
        builtin::DARK_OAK_SIGN => DARK_OAK_PLANKS,
        builtin::PALE_OAK_SIGN => PALE_OAK_PLANKS,
        builtin::MANGROVE_SIGN => MANGROVE_PLANKS,
        builtin::BAMBOO_SIGN => BAMBOO_PLANKS,
        builtin::CRIMSON_SIGN => CRIMSON_PLANKS,
        builtin::WARPED_SIGN => WARPED_PLANKS,
        builtin::ACACIA_SHELF => ACACIA_PLANKS,
        builtin::BAMBOO_SHELF => BAMBOO_PLANKS,
        builtin::BIRCH_SHELF => BIRCH_PLANKS,
        builtin::CHERRY_SHELF => CHERRY_PLANKS,
        builtin::CRIMSON_SHELF => CRIMSON_PLANKS,
        builtin::DARK_OAK_SHELF => DARK_OAK_PLANKS,
        builtin::JUNGLE_SHELF => JUNGLE_PLANKS,
        builtin::MANGROVE_SHELF => MANGROVE_PLANKS,
        builtin::OAK_SHELF => OAK_PLANKS,
        builtin::PALE_OAK_SHELF => PALE_OAK_PLANKS,
        builtin::SPRUCE_SHELF => SPRUCE_PLANKS,
        builtin::WARPED_SHELF => WARPED_PLANKS,
        builtin::COPPER_LANTERN => COPPER_BLOCK,
        builtin::EXPOSED_COPPER_LANTERN => EXPOSED_COPPER,
        builtin::WEATHERED_COPPER_LANTERN => WEATHERED_COPPER,
        builtin::OXIDIZED_COPPER_LANTERN => OXIDIZED_COPPER,
        builtin::WHITE_CANDLE => WHITE_CANDLE,
        builtin::WHITE_BANNER => WHITE_WOOL,
        builtin::WHITE_WALL_BANNER => WHITE_WOOL,
        builtin::WHITE_SHULKER_BOX => WHITE_WOOL,
        builtin::WHITE_BED => WHITE_WOOL,
        builtin::ORANGE_CANDLE => ORANGE_CANDLE,
        builtin::ORANGE_BANNER => ORANGE_WOOL,
        builtin::ORANGE_WALL_BANNER => ORANGE_WOOL,
        builtin::ORANGE_SHULKER_BOX => ORANGE_WOOL,
        builtin::ORANGE_BED => ORANGE_WOOL,
        builtin::MAGENTA_CANDLE => MAGENTA_CANDLE,
        builtin::MAGENTA_BANNER => MAGENTA_WOOL,
        builtin::MAGENTA_WALL_BANNER => MAGENTA_WOOL,
        builtin::MAGENTA_SHULKER_BOX => MAGENTA_WOOL,
        builtin::MAGENTA_BED => MAGENTA_WOOL,
        builtin::LIGHT_BLUE_CANDLE => LIGHT_BLUE_CANDLE,
        builtin::LIGHT_BLUE_BANNER => LIGHT_BLUE_WOOL,
        builtin::LIGHT_BLUE_WALL_BANNER => LIGHT_BLUE_WOOL,
        builtin::LIGHT_BLUE_SHULKER_BOX => LIGHT_BLUE_WOOL,
        builtin::LIGHT_BLUE_BED => LIGHT_BLUE_WOOL,
        builtin::YELLOW_CANDLE => YELLOW_CANDLE,
        builtin::YELLOW_BANNER => YELLOW_WOOL,
        builtin::YELLOW_WALL_BANNER => YELLOW_WOOL,
        builtin::YELLOW_SHULKER_BOX => YELLOW_WOOL,
        builtin::YELLOW_BED => YELLOW_WOOL,
        builtin::LIME_CANDLE => LIME_CANDLE,
        builtin::LIME_BANNER => LIME_WOOL,
        builtin::LIME_WALL_BANNER => LIME_WOOL,
        builtin::LIME_SHULKER_BOX => LIME_WOOL,
        builtin::LIME_BED => LIME_WOOL,
        builtin::PINK_CANDLE => PINK_CANDLE,
        builtin::PINK_BANNER => PINK_WOOL,
        builtin::PINK_WALL_BANNER => PINK_WOOL,
        builtin::PINK_SHULKER_BOX => PINK_WOOL,
        builtin::PINK_BED => PINK_WOOL,
        builtin::GRAY_CANDLE => GRAY_CANDLE,
        builtin::GRAY_BANNER => GRAY_WOOL,
        builtin::GRAY_WALL_BANNER => GRAY_WOOL,
        builtin::GRAY_SHULKER_BOX => GRAY_WOOL,
        builtin::GRAY_BED => GRAY_WOOL,
        builtin::LIGHT_GRAY_CANDLE => LIGHT_GRAY_CANDLE,
        builtin::LIGHT_GRAY_BANNER => LIGHT_GRAY_WOOL,
        builtin::LIGHT_GRAY_WALL_BANNER => LIGHT_GRAY_WOOL,
        builtin::LIGHT_GRAY_SHULKER_BOX => LIGHT_GRAY_WOOL,
        builtin::LIGHT_GRAY_BED => LIGHT_GRAY_WOOL,
        builtin::CYAN_CANDLE => CYAN_CANDLE,
        builtin::CYAN_BANNER => CYAN_WOOL,
        builtin::CYAN_WALL_BANNER => CYAN_WOOL,
        builtin::CYAN_SHULKER_BOX => CYAN_WOOL,
        builtin::CYAN_BED => CYAN_WOOL,
        builtin::PURPLE_CANDLE => PURPLE_CANDLE,
        builtin::PURPLE_BANNER => PURPLE_WOOL,
        builtin::PURPLE_WALL_BANNER => PURPLE_WOOL,
        builtin::PURPLE_SHULKER_BOX => PURPLE_WOOL,
        builtin::PURPLE_BED => PURPLE_WOOL,
        builtin::BLUE_CANDLE => BLUE_CANDLE,
        builtin::BLUE_BANNER => BLUE_WOOL,
        builtin::BLUE_WALL_BANNER => BLUE_WOOL,
        builtin::BLUE_SHULKER_BOX => BLUE_WOOL,
        builtin::BLUE_BED => BLUE_WOOL,
        builtin::BROWN_CANDLE => BROWN_CANDLE,
        builtin::BROWN_BANNER => BROWN_WOOL,
        builtin::BROWN_WALL_BANNER => BROWN_WOOL,
        builtin::BROWN_SHULKER_BOX => BROWN_WOOL,
        builtin::BROWN_BED => BROWN_WOOL,
        builtin::GREEN_CANDLE => GREEN_CANDLE,
        builtin::GREEN_BANNER => GREEN_WOOL,
        builtin::GREEN_WALL_BANNER => GREEN_WOOL,
        builtin::GREEN_SHULKER_BOX => GREEN_WOOL,
        builtin::GREEN_BED => GREEN_WOOL,
        builtin::RED_CANDLE => RED_CANDLE,
        builtin::RED_BANNER => RED_WOOL,
        builtin::RED_WALL_BANNER => RED_WOOL,
        builtin::RED_SHULKER_BOX => RED_WOOL,
        builtin::RED_BED => RED_WOOL,
        builtin::BLACK_CANDLE => BLACK_CANDLE,
        builtin::BLACK_BANNER => BLACK_WOOL,
        builtin::BLACK_WALL_BANNER => BLACK_WOOL,
        builtin::BLACK_SHULKER_BOX => BLACK_WOOL,
        builtin::BLACK_BED => BLACK_WOOL,
        builtin::WAXED_COPPER_DOOR => COPPER_BLOCK,
        builtin::WAXED_COPPER_TRAPDOOR => COPPER_BLOCK,
        builtin::WAXED_COPPER_LANTERN => COPPER_BLOCK,
        builtin::WAXED_EXPOSED_COPPER_DOOR => EXPOSED_COPPER,
        builtin::WAXED_EXPOSED_COPPER_TRAPDOOR => EXPOSED_COPPER,
        builtin::WAXED_EXPOSED_COPPER_LANTERN => EXPOSED_COPPER,
        builtin::WAXED_WEATHERED_COPPER_DOOR => WEATHERED_COPPER,
        builtin::WAXED_WEATHERED_COPPER_TRAPDOOR => WEATHERED_COPPER,
        builtin::WAXED_WEATHERED_COPPER_LANTERN => WEATHERED_COPPER,
        builtin::WAXED_OXIDIZED_COPPER_DOOR => OXIDIZED_COPPER,
        builtin::WAXED_OXIDIZED_COPPER_TRAPDOOR => OXIDIZED_COPPER,
        builtin::WAXED_OXIDIZED_COPPER_LANTERN => OXIDIZED_COPPER,
        builtin::LIGHT_WEIGHTED_PRESSURE_PLATE => GOLD_BLOCK,
        builtin::HEAVY_WEIGHTED_PRESSURE_PLATE => IRON_BLOCK,
        builtin::JACK_O_LANTERN => CARVED_PUMPKIN,
        builtin::SOUL_LANTERN => LANTERN_SIDE,
        builtin::OAK_WALL_HANGING_SIGN => OAK_PLANKS,
        builtin::OAK_WALL_SIGN => OAK_PLANKS,
        builtin::SPRUCE_WALL_HANGING_SIGN => SPRUCE_PLANKS,
        builtin::SPRUCE_WALL_SIGN => SPRUCE_PLANKS,
        builtin::BIRCH_WALL_HANGING_SIGN => BIRCH_PLANKS,
        builtin::BIRCH_WALL_SIGN => BIRCH_PLANKS,
        builtin::ACACIA_WALL_HANGING_SIGN => ACACIA_PLANKS,
        builtin::ACACIA_WALL_SIGN => ACACIA_PLANKS,
        builtin::CHERRY_WALL_HANGING_SIGN => CHERRY_PLANKS,
        builtin::CHERRY_WALL_SIGN => CHERRY_PLANKS,
        builtin::DARK_OAK_WALL_HANGING_SIGN => DARK_OAK_PLANKS,
        builtin::DARK_OAK_WALL_SIGN => DARK_OAK_PLANKS,
        builtin::PALE_OAK_WALL_HANGING_SIGN => PALE_OAK_PLANKS,
        builtin::PALE_OAK_WALL_SIGN => PALE_OAK_PLANKS,
        builtin::MANGROVE_WALL_HANGING_SIGN => MANGROVE_PLANKS,
        builtin::MANGROVE_WALL_SIGN => MANGROVE_PLANKS,
        builtin::JUNGLE_WALL_HANGING_SIGN => JUNGLE_PLANKS,
        builtin::JUNGLE_WALL_SIGN => JUNGLE_PLANKS,
        builtin::BAMBOO_WALL_HANGING_SIGN => BAMBOO_PLANKS,
        builtin::BAMBOO_WALL_SIGN => BAMBOO_PLANKS,
        builtin::CRIMSON_WALL_HANGING_SIGN => CRIMSON_PLANKS,
        builtin::CRIMSON_WALL_SIGN => CRIMSON_PLANKS,
        builtin::WARPED_WALL_HANGING_SIGN => WARPED_PLANKS,
        builtin::WARPED_WALL_SIGN => WARPED_PLANKS,
        builtin::SUSPICIOUS_SAND
        | builtin::DRAGON_EGG
        | builtin::TURTLE_EGG
        | builtin::SNIFFER_EGG
        | builtin::FROGSPAWN => SAND,
        builtin::SUSPICIOUS_GRAVEL => GRAVEL,
        builtin::DISPENSER
        | builtin::SPAWNER
        | builtin::FURNACE
        | builtin::DROPPER
        | builtin::BLAST_FURNACE
        | builtin::TRIAL_SPAWNER => COBBLESTONE,
        builtin::POWERED_RAIL
        | builtin::DETECTOR_RAIL
        | builtin::RAIL
        | builtin::IRON_BARS
        | builtin::IRON_CHAIN
        | builtin::CAULDRON
        | builtin::WATER_CAULDRON
        | builtin::LAVA_CAULDRON
        | builtin::TRIPWIRE_HOOK
        | builtin::ANVIL
        | builtin::CHIPPED_ANVIL
        | builtin::DAMAGED_ANVIL
        | builtin::HOPPER
        | builtin::ACTIVATOR_RAIL
        | builtin::LIGHTNING_ROD
        | builtin::WAXED_LIGHTNING_ROD
        | builtin::HEAVY_CORE => IRON_BLOCK,
        builtin::TALL_DRY_GRASS
        | builtin::SEAGRASS
        | builtin::TALL_SEAGRASS
        | builtin::SUGAR_CANE
        | builtin::POTTED_DEAD_BUSH
        | builtin::ROSE_BUSH
        | builtin::TALL_GRASS
        | builtin::PITCHER_PLANT
        | builtin::KELP_PLANT
        | builtin::SWEET_BERRY_BUSH => SHORT_GRASS,
        builtin::MOVING_PISTON
        | builtin::REPEATER
        | builtin::LILY_PAD
        | builtin::BREWING_STAND
        | builtin::TRIPWIRE
        | builtin::POTTED_MANGROVE_PROPAGULE
        | builtin::POTTED_DANDELION
        | builtin::POTTED_POPPY
        | builtin::POTTED_BLUE_ORCHID
        | builtin::POTTED_ALLIUM
        | builtin::POTTED_AZURE_BLUET
        | builtin::POTTED_RED_TULIP
        | builtin::POTTED_ORANGE_TULIP
        | builtin::POTTED_WHITE_TULIP
        | builtin::POTTED_PINK_TULIP
        | builtin::POTTED_OXEYE_DAISY
        | builtin::POTTED_LILY_OF_THE_VALLEY
        | builtin::POTTED_WITHER_ROSE
        | builtin::POTTED_CACTUS
        | builtin::SKELETON_SKULL
        | builtin::SKELETON_WALL_SKULL
        | builtin::WITHER_SKELETON_SKULL
        | builtin::WITHER_SKELETON_WALL_SKULL
        | builtin::ZOMBIE_HEAD
        | builtin::ZOMBIE_WALL_HEAD
        | builtin::PLAYER_HEAD
        | builtin::PLAYER_WALL_HEAD
        | builtin::CREEPER_HEAD
        | builtin::CREEPER_WALL_HEAD
        | builtin::DRAGON_HEAD
        | builtin::DRAGON_WALL_HEAD
        | builtin::PIGLIN_HEAD
        | builtin::PIGLIN_WALL_HEAD
        | builtin::COMPARATOR
        | builtin::LILAC
        | builtin::PEONY
        | builtin::STRUCTURE_VOID
        | builtin::OBSERVER
        | builtin::SHULKER_BOX
        | builtin::KELP
        | builtin::DEAD_TUBE_CORAL
        | builtin::DEAD_BRAIN_CORAL
        | builtin::DEAD_BUBBLE_CORAL
        | builtin::DEAD_HORN_CORAL
        | builtin::TUBE_CORAL
        | builtin::BRAIN_CORAL
        | builtin::BUBBLE_CORAL
        | builtin::HORN_CORAL
        | builtin::DEAD_TUBE_CORAL_FAN
        | builtin::DEAD_BRAIN_CORAL_FAN
        | builtin::DEAD_BUBBLE_CORAL_FAN
        | builtin::DEAD_HORN_CORAL_FAN
        | builtin::TUBE_CORAL_FAN
        | builtin::BRAIN_CORAL_FAN
        | builtin::BUBBLE_CORAL_FAN
        | builtin::HORN_CORAL_FAN
        | builtin::DEAD_TUBE_CORAL_WALL_FAN
        | builtin::DEAD_BRAIN_CORAL_WALL_FAN
        | builtin::DEAD_BUBBLE_CORAL_WALL_FAN
        | builtin::DEAD_HORN_CORAL_WALL_FAN
        | builtin::TUBE_CORAL_WALL_FAN
        | builtin::BRAIN_CORAL_WALL_FAN
        | builtin::BUBBLE_CORAL_WALL_FAN
        | builtin::HORN_CORAL_WALL_FAN
        | builtin::SEA_PICKLE
        | builtin::BUBBLE_COLUMN
        | builtin::SMOKER
        | builtin::GRINDSTONE
        | builtin::STONECUTTER
        | builtin::BELL
        | builtin::WARPED_HYPHAE
        | builtin::STRIPPED_WARPED_HYPHAE
        | builtin::WARPED_ROOTS
        | builtin::CRIMSON_HYPHAE
        | builtin::STRIPPED_CRIMSON_HYPHAE
        | builtin::CRIMSON_ROOTS
        | builtin::STRUCTURE_BLOCK
        | builtin::JIGSAW
        | builtin::TEST_BLOCK
        | builtin::TEST_INSTANCE_BLOCK
        | builtin::POTTED_CRIMSON_ROOTS
        | builtin::POTTED_WARPED_ROOTS
        | builtin::CHISELED_POLISHED_BLACKSTONE
        | builtin::POINTED_DRIPSTONE
        | builtin::HANGING_ROOTS
        | builtin::DECORATED_POT
        | builtin::VAULT => STONE,
        builtin::CHISELED_BOOKSHELF => BOOKSHELF,
        builtin::WALL_TORCH
        | builtin::REDSTONE_WALL_TORCH
        | builtin::POTTED_TORCHFLOWER
        | builtin::TORCHFLOWER_CROP => TORCH_SIDE,
        builtin::FIRE
        | builtin::DEAD_FIRE_CORAL
        | builtin::FIRE_CORAL
        | builtin::DEAD_FIRE_CORAL_FAN
        | builtin::FIRE_CORAL_FAN
        | builtin::DEAD_FIRE_CORAL_WALL_FAN
        | builtin::FIRE_CORAL_WALL_FAN
        | builtin::CAMPFIRE
        | builtin::FIREFLY_BUSH => LAVA,
        builtin::SOUL_FIRE
        | builtin::SOUL_TORCH
        | builtin::SOUL_WALL_TORCH
        | builtin::SOUL_CAMPFIRE => SOUL_SAND,
        builtin::CHEST
        | builtin::LADDER
        | builtin::JUKEBOX
        | builtin::OAK_FENCE_GATE
        | builtin::ENDER_CHEST
        | builtin::TRAPPED_CHEST
        | builtin::SPRUCE_FENCE_GATE
        | builtin::BIRCH_FENCE_GATE
        | builtin::JUNGLE_FENCE_GATE
        | builtin::ACACIA_FENCE_GATE
        | builtin::CHERRY_FENCE_GATE
        | builtin::DARK_OAK_FENCE_GATE
        | builtin::MANGROVE_FENCE_GATE
        | builtin::BAMBOO_FENCE_GATE
        | builtin::BEETROOTS
        | builtin::LECTERN
        | builtin::CRIMSON_FENCE_GATE
        | builtin::WARPED_FENCE_GATE
        | builtin::COMPOSTER
        | builtin::BEE_NEST
        | builtin::BEEHIVE
        | builtin::CRAFTER => OAK_PLANKS,
        builtin::SNOW | builtin::POWDER_SNOW_CAULDRON => SNOW,
        builtin::CACTUS_FLOWER
        | builtin::FLOWER_POT
        | builtin::POTTED_CORNFLOWER
        | builtin::SUNFLOWER
        | builtin::CHORUS_FLOWER
        | builtin::WILDFLOWERS
        | builtin::POTTED_FLOWERING_AZALEA_BUSH => POPPY,
        builtin::COPPER_TORCH
        | builtin::COPPER_WALL_TORCH
        | builtin::COPPER_BARS
        | builtin::EXPOSED_COPPER_BARS
        | builtin::WEATHERED_COPPER_BARS
        | builtin::OXIDIZED_COPPER_BARS
        | builtin::WAXED_COPPER_BARS
        | builtin::WAXED_EXPOSED_COPPER_BARS
        | builtin::WAXED_WEATHERED_COPPER_BARS
        | builtin::WAXED_OXIDIZED_COPPER_BARS
        | builtin::COPPER_CHAIN
        | builtin::EXPOSED_COPPER_CHAIN
        | builtin::WEATHERED_COPPER_CHAIN
        | builtin::OXIDIZED_COPPER_CHAIN
        | builtin::WAXED_COPPER_CHAIN
        | builtin::WAXED_EXPOSED_COPPER_CHAIN
        | builtin::WAXED_WEATHERED_COPPER_CHAIN
        | builtin::WAXED_OXIDIZED_COPPER_CHAIN
        | builtin::COPPER_BULB
        | builtin::EXPOSED_COPPER_BULB
        | builtin::WEATHERED_COPPER_BULB
        | builtin::OXIDIZED_COPPER_BULB
        | builtin::WAXED_COPPER_BULB
        | builtin::WAXED_EXPOSED_COPPER_BULB
        | builtin::WAXED_WEATHERED_COPPER_BULB
        | builtin::WAXED_OXIDIZED_COPPER_BULB
        | builtin::COPPER_CHEST
        | builtin::EXPOSED_COPPER_CHEST
        | builtin::WEATHERED_COPPER_CHEST
        | builtin::OXIDIZED_COPPER_CHEST
        | builtin::WAXED_COPPER_CHEST
        | builtin::WAXED_EXPOSED_COPPER_CHEST
        | builtin::WAXED_WEATHERED_COPPER_CHEST
        | builtin::WAXED_OXIDIZED_COPPER_CHEST
        | builtin::COPPER_GOLEM_STATUE
        | builtin::EXPOSED_COPPER_GOLEM_STATUE
        | builtin::WEATHERED_COPPER_GOLEM_STATUE
        | builtin::OXIDIZED_COPPER_GOLEM_STATUE
        | builtin::WAXED_COPPER_GOLEM_STATUE
        | builtin::WAXED_EXPOSED_COPPER_GOLEM_STATUE
        | builtin::WAXED_WEATHERED_COPPER_GOLEM_STATUE
        | builtin::WAXED_OXIDIZED_COPPER_GOLEM_STATUE => COPPER_BLOCK,
        builtin::NETHER_PORTAL | builtin::NETHER_WART | builtin::NETHER_SPROUTS => NETHERRACK,
        builtin::WHITE_STAINED_GLASS_PANE => WHITE_STAINED_GLASS,
        builtin::ORANGE_STAINED_GLASS_PANE => ORANGE_STAINED_GLASS,
        builtin::MAGENTA_STAINED_GLASS_PANE => MAGENTA_STAINED_GLASS,
        builtin::LIGHT_BLUE_STAINED_GLASS_PANE => LIGHT_BLUE_STAINED_GLASS,
        builtin::YELLOW_STAINED_GLASS_PANE => YELLOW_STAINED_GLASS,
        builtin::LIME_STAINED_GLASS_PANE => LIME_STAINED_GLASS,
        builtin::PINK_STAINED_GLASS_PANE => PINK_STAINED_GLASS,
        builtin::GRAY_STAINED_GLASS_PANE => GRAY_STAINED_GLASS,
        builtin::LIGHT_GRAY_STAINED_GLASS_PANE => LIGHT_GRAY_STAINED_GLASS,
        builtin::CYAN_STAINED_GLASS_PANE => CYAN_STAINED_GLASS,
        builtin::PURPLE_STAINED_GLASS_PANE => PURPLE_STAINED_GLASS,
        builtin::BLUE_STAINED_GLASS_PANE => BLUE_STAINED_GLASS,
        builtin::BROWN_STAINED_GLASS_PANE => BROWN_STAINED_GLASS,
        builtin::GREEN_STAINED_GLASS_PANE => GREEN_STAINED_GLASS,
        builtin::RED_STAINED_GLASS_PANE => RED_STAINED_GLASS,
        builtin::BLACK_STAINED_GLASS_PANE => BLACK_STAINED_GLASS,
        builtin::CAKE
        | builtin::DRIED_GHAST
        | builtin::CANDLE
        | builtin::CANDLE_CAKE
        | builtin::WHITE_CANDLE_CAKE => WHITE_WOOL,
        builtin::GLASS_PANE | builtin::BARRIER | builtin::CAVE_AIR | builtin::TINTED_GLASS => GLASS,
        builtin::ATTACHED_PUMPKIN_STEM
        | builtin::ATTACHED_MELON_STEM
        | builtin::PUMPKIN_STEM
        | builtin::MELON_STEM
        | builtin::WARPED_STEM
        | builtin::STRIPPED_WARPED_STEM
        | builtin::CRIMSON_STEM
        | builtin::STRIPPED_CRIMSON_STEM
        | builtin::BIG_DRIPLEAF_STEM => OAK_LOG_SIDE,
        builtin::VINE
        | builtin::WEEPING_VINES
        | builtin::WEEPING_VINES_PLANT
        | builtin::TWISTING_VINES
        | builtin::TWISTING_VINES_PLANT
        | builtin::CAVE_VINES
        | builtin::CAVE_VINES_PLANT => OAK_LEAVES,
        builtin::GLOW_LICHEN
        | builtin::SPORE_BLOSSOM
        | builtin::AZALEA
        | builtin::FLOWERING_AZALEA
        | builtin::MOSS_CARPET
        | builtin::BIG_DRIPLEAF
        | builtin::SMALL_DRIPLEAF
        | builtin::PALE_MOSS_CARPET
        | builtin::PALE_HANGING_MOSS => MOSS_BLOCK,
        builtin::RESIN_CLUMP => RESIN_BLOCK,
        builtin::ENCHANTING_TABLE | builtin::RESPAWN_ANCHOR => OBSIDIAN,
        builtin::END_PORTAL
        | builtin::END_PORTAL_FRAME
        | builtin::END_ROD
        | builtin::END_GATEWAY => END_STONE,
        builtin::COCOA => JUNGLE_LOG_SIDE,
        builtin::COMMAND_BLOCK
        | builtin::REPEATING_COMMAND_BLOCK
        | builtin::CHAIN_COMMAND_BLOCK => COMMAND_BLOCK,
        builtin::BEACON => DIAMOND_BLOCK,
        builtin::POTTED_OAK_SAPLING
        | builtin::POTTED_SPRUCE_SAPLING
        | builtin::POTTED_BIRCH_SAPLING
        | builtin::POTTED_JUNGLE_SAPLING
        | builtin::POTTED_ACACIA_SAPLING
        | builtin::POTTED_CHERRY_SAPLING
        | builtin::POTTED_DARK_OAK_SAPLING
        | builtin::POTTED_PALE_OAK_SAPLING
        | builtin::BAMBOO_SAPLING => OAK_SAPLING,
        builtin::POTTED_FERN | builtin::LARGE_FERN => FERN,
        builtin::POTTED_GOLDEN_DANDELION => GOLD_BLOCK,
        builtin::POTTED_RED_MUSHROOM | builtin::POTTED_BROWN_MUSHROOM => BROWN_MUSHROOM,
        builtin::CARROTS | builtin::POTATOES | builtin::PITCHER_CROP => WHEAT_STAGE7,
        builtin::DAYLIGHT_DETECTOR | builtin::LIGHT => GLOWSTONE,
        builtin::ORANGE_CANDLE_CAKE
        | builtin::OPEN_EYEBLOSSOM
        | builtin::CLOSED_EYEBLOSSOM
        | builtin::POTTED_OPEN_EYEBLOSSOM
        | builtin::POTTED_CLOSED_EYEBLOSSOM => ORANGE_WOOL,
        builtin::MAGENTA_CANDLE_CAKE => MAGENTA_WOOL,
        builtin::LIGHT_BLUE_CANDLE_CAKE => LIGHT_BLUE_WOOL,
        builtin::YELLOW_CANDLE_CAKE => YELLOW_WOOL,
        builtin::LIME_CANDLE_CAKE => LIME_WOOL,
        builtin::PINK_CANDLE_CAKE | builtin::PINK_PETALS => PINK_WOOL,
        builtin::GRAY_CANDLE_CAKE => GRAY_WOOL,
        builtin::LIGHT_GRAY_CANDLE_CAKE => LIGHT_GRAY_WOOL,
        builtin::CYAN_CANDLE_CAKE => CYAN_WOOL,
        builtin::PURPLE_CANDLE_CAKE => PURPLE_WOOL,
        builtin::BLUE_CANDLE_CAKE => BLUE_WOOL,
        builtin::BROWN_CANDLE_CAKE | builtin::LEAF_LITTER => BROWN_WOOL,
        builtin::GREEN_CANDLE_CAKE => GREEN_WOOL,
        builtin::RED_CANDLE_CAKE => RED_WOOL,
        builtin::BLACK_CANDLE_CAKE => BLACK_WOOL,
        builtin::PALE_OAK_FENCE_GATE => PALE_MOSS_BLOCK,
        builtin::CHORUS_PLANT => PURPUR_BLOCK,
        builtin::DIRT_PATH => DIRT,
        builtin::FROSTED_ICE => ICE,
        builtin::CONDUIT => PRISMARINE,
        builtin::BAMBOO | builtin::POTTED_BAMBOO | builtin::SCAFFOLDING => BAMBOO_PLANKS,
        builtin::VOID_AIR => BEDROCK,
        builtin::WARPED_FUNGUS
        | builtin::CRIMSON_FUNGUS
        | builtin::POTTED_CRIMSON_FUNGUS
        | builtin::POTTED_WARPED_FUNGUS => CRIMSON_NYLIUM,
        builtin::AMETHYST_CLUSTER
        | builtin::LARGE_AMETHYST_BUD
        | builtin::MEDIUM_AMETHYST_BUD
        | builtin::SMALL_AMETHYST_BUD => AMETHYST_BLOCK,
        builtin::SCULK_SENSOR
        | builtin::CALIBRATED_SCULK_SENSOR
        | builtin::SCULK_VEIN
        | builtin::SCULK_CATALYST
        | builtin::SCULK_SHRIEKER => SCULK,
        builtin::EXPOSED_LIGHTNING_ROD | builtin::WAXED_EXPOSED_LIGHTNING_ROD => EXPOSED_COPPER,
        builtin::WEATHERED_LIGHTNING_ROD | builtin::WAXED_WEATHERED_LIGHTNING_ROD => {
            WEATHERED_COPPER
        }
        builtin::OXIDIZED_LIGHTNING_ROD | builtin::WAXED_OXIDIZED_LIGHTNING_ROD => OXIDIZED_COPPER,
        builtin::POTTED_AZALEA_BUSH => AZALEA_LEAVES,
        _ => MISSING,
    }
}

/// Resolves the [`TintChannel`] for a block state and outward face direction.
#[must_use]
pub const fn tint_for_face(id: BlockStateId, dir: Direction) -> TintChannel {
    match id {
        builtin::GRASS_BLOCK if matches!(dir, Direction::Up) => TintChannel::Grass,
        builtin::SHORT_GRASS | builtin::FERN => TintChannel::Grass,
        builtin::BUSH => TintChannel::Foliage,
        id if builtin::is_leaves(id) => match builtin::leaves_tint(id) {
            builtin::LeavesTint::Biome => TintChannel::Foliage,
            builtin::LeavesTint::Fixed(0x0061_9961) => TintChannel::SpruceLeaves,
            builtin::LeavesTint::Fixed(_) => TintChannel::BirchLeaves,
            builtin::LeavesTint::None => TintChannel::None,
        },
        builtin::WATER
        | builtin::WATER_LEVEL_7
        | builtin::WATER_LEVEL_6
        | builtin::WATER_LEVEL_5
        | builtin::WATER_LEVEL_4
        | builtin::WATER_LEVEL_3
        | builtin::WATER_LEVEL_2
        | builtin::WATER_LEVEL_1 => TintChannel::Water,
        _ => TintChannel::None,
    }
}
