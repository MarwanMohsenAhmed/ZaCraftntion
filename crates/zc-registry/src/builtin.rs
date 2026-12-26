//! Built-in seed block set and stable ID constants for [`Registry::builtin`].

use crate::{
    face_mask, BlockDef, BlockProps, BlockShape, BlockStateId, PushReaction, Registry,
    RegistryBuilder, RenderLayer, SoundGroup, ToolTag, ToolTier,
};

/// Total number of block states in [`Registry::builtin`] (air + 123 blocks,
/// including fluid levels, redstone wire powers, piston orientations, and
/// command blocks).
pub const BUILTIN_COUNT: usize = 1784
    + crate::wave2_states::WAVE2_STATE_COUNT
    + crate::wave3_states::WAVE3_STATE_COUNT
    + crate::wave4_states::WAVE4_STATE_COUNT
    + crate::wave5_states::WAVE5_STATE_COUNT
    + crate::wave6_states::WAVE6_STATE_COUNT;

pub use crate::wave2_states::*;
pub use crate::wave3_states::*;
pub use crate::wave4_states::*;
pub use crate::wave5_states::*;
pub use crate::wave6_states::*;

/// Air (`"zc:air"`).
pub const AIR: BlockStateId = BlockStateId::AIR;
/// Stone (`"zc:stone"`).
pub const STONE: BlockStateId = BlockStateId::new(1);
/// Dirt (`"zc:dirt"`).
pub const DIRT: BlockStateId = BlockStateId::new(2);
/// Grass block (`"zc:grass_block"`).
pub const GRASS_BLOCK: BlockStateId = BlockStateId::new(3);
/// Grass block with snow above (`"zc:grass_block_snowy"`, Minecraft
/// `snowy=true`; derivation activates when snow layers exist).
pub const GRASS_BLOCK_SNOWY: BlockStateId = BlockStateId::new(124);
/// `granite` (`"zc:granite"`).
pub const GRANITE: BlockStateId = BlockStateId::new(164);
/// `polished_granite` (`"zc:polished_granite"`).
pub const POLISHED_GRANITE: BlockStateId = BlockStateId::new(165);
/// `diorite` (`"zc:diorite"`).
pub const DIORITE: BlockStateId = BlockStateId::new(166);
/// `polished_diorite` (`"zc:polished_diorite"`).
pub const POLISHED_DIORITE: BlockStateId = BlockStateId::new(167);
/// `andesite` (`"zc:andesite"`).
pub const ANDESITE: BlockStateId = BlockStateId::new(168);
/// `polished_andesite` (`"zc:polished_andesite"`).
pub const POLISHED_ANDESITE: BlockStateId = BlockStateId::new(169);
/// `coarse_dirt` (`"zc:coarse_dirt"`).
pub const COARSE_DIRT: BlockStateId = BlockStateId::new(170);
/// `podzol` (`"zc:podzol"`).
pub const PODZOL: BlockStateId = BlockStateId::new(171);
/// `spruce_planks` (`"zc:spruce_planks"`).
pub const SPRUCE_PLANKS: BlockStateId = BlockStateId::new(172);
/// `podzol_snowy` (`"zc:podzol_snowy"`, snowy=true; derivation with snow layers).
pub const PODZOL_SNOWY: BlockStateId = BlockStateId::new(173);
/// `birch_planks` (`"zc:birch_planks"`).
pub const BIRCH_PLANKS: BlockStateId = BlockStateId::new(174);
/// `jungle_planks` (`"zc:jungle_planks"`).
pub const JUNGLE_PLANKS: BlockStateId = BlockStateId::new(175);
/// `acacia_planks` (`"zc:acacia_planks"`).
pub const ACACIA_PLANKS: BlockStateId = BlockStateId::new(176);
/// `cherry_planks` (`"zc:cherry_planks"`).
pub const CHERRY_PLANKS: BlockStateId = BlockStateId::new(177);
/// `dark_oak_planks` (`"zc:dark_oak_planks"`).
pub const DARK_OAK_PLANKS: BlockStateId = BlockStateId::new(178);
/// Sand (`"zc:sand"`).
/// Oak log axis=x (`"zc:oak_log_axis_x"`); legacy `OAK_LOG` (8) is axis=y forever.
pub const OAK_LOG_AXIS_X: BlockStateId = BlockStateId::new(125);
/// Oak log axis=z.
pub const OAK_LOG_AXIS_Z: BlockStateId = BlockStateId::new(126);
/// Stripped oak log axis=y.
pub const STRIPPED_OAK_LOG: BlockStateId = BlockStateId::new(127);
/// Stripped oak log axis=x.
pub const STRIPPED_OAK_LOG_AXIS_X: BlockStateId = BlockStateId::new(128);
/// Stripped oak log axis=z.
pub const STRIPPED_OAK_LOG_AXIS_Z: BlockStateId = BlockStateId::new(129);
/// Oak wood (bark all faces) axis=y.
pub const OAK_WOOD: BlockStateId = BlockStateId::new(130);
/// Oak wood axis=x.
pub const OAK_WOOD_AXIS_X: BlockStateId = BlockStateId::new(131);
/// Oak wood axis=z.
pub const OAK_WOOD_AXIS_Z: BlockStateId = BlockStateId::new(132);
/// Stripped oak wood axis=y.
pub const STRIPPED_OAK_WOOD: BlockStateId = BlockStateId::new(133);
/// Stripped oak wood axis=x.
pub const STRIPPED_OAK_WOOD_AXIS_X: BlockStateId = BlockStateId::new(134);
/// Stripped oak wood axis=z.
pub const STRIPPED_OAK_WOOD_AXIS_Z: BlockStateId = BlockStateId::new(135);
/// First appended oak-leaves state (136..=162; legacy 9 = d7/p0/w0).
pub const OAK_LEAVES_FIRST: BlockStateId = BlockStateId::new(136);
/// Last appended oak-leaves state.
pub const OAK_LEAVES_LAST: BlockStateId = BlockStateId::new(162);
/// Crafting table.
pub const CRAFTING_TABLE: BlockStateId = BlockStateId::new(163);
/// Spruce log axis=y (family 209..=220, form-major y/x/z).
pub const SPRUCE_LOG: BlockStateId = BlockStateId::new(209);
/// Stripped spruce log axis=y.
pub const STRIPPED_SPRUCE_LOG: BlockStateId = BlockStateId::new(212);
/// Spruce wood axis=y.
pub const SPRUCE_WOOD: BlockStateId = BlockStateId::new(215);
/// Stripped spruce wood axis=y.
pub const STRIPPED_SPRUCE_WOOD: BlockStateId = BlockStateId::new(218);
/// Pale oak log axis=y (completion 293..=301).
pub const PALE_OAK_LOG: BlockStateId = BlockStateId::new(293);
/// Stripped pale oak log axis=y.
pub const STRIPPED_PALE_OAK_LOG: BlockStateId = BlockStateId::new(296);
/// Stripped pale oak wood axis=y.
pub const STRIPPED_PALE_OAK_WOOD: BlockStateId = BlockStateId::new(299);
/// Bamboo block axis=y (302..=307 with stripped).
pub const BAMBOO_BLOCK: BlockStateId = BlockStateId::new(302);
/// Stripped bamboo block axis=y.
pub const STRIPPED_BAMBOO_BLOCK: BlockStateId = BlockStateId::new(305);
/// Mangrove roots (dry; 309 waterlogged).
pub const MANGROVE_ROOTS: BlockStateId = BlockStateId::new(308);
/// Mangrove roots waterlogged.
pub const MANGROVE_ROOTS_WATERLOGGED: BlockStateId = BlockStateId::new(309);
/// Muddy mangrove roots axis=y (310..=312).
pub const MUDDY_MANGROVE_ROOTS: BlockStateId = BlockStateId::new(310);
/// Mud.
pub const MUD: BlockStateId = BlockStateId::new(313);
/// `spruce_leaves` base state (d7 p0 w0 = base+24).
pub const SPRUCE_LEAVES: BlockStateId = BlockStateId::new(338);
/// `birch_leaves` base state (d7 p0 w0 = base+24).
pub const BIRCH_LEAVES: BlockStateId = BlockStateId::new(366);
/// `jungle_leaves` base state (d7 p0 w0 = base+24).
pub const JUNGLE_LEAVES: BlockStateId = BlockStateId::new(394);
/// `acacia_leaves` base state (d7 p0 w0 = base+24).
pub const ACACIA_LEAVES: BlockStateId = BlockStateId::new(422);
/// `cherry_leaves` base state (d7 p0 w0 = base+24).
pub const CHERRY_LEAVES: BlockStateId = BlockStateId::new(450);
/// `dark_oak_leaves` base state (d7 p0 w0 = base+24).
pub const DARK_OAK_LEAVES: BlockStateId = BlockStateId::new(478);
/// `pale_oak_leaves` base state (d7 p0 w0 = base+24).
pub const PALE_OAK_LEAVES: BlockStateId = BlockStateId::new(506);
/// `mangrove_leaves` base state (d7 p0 w0 = base+24).
pub const MANGROVE_LEAVES: BlockStateId = BlockStateId::new(534);
/// `azalea_leaves` item state.
pub const AZALEA_LEAVES: BlockStateId = BlockStateId::new(562);
/// `flowering_azalea_leaves` item state.
pub const FLOWERING_AZALEA_LEAVES: BlockStateId = BlockStateId::new(590);
/// Sponge.
pub const SPONGE: BlockStateId = BlockStateId::new(594);
/// Wet sponge.
pub const WET_SPONGE: BlockStateId = BlockStateId::new(595);
/// Lapis ore.
pub const LAPIS_ORE: BlockStateId = BlockStateId::new(596);
/// Deepslate lapis ore.
pub const DEEPSLATE_LAPIS_ORE: BlockStateId = BlockStateId::new(597);
/// Lapis block.
pub const LAPIS_BLOCK: BlockStateId = BlockStateId::new(598);
/// mangrove log axis=y (family 281..=292).
pub const MANGROVE_LOG: BlockStateId = BlockStateId::new(281);
/// Stripped mangrove log axis=y.
pub const STRIPPED_MANGROVE_LOG: BlockStateId = BlockStateId::new(284);
/// mangrove wood axis=y.
pub const MANGROVE_WOOD: BlockStateId = BlockStateId::new(287);
/// Stripped mangrove wood axis=y.
pub const STRIPPED_MANGROVE_WOOD: BlockStateId = BlockStateId::new(290);
/// `dark_oak` log axis=y (family 269..=280).
pub const DARK_OAK_LOG: BlockStateId = BlockStateId::new(269);
/// Stripped `dark_oak` log axis=y.
pub const STRIPPED_DARK_OAK_LOG: BlockStateId = BlockStateId::new(272);
/// `dark_oak` wood axis=y.
pub const DARK_OAK_WOOD: BlockStateId = BlockStateId::new(275);
/// Stripped `dark_oak` wood axis=y.
pub const STRIPPED_DARK_OAK_WOOD: BlockStateId = BlockStateId::new(278);
/// cherry log axis=y (family 257..=268).
pub const CHERRY_LOG: BlockStateId = BlockStateId::new(257);
/// Stripped cherry log axis=y.
pub const STRIPPED_CHERRY_LOG: BlockStateId = BlockStateId::new(260);
/// cherry wood axis=y.
pub const CHERRY_WOOD: BlockStateId = BlockStateId::new(263);
/// Stripped cherry wood axis=y.
pub const STRIPPED_CHERRY_WOOD: BlockStateId = BlockStateId::new(266);
/// acacia log axis=y (family 245..=256).
pub const ACACIA_LOG: BlockStateId = BlockStateId::new(245);
/// Stripped acacia log axis=y.
pub const STRIPPED_ACACIA_LOG: BlockStateId = BlockStateId::new(248);
/// acacia wood axis=y.
pub const ACACIA_WOOD: BlockStateId = BlockStateId::new(251);
/// Stripped acacia wood axis=y.
pub const STRIPPED_ACACIA_WOOD: BlockStateId = BlockStateId::new(254);
/// jungle log axis=y (family 233..=244).
pub const JUNGLE_LOG: BlockStateId = BlockStateId::new(233);
/// Stripped jungle log axis=y.
pub const STRIPPED_JUNGLE_LOG: BlockStateId = BlockStateId::new(236);
/// jungle wood axis=y.
pub const JUNGLE_WOOD: BlockStateId = BlockStateId::new(239);
/// Stripped jungle wood axis=y.
pub const STRIPPED_JUNGLE_WOOD: BlockStateId = BlockStateId::new(242);
/// birch log axis=y (family 221..=232).
pub const BIRCH_LOG: BlockStateId = BlockStateId::new(221);
/// Stripped birch log axis=y.
pub const STRIPPED_BIRCH_LOG: BlockStateId = BlockStateId::new(224);
/// birch wood axis=y.
pub const BIRCH_WOOD: BlockStateId = BlockStateId::new(227);
/// Stripped birch wood axis=y.
pub const STRIPPED_BIRCH_WOOD: BlockStateId = BlockStateId::new(230);

/// `sandstone`.
pub const SANDSTONE: BlockStateId = BlockStateId::new(599);
/// `chiseled_sandstone`.
pub const CHISELED_SANDSTONE: BlockStateId = BlockStateId::new(600);
/// `cut_sandstone`.
pub const CUT_SANDSTONE: BlockStateId = BlockStateId::new(601);
/// `smooth_sandstone`.
pub const SMOOTH_SANDSTONE: BlockStateId = BlockStateId::new(602);
/// `note_block`.
pub const NOTE_BLOCK: BlockStateId = BlockStateId::new(603);

/// `white_wool`.
pub const WHITE_WOOL: BlockStateId = BlockStateId::new(604);
/// `orange_wool`.
pub const ORANGE_WOOL: BlockStateId = BlockStateId::new(605);
/// `magenta_wool`.
pub const MAGENTA_WOOL: BlockStateId = BlockStateId::new(606);
/// `light_blue_wool`.
pub const LIGHT_BLUE_WOOL: BlockStateId = BlockStateId::new(607);
/// `yellow_wool`.
pub const YELLOW_WOOL: BlockStateId = BlockStateId::new(608);
/// `lime_wool`.
pub const LIME_WOOL: BlockStateId = BlockStateId::new(609);
/// `pink_wool`.
pub const PINK_WOOL: BlockStateId = BlockStateId::new(610);
/// `gray_wool`.
pub const GRAY_WOOL: BlockStateId = BlockStateId::new(611);
/// `light_gray_wool`.
pub const LIGHT_GRAY_WOOL: BlockStateId = BlockStateId::new(612);
/// `cyan_wool`.
pub const CYAN_WOOL: BlockStateId = BlockStateId::new(613);
/// `purple_wool`.
pub const PURPLE_WOOL: BlockStateId = BlockStateId::new(614);
/// `blue_wool`.
pub const BLUE_WOOL: BlockStateId = BlockStateId::new(615);
/// `brown_wool`.
pub const BROWN_WOOL: BlockStateId = BlockStateId::new(616);
/// `green_wool`.
pub const GREEN_WOOL: BlockStateId = BlockStateId::new(617);
/// `red_wool`.
pub const RED_WOOL: BlockStateId = BlockStateId::new(618);
/// `black_wool`.
pub const BLACK_WOOL: BlockStateId = BlockStateId::new(619);

/// Cobweb.
pub const COBWEB: BlockStateId = BlockStateId::new(620);
/// Short grass.
pub const SHORT_GRASS: BlockStateId = BlockStateId::new(621);
/// Fern.
pub const FERN: BlockStateId = BlockStateId::new(622);
/// Dead bush.
pub const DEAD_BUSH: BlockStateId = BlockStateId::new(623);
/// Bush.
pub const BUSH: BlockStateId = BlockStateId::new(624);
/// Short dry grass.
pub const SHORT_DRY_GRASS: BlockStateId = BlockStateId::new(625);

/// `dandelion`.
pub const DANDELION: BlockStateId = BlockStateId::new(626);
/// `golden_dandelion`.
pub const GOLDEN_DANDELION: BlockStateId = BlockStateId::new(627);
/// `torchflower`.
pub const TORCHFLOWER: BlockStateId = BlockStateId::new(628);
/// `poppy`.
pub const POPPY: BlockStateId = BlockStateId::new(629);
/// `blue_orchid`.
pub const BLUE_ORCHID: BlockStateId = BlockStateId::new(630);
/// `allium`.
pub const ALLIUM: BlockStateId = BlockStateId::new(631);
/// `azure_bluet`.
pub const AZURE_BLUET: BlockStateId = BlockStateId::new(632);
/// `red_tulip`.
pub const RED_TULIP: BlockStateId = BlockStateId::new(633);
/// `orange_tulip`.
pub const ORANGE_TULIP: BlockStateId = BlockStateId::new(634);
/// `white_tulip`.
pub const WHITE_TULIP: BlockStateId = BlockStateId::new(635);
/// `pink_tulip`.
pub const PINK_TULIP: BlockStateId = BlockStateId::new(636);
/// `oxeye_daisy`.
pub const OXEYE_DAISY: BlockStateId = BlockStateId::new(637);
/// `cornflower`.
pub const CORNFLOWER: BlockStateId = BlockStateId::new(638);
/// `wither_rose`.
pub const WITHER_ROSE: BlockStateId = BlockStateId::new(639);
/// `lily_of_the_valley`.
pub const LILY_OF_THE_VALLEY: BlockStateId = BlockStateId::new(640);
/// `brown_mushroom`.
pub const BROWN_MUSHROOM: BlockStateId = BlockStateId::new(641);
/// `red_mushroom`.
pub const RED_MUSHROOM: BlockStateId = BlockStateId::new(642);

/// `gold_block`.
pub const GOLD_BLOCK: BlockStateId = BlockStateId::new(643);
/// `iron_block`.
pub const IRON_BLOCK: BlockStateId = BlockStateId::new(644);
/// `bricks`.
pub const BRICKS: BlockStateId = BlockStateId::new(645);
/// `bookshelf`.
pub const BOOKSHELF: BlockStateId = BlockStateId::new(646);
/// `mossy_cobblestone`.
pub const MOSSY_COBBLESTONE: BlockStateId = BlockStateId::new(647);
/// `diamond_block`.
pub const DIAMOND_BLOCK: BlockStateId = BlockStateId::new(648);
/// `deepslate_diamond_ore`.
pub const DEEPSLATE_DIAMOND_ORE: BlockStateId = BlockStateId::new(649);

/// Farmland moisture 0 (dry).
pub const FARMLAND: BlockStateId = BlockStateId::new(650);
/// Wheat age 0.
pub const WHEAT: BlockStateId = BlockStateId::new(658);
/// Redstone ore.
pub const REDSTONE_ORE: BlockStateId = BlockStateId::new(666);
/// Deepslate redstone ore.
pub const DEEPSLATE_REDSTONE_ORE: BlockStateId = BlockStateId::new(667);
/// Farmland moisture of a state, if farmland.
#[must_use]
pub const fn farmland_moisture(id: BlockStateId) -> Option<u8> {
    if id.get() >= 650 && id.get() <= 657 {
        Some((id.get() - 650) as u8)
    } else {
        None
    }
}
/// Wheat age of a state, if wheat.
#[must_use]
pub const fn wheat_age(id: BlockStateId) -> Option<u8> {
    if id.get() >= 658 && id.get() <= 665 {
        Some((id.get() - 658) as u8)
    } else {
        None
    }
}

/// `stone_bricks`.
pub const STONE_BRICKS: BlockStateId = BlockStateId::new(668);
/// `mossy_stone_bricks`.
pub const MOSSY_STONE_BRICKS: BlockStateId = BlockStateId::new(669);
/// `cracked_stone_bricks`.
pub const CRACKED_STONE_BRICKS: BlockStateId = BlockStateId::new(670);
/// `chiseled_stone_bricks`.
pub const CHISELED_STONE_BRICKS: BlockStateId = BlockStateId::new(671);
/// `clay`.
pub const CLAY: BlockStateId = BlockStateId::new(672);
/// `terracotta`.
pub const TERRACOTTA: BlockStateId = BlockStateId::new(673);

/// `netherrack`.
pub const NETHERRACK: BlockStateId = BlockStateId::new(674);
/// `soul_sand`.
pub const SOUL_SAND: BlockStateId = BlockStateId::new(675);
/// `pumpkin`.
pub const PUMPKIN: BlockStateId = BlockStateId::new(676);
/// `carved_pumpkin`.
pub const CARVED_PUMPKIN: BlockStateId = BlockStateId::new(677);
/// `melon`.
pub const MELON: BlockStateId = BlockStateId::new(678);
/// `mycelium`.
pub const MYCELIUM: BlockStateId = BlockStateId::new(679);
/// `nether_bricks`.
pub const NETHER_BRICKS: BlockStateId = BlockStateId::new(680);

/// `end_stone`.
pub const END_STONE: BlockStateId = BlockStateId::new(681);
/// `end_stone_bricks`.
pub const END_STONE_BRICKS: BlockStateId = BlockStateId::new(682);
/// `prismarine`.
pub const PRISMARINE: BlockStateId = BlockStateId::new(683);
/// `prismarine_bricks`.
pub const PRISMARINE_BRICKS: BlockStateId = BlockStateId::new(684);
/// `dark_prismarine`.
pub const DARK_PRISMARINE: BlockStateId = BlockStateId::new(685);
/// `hay_block`.
pub const HAY_BLOCK: BlockStateId = BlockStateId::new(686);
/// `bone_block`.
pub const BONE_BLOCK: BlockStateId = BlockStateId::new(687);

/// `purpur_block`.
pub const PURPUR_BLOCK: BlockStateId = BlockStateId::new(688);
/// `purpur_pillar`.
pub const PURPUR_PILLAR: BlockStateId = BlockStateId::new(689);
/// `quartz_block`.
pub const QUARTZ_BLOCK: BlockStateId = BlockStateId::new(690);
/// `chiseled_quartz_block`.
pub const CHISELED_QUARTZ_BLOCK: BlockStateId = BlockStateId::new(691);
/// `quartz_pillar`.
pub const QUARTZ_PILLAR: BlockStateId = BlockStateId::new(692);
/// `smooth_quartz`.
pub const SMOOTH_QUARTZ: BlockStateId = BlockStateId::new(693);
/// `magma_block`.
pub const MAGMA_BLOCK: BlockStateId = BlockStateId::new(694);
/// `nether_wart_block`.
pub const NETHER_WART_BLOCK: BlockStateId = BlockStateId::new(695);

/// `white_concrete`.
pub const WHITE_CONCRETE: BlockStateId = BlockStateId::new(696);
/// `orange_concrete`.
pub const ORANGE_CONCRETE: BlockStateId = BlockStateId::new(697);
/// `magenta_concrete`.
pub const MAGENTA_CONCRETE: BlockStateId = BlockStateId::new(698);
/// `light_blue_concrete`.
pub const LIGHT_BLUE_CONCRETE: BlockStateId = BlockStateId::new(699);
/// `yellow_concrete`.
pub const YELLOW_CONCRETE: BlockStateId = BlockStateId::new(700);
/// `lime_concrete`.
pub const LIME_CONCRETE: BlockStateId = BlockStateId::new(701);
/// `pink_concrete`.
pub const PINK_CONCRETE: BlockStateId = BlockStateId::new(702);
/// `gray_concrete`.
pub const GRAY_CONCRETE: BlockStateId = BlockStateId::new(703);
/// `light_gray_concrete`.
pub const LIGHT_GRAY_CONCRETE: BlockStateId = BlockStateId::new(704);
/// `cyan_concrete`.
pub const CYAN_CONCRETE: BlockStateId = BlockStateId::new(705);
/// `purple_concrete`.
pub const PURPLE_CONCRETE: BlockStateId = BlockStateId::new(706);
/// `blue_concrete`.
pub const BLUE_CONCRETE: BlockStateId = BlockStateId::new(707);
/// `brown_concrete`.
pub const BROWN_CONCRETE: BlockStateId = BlockStateId::new(708);
/// `green_concrete`.
pub const GREEN_CONCRETE: BlockStateId = BlockStateId::new(709);
/// `red_concrete`.
pub const RED_CONCRETE: BlockStateId = BlockStateId::new(710);
/// `black_concrete`.
pub const BLACK_CONCRETE: BlockStateId = BlockStateId::new(711);

/// `white_concrete_powder`.
pub const WHITE_CONCRETE_POWDER: BlockStateId = BlockStateId::new(712);
/// `orange_concrete_powder`.
pub const ORANGE_CONCRETE_POWDER: BlockStateId = BlockStateId::new(713);
/// `magenta_concrete_powder`.
pub const MAGENTA_CONCRETE_POWDER: BlockStateId = BlockStateId::new(714);
/// `light_blue_concrete_powder`.
pub const LIGHT_BLUE_CONCRETE_POWDER: BlockStateId = BlockStateId::new(715);
/// `yellow_concrete_powder`.
pub const YELLOW_CONCRETE_POWDER: BlockStateId = BlockStateId::new(716);
/// `lime_concrete_powder`.
pub const LIME_CONCRETE_POWDER: BlockStateId = BlockStateId::new(717);
/// `pink_concrete_powder`.
pub const PINK_CONCRETE_POWDER: BlockStateId = BlockStateId::new(718);
/// `gray_concrete_powder`.
pub const GRAY_CONCRETE_POWDER: BlockStateId = BlockStateId::new(719);
/// `light_gray_concrete_powder`.
pub const LIGHT_GRAY_CONCRETE_POWDER: BlockStateId = BlockStateId::new(720);
/// `cyan_concrete_powder`.
pub const CYAN_CONCRETE_POWDER: BlockStateId = BlockStateId::new(721);
/// `purple_concrete_powder`.
pub const PURPLE_CONCRETE_POWDER: BlockStateId = BlockStateId::new(722);
/// `blue_concrete_powder`.
pub const BLUE_CONCRETE_POWDER: BlockStateId = BlockStateId::new(723);
/// `brown_concrete_powder`.
pub const BROWN_CONCRETE_POWDER: BlockStateId = BlockStateId::new(724);
/// `green_concrete_powder`.
pub const GREEN_CONCRETE_POWDER: BlockStateId = BlockStateId::new(725);
/// `red_concrete_powder`.
pub const RED_CONCRETE_POWDER: BlockStateId = BlockStateId::new(726);
/// `black_concrete_powder`.
pub const BLACK_CONCRETE_POWDER: BlockStateId = BlockStateId::new(727);

/// `white_terracotta`.
pub const WHITE_TERRACOTTA: BlockStateId = BlockStateId::new(728);
/// `orange_terracotta`.
pub const ORANGE_TERRACOTTA: BlockStateId = BlockStateId::new(729);
/// `magenta_terracotta`.
pub const MAGENTA_TERRACOTTA: BlockStateId = BlockStateId::new(730);
/// `light_blue_terracotta`.
pub const LIGHT_BLUE_TERRACOTTA: BlockStateId = BlockStateId::new(731);
/// `yellow_terracotta`.
pub const YELLOW_TERRACOTTA: BlockStateId = BlockStateId::new(732);
/// `lime_terracotta`.
pub const LIME_TERRACOTTA: BlockStateId = BlockStateId::new(733);
/// `pink_terracotta`.
pub const PINK_TERRACOTTA: BlockStateId = BlockStateId::new(734);
/// `gray_terracotta`.
pub const GRAY_TERRACOTTA: BlockStateId = BlockStateId::new(735);
/// `light_gray_terracotta`.
pub const LIGHT_GRAY_TERRACOTTA: BlockStateId = BlockStateId::new(736);
/// `cyan_terracotta`.
pub const CYAN_TERRACOTTA: BlockStateId = BlockStateId::new(737);
/// `purple_terracotta`.
pub const PURPLE_TERRACOTTA: BlockStateId = BlockStateId::new(738);
/// `blue_terracotta`.
pub const BLUE_TERRACOTTA: BlockStateId = BlockStateId::new(739);
/// `brown_terracotta`.
pub const BROWN_TERRACOTTA: BlockStateId = BlockStateId::new(740);
/// `green_terracotta`.
pub const GREEN_TERRACOTTA: BlockStateId = BlockStateId::new(741);
/// `red_terracotta`.
pub const RED_TERRACOTTA: BlockStateId = BlockStateId::new(742);
/// `black_terracotta`.
pub const BLACK_TERRACOTTA: BlockStateId = BlockStateId::new(743);

/// `white_glazed_terracotta`.
pub const WHITE_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(744);
/// `orange_glazed_terracotta`.
pub const ORANGE_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(745);
/// `magenta_glazed_terracotta`.
pub const MAGENTA_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(746);
/// `light_blue_glazed_terracotta`.
pub const LIGHT_BLUE_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(747);
/// `yellow_glazed_terracotta`.
pub const YELLOW_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(748);
/// `lime_glazed_terracotta`.
pub const LIME_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(749);
/// `pink_glazed_terracotta`.
pub const PINK_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(750);
/// `gray_glazed_terracotta`.
pub const GRAY_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(751);
/// `light_gray_glazed_terracotta`.
pub const LIGHT_GRAY_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(752);
/// `cyan_glazed_terracotta`.
pub const CYAN_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(753);
/// `purple_glazed_terracotta`.
pub const PURPLE_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(754);
/// `blue_glazed_terracotta`.
pub const BLUE_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(755);
/// `brown_glazed_terracotta`.
pub const BROWN_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(756);
/// `green_glazed_terracotta`.
pub const GREEN_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(757);
/// `red_glazed_terracotta`.
pub const RED_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(758);
/// `black_glazed_terracotta`.
pub const BLACK_GLAZED_TERRACOTTA: BlockStateId = BlockStateId::new(759);

/// `white_stained_glass`.
pub const WHITE_STAINED_GLASS: BlockStateId = BlockStateId::new(760);
/// `orange_stained_glass`.
pub const ORANGE_STAINED_GLASS: BlockStateId = BlockStateId::new(761);
/// `magenta_stained_glass`.
pub const MAGENTA_STAINED_GLASS: BlockStateId = BlockStateId::new(762);
/// `light_blue_stained_glass`.
pub const LIGHT_BLUE_STAINED_GLASS: BlockStateId = BlockStateId::new(763);
/// `yellow_stained_glass`.
pub const YELLOW_STAINED_GLASS: BlockStateId = BlockStateId::new(764);
/// `lime_stained_glass`.
pub const LIME_STAINED_GLASS: BlockStateId = BlockStateId::new(765);
/// `pink_stained_glass`.
pub const PINK_STAINED_GLASS: BlockStateId = BlockStateId::new(766);
/// `gray_stained_glass`.
pub const GRAY_STAINED_GLASS: BlockStateId = BlockStateId::new(767);
/// `light_gray_stained_glass`.
pub const LIGHT_GRAY_STAINED_GLASS: BlockStateId = BlockStateId::new(768);
/// `cyan_stained_glass`.
pub const CYAN_STAINED_GLASS: BlockStateId = BlockStateId::new(769);
/// `purple_stained_glass`.
pub const PURPLE_STAINED_GLASS: BlockStateId = BlockStateId::new(770);
/// `blue_stained_glass`.
pub const BLUE_STAINED_GLASS: BlockStateId = BlockStateId::new(771);
/// `brown_stained_glass`.
pub const BROWN_STAINED_GLASS: BlockStateId = BlockStateId::new(772);
/// `green_stained_glass`.
pub const GREEN_STAINED_GLASS: BlockStateId = BlockStateId::new(773);
/// `red_stained_glass`.
pub const RED_STAINED_GLASS: BlockStateId = BlockStateId::new(774);
/// `black_stained_glass`.
pub const BLACK_STAINED_GLASS: BlockStateId = BlockStateId::new(775);

/// `white_carpet`.
pub const WHITE_CARPET: BlockStateId = BlockStateId::new(776);
/// `orange_carpet`.
pub const ORANGE_CARPET: BlockStateId = BlockStateId::new(777);
/// `magenta_carpet`.
pub const MAGENTA_CARPET: BlockStateId = BlockStateId::new(778);
/// `light_blue_carpet`.
pub const LIGHT_BLUE_CARPET: BlockStateId = BlockStateId::new(779);
/// `yellow_carpet`.
pub const YELLOW_CARPET: BlockStateId = BlockStateId::new(780);
/// `lime_carpet`.
pub const LIME_CARPET: BlockStateId = BlockStateId::new(781);
/// `pink_carpet`.
pub const PINK_CARPET: BlockStateId = BlockStateId::new(782);
/// `gray_carpet`.
pub const GRAY_CARPET: BlockStateId = BlockStateId::new(783);
/// `light_gray_carpet`.
pub const LIGHT_GRAY_CARPET: BlockStateId = BlockStateId::new(784);
/// `cyan_carpet`.
pub const CYAN_CARPET: BlockStateId = BlockStateId::new(785);
/// `purple_carpet`.
pub const PURPLE_CARPET: BlockStateId = BlockStateId::new(786);
/// `blue_carpet`.
pub const BLUE_CARPET: BlockStateId = BlockStateId::new(787);
/// `brown_carpet`.
pub const BROWN_CARPET: BlockStateId = BlockStateId::new(788);
/// `green_carpet`.
pub const GREEN_CARPET: BlockStateId = BlockStateId::new(789);
/// `red_carpet`.
pub const RED_CARPET: BlockStateId = BlockStateId::new(790);
/// `black_carpet`.
pub const BLACK_CARPET: BlockStateId = BlockStateId::new(791);

/// `coal_block`.
pub const COAL_BLOCK: BlockStateId = BlockStateId::new(792);
/// `redstone_block`.
pub const REDSTONE_BLOCK: BlockStateId = BlockStateId::new(793);
/// `emerald_ore`.
pub const EMERALD_ORE: BlockStateId = BlockStateId::new(794);
/// `deepslate_emerald_ore`.
pub const DEEPSLATE_EMERALD_ORE: BlockStateId = BlockStateId::new(795);
/// `emerald_block`.
pub const EMERALD_BLOCK: BlockStateId = BlockStateId::new(796);
/// `blackstone`.
pub const BLACKSTONE: BlockStateId = BlockStateId::new(797);
/// `polished_blackstone`.
pub const POLISHED_BLACKSTONE: BlockStateId = BlockStateId::new(798);
/// `polished_blackstone_bricks`.
pub const POLISHED_BLACKSTONE_BRICKS: BlockStateId = BlockStateId::new(799);
/// `gilded_blackstone`.
pub const GILDED_BLACKSTONE: BlockStateId = BlockStateId::new(800);
/// `basalt`.
pub const BASALT: BlockStateId = BlockStateId::new(801);
/// `smooth_basalt`.
pub const SMOOTH_BASALT: BlockStateId = BlockStateId::new(802);

/// `copper_ore`.
pub const COPPER_ORE: BlockStateId = BlockStateId::new(803);
/// `deepslate_copper_ore`.
pub const DEEPSLATE_COPPER_ORE: BlockStateId = BlockStateId::new(804);
/// `raw_copper_block`.
pub const RAW_COPPER_BLOCK: BlockStateId = BlockStateId::new(805);
/// `deepslate`.
pub const DEEPSLATE: BlockStateId = BlockStateId::new(806);
/// `cobbled_deepslate`.
pub const COBBLED_DEEPSLATE: BlockStateId = BlockStateId::new(807);
/// `polished_deepslate`.
pub const POLISHED_DEEPSLATE: BlockStateId = BlockStateId::new(808);
/// `deepslate_bricks`.
pub const DEEPSLATE_BRICKS: BlockStateId = BlockStateId::new(809);
/// `deepslate_tiles`.
pub const DEEPSLATE_TILES: BlockStateId = BlockStateId::new(810);
/// `tuff`.
pub const TUFF: BlockStateId = BlockStateId::new(811);
/// `polished_tuff`.
pub const POLISHED_TUFF: BlockStateId = BlockStateId::new(812);
/// `tuff_bricks`.
pub const TUFF_BRICKS: BlockStateId = BlockStateId::new(813);
/// `calcite`.
pub const CALCITE: BlockStateId = BlockStateId::new(814);
/// `amethyst_block`.
pub const AMETHYST_BLOCK: BlockStateId = BlockStateId::new(815);
/// `budding_amethyst`.
pub const BUDDING_AMETHYST: BlockStateId = BlockStateId::new(816);

/// `moss_block`.
pub const MOSS_BLOCK: BlockStateId = BlockStateId::new(817);
/// `dripstone_block`.
pub const DRIPSTONE_BLOCK: BlockStateId = BlockStateId::new(818);
/// `packed_mud`.
pub const PACKED_MUD: BlockStateId = BlockStateId::new(819);
/// `mud_bricks`.
pub const MUD_BRICKS: BlockStateId = BlockStateId::new(820);
/// `sculk`.
pub const SCULK: BlockStateId = BlockStateId::new(821);

/// `snow_block`.
pub const SNOW_BLOCK: BlockStateId = BlockStateId::new(822);
/// `packed_ice`.
pub const PACKED_ICE: BlockStateId = BlockStateId::new(823);
/// `blue_ice`.
pub const BLUE_ICE: BlockStateId = BlockStateId::new(824);
/// `powder_snow`.
pub const POWDER_SNOW: BlockStateId = BlockStateId::new(825);

/// `ice`.
pub const ICE: BlockStateId = BlockStateId::new(826);

/// `soul_soil`.
pub const SOUL_SOIL: BlockStateId = BlockStateId::new(827);
/// `warped_wart_block`.
pub const WARPED_WART_BLOCK: BlockStateId = BlockStateId::new(828);
/// `shroomlight`.
pub const SHROOMLIGHT: BlockStateId = BlockStateId::new(829);
/// `crying_obsidian`.
pub const CRYING_OBSIDIAN: BlockStateId = BlockStateId::new(830);
/// `ancient_debris`.
pub const ANCIENT_DEBRIS: BlockStateId = BlockStateId::new(831);
/// `netherite_block`.
pub const NETHERITE_BLOCK: BlockStateId = BlockStateId::new(832);
/// `lodestone`.
pub const LODESTONE: BlockStateId = BlockStateId::new(833);

/// `sea_lantern`.
pub const SEA_LANTERN: BlockStateId = BlockStateId::new(834);
/// `tube_coral_block`.
pub const TUBE_CORAL_BLOCK: BlockStateId = BlockStateId::new(835);
/// `brain_coral_block`.
pub const BRAIN_CORAL_BLOCK: BlockStateId = BlockStateId::new(836);
/// `bubble_coral_block`.
pub const BUBBLE_CORAL_BLOCK: BlockStateId = BlockStateId::new(837);
/// `fire_coral_block`.
pub const FIRE_CORAL_BLOCK: BlockStateId = BlockStateId::new(838);
/// `horn_coral_block`.
pub const HORN_CORAL_BLOCK: BlockStateId = BlockStateId::new(839);
/// `dead_tube_coral_block`.
pub const DEAD_TUBE_CORAL_BLOCK: BlockStateId = BlockStateId::new(840);
/// `dead_brain_coral_block`.
pub const DEAD_BRAIN_CORAL_BLOCK: BlockStateId = BlockStateId::new(841);
/// `dead_bubble_coral_block`.
pub const DEAD_BUBBLE_CORAL_BLOCK: BlockStateId = BlockStateId::new(842);
/// `dead_fire_coral_block`.
pub const DEAD_FIRE_CORAL_BLOCK: BlockStateId = BlockStateId::new(843);
/// `dead_horn_coral_block`.
pub const DEAD_HORN_CORAL_BLOCK: BlockStateId = BlockStateId::new(844);

/// `copper_block`.
pub const COPPER_BLOCK: BlockStateId = BlockStateId::new(845);
/// `cut_copper`.
pub const CUT_COPPER: BlockStateId = BlockStateId::new(846);
/// `chiseled_copper`.
pub const CHISELED_COPPER: BlockStateId = BlockStateId::new(847);
/// `copper_grate`.
pub const COPPER_GRATE: BlockStateId = BlockStateId::new(848);
/// `exposed_copper`.
pub const EXPOSED_COPPER: BlockStateId = BlockStateId::new(849);
/// `exposed_cut_copper`.
pub const EXPOSED_CUT_COPPER: BlockStateId = BlockStateId::new(850);
/// `exposed_chiseled_copper`.
pub const EXPOSED_CHISELED_COPPER: BlockStateId = BlockStateId::new(851);
/// `exposed_copper_grate`.
pub const EXPOSED_COPPER_GRATE: BlockStateId = BlockStateId::new(852);
/// `weathered_copper`.
pub const WEATHERED_COPPER: BlockStateId = BlockStateId::new(853);
/// `weathered_cut_copper`.
pub const WEATHERED_CUT_COPPER: BlockStateId = BlockStateId::new(854);
/// `weathered_chiseled_copper`.
pub const WEATHERED_CHISELED_COPPER: BlockStateId = BlockStateId::new(855);
/// `weathered_copper_grate`.
pub const WEATHERED_COPPER_GRATE: BlockStateId = BlockStateId::new(856);
/// `oxidized_copper`.
pub const OXIDIZED_COPPER: BlockStateId = BlockStateId::new(857);
/// `oxidized_cut_copper`.
pub const OXIDIZED_CUT_COPPER: BlockStateId = BlockStateId::new(858);
/// `oxidized_chiseled_copper`.
pub const OXIDIZED_CHISELED_COPPER: BlockStateId = BlockStateId::new(859);
/// `oxidized_copper_grate`.
pub const OXIDIZED_COPPER_GRATE: BlockStateId = BlockStateId::new(860);

/// `resin_block`.
pub const RESIN_BLOCK: BlockStateId = BlockStateId::new(861);
/// `resin_bricks`.
pub const RESIN_BRICKS: BlockStateId = BlockStateId::new(862);
/// `pale_moss_block`.
pub const PALE_MOSS_BLOCK: BlockStateId = BlockStateId::new(863);
/// `creaking_heart`.
pub const CREAKING_HEART: BlockStateId = BlockStateId::new(864);

/// `slime_block`.
pub const SLIME_BLOCK: BlockStateId = BlockStateId::new(865);
/// `honey_block`.
pub const HONEY_BLOCK: BlockStateId = BlockStateId::new(866);
/// `target`.
pub const TARGET: BlockStateId = BlockStateId::new(867);

/// `cartography_table`.
pub const CARTOGRAPHY_TABLE: BlockStateId = BlockStateId::new(868);
/// `fletching_table`.
pub const FLETCHING_TABLE: BlockStateId = BlockStateId::new(869);
/// `smithing_table`.
pub const SMITHING_TABLE: BlockStateId = BlockStateId::new(870);
/// `loom`.
pub const LOOM: BlockStateId = BlockStateId::new(871);

/// `barrel`.
pub const BARREL: BlockStateId = BlockStateId::new(872);

/// `cactus`.
pub const CACTUS: BlockStateId = BlockStateId::new(873);

/// `rooted_dirt`.
pub const ROOTED_DIRT: BlockStateId = BlockStateId::new(874);

/// `smooth_stone`.
pub const SMOOTH_STONE: BlockStateId = BlockStateId::new(875);
/// `red_sandstone`.
pub const RED_SANDSTONE: BlockStateId = BlockStateId::new(876);
/// `chiseled_red_sandstone`.
pub const CHISELED_RED_SANDSTONE: BlockStateId = BlockStateId::new(877);
/// `cut_red_sandstone`.
pub const CUT_RED_SANDSTONE: BlockStateId = BlockStateId::new(878);
/// `smooth_red_sandstone`.
pub const SMOOTH_RED_SANDSTONE: BlockStateId = BlockStateId::new(879);

/// `crimson_nylium`.
pub const CRIMSON_NYLIUM: BlockStateId = BlockStateId::new(880);
/// `warped_nylium`.
pub const WARPED_NYLIUM: BlockStateId = BlockStateId::new(881);
/// `chiseled_nether_bricks`.
pub const CHISELED_NETHER_BRICKS: BlockStateId = BlockStateId::new(882);
/// `cracked_nether_bricks`.
pub const CRACKED_NETHER_BRICKS: BlockStateId = BlockStateId::new(883);
/// `red_nether_bricks`.
pub const RED_NETHER_BRICKS: BlockStateId = BlockStateId::new(884);

/// `crimson_planks`.
pub const CRIMSON_PLANKS: BlockStateId = BlockStateId::new(885);
/// `warped_planks`.
pub const WARPED_PLANKS: BlockStateId = BlockStateId::new(886);
/// `polished_basalt`.
pub const POLISHED_BASALT: BlockStateId = BlockStateId::new(887);
/// `quartz_bricks`.
pub const QUARTZ_BRICKS: BlockStateId = BlockStateId::new(888);

/// `infested_stone`.
pub const INFESTED_STONE: BlockStateId = BlockStateId::new(889);
/// `infested_cobblestone`.
pub const INFESTED_COBBLESTONE: BlockStateId = BlockStateId::new(890);
/// `infested_stone_bricks`.
pub const INFESTED_STONE_BRICKS: BlockStateId = BlockStateId::new(891);
/// `infested_mossy_stone_bricks`.
pub const INFESTED_MOSSY_STONE_BRICKS: BlockStateId = BlockStateId::new(892);
/// `infested_cracked_stone_bricks`.
pub const INFESTED_CRACKED_STONE_BRICKS: BlockStateId = BlockStateId::new(893);
/// `infested_chiseled_stone_bricks`.
pub const INFESTED_CHISELED_STONE_BRICKS: BlockStateId = BlockStateId::new(894);
/// `infested_deepslate`.
pub const INFESTED_DEEPSLATE: BlockStateId = BlockStateId::new(895);

/// `chiseled_deepslate`.
pub const CHISELED_DEEPSLATE: BlockStateId = BlockStateId::new(896);
/// `cracked_deepslate_bricks`.
pub const CRACKED_DEEPSLATE_BRICKS: BlockStateId = BlockStateId::new(897);
/// `cracked_deepslate_tiles`.
pub const CRACKED_DEEPSLATE_TILES: BlockStateId = BlockStateId::new(898);
/// `reinforced_deepslate`.
pub const REINFORCED_DEEPSLATE: BlockStateId = BlockStateId::new(899);

/// `raw_iron_block`.
pub const RAW_IRON_BLOCK: BlockStateId = BlockStateId::new(900);
/// `raw_gold_block`.
pub const RAW_GOLD_BLOCK: BlockStateId = BlockStateId::new(901);

/// `dried_kelp_block`.
pub const DRIED_KELP_BLOCK: BlockStateId = BlockStateId::new(902);
/// `honeycomb_block`.
pub const HONEYCOMB_BLOCK: BlockStateId = BlockStateId::new(903);

/// `cracked_polished_blackstone_bricks`.
pub const CRACKED_POLISHED_BLACKSTONE_BRICKS: BlockStateId = BlockStateId::new(904);
/// `chiseled_tuff_bricks`.
pub const CHISELED_TUFF_BRICKS: BlockStateId = BlockStateId::new(905);
/// `chiseled_resin_bricks`.
pub const CHISELED_RESIN_BRICKS: BlockStateId = BlockStateId::new(906);
/// `nether_quartz_ore`.
pub const NETHER_QUARTZ_ORE: BlockStateId = BlockStateId::new(907);
/// `waxed_copper_block`.
pub const WAXED_COPPER_BLOCK: BlockStateId = BlockStateId::new(908);

/// `waxed_exposed_copper`.
pub const WAXED_EXPOSED_COPPER: BlockStateId = BlockStateId::new(909);
/// `waxed_weathered_copper`.
pub const WAXED_WEATHERED_COPPER: BlockStateId = BlockStateId::new(910);
/// `waxed_oxidized_copper`.
pub const WAXED_OXIDIZED_COPPER: BlockStateId = BlockStateId::new(911);

/// `waxed_cut_copper`.
pub const WAXED_CUT_COPPER: BlockStateId = BlockStateId::new(912);
/// `waxed_exposed_cut_copper`.
pub const WAXED_EXPOSED_CUT_COPPER: BlockStateId = BlockStateId::new(913);
/// `waxed_weathered_cut_copper`.
pub const WAXED_WEATHERED_CUT_COPPER: BlockStateId = BlockStateId::new(914);
/// `waxed_oxidized_cut_copper`.
pub const WAXED_OXIDIZED_CUT_COPPER: BlockStateId = BlockStateId::new(915);

/// `waxed_chiseled_copper`.
pub const WAXED_CHISELED_COPPER: BlockStateId = BlockStateId::new(916);
/// `waxed_exposed_chiseled_copper`.
pub const WAXED_EXPOSED_CHISELED_COPPER: BlockStateId = BlockStateId::new(917);
/// `waxed_weathered_chiseled_copper`.
pub const WAXED_WEATHERED_CHISELED_COPPER: BlockStateId = BlockStateId::new(918);
/// `waxed_oxidized_chiseled_copper`.
pub const WAXED_OXIDIZED_CHISELED_COPPER: BlockStateId = BlockStateId::new(919);

/// `waxed_copper_grate`.
pub const WAXED_COPPER_GRATE: BlockStateId = BlockStateId::new(920);
/// `waxed_exposed_copper_grate`.
pub const WAXED_EXPOSED_COPPER_GRATE: BlockStateId = BlockStateId::new(921);
/// `waxed_weathered_copper_grate`.
pub const WAXED_WEATHERED_COPPER_GRATE: BlockStateId = BlockStateId::new(922);
/// `waxed_oxidized_copper_grate`.
pub const WAXED_OXIDIZED_COPPER_GRATE: BlockStateId = BlockStateId::new(923);

/// `brown_mushroom_block`.
pub const BROWN_MUSHROOM_BLOCK: BlockStateId = BlockStateId::new(924);
/// `red_mushroom_block`.
pub const RED_MUSHROOM_BLOCK: BlockStateId = BlockStateId::new(925);
/// `mushroom_stem`.
pub const MUSHROOM_STEM: BlockStateId = BlockStateId::new(926);

/// `chiseled_tuff`.
pub const CHISELED_TUFF: BlockStateId = BlockStateId::new(927);
/// `ochre_froglight`.
pub const OCHRE_FROGLIGHT: BlockStateId = BlockStateId::new(928);
/// `verdant_froglight`.
pub const VERDANT_FROGLIGHT: BlockStateId = BlockStateId::new(929);
/// `pearlescent_froglight`.
pub const PEARLESCENT_FROGLIGHT: BlockStateId = BlockStateId::new(930);

/// `resin_brick_slab` bottom.
pub const RESIN_BRICK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(931);
/// `resin_brick_slab` top.
pub const RESIN_BRICK_SLAB_TOP: BlockStateId = BlockStateId::new(932);
/// `prismarine_slab` bottom.
pub const PRISMARINE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(933);
/// `prismarine_slab` top.
pub const PRISMARINE_SLAB_TOP: BlockStateId = BlockStateId::new(934);
/// `prismarine_brick_slab` bottom.
pub const PRISMARINE_BRICK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(935);
/// `prismarine_brick_slab` top.
pub const PRISMARINE_BRICK_SLAB_TOP: BlockStateId = BlockStateId::new(936);
/// `dark_prismarine_slab` bottom.
pub const DARK_PRISMARINE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(937);
/// `dark_prismarine_slab` top.
pub const DARK_PRISMARINE_SLAB_TOP: BlockStateId = BlockStateId::new(938);
/// `spruce_slab` bottom.
pub const SPRUCE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(939);
/// `spruce_slab` top.
pub const SPRUCE_SLAB_TOP: BlockStateId = BlockStateId::new(940);
/// `birch_slab` bottom.
pub const BIRCH_SLAB_BOTTOM: BlockStateId = BlockStateId::new(941);
/// `birch_slab` top.
pub const BIRCH_SLAB_TOP: BlockStateId = BlockStateId::new(942);
/// `jungle_slab` bottom.
pub const JUNGLE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(943);
/// `jungle_slab` top.
pub const JUNGLE_SLAB_TOP: BlockStateId = BlockStateId::new(944);
/// `acacia_slab` bottom.
pub const ACACIA_SLAB_BOTTOM: BlockStateId = BlockStateId::new(945);
/// `acacia_slab` top.
pub const ACACIA_SLAB_TOP: BlockStateId = BlockStateId::new(946);
/// `cherry_slab` bottom.
pub const CHERRY_SLAB_BOTTOM: BlockStateId = BlockStateId::new(947);
/// `cherry_slab` top.
pub const CHERRY_SLAB_TOP: BlockStateId = BlockStateId::new(948);
/// `dark_oak_slab` bottom.
pub const DARK_OAK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(949);
/// `dark_oak_slab` top.
pub const DARK_OAK_SLAB_TOP: BlockStateId = BlockStateId::new(950);
/// `pale_oak_slab` bottom.
pub const PALE_OAK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(951);
/// `pale_oak_slab` top.
pub const PALE_OAK_SLAB_TOP: BlockStateId = BlockStateId::new(952);
/// `mangrove_slab` bottom.
pub const MANGROVE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(953);
/// `mangrove_slab` top.
pub const MANGROVE_SLAB_TOP: BlockStateId = BlockStateId::new(954);
/// `bamboo_slab` bottom.
pub const BAMBOO_SLAB_BOTTOM: BlockStateId = BlockStateId::new(955);
/// `bamboo_slab` top.
pub const BAMBOO_SLAB_TOP: BlockStateId = BlockStateId::new(956);
/// `bamboo_mosaic_slab` bottom.
pub const BAMBOO_MOSAIC_SLAB_BOTTOM: BlockStateId = BlockStateId::new(957);
/// `bamboo_mosaic_slab` top.
pub const BAMBOO_MOSAIC_SLAB_TOP: BlockStateId = BlockStateId::new(958);
/// `stone_slab` bottom.
pub const STONE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(959);
/// `stone_slab` top.
pub const STONE_SLAB_TOP: BlockStateId = BlockStateId::new(960);
/// `smooth_stone_slab` bottom.
pub const SMOOTH_STONE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(961);
/// `smooth_stone_slab` top.
pub const SMOOTH_STONE_SLAB_TOP: BlockStateId = BlockStateId::new(962);
/// `sandstone_slab` bottom.
pub const SANDSTONE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(963);
/// `sandstone_slab` top.
pub const SANDSTONE_SLAB_TOP: BlockStateId = BlockStateId::new(964);
/// `cut_sandstone_slab` bottom.
pub const CUT_SANDSTONE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(965);
/// `cut_sandstone_slab` top.
pub const CUT_SANDSTONE_SLAB_TOP: BlockStateId = BlockStateId::new(966);
/// `petrified_oak_slab` bottom.
pub const PETRIFIED_OAK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(967);
/// `petrified_oak_slab` top.
pub const PETRIFIED_OAK_SLAB_TOP: BlockStateId = BlockStateId::new(968);
/// `cobblestone_slab` bottom.
pub const COBBLESTONE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(969);
/// `cobblestone_slab` top.
pub const COBBLESTONE_SLAB_TOP: BlockStateId = BlockStateId::new(970);
/// `brick_slab` bottom.
pub const BRICK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(971);
/// `brick_slab` top.
pub const BRICK_SLAB_TOP: BlockStateId = BlockStateId::new(972);
/// `stone_brick_slab` bottom.
pub const STONE_BRICK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(973);
/// `stone_brick_slab` top.
pub const STONE_BRICK_SLAB_TOP: BlockStateId = BlockStateId::new(974);
/// `mud_brick_slab` bottom.
pub const MUD_BRICK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(975);
/// `mud_brick_slab` top.
pub const MUD_BRICK_SLAB_TOP: BlockStateId = BlockStateId::new(976);
/// `nether_brick_slab` bottom.
pub const NETHER_BRICK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(977);
/// `nether_brick_slab` top.
pub const NETHER_BRICK_SLAB_TOP: BlockStateId = BlockStateId::new(978);
/// `quartz_slab` bottom.
pub const QUARTZ_SLAB_BOTTOM: BlockStateId = BlockStateId::new(979);
/// `quartz_slab` top.
pub const QUARTZ_SLAB_TOP: BlockStateId = BlockStateId::new(980);
/// `red_sandstone_slab` bottom.
pub const RED_SANDSTONE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(981);
/// `red_sandstone_slab` top.
pub const RED_SANDSTONE_SLAB_TOP: BlockStateId = BlockStateId::new(982);
/// `cut_red_sandstone_slab` bottom.
pub const CUT_RED_SANDSTONE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(983);
/// `cut_red_sandstone_slab` top.
pub const CUT_RED_SANDSTONE_SLAB_TOP: BlockStateId = BlockStateId::new(984);
/// `purpur_slab` bottom.
pub const PURPUR_SLAB_BOTTOM: BlockStateId = BlockStateId::new(985);
/// `purpur_slab` top.
pub const PURPUR_SLAB_TOP: BlockStateId = BlockStateId::new(986);
/// `polished_granite_slab` bottom.
pub const POLISHED_GRANITE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(987);
/// `polished_granite_slab` top.
pub const POLISHED_GRANITE_SLAB_TOP: BlockStateId = BlockStateId::new(988);
/// `smooth_red_sandstone_slab` bottom.
pub const SMOOTH_RED_SANDSTONE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(989);
/// `smooth_red_sandstone_slab` top.
pub const SMOOTH_RED_SANDSTONE_SLAB_TOP: BlockStateId = BlockStateId::new(990);
/// `mossy_stone_brick_slab` bottom.
pub const MOSSY_STONE_BRICK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(991);
/// `mossy_stone_brick_slab` top.
pub const MOSSY_STONE_BRICK_SLAB_TOP: BlockStateId = BlockStateId::new(992);
/// `polished_diorite_slab` bottom.
pub const POLISHED_DIORITE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(993);
/// `polished_diorite_slab` top.
pub const POLISHED_DIORITE_SLAB_TOP: BlockStateId = BlockStateId::new(994);
/// `mossy_cobblestone_slab` bottom.
pub const MOSSY_COBBLESTONE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(995);
/// `mossy_cobblestone_slab` top.
pub const MOSSY_COBBLESTONE_SLAB_TOP: BlockStateId = BlockStateId::new(996);
/// `end_stone_brick_slab` bottom.
pub const END_STONE_BRICK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(997);
/// `end_stone_brick_slab` top.
pub const END_STONE_BRICK_SLAB_TOP: BlockStateId = BlockStateId::new(998);
/// `smooth_sandstone_slab` bottom.
pub const SMOOTH_SANDSTONE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(999);
/// `smooth_sandstone_slab` top.
pub const SMOOTH_SANDSTONE_SLAB_TOP: BlockStateId = BlockStateId::new(1000);
/// `smooth_quartz_slab` bottom.
pub const SMOOTH_QUARTZ_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1001);
/// `smooth_quartz_slab` top.
pub const SMOOTH_QUARTZ_SLAB_TOP: BlockStateId = BlockStateId::new(1002);
/// `granite_slab` bottom.
pub const GRANITE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1003);
/// `granite_slab` top.
pub const GRANITE_SLAB_TOP: BlockStateId = BlockStateId::new(1004);
/// `andesite_slab` bottom.
pub const ANDESITE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1005);
/// `andesite_slab` top.
pub const ANDESITE_SLAB_TOP: BlockStateId = BlockStateId::new(1006);
/// `red_nether_brick_slab` bottom.
pub const RED_NETHER_BRICK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1007);
/// `red_nether_brick_slab` top.
pub const RED_NETHER_BRICK_SLAB_TOP: BlockStateId = BlockStateId::new(1008);
/// `polished_andesite_slab` bottom.
pub const POLISHED_ANDESITE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1009);
/// `polished_andesite_slab` top.
pub const POLISHED_ANDESITE_SLAB_TOP: BlockStateId = BlockStateId::new(1010);
/// `diorite_slab` bottom.
pub const DIORITE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1011);
/// `diorite_slab` top.
pub const DIORITE_SLAB_TOP: BlockStateId = BlockStateId::new(1012);
/// `crimson_slab` bottom.
pub const CRIMSON_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1013);
/// `crimson_slab` top.
pub const CRIMSON_SLAB_TOP: BlockStateId = BlockStateId::new(1014);
/// `warped_slab` bottom.
pub const WARPED_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1015);
/// `warped_slab` top.
pub const WARPED_SLAB_TOP: BlockStateId = BlockStateId::new(1016);
/// `blackstone_slab` bottom.
pub const BLACKSTONE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1017);
/// `blackstone_slab` top.
pub const BLACKSTONE_SLAB_TOP: BlockStateId = BlockStateId::new(1018);
/// `polished_blackstone_brick_slab` bottom.
pub const POLISHED_BLACKSTONE_BRICK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1019);
/// `polished_blackstone_brick_slab` top.
pub const POLISHED_BLACKSTONE_BRICK_SLAB_TOP: BlockStateId = BlockStateId::new(1020);
/// `polished_blackstone_slab` bottom.
pub const POLISHED_BLACKSTONE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1021);
/// `polished_blackstone_slab` top.
pub const POLISHED_BLACKSTONE_SLAB_TOP: BlockStateId = BlockStateId::new(1022);
/// `tuff_slab` bottom.
pub const TUFF_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1023);
/// `tuff_slab` top.
pub const TUFF_SLAB_TOP: BlockStateId = BlockStateId::new(1024);
/// `polished_tuff_slab` bottom.
pub const POLISHED_TUFF_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1025);
/// `polished_tuff_slab` top.
pub const POLISHED_TUFF_SLAB_TOP: BlockStateId = BlockStateId::new(1026);
/// `tuff_brick_slab` bottom.
pub const TUFF_BRICK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1027);
/// `tuff_brick_slab` top.
pub const TUFF_BRICK_SLAB_TOP: BlockStateId = BlockStateId::new(1028);
/// `oxidized_cut_copper_slab` bottom.
pub const OXIDIZED_CUT_COPPER_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1029);
/// `oxidized_cut_copper_slab` top.
pub const OXIDIZED_CUT_COPPER_SLAB_TOP: BlockStateId = BlockStateId::new(1030);
/// `weathered_cut_copper_slab` bottom.
pub const WEATHERED_CUT_COPPER_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1031);
/// `weathered_cut_copper_slab` top.
pub const WEATHERED_CUT_COPPER_SLAB_TOP: BlockStateId = BlockStateId::new(1032);
/// `exposed_cut_copper_slab` bottom.
pub const EXPOSED_CUT_COPPER_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1033);
/// `exposed_cut_copper_slab` top.
pub const EXPOSED_CUT_COPPER_SLAB_TOP: BlockStateId = BlockStateId::new(1034);
/// `cut_copper_slab` bottom.
pub const CUT_COPPER_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1035);
/// `cut_copper_slab` top.
pub const CUT_COPPER_SLAB_TOP: BlockStateId = BlockStateId::new(1036);
/// `waxed_oxidized_cut_copper_slab` bottom.
pub const WAXED_OXIDIZED_CUT_COPPER_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1037);
/// `waxed_oxidized_cut_copper_slab` top.
pub const WAXED_OXIDIZED_CUT_COPPER_SLAB_TOP: BlockStateId = BlockStateId::new(1038);
/// `waxed_weathered_cut_copper_slab` bottom.
pub const WAXED_WEATHERED_CUT_COPPER_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1039);
/// `waxed_weathered_cut_copper_slab` top.
pub const WAXED_WEATHERED_CUT_COPPER_SLAB_TOP: BlockStateId = BlockStateId::new(1040);
/// `waxed_exposed_cut_copper_slab` bottom.
pub const WAXED_EXPOSED_CUT_COPPER_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1041);
/// `waxed_exposed_cut_copper_slab` top.
pub const WAXED_EXPOSED_CUT_COPPER_SLAB_TOP: BlockStateId = BlockStateId::new(1042);
/// `waxed_cut_copper_slab` bottom.
pub const WAXED_CUT_COPPER_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1043);
/// `waxed_cut_copper_slab` top.
pub const WAXED_CUT_COPPER_SLAB_TOP: BlockStateId = BlockStateId::new(1044);
/// `cobbled_deepslate_slab` bottom.
pub const COBBLED_DEEPSLATE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1045);
/// `cobbled_deepslate_slab` top.
pub const COBBLED_DEEPSLATE_SLAB_TOP: BlockStateId = BlockStateId::new(1046);
/// `polished_deepslate_slab` bottom.
pub const POLISHED_DEEPSLATE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1047);
/// `polished_deepslate_slab` top.
pub const POLISHED_DEEPSLATE_SLAB_TOP: BlockStateId = BlockStateId::new(1048);
/// `deepslate_tile_slab` bottom.
pub const DEEPSLATE_TILE_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1049);
/// `deepslate_tile_slab` top.
pub const DEEPSLATE_TILE_SLAB_TOP: BlockStateId = BlockStateId::new(1050);
/// `deepslate_brick_slab` bottom.
pub const DEEPSLATE_BRICK_SLAB_BOTTOM: BlockStateId = BlockStateId::new(1051);
/// `deepslate_brick_slab` top.
pub const DEEPSLATE_BRICK_SLAB_TOP: BlockStateId = BlockStateId::new(1052);

/// `oak_stairs`.
pub const OAK_STAIRS: BlockStateId = BlockStateId::new(1053);
/// `cobblestone_stairs`.
pub const COBBLESTONE_STAIRS: BlockStateId = BlockStateId::new(1054);
/// `brick_stairs`.
pub const BRICK_STAIRS: BlockStateId = BlockStateId::new(1055);
/// `stone_brick_stairs`.
pub const STONE_BRICK_STAIRS: BlockStateId = BlockStateId::new(1056);
/// `mud_brick_stairs`.
pub const MUD_BRICK_STAIRS: BlockStateId = BlockStateId::new(1057);
/// `resin_brick_stairs`.
pub const RESIN_BRICK_STAIRS: BlockStateId = BlockStateId::new(1058);
/// `nether_brick_stairs`.
pub const NETHER_BRICK_STAIRS: BlockStateId = BlockStateId::new(1059);
/// `sandstone_stairs`.
pub const SANDSTONE_STAIRS: BlockStateId = BlockStateId::new(1060);
/// `spruce_stairs`.
pub const SPRUCE_STAIRS: BlockStateId = BlockStateId::new(1061);
/// `birch_stairs`.
pub const BIRCH_STAIRS: BlockStateId = BlockStateId::new(1062);
/// `jungle_stairs`.
pub const JUNGLE_STAIRS: BlockStateId = BlockStateId::new(1063);
/// `quartz_stairs`.
pub const QUARTZ_STAIRS: BlockStateId = BlockStateId::new(1064);
/// `acacia_stairs`.
pub const ACACIA_STAIRS: BlockStateId = BlockStateId::new(1065);
/// `cherry_stairs`.
pub const CHERRY_STAIRS: BlockStateId = BlockStateId::new(1066);
/// `dark_oak_stairs`.
pub const DARK_OAK_STAIRS: BlockStateId = BlockStateId::new(1067);
/// `pale_oak_stairs`.
pub const PALE_OAK_STAIRS: BlockStateId = BlockStateId::new(1068);
/// `mangrove_stairs`.
pub const MANGROVE_STAIRS: BlockStateId = BlockStateId::new(1069);
/// `bamboo_stairs`.
pub const BAMBOO_STAIRS: BlockStateId = BlockStateId::new(1070);
/// `bamboo_mosaic_stairs`.
pub const BAMBOO_MOSAIC_STAIRS: BlockStateId = BlockStateId::new(1071);
/// `prismarine_stairs`.
pub const PRISMARINE_STAIRS: BlockStateId = BlockStateId::new(1072);
/// `prismarine_brick_stairs`.
pub const PRISMARINE_BRICK_STAIRS: BlockStateId = BlockStateId::new(1073);
/// `dark_prismarine_stairs`.
pub const DARK_PRISMARINE_STAIRS: BlockStateId = BlockStateId::new(1074);
/// `red_sandstone_stairs`.
pub const RED_SANDSTONE_STAIRS: BlockStateId = BlockStateId::new(1075);
/// `purpur_stairs`.
pub const PURPUR_STAIRS: BlockStateId = BlockStateId::new(1076);
/// `polished_granite_stairs`.
pub const POLISHED_GRANITE_STAIRS: BlockStateId = BlockStateId::new(1077);
/// `smooth_red_sandstone_stairs`.
pub const SMOOTH_RED_SANDSTONE_STAIRS: BlockStateId = BlockStateId::new(1078);
/// `mossy_stone_brick_stairs`.
pub const MOSSY_STONE_BRICK_STAIRS: BlockStateId = BlockStateId::new(1079);
/// `polished_diorite_stairs`.
pub const POLISHED_DIORITE_STAIRS: BlockStateId = BlockStateId::new(1080);
/// `mossy_cobblestone_stairs`.
pub const MOSSY_COBBLESTONE_STAIRS: BlockStateId = BlockStateId::new(1081);
/// `end_stone_brick_stairs`.
pub const END_STONE_BRICK_STAIRS: BlockStateId = BlockStateId::new(1082);
/// `stone_stairs`.
pub const STONE_STAIRS: BlockStateId = BlockStateId::new(1083);
/// `smooth_sandstone_stairs`.
pub const SMOOTH_SANDSTONE_STAIRS: BlockStateId = BlockStateId::new(1084);
/// `smooth_quartz_stairs`.
pub const SMOOTH_QUARTZ_STAIRS: BlockStateId = BlockStateId::new(1085);
/// `granite_stairs`.
pub const GRANITE_STAIRS: BlockStateId = BlockStateId::new(1086);
/// `andesite_stairs`.
pub const ANDESITE_STAIRS: BlockStateId = BlockStateId::new(1087);
/// `red_nether_brick_stairs`.
pub const RED_NETHER_BRICK_STAIRS: BlockStateId = BlockStateId::new(1088);
/// `polished_andesite_stairs`.
pub const POLISHED_ANDESITE_STAIRS: BlockStateId = BlockStateId::new(1089);
/// `diorite_stairs`.
pub const DIORITE_STAIRS: BlockStateId = BlockStateId::new(1090);
/// `crimson_stairs`.
pub const CRIMSON_STAIRS: BlockStateId = BlockStateId::new(1091);
/// `warped_stairs`.
pub const WARPED_STAIRS: BlockStateId = BlockStateId::new(1092);
/// `blackstone_stairs`.
pub const BLACKSTONE_STAIRS: BlockStateId = BlockStateId::new(1093);
/// `polished_blackstone_brick_stairs`.
pub const POLISHED_BLACKSTONE_BRICK_STAIRS: BlockStateId = BlockStateId::new(1094);
/// `polished_blackstone_stairs`.
pub const POLISHED_BLACKSTONE_STAIRS: BlockStateId = BlockStateId::new(1095);
/// `tuff_stairs`.
pub const TUFF_STAIRS: BlockStateId = BlockStateId::new(1096);
/// `polished_tuff_stairs`.
pub const POLISHED_TUFF_STAIRS: BlockStateId = BlockStateId::new(1097);
/// `tuff_brick_stairs`.
pub const TUFF_BRICK_STAIRS: BlockStateId = BlockStateId::new(1098);
/// `oxidized_cut_copper_stairs`.
pub const OXIDIZED_CUT_COPPER_STAIRS: BlockStateId = BlockStateId::new(1099);
/// `weathered_cut_copper_stairs`.
pub const WEATHERED_CUT_COPPER_STAIRS: BlockStateId = BlockStateId::new(1100);
/// `exposed_cut_copper_stairs`.
pub const EXPOSED_CUT_COPPER_STAIRS: BlockStateId = BlockStateId::new(1101);
/// `cut_copper_stairs`.
pub const CUT_COPPER_STAIRS: BlockStateId = BlockStateId::new(1102);
/// `waxed_oxidized_cut_copper_stairs`.
pub const WAXED_OXIDIZED_CUT_COPPER_STAIRS: BlockStateId = BlockStateId::new(1103);
/// `waxed_weathered_cut_copper_stairs`.
pub const WAXED_WEATHERED_CUT_COPPER_STAIRS: BlockStateId = BlockStateId::new(1104);
/// `waxed_exposed_cut_copper_stairs`.
pub const WAXED_EXPOSED_CUT_COPPER_STAIRS: BlockStateId = BlockStateId::new(1105);
/// `waxed_cut_copper_stairs`.
pub const WAXED_CUT_COPPER_STAIRS: BlockStateId = BlockStateId::new(1106);
/// `cobbled_deepslate_stairs`.
pub const COBBLED_DEEPSLATE_STAIRS: BlockStateId = BlockStateId::new(1107);
/// `polished_deepslate_stairs`.
pub const POLISHED_DEEPSLATE_STAIRS: BlockStateId = BlockStateId::new(1108);
/// `deepslate_tile_stairs`.
pub const DEEPSLATE_TILE_STAIRS: BlockStateId = BlockStateId::new(1109);
/// `deepslate_brick_stairs`.
pub const DEEPSLATE_BRICK_STAIRS: BlockStateId = BlockStateId::new(1110);

/// `resin_brick_wall`.
pub const RESIN_BRICK_WALL: BlockStateId = BlockStateId::new(1111);
/// `cobblestone_wall`.
pub const COBBLESTONE_WALL: BlockStateId = BlockStateId::new(1112);
/// `mossy_cobblestone_wall`.
pub const MOSSY_COBBLESTONE_WALL: BlockStateId = BlockStateId::new(1113);
/// `brick_wall`.
pub const BRICK_WALL: BlockStateId = BlockStateId::new(1114);
/// `prismarine_wall`.
pub const PRISMARINE_WALL: BlockStateId = BlockStateId::new(1115);
/// `red_sandstone_wall`.
pub const RED_SANDSTONE_WALL: BlockStateId = BlockStateId::new(1116);
/// `mossy_stone_brick_wall`.
pub const MOSSY_STONE_BRICK_WALL: BlockStateId = BlockStateId::new(1117);
/// `granite_wall`.
pub const GRANITE_WALL: BlockStateId = BlockStateId::new(1118);
/// `stone_brick_wall`.
pub const STONE_BRICK_WALL: BlockStateId = BlockStateId::new(1119);
/// `mud_brick_wall`.
pub const MUD_BRICK_WALL: BlockStateId = BlockStateId::new(1120);
/// `nether_brick_wall`.
pub const NETHER_BRICK_WALL: BlockStateId = BlockStateId::new(1121);
/// `andesite_wall`.
pub const ANDESITE_WALL: BlockStateId = BlockStateId::new(1122);
/// `red_nether_brick_wall`.
pub const RED_NETHER_BRICK_WALL: BlockStateId = BlockStateId::new(1123);
/// `sandstone_wall`.
pub const SANDSTONE_WALL: BlockStateId = BlockStateId::new(1124);
/// `end_stone_brick_wall`.
pub const END_STONE_BRICK_WALL: BlockStateId = BlockStateId::new(1125);
/// `diorite_wall`.
pub const DIORITE_WALL: BlockStateId = BlockStateId::new(1126);
/// `blackstone_wall`.
pub const BLACKSTONE_WALL: BlockStateId = BlockStateId::new(1127);
/// `polished_blackstone_brick_wall`.
pub const POLISHED_BLACKSTONE_BRICK_WALL: BlockStateId = BlockStateId::new(1128);
/// `polished_blackstone_wall`.
pub const POLISHED_BLACKSTONE_WALL: BlockStateId = BlockStateId::new(1129);
/// `tuff_wall`.
pub const TUFF_WALL: BlockStateId = BlockStateId::new(1130);
/// `polished_tuff_wall`.
pub const POLISHED_TUFF_WALL: BlockStateId = BlockStateId::new(1131);
/// `tuff_brick_wall`.
pub const TUFF_BRICK_WALL: BlockStateId = BlockStateId::new(1132);
/// `cobbled_deepslate_wall`.
pub const COBBLED_DEEPSLATE_WALL: BlockStateId = BlockStateId::new(1133);
/// `polished_deepslate_wall`.
pub const POLISHED_DEEPSLATE_WALL: BlockStateId = BlockStateId::new(1134);
/// `deepslate_tile_wall`.
pub const DEEPSLATE_TILE_WALL: BlockStateId = BlockStateId::new(1135);
/// `deepslate_brick_wall`.
pub const DEEPSLATE_BRICK_WALL: BlockStateId = BlockStateId::new(1136);

/// `oak_fence`.
pub const OAK_FENCE: BlockStateId = BlockStateId::new(1137);
/// `nether_brick_fence`.
pub const NETHER_BRICK_FENCE: BlockStateId = BlockStateId::new(1138);
/// `spruce_fence`.
pub const SPRUCE_FENCE: BlockStateId = BlockStateId::new(1139);
/// `birch_fence`.
pub const BIRCH_FENCE: BlockStateId = BlockStateId::new(1140);
/// `jungle_fence`.
pub const JUNGLE_FENCE: BlockStateId = BlockStateId::new(1141);
/// `acacia_fence`.
pub const ACACIA_FENCE: BlockStateId = BlockStateId::new(1142);
/// `cherry_fence`.
pub const CHERRY_FENCE: BlockStateId = BlockStateId::new(1143);
/// `dark_oak_fence`.
pub const DARK_OAK_FENCE: BlockStateId = BlockStateId::new(1144);
/// `pale_oak_fence`.
pub const PALE_OAK_FENCE: BlockStateId = BlockStateId::new(1145);
/// `mangrove_fence`.
pub const MANGROVE_FENCE: BlockStateId = BlockStateId::new(1146);
/// `bamboo_fence`.
pub const BAMBOO_FENCE: BlockStateId = BlockStateId::new(1147);
/// `crimson_fence`.
pub const CRIMSON_FENCE: BlockStateId = BlockStateId::new(1148);
/// `warped_fence`.
pub const WARPED_FENCE: BlockStateId = BlockStateId::new(1149);

/// `oak_door`.
pub const OAK_DOOR: BlockStateId = BlockStateId::new(1150);
/// `iron_door`.
pub const IRON_DOOR: BlockStateId = BlockStateId::new(1151);
/// `spruce_door`.
pub const SPRUCE_DOOR: BlockStateId = BlockStateId::new(1152);
/// `birch_door`.
pub const BIRCH_DOOR: BlockStateId = BlockStateId::new(1153);
/// `jungle_door`.
pub const JUNGLE_DOOR: BlockStateId = BlockStateId::new(1154);
/// `acacia_door`.
pub const ACACIA_DOOR: BlockStateId = BlockStateId::new(1155);
/// `cherry_door`.
pub const CHERRY_DOOR: BlockStateId = BlockStateId::new(1156);
/// `dark_oak_door`.
pub const DARK_OAK_DOOR: BlockStateId = BlockStateId::new(1157);
/// `pale_oak_door`.
pub const PALE_OAK_DOOR: BlockStateId = BlockStateId::new(1158);
/// `mangrove_door`.
pub const MANGROVE_DOOR: BlockStateId = BlockStateId::new(1159);
/// `bamboo_door`.
pub const BAMBOO_DOOR: BlockStateId = BlockStateId::new(1160);
/// `crimson_door`.
pub const CRIMSON_DOOR: BlockStateId = BlockStateId::new(1161);
/// `warped_door`.
pub const WARPED_DOOR: BlockStateId = BlockStateId::new(1162);
/// `copper_door`.
pub const COPPER_DOOR: BlockStateId = BlockStateId::new(1163);
/// `exposed_copper_door`.
pub const EXPOSED_COPPER_DOOR: BlockStateId = BlockStateId::new(1164);
/// `oxidized_copper_door`.
pub const OXIDIZED_COPPER_DOOR: BlockStateId = BlockStateId::new(1165);
/// `weathered_copper_door`.
pub const WEATHERED_COPPER_DOOR: BlockStateId = BlockStateId::new(1166);
/// `waxed_copper_door`.
pub const WAXED_COPPER_DOOR: BlockStateId = BlockStateId::new(1167);
/// `waxed_exposed_copper_door`.
pub const WAXED_EXPOSED_COPPER_DOOR: BlockStateId = BlockStateId::new(1168);
/// `waxed_oxidized_copper_door`.
pub const WAXED_OXIDIZED_COPPER_DOOR: BlockStateId = BlockStateId::new(1169);
/// `waxed_weathered_copper_door`.
pub const WAXED_WEATHERED_COPPER_DOOR: BlockStateId = BlockStateId::new(1170);

/// `oak_trapdoor`.
pub const OAK_TRAPDOOR: BlockStateId = BlockStateId::new(1171);
/// `spruce_trapdoor`.
pub const SPRUCE_TRAPDOOR: BlockStateId = BlockStateId::new(1172);
/// `birch_trapdoor`.
pub const BIRCH_TRAPDOOR: BlockStateId = BlockStateId::new(1173);
/// `jungle_trapdoor`.
pub const JUNGLE_TRAPDOOR: BlockStateId = BlockStateId::new(1174);
/// `acacia_trapdoor`.
pub const ACACIA_TRAPDOOR: BlockStateId = BlockStateId::new(1175);
/// `cherry_trapdoor`.
pub const CHERRY_TRAPDOOR: BlockStateId = BlockStateId::new(1176);
/// `dark_oak_trapdoor`.
pub const DARK_OAK_TRAPDOOR: BlockStateId = BlockStateId::new(1177);
/// `pale_oak_trapdoor`.
pub const PALE_OAK_TRAPDOOR: BlockStateId = BlockStateId::new(1178);
/// `mangrove_trapdoor`.
pub const MANGROVE_TRAPDOOR: BlockStateId = BlockStateId::new(1179);
/// `bamboo_trapdoor`.
pub const BAMBOO_TRAPDOOR: BlockStateId = BlockStateId::new(1180);
/// `iron_trapdoor`.
pub const IRON_TRAPDOOR: BlockStateId = BlockStateId::new(1181);
/// `crimson_trapdoor`.
pub const CRIMSON_TRAPDOOR: BlockStateId = BlockStateId::new(1182);
/// `warped_trapdoor`.
pub const WARPED_TRAPDOOR: BlockStateId = BlockStateId::new(1183);
/// `copper_trapdoor`.
pub const COPPER_TRAPDOOR: BlockStateId = BlockStateId::new(1184);
/// `exposed_copper_trapdoor`.
pub const EXPOSED_COPPER_TRAPDOOR: BlockStateId = BlockStateId::new(1185);
/// `oxidized_copper_trapdoor`.
pub const OXIDIZED_COPPER_TRAPDOOR: BlockStateId = BlockStateId::new(1186);
/// `weathered_copper_trapdoor`.
pub const WEATHERED_COPPER_TRAPDOOR: BlockStateId = BlockStateId::new(1187);
/// `waxed_copper_trapdoor`.
pub const WAXED_COPPER_TRAPDOOR: BlockStateId = BlockStateId::new(1188);
/// `waxed_exposed_copper_trapdoor`.
pub const WAXED_EXPOSED_COPPER_TRAPDOOR: BlockStateId = BlockStateId::new(1189);
/// `waxed_oxidized_copper_trapdoor`.
pub const WAXED_OXIDIZED_COPPER_TRAPDOOR: BlockStateId = BlockStateId::new(1190);
/// `waxed_weathered_copper_trapdoor`.
pub const WAXED_WEATHERED_COPPER_TRAPDOOR: BlockStateId = BlockStateId::new(1191);

/// `stone_button`.
pub const STONE_BUTTON: BlockStateId = BlockStateId::new(1192);
/// `oak_button`.
pub const OAK_BUTTON: BlockStateId = BlockStateId::new(1193);
/// `spruce_button`.
pub const SPRUCE_BUTTON: BlockStateId = BlockStateId::new(1194);
/// `birch_button`.
pub const BIRCH_BUTTON: BlockStateId = BlockStateId::new(1195);
/// `jungle_button`.
pub const JUNGLE_BUTTON: BlockStateId = BlockStateId::new(1196);
/// `acacia_button`.
pub const ACACIA_BUTTON: BlockStateId = BlockStateId::new(1197);
/// `cherry_button`.
pub const CHERRY_BUTTON: BlockStateId = BlockStateId::new(1198);
/// `dark_oak_button`.
pub const DARK_OAK_BUTTON: BlockStateId = BlockStateId::new(1199);
/// `pale_oak_button`.
pub const PALE_OAK_BUTTON: BlockStateId = BlockStateId::new(1200);
/// `mangrove_button`.
pub const MANGROVE_BUTTON: BlockStateId = BlockStateId::new(1201);
/// `bamboo_button`.
pub const BAMBOO_BUTTON: BlockStateId = BlockStateId::new(1202);
/// `crimson_button`.
pub const CRIMSON_BUTTON: BlockStateId = BlockStateId::new(1203);
/// `warped_button`.
pub const WARPED_BUTTON: BlockStateId = BlockStateId::new(1204);
/// `polished_blackstone_button`.
pub const POLISHED_BLACKSTONE_BUTTON: BlockStateId = BlockStateId::new(1205);

/// `stone_pressure_plate`.
pub const STONE_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1206);
/// `oak_pressure_plate`.
pub const OAK_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1207);
/// `spruce_pressure_plate`.
pub const SPRUCE_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1208);
/// `birch_pressure_plate`.
pub const BIRCH_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1209);
/// `jungle_pressure_plate`.
pub const JUNGLE_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1210);
/// `acacia_pressure_plate`.
pub const ACACIA_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1211);
/// `cherry_pressure_plate`.
pub const CHERRY_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1212);
/// `dark_oak_pressure_plate`.
pub const DARK_OAK_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1213);
/// `pale_oak_pressure_plate`.
pub const PALE_OAK_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1214);
/// `mangrove_pressure_plate`.
pub const MANGROVE_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1215);
/// `bamboo_pressure_plate`.
pub const BAMBOO_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1216);
/// `light_weighted_pressure_plate`.
pub const LIGHT_WEIGHTED_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1217);
/// `heavy_weighted_pressure_plate`.
pub const HEAVY_WEIGHTED_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1218);
/// `crimson_pressure_plate`.
pub const CRIMSON_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1219);
/// `warped_pressure_plate`.
pub const WARPED_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1220);
/// `polished_blackstone_pressure_plate`.
pub const POLISHED_BLACKSTONE_PRESSURE_PLATE: BlockStateId = BlockStateId::new(1221);

/// `oak_hanging_sign`.
pub const OAK_HANGING_SIGN: BlockStateId = BlockStateId::new(1222);
/// `spruce_hanging_sign`.
pub const SPRUCE_HANGING_SIGN: BlockStateId = BlockStateId::new(1223);
/// `birch_hanging_sign`.
pub const BIRCH_HANGING_SIGN: BlockStateId = BlockStateId::new(1224);
/// `acacia_hanging_sign`.
pub const ACACIA_HANGING_SIGN: BlockStateId = BlockStateId::new(1225);
/// `cherry_hanging_sign`.
pub const CHERRY_HANGING_SIGN: BlockStateId = BlockStateId::new(1226);
/// `jungle_hanging_sign`.
pub const JUNGLE_HANGING_SIGN: BlockStateId = BlockStateId::new(1227);
/// `dark_oak_hanging_sign`.
pub const DARK_OAK_HANGING_SIGN: BlockStateId = BlockStateId::new(1228);
/// `pale_oak_hanging_sign`.
pub const PALE_OAK_HANGING_SIGN: BlockStateId = BlockStateId::new(1229);
/// `crimson_hanging_sign`.
pub const CRIMSON_HANGING_SIGN: BlockStateId = BlockStateId::new(1230);
/// `warped_hanging_sign`.
pub const WARPED_HANGING_SIGN: BlockStateId = BlockStateId::new(1231);
/// `mangrove_hanging_sign`.
pub const MANGROVE_HANGING_SIGN: BlockStateId = BlockStateId::new(1232);
/// `bamboo_hanging_sign`.
pub const BAMBOO_HANGING_SIGN: BlockStateId = BlockStateId::new(1233);
/// `oak_wall_hanging_sign`.
pub const OAK_WALL_HANGING_SIGN: BlockStateId = BlockStateId::new(1234);
/// `spruce_wall_hanging_sign`.
pub const SPRUCE_WALL_HANGING_SIGN: BlockStateId = BlockStateId::new(1235);
/// `birch_wall_hanging_sign`.
pub const BIRCH_WALL_HANGING_SIGN: BlockStateId = BlockStateId::new(1236);
/// `acacia_wall_hanging_sign`.
pub const ACACIA_WALL_HANGING_SIGN: BlockStateId = BlockStateId::new(1237);
/// `cherry_wall_hanging_sign`.
pub const CHERRY_WALL_HANGING_SIGN: BlockStateId = BlockStateId::new(1238);
/// `jungle_wall_hanging_sign`.
pub const JUNGLE_WALL_HANGING_SIGN: BlockStateId = BlockStateId::new(1239);
/// `dark_oak_wall_hanging_sign`.
pub const DARK_OAK_WALL_HANGING_SIGN: BlockStateId = BlockStateId::new(1240);
/// `pale_oak_wall_hanging_sign`.
pub const PALE_OAK_WALL_HANGING_SIGN: BlockStateId = BlockStateId::new(1241);
/// `mangrove_wall_hanging_sign`.
pub const MANGROVE_WALL_HANGING_SIGN: BlockStateId = BlockStateId::new(1242);
/// `crimson_wall_hanging_sign`.
pub const CRIMSON_WALL_HANGING_SIGN: BlockStateId = BlockStateId::new(1243);
/// `warped_wall_hanging_sign`.
pub const WARPED_WALL_HANGING_SIGN: BlockStateId = BlockStateId::new(1244);
/// `bamboo_wall_hanging_sign`.
pub const BAMBOO_WALL_HANGING_SIGN: BlockStateId = BlockStateId::new(1245);

/// `oak_sign`.
pub const OAK_SIGN: BlockStateId = BlockStateId::new(1246);
/// `spruce_sign`.
pub const SPRUCE_SIGN: BlockStateId = BlockStateId::new(1247);
/// `birch_sign`.
pub const BIRCH_SIGN: BlockStateId = BlockStateId::new(1248);
/// `acacia_sign`.
pub const ACACIA_SIGN: BlockStateId = BlockStateId::new(1249);
/// `cherry_sign`.
pub const CHERRY_SIGN: BlockStateId = BlockStateId::new(1250);
/// `jungle_sign`.
pub const JUNGLE_SIGN: BlockStateId = BlockStateId::new(1251);
/// `dark_oak_sign`.
pub const DARK_OAK_SIGN: BlockStateId = BlockStateId::new(1252);
/// `pale_oak_sign`.
pub const PALE_OAK_SIGN: BlockStateId = BlockStateId::new(1253);
/// `mangrove_sign`.
pub const MANGROVE_SIGN: BlockStateId = BlockStateId::new(1254);
/// `bamboo_sign`.
pub const BAMBOO_SIGN: BlockStateId = BlockStateId::new(1255);
/// `oak_wall_sign`.
pub const OAK_WALL_SIGN: BlockStateId = BlockStateId::new(1256);
/// `spruce_wall_sign`.
pub const SPRUCE_WALL_SIGN: BlockStateId = BlockStateId::new(1257);
/// `birch_wall_sign`.
pub const BIRCH_WALL_SIGN: BlockStateId = BlockStateId::new(1258);
/// `acacia_wall_sign`.
pub const ACACIA_WALL_SIGN: BlockStateId = BlockStateId::new(1259);
/// `cherry_wall_sign`.
pub const CHERRY_WALL_SIGN: BlockStateId = BlockStateId::new(1260);
/// `jungle_wall_sign`.
pub const JUNGLE_WALL_SIGN: BlockStateId = BlockStateId::new(1261);
/// `dark_oak_wall_sign`.
pub const DARK_OAK_WALL_SIGN: BlockStateId = BlockStateId::new(1262);
/// `pale_oak_wall_sign`.
pub const PALE_OAK_WALL_SIGN: BlockStateId = BlockStateId::new(1263);
/// `mangrove_wall_sign`.
pub const MANGROVE_WALL_SIGN: BlockStateId = BlockStateId::new(1264);
/// `bamboo_wall_sign`.
pub const BAMBOO_WALL_SIGN: BlockStateId = BlockStateId::new(1265);
/// `crimson_sign`.
pub const CRIMSON_SIGN: BlockStateId = BlockStateId::new(1266);
/// `warped_sign`.
pub const WARPED_SIGN: BlockStateId = BlockStateId::new(1267);
/// `crimson_wall_sign`.
pub const CRIMSON_WALL_SIGN: BlockStateId = BlockStateId::new(1268);
/// `warped_wall_sign`.
pub const WARPED_WALL_SIGN: BlockStateId = BlockStateId::new(1269);

/// `white_candle`.
pub const WHITE_CANDLE: BlockStateId = BlockStateId::new(1270);
/// `orange_candle`.
pub const ORANGE_CANDLE: BlockStateId = BlockStateId::new(1271);
/// `magenta_candle`.
pub const MAGENTA_CANDLE: BlockStateId = BlockStateId::new(1272);
/// `light_blue_candle`.
pub const LIGHT_BLUE_CANDLE: BlockStateId = BlockStateId::new(1273);
/// `yellow_candle`.
pub const YELLOW_CANDLE: BlockStateId = BlockStateId::new(1274);
/// `lime_candle`.
pub const LIME_CANDLE: BlockStateId = BlockStateId::new(1275);
/// `pink_candle`.
pub const PINK_CANDLE: BlockStateId = BlockStateId::new(1276);
/// `gray_candle`.
pub const GRAY_CANDLE: BlockStateId = BlockStateId::new(1277);
/// `light_gray_candle`.
pub const LIGHT_GRAY_CANDLE: BlockStateId = BlockStateId::new(1278);
/// `cyan_candle`.
pub const CYAN_CANDLE: BlockStateId = BlockStateId::new(1279);
/// `purple_candle`.
pub const PURPLE_CANDLE: BlockStateId = BlockStateId::new(1280);
/// `blue_candle`.
pub const BLUE_CANDLE: BlockStateId = BlockStateId::new(1281);
/// `brown_candle`.
pub const BROWN_CANDLE: BlockStateId = BlockStateId::new(1282);
/// `green_candle`.
pub const GREEN_CANDLE: BlockStateId = BlockStateId::new(1283);
/// `red_candle`.
pub const RED_CANDLE: BlockStateId = BlockStateId::new(1284);
/// `black_candle`.
pub const BLACK_CANDLE: BlockStateId = BlockStateId::new(1285);

/// `white_banner`.
pub const WHITE_BANNER: BlockStateId = BlockStateId::new(1286);
/// `orange_banner`.
pub const ORANGE_BANNER: BlockStateId = BlockStateId::new(1287);
/// `magenta_banner`.
pub const MAGENTA_BANNER: BlockStateId = BlockStateId::new(1288);
/// `light_blue_banner`.
pub const LIGHT_BLUE_BANNER: BlockStateId = BlockStateId::new(1289);
/// `yellow_banner`.
pub const YELLOW_BANNER: BlockStateId = BlockStateId::new(1290);
/// `lime_banner`.
pub const LIME_BANNER: BlockStateId = BlockStateId::new(1291);
/// `pink_banner`.
pub const PINK_BANNER: BlockStateId = BlockStateId::new(1292);
/// `gray_banner`.
pub const GRAY_BANNER: BlockStateId = BlockStateId::new(1293);
/// `light_gray_banner`.
pub const LIGHT_GRAY_BANNER: BlockStateId = BlockStateId::new(1294);
/// `cyan_banner`.
pub const CYAN_BANNER: BlockStateId = BlockStateId::new(1295);
/// `purple_banner`.
pub const PURPLE_BANNER: BlockStateId = BlockStateId::new(1296);
/// `blue_banner`.
pub const BLUE_BANNER: BlockStateId = BlockStateId::new(1297);
/// `brown_banner`.
pub const BROWN_BANNER: BlockStateId = BlockStateId::new(1298);
/// `green_banner`.
pub const GREEN_BANNER: BlockStateId = BlockStateId::new(1299);
/// `red_banner`.
pub const RED_BANNER: BlockStateId = BlockStateId::new(1300);
/// `black_banner`.
pub const BLACK_BANNER: BlockStateId = BlockStateId::new(1301);
/// `white_wall_banner`.
pub const WHITE_WALL_BANNER: BlockStateId = BlockStateId::new(1302);
/// `orange_wall_banner`.
pub const ORANGE_WALL_BANNER: BlockStateId = BlockStateId::new(1303);
/// `magenta_wall_banner`.
pub const MAGENTA_WALL_BANNER: BlockStateId = BlockStateId::new(1304);
/// `light_blue_wall_banner`.
pub const LIGHT_BLUE_WALL_BANNER: BlockStateId = BlockStateId::new(1305);
/// `yellow_wall_banner`.
pub const YELLOW_WALL_BANNER: BlockStateId = BlockStateId::new(1306);
/// `lime_wall_banner`.
pub const LIME_WALL_BANNER: BlockStateId = BlockStateId::new(1307);
/// `pink_wall_banner`.
pub const PINK_WALL_BANNER: BlockStateId = BlockStateId::new(1308);
/// `gray_wall_banner`.
pub const GRAY_WALL_BANNER: BlockStateId = BlockStateId::new(1309);
/// `light_gray_wall_banner`.
pub const LIGHT_GRAY_WALL_BANNER: BlockStateId = BlockStateId::new(1310);
/// `cyan_wall_banner`.
pub const CYAN_WALL_BANNER: BlockStateId = BlockStateId::new(1311);
/// `purple_wall_banner`.
pub const PURPLE_WALL_BANNER: BlockStateId = BlockStateId::new(1312);
/// `blue_wall_banner`.
pub const BLUE_WALL_BANNER: BlockStateId = BlockStateId::new(1313);
/// `brown_wall_banner`.
pub const BROWN_WALL_BANNER: BlockStateId = BlockStateId::new(1314);
/// `green_wall_banner`.
pub const GREEN_WALL_BANNER: BlockStateId = BlockStateId::new(1315);
/// `red_wall_banner`.
pub const RED_WALL_BANNER: BlockStateId = BlockStateId::new(1316);
/// `black_wall_banner`.
pub const BLACK_WALL_BANNER: BlockStateId = BlockStateId::new(1317);

/// `white_shulker_box`.
pub const WHITE_SHULKER_BOX: BlockStateId = BlockStateId::new(1318);
/// `orange_shulker_box`.
pub const ORANGE_SHULKER_BOX: BlockStateId = BlockStateId::new(1319);
/// `magenta_shulker_box`.
pub const MAGENTA_SHULKER_BOX: BlockStateId = BlockStateId::new(1320);
/// `light_blue_shulker_box`.
pub const LIGHT_BLUE_SHULKER_BOX: BlockStateId = BlockStateId::new(1321);
/// `yellow_shulker_box`.
pub const YELLOW_SHULKER_BOX: BlockStateId = BlockStateId::new(1322);
/// `lime_shulker_box`.
pub const LIME_SHULKER_BOX: BlockStateId = BlockStateId::new(1323);
/// `pink_shulker_box`.
pub const PINK_SHULKER_BOX: BlockStateId = BlockStateId::new(1324);
/// `gray_shulker_box`.
pub const GRAY_SHULKER_BOX: BlockStateId = BlockStateId::new(1325);
/// `light_gray_shulker_box`.
pub const LIGHT_GRAY_SHULKER_BOX: BlockStateId = BlockStateId::new(1326);
/// `cyan_shulker_box`.
pub const CYAN_SHULKER_BOX: BlockStateId = BlockStateId::new(1327);
/// `purple_shulker_box`.
pub const PURPLE_SHULKER_BOX: BlockStateId = BlockStateId::new(1328);
/// `blue_shulker_box`.
pub const BLUE_SHULKER_BOX: BlockStateId = BlockStateId::new(1329);
/// `brown_shulker_box`.
pub const BROWN_SHULKER_BOX: BlockStateId = BlockStateId::new(1330);
/// `green_shulker_box`.
pub const GREEN_SHULKER_BOX: BlockStateId = BlockStateId::new(1331);
/// `red_shulker_box`.
pub const RED_SHULKER_BOX: BlockStateId = BlockStateId::new(1332);
/// `black_shulker_box`.
pub const BLACK_SHULKER_BOX: BlockStateId = BlockStateId::new(1333);

/// `white_bed`.
pub const WHITE_BED: BlockStateId = BlockStateId::new(1334);
/// `orange_bed`.
pub const ORANGE_BED: BlockStateId = BlockStateId::new(1335);
/// `magenta_bed`.
pub const MAGENTA_BED: BlockStateId = BlockStateId::new(1336);
/// `light_blue_bed`.
pub const LIGHT_BLUE_BED: BlockStateId = BlockStateId::new(1337);
/// `yellow_bed`.
pub const YELLOW_BED: BlockStateId = BlockStateId::new(1338);
/// `lime_bed`.
pub const LIME_BED: BlockStateId = BlockStateId::new(1339);
/// `pink_bed`.
pub const PINK_BED: BlockStateId = BlockStateId::new(1340);
/// `gray_bed`.
pub const GRAY_BED: BlockStateId = BlockStateId::new(1341);
/// `light_gray_bed`.
pub const LIGHT_GRAY_BED: BlockStateId = BlockStateId::new(1342);
/// `cyan_bed`.
pub const CYAN_BED: BlockStateId = BlockStateId::new(1343);
/// `purple_bed`.
pub const PURPLE_BED: BlockStateId = BlockStateId::new(1344);
/// `blue_bed`.
pub const BLUE_BED: BlockStateId = BlockStateId::new(1345);
/// `brown_bed`.
pub const BROWN_BED: BlockStateId = BlockStateId::new(1346);
/// `green_bed`.
pub const GREEN_BED: BlockStateId = BlockStateId::new(1347);
/// `red_bed`.
pub const RED_BED: BlockStateId = BlockStateId::new(1348);
/// `black_bed`.
pub const BLACK_BED: BlockStateId = BlockStateId::new(1349);

/// `acacia_shelf`.
pub const ACACIA_SHELF: BlockStateId = BlockStateId::new(1350);
/// `bamboo_shelf`.
pub const BAMBOO_SHELF: BlockStateId = BlockStateId::new(1351);
/// `birch_shelf`.
pub const BIRCH_SHELF: BlockStateId = BlockStateId::new(1352);
/// `cherry_shelf`.
pub const CHERRY_SHELF: BlockStateId = BlockStateId::new(1353);
/// `crimson_shelf`.
pub const CRIMSON_SHELF: BlockStateId = BlockStateId::new(1354);
/// `dark_oak_shelf`.
pub const DARK_OAK_SHELF: BlockStateId = BlockStateId::new(1355);
/// `jungle_shelf`.
pub const JUNGLE_SHELF: BlockStateId = BlockStateId::new(1356);
/// `mangrove_shelf`.
pub const MANGROVE_SHELF: BlockStateId = BlockStateId::new(1357);
/// `oak_shelf`.
pub const OAK_SHELF: BlockStateId = BlockStateId::new(1358);
/// `pale_oak_shelf`.
pub const PALE_OAK_SHELF: BlockStateId = BlockStateId::new(1359);
/// `spruce_shelf`.
pub const SPRUCE_SHELF: BlockStateId = BlockStateId::new(1360);
/// `warped_shelf`.
pub const WARPED_SHELF: BlockStateId = BlockStateId::new(1361);

/// `jack_o_lantern`.
pub const JACK_O_LANTERN: BlockStateId = BlockStateId::new(1362);
/// `soul_lantern`.
pub const SOUL_LANTERN: BlockStateId = BlockStateId::new(1363);
/// `copper_lantern`.
pub const COPPER_LANTERN: BlockStateId = BlockStateId::new(1364);
/// `exposed_copper_lantern`.
pub const EXPOSED_COPPER_LANTERN: BlockStateId = BlockStateId::new(1365);
/// `weathered_copper_lantern`.
pub const WEATHERED_COPPER_LANTERN: BlockStateId = BlockStateId::new(1366);
/// `oxidized_copper_lantern`.
pub const OXIDIZED_COPPER_LANTERN: BlockStateId = BlockStateId::new(1367);
/// `waxed_copper_lantern`.
pub const WAXED_COPPER_LANTERN: BlockStateId = BlockStateId::new(1368);
/// `waxed_exposed_copper_lantern`.
pub const WAXED_EXPOSED_COPPER_LANTERN: BlockStateId = BlockStateId::new(1369);
/// `waxed_weathered_copper_lantern`.
pub const WAXED_WEATHERED_COPPER_LANTERN: BlockStateId = BlockStateId::new(1370);
/// `waxed_oxidized_copper_lantern`.
pub const WAXED_OXIDIZED_COPPER_LANTERN: BlockStateId = BlockStateId::new(1371);

/// `suspicious_sand`.
pub const SUSPICIOUS_SAND: BlockStateId = BlockStateId::new(1372);
/// `suspicious_gravel`.
pub const SUSPICIOUS_GRAVEL: BlockStateId = BlockStateId::new(1373);
/// `dispenser`.
pub const DISPENSER: BlockStateId = BlockStateId::new(1374);
/// `powered_rail`.
pub const POWERED_RAIL: BlockStateId = BlockStateId::new(1375);
/// `detector_rail`.
pub const DETECTOR_RAIL: BlockStateId = BlockStateId::new(1376);
/// `tall_dry_grass`.
pub const TALL_DRY_GRASS: BlockStateId = BlockStateId::new(1377);
/// `seagrass`.
pub const SEAGRASS: BlockStateId = BlockStateId::new(1378);
/// `tall_seagrass`.
pub const TALL_SEAGRASS: BlockStateId = BlockStateId::new(1379);
/// `moving_piston`.
pub const MOVING_PISTON: BlockStateId = BlockStateId::new(1380);
/// `chiseled_bookshelf`.
pub const CHISELED_BOOKSHELF: BlockStateId = BlockStateId::new(1381);
/// `wall_torch`.
pub const WALL_TORCH: BlockStateId = BlockStateId::new(1382);
/// `fire`.
pub const FIRE: BlockStateId = BlockStateId::new(1383);
/// `soul_fire`.
pub const SOUL_FIRE: BlockStateId = BlockStateId::new(1384);
/// `spawner`.
pub const SPAWNER: BlockStateId = BlockStateId::new(1385);
/// `chest`.
pub const CHEST: BlockStateId = BlockStateId::new(1386);
/// `furnace`.
pub const FURNACE: BlockStateId = BlockStateId::new(1387);
/// `ladder`.
pub const LADDER: BlockStateId = BlockStateId::new(1388);
/// `rail`.
pub const RAIL: BlockStateId = BlockStateId::new(1389);
/// `redstone_wall_torch`.
pub const REDSTONE_WALL_TORCH: BlockStateId = BlockStateId::new(1390);
/// `snow`.
pub const SNOW: BlockStateId = BlockStateId::new(1391);
/// `cactus_flower`.
pub const CACTUS_FLOWER: BlockStateId = BlockStateId::new(1392);
/// `sugar_cane`.
pub const SUGAR_CANE: BlockStateId = BlockStateId::new(1393);
/// `jukebox`.
pub const JUKEBOX: BlockStateId = BlockStateId::new(1394);
/// `soul_torch`.
pub const SOUL_TORCH: BlockStateId = BlockStateId::new(1395);
/// `soul_wall_torch`.
pub const SOUL_WALL_TORCH: BlockStateId = BlockStateId::new(1396);
/// `copper_torch`.
pub const COPPER_TORCH: BlockStateId = BlockStateId::new(1397);
/// `copper_wall_torch`.
pub const COPPER_WALL_TORCH: BlockStateId = BlockStateId::new(1398);
/// `nether_portal`.
pub const NETHER_PORTAL: BlockStateId = BlockStateId::new(1399);
/// `cake`.
pub const CAKE: BlockStateId = BlockStateId::new(1400);
/// `repeater`.
pub const REPEATER: BlockStateId = BlockStateId::new(1401);
/// `iron_bars`.
pub const IRON_BARS: BlockStateId = BlockStateId::new(1402);
/// `copper_bars`.
pub const COPPER_BARS: BlockStateId = BlockStateId::new(1403);
/// `exposed_copper_bars`.
pub const EXPOSED_COPPER_BARS: BlockStateId = BlockStateId::new(1404);
/// `weathered_copper_bars`.
pub const WEATHERED_COPPER_BARS: BlockStateId = BlockStateId::new(1405);
/// `oxidized_copper_bars`.
pub const OXIDIZED_COPPER_BARS: BlockStateId = BlockStateId::new(1406);
/// `waxed_copper_bars`.
pub const WAXED_COPPER_BARS: BlockStateId = BlockStateId::new(1407);
/// `waxed_exposed_copper_bars`.
pub const WAXED_EXPOSED_COPPER_BARS: BlockStateId = BlockStateId::new(1408);
/// `waxed_weathered_copper_bars`.
pub const WAXED_WEATHERED_COPPER_BARS: BlockStateId = BlockStateId::new(1409);
/// `waxed_oxidized_copper_bars`.
pub const WAXED_OXIDIZED_COPPER_BARS: BlockStateId = BlockStateId::new(1410);
/// `iron_chain`.
pub const IRON_CHAIN: BlockStateId = BlockStateId::new(1411);
/// `copper_chain`.
pub const COPPER_CHAIN: BlockStateId = BlockStateId::new(1412);
/// `exposed_copper_chain`.
pub const EXPOSED_COPPER_CHAIN: BlockStateId = BlockStateId::new(1413);
/// `weathered_copper_chain`.
pub const WEATHERED_COPPER_CHAIN: BlockStateId = BlockStateId::new(1414);
/// `oxidized_copper_chain`.
pub const OXIDIZED_COPPER_CHAIN: BlockStateId = BlockStateId::new(1415);
/// `waxed_copper_chain`.
pub const WAXED_COPPER_CHAIN: BlockStateId = BlockStateId::new(1416);
/// `waxed_exposed_copper_chain`.
pub const WAXED_EXPOSED_COPPER_CHAIN: BlockStateId = BlockStateId::new(1417);
/// `waxed_weathered_copper_chain`.
pub const WAXED_WEATHERED_COPPER_CHAIN: BlockStateId = BlockStateId::new(1418);
/// `waxed_oxidized_copper_chain`.
pub const WAXED_OXIDIZED_COPPER_CHAIN: BlockStateId = BlockStateId::new(1419);
/// `glass_pane`.
pub const GLASS_PANE: BlockStateId = BlockStateId::new(1420);
/// `attached_pumpkin_stem`.
pub const ATTACHED_PUMPKIN_STEM: BlockStateId = BlockStateId::new(1421);
/// `attached_melon_stem`.
pub const ATTACHED_MELON_STEM: BlockStateId = BlockStateId::new(1422);
/// `pumpkin_stem`.
pub const PUMPKIN_STEM: BlockStateId = BlockStateId::new(1423);
/// `melon_stem`.
pub const MELON_STEM: BlockStateId = BlockStateId::new(1424);
/// `vine`.
pub const VINE: BlockStateId = BlockStateId::new(1425);
/// `glow_lichen`.
pub const GLOW_LICHEN: BlockStateId = BlockStateId::new(1426);
/// `resin_clump`.
pub const RESIN_CLUMP: BlockStateId = BlockStateId::new(1427);
/// `oak_fence_gate`.
pub const OAK_FENCE_GATE: BlockStateId = BlockStateId::new(1428);
/// `lily_pad`.
pub const LILY_PAD: BlockStateId = BlockStateId::new(1429);
/// `nether_wart`.
pub const NETHER_WART: BlockStateId = BlockStateId::new(1430);
/// `enchanting_table`.
pub const ENCHANTING_TABLE: BlockStateId = BlockStateId::new(1431);
/// `brewing_stand`.
pub const BREWING_STAND: BlockStateId = BlockStateId::new(1432);
/// `cauldron`.
pub const CAULDRON: BlockStateId = BlockStateId::new(1433);
/// `water_cauldron`.
pub const WATER_CAULDRON: BlockStateId = BlockStateId::new(1434);
/// `lava_cauldron`.
pub const LAVA_CAULDRON: BlockStateId = BlockStateId::new(1435);
/// `powder_snow_cauldron`.
pub const POWDER_SNOW_CAULDRON: BlockStateId = BlockStateId::new(1436);
/// `end_portal`.
pub const END_PORTAL: BlockStateId = BlockStateId::new(1437);
/// `end_portal_frame`.
pub const END_PORTAL_FRAME: BlockStateId = BlockStateId::new(1438);
/// `dragon_egg`.
pub const DRAGON_EGG: BlockStateId = BlockStateId::new(1439);
/// `cocoa`.
pub const COCOA: BlockStateId = BlockStateId::new(1440);
/// `ender_chest`.
pub const ENDER_CHEST: BlockStateId = BlockStateId::new(1441);
/// `tripwire_hook`.
pub const TRIPWIRE_HOOK: BlockStateId = BlockStateId::new(1442);
/// `tripwire`.
pub const TRIPWIRE: BlockStateId = BlockStateId::new(1443);
/// `command_block`.
pub const COMMAND_BLOCK: BlockStateId = BlockStateId::new(1444);
/// `beacon`.
pub const BEACON: BlockStateId = BlockStateId::new(1445);
/// `flower_pot`.
pub const FLOWER_POT: BlockStateId = BlockStateId::new(1446);
/// `potted_torchflower`.
pub const POTTED_TORCHFLOWER: BlockStateId = BlockStateId::new(1447);
/// `potted_oak_sapling`.
pub const POTTED_OAK_SAPLING: BlockStateId = BlockStateId::new(1448);
/// `potted_spruce_sapling`.
pub const POTTED_SPRUCE_SAPLING: BlockStateId = BlockStateId::new(1449);
/// `potted_birch_sapling`.
pub const POTTED_BIRCH_SAPLING: BlockStateId = BlockStateId::new(1450);
/// `potted_jungle_sapling`.
pub const POTTED_JUNGLE_SAPLING: BlockStateId = BlockStateId::new(1451);
/// `potted_acacia_sapling`.
pub const POTTED_ACACIA_SAPLING: BlockStateId = BlockStateId::new(1452);
/// `potted_cherry_sapling`.
pub const POTTED_CHERRY_SAPLING: BlockStateId = BlockStateId::new(1453);
/// `potted_dark_oak_sapling`.
pub const POTTED_DARK_OAK_SAPLING: BlockStateId = BlockStateId::new(1454);
/// `potted_pale_oak_sapling`.
pub const POTTED_PALE_OAK_SAPLING: BlockStateId = BlockStateId::new(1455);
/// `potted_mangrove_propagule`.
pub const POTTED_MANGROVE_PROPAGULE: BlockStateId = BlockStateId::new(1456);
/// `potted_fern`.
pub const POTTED_FERN: BlockStateId = BlockStateId::new(1457);
/// `potted_dandelion`.
pub const POTTED_DANDELION: BlockStateId = BlockStateId::new(1458);
/// `potted_golden_dandelion`.
pub const POTTED_GOLDEN_DANDELION: BlockStateId = BlockStateId::new(1459);
/// `potted_poppy`.
pub const POTTED_POPPY: BlockStateId = BlockStateId::new(1460);
/// `potted_blue_orchid`.
pub const POTTED_BLUE_ORCHID: BlockStateId = BlockStateId::new(1461);
/// `potted_allium`.
pub const POTTED_ALLIUM: BlockStateId = BlockStateId::new(1462);
/// `potted_azure_bluet`.
pub const POTTED_AZURE_BLUET: BlockStateId = BlockStateId::new(1463);
/// `potted_red_tulip`.
pub const POTTED_RED_TULIP: BlockStateId = BlockStateId::new(1464);
/// `potted_orange_tulip`.
pub const POTTED_ORANGE_TULIP: BlockStateId = BlockStateId::new(1465);
/// `potted_white_tulip`.
pub const POTTED_WHITE_TULIP: BlockStateId = BlockStateId::new(1466);
/// `potted_pink_tulip`.
pub const POTTED_PINK_TULIP: BlockStateId = BlockStateId::new(1467);
/// `potted_oxeye_daisy`.
pub const POTTED_OXEYE_DAISY: BlockStateId = BlockStateId::new(1468);
/// `potted_cornflower`.
pub const POTTED_CORNFLOWER: BlockStateId = BlockStateId::new(1469);
/// `potted_lily_of_the_valley`.
pub const POTTED_LILY_OF_THE_VALLEY: BlockStateId = BlockStateId::new(1470);
/// `potted_wither_rose`.
pub const POTTED_WITHER_ROSE: BlockStateId = BlockStateId::new(1471);
/// `potted_red_mushroom`.
pub const POTTED_RED_MUSHROOM: BlockStateId = BlockStateId::new(1472);
/// `potted_brown_mushroom`.
pub const POTTED_BROWN_MUSHROOM: BlockStateId = BlockStateId::new(1473);
/// `potted_dead_bush`.
pub const POTTED_DEAD_BUSH: BlockStateId = BlockStateId::new(1474);
/// `potted_cactus`.
pub const POTTED_CACTUS: BlockStateId = BlockStateId::new(1475);
/// `carrots`.
pub const CARROTS: BlockStateId = BlockStateId::new(1476);
/// `potatoes`.
pub const POTATOES: BlockStateId = BlockStateId::new(1477);
/// `skeleton_skull`.
pub const SKELETON_SKULL: BlockStateId = BlockStateId::new(1478);
/// `skeleton_wall_skull`.
pub const SKELETON_WALL_SKULL: BlockStateId = BlockStateId::new(1479);
/// `wither_skeleton_skull`.
pub const WITHER_SKELETON_SKULL: BlockStateId = BlockStateId::new(1480);
/// `wither_skeleton_wall_skull`.
pub const WITHER_SKELETON_WALL_SKULL: BlockStateId = BlockStateId::new(1481);
/// `zombie_head`.
pub const ZOMBIE_HEAD: BlockStateId = BlockStateId::new(1482);
/// `zombie_wall_head`.
pub const ZOMBIE_WALL_HEAD: BlockStateId = BlockStateId::new(1483);
/// `player_head`.
pub const PLAYER_HEAD: BlockStateId = BlockStateId::new(1484);
/// `player_wall_head`.
pub const PLAYER_WALL_HEAD: BlockStateId = BlockStateId::new(1485);
/// `creeper_head`.
pub const CREEPER_HEAD: BlockStateId = BlockStateId::new(1486);
/// `creeper_wall_head`.
pub const CREEPER_WALL_HEAD: BlockStateId = BlockStateId::new(1487);
/// `dragon_head`.
pub const DRAGON_HEAD: BlockStateId = BlockStateId::new(1488);
/// `dragon_wall_head`.
pub const DRAGON_WALL_HEAD: BlockStateId = BlockStateId::new(1489);
/// `piglin_head`.
pub const PIGLIN_HEAD: BlockStateId = BlockStateId::new(1490);
/// `piglin_wall_head`.
pub const PIGLIN_WALL_HEAD: BlockStateId = BlockStateId::new(1491);
/// `anvil`.
pub const ANVIL: BlockStateId = BlockStateId::new(1492);
/// `chipped_anvil`.
pub const CHIPPED_ANVIL: BlockStateId = BlockStateId::new(1493);
/// `damaged_anvil`.
pub const DAMAGED_ANVIL: BlockStateId = BlockStateId::new(1494);
/// `trapped_chest`.
pub const TRAPPED_CHEST: BlockStateId = BlockStateId::new(1495);
/// `comparator`.
pub const COMPARATOR: BlockStateId = BlockStateId::new(1496);
/// `daylight_detector`.
pub const DAYLIGHT_DETECTOR: BlockStateId = BlockStateId::new(1497);
/// `hopper`.
pub const HOPPER: BlockStateId = BlockStateId::new(1498);
/// `activator_rail`.
pub const ACTIVATOR_RAIL: BlockStateId = BlockStateId::new(1499);
/// `dropper`.
pub const DROPPER: BlockStateId = BlockStateId::new(1500);
/// `white_stained_glass_pane`.
pub const WHITE_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1501);
/// `orange_stained_glass_pane`.
pub const ORANGE_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1502);
/// `magenta_stained_glass_pane`.
pub const MAGENTA_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1503);
/// `light_blue_stained_glass_pane`.
pub const LIGHT_BLUE_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1504);
/// `yellow_stained_glass_pane`.
pub const YELLOW_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1505);
/// `lime_stained_glass_pane`.
pub const LIME_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1506);
/// `pink_stained_glass_pane`.
pub const PINK_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1507);
/// `gray_stained_glass_pane`.
pub const GRAY_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1508);
/// `light_gray_stained_glass_pane`.
pub const LIGHT_GRAY_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1509);
/// `cyan_stained_glass_pane`.
pub const CYAN_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1510);
/// `purple_stained_glass_pane`.
pub const PURPLE_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1511);
/// `blue_stained_glass_pane`.
pub const BLUE_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1512);
/// `brown_stained_glass_pane`.
pub const BROWN_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1513);
/// `green_stained_glass_pane`.
pub const GREEN_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1514);
/// `red_stained_glass_pane`.
pub const RED_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1515);
/// `black_stained_glass_pane`.
pub const BLACK_STAINED_GLASS_PANE: BlockStateId = BlockStateId::new(1516);
/// `barrier`.
pub const BARRIER: BlockStateId = BlockStateId::new(1517);
/// `light`.
pub const LIGHT: BlockStateId = BlockStateId::new(1518);
/// `sunflower`.
pub const SUNFLOWER: BlockStateId = BlockStateId::new(1519);
/// `lilac`.
pub const LILAC: BlockStateId = BlockStateId::new(1520);
/// `rose_bush`.
pub const ROSE_BUSH: BlockStateId = BlockStateId::new(1521);
/// `peony`.
pub const PEONY: BlockStateId = BlockStateId::new(1522);
/// `tall_grass`.
pub const TALL_GRASS: BlockStateId = BlockStateId::new(1523);
/// `large_fern`.
pub const LARGE_FERN: BlockStateId = BlockStateId::new(1524);
/// `spruce_fence_gate`.
pub const SPRUCE_FENCE_GATE: BlockStateId = BlockStateId::new(1525);
/// `birch_fence_gate`.
pub const BIRCH_FENCE_GATE: BlockStateId = BlockStateId::new(1526);
/// `jungle_fence_gate`.
pub const JUNGLE_FENCE_GATE: BlockStateId = BlockStateId::new(1527);
/// `acacia_fence_gate`.
pub const ACACIA_FENCE_GATE: BlockStateId = BlockStateId::new(1528);
/// `cherry_fence_gate`.
pub const CHERRY_FENCE_GATE: BlockStateId = BlockStateId::new(1529);
/// `dark_oak_fence_gate`.
pub const DARK_OAK_FENCE_GATE: BlockStateId = BlockStateId::new(1530);
/// `pale_oak_fence_gate`.
pub const PALE_OAK_FENCE_GATE: BlockStateId = BlockStateId::new(1531);
/// `mangrove_fence_gate`.
pub const MANGROVE_FENCE_GATE: BlockStateId = BlockStateId::new(1532);
/// `bamboo_fence_gate`.
pub const BAMBOO_FENCE_GATE: BlockStateId = BlockStateId::new(1533);
/// `end_rod`.
pub const END_ROD: BlockStateId = BlockStateId::new(1534);
/// `chorus_plant`.
pub const CHORUS_PLANT: BlockStateId = BlockStateId::new(1535);
/// `chorus_flower`.
pub const CHORUS_FLOWER: BlockStateId = BlockStateId::new(1536);
/// `torchflower_crop`.
pub const TORCHFLOWER_CROP: BlockStateId = BlockStateId::new(1537);
/// `pitcher_crop`.
pub const PITCHER_CROP: BlockStateId = BlockStateId::new(1538);
/// `pitcher_plant`.
pub const PITCHER_PLANT: BlockStateId = BlockStateId::new(1539);
/// `beetroots`.
pub const BEETROOTS: BlockStateId = BlockStateId::new(1540);
/// `dirt_path`.
pub const DIRT_PATH: BlockStateId = BlockStateId::new(1541);
/// `end_gateway`.
pub const END_GATEWAY: BlockStateId = BlockStateId::new(1542);
/// `repeating_command_block`.
pub const REPEATING_COMMAND_BLOCK: BlockStateId = BlockStateId::new(1543);
/// `chain_command_block`.
pub const CHAIN_COMMAND_BLOCK: BlockStateId = BlockStateId::new(1544);
/// `frosted_ice`.
pub const FROSTED_ICE: BlockStateId = BlockStateId::new(1545);
/// `structure_void`.
pub const STRUCTURE_VOID: BlockStateId = BlockStateId::new(1546);
/// `observer`.
pub const OBSERVER: BlockStateId = BlockStateId::new(1547);
/// `shulker_box`.
pub const SHULKER_BOX: BlockStateId = BlockStateId::new(1548);
/// `kelp`.
pub const KELP: BlockStateId = BlockStateId::new(1549);
/// `kelp_plant`.
pub const KELP_PLANT: BlockStateId = BlockStateId::new(1550);
/// `turtle_egg`.
pub const TURTLE_EGG: BlockStateId = BlockStateId::new(1551);
/// `sniffer_egg`.
pub const SNIFFER_EGG: BlockStateId = BlockStateId::new(1552);
/// `dried_ghast`.
pub const DRIED_GHAST: BlockStateId = BlockStateId::new(1553);
/// `dead_tube_coral`.
pub const DEAD_TUBE_CORAL: BlockStateId = BlockStateId::new(1554);
/// `dead_brain_coral`.
pub const DEAD_BRAIN_CORAL: BlockStateId = BlockStateId::new(1555);
/// `dead_bubble_coral`.
pub const DEAD_BUBBLE_CORAL: BlockStateId = BlockStateId::new(1556);
/// `dead_fire_coral`.
pub const DEAD_FIRE_CORAL: BlockStateId = BlockStateId::new(1557);
/// `dead_horn_coral`.
pub const DEAD_HORN_CORAL: BlockStateId = BlockStateId::new(1558);
/// `tube_coral`.
pub const TUBE_CORAL: BlockStateId = BlockStateId::new(1559);
/// `brain_coral`.
pub const BRAIN_CORAL: BlockStateId = BlockStateId::new(1560);
/// `bubble_coral`.
pub const BUBBLE_CORAL: BlockStateId = BlockStateId::new(1561);
/// `fire_coral`.
pub const FIRE_CORAL: BlockStateId = BlockStateId::new(1562);
/// `horn_coral`.
pub const HORN_CORAL: BlockStateId = BlockStateId::new(1563);
/// `dead_tube_coral_fan`.
pub const DEAD_TUBE_CORAL_FAN: BlockStateId = BlockStateId::new(1564);
/// `dead_brain_coral_fan`.
pub const DEAD_BRAIN_CORAL_FAN: BlockStateId = BlockStateId::new(1565);
/// `dead_bubble_coral_fan`.
pub const DEAD_BUBBLE_CORAL_FAN: BlockStateId = BlockStateId::new(1566);
/// `dead_fire_coral_fan`.
pub const DEAD_FIRE_CORAL_FAN: BlockStateId = BlockStateId::new(1567);
/// `dead_horn_coral_fan`.
pub const DEAD_HORN_CORAL_FAN: BlockStateId = BlockStateId::new(1568);
/// `tube_coral_fan`.
pub const TUBE_CORAL_FAN: BlockStateId = BlockStateId::new(1569);
/// `brain_coral_fan`.
pub const BRAIN_CORAL_FAN: BlockStateId = BlockStateId::new(1570);
/// `bubble_coral_fan`.
pub const BUBBLE_CORAL_FAN: BlockStateId = BlockStateId::new(1571);
/// `fire_coral_fan`.
pub const FIRE_CORAL_FAN: BlockStateId = BlockStateId::new(1572);
/// `horn_coral_fan`.
pub const HORN_CORAL_FAN: BlockStateId = BlockStateId::new(1573);
/// `dead_tube_coral_wall_fan`.
pub const DEAD_TUBE_CORAL_WALL_FAN: BlockStateId = BlockStateId::new(1574);
/// `dead_brain_coral_wall_fan`.
pub const DEAD_BRAIN_CORAL_WALL_FAN: BlockStateId = BlockStateId::new(1575);
/// `dead_bubble_coral_wall_fan`.
pub const DEAD_BUBBLE_CORAL_WALL_FAN: BlockStateId = BlockStateId::new(1576);
/// `dead_fire_coral_wall_fan`.
pub const DEAD_FIRE_CORAL_WALL_FAN: BlockStateId = BlockStateId::new(1577);
/// `dead_horn_coral_wall_fan`.
pub const DEAD_HORN_CORAL_WALL_FAN: BlockStateId = BlockStateId::new(1578);
/// `tube_coral_wall_fan`.
pub const TUBE_CORAL_WALL_FAN: BlockStateId = BlockStateId::new(1579);
/// `brain_coral_wall_fan`.
pub const BRAIN_CORAL_WALL_FAN: BlockStateId = BlockStateId::new(1580);
/// `bubble_coral_wall_fan`.
pub const BUBBLE_CORAL_WALL_FAN: BlockStateId = BlockStateId::new(1581);
/// `fire_coral_wall_fan`.
pub const FIRE_CORAL_WALL_FAN: BlockStateId = BlockStateId::new(1582);
/// `horn_coral_wall_fan`.
pub const HORN_CORAL_WALL_FAN: BlockStateId = BlockStateId::new(1583);
/// `sea_pickle`.
pub const SEA_PICKLE: BlockStateId = BlockStateId::new(1584);
/// `conduit`.
pub const CONDUIT: BlockStateId = BlockStateId::new(1585);
/// `bamboo_sapling`.
pub const BAMBOO_SAPLING: BlockStateId = BlockStateId::new(1586);
/// `bamboo`.
pub const BAMBOO: BlockStateId = BlockStateId::new(1587);
/// `potted_bamboo`.
pub const POTTED_BAMBOO: BlockStateId = BlockStateId::new(1588);
/// `void_air`.
pub const VOID_AIR: BlockStateId = BlockStateId::new(1589);
/// `cave_air`.
pub const CAVE_AIR: BlockStateId = BlockStateId::new(1590);
/// `bubble_column`.
pub const BUBBLE_COLUMN: BlockStateId = BlockStateId::new(1591);
/// `scaffolding`.
pub const SCAFFOLDING: BlockStateId = BlockStateId::new(1592);
/// `smoker`.
pub const SMOKER: BlockStateId = BlockStateId::new(1593);
/// `blast_furnace`.
pub const BLAST_FURNACE: BlockStateId = BlockStateId::new(1594);
/// `grindstone`.
pub const GRINDSTONE: BlockStateId = BlockStateId::new(1595);
/// `lectern`.
pub const LECTERN: BlockStateId = BlockStateId::new(1596);
/// `stonecutter`.
pub const STONECUTTER: BlockStateId = BlockStateId::new(1597);
/// `bell`.
pub const BELL: BlockStateId = BlockStateId::new(1598);
/// `campfire`.
pub const CAMPFIRE: BlockStateId = BlockStateId::new(1599);
/// `soul_campfire`.
pub const SOUL_CAMPFIRE: BlockStateId = BlockStateId::new(1600);
/// `sweet_berry_bush`.
pub const SWEET_BERRY_BUSH: BlockStateId = BlockStateId::new(1601);
/// `warped_stem`.
pub const WARPED_STEM: BlockStateId = BlockStateId::new(1602);
/// `stripped_warped_stem`.
pub const STRIPPED_WARPED_STEM: BlockStateId = BlockStateId::new(1603);
/// `warped_hyphae`.
pub const WARPED_HYPHAE: BlockStateId = BlockStateId::new(1604);
/// `stripped_warped_hyphae`.
pub const STRIPPED_WARPED_HYPHAE: BlockStateId = BlockStateId::new(1605);
/// `warped_fungus`.
pub const WARPED_FUNGUS: BlockStateId = BlockStateId::new(1606);
/// `warped_roots`.
pub const WARPED_ROOTS: BlockStateId = BlockStateId::new(1607);
/// `nether_sprouts`.
pub const NETHER_SPROUTS: BlockStateId = BlockStateId::new(1608);
/// `crimson_stem`.
pub const CRIMSON_STEM: BlockStateId = BlockStateId::new(1609);
/// `stripped_crimson_stem`.
pub const STRIPPED_CRIMSON_STEM: BlockStateId = BlockStateId::new(1610);
/// `crimson_hyphae`.
pub const CRIMSON_HYPHAE: BlockStateId = BlockStateId::new(1611);
/// `stripped_crimson_hyphae`.
pub const STRIPPED_CRIMSON_HYPHAE: BlockStateId = BlockStateId::new(1612);
/// `crimson_fungus`.
pub const CRIMSON_FUNGUS: BlockStateId = BlockStateId::new(1613);
/// `weeping_vines`.
pub const WEEPING_VINES: BlockStateId = BlockStateId::new(1614);
/// `weeping_vines_plant`.
pub const WEEPING_VINES_PLANT: BlockStateId = BlockStateId::new(1615);
/// `twisting_vines`.
pub const TWISTING_VINES: BlockStateId = BlockStateId::new(1616);
/// `twisting_vines_plant`.
pub const TWISTING_VINES_PLANT: BlockStateId = BlockStateId::new(1617);
/// `crimson_roots`.
pub const CRIMSON_ROOTS: BlockStateId = BlockStateId::new(1618);
/// `crimson_fence_gate`.
pub const CRIMSON_FENCE_GATE: BlockStateId = BlockStateId::new(1619);
/// `warped_fence_gate`.
pub const WARPED_FENCE_GATE: BlockStateId = BlockStateId::new(1620);
/// `structure_block`.
pub const STRUCTURE_BLOCK: BlockStateId = BlockStateId::new(1621);
/// `jigsaw`.
pub const JIGSAW: BlockStateId = BlockStateId::new(1622);
/// `test_block`.
pub const TEST_BLOCK: BlockStateId = BlockStateId::new(1623);
/// `test_instance_block`.
pub const TEST_INSTANCE_BLOCK: BlockStateId = BlockStateId::new(1624);
/// `composter`.
pub const COMPOSTER: BlockStateId = BlockStateId::new(1625);
/// `bee_nest`.
pub const BEE_NEST: BlockStateId = BlockStateId::new(1626);
/// `beehive`.
pub const BEEHIVE: BlockStateId = BlockStateId::new(1627);
/// `respawn_anchor`.
pub const RESPAWN_ANCHOR: BlockStateId = BlockStateId::new(1628);
/// `potted_crimson_fungus`.
pub const POTTED_CRIMSON_FUNGUS: BlockStateId = BlockStateId::new(1629);
/// `potted_warped_fungus`.
pub const POTTED_WARPED_FUNGUS: BlockStateId = BlockStateId::new(1630);
/// `potted_crimson_roots`.
pub const POTTED_CRIMSON_ROOTS: BlockStateId = BlockStateId::new(1631);
/// `potted_warped_roots`.
pub const POTTED_WARPED_ROOTS: BlockStateId = BlockStateId::new(1632);
/// `chiseled_polished_blackstone`.
pub const CHISELED_POLISHED_BLACKSTONE: BlockStateId = BlockStateId::new(1633);
/// `candle`.
pub const CANDLE: BlockStateId = BlockStateId::new(1634);
/// `candle_cake`.
pub const CANDLE_CAKE: BlockStateId = BlockStateId::new(1635);
/// `white_candle_cake`.
pub const WHITE_CANDLE_CAKE: BlockStateId = BlockStateId::new(1636);
/// `orange_candle_cake`.
pub const ORANGE_CANDLE_CAKE: BlockStateId = BlockStateId::new(1637);
/// `magenta_candle_cake`.
pub const MAGENTA_CANDLE_CAKE: BlockStateId = BlockStateId::new(1638);
/// `light_blue_candle_cake`.
pub const LIGHT_BLUE_CANDLE_CAKE: BlockStateId = BlockStateId::new(1639);
/// `yellow_candle_cake`.
pub const YELLOW_CANDLE_CAKE: BlockStateId = BlockStateId::new(1640);
/// `lime_candle_cake`.
pub const LIME_CANDLE_CAKE: BlockStateId = BlockStateId::new(1641);
/// `pink_candle_cake`.
pub const PINK_CANDLE_CAKE: BlockStateId = BlockStateId::new(1642);
/// `gray_candle_cake`.
pub const GRAY_CANDLE_CAKE: BlockStateId = BlockStateId::new(1643);
/// `light_gray_candle_cake`.
pub const LIGHT_GRAY_CANDLE_CAKE: BlockStateId = BlockStateId::new(1644);
/// `cyan_candle_cake`.
pub const CYAN_CANDLE_CAKE: BlockStateId = BlockStateId::new(1645);
/// `purple_candle_cake`.
pub const PURPLE_CANDLE_CAKE: BlockStateId = BlockStateId::new(1646);
/// `blue_candle_cake`.
pub const BLUE_CANDLE_CAKE: BlockStateId = BlockStateId::new(1647);
/// `brown_candle_cake`.
pub const BROWN_CANDLE_CAKE: BlockStateId = BlockStateId::new(1648);
/// `green_candle_cake`.
pub const GREEN_CANDLE_CAKE: BlockStateId = BlockStateId::new(1649);
/// `red_candle_cake`.
pub const RED_CANDLE_CAKE: BlockStateId = BlockStateId::new(1650);
/// `black_candle_cake`.
pub const BLACK_CANDLE_CAKE: BlockStateId = BlockStateId::new(1651);
/// `amethyst_cluster`.
pub const AMETHYST_CLUSTER: BlockStateId = BlockStateId::new(1652);
/// `large_amethyst_bud`.
pub const LARGE_AMETHYST_BUD: BlockStateId = BlockStateId::new(1653);
/// `medium_amethyst_bud`.
pub const MEDIUM_AMETHYST_BUD: BlockStateId = BlockStateId::new(1654);
/// `small_amethyst_bud`.
pub const SMALL_AMETHYST_BUD: BlockStateId = BlockStateId::new(1655);
/// `tinted_glass`.
pub const TINTED_GLASS: BlockStateId = BlockStateId::new(1656);
/// `sculk_sensor`.
pub const SCULK_SENSOR: BlockStateId = BlockStateId::new(1657);
/// `calibrated_sculk_sensor`.
pub const CALIBRATED_SCULK_SENSOR: BlockStateId = BlockStateId::new(1658);
/// `sculk_vein`.
pub const SCULK_VEIN: BlockStateId = BlockStateId::new(1659);
/// `sculk_catalyst`.
pub const SCULK_CATALYST: BlockStateId = BlockStateId::new(1660);
/// `sculk_shrieker`.
pub const SCULK_SHRIEKER: BlockStateId = BlockStateId::new(1661);
/// `copper_bulb`.
pub const COPPER_BULB: BlockStateId = BlockStateId::new(1662);
/// `exposed_copper_bulb`.
pub const EXPOSED_COPPER_BULB: BlockStateId = BlockStateId::new(1663);
/// `weathered_copper_bulb`.
pub const WEATHERED_COPPER_BULB: BlockStateId = BlockStateId::new(1664);
/// `oxidized_copper_bulb`.
pub const OXIDIZED_COPPER_BULB: BlockStateId = BlockStateId::new(1665);
/// `waxed_copper_bulb`.
pub const WAXED_COPPER_BULB: BlockStateId = BlockStateId::new(1666);
/// `waxed_exposed_copper_bulb`.
pub const WAXED_EXPOSED_COPPER_BULB: BlockStateId = BlockStateId::new(1667);
/// `waxed_weathered_copper_bulb`.
pub const WAXED_WEATHERED_COPPER_BULB: BlockStateId = BlockStateId::new(1668);
/// `waxed_oxidized_copper_bulb`.
pub const WAXED_OXIDIZED_COPPER_BULB: BlockStateId = BlockStateId::new(1669);
/// `copper_chest`.
pub const COPPER_CHEST: BlockStateId = BlockStateId::new(1670);
/// `exposed_copper_chest`.
pub const EXPOSED_COPPER_CHEST: BlockStateId = BlockStateId::new(1671);
/// `weathered_copper_chest`.
pub const WEATHERED_COPPER_CHEST: BlockStateId = BlockStateId::new(1672);
/// `oxidized_copper_chest`.
pub const OXIDIZED_COPPER_CHEST: BlockStateId = BlockStateId::new(1673);
/// `waxed_copper_chest`.
pub const WAXED_COPPER_CHEST: BlockStateId = BlockStateId::new(1674);
/// `waxed_exposed_copper_chest`.
pub const WAXED_EXPOSED_COPPER_CHEST: BlockStateId = BlockStateId::new(1675);
/// `waxed_weathered_copper_chest`.
pub const WAXED_WEATHERED_COPPER_CHEST: BlockStateId = BlockStateId::new(1676);
/// `waxed_oxidized_copper_chest`.
pub const WAXED_OXIDIZED_COPPER_CHEST: BlockStateId = BlockStateId::new(1677);
/// `copper_golem_statue`.
pub const COPPER_GOLEM_STATUE: BlockStateId = BlockStateId::new(1678);
/// `exposed_copper_golem_statue`.
pub const EXPOSED_COPPER_GOLEM_STATUE: BlockStateId = BlockStateId::new(1679);
/// `weathered_copper_golem_statue`.
pub const WEATHERED_COPPER_GOLEM_STATUE: BlockStateId = BlockStateId::new(1680);
/// `oxidized_copper_golem_statue`.
pub const OXIDIZED_COPPER_GOLEM_STATUE: BlockStateId = BlockStateId::new(1681);
/// `waxed_copper_golem_statue`.
pub const WAXED_COPPER_GOLEM_STATUE: BlockStateId = BlockStateId::new(1682);
/// `waxed_exposed_copper_golem_statue`.
pub const WAXED_EXPOSED_COPPER_GOLEM_STATUE: BlockStateId = BlockStateId::new(1683);
/// `waxed_weathered_copper_golem_statue`.
pub const WAXED_WEATHERED_COPPER_GOLEM_STATUE: BlockStateId = BlockStateId::new(1684);
/// `waxed_oxidized_copper_golem_statue`.
pub const WAXED_OXIDIZED_COPPER_GOLEM_STATUE: BlockStateId = BlockStateId::new(1685);
/// `lightning_rod`.
pub const LIGHTNING_ROD: BlockStateId = BlockStateId::new(1686);
/// `exposed_lightning_rod`.
pub const EXPOSED_LIGHTNING_ROD: BlockStateId = BlockStateId::new(1687);
/// `weathered_lightning_rod`.
pub const WEATHERED_LIGHTNING_ROD: BlockStateId = BlockStateId::new(1688);
/// `oxidized_lightning_rod`.
pub const OXIDIZED_LIGHTNING_ROD: BlockStateId = BlockStateId::new(1689);
/// `waxed_lightning_rod`.
pub const WAXED_LIGHTNING_ROD: BlockStateId = BlockStateId::new(1690);
/// `waxed_exposed_lightning_rod`.
pub const WAXED_EXPOSED_LIGHTNING_ROD: BlockStateId = BlockStateId::new(1691);
/// `waxed_weathered_lightning_rod`.
pub const WAXED_WEATHERED_LIGHTNING_ROD: BlockStateId = BlockStateId::new(1692);
/// `waxed_oxidized_lightning_rod`.
pub const WAXED_OXIDIZED_LIGHTNING_ROD: BlockStateId = BlockStateId::new(1693);
/// `pointed_dripstone`.
pub const POINTED_DRIPSTONE: BlockStateId = BlockStateId::new(1694);
/// `cave_vines`.
pub const CAVE_VINES: BlockStateId = BlockStateId::new(1695);
/// `cave_vines_plant`.
pub const CAVE_VINES_PLANT: BlockStateId = BlockStateId::new(1696);
/// `spore_blossom`.
pub const SPORE_BLOSSOM: BlockStateId = BlockStateId::new(1697);
/// `moss_carpet`.
pub const MOSS_CARPET: BlockStateId = BlockStateId::new(1698);
/// `pink_petals`.
pub const PINK_PETALS: BlockStateId = BlockStateId::new(1699);
/// `wildflowers`.
pub const WILDFLOWERS: BlockStateId = BlockStateId::new(1700);
/// `leaf_litter`.
pub const LEAF_LITTER: BlockStateId = BlockStateId::new(1701);
/// `big_dripleaf`.
pub const BIG_DRIPLEAF: BlockStateId = BlockStateId::new(1702);
/// `big_dripleaf_stem`.
pub const BIG_DRIPLEAF_STEM: BlockStateId = BlockStateId::new(1703);
/// `small_dripleaf`.
pub const SMALL_DRIPLEAF: BlockStateId = BlockStateId::new(1704);
/// `hanging_roots`.
pub const HANGING_ROOTS: BlockStateId = BlockStateId::new(1705);
/// `potted_azalea_bush`.
pub const POTTED_AZALEA_BUSH: BlockStateId = BlockStateId::new(1706);
/// `potted_flowering_azalea_bush`.
pub const POTTED_FLOWERING_AZALEA_BUSH: BlockStateId = BlockStateId::new(1707);
/// `frogspawn`.
pub const FROGSPAWN: BlockStateId = BlockStateId::new(1708);
/// `decorated_pot`.
pub const DECORATED_POT: BlockStateId = BlockStateId::new(1709);
/// `crafter`.
pub const CRAFTER: BlockStateId = BlockStateId::new(1710);
/// `trial_spawner`.
pub const TRIAL_SPAWNER: BlockStateId = BlockStateId::new(1711);
/// `vault`.
pub const VAULT: BlockStateId = BlockStateId::new(1712);
/// `heavy_core`.
pub const HEAVY_CORE: BlockStateId = BlockStateId::new(1713);
/// `pale_moss_carpet`.
pub const PALE_MOSS_CARPET: BlockStateId = BlockStateId::new(1714);
/// `pale_hanging_moss`.
pub const PALE_HANGING_MOSS: BlockStateId = BlockStateId::new(1715);
/// `open_eyeblossom`.
pub const OPEN_EYEBLOSSOM: BlockStateId = BlockStateId::new(1716);
/// `closed_eyeblossom`.
pub const CLOSED_EYEBLOSSOM: BlockStateId = BlockStateId::new(1717);
/// `potted_open_eyeblossom`.
pub const POTTED_OPEN_EYEBLOSSOM: BlockStateId = BlockStateId::new(1718);
/// `potted_closed_eyeblossom`.
pub const POTTED_CLOSED_EYEBLOSSOM: BlockStateId = BlockStateId::new(1719);
/// `firefly_bush`.
pub const FIREFLY_BUSH: BlockStateId = BlockStateId::new(1720);

/// First double-slab state (`OAK_SLAB_DOUBLE`, followed by the other 61 families).
pub const SLAB_DOUBLE_FIRST: BlockStateId = BlockStateId::new(1721);
/// Total number of registered slab families.
pub const SLAB_FAMILY_COUNT: usize = 62;

/// Slab geometry variant within a registered slab family.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SlabType {
    /// Lower half (`y in [0.0, 0.5]`).
    Bottom,
    /// Upper half (`y in [0.5, 1.0]`).
    Top,
    /// Merged full-cube double slab (`y in [0.0, 1.0]`).
    Double,
}

/// Double slab for `zc:oak_slab` (full cube, drops 2).
pub const OAK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1721);
/// Double slab for `zc:resin_brick_slab` (full cube, drops 2).
pub const RESIN_BRICK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1722);
/// Double slab for `zc:prismarine_slab` (full cube, drops 2).
pub const PRISMARINE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1723);
/// Double slab for `zc:prismarine_brick_slab` (full cube, drops 2).
pub const PRISMARINE_BRICK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1724);
/// Double slab for `zc:dark_prismarine_slab` (full cube, drops 2).
pub const DARK_PRISMARINE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1725);
/// Double slab for `zc:spruce_slab` (full cube, drops 2).
pub const SPRUCE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1726);
/// Double slab for `zc:birch_slab` (full cube, drops 2).
pub const BIRCH_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1727);
/// Double slab for `zc:jungle_slab` (full cube, drops 2).
pub const JUNGLE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1728);
/// Double slab for `zc:acacia_slab` (full cube, drops 2).
pub const ACACIA_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1729);
/// Double slab for `zc:cherry_slab` (full cube, drops 2).
pub const CHERRY_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1730);
/// Double slab for `zc:dark_oak_slab` (full cube, drops 2).
pub const DARK_OAK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1731);
/// Double slab for `zc:pale_oak_slab` (full cube, drops 2).
pub const PALE_OAK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1732);
/// Double slab for `zc:mangrove_slab` (full cube, drops 2).
pub const MANGROVE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1733);
/// Double slab for `zc:bamboo_slab` (full cube, drops 2).
pub const BAMBOO_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1734);
/// Double slab for `zc:bamboo_mosaic_slab` (full cube, drops 2).
pub const BAMBOO_MOSAIC_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1735);
/// Double slab for `zc:stone_slab` (full cube, drops 2).
pub const STONE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1736);
/// Double slab for `zc:smooth_stone_slab` (full cube, drops 2).
pub const SMOOTH_STONE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1737);
/// Double slab for `zc:sandstone_slab` (full cube, drops 2).
pub const SANDSTONE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1738);
/// Double slab for `zc:cut_sandstone_slab` (full cube, drops 2).
pub const CUT_SANDSTONE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1739);
/// Double slab for `zc:petrified_oak_slab` (full cube, drops 2).
pub const PETRIFIED_OAK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1740);
/// Double slab for `zc:cobblestone_slab` (full cube, drops 2).
pub const COBBLESTONE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1741);
/// Double slab for `zc:brick_slab` (full cube, drops 2).
pub const BRICK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1742);
/// Double slab for `zc:stone_brick_slab` (full cube, drops 2).
pub const STONE_BRICK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1743);
/// Double slab for `zc:mud_brick_slab` (full cube, drops 2).
pub const MUD_BRICK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1744);
/// Double slab for `zc:nether_brick_slab` (full cube, drops 2).
pub const NETHER_BRICK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1745);
/// Double slab for `zc:quartz_slab` (full cube, drops 2).
pub const QUARTZ_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1746);
/// Double slab for `zc:red_sandstone_slab` (full cube, drops 2).
pub const RED_SANDSTONE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1747);
/// Double slab for `zc:cut_red_sandstone_slab` (full cube, drops 2).
pub const CUT_RED_SANDSTONE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1748);
/// Double slab for `zc:purpur_slab` (full cube, drops 2).
pub const PURPUR_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1749);
/// Double slab for `zc:polished_granite_slab` (full cube, drops 2).
pub const POLISHED_GRANITE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1750);
/// Double slab for `zc:smooth_red_sandstone_slab` (full cube, drops 2).
pub const SMOOTH_RED_SANDSTONE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1751);
/// Double slab for `zc:mossy_stone_brick_slab` (full cube, drops 2).
pub const MOSSY_STONE_BRICK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1752);
/// Double slab for `zc:polished_diorite_slab` (full cube, drops 2).
pub const POLISHED_DIORITE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1753);
/// Double slab for `zc:mossy_cobblestone_slab` (full cube, drops 2).
pub const MOSSY_COBBLESTONE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1754);
/// Double slab for `zc:end_stone_brick_slab` (full cube, drops 2).
pub const END_STONE_BRICK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1755);
/// Double slab for `zc:smooth_sandstone_slab` (full cube, drops 2).
pub const SMOOTH_SANDSTONE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1756);
/// Double slab for `zc:smooth_quartz_slab` (full cube, drops 2).
pub const SMOOTH_QUARTZ_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1757);
/// Double slab for `zc:granite_slab` (full cube, drops 2).
pub const GRANITE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1758);
/// Double slab for `zc:andesite_slab` (full cube, drops 2).
pub const ANDESITE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1759);
/// Double slab for `zc:red_nether_brick_slab` (full cube, drops 2).
pub const RED_NETHER_BRICK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1760);
/// Double slab for `zc:polished_andesite_slab` (full cube, drops 2).
pub const POLISHED_ANDESITE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1761);
/// Double slab for `zc:diorite_slab` (full cube, drops 2).
pub const DIORITE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1762);
/// Double slab for `zc:crimson_slab` (full cube, drops 2).
pub const CRIMSON_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1763);
/// Double slab for `zc:warped_slab` (full cube, drops 2).
pub const WARPED_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1764);
/// Double slab for `zc:blackstone_slab` (full cube, drops 2).
pub const BLACKSTONE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1765);
/// Double slab for `zc:polished_blackstone_brick_slab` (full cube, drops 2).
pub const POLISHED_BLACKSTONE_BRICK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1766);
/// Double slab for `zc:polished_blackstone_slab` (full cube, drops 2).
pub const POLISHED_BLACKSTONE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1767);
/// Double slab for `zc:tuff_slab` (full cube, drops 2).
pub const TUFF_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1768);
/// Double slab for `zc:polished_tuff_slab` (full cube, drops 2).
pub const POLISHED_TUFF_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1769);
/// Double slab for `zc:tuff_brick_slab` (full cube, drops 2).
pub const TUFF_BRICK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1770);
/// Double slab for `zc:oxidized_cut_copper_slab` (full cube, drops 2).
pub const OXIDIZED_CUT_COPPER_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1771);
/// Double slab for `zc:weathered_cut_copper_slab` (full cube, drops 2).
pub const WEATHERED_CUT_COPPER_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1772);
/// Double slab for `zc:exposed_cut_copper_slab` (full cube, drops 2).
pub const EXPOSED_CUT_COPPER_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1773);
/// Double slab for `zc:cut_copper_slab` (full cube, drops 2).
pub const CUT_COPPER_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1774);
/// Double slab for `zc:waxed_oxidized_cut_copper_slab` (full cube, drops 2).
pub const WAXED_OXIDIZED_CUT_COPPER_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1775);
/// Double slab for `zc:waxed_weathered_cut_copper_slab` (full cube, drops 2).
pub const WAXED_WEATHERED_CUT_COPPER_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1776);
/// Double slab for `zc:waxed_exposed_cut_copper_slab` (full cube, drops 2).
pub const WAXED_EXPOSED_CUT_COPPER_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1777);
/// Double slab for `zc:waxed_cut_copper_slab` (full cube, drops 2).
pub const WAXED_CUT_COPPER_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1778);
/// Double slab for `zc:cobbled_deepslate_slab` (full cube, drops 2).
pub const COBBLED_DEEPSLATE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1779);
/// Double slab for `zc:polished_deepslate_slab` (full cube, drops 2).
pub const POLISHED_DEEPSLATE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1780);
/// Double slab for `zc:deepslate_tile_slab` (full cube, drops 2).
pub const DEEPSLATE_TILE_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1781);
/// Double slab for `zc:deepslate_brick_slab` (full cube, drops 2).
pub const DEEPSLATE_BRICK_SLAB_DOUBLE: BlockStateId = BlockStateId::new(1782);
/// Powered note block state (`zc:note_block/powered`, for rising-edge detection).
pub const NOTE_BLOCK_POWERED: BlockStateId = BlockStateId::new(1783);

/// Returns `(family_index, SlabType)` for any of the 62 registered slab families
/// (`0` = oak, `1..=61` = `resin_brick..deepslate_brick`).
#[must_use]
pub const fn slab_family(id: BlockStateId) -> Option<(usize, SlabType)> {
    let raw = id.get();
    if raw == OAK_SLAB_BOTTOM.get() {
        return Some((0, SlabType::Bottom));
    }
    if raw == OAK_SLAB_TOP.get() {
        return Some((0, SlabType::Top));
    }
    if raw >= RESIN_BRICK_SLAB_BOTTOM.get() && raw <= DEEPSLATE_BRICK_SLAB_TOP.get() {
        let off = (raw - RESIN_BRICK_SLAB_BOTTOM.get()) as usize;
        let fam = 1 + (off / 2);
        let kind = if off.is_multiple_of(2) {
            SlabType::Bottom
        } else {
            SlabType::Top
        };
        return Some((fam, kind));
    }
    if raw >= SLAB_DOUBLE_FIRST.get() && raw < SLAB_DOUBLE_FIRST.get() + SLAB_FAMILY_COUNT as u16 {
        let fam = (raw - SLAB_DOUBLE_FIRST.get()) as usize;
        return Some((fam, SlabType::Double));
    }
    None
}

/// Returns the `BlockStateId` for `(family, kind)` in `0..SLAB_FAMILY_COUNT`.
#[must_use]
pub const fn slab_state(family: usize, kind: SlabType) -> Option<BlockStateId> {
    if family >= SLAB_FAMILY_COUNT {
        return None;
    }
    match kind {
        SlabType::Double => Some(BlockStateId::new(SLAB_DOUBLE_FIRST.get() + family as u16)),
        SlabType::Bottom => {
            if family == 0 {
                Some(OAK_SLAB_BOTTOM)
            } else {
                Some(BlockStateId::new(
                    RESIN_BRICK_SLAB_BOTTOM.get() + ((family - 1) * 2) as u16,
                ))
            }
        }
        SlabType::Top => {
            if family == 0 {
                Some(OAK_SLAB_TOP)
            } else {
                Some(BlockStateId::new(
                    RESIN_BRICK_SLAB_TOP.get() + ((family - 1) * 2) as u16,
                ))
            }
        }
    }
}

/// Returns `true` if `id` is any bottom, top, or double slab.
#[must_use]
pub const fn is_slab(id: BlockStateId) -> bool {
    slab_family(id).is_some()
}

/// Returns `true` if `id` is any double slab.
#[must_use]
pub const fn is_double_slab(id: BlockStateId) -> bool {
    matches!(slab_family(id), Some((_, SlabType::Double)))
}

/// Returns the double-slab state for a half slab (or `None` if already double or not a slab).
#[must_use]
pub const fn slab_double_of(id: BlockStateId) -> Option<BlockStateId> {
    match slab_family(id) {
        Some((fam, SlabType::Bottom | SlabType::Top)) => slab_state(fam, SlabType::Double),
        _ => None,
    }
}

/// Returns the bottom-slab state for any slab state (bottom, top, or double).
#[must_use]
pub const fn slab_bottom_of(id: BlockStateId) -> Option<BlockStateId> {
    match slab_family(id) {
        Some((fam, _)) => slab_state(fam, SlabType::Bottom),
        None => None,
    }
}

/// Returns the drained (non-waterlogged) state for a waterlogged block, or `None`.
#[must_use]
pub const fn drained_state(id: BlockStateId) -> Option<BlockStateId> {
    if id.get() == MANGROVE_ROOTS_WATERLOGGED.get() {
        return Some(MANGROVE_ROOTS);
    }
    if let Some((species, dist, persistent, true)) = leaves_props(id) {
        return leaves_state(species, dist, persistent, false);
    }
    if crate::wave5_states::is_waterlogged(id) {
        return crate::wave5_states::waterlog_state(id, false);
    }
    None
}

/// Returns `true` if `id` contains water (water fluid source/flowing or waterlogged block).
#[must_use]
pub const fn is_water_bearing(id: BlockStateId) -> bool {
    matches!(fluid_kind(id), Some(FluidKind::Water)) || drained_state(id).is_some()
}

/// Maps any concrete powder state (`712..=727`) to its matching hardened concrete state (`696..=711`).
#[must_use]
pub const fn concrete_from_powder(id: BlockStateId) -> Option<BlockStateId> {
    let raw = id.get();
    if raw >= WHITE_CONCRETE_POWDER.get() && raw <= BLACK_CONCRETE_POWDER.get() {
        Some(BlockStateId::new(
            WHITE_CONCRETE.get() + (raw - WHITE_CONCRETE_POWDER.get()),
        ))
    } else {
        None
    }
}

/// Returns `true` if `id` is any wool carpet (`776..=791`).
#[must_use]
pub const fn is_carpet(id: BlockStateId) -> bool {
    let raw = id.get();
    raw >= WHITE_CARPET.get() && raw <= BLACK_CARPET.get()
}

/// Returns `true` if `id` is a note block (unpowered or powered).
#[must_use]
pub const fn is_note_block(id: BlockStateId) -> bool {
    let raw = id.get();
    raw == NOTE_BLOCK.get() || raw == NOTE_BLOCK_POWERED.get()
}

/// Returns `true` if `id` is the powered note block state.
#[must_use]
pub const fn note_block_powered(id: BlockStateId) -> bool {
    id.get() == NOTE_BLOCK_POWERED.get()
}

/// Returns the note block state for `powered`.
#[must_use]
pub const fn note_block_state(powered: bool) -> BlockStateId {
    if powered {
        NOTE_BLOCK_POWERED
    } else {
        NOTE_BLOCK
    }
}

/// One wood species in the log-family descriptor table.
/// `states[form][axis]`: form 0 log, 1 stripped log, 2 wood,
/// 3 stripped wood; axis 0=x, 1=y, 2=z. Zero = form not allocated
/// yet (pale oak wood-only sentinel cells). Map colours are
/// per-form aware: inner (end grain / stripped) vs bark (lying
/// unstripped) - stripped birch proves a bare pair is not enough
/// without the form rule in `log_map_color`.
#[derive(Debug, Clone, Copy)]
pub struct WoodSpecies {
    /// Species name (`"oak"`, `"spruce"`, ...).
    pub name: &'static str,
    /// State ids per form/axis, 0 = missing form.
    pub states: [[u16; 3]; 4],
    /// Map colour: end grain and all stripped forms.
    pub map_inner: u8,
    /// Map colour: lying unstripped bark.
    pub map_bark: u8,
    /// Map colour: wood form, constant all axes (underivable:
    /// acacia 21 is neither inner nor bark, cherry/pale = bark).
    pub map_wood: u8,
    /// Sound group for the family.
    pub sound: SoundGroup,
    /// Minecraft `#logs` membership (leaf anchor, campfire).
    /// Bamboo block is a pillar but NOT a log: false there.
    pub in_logs_tag: bool,
    /// Planks per log-form item (4 logs, 2 bamboo).
    pub planks_yield: u8,
}

/// All wood species with any log-family form allocated.
/// Oak ids are legacy-scattered (8, 125..=135), pale is partial,
/// spruce is contiguous 209..=220 - the table absorbs all three.
pub const WOOD_SPECIES: &[WoodSpecies] = &[
    WoodSpecies {
        name: "oak",
        states: [
            [125, 8, 126],
            [128, 127, 129],
            [131, 130, 132],
            [134, 133, 135],
        ],
        map_inner: 13,
        map_bark: 34,
        map_wood: 13,
        sound: SoundGroup::Wood,
        in_logs_tag: true,
        planks_yield: 4,
    },
    WoodSpecies {
        name: "pale_oak",
        states: [
            [294, 293, 295],
            [297, 296, 298],
            [184, 183, 185],
            [300, 299, 301],
        ],
        map_inner: 14,
        map_bark: 11,
        map_wood: 11,
        sound: SoundGroup::Wood,
        in_logs_tag: true,
        planks_yield: 4,
    },
    WoodSpecies {
        name: "spruce",
        states: [
            [210, 209, 211],
            [213, 212, 214],
            [216, 215, 217],
            [219, 218, 220],
        ],
        map_inner: 34,
        map_bark: 26,
        map_wood: 34,
        sound: SoundGroup::Wood,
        in_logs_tag: true,
        planks_yield: 4,
    },
    WoodSpecies {
        name: "birch",
        states: [
            [222, 221, 223],
            [225, 224, 226],
            [228, 227, 229],
            [231, 230, 232],
        ],
        map_inner: 2,
        map_bark: 14,
        map_wood: 2,
        sound: SoundGroup::Wood,
        in_logs_tag: true,
        planks_yield: 4,
    },
    WoodSpecies {
        name: "jungle",
        states: [
            [234, 233, 235],
            [237, 236, 238],
            [240, 239, 241],
            [243, 242, 244],
        ],
        map_inner: 10,
        map_bark: 34,
        map_wood: 10,
        sound: SoundGroup::Wood,
        in_logs_tag: true,
        planks_yield: 4,
    },
    WoodSpecies {
        name: "acacia",
        states: [
            [246, 245, 247],
            [249, 248, 250],
            [252, 251, 253],
            [255, 254, 256],
        ],
        map_inner: 15,
        map_bark: 11,
        map_wood: 21,
        sound: SoundGroup::Wood,
        in_logs_tag: true,
        planks_yield: 4,
    },
    WoodSpecies {
        name: "cherry",
        states: [
            [258, 257, 259],
            [261, 260, 262],
            [264, 263, 265],
            [267, 266, 268],
        ],
        map_inner: 36,
        map_bark: 43,
        map_wood: 43,
        sound: SoundGroup::CherryWood,
        in_logs_tag: true,
        planks_yield: 4,
    },
    WoodSpecies {
        name: "dark_oak",
        states: [
            [270, 269, 271],
            [273, 272, 274],
            [276, 275, 277],
            [279, 278, 280],
        ],
        map_inner: 26,
        map_bark: 26,
        map_wood: 26,
        sound: SoundGroup::Wood,
        in_logs_tag: true,
        planks_yield: 4,
    },
    WoodSpecies {
        name: "mangrove",
        states: [
            [282, 281, 283],
            [285, 284, 286],
            [288, 287, 289],
            [291, 290, 292],
        ],
        map_inner: 28,
        map_bark: 34,
        map_wood: 28,
        sound: SoundGroup::Wood,
        in_logs_tag: true,
        planks_yield: 4,
    },
    WoodSpecies {
        name: "bamboo",
        // Pillar, NOT a log: only block + stripped forms exist.
        states: [[303, 302, 304], [306, 305, 307], [0, 0, 0], [0, 0, 0]],
        map_inner: 18,
        map_bark: 7,
        map_wood: 18,
        sound: SoundGroup::BambooWood,
        in_logs_tag: false,
        planks_yield: 2,
    },
];

/// `(species index, form, axis)` for any log-family state.
#[must_use]
pub const fn log_family(id: BlockStateId) -> Option<(usize, u8, u8)> {
    if id.get() == 0 {
        return None;
    }
    let mut si = 0;
    while si < WOOD_SPECIES.len() {
        let mut form = 0;
        while form < 4 {
            let mut axis = 0;
            while axis < 3 {
                if WOOD_SPECIES[si].states[form][axis] == id.get() {
                    return Some((si, form as u8, axis as u8));
                }
                axis += 1;
            }
            form += 1;
        }
        si += 1;
    }
    None
}

/// State for `(species, form, axis)`, `None` for sentinel cells.
#[must_use]
pub const fn log_family_state(species: usize, form: u8, axis: u8) -> Option<BlockStateId> {
    if species >= WOOD_SPECIES.len() || form >= 4 || axis >= 3 {
        return None;
    }
    let state = WOOD_SPECIES[species].states[form as usize][axis as usize];
    if state == 0 {
        None
    } else {
        Some(BlockStateId::new(state))
    }
}

/// True for any log/wood form of any species (Minecraft `#logs`).
#[must_use]
pub const fn is_log(id: BlockStateId) -> bool {
    match log_family(id) {
        Some((species, _, _)) => WOOD_SPECIES[species].in_logs_tag,
        None => false,
    }
}

/// Axe-strip target: log -> stripped log, wood -> stripped wood,
/// same axis; `None` when already stripped or target unallocated.
#[must_use]
pub const fn stripped_form(id: BlockStateId) -> Option<BlockStateId> {
    match log_family(id) {
        Some((species, 0, axis)) => log_family_state(species, 1, axis),
        Some((species, 2, axis)) => log_family_state(species, 3, axis),
        _ => None,
    }
}

/// Map colour for a log-family state: stripped forms and end
/// grain use `map_inner`, lying unstripped bark uses `map_bark`.
#[must_use]
pub const fn log_map_color(id: BlockStateId) -> Option<u8> {
    match log_family(id) {
        Some((species, form, axis)) => {
            let sp = &WOOD_SPECIES[species];
            Some(match form {
                0 if axis != 1 => sp.map_bark,
                2 => sp.map_wood,
                _ => sp.map_inner,
            })
        }
        None => None,
    }
}

/// True for any oak leaves state (legacy 9 or appended 136..=162).
#[must_use]
pub const fn is_oak_leaves(id: BlockStateId) -> bool {
    id.get() == 9 || (id.get() >= 136 && id.get() <= 162)
}

/// Leaves state for distance 1..=7, persistent, waterlogged.
/// Legacy id 9 is (7, false, false) so old saves/terrain keep meaning.
#[must_use]
pub const fn oak_leaves_state(
    distance: u8,
    persistent: bool,
    waterlogged: bool,
) -> Option<BlockStateId> {
    if distance == 0 || distance > 7 {
        return None;
    }
    if distance == 7 && !persistent && !waterlogged {
        return Some(BlockStateId::new(9));
    }
    // Appended order: d 1..=7, p 0..=1, w 0..=1, skipping (7,0,0).
    let mut idx: u16 = 136;
    let mut d = 1;
    while d <= 7 {
        let mut p = 0;
        while p <= 1 {
            let mut w = 0;
            while w <= 1 {
                if !(d == 7 && p == 0 && w == 0) {
                    if d == distance && (p == 1) == persistent && (w == 1) == waterlogged {
                        return Some(BlockStateId::new(idx));
                    }
                    idx += 1;
                }
                w += 1;
            }
            p += 1;
        }
        d += 1;
    }
    None
}

/// `(distance, persistent, waterlogged)` for an oak leaves state.
#[must_use]
pub const fn oak_leaves_props(id: BlockStateId) -> Option<(u8, bool, bool)> {
    if id.get() == 9 {
        return Some((7, false, false));
    }
    if !is_oak_leaves(id) {
        return None;
    }
    let mut idx: u16 = 136;
    let mut d = 1;
    while d <= 7 {
        let mut p = 0;
        while p <= 1 {
            let mut w = 0;
            while w <= 1 {
                if !(d == 7 && p == 0 && w == 0) {
                    if idx == id.get() {
                        return Some((d, p == 1, w == 1));
                    }
                    idx += 1;
                }
                w += 1;
            }
            p += 1;
        }
        d += 1;
    }
    None
}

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
/// Flowing water, level 7 (strongest flow; source [`WATER`] is level 8).
pub const WATER_LEVEL_7: BlockStateId = BlockStateId::new(25);
/// Flowing water, level 6.
pub const WATER_LEVEL_6: BlockStateId = BlockStateId::new(26);
/// Flowing water, level 5.
pub const WATER_LEVEL_5: BlockStateId = BlockStateId::new(27);
/// Flowing water, level 4.
pub const WATER_LEVEL_4: BlockStateId = BlockStateId::new(28);
/// Flowing water, level 3.
pub const WATER_LEVEL_3: BlockStateId = BlockStateId::new(29);
/// Flowing water, level 2.
pub const WATER_LEVEL_2: BlockStateId = BlockStateId::new(30);
/// Flowing water, level 1 (weakest flow, one cell from drying up).
pub const WATER_LEVEL_1: BlockStateId = BlockStateId::new(31);
/// Flowing lava, level 3 (strongest lava flow; source [`LAVA`] is level 8
/// by the shared level scale, lava just decays faster and spreads less).
pub const LAVA_LEVEL_3: BlockStateId = BlockStateId::new(32);
/// Flowing lava, level 2.
pub const LAVA_LEVEL_2: BlockStateId = BlockStateId::new(33);
/// Flowing lava, level 1 (weakest lava flow).
pub const LAVA_LEVEL_1: BlockStateId = BlockStateId::new(34);
/// Obsidian (`"zc:obsidian"`), formed by water meeting a lava source.
pub const OBSIDIAN: BlockStateId = BlockStateId::new(35);
/// Redstone wire at power 0 (`"zc:redstone_wire_0"`); powers 0..=15 occupy
/// ids 36..=51 in order. Use [`redstone_wire_power`] / [`redstone_wire_state`].
pub const REDSTONE_WIRE_0: BlockStateId = BlockStateId::new(36);
/// Redstone wire at full power 15 (`"zc:redstone_wire_15"`).
pub const REDSTONE_WIRE_15: BlockStateId = BlockStateId::new(51);
/// Lit redstone torch (`"zc:redstone_torch"`, emission 7, power source).
pub const REDSTONE_TORCH: BlockStateId = BlockStateId::new(52);
/// Unlit redstone torch (`"zc:redstone_torch_off"`).
pub const REDSTONE_TORCH_OFF: BlockStateId = BlockStateId::new(53);
/// Lever, off (`"zc:lever_off"`). No orientation in R6b; right-click toggles.
pub const LEVER_OFF: BlockStateId = BlockStateId::new(54);
/// Lever, on (`"zc:lever_on"`, power source).
pub const LEVER_ON: BlockStateId = BlockStateId::new(55);
/// TNT (`"zc:tnt"`); primed by redstone power or a nearby explosion.
pub const TNT: BlockStateId = BlockStateId::new(56);
/// Primed TNT (`"zc:tnt_primed"`), counting down to explosion.
pub const TNT_PRIMED: BlockStateId = BlockStateId::new(57);
/// First piston base state; layout: normal retracted 58..=63, normal
/// extended 64..=69, sticky retracted 70..=75, sticky extended 76..=81,
/// each ordered by facing `0=Up 1=Down 2=South 3=North 4=East 5=West`
/// (matching `zc_world::Direction::index`). Use the `piston_*` helpers.
pub const PISTON_BASE_FIRST: BlockStateId = BlockStateId::new(58);
/// First piston head state; heads 82..=87 by facing, sticky-ness lives on
/// the base. Use [`piston_head_state`] / [`is_piston_head`].
pub const PISTON_HEAD_FIRST: BlockStateId = BlockStateId::new(82);

/// Returns the piston base state for `sticky`/`extended`/`facing` (0..=5).
#[must_use]
pub const fn piston_state(sticky: bool, extended: bool, facing: u8) -> Option<BlockStateId> {
    if facing > 5 {
        return None;
    }
    let group = (sticky as u16) * 12 + (extended as u16) * 6;
    Some(BlockStateId::new(
        PISTON_BASE_FIRST.get() + group + facing as u16,
    ))
}

/// Returns `true` for any piston base state (not heads).
#[must_use]
pub const fn is_piston_base(id: BlockStateId) -> bool {
    id.get() >= PISTON_BASE_FIRST.get() && id.get() < PISTON_HEAD_FIRST.get()
}

/// Facing index (0..=5) of a piston base or head state, else `None`.
#[must_use]
pub const fn piston_facing(id: BlockStateId) -> Option<u8> {
    if is_piston_base(id) {
        #[allow(clippy::cast_possible_truncation)]
        Some(((id.get() - PISTON_BASE_FIRST.get()) % 6) as u8)
    } else if is_piston_head(id) {
        #[allow(clippy::cast_possible_truncation)]
        Some((id.get() - PISTON_HEAD_FIRST.get()) as u8)
    } else {
        None
    }
}

/// Returns `true` if a piston base state is sticky.
#[must_use]
pub const fn piston_is_sticky(id: BlockStateId) -> bool {
    is_piston_base(id) && id.get() >= PISTON_BASE_FIRST.get() + 12
}

/// Returns `true` if a piston base state is extended.
#[must_use]
pub const fn piston_is_extended(id: BlockStateId) -> bool {
    is_piston_base(id) && ((id.get() - PISTON_BASE_FIRST.get()) % 12) >= 6
}

/// Returns the piston head state for `facing` (0..=5).
#[must_use]
pub const fn piston_head_state(facing: u8) -> Option<BlockStateId> {
    if facing > 5 {
        None
    } else {
        Some(BlockStateId::new(PISTON_HEAD_FIRST.get() + facing as u16))
    }
}

/// Returns `true` for any piston head state.
#[must_use]
pub const fn is_piston_head(id: BlockStateId) -> bool {
    id.get() >= PISTON_HEAD_FIRST.get() && id.get() < PISTON_HEAD_FIRST.get() + 6
}

/// First command-block state id. Layout: `88 + kind*12 + powered*6 + facing`
/// where kind 0=impulse, 1=chain, 2=repeat; facing 0..=5 matches
/// `Direction::index`. Hardness -1: blast-immune and piston-immovable.
pub const COMMAND_BLOCK_FIRST: BlockStateId = BlockStateId::new(88);
/// `pale_oak_planks` (`"zc:pale_oak_planks"`).
pub const PALE_OAK_PLANKS: BlockStateId = BlockStateId::new(179);
/// `mangrove_planks` (`"zc:mangrove_planks"`).
pub const MANGROVE_PLANKS: BlockStateId = BlockStateId::new(180);
/// `bamboo_planks` (`"zc:bamboo_planks"`).
pub const BAMBOO_PLANKS: BlockStateId = BlockStateId::new(181);
/// `bamboo_mosaic` (`"zc:bamboo_mosaic"`).
pub const BAMBOO_MOSAIC: BlockStateId = BlockStateId::new(182);
/// `pale_oak_wood` (`"zc:pale_oak_wood"`).
pub const PALE_OAK_WOOD: BlockStateId = BlockStateId::new(183);
/// Pale oak wood axis=x.
pub const PALE_OAK_WOOD_AXIS_X: BlockStateId = BlockStateId::new(184);
/// Pale oak wood axis=z.
pub const PALE_OAK_WOOD_AXIS_Z: BlockStateId = BlockStateId::new(185);
/// `oak_sapling` (`"zc:oak_sapling"`).
pub const OAK_SAPLING: BlockStateId = BlockStateId::new(186);
/// `spruce_sapling` (`"zc:spruce_sapling"`).
pub const SPRUCE_SAPLING: BlockStateId = BlockStateId::new(187);
/// `birch_sapling` (`"zc:birch_sapling"`).
pub const BIRCH_SAPLING: BlockStateId = BlockStateId::new(188);
/// `jungle_sapling` (`"zc:jungle_sapling"`).
pub const JUNGLE_SAPLING: BlockStateId = BlockStateId::new(189);
/// `acacia_sapling` (`"zc:acacia_sapling"`).
pub const ACACIA_SAPLING: BlockStateId = BlockStateId::new(190);
/// Oak sapling stage 1 (191; spruce 192, birch 193, jungle 194, acacia 195).
pub const OAK_SAPLING_STAGE1: BlockStateId = BlockStateId::new(191);
/// Spruce sapling stage 1.
pub const SPRUCE_SAPLING_STAGE1: BlockStateId = BlockStateId::new(192);
/// Birch sapling stage 1.
pub const BIRCH_SAPLING_STAGE1: BlockStateId = BlockStateId::new(193);
/// Jungle sapling stage 1.
pub const JUNGLE_SAPLING_STAGE1: BlockStateId = BlockStateId::new(194);
/// Acacia sapling stage 1.
pub const ACACIA_SAPLING_STAGE1: BlockStateId = BlockStateId::new(195);
/// Cherry sapling stage 1 (stage0 196).
pub const CHERRY_SAPLING_STAGE1: BlockStateId = BlockStateId::new(200);
/// Dark oak sapling stage 1 (stage0 197; mega-only growth).
pub const DARK_OAK_SAPLING_STAGE1: BlockStateId = BlockStateId::new(201);
/// Pale oak sapling stage 1 (stage0 198; mega-only growth).
pub const PALE_OAK_SAPLING_STAGE1: BlockStateId = BlockStateId::new(202);
/// Mangrove propagule stage 1 (stage0 199; standing form only today).
pub const MANGROVE_PROPAGULE_STAGE1: BlockStateId = BlockStateId::new(203);
/// `cherry_sapling` (`"zc:cherry_sapling"`).
pub const CHERRY_SAPLING: BlockStateId = BlockStateId::new(196);
/// `dark_oak_sapling` (`"zc:dark_oak_sapling"`).
pub const DARK_OAK_SAPLING: BlockStateId = BlockStateId::new(197);
/// `pale_oak_sapling` (`"zc:pale_oak_sapling"`).
pub const PALE_OAK_SAPLING: BlockStateId = BlockStateId::new(198);
/// `mangrove_propagule` (`"zc:mangrove_propagule"`).
pub const MANGROVE_PROPAGULE: BlockStateId = BlockStateId::new(199);
/// `red_sand` (`"zc:red_sand"`).
pub const RED_SAND: BlockStateId = BlockStateId::new(204);
/// `deepslate_gold_ore` (`"zc:deepslate_gold_ore"`).
pub const DEEPSLATE_GOLD_ORE: BlockStateId = BlockStateId::new(205);
/// `deepslate_iron_ore` (`"zc:deepslate_iron_ore"`).
pub const DEEPSLATE_IRON_ORE: BlockStateId = BlockStateId::new(206);
/// `deepslate_coal_ore` (`"zc:deepslate_coal_ore"`).
pub const DEEPSLATE_COAL_ORE: BlockStateId = BlockStateId::new(207);
/// `nether_gold_ore` (`"zc:nether_gold_ore"`).
pub const NETHER_GOLD_ORE: BlockStateId = BlockStateId::new(208);

/// Leaves tint mode (three real Minecraft modes).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LeavesTint {
    /// Biome foliage colormap.
    Biome,
    /// Constant RGB multiplier in every biome (spruce/birch).
    Fixed(u32),
    /// Pre-coloured texture, no multiplier (cherry/pale).
    None,
}

/// One leaves species: 28 contiguous states (d 1..=7, p, w) for
/// appended species; oak is legacy (base 0 = special-cased).
#[derive(Copy, Clone, Debug)]
pub struct LeavesSpecies {
    /// Species name (`"spruce"`).
    pub name: &'static str,
    /// First state id, or 0 for legacy oak layout.
    pub base: u16,
    /// Sapling/propagule loot item key.
    pub sapling_item: &'static str,
    /// Sapling drop is 1-in-N (20 = 5%, jungle 40 = 2.5%).
    pub sapling_denom: u64,
    /// Tint mode: biome foliage, fixed RGB (spruce/birch), or
    /// pre-coloured (cherry/pale).
    pub tint: LeavesTint,
    /// Drops apples (oak and dark oak only).
    pub apple: bool,
    /// Flower for bees (cherry, flowering azalea only).
    pub is_flower: bool,
    /// Composter chance percent (30, flowering azalea 50).
    pub compost: u8,
    /// Map colour.
    pub map_color: u8,
}

/// All leaves species; index 0 is oak.
pub static LEAVES_SPECIES: &[LeavesSpecies] = &[
    LeavesSpecies {
        name: "oak",
        base: 0,
        sapling_item: "zc:oak_sapling",
        sapling_denom: 20,
        tint: LeavesTint::Biome,
        apple: true,
        is_flower: false,
        compost: 30,
        map_color: 7,
    },
    LeavesSpecies {
        name: "spruce",
        base: 314,
        sapling_item: "zc:spruce_sapling",
        sapling_denom: 20,
        tint: LeavesTint::Fixed(0x0061_9961),
        apple: false,
        is_flower: false,
        compost: 30,
        map_color: 7,
    },
    LeavesSpecies {
        name: "birch",
        base: 342,
        sapling_item: "zc:birch_sapling",
        sapling_denom: 20,
        tint: LeavesTint::Fixed(0x0080_A755),
        apple: false,
        is_flower: false,
        compost: 30,
        map_color: 7,
    },
    LeavesSpecies {
        name: "jungle",
        base: 370,
        sapling_item: "zc:jungle_sapling",
        sapling_denom: 40,
        tint: LeavesTint::Biome,
        apple: false,
        is_flower: false,
        compost: 30,
        map_color: 7,
    },
    LeavesSpecies {
        name: "acacia",
        base: 398,
        sapling_item: "zc:acacia_sapling",
        sapling_denom: 20,
        tint: LeavesTint::Biome,
        apple: false,
        is_flower: false,
        compost: 30,
        map_color: 7,
    },
    LeavesSpecies {
        name: "cherry",
        base: 426,
        sapling_item: "zc:cherry_sapling",
        sapling_denom: 20,
        tint: LeavesTint::None,
        apple: false,
        is_flower: true,
        compost: 30,
        map_color: 20,
    },
    LeavesSpecies {
        name: "dark_oak",
        base: 454,
        sapling_item: "zc:dark_oak_sapling",
        sapling_denom: 20,
        tint: LeavesTint::Biome,
        apple: true,
        is_flower: false,
        compost: 30,
        map_color: 7,
    },
    LeavesSpecies {
        name: "pale_oak",
        base: 482,
        sapling_item: "zc:pale_oak_sapling",
        sapling_denom: 20,
        tint: LeavesTint::None,
        apple: false,
        is_flower: false,
        compost: 30,
        map_color: 6,
    },
    LeavesSpecies {
        name: "mangrove",
        base: 510,
        sapling_item: "zc:mangrove_propagule",
        sapling_denom: 0,
        tint: LeavesTint::Biome,
        apple: false,
        is_flower: false,
        compost: 30,
        map_color: 28,
    },
    LeavesSpecies {
        name: "azalea",
        base: 538,
        sapling_item: "zc:azalea",
        sapling_denom: 20,
        tint: LeavesTint::None,
        apple: false,
        is_flower: false,
        compost: 30,
        map_color: 7,
    },
    LeavesSpecies {
        name: "flowering_azalea",
        base: 566,
        sapling_item: "zc:flowering_azalea",
        sapling_denom: 20,
        tint: LeavesTint::None,
        apple: false,
        is_flower: true,
        compost: 50,
        map_color: 7,
    },
];

/// `(species index, distance, persistent, waterlogged)` for any leaves.
#[must_use]
pub const fn leaves_props(id: BlockStateId) -> Option<(usize, u8, bool, bool)> {
    if let Some((d, p, w)) = oak_leaves_props(id) {
        return Some((0, d, p, w));
    }
    let mut i = 1;
    while i < LEAVES_SPECIES.len() {
        let base = LEAVES_SPECIES[i].base;
        if id.get() >= base && id.get() < base + 28 {
            let off = id.get() - base;
            return Some((i, (off / 4) as u8 + 1, off % 4 >= 2, off % 2 == 1));
        }
        i += 1;
    }
    None
}

/// True for any species leaves state.
#[must_use]
pub const fn is_leaves(id: BlockStateId) -> bool {
    leaves_props(id).is_some()
}

/// Leaves state for species/distance/persistent/waterlogged.
#[must_use]
pub const fn leaves_state(
    species: usize,
    distance: u8,
    persistent: bool,
    waterlogged: bool,
) -> Option<BlockStateId> {
    if species >= LEAVES_SPECIES.len() || distance == 0 || distance > 7 {
        return None;
    }
    if species == 0 {
        return oak_leaves_state(distance, persistent, waterlogged);
    }
    let off = (distance as u16 - 1) * 4 + (persistent as u16) * 2 + waterlogged as u16;
    Some(BlockStateId::new(LEAVES_SPECIES[species].base + off))
}

/// Species index for leaves, 0 when not leaves (const helper).
#[must_use]
pub const fn leaves_species_index(id: BlockStateId) -> usize {
    match leaves_props(id) {
        Some((sp, _, _, _)) => sp,
        None => 0,
    }
}

/// True when leaves take biome foliage tint.
#[must_use]
pub const fn leaves_tint(id: BlockStateId) -> LeavesTint {
    match leaves_props(id) {
        Some((sp, _, _, _)) => LEAVES_SPECIES[sp].tint,
        None => LeavesTint::None,
    }
}

/// True for any sapling state (186..=195, stage0 block then stage1 block).
#[must_use]
pub const fn is_sapling(id: BlockStateId) -> bool {
    matches!(id.get(), 186..=203)
}

/// Sapling growth stage 0/1, or `None` if not a sapling.
#[must_use]
pub const fn sapling_stage(id: BlockStateId) -> Option<u8> {
    match id.get() {
        186..=190 | 196..=199 => Some(0),
        191..=195 | 200..=203 => Some(1),
        _ => None,
    }
}

/// Stage-1 state for a stage-0 sapling.
#[must_use]
pub const fn sapling_stage1(id: BlockStateId) -> Option<BlockStateId> {
    match id.get() {
        186..=190 => Some(BlockStateId::new(id.get() + 5)),
        196..=199 => Some(BlockStateId::new(id.get() + 4)),
        _ => None,
    }
}

/// Soil a sapling can survive on (dirt tag subset present today;
/// farmland/mycelium/mud/moss join when those blocks land).
#[must_use]
pub const fn sapling_can_survive_on(id: BlockStateId) -> bool {
    matches!(
        id.get(),
        2 | 3 | 124 | 170 | 171 | 173 | 310 | 311 | 312 | 313 // dirt family + muddy roots + mud (plain roots excluded)
    )
}

/// Pale oak wood state for axis 0=x, 1=y, 2=z.
#[must_use]
pub const fn pale_oak_wood_state(axis: u8) -> Option<BlockStateId> {
    match axis {
        0 => Some(PALE_OAK_WOOD_AXIS_X),
        1 => Some(PALE_OAK_WOOD),
        2 => Some(PALE_OAK_WOOD_AXIS_Z),
        _ => None,
    }
}

/// True for any pale oak wood axis state.
#[must_use]
pub const fn is_pale_oak_wood(id: BlockStateId) -> bool {
    matches!(id.get(), 183..=185)
}

/// Command block kind: impulse (rising edge).
pub const COMMAND_KIND_IMPULSE: u8 = 0;
/// Command block kind: chain (fires after the block behind it).
pub const COMMAND_KIND_CHAIN: u8 = 1;
/// Command block kind: repeat (every tick while powered).
pub const COMMAND_KIND_REPEAT: u8 = 2;

/// Returns the command-block state for `kind`/`powered`/`facing`.
#[must_use]
pub const fn command_block_state(kind: u8, powered: bool, facing: u8) -> Option<BlockStateId> {
    if kind > 2 || facing > 5 {
        return None;
    }
    Some(BlockStateId::new(
        COMMAND_BLOCK_FIRST.get() + (kind as u16) * 12 + (powered as u16) * 6 + facing as u16,
    ))
}

/// Returns `true` for any command-block state.
#[must_use]
pub const fn is_command_block(id: BlockStateId) -> bool {
    id.get() >= COMMAND_BLOCK_FIRST.get() && id.get() < COMMAND_BLOCK_FIRST.get() + 36
}

/// Returns the kind (0 impulse, 1 chain, 2 repeat) of a command block.
#[must_use]
pub const fn command_block_kind(id: BlockStateId) -> Option<u8> {
    if is_command_block(id) {
        #[allow(clippy::cast_possible_truncation)]
        Some(((id.get() - COMMAND_BLOCK_FIRST.get()) / 12) as u8)
    } else {
        None
    }
}

/// Returns `true` when a command block's powered bit is set.
#[must_use]
pub const fn command_block_powered(id: BlockStateId) -> bool {
    is_command_block(id) && ((id.get() - COMMAND_BLOCK_FIRST.get()) % 12) >= 6
}

/// Returns the facing (0..=5) of a command block.
#[must_use]
pub const fn command_block_facing(id: BlockStateId) -> Option<u8> {
    if is_command_block(id) {
        #[allow(clippy::cast_possible_truncation)]
        Some(((id.get() - COMMAND_BLOCK_FIRST.get()) % 6) as u8)
    } else {
        None
    }
}

/// Returns the power level `0..=15` of a redstone wire state, or `None`
/// for any other state.
#[must_use]
pub const fn redstone_wire_power(id: BlockStateId) -> Option<u8> {
    let raw = id.get();
    if raw >= REDSTONE_WIRE_0.get() && raw <= REDSTONE_WIRE_15.get() {
        // raw - 36 fits u8 by the range check above.
        #[allow(clippy::cast_possible_truncation)]
        Some((raw - REDSTONE_WIRE_0.get()) as u8)
    } else {
        None
    }
}

/// Returns the redstone wire state for `power` (`0..=15`), or `None` above 15.
#[must_use]
pub const fn redstone_wire_state(power: u8) -> Option<BlockStateId> {
    if power <= 15 {
        Some(BlockStateId::new(REDSTONE_WIRE_0.get() + power as u16))
    } else {
        None
    }
}

/// Returns `true` for any redstone wire power state.
#[must_use]
pub const fn is_redstone_wire(id: BlockStateId) -> bool {
    redstone_wire_power(id).is_some()
}

/// Which fluid a builtin state belongs to. This is the discriminator the
/// R5 physics guide recorded as missing: consumers must use this instead of
/// comparing keys or hardcoding [`WATER`]/[`LAVA`] ids.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum FluidKind {
    /// Water: source [`WATER`] plus levels 7..=1.
    Water,
    /// Lava: source [`LAVA`] plus levels 3..=1.
    Lava,
}

/// Fluid level scale shared by both fluids: `8` is a source block,
/// `7..=1` are flowing strengths (higher = taller/stronger). Water decays
/// by 1 per horizontal cell, lava by 2, so lava flow states only exist at
/// levels 3, 2, 1 below the source.
pub const FLUID_SOURCE_LEVEL: u8 = 8;

/// Returns the fluid kind of a builtin state, or `None` for non-fluids and
/// for custom-registry states (which have no builtin fluid identity).
#[must_use]
pub const fn fluid_kind(id: BlockStateId) -> Option<FluidKind> {
    match id {
        WATER | WATER_LEVEL_7 | WATER_LEVEL_6 | WATER_LEVEL_5 | WATER_LEVEL_4 | WATER_LEVEL_3
        | WATER_LEVEL_2 | WATER_LEVEL_1 => Some(FluidKind::Water),
        LAVA | LAVA_LEVEL_3 | LAVA_LEVEL_2 | LAVA_LEVEL_1 => Some(FluidKind::Lava),
        _ => None,
    }
}

/// Returns the fluid level (`8` source, `7..=1` flowing) of a builtin
/// state, or `None` for non-fluids.
#[must_use]
pub const fn fluid_level(id: BlockStateId) -> Option<u8> {
    match id {
        WATER | LAVA => Some(FLUID_SOURCE_LEVEL),
        WATER_LEVEL_7 => Some(7),
        WATER_LEVEL_6 => Some(6),
        WATER_LEVEL_5 => Some(5),
        WATER_LEVEL_4 => Some(4),
        WATER_LEVEL_3 | LAVA_LEVEL_3 => Some(3),
        WATER_LEVEL_2 | LAVA_LEVEL_2 => Some(2),
        WATER_LEVEL_1 | LAVA_LEVEL_1 => Some(1),
        _ => None,
    }
}

/// Returns the builtin state for `kind` at `level`, or `None` when that
/// combination does not exist (level 0, level above 8, lava levels 4..=7).
#[must_use]
pub const fn fluid_state(kind: FluidKind, level: u8) -> Option<BlockStateId> {
    match (kind, level) {
        (FluidKind::Water, 8) => Some(WATER),
        (FluidKind::Water, 7) => Some(WATER_LEVEL_7),
        (FluidKind::Water, 6) => Some(WATER_LEVEL_6),
        (FluidKind::Water, 5) => Some(WATER_LEVEL_5),
        (FluidKind::Water, 4) => Some(WATER_LEVEL_4),
        (FluidKind::Water, 3) => Some(WATER_LEVEL_3),
        (FluidKind::Water, 2) => Some(WATER_LEVEL_2),
        (FluidKind::Water, 1) => Some(WATER_LEVEL_1),
        (FluidKind::Lava, 8) => Some(LAVA),
        (FluidKind::Lava, 3) => Some(LAVA_LEVEL_3),
        (FluidKind::Lava, 2) => Some(LAVA_LEVEL_2),
        (FluidKind::Lava, 1) => Some(LAVA_LEVEL_1),
        _ => None,
    }
}

/// True when `id` is a fluid source block (water or lava, level 8).
#[must_use]
pub const fn is_fluid_source(id: BlockStateId) -> bool {
    matches!(id, WATER | LAVA)
}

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
        props: BlockProps::DEFAULT,
    }
}

/// Non-full prop definition (wire, redstone torch, lever): no collision,
/// cutout layer, instant-break hardness.
/// Mangrove roots: cutout lattice, filterLight 1, but FULL cube
/// collision/targeting and redstone-conducting in Minecraft.
const fn roots_def(key: &'static str) -> BlockDef {
    BlockDef {
        key,
        hardness: 0.7,
        opacity: 1,
        emission: 0,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Cutout,
        shape: BlockShape::FullCube,
        tool: ToolTag::Axe,
        has_collision: true,
        props: BlockProps::DEFAULT,
    }
}

/// Cobweb: full-cube shape, no collision, cutout, slow zone
/// (movement slowdown deferred to physics medium query).
const fn cobweb_def() -> BlockDef {
    BlockDef {
        key: "zc:cobweb",
        hardness: 4.0,
        opacity: 1,
        emission: 0,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Cutout,
        shape: BlockShape::FullCube,
        tool: ToolTag::Shears,
        has_collision: false,
        props: BlockProps::DEFAULT,
    }
}

/// Cross plant with light emission (brown mushroom emits 1).
const fn plant_def(key: &'static str, emission: u8) -> BlockDef {
    let mut def = sapling_def(key);
    def.emission = emission;
    def
}

/// Farmland: 15/16 box via `NonFull` extents, opaque.
const fn farmland_def(key: &'static str) -> BlockDef {
    BlockDef {
        key,
        hardness: 0.6,
        opacity: 15,
        emission: 0,
        face_occlusion: face_mask::ALL,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::NonFull,
        tool: ToolTag::Shovel,
        has_collision: true,
        props: BlockProps::DEFAULT,
    }
}

/// Stained glass: cutout, no occlusion, no drop.
const fn glass_def(key: &'static str) -> BlockDef {
    BlockDef {
        key,
        hardness: 0.3,
        opacity: 0,
        emission: 0,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Cutout,
        shape: BlockShape::FullCube,
        tool: ToolTag::None,
        has_collision: true,
        props: BlockProps::DEFAULT,
    }
}

/// Opaque cube with light emission.
const fn emissive_cube(key: &'static str, hardness: f32, emission: u8) -> BlockDef {
    BlockDef {
        key,
        hardness,
        opacity: 15,
        emission,
        face_occlusion: face_mask::ALL,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::FullCube,
        tool: ToolTag::Pickaxe,
        has_collision: true,
        props: BlockProps::DEFAULT,
    }
}

/// Slab half (bottom or top).
const fn slab_def(key: &'static str, top: bool, hardness: f32, tool: ToolTag) -> BlockDef {
    BlockDef {
        key,
        opacity: 0,
        emission: 0,
        face_occlusion: if top {
            face_mask::POS_Y
        } else {
            face_mask::NEG_Y
        },
        render_layer: RenderLayer::Opaque,
        shape: if top {
            BlockShape::SlabTop
        } else {
            BlockShape::SlabBottom
        },
        has_collision: true,
        hardness,
        tool,
        props: BlockProps::DEFAULT,
    }
}

/// Non-full placeholder def (family registration; model/logic later).
const fn nonfull_def(key: &'static str, hardness: f32, tool: ToolTag) -> BlockDef {
    BlockDef {
        key,
        opacity: 0,
        emission: 0,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::NonFull,
        has_collision: true,
        hardness,
        tool,
        props: BlockProps::DEFAULT,
    }
}

/// Carpet: 1/16 thin `NonFull`, no collision handled by shape.
const fn carpet_def(key: &'static str) -> BlockDef {
    BlockDef {
        key,
        hardness: 0.1,
        opacity: 0,
        emission: 0,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::NonFull,
        tool: ToolTag::None,
        has_collision: false,
        props: BlockProps::DEFAULT,
    }
}

const fn sapling_def(key: &'static str) -> BlockDef {
    BlockDef {
        key,
        opacity: 0,
        emission: 0,
        face_occlusion: 0,
        render_layer: RenderLayer::Cutout,
        shape: BlockShape::Cross,
        has_collision: false,
        hardness: 0.0,
        tool: ToolTag::None,
        props: BlockProps::DEFAULT,
    }
}

const fn prop(key: &'static str, emission: u8) -> BlockDef {
    BlockDef {
        key,
        opacity: 0,
        emission,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Cutout,
        shape: BlockShape::NonFull,
        has_collision: false,
        hardness: 0.0,
        tool: ToolTag::None,
        props: BlockProps::DEFAULT,
    }
}

const fn leaves_def(key: &'static str) -> BlockDef {
    BlockDef {
        key,
        opacity: 1,
        emission: 0,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Cutout,
        shape: BlockShape::FullCube,
        has_collision: true,
        hardness: 0.2,
        tool: ToolTag::Hoe,
        props: BlockProps::DEFAULT,
    }
}

static BUILTIN_DEFS: [BlockDef; 1783] = [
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
        props: BlockProps::DEFAULT,
    },
    opaque_cube("zc:oak_planks", 2.0, ToolTag::Axe),
    BlockDef {
        key: "zc:glass",
        opacity: 0,
        emission: 0,
        face_occlusion: face_mask::NONE,
        // Java clear glass is alpha-tested cutout, not blended.
        render_layer: RenderLayer::Cutout,
        shape: BlockShape::FullCube,
        has_collision: true,
        hardness: 0.3,
        tool: ToolTag::None,
        props: BlockProps::DEFAULT,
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
        props: BlockProps::DEFAULT,
    },
    BlockDef {
        key: "zc:lava",
        opacity: 1,
        emission: 15,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Fluid,
        shape: BlockShape::Empty,
        has_collision: false,
        hardness: 100.0,
        tool: ToolTag::None,
        props: BlockProps::DEFAULT,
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
        props: BlockProps::DEFAULT,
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
        props: BlockProps::DEFAULT,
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
        props: BlockProps::DEFAULT,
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
        props: BlockProps::DEFAULT,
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
        props: BlockProps::DEFAULT,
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
        props: BlockProps::DEFAULT,
    },
    water_flow("zc:water_level_7"),
    water_flow("zc:water_level_6"),
    water_flow("zc:water_level_5"),
    water_flow("zc:water_level_4"),
    water_flow("zc:water_level_3"),
    water_flow("zc:water_level_2"),
    water_flow("zc:water_level_1"),
    lava_flow("zc:lava_level_3"),
    lava_flow("zc:lava_level_2"),
    lava_flow("zc:lava_level_1"),
    // 35 zc:obsidian — formed when water meets a lava source (R6a owner fix).
    BlockDef {
        key: "zc:obsidian",
        opacity: 15,
        emission: 0,
        face_occlusion: face_mask::ALL,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::FullCube,
        has_collision: true,
        hardness: 50.0,
        tool: ToolTag::Pickaxe,
        props: BlockProps::DEFAULT,
    },
    // 36..=51 redstone wire power 0..=15 (R6b).
    prop("zc:redstone_wire_0", 0),
    prop("zc:redstone_wire_1", 0),
    prop("zc:redstone_wire_2", 0),
    prop("zc:redstone_wire_3", 0),
    prop("zc:redstone_wire_4", 0),
    prop("zc:redstone_wire_5", 0),
    prop("zc:redstone_wire_6", 0),
    prop("zc:redstone_wire_7", 0),
    prop("zc:redstone_wire_8", 0),
    prop("zc:redstone_wire_9", 0),
    prop("zc:redstone_wire_10", 0),
    prop("zc:redstone_wire_11", 0),
    prop("zc:redstone_wire_12", 0),
    prop("zc:redstone_wire_13", 0),
    prop("zc:redstone_wire_14", 0),
    prop("zc:redstone_wire_15", 0),
    // 52/53 redstone torch lit (emission 7) / unlit.
    prop("zc:redstone_torch", 7),
    prop("zc:redstone_torch_off", 0),
    // 54/55 lever off / on.
    prop("zc:lever_off", 0),
    prop("zc:lever_on", 0),
    // 56/57 TNT and primed TNT.
    opaque_cube("zc:tnt", 0.0, ToolTag::None),
    opaque_cube("zc:tnt_primed", 0.0, ToolTag::None),
    // 58..=81 piston bases (normal/sticky x retracted/extended x 6 facings).
    opaque_cube("zc:piston_up", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_down", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_south", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_north", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_east", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_west", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_extended_up", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_extended_down", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_extended_south", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_extended_north", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_extended_east", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_extended_west", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sticky_piston_up", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sticky_piston_down", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sticky_piston_south", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sticky_piston_north", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sticky_piston_east", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sticky_piston_west", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sticky_piston_extended_up", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sticky_piston_extended_down", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sticky_piston_extended_south", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sticky_piston_extended_north", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sticky_piston_extended_east", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sticky_piston_extended_west", 1.5, ToolTag::Pickaxe),
    // 82..=87 piston heads by facing.
    opaque_cube("zc:piston_head_up", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_head_down", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_head_south", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_head_north", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_head_east", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:piston_head_west", 1.5, ToolTag::Pickaxe),
    // 88..=123 command blocks: kind (impulse/chain/repeat) x powered x facing.
    // command_block by facing.
    opaque_cube("zc:command_block_up", -1.0, ToolTag::None),
    opaque_cube("zc:command_block_down", -1.0, ToolTag::None),
    opaque_cube("zc:command_block_south", -1.0, ToolTag::None),
    opaque_cube("zc:command_block_north", -1.0, ToolTag::None),
    opaque_cube("zc:command_block_east", -1.0, ToolTag::None),
    opaque_cube("zc:command_block_west", -1.0, ToolTag::None),
    // command_block_powered by facing.
    opaque_cube("zc:command_block_up_powered", -1.0, ToolTag::None),
    opaque_cube("zc:command_block_down_powered", -1.0, ToolTag::None),
    opaque_cube("zc:command_block_south_powered", -1.0, ToolTag::None),
    opaque_cube("zc:command_block_north_powered", -1.0, ToolTag::None),
    opaque_cube("zc:command_block_east_powered", -1.0, ToolTag::None),
    opaque_cube("zc:command_block_west_powered", -1.0, ToolTag::None),
    // chain_command_block by facing.
    opaque_cube("zc:chain_command_block_up", -1.0, ToolTag::None),
    opaque_cube("zc:chain_command_block_down", -1.0, ToolTag::None),
    opaque_cube("zc:chain_command_block_south", -1.0, ToolTag::None),
    opaque_cube("zc:chain_command_block_north", -1.0, ToolTag::None),
    opaque_cube("zc:chain_command_block_east", -1.0, ToolTag::None),
    opaque_cube("zc:chain_command_block_west", -1.0, ToolTag::None),
    // chain_command_block_powered by facing.
    opaque_cube("zc:chain_command_block_up_powered", -1.0, ToolTag::None),
    opaque_cube("zc:chain_command_block_down_powered", -1.0, ToolTag::None),
    opaque_cube("zc:chain_command_block_south_powered", -1.0, ToolTag::None),
    opaque_cube("zc:chain_command_block_north_powered", -1.0, ToolTag::None),
    opaque_cube("zc:chain_command_block_east_powered", -1.0, ToolTag::None),
    opaque_cube("zc:chain_command_block_west_powered", -1.0, ToolTag::None),
    // repeating_command_block by facing.
    opaque_cube("zc:repeating_command_block_up", -1.0, ToolTag::None),
    opaque_cube("zc:repeating_command_block_down", -1.0, ToolTag::None),
    opaque_cube("zc:repeating_command_block_south", -1.0, ToolTag::None),
    opaque_cube("zc:repeating_command_block_north", -1.0, ToolTag::None),
    opaque_cube("zc:repeating_command_block_east", -1.0, ToolTag::None),
    opaque_cube("zc:repeating_command_block_west", -1.0, ToolTag::None),
    // repeating_command_block_powered by facing.
    opaque_cube("zc:repeating_command_block_up_powered", -1.0, ToolTag::None),
    opaque_cube(
        "zc:repeating_command_block_down_powered",
        -1.0,
        ToolTag::None,
    ),
    opaque_cube(
        "zc:repeating_command_block_south_powered",
        -1.0,
        ToolTag::None,
    ),
    opaque_cube(
        "zc:repeating_command_block_north_powered",
        -1.0,
        ToolTag::None,
    ),
    opaque_cube(
        "zc:repeating_command_block_east_powered",
        -1.0,
        ToolTag::None,
    ),
    opaque_cube(
        "zc:repeating_command_block_west_powered",
        -1.0,
        ToolTag::None,
    ),
    // 124 grass_block snowy=true (append-only; ids never renumber).
    opaque_cube("zc:grass_block_snowy", 0.6, ToolTag::Shovel),
    // 125..=135 oak log family axis/stripped/wood (append-only).
    opaque_cube("zc:oak_log_axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:oak_log_axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_oak_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_oak_log_axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_oak_log_axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:oak_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:oak_wood_axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:oak_wood_axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_oak_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_oak_wood_axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_oak_wood_axis_z", 2.0, ToolTag::Axe),
    // 136..=162 oak leaves distance/persistent/waterlogged (legacy 9 = d7.p0.w0).
    leaves_def("zc:oak_leaves/d1.p0.w0"),
    leaves_def("zc:oak_leaves/d1.p0.w1"),
    leaves_def("zc:oak_leaves/d1.p1.w0"),
    leaves_def("zc:oak_leaves/d1.p1.w1"),
    leaves_def("zc:oak_leaves/d2.p0.w0"),
    leaves_def("zc:oak_leaves/d2.p0.w1"),
    leaves_def("zc:oak_leaves/d2.p1.w0"),
    leaves_def("zc:oak_leaves/d2.p1.w1"),
    leaves_def("zc:oak_leaves/d3.p0.w0"),
    leaves_def("zc:oak_leaves/d3.p0.w1"),
    leaves_def("zc:oak_leaves/d3.p1.w0"),
    leaves_def("zc:oak_leaves/d3.p1.w1"),
    leaves_def("zc:oak_leaves/d4.p0.w0"),
    leaves_def("zc:oak_leaves/d4.p0.w1"),
    leaves_def("zc:oak_leaves/d4.p1.w0"),
    leaves_def("zc:oak_leaves/d4.p1.w1"),
    leaves_def("zc:oak_leaves/d5.p0.w0"),
    leaves_def("zc:oak_leaves/d5.p0.w1"),
    leaves_def("zc:oak_leaves/d5.p1.w0"),
    leaves_def("zc:oak_leaves/d5.p1.w1"),
    leaves_def("zc:oak_leaves/d6.p0.w0"),
    leaves_def("zc:oak_leaves/d6.p0.w1"),
    leaves_def("zc:oak_leaves/d6.p1.w0"),
    leaves_def("zc:oak_leaves/d6.p1.w1"),
    leaves_def("zc:oak_leaves/d7.p0.w1"),
    leaves_def("zc:oak_leaves/d7.p1.w0"),
    leaves_def("zc:oak_leaves/d7.p1.w1"),
    // 163 crafting table.
    opaque_cube("zc:crafting_table", 2.5, ToolTag::Axe),
    opaque_cube("zc:granite", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:polished_granite", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:diorite", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:polished_diorite", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:andesite", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:polished_andesite", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:coarse_dirt", 0.5, ToolTag::Shovel),
    opaque_cube("zc:podzol", 0.5, ToolTag::Shovel),
    opaque_cube("zc:spruce_planks", 2.0, ToolTag::Axe),
    opaque_cube("zc:podzol_snowy", 0.5, ToolTag::Shovel),
    opaque_cube("zc:birch_planks", 2.0, ToolTag::Axe),
    opaque_cube("zc:jungle_planks", 2.0, ToolTag::Axe),
    opaque_cube("zc:acacia_planks", 2.0, ToolTag::Axe),
    opaque_cube("zc:cherry_planks", 2.0, ToolTag::Axe),
    opaque_cube("zc:dark_oak_planks", 2.0, ToolTag::Axe),
    opaque_cube("zc:pale_oak_planks", 2.0, ToolTag::Axe),
    opaque_cube("zc:mangrove_planks", 2.0, ToolTag::Axe),
    opaque_cube("zc:bamboo_planks", 2.0, ToolTag::Axe),
    opaque_cube("zc:bamboo_mosaic", 2.0, ToolTag::Axe),
    opaque_cube("zc:pale_oak_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:pale_oak_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:pale_oak_wood/axis_z", 2.0, ToolTag::Axe),
    sapling_def("zc:oak_sapling"),
    sapling_def("zc:spruce_sapling"),
    sapling_def("zc:birch_sapling"),
    sapling_def("zc:jungle_sapling"),
    sapling_def("zc:acacia_sapling"),
    sapling_def("zc:oak_sapling/stage1"),
    sapling_def("zc:spruce_sapling/stage1"),
    sapling_def("zc:birch_sapling/stage1"),
    sapling_def("zc:jungle_sapling/stage1"),
    sapling_def("zc:acacia_sapling/stage1"),
    sapling_def("zc:cherry_sapling"),
    sapling_def("zc:dark_oak_sapling"),
    sapling_def("zc:pale_oak_sapling"),
    sapling_def("zc:mangrove_propagule"),
    sapling_def("zc:cherry_sapling/stage1"),
    sapling_def("zc:dark_oak_sapling/stage1"),
    sapling_def("zc:pale_oak_sapling/stage1"),
    sapling_def("zc:mangrove_propagule/stage1"),
    opaque_cube("zc:red_sand", 0.5, ToolTag::Shovel),
    opaque_cube("zc:deepslate_gold_ore", 4.5, ToolTag::Pickaxe),
    opaque_cube("zc:deepslate_iron_ore", 4.5, ToolTag::Pickaxe),
    opaque_cube("zc:deepslate_coal_ore", 4.5, ToolTag::Pickaxe),
    opaque_cube("zc:nether_gold_ore", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:spruce_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:spruce_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:spruce_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_spruce_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_spruce_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_spruce_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:spruce_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:spruce_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:spruce_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_spruce_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_spruce_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_spruce_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:birch_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:birch_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:birch_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_birch_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_birch_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_birch_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:birch_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:birch_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:birch_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_birch_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_birch_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_birch_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:jungle_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:jungle_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:jungle_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_jungle_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_jungle_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_jungle_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:jungle_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:jungle_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:jungle_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_jungle_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_jungle_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_jungle_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:acacia_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:acacia_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:acacia_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_acacia_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_acacia_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_acacia_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:acacia_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:acacia_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:acacia_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_acacia_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_acacia_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_acacia_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:cherry_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:cherry_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:cherry_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_cherry_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_cherry_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_cherry_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:cherry_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:cherry_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:cherry_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_cherry_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_cherry_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_cherry_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:dark_oak_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:dark_oak_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:dark_oak_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_dark_oak_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_dark_oak_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_dark_oak_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:dark_oak_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:dark_oak_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:dark_oak_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_dark_oak_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_dark_oak_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_dark_oak_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:mangrove_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:mangrove_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:mangrove_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_mangrove_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_mangrove_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_mangrove_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:mangrove_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:mangrove_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:mangrove_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_mangrove_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_mangrove_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_mangrove_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:pale_oak_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:pale_oak_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:pale_oak_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_pale_oak_log", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_pale_oak_log/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_pale_oak_log/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_pale_oak_wood", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_pale_oak_wood/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_pale_oak_wood/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:bamboo_block", 2.0, ToolTag::Axe),
    opaque_cube("zc:bamboo_block/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:bamboo_block/axis_z", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_bamboo_block", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_bamboo_block/axis_x", 2.0, ToolTag::Axe),
    opaque_cube("zc:stripped_bamboo_block/axis_z", 2.0, ToolTag::Axe),
    roots_def("zc:mangrove_roots"),
    roots_def("zc:mangrove_roots/waterlogged"),
    opaque_cube("zc:muddy_mangrove_roots", 0.7, ToolTag::Shovel),
    opaque_cube("zc:muddy_mangrove_roots/axis_x", 0.7, ToolTag::Shovel),
    opaque_cube("zc:muddy_mangrove_roots/axis_z", 0.7, ToolTag::Shovel),
    opaque_cube("zc:mud", 0.5, ToolTag::Shovel),
    leaves_def("zc:spruce_leaves/d1.p0.w0"),
    leaves_def("zc:spruce_leaves/d1.p0.w1"),
    leaves_def("zc:spruce_leaves/d1.p1.w0"),
    leaves_def("zc:spruce_leaves/d1.p1.w1"),
    leaves_def("zc:spruce_leaves/d2.p0.w0"),
    leaves_def("zc:spruce_leaves/d2.p0.w1"),
    leaves_def("zc:spruce_leaves/d2.p1.w0"),
    leaves_def("zc:spruce_leaves/d2.p1.w1"),
    leaves_def("zc:spruce_leaves/d3.p0.w0"),
    leaves_def("zc:spruce_leaves/d3.p0.w1"),
    leaves_def("zc:spruce_leaves/d3.p1.w0"),
    leaves_def("zc:spruce_leaves/d3.p1.w1"),
    leaves_def("zc:spruce_leaves/d4.p0.w0"),
    leaves_def("zc:spruce_leaves/d4.p0.w1"),
    leaves_def("zc:spruce_leaves/d4.p1.w0"),
    leaves_def("zc:spruce_leaves/d4.p1.w1"),
    leaves_def("zc:spruce_leaves/d5.p0.w0"),
    leaves_def("zc:spruce_leaves/d5.p0.w1"),
    leaves_def("zc:spruce_leaves/d5.p1.w0"),
    leaves_def("zc:spruce_leaves/d5.p1.w1"),
    leaves_def("zc:spruce_leaves/d6.p0.w0"),
    leaves_def("zc:spruce_leaves/d6.p0.w1"),
    leaves_def("zc:spruce_leaves/d6.p1.w0"),
    leaves_def("zc:spruce_leaves/d6.p1.w1"),
    leaves_def("zc:spruce_leaves/d7.p0.w0"),
    leaves_def("zc:spruce_leaves/d7.p0.w1"),
    leaves_def("zc:spruce_leaves/d7.p1.w0"),
    leaves_def("zc:spruce_leaves/d7.p1.w1"),
    leaves_def("zc:birch_leaves/d1.p0.w0"),
    leaves_def("zc:birch_leaves/d1.p0.w1"),
    leaves_def("zc:birch_leaves/d1.p1.w0"),
    leaves_def("zc:birch_leaves/d1.p1.w1"),
    leaves_def("zc:birch_leaves/d2.p0.w0"),
    leaves_def("zc:birch_leaves/d2.p0.w1"),
    leaves_def("zc:birch_leaves/d2.p1.w0"),
    leaves_def("zc:birch_leaves/d2.p1.w1"),
    leaves_def("zc:birch_leaves/d3.p0.w0"),
    leaves_def("zc:birch_leaves/d3.p0.w1"),
    leaves_def("zc:birch_leaves/d3.p1.w0"),
    leaves_def("zc:birch_leaves/d3.p1.w1"),
    leaves_def("zc:birch_leaves/d4.p0.w0"),
    leaves_def("zc:birch_leaves/d4.p0.w1"),
    leaves_def("zc:birch_leaves/d4.p1.w0"),
    leaves_def("zc:birch_leaves/d4.p1.w1"),
    leaves_def("zc:birch_leaves/d5.p0.w0"),
    leaves_def("zc:birch_leaves/d5.p0.w1"),
    leaves_def("zc:birch_leaves/d5.p1.w0"),
    leaves_def("zc:birch_leaves/d5.p1.w1"),
    leaves_def("zc:birch_leaves/d6.p0.w0"),
    leaves_def("zc:birch_leaves/d6.p0.w1"),
    leaves_def("zc:birch_leaves/d6.p1.w0"),
    leaves_def("zc:birch_leaves/d6.p1.w1"),
    leaves_def("zc:birch_leaves/d7.p0.w0"),
    leaves_def("zc:birch_leaves/d7.p0.w1"),
    leaves_def("zc:birch_leaves/d7.p1.w0"),
    leaves_def("zc:birch_leaves/d7.p1.w1"),
    leaves_def("zc:jungle_leaves/d1.p0.w0"),
    leaves_def("zc:jungle_leaves/d1.p0.w1"),
    leaves_def("zc:jungle_leaves/d1.p1.w0"),
    leaves_def("zc:jungle_leaves/d1.p1.w1"),
    leaves_def("zc:jungle_leaves/d2.p0.w0"),
    leaves_def("zc:jungle_leaves/d2.p0.w1"),
    leaves_def("zc:jungle_leaves/d2.p1.w0"),
    leaves_def("zc:jungle_leaves/d2.p1.w1"),
    leaves_def("zc:jungle_leaves/d3.p0.w0"),
    leaves_def("zc:jungle_leaves/d3.p0.w1"),
    leaves_def("zc:jungle_leaves/d3.p1.w0"),
    leaves_def("zc:jungle_leaves/d3.p1.w1"),
    leaves_def("zc:jungle_leaves/d4.p0.w0"),
    leaves_def("zc:jungle_leaves/d4.p0.w1"),
    leaves_def("zc:jungle_leaves/d4.p1.w0"),
    leaves_def("zc:jungle_leaves/d4.p1.w1"),
    leaves_def("zc:jungle_leaves/d5.p0.w0"),
    leaves_def("zc:jungle_leaves/d5.p0.w1"),
    leaves_def("zc:jungle_leaves/d5.p1.w0"),
    leaves_def("zc:jungle_leaves/d5.p1.w1"),
    leaves_def("zc:jungle_leaves/d6.p0.w0"),
    leaves_def("zc:jungle_leaves/d6.p0.w1"),
    leaves_def("zc:jungle_leaves/d6.p1.w0"),
    leaves_def("zc:jungle_leaves/d6.p1.w1"),
    leaves_def("zc:jungle_leaves/d7.p0.w0"),
    leaves_def("zc:jungle_leaves/d7.p0.w1"),
    leaves_def("zc:jungle_leaves/d7.p1.w0"),
    leaves_def("zc:jungle_leaves/d7.p1.w1"),
    leaves_def("zc:acacia_leaves/d1.p0.w0"),
    leaves_def("zc:acacia_leaves/d1.p0.w1"),
    leaves_def("zc:acacia_leaves/d1.p1.w0"),
    leaves_def("zc:acacia_leaves/d1.p1.w1"),
    leaves_def("zc:acacia_leaves/d2.p0.w0"),
    leaves_def("zc:acacia_leaves/d2.p0.w1"),
    leaves_def("zc:acacia_leaves/d2.p1.w0"),
    leaves_def("zc:acacia_leaves/d2.p1.w1"),
    leaves_def("zc:acacia_leaves/d3.p0.w0"),
    leaves_def("zc:acacia_leaves/d3.p0.w1"),
    leaves_def("zc:acacia_leaves/d3.p1.w0"),
    leaves_def("zc:acacia_leaves/d3.p1.w1"),
    leaves_def("zc:acacia_leaves/d4.p0.w0"),
    leaves_def("zc:acacia_leaves/d4.p0.w1"),
    leaves_def("zc:acacia_leaves/d4.p1.w0"),
    leaves_def("zc:acacia_leaves/d4.p1.w1"),
    leaves_def("zc:acacia_leaves/d5.p0.w0"),
    leaves_def("zc:acacia_leaves/d5.p0.w1"),
    leaves_def("zc:acacia_leaves/d5.p1.w0"),
    leaves_def("zc:acacia_leaves/d5.p1.w1"),
    leaves_def("zc:acacia_leaves/d6.p0.w0"),
    leaves_def("zc:acacia_leaves/d6.p0.w1"),
    leaves_def("zc:acacia_leaves/d6.p1.w0"),
    leaves_def("zc:acacia_leaves/d6.p1.w1"),
    leaves_def("zc:acacia_leaves/d7.p0.w0"),
    leaves_def("zc:acacia_leaves/d7.p0.w1"),
    leaves_def("zc:acacia_leaves/d7.p1.w0"),
    leaves_def("zc:acacia_leaves/d7.p1.w1"),
    leaves_def("zc:cherry_leaves/d1.p0.w0"),
    leaves_def("zc:cherry_leaves/d1.p0.w1"),
    leaves_def("zc:cherry_leaves/d1.p1.w0"),
    leaves_def("zc:cherry_leaves/d1.p1.w1"),
    leaves_def("zc:cherry_leaves/d2.p0.w0"),
    leaves_def("zc:cherry_leaves/d2.p0.w1"),
    leaves_def("zc:cherry_leaves/d2.p1.w0"),
    leaves_def("zc:cherry_leaves/d2.p1.w1"),
    leaves_def("zc:cherry_leaves/d3.p0.w0"),
    leaves_def("zc:cherry_leaves/d3.p0.w1"),
    leaves_def("zc:cherry_leaves/d3.p1.w0"),
    leaves_def("zc:cherry_leaves/d3.p1.w1"),
    leaves_def("zc:cherry_leaves/d4.p0.w0"),
    leaves_def("zc:cherry_leaves/d4.p0.w1"),
    leaves_def("zc:cherry_leaves/d4.p1.w0"),
    leaves_def("zc:cherry_leaves/d4.p1.w1"),
    leaves_def("zc:cherry_leaves/d5.p0.w0"),
    leaves_def("zc:cherry_leaves/d5.p0.w1"),
    leaves_def("zc:cherry_leaves/d5.p1.w0"),
    leaves_def("zc:cherry_leaves/d5.p1.w1"),
    leaves_def("zc:cherry_leaves/d6.p0.w0"),
    leaves_def("zc:cherry_leaves/d6.p0.w1"),
    leaves_def("zc:cherry_leaves/d6.p1.w0"),
    leaves_def("zc:cherry_leaves/d6.p1.w1"),
    leaves_def("zc:cherry_leaves/d7.p0.w0"),
    leaves_def("zc:cherry_leaves/d7.p0.w1"),
    leaves_def("zc:cherry_leaves/d7.p1.w0"),
    leaves_def("zc:cherry_leaves/d7.p1.w1"),
    leaves_def("zc:dark_oak_leaves/d1.p0.w0"),
    leaves_def("zc:dark_oak_leaves/d1.p0.w1"),
    leaves_def("zc:dark_oak_leaves/d1.p1.w0"),
    leaves_def("zc:dark_oak_leaves/d1.p1.w1"),
    leaves_def("zc:dark_oak_leaves/d2.p0.w0"),
    leaves_def("zc:dark_oak_leaves/d2.p0.w1"),
    leaves_def("zc:dark_oak_leaves/d2.p1.w0"),
    leaves_def("zc:dark_oak_leaves/d2.p1.w1"),
    leaves_def("zc:dark_oak_leaves/d3.p0.w0"),
    leaves_def("zc:dark_oak_leaves/d3.p0.w1"),
    leaves_def("zc:dark_oak_leaves/d3.p1.w0"),
    leaves_def("zc:dark_oak_leaves/d3.p1.w1"),
    leaves_def("zc:dark_oak_leaves/d4.p0.w0"),
    leaves_def("zc:dark_oak_leaves/d4.p0.w1"),
    leaves_def("zc:dark_oak_leaves/d4.p1.w0"),
    leaves_def("zc:dark_oak_leaves/d4.p1.w1"),
    leaves_def("zc:dark_oak_leaves/d5.p0.w0"),
    leaves_def("zc:dark_oak_leaves/d5.p0.w1"),
    leaves_def("zc:dark_oak_leaves/d5.p1.w0"),
    leaves_def("zc:dark_oak_leaves/d5.p1.w1"),
    leaves_def("zc:dark_oak_leaves/d6.p0.w0"),
    leaves_def("zc:dark_oak_leaves/d6.p0.w1"),
    leaves_def("zc:dark_oak_leaves/d6.p1.w0"),
    leaves_def("zc:dark_oak_leaves/d6.p1.w1"),
    leaves_def("zc:dark_oak_leaves/d7.p0.w0"),
    leaves_def("zc:dark_oak_leaves/d7.p0.w1"),
    leaves_def("zc:dark_oak_leaves/d7.p1.w0"),
    leaves_def("zc:dark_oak_leaves/d7.p1.w1"),
    leaves_def("zc:pale_oak_leaves/d1.p0.w0"),
    leaves_def("zc:pale_oak_leaves/d1.p0.w1"),
    leaves_def("zc:pale_oak_leaves/d1.p1.w0"),
    leaves_def("zc:pale_oak_leaves/d1.p1.w1"),
    leaves_def("zc:pale_oak_leaves/d2.p0.w0"),
    leaves_def("zc:pale_oak_leaves/d2.p0.w1"),
    leaves_def("zc:pale_oak_leaves/d2.p1.w0"),
    leaves_def("zc:pale_oak_leaves/d2.p1.w1"),
    leaves_def("zc:pale_oak_leaves/d3.p0.w0"),
    leaves_def("zc:pale_oak_leaves/d3.p0.w1"),
    leaves_def("zc:pale_oak_leaves/d3.p1.w0"),
    leaves_def("zc:pale_oak_leaves/d3.p1.w1"),
    leaves_def("zc:pale_oak_leaves/d4.p0.w0"),
    leaves_def("zc:pale_oak_leaves/d4.p0.w1"),
    leaves_def("zc:pale_oak_leaves/d4.p1.w0"),
    leaves_def("zc:pale_oak_leaves/d4.p1.w1"),
    leaves_def("zc:pale_oak_leaves/d5.p0.w0"),
    leaves_def("zc:pale_oak_leaves/d5.p0.w1"),
    leaves_def("zc:pale_oak_leaves/d5.p1.w0"),
    leaves_def("zc:pale_oak_leaves/d5.p1.w1"),
    leaves_def("zc:pale_oak_leaves/d6.p0.w0"),
    leaves_def("zc:pale_oak_leaves/d6.p0.w1"),
    leaves_def("zc:pale_oak_leaves/d6.p1.w0"),
    leaves_def("zc:pale_oak_leaves/d6.p1.w1"),
    leaves_def("zc:pale_oak_leaves/d7.p0.w0"),
    leaves_def("zc:pale_oak_leaves/d7.p0.w1"),
    leaves_def("zc:pale_oak_leaves/d7.p1.w0"),
    leaves_def("zc:pale_oak_leaves/d7.p1.w1"),
    leaves_def("zc:mangrove_leaves/d1.p0.w0"),
    leaves_def("zc:mangrove_leaves/d1.p0.w1"),
    leaves_def("zc:mangrove_leaves/d1.p1.w0"),
    leaves_def("zc:mangrove_leaves/d1.p1.w1"),
    leaves_def("zc:mangrove_leaves/d2.p0.w0"),
    leaves_def("zc:mangrove_leaves/d2.p0.w1"),
    leaves_def("zc:mangrove_leaves/d2.p1.w0"),
    leaves_def("zc:mangrove_leaves/d2.p1.w1"),
    leaves_def("zc:mangrove_leaves/d3.p0.w0"),
    leaves_def("zc:mangrove_leaves/d3.p0.w1"),
    leaves_def("zc:mangrove_leaves/d3.p1.w0"),
    leaves_def("zc:mangrove_leaves/d3.p1.w1"),
    leaves_def("zc:mangrove_leaves/d4.p0.w0"),
    leaves_def("zc:mangrove_leaves/d4.p0.w1"),
    leaves_def("zc:mangrove_leaves/d4.p1.w0"),
    leaves_def("zc:mangrove_leaves/d4.p1.w1"),
    leaves_def("zc:mangrove_leaves/d5.p0.w0"),
    leaves_def("zc:mangrove_leaves/d5.p0.w1"),
    leaves_def("zc:mangrove_leaves/d5.p1.w0"),
    leaves_def("zc:mangrove_leaves/d5.p1.w1"),
    leaves_def("zc:mangrove_leaves/d6.p0.w0"),
    leaves_def("zc:mangrove_leaves/d6.p0.w1"),
    leaves_def("zc:mangrove_leaves/d6.p1.w0"),
    leaves_def("zc:mangrove_leaves/d6.p1.w1"),
    leaves_def("zc:mangrove_leaves/d7.p0.w0"),
    leaves_def("zc:mangrove_leaves/d7.p0.w1"),
    leaves_def("zc:mangrove_leaves/d7.p1.w0"),
    leaves_def("zc:mangrove_leaves/d7.p1.w1"),
    leaves_def("zc:azalea_leaves/d1.p0.w0"),
    leaves_def("zc:azalea_leaves/d1.p0.w1"),
    leaves_def("zc:azalea_leaves/d1.p1.w0"),
    leaves_def("zc:azalea_leaves/d1.p1.w1"),
    leaves_def("zc:azalea_leaves/d2.p0.w0"),
    leaves_def("zc:azalea_leaves/d2.p0.w1"),
    leaves_def("zc:azalea_leaves/d2.p1.w0"),
    leaves_def("zc:azalea_leaves/d2.p1.w1"),
    leaves_def("zc:azalea_leaves/d3.p0.w0"),
    leaves_def("zc:azalea_leaves/d3.p0.w1"),
    leaves_def("zc:azalea_leaves/d3.p1.w0"),
    leaves_def("zc:azalea_leaves/d3.p1.w1"),
    leaves_def("zc:azalea_leaves/d4.p0.w0"),
    leaves_def("zc:azalea_leaves/d4.p0.w1"),
    leaves_def("zc:azalea_leaves/d4.p1.w0"),
    leaves_def("zc:azalea_leaves/d4.p1.w1"),
    leaves_def("zc:azalea_leaves/d5.p0.w0"),
    leaves_def("zc:azalea_leaves/d5.p0.w1"),
    leaves_def("zc:azalea_leaves/d5.p1.w0"),
    leaves_def("zc:azalea_leaves/d5.p1.w1"),
    leaves_def("zc:azalea_leaves/d6.p0.w0"),
    leaves_def("zc:azalea_leaves/d6.p0.w1"),
    leaves_def("zc:azalea_leaves/d6.p1.w0"),
    leaves_def("zc:azalea_leaves/d6.p1.w1"),
    leaves_def("zc:azalea_leaves/d7.p0.w0"),
    leaves_def("zc:azalea_leaves/d7.p0.w1"),
    leaves_def("zc:azalea_leaves/d7.p1.w0"),
    leaves_def("zc:azalea_leaves/d7.p1.w1"),
    leaves_def("zc:flowering_azalea_leaves/d1.p0.w0"),
    leaves_def("zc:flowering_azalea_leaves/d1.p0.w1"),
    leaves_def("zc:flowering_azalea_leaves/d1.p1.w0"),
    leaves_def("zc:flowering_azalea_leaves/d1.p1.w1"),
    leaves_def("zc:flowering_azalea_leaves/d2.p0.w0"),
    leaves_def("zc:flowering_azalea_leaves/d2.p0.w1"),
    leaves_def("zc:flowering_azalea_leaves/d2.p1.w0"),
    leaves_def("zc:flowering_azalea_leaves/d2.p1.w1"),
    leaves_def("zc:flowering_azalea_leaves/d3.p0.w0"),
    leaves_def("zc:flowering_azalea_leaves/d3.p0.w1"),
    leaves_def("zc:flowering_azalea_leaves/d3.p1.w0"),
    leaves_def("zc:flowering_azalea_leaves/d3.p1.w1"),
    leaves_def("zc:flowering_azalea_leaves/d4.p0.w0"),
    leaves_def("zc:flowering_azalea_leaves/d4.p0.w1"),
    leaves_def("zc:flowering_azalea_leaves/d4.p1.w0"),
    leaves_def("zc:flowering_azalea_leaves/d4.p1.w1"),
    leaves_def("zc:flowering_azalea_leaves/d5.p0.w0"),
    leaves_def("zc:flowering_azalea_leaves/d5.p0.w1"),
    leaves_def("zc:flowering_azalea_leaves/d5.p1.w0"),
    leaves_def("zc:flowering_azalea_leaves/d5.p1.w1"),
    leaves_def("zc:flowering_azalea_leaves/d6.p0.w0"),
    leaves_def("zc:flowering_azalea_leaves/d6.p0.w1"),
    leaves_def("zc:flowering_azalea_leaves/d6.p1.w0"),
    leaves_def("zc:flowering_azalea_leaves/d6.p1.w1"),
    leaves_def("zc:flowering_azalea_leaves/d7.p0.w0"),
    leaves_def("zc:flowering_azalea_leaves/d7.p0.w1"),
    leaves_def("zc:flowering_azalea_leaves/d7.p1.w0"),
    leaves_def("zc:flowering_azalea_leaves/d7.p1.w1"),
    opaque_cube("zc:sponge", 0.6, ToolTag::Hoe),
    opaque_cube("zc:wet_sponge", 0.6, ToolTag::Hoe),
    opaque_cube("zc:lapis_ore", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:deepslate_lapis_ore", 4.5, ToolTag::Pickaxe),
    opaque_cube("zc:lapis_block", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:sandstone", 0.8, ToolTag::Pickaxe),
    opaque_cube("zc:chiseled_sandstone", 0.8, ToolTag::Pickaxe),
    opaque_cube("zc:cut_sandstone", 0.8, ToolTag::Pickaxe),
    opaque_cube("zc:smooth_sandstone", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:note_block", 0.8, ToolTag::Axe),
    opaque_cube("zc:white_wool", 0.8, ToolTag::None),
    opaque_cube("zc:orange_wool", 0.8, ToolTag::None),
    opaque_cube("zc:magenta_wool", 0.8, ToolTag::None),
    opaque_cube("zc:light_blue_wool", 0.8, ToolTag::None),
    opaque_cube("zc:yellow_wool", 0.8, ToolTag::None),
    opaque_cube("zc:lime_wool", 0.8, ToolTag::None),
    opaque_cube("zc:pink_wool", 0.8, ToolTag::None),
    opaque_cube("zc:gray_wool", 0.8, ToolTag::None),
    opaque_cube("zc:light_gray_wool", 0.8, ToolTag::None),
    opaque_cube("zc:cyan_wool", 0.8, ToolTag::None),
    opaque_cube("zc:purple_wool", 0.8, ToolTag::None),
    opaque_cube("zc:blue_wool", 0.8, ToolTag::None),
    opaque_cube("zc:brown_wool", 0.8, ToolTag::None),
    opaque_cube("zc:green_wool", 0.8, ToolTag::None),
    opaque_cube("zc:red_wool", 0.8, ToolTag::None),
    opaque_cube("zc:black_wool", 0.8, ToolTag::None),
    cobweb_def(),
    sapling_def("zc:short_grass"),
    sapling_def("zc:fern"),
    sapling_def("zc:dead_bush"),
    sapling_def("zc:bush"),
    sapling_def("zc:short_dry_grass"),
    sapling_def("zc:dandelion"),
    sapling_def("zc:golden_dandelion"),
    sapling_def("zc:torchflower"),
    sapling_def("zc:poppy"),
    sapling_def("zc:blue_orchid"),
    sapling_def("zc:allium"),
    sapling_def("zc:azure_bluet"),
    sapling_def("zc:red_tulip"),
    sapling_def("zc:orange_tulip"),
    sapling_def("zc:white_tulip"),
    sapling_def("zc:pink_tulip"),
    sapling_def("zc:oxeye_daisy"),
    sapling_def("zc:cornflower"),
    sapling_def("zc:wither_rose"),
    sapling_def("zc:lily_of_the_valley"),
    plant_def("zc:brown_mushroom", 1),
    sapling_def("zc:red_mushroom"),
    opaque_cube("zc:gold_block", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:iron_block", 5.0, ToolTag::Pickaxe),
    opaque_cube("zc:bricks", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:bookshelf", 1.5, ToolTag::Axe),
    opaque_cube("zc:mossy_cobblestone", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:diamond_block", 5.0, ToolTag::Pickaxe),
    opaque_cube("zc:deepslate_diamond_ore", 4.5, ToolTag::Pickaxe),
    farmland_def("zc:farmland/m0"),
    farmland_def("zc:farmland/m1"),
    farmland_def("zc:farmland/m2"),
    farmland_def("zc:farmland/m3"),
    farmland_def("zc:farmland/m4"),
    farmland_def("zc:farmland/m5"),
    farmland_def("zc:farmland/m6"),
    farmland_def("zc:farmland/m7"),
    sapling_def("zc:wheat/a0"),
    sapling_def("zc:wheat/a1"),
    sapling_def("zc:wheat/a2"),
    sapling_def("zc:wheat/a3"),
    sapling_def("zc:wheat/a4"),
    sapling_def("zc:wheat/a5"),
    sapling_def("zc:wheat/a6"),
    sapling_def("zc:wheat/a7"),
    opaque_cube("zc:redstone_ore", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:deepslate_redstone_ore", 4.5, ToolTag::Pickaxe),
    opaque_cube("zc:stone_bricks", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:mossy_stone_bricks", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:cracked_stone_bricks", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:chiseled_stone_bricks", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:clay", 0.6, ToolTag::Shovel),
    opaque_cube("zc:terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:netherrack", 0.4, ToolTag::Pickaxe),
    opaque_cube("zc:soul_sand", 0.5, ToolTag::Shovel),
    opaque_cube("zc:pumpkin", 1.0, ToolTag::Axe),
    opaque_cube("zc:carved_pumpkin", 1.0, ToolTag::Axe),
    opaque_cube("zc:melon", 1.0, ToolTag::Axe),
    opaque_cube("zc:mycelium", 0.6, ToolTag::Shovel),
    opaque_cube("zc:nether_bricks", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:end_stone", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:end_stone_bricks", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:prismarine", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:prismarine_bricks", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:dark_prismarine", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:hay_block", 0.5, ToolTag::None),
    opaque_cube("zc:bone_block", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:purpur_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:purpur_pillar", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:quartz_block", 0.8, ToolTag::Pickaxe),
    opaque_cube("zc:chiseled_quartz_block", 0.8, ToolTag::Pickaxe),
    opaque_cube("zc:quartz_pillar", 0.8, ToolTag::Pickaxe),
    opaque_cube("zc:smooth_quartz", 2.0, ToolTag::Pickaxe),
    emissive_cube("zc:magma_block", 0.5, 3),
    opaque_cube("zc:nether_wart_block", 1.0, ToolTag::Hoe),
    opaque_cube("zc:white_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:orange_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:magenta_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:light_blue_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:yellow_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:lime_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:pink_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:gray_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:light_gray_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:cyan_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:purple_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:blue_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:brown_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:green_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:red_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:black_concrete", 1.8, ToolTag::Pickaxe),
    opaque_cube("zc:white_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:orange_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:magenta_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:light_blue_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:yellow_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:lime_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:pink_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:gray_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:light_gray_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:cyan_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:purple_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:blue_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:brown_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:green_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:red_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:black_concrete_powder", 0.5, ToolTag::Shovel),
    opaque_cube("zc:white_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:orange_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:magenta_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:light_blue_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:yellow_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:lime_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:pink_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:gray_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:light_gray_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:cyan_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:purple_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:blue_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:brown_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:green_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:red_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:black_terracotta", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:white_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:orange_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:magenta_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:light_blue_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:yellow_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:lime_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:pink_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:gray_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:light_gray_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:cyan_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:purple_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:blue_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:brown_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:green_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:red_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    opaque_cube("zc:black_glazed_terracotta", 1.4, ToolTag::Pickaxe),
    glass_def("zc:white_stained_glass"),
    glass_def("zc:orange_stained_glass"),
    glass_def("zc:magenta_stained_glass"),
    glass_def("zc:light_blue_stained_glass"),
    glass_def("zc:yellow_stained_glass"),
    glass_def("zc:lime_stained_glass"),
    glass_def("zc:pink_stained_glass"),
    glass_def("zc:gray_stained_glass"),
    glass_def("zc:light_gray_stained_glass"),
    glass_def("zc:cyan_stained_glass"),
    glass_def("zc:purple_stained_glass"),
    glass_def("zc:blue_stained_glass"),
    glass_def("zc:brown_stained_glass"),
    glass_def("zc:green_stained_glass"),
    glass_def("zc:red_stained_glass"),
    glass_def("zc:black_stained_glass"),
    carpet_def("zc:white_carpet"),
    carpet_def("zc:orange_carpet"),
    carpet_def("zc:magenta_carpet"),
    carpet_def("zc:light_blue_carpet"),
    carpet_def("zc:yellow_carpet"),
    carpet_def("zc:lime_carpet"),
    carpet_def("zc:pink_carpet"),
    carpet_def("zc:gray_carpet"),
    carpet_def("zc:light_gray_carpet"),
    carpet_def("zc:cyan_carpet"),
    carpet_def("zc:purple_carpet"),
    carpet_def("zc:blue_carpet"),
    carpet_def("zc:brown_carpet"),
    carpet_def("zc:green_carpet"),
    carpet_def("zc:red_carpet"),
    carpet_def("zc:black_carpet"),
    opaque_cube("zc:coal_block", 5.0, ToolTag::Pickaxe),
    opaque_cube("zc:redstone_block", 5.0, ToolTag::Pickaxe),
    opaque_cube("zc:emerald_ore", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:deepslate_emerald_ore", 4.5, ToolTag::Pickaxe),
    opaque_cube("zc:emerald_block", 5.0, ToolTag::Pickaxe),
    opaque_cube("zc:blackstone", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:polished_blackstone", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:polished_blackstone_bricks", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:gilded_blackstone", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:basalt", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:smooth_basalt", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:copper_ore", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:deepslate_copper_ore", 4.5, ToolTag::Pickaxe),
    opaque_cube("zc:raw_copper_block", 5.0, ToolTag::Pickaxe),
    opaque_cube("zc:deepslate", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:cobbled_deepslate", 3.5, ToolTag::Pickaxe),
    opaque_cube("zc:polished_deepslate", 3.5, ToolTag::Pickaxe),
    opaque_cube("zc:deepslate_bricks", 3.5, ToolTag::Pickaxe),
    opaque_cube("zc:deepslate_tiles", 3.5, ToolTag::Pickaxe),
    opaque_cube("zc:tuff", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:polished_tuff", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:tuff_bricks", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:calcite", 0.75, ToolTag::Pickaxe),
    opaque_cube("zc:amethyst_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:budding_amethyst", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:moss_block", 0.1, ToolTag::Hoe),
    opaque_cube("zc:dripstone_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:packed_mud", 1.0, ToolTag::Pickaxe),
    opaque_cube("zc:mud_bricks", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:sculk", 0.2, ToolTag::Hoe),
    opaque_cube("zc:snow_block", 0.2, ToolTag::Shovel),
    opaque_cube("zc:packed_ice", 0.5, ToolTag::Pickaxe),
    opaque_cube("zc:blue_ice", 2.8, ToolTag::Pickaxe),
    opaque_cube("zc:powder_snow", 0.25, ToolTag::Shovel),
    glass_def("zc:ice"),
    opaque_cube("zc:soul_soil", 0.5, ToolTag::Shovel),
    opaque_cube("zc:warped_wart_block", 1.0, ToolTag::Hoe),
    emissive_cube("zc:shroomlight", 1.0, 15),
    emissive_cube("zc:crying_obsidian", 50.0, 10),
    opaque_cube("zc:ancient_debris", 30.0, ToolTag::Pickaxe),
    opaque_cube("zc:netherite_block", 50.0, ToolTag::Pickaxe),
    opaque_cube("zc:lodestone", 3.5, ToolTag::Pickaxe),
    emissive_cube("zc:sea_lantern", 0.3, 15),
    opaque_cube("zc:tube_coral_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:brain_coral_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:bubble_coral_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:fire_coral_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:horn_coral_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:dead_tube_coral_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:dead_brain_coral_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:dead_bubble_coral_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:dead_fire_coral_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:dead_horn_coral_block", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:copper_block", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:cut_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:chiseled_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:copper_grate", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:exposed_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:exposed_cut_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:exposed_chiseled_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:exposed_copper_grate", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:weathered_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:weathered_cut_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:weathered_chiseled_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:weathered_copper_grate", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:oxidized_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:oxidized_cut_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:oxidized_chiseled_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:oxidized_copper_grate", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:resin_block", 0.0, ToolTag::None),
    opaque_cube("zc:resin_bricks", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:pale_moss_block", 0.1, ToolTag::Hoe),
    opaque_cube("zc:creaking_heart", 10.0, ToolTag::Axe),
    glass_def("zc:slime_block"),
    glass_def("zc:honey_block"),
    opaque_cube("zc:target", 0.5, ToolTag::Hoe),
    opaque_cube("zc:cartography_table", 2.5, ToolTag::Axe),
    opaque_cube("zc:fletching_table", 2.5, ToolTag::Axe),
    opaque_cube("zc:smithing_table", 2.5, ToolTag::Axe),
    opaque_cube("zc:loom", 2.5, ToolTag::Axe),
    opaque_cube("zc:barrel", 2.5, ToolTag::Axe),
    opaque_cube("zc:cactus", 0.4, ToolTag::None),
    opaque_cube("zc:rooted_dirt", 0.5, ToolTag::Shovel),
    opaque_cube("zc:smooth_stone", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:red_sandstone", 0.8, ToolTag::Pickaxe),
    opaque_cube("zc:chiseled_red_sandstone", 0.8, ToolTag::Pickaxe),
    opaque_cube("zc:cut_red_sandstone", 0.8, ToolTag::Pickaxe),
    opaque_cube("zc:smooth_red_sandstone", 0.8, ToolTag::Pickaxe),
    opaque_cube("zc:crimson_nylium", 0.4, ToolTag::Pickaxe),
    opaque_cube("zc:warped_nylium", 0.4, ToolTag::Pickaxe),
    opaque_cube("zc:chiseled_nether_bricks", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:cracked_nether_bricks", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:red_nether_bricks", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:crimson_planks", 2.0, ToolTag::Axe),
    opaque_cube("zc:warped_planks", 2.0, ToolTag::Axe),
    opaque_cube("zc:polished_basalt", 1.25, ToolTag::Pickaxe),
    opaque_cube("zc:quartz_bricks", 0.8, ToolTag::Pickaxe),
    opaque_cube("zc:infested_stone", 0.75, ToolTag::Pickaxe),
    opaque_cube("zc:infested_cobblestone", 0.75, ToolTag::Pickaxe),
    opaque_cube("zc:infested_stone_bricks", 0.75, ToolTag::Pickaxe),
    opaque_cube("zc:infested_mossy_stone_bricks", 0.75, ToolTag::Pickaxe),
    opaque_cube("zc:infested_cracked_stone_bricks", 0.75, ToolTag::Pickaxe),
    opaque_cube("zc:infested_chiseled_stone_bricks", 0.75, ToolTag::Pickaxe),
    opaque_cube("zc:infested_deepslate", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:chiseled_deepslate", 3.5, ToolTag::Pickaxe),
    opaque_cube("zc:cracked_deepslate_bricks", 3.5, ToolTag::Pickaxe),
    opaque_cube("zc:cracked_deepslate_tiles", 3.5, ToolTag::Pickaxe),
    opaque_cube("zc:reinforced_deepslate", 55.0, ToolTag::Pickaxe),
    opaque_cube("zc:raw_iron_block", 5.0, ToolTag::Pickaxe),
    opaque_cube("zc:raw_gold_block", 5.0, ToolTag::Pickaxe),
    opaque_cube("zc:dried_kelp_block", 0.5, ToolTag::Hoe),
    opaque_cube("zc:honeycomb_block", 0.6, ToolTag::None),
    opaque_cube(
        "zc:cracked_polished_blackstone_bricks",
        1.5,
        ToolTag::Pickaxe,
    ),
    opaque_cube("zc:chiseled_tuff_bricks", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:chiseled_resin_bricks", 1.5, ToolTag::Pickaxe),
    opaque_cube("zc:nether_quartz_ore", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_copper_block", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_exposed_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_weathered_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_oxidized_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_cut_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_exposed_cut_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_weathered_cut_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_oxidized_cut_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_chiseled_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_exposed_chiseled_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_weathered_chiseled_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_oxidized_chiseled_copper", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_copper_grate", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_exposed_copper_grate", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_weathered_copper_grate", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:waxed_oxidized_copper_grate", 3.0, ToolTag::Pickaxe),
    opaque_cube("zc:brown_mushroom_block", 0.2, ToolTag::Axe),
    opaque_cube("zc:red_mushroom_block", 0.2, ToolTag::Axe),
    opaque_cube("zc:mushroom_stem", 0.2, ToolTag::Axe),
    opaque_cube("zc:chiseled_tuff", 1.5, ToolTag::Pickaxe),
    emissive_cube("zc:ochre_froglight", 0.3, 15),
    emissive_cube("zc:verdant_froglight", 0.3, 15),
    emissive_cube("zc:pearlescent_froglight", 0.3, 15),
    slab_def("zc:resin_brick_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:resin_brick_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:prismarine_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:prismarine_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:prismarine_brick_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:prismarine_brick_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:dark_prismarine_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:dark_prismarine_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:spruce_slab_bottom", false, 2.0, ToolTag::Axe),
    slab_def("zc:spruce_slab_top", true, 2.0, ToolTag::Axe),
    slab_def("zc:birch_slab_bottom", false, 2.0, ToolTag::Axe),
    slab_def("zc:birch_slab_top", true, 2.0, ToolTag::Axe),
    slab_def("zc:jungle_slab_bottom", false, 2.0, ToolTag::Axe),
    slab_def("zc:jungle_slab_top", true, 2.0, ToolTag::Axe),
    slab_def("zc:acacia_slab_bottom", false, 2.0, ToolTag::Axe),
    slab_def("zc:acacia_slab_top", true, 2.0, ToolTag::Axe),
    slab_def("zc:cherry_slab_bottom", false, 2.0, ToolTag::Axe),
    slab_def("zc:cherry_slab_top", true, 2.0, ToolTag::Axe),
    slab_def("zc:dark_oak_slab_bottom", false, 2.0, ToolTag::Axe),
    slab_def("zc:dark_oak_slab_top", true, 2.0, ToolTag::Axe),
    slab_def("zc:pale_oak_slab_bottom", false, 2.0, ToolTag::Axe),
    slab_def("zc:pale_oak_slab_top", true, 2.0, ToolTag::Axe),
    slab_def("zc:mangrove_slab_bottom", false, 2.0, ToolTag::Axe),
    slab_def("zc:mangrove_slab_top", true, 2.0, ToolTag::Axe),
    slab_def("zc:bamboo_slab_bottom", false, 2.0, ToolTag::Axe),
    slab_def("zc:bamboo_slab_top", true, 2.0, ToolTag::Axe),
    slab_def("zc:bamboo_mosaic_slab_bottom", false, 2.0, ToolTag::Axe),
    slab_def("zc:bamboo_mosaic_slab_top", true, 2.0, ToolTag::Axe),
    slab_def("zc:stone_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:stone_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:smooth_stone_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:smooth_stone_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:sandstone_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:sandstone_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:cut_sandstone_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:cut_sandstone_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:petrified_oak_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:petrified_oak_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:cobblestone_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:cobblestone_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:brick_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:brick_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:stone_brick_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:stone_brick_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:mud_brick_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:mud_brick_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:nether_brick_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:nether_brick_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:quartz_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:quartz_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:red_sandstone_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:red_sandstone_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:cut_red_sandstone_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:cut_red_sandstone_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:purpur_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:purpur_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:polished_granite_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:polished_granite_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:smooth_red_sandstone_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:smooth_red_sandstone_slab_top",
        true,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:mossy_stone_brick_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:mossy_stone_brick_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:polished_diorite_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:polished_diorite_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:mossy_cobblestone_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:mossy_cobblestone_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:end_stone_brick_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:end_stone_brick_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:smooth_sandstone_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:smooth_sandstone_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:smooth_quartz_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:smooth_quartz_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:granite_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:granite_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:andesite_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:andesite_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:red_nether_brick_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:red_nether_brick_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:polished_andesite_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:polished_andesite_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:diorite_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:diorite_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:crimson_slab_bottom", false, 2.0, ToolTag::Axe),
    slab_def("zc:crimson_slab_top", true, 2.0, ToolTag::Axe),
    slab_def("zc:warped_slab_bottom", false, 2.0, ToolTag::Axe),
    slab_def("zc:warped_slab_top", true, 2.0, ToolTag::Axe),
    slab_def("zc:blackstone_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:blackstone_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:polished_blackstone_brick_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:polished_blackstone_brick_slab_top",
        true,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:polished_blackstone_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:polished_blackstone_slab_top",
        true,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:tuff_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:tuff_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:polished_tuff_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:polished_tuff_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def("zc:tuff_brick_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:tuff_brick_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:oxidized_cut_copper_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:oxidized_cut_copper_slab_top",
        true,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:weathered_cut_copper_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:weathered_cut_copper_slab_top",
        true,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:exposed_cut_copper_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:exposed_cut_copper_slab_top",
        true,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:cut_copper_slab_bottom", false, 2.0, ToolTag::Pickaxe),
    slab_def("zc:cut_copper_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:waxed_oxidized_cut_copper_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:waxed_oxidized_cut_copper_slab_top",
        true,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:waxed_weathered_cut_copper_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:waxed_weathered_cut_copper_slab_top",
        true,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:waxed_exposed_cut_copper_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:waxed_exposed_cut_copper_slab_top",
        true,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:waxed_cut_copper_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:waxed_cut_copper_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:cobbled_deepslate_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:cobbled_deepslate_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:polished_deepslate_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:polished_deepslate_slab_top",
        true,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def(
        "zc:deepslate_tile_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:deepslate_tile_slab_top", true, 2.0, ToolTag::Pickaxe),
    slab_def(
        "zc:deepslate_brick_slab_bottom",
        false,
        2.0,
        ToolTag::Pickaxe,
    ),
    slab_def("zc:deepslate_brick_slab_top", true, 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:oak_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:cobblestone_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:brick_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:stone_brick_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:mud_brick_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:resin_brick_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:nether_brick_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:sandstone_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:spruce_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:birch_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:jungle_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:quartz_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:acacia_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:cherry_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:dark_oak_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:pale_oak_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:mangrove_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:bamboo_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:bamboo_mosaic_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:prismarine_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:prismarine_brick_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:dark_prismarine_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:red_sandstone_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:purpur_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:polished_granite_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:smooth_red_sandstone_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:mossy_stone_brick_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:polished_diorite_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:mossy_cobblestone_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:end_stone_brick_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:stone_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:smooth_sandstone_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:smooth_quartz_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:granite_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:andesite_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:red_nether_brick_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:polished_andesite_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:diorite_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:crimson_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:warped_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:blackstone_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:polished_blackstone_brick_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:polished_blackstone_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:tuff_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:polished_tuff_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:tuff_brick_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:oxidized_cut_copper_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:weathered_cut_copper_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:exposed_cut_copper_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:cut_copper_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_oxidized_cut_copper_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def(
        "zc:waxed_weathered_cut_copper_stairs",
        2.0,
        ToolTag::Pickaxe,
    ),
    nonfull_def("zc:waxed_exposed_cut_copper_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_cut_copper_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:cobbled_deepslate_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:polished_deepslate_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:deepslate_tile_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:deepslate_brick_stairs", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:resin_brick_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:cobblestone_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:mossy_cobblestone_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:brick_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:prismarine_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:red_sandstone_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:mossy_stone_brick_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:granite_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:stone_brick_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:mud_brick_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:nether_brick_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:andesite_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:red_nether_brick_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:sandstone_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:end_stone_brick_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:diorite_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:blackstone_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:polished_blackstone_brick_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:polished_blackstone_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:tuff_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:polished_tuff_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:tuff_brick_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:cobbled_deepslate_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:polished_deepslate_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:deepslate_tile_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:deepslate_brick_wall", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:oak_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:nether_brick_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:spruce_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:birch_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:jungle_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:acacia_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:cherry_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:dark_oak_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:pale_oak_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:mangrove_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:bamboo_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:crimson_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:warped_fence", 2.0, ToolTag::Axe),
    nonfull_def("zc:oak_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:iron_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:spruce_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:birch_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:jungle_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:acacia_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:cherry_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:dark_oak_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:pale_oak_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:mangrove_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:bamboo_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:crimson_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:warped_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:copper_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:exposed_copper_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:oxidized_copper_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:weathered_copper_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:waxed_copper_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:waxed_exposed_copper_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:waxed_oxidized_copper_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:waxed_weathered_copper_door", 3.0, ToolTag::Axe),
    nonfull_def("zc:oak_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:spruce_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:birch_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:jungle_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:acacia_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:cherry_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:dark_oak_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:pale_oak_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:mangrove_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:bamboo_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:iron_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:crimson_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:warped_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:copper_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:exposed_copper_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:oxidized_copper_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:weathered_copper_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:waxed_copper_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:waxed_exposed_copper_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:waxed_oxidized_copper_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:waxed_weathered_copper_trapdoor", 3.0, ToolTag::Axe),
    nonfull_def("zc:stone_button", 0.5, ToolTag::None),
    nonfull_def("zc:oak_button", 0.5, ToolTag::None),
    nonfull_def("zc:spruce_button", 0.5, ToolTag::None),
    nonfull_def("zc:birch_button", 0.5, ToolTag::None),
    nonfull_def("zc:jungle_button", 0.5, ToolTag::None),
    nonfull_def("zc:acacia_button", 0.5, ToolTag::None),
    nonfull_def("zc:cherry_button", 0.5, ToolTag::None),
    nonfull_def("zc:dark_oak_button", 0.5, ToolTag::None),
    nonfull_def("zc:pale_oak_button", 0.5, ToolTag::None),
    nonfull_def("zc:mangrove_button", 0.5, ToolTag::None),
    nonfull_def("zc:bamboo_button", 0.5, ToolTag::None),
    nonfull_def("zc:crimson_button", 0.5, ToolTag::None),
    nonfull_def("zc:warped_button", 0.5, ToolTag::None),
    nonfull_def("zc:polished_blackstone_button", 0.5, ToolTag::None),
    nonfull_def("zc:stone_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:oak_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:spruce_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:birch_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:jungle_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:acacia_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:cherry_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:dark_oak_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:pale_oak_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:mangrove_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:bamboo_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:light_weighted_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:heavy_weighted_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:crimson_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:warped_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:polished_blackstone_pressure_plate", 0.5, ToolTag::Axe),
    nonfull_def("zc:oak_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:spruce_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:birch_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:acacia_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:cherry_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:jungle_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:dark_oak_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:pale_oak_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:crimson_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:warped_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:mangrove_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:bamboo_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:oak_wall_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:spruce_wall_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:birch_wall_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:acacia_wall_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:cherry_wall_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:jungle_wall_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:dark_oak_wall_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:pale_oak_wall_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:mangrove_wall_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:crimson_wall_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:warped_wall_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:bamboo_wall_hanging_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:oak_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:spruce_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:birch_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:acacia_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:cherry_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:jungle_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:dark_oak_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:pale_oak_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:mangrove_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:bamboo_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:oak_wall_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:spruce_wall_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:birch_wall_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:acacia_wall_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:cherry_wall_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:jungle_wall_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:dark_oak_wall_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:pale_oak_wall_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:mangrove_wall_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:bamboo_wall_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:crimson_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:warped_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:crimson_wall_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:warped_wall_sign", 1.0, ToolTag::Axe),
    nonfull_def("zc:white_candle", 0.1, ToolTag::None),
    nonfull_def("zc:orange_candle", 0.1, ToolTag::None),
    nonfull_def("zc:magenta_candle", 0.1, ToolTag::None),
    nonfull_def("zc:light_blue_candle", 0.1, ToolTag::None),
    nonfull_def("zc:yellow_candle", 0.1, ToolTag::None),
    nonfull_def("zc:lime_candle", 0.1, ToolTag::None),
    nonfull_def("zc:pink_candle", 0.1, ToolTag::None),
    nonfull_def("zc:gray_candle", 0.1, ToolTag::None),
    nonfull_def("zc:light_gray_candle", 0.1, ToolTag::None),
    nonfull_def("zc:cyan_candle", 0.1, ToolTag::None),
    nonfull_def("zc:purple_candle", 0.1, ToolTag::None),
    nonfull_def("zc:blue_candle", 0.1, ToolTag::None),
    nonfull_def("zc:brown_candle", 0.1, ToolTag::None),
    nonfull_def("zc:green_candle", 0.1, ToolTag::None),
    nonfull_def("zc:red_candle", 0.1, ToolTag::None),
    nonfull_def("zc:black_candle", 0.1, ToolTag::None),
    nonfull_def("zc:white_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:orange_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:magenta_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:light_blue_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:yellow_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:lime_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:pink_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:gray_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:light_gray_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:cyan_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:purple_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:blue_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:brown_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:green_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:red_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:black_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:white_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:orange_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:magenta_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:light_blue_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:yellow_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:lime_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:pink_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:gray_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:light_gray_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:cyan_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:purple_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:blue_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:brown_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:green_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:red_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:black_wall_banner", 1.0, ToolTag::Axe),
    nonfull_def("zc:white_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:orange_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:magenta_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:light_blue_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:yellow_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:lime_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:pink_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:gray_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:light_gray_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:cyan_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:purple_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:blue_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:brown_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:green_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:red_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:black_shulker_box", 2.0, ToolTag::Pickaxe),
    nonfull_def("zc:white_bed", 0.2, ToolTag::None),
    nonfull_def("zc:orange_bed", 0.2, ToolTag::None),
    nonfull_def("zc:magenta_bed", 0.2, ToolTag::None),
    nonfull_def("zc:light_blue_bed", 0.2, ToolTag::None),
    nonfull_def("zc:yellow_bed", 0.2, ToolTag::None),
    nonfull_def("zc:lime_bed", 0.2, ToolTag::None),
    nonfull_def("zc:pink_bed", 0.2, ToolTag::None),
    nonfull_def("zc:gray_bed", 0.2, ToolTag::None),
    nonfull_def("zc:light_gray_bed", 0.2, ToolTag::None),
    nonfull_def("zc:cyan_bed", 0.2, ToolTag::None),
    nonfull_def("zc:purple_bed", 0.2, ToolTag::None),
    nonfull_def("zc:blue_bed", 0.2, ToolTag::None),
    nonfull_def("zc:brown_bed", 0.2, ToolTag::None),
    nonfull_def("zc:green_bed", 0.2, ToolTag::None),
    nonfull_def("zc:red_bed", 0.2, ToolTag::None),
    nonfull_def("zc:black_bed", 0.2, ToolTag::None),
    nonfull_def("zc:acacia_shelf", 2.0, ToolTag::Axe),
    nonfull_def("zc:bamboo_shelf", 2.0, ToolTag::Axe),
    nonfull_def("zc:birch_shelf", 2.0, ToolTag::Axe),
    nonfull_def("zc:cherry_shelf", 2.0, ToolTag::Axe),
    nonfull_def("zc:crimson_shelf", 2.0, ToolTag::Axe),
    nonfull_def("zc:dark_oak_shelf", 2.0, ToolTag::Axe),
    nonfull_def("zc:jungle_shelf", 2.0, ToolTag::Axe),
    nonfull_def("zc:mangrove_shelf", 2.0, ToolTag::Axe),
    nonfull_def("zc:oak_shelf", 2.0, ToolTag::Axe),
    nonfull_def("zc:pale_oak_shelf", 2.0, ToolTag::Axe),
    nonfull_def("zc:spruce_shelf", 2.0, ToolTag::Axe),
    nonfull_def("zc:warped_shelf", 2.0, ToolTag::Axe),
    nonfull_def("zc:jack_o_lantern", 3.5, ToolTag::Pickaxe),
    nonfull_def("zc:soul_lantern", 3.5, ToolTag::Pickaxe),
    nonfull_def("zc:copper_lantern", 3.5, ToolTag::Pickaxe),
    nonfull_def("zc:exposed_copper_lantern", 3.5, ToolTag::Pickaxe),
    nonfull_def("zc:weathered_copper_lantern", 3.5, ToolTag::Pickaxe),
    nonfull_def("zc:oxidized_copper_lantern", 3.5, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_copper_lantern", 3.5, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_exposed_copper_lantern", 3.5, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_weathered_copper_lantern", 3.5, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_oxidized_copper_lantern", 3.5, ToolTag::Pickaxe),
    nonfull_def("zc:suspicious_sand", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:suspicious_gravel", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dispenser", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:powered_rail", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:detector_rail", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:tall_dry_grass", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:seagrass", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:tall_seagrass", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:moving_piston", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:chiseled_bookshelf", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:wall_torch", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:fire", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:soul_fire", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:spawner", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:chest", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:furnace", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:ladder", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:rail", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:redstone_wall_torch", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:snow", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:cactus_flower", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:sugar_cane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:jukebox", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:soul_torch", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:soul_wall_torch", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:copper_torch", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:copper_wall_torch", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:nether_portal", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:repeater", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:iron_bars", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:copper_bars", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:exposed_copper_bars", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:weathered_copper_bars", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:oxidized_copper_bars", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_copper_bars", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_exposed_copper_bars", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_weathered_copper_bars", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_oxidized_copper_bars", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:iron_chain", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:copper_chain", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:exposed_copper_chain", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:weathered_copper_chain", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:oxidized_copper_chain", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_copper_chain", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_exposed_copper_chain", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_weathered_copper_chain", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_oxidized_copper_chain", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:attached_pumpkin_stem", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:attached_melon_stem", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:pumpkin_stem", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:melon_stem", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:vine", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:glow_lichen", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:resin_clump", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:oak_fence_gate", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:lily_pad", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:nether_wart", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:enchanting_table", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:brewing_stand", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:cauldron", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:water_cauldron", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:lava_cauldron", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:powder_snow_cauldron", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:end_portal", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:end_portal_frame", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dragon_egg", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:cocoa", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:ender_chest", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:tripwire_hook", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:tripwire", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:command_block", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:beacon", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:flower_pot", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_torchflower", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_oak_sapling", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_spruce_sapling", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_birch_sapling", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_jungle_sapling", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_acacia_sapling", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_cherry_sapling", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_dark_oak_sapling", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_pale_oak_sapling", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_mangrove_propagule", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_fern", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_dandelion", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_golden_dandelion", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_poppy", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_blue_orchid", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_allium", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_azure_bluet", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_red_tulip", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_orange_tulip", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_white_tulip", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_pink_tulip", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_oxeye_daisy", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_cornflower", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_lily_of_the_valley", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_wither_rose", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_red_mushroom", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_brown_mushroom", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_dead_bush", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_cactus", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:carrots", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potatoes", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:skeleton_skull", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:skeleton_wall_skull", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:wither_skeleton_skull", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:wither_skeleton_wall_skull", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:zombie_head", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:zombie_wall_head", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:player_head", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:player_wall_head", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:creeper_head", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:creeper_wall_head", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dragon_head", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dragon_wall_head", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:piglin_head", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:piglin_wall_head", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:anvil", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:chipped_anvil", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:damaged_anvil", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:trapped_chest", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:comparator", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:daylight_detector", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:hopper", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:activator_rail", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dropper", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:white_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:orange_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:magenta_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:light_blue_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:yellow_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:lime_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:pink_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:gray_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:light_gray_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:cyan_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:purple_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:blue_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:brown_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:green_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:red_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:black_stained_glass_pane", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:barrier", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:light", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:sunflower", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:lilac", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:rose_bush", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:peony", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:tall_grass", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:large_fern", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:spruce_fence_gate", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:birch_fence_gate", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:jungle_fence_gate", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:acacia_fence_gate", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:cherry_fence_gate", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dark_oak_fence_gate", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:pale_oak_fence_gate", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:mangrove_fence_gate", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:bamboo_fence_gate", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:end_rod", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:chorus_plant", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:chorus_flower", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:torchflower_crop", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:pitcher_crop", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:pitcher_plant", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:beetroots", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dirt_path", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:end_gateway", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:repeating_command_block", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:chain_command_block", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:frosted_ice", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:structure_void", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:observer", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:shulker_box", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:kelp", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:kelp_plant", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:turtle_egg", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:sniffer_egg", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dried_ghast", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_tube_coral", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_brain_coral", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_bubble_coral", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_fire_coral", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_horn_coral", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:tube_coral", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:brain_coral", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:bubble_coral", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:fire_coral", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:horn_coral", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_tube_coral_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_brain_coral_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_bubble_coral_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_fire_coral_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_horn_coral_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:tube_coral_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:brain_coral_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:bubble_coral_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:fire_coral_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:horn_coral_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_tube_coral_wall_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_brain_coral_wall_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_bubble_coral_wall_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_fire_coral_wall_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:dead_horn_coral_wall_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:tube_coral_wall_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:brain_coral_wall_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:bubble_coral_wall_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:fire_coral_wall_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:horn_coral_wall_fan", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:sea_pickle", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:conduit", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:bamboo_sapling", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:bamboo", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_bamboo", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:void_air", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:cave_air", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:bubble_column", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:scaffolding", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:smoker", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:blast_furnace", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:grindstone", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:lectern", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:stonecutter", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:bell", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:campfire", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:soul_campfire", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:sweet_berry_bush", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:warped_stem", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:stripped_warped_stem", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:warped_hyphae", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:stripped_warped_hyphae", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:warped_fungus", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:warped_roots", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:nether_sprouts", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:crimson_stem", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:stripped_crimson_stem", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:crimson_hyphae", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:stripped_crimson_hyphae", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:crimson_fungus", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:weeping_vines", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:weeping_vines_plant", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:twisting_vines", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:twisting_vines_plant", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:crimson_roots", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:crimson_fence_gate", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:warped_fence_gate", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:structure_block", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:jigsaw", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:test_block", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:test_instance_block", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:composter", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:bee_nest", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:beehive", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:respawn_anchor", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_crimson_fungus", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_warped_fungus", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_crimson_roots", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_warped_roots", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:chiseled_polished_blackstone", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:candle", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:white_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:orange_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:magenta_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:light_blue_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:yellow_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:lime_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:pink_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:gray_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:light_gray_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:cyan_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:purple_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:blue_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:brown_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:green_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:red_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:black_candle_cake", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:amethyst_cluster", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:large_amethyst_bud", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:medium_amethyst_bud", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:small_amethyst_bud", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:tinted_glass", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:sculk_sensor", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:calibrated_sculk_sensor", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:sculk_vein", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:sculk_catalyst", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:sculk_shrieker", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:copper_bulb", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:exposed_copper_bulb", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:weathered_copper_bulb", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:oxidized_copper_bulb", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_copper_bulb", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_exposed_copper_bulb", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_weathered_copper_bulb", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_oxidized_copper_bulb", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:copper_chest", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:exposed_copper_chest", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:weathered_copper_chest", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:oxidized_copper_chest", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_copper_chest", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_exposed_copper_chest", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_weathered_copper_chest", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_oxidized_copper_chest", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:copper_golem_statue", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:exposed_copper_golem_statue", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:weathered_copper_golem_statue", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:oxidized_copper_golem_statue", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_copper_golem_statue", 1.0, ToolTag::Pickaxe),
    nonfull_def(
        "zc:waxed_exposed_copper_golem_statue",
        1.0,
        ToolTag::Pickaxe,
    ),
    nonfull_def(
        "zc:waxed_weathered_copper_golem_statue",
        1.0,
        ToolTag::Pickaxe,
    ),
    nonfull_def(
        "zc:waxed_oxidized_copper_golem_statue",
        1.0,
        ToolTag::Pickaxe,
    ),
    nonfull_def("zc:lightning_rod", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:exposed_lightning_rod", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:weathered_lightning_rod", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:oxidized_lightning_rod", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_lightning_rod", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_exposed_lightning_rod", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_weathered_lightning_rod", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:waxed_oxidized_lightning_rod", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:pointed_dripstone", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:cave_vines", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:cave_vines_plant", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:spore_blossom", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:moss_carpet", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:pink_petals", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:wildflowers", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:leaf_litter", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:big_dripleaf", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:big_dripleaf_stem", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:small_dripleaf", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:hanging_roots", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_azalea_bush", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_flowering_azalea_bush", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:frogspawn", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:decorated_pot", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:crafter", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:trial_spawner", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:vault", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:heavy_core", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:pale_moss_carpet", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:pale_hanging_moss", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:open_eyeblossom", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:closed_eyeblossom", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_open_eyeblossom", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:potted_closed_eyeblossom", 1.0, ToolTag::Pickaxe),
    nonfull_def("zc:firefly_bush", 1.0, ToolTag::Pickaxe),
    opaque_cube("zc:oak_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:resin_brick_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:prismarine_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:prismarine_brick_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:dark_prismarine_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:spruce_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:birch_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:jungle_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:acacia_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:cherry_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:dark_oak_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:pale_oak_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:mangrove_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:bamboo_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:bamboo_mosaic_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:stone_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:smooth_stone_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:sandstone_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:cut_sandstone_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:petrified_oak_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:cobblestone_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:brick_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:stone_brick_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:mud_brick_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:nether_brick_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:quartz_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:red_sandstone_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:cut_red_sandstone_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:purpur_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:polished_granite_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:smooth_red_sandstone_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:mossy_stone_brick_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:polished_diorite_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:mossy_cobblestone_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:end_stone_brick_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:smooth_sandstone_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:smooth_quartz_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:granite_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:andesite_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:red_nether_brick_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:polished_andesite_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:diorite_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:crimson_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:warped_slab_double", 2.0, ToolTag::Axe),
    opaque_cube("zc:blackstone_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube(
        "zc:polished_blackstone_brick_slab_double",
        2.0,
        ToolTag::Pickaxe,
    ),
    opaque_cube("zc:polished_blackstone_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:tuff_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:polished_tuff_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:tuff_brick_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:oxidized_cut_copper_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:weathered_cut_copper_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:exposed_cut_copper_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:cut_copper_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube(
        "zc:waxed_oxidized_cut_copper_slab_double",
        2.0,
        ToolTag::Pickaxe,
    ),
    opaque_cube(
        "zc:waxed_weathered_cut_copper_slab_double",
        2.0,
        ToolTag::Pickaxe,
    ),
    opaque_cube(
        "zc:waxed_exposed_cut_copper_slab_double",
        2.0,
        ToolTag::Pickaxe,
    ),
    opaque_cube("zc:waxed_cut_copper_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:cobbled_deepslate_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:polished_deepslate_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:deepslate_tile_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:deepslate_brick_slab_double", 2.0, ToolTag::Pickaxe),
    opaque_cube("zc:note_block/powered", 0.8, ToolTag::Axe),
];

/// Flowing-water definition: identical properties to source water; only the
/// state id (and therefore the level) differs.
const fn water_flow(key: &'static str) -> BlockDef {
    BlockDef {
        key,
        opacity: 1,
        emission: 0,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Fluid,
        shape: BlockShape::Empty,
        has_collision: false,
        hardness: 100.0,
        tool: ToolTag::None,
        props: BlockProps::DEFAULT,
    }
}

/// Flowing-lava definition: identical properties to source lava.
const fn lava_flow(key: &'static str) -> BlockDef {
    BlockDef {
        key,
        opacity: 1,
        emission: 15,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Fluid,
        shape: BlockShape::Empty,
        has_collision: false,
        hardness: 100.0,
        tool: ToolTag::None,
        props: BlockProps::DEFAULT,
    }
}

const _: () = assert!(
    BUILTIN_DEFS.len()
        + 1
        + crate::wave2_states::WAVE2_DEFS.len()
        + crate::wave3_states::WAVE3_DEFS.len()
        + crate::wave4_states::WAVE4_DEFS.len()
        + crate::wave5_states::WAVE5_DEFS.len()
        + crate::wave6_states::WAVE6_DEFS.len()
        == BUILTIN_COUNT
);

pub(crate) fn build_builtin_registry() -> Registry {
    let mut b = RegistryBuilder::with_capacity(BUILTIN_COUNT);
    let mut next_raw: u16 = 1;
    for mut def in BUILTIN_DEFS {
        let id = BlockStateId::new(next_raw);
        apply_minecraft_props(&mut def);
        apply_wave2_static_props(id, &mut def);
        apply_wave3_static_props(id, &mut def);
        apply_wave4_static_props(id, &mut def);
        apply_wave5_static_props(id, &mut def);
        b.register(def)
            .expect("built-in block definitions are statically valid");
        next_raw += 1;
    }
    for mut def in crate::wave2_states::WAVE2_DEFS {
        let id = BlockStateId::new(next_raw);
        apply_minecraft_props(&mut def);
        apply_wave2_static_props(id, &mut def);
        apply_wave3_static_props(id, &mut def);
        apply_wave4_static_props(id, &mut def);
        b.register(def)
            .expect("wave2 block definitions are statically valid");
        next_raw += 1;
    }
    for mut def in crate::wave3_states::WAVE3_DEFS {
        let id = BlockStateId::new(next_raw);
        apply_minecraft_props(&mut def);
        apply_wave2_static_props(id, &mut def);
        apply_wave3_static_props(id, &mut def);
        apply_wave4_static_props(id, &mut def);
        b.register(def)
            .expect("wave3 block definitions are statically valid");
        next_raw += 1;
    }
    for mut def in crate::wave4_states::WAVE4_DEFS {
        let id = BlockStateId::new(next_raw);
        apply_minecraft_props(&mut def);
        apply_wave2_static_props(id, &mut def);
        apply_wave3_static_props(id, &mut def);
        apply_wave4_static_props(id, &mut def);
        apply_wave5_static_props(id, &mut def);
        b.register(def)
            .expect("wave4 block definitions are statically valid");
        next_raw += 1;
    }
    for mut def in crate::wave5_states::WAVE5_DEFS {
        let id = BlockStateId::new(next_raw);
        apply_minecraft_props(&mut def);
        apply_wave2_static_props(id, &mut def);
        apply_wave3_static_props(id, &mut def);
        apply_wave4_static_props(id, &mut def);
        apply_wave5_static_props(id, &mut def);
        b.register(def)
            .expect("wave5 block definitions are statically valid");
        next_raw += 1;
    }
    for mut def in crate::wave6_states::WAVE6_DEFS {
        let id = BlockStateId::new(next_raw);
        apply_minecraft_props(&mut def);
        apply_wave2_static_props(id, &mut def);
        apply_wave3_static_props(id, &mut def);
        apply_wave4_static_props(id, &mut def);
        apply_wave5_static_props(id, &mut def);
        b.register(def)
            .expect("wave6 block definitions are statically valid");
        next_raw += 1;
    }
    b.build()
}

fn apply_wave5_static_props(id: BlockStateId, def: &mut BlockDef) {
    // Ensure opaque Wave 5 blocks (suspicious sand/gravel, copper bulbs) have non-zero blast_resistance
    // for the opaque_cubes_have_props_arm invariant.
    if suspicious_props(id).is_some() {
        def.props.blast_resistance = 0.25;
        def.props.gravity = true;
    } else if copper_bulb_props(id).is_some() {
        def.props.blast_resistance = 6.0;
        def.tool = ToolTag::Pickaxe;
    } else if id == FIRE || fire_age(id).is_some() {
        def.emission = 15;
        def.has_collision = false;
        def.props.replaceable = true;
        def.props.random_tick = true;
    } else if id == SOUL_FIRE {
        def.emission = 10;
        def.has_collision = false;
        def.props.replaceable = true;
    } else if id == CAMPFIRE {
        def.emission = 15;
        def.shape = BlockShape::NonFull;
        def.face_occlusion = face_mask::NONE;
    } else if id == SOUL_CAMPFIRE {
        def.emission = 10;
        def.shape = BlockShape::NonFull;
        def.face_occlusion = face_mask::NONE;
    } else if id == LAVA_CAULDRON {
        def.emission = 15;
    } else if id == BUDDING_AMETHYST
        || id == SUGAR_CANE
        || id == CACTUS
        || id == BAMBOO
        || id == KELP
        || id == POINTED_DRIPSTONE
        || id == ICE
        || id == FROSTED_ICE
        || frosted_ice_age(id).is_some()
        || crop_props(id).is_some()
        || turtle_egg_props(id).is_some()
        || sniffer_egg_hatch(id).is_some()
        || id == WEEPING_VINES
        || id == TWISTING_VINES
        || id == CAVE_VINES
        || id == CAVE_VINES_LIT
        || id == BAMBOO_SAPLING
        || id == FROGSPAWN
        || id == MYCELIUM
        || id == CRIMSON_NYLIUM
        || id == WARPED_NYLIUM
        || id == BROWN_MUSHROOM
        || id == RED_MUSHROOM
    {
        def.props.random_tick = true;
    }
    // Waterlogged slabs keep their SlabBottom / SlabTop shape.
    if is_waterlogged(id) {
        let base = wave5_base_state(id);
        if let Some((_, st)) = slab_family(base) {
            def.shape = match st {
                SlabType::Top => BlockShape::SlabTop,
                _ => BlockShape::SlabBottom,
            };
        }
    }
    apply_wave6_static_props(id, def);
}

fn apply_wave6_static_props(id: BlockStateId, def: &mut BlockDef) {
    if id == NETHER_PORTAL || id == NETHER_PORTAL_Z {
        def.emission = 11;
        def.has_collision = false;
    } else if id == END_PORTAL || id == END_GATEWAY {
        def.emission = 15;
        def.has_collision = false;
    } else if id == STRUCTURE_VOID || is_moving_piston(id) {
        def.has_collision = false;
    } else if id == DRAGON_EGG {
        def.props.gravity = true;
        def.shape = BlockShape::NonFull;
        def.face_occlusion = face_mask::NONE;
    } else if id == HEAVY_CORE || id == HEAVY_CORE_WATERLOGGED {
        def.shape = BlockShape::NonFull;
        def.face_occlusion = face_mask::NONE;
        def.props.blast_resistance = 30.0;
    } else if id == DRIED_GHAST
        || id == CREAKING_HEART
        || dried_ghast_props(id).is_some()
        || id == CREAKING_HEART_AWAKE
        || id == CREAKING_HEART_DORMANT
    {
        def.props.random_tick = true;
    }
}

fn apply_wave4_static_props(id: BlockStateId, def: &mut BlockDef) {
    if !crate::shapes::has_wave4_model(id) {
        return;
    }
    def.shape = BlockShape::NonFull;
    def.face_occlusion = face_mask::NONE;
    def.opacity = 0;

    let base = wave4_base_state(id);
    let raw = base.get();

    // Non-colliding decorative / climbable / aquatic Wave 4 shapes.
    let no_collision = ladder_facing(id).is_some()
        || is_surface_cling(base)
        || segmented_cover_props(id).is_some()
        || is_coral_fan_or_plant(base)
        || base == SEA_PICKLE
        || base == BIG_DRIPLEAF_STEM
        || base == SMALL_DRIPLEAF
        || base == MOSS_CARPET
        || base == PALE_MOSS_CARPET
        || base == KELP
        || base == KELP_PLANT
        || base == SEAGRASS
        || base == TALL_SEAGRASS
        || (1517..=1532).contains(&raw) // banners
        || snow_layers(id) == Some(1);
    def.has_collision = !no_collision;

    // Render layer overrides.
    if base == GLASS_PANE || (1501..=1516).contains(&raw) {
        def.render_layer = RenderLayer::Translucent;
    } else if ladder_facing(id).is_some()
        || is_surface_cling(base)
        || segmented_cover_props(id).is_some()
        || is_coral_fan_or_plant(base)
        || base == SCAFFOLDING
        || base == BIG_DRIPLEAF
        || base == BIG_DRIPLEAF_STEM
        || base == SMALL_DRIPLEAF
        || is_potted_or_pot(base)
        || is_amethyst_bud(base)
        || base == POINTED_DRIPSTONE
        || chain_props(id).is_some()
        || lantern_props(id).is_some()
        || is_pane_or_bars(base)
        || base == KELP
        || base == KELP_PLANT
        || base == SEAGRASS
        || base == TALL_SEAGRASS
    {
        def.render_layer = RenderLayer::Cutout;
    }

    // Light emission for Wave 4 light-emitting families.
    if let Some((b, _hanging)) = lantern_props(id) {
        def.emission = if b == SOUL_LANTERN.get() { 10 } else { 15 };
    } else if base == END_ROD {
        def.emission = 14;
    } else if base == GLOW_LICHEN {
        def.emission = 7;
    } else if base == AMETHYST_CLUSTER {
        def.emission = 5;
    } else if base == LARGE_AMETHYST_BUD {
        def.emission = 4;
    } else if base == MEDIUM_AMETHYST_BUD {
        def.emission = 2;
    } else if base == SMALL_AMETHYST_BUD {
        def.emission = 1;
    } else if base == SEA_PICKLE {
        def.emission = 6;
    } else if let Some((_b, count, lit)) = candle_props(id) {
        def.emission = if lit {
            count.saturating_mul(3).min(12)
        } else {
            0
        };
    } else if let Some((_b, lit)) = candle_cake_props(id) {
        def.emission = if lit { 3 } else { 0 };
    }
}

fn apply_wave2_static_props(id: BlockStateId, def: &mut BlockDef) {
    if copper_next_oxidized(id).is_some() {
        def.props.random_tick = true;
    }
    if id == BLUE_ICE {
        def.hardness = 2.8;
        def.props.friction = 0.989;
    } else if id == ICE || id == PACKED_ICE {
        def.props.friction = 0.98;
    } else if id == POWDER_SNOW {
        def.has_collision = false;
        def.props.spawn_surface = false;
    } else if id == SLIME_BLOCK {
        def.hardness = 0.0;
        def.props.friction = 0.8;
    } else if id == HONEY_BLOCK {
        def.hardness = 0.0;
    } else if id == SOUL_SAND {
        def.shape = BlockShape::NonFull;
    } else if is_observer(id) {
        def.props.blast_resistance = 3.0;
        def.props.map_color = 11;
        def.props.sound = SoundGroup::Stone;
        def.props.tool_tier = ToolTier::Wood;
        def.props.requires_correct_tool = true;
    } else if is_target(id) {
        def.props.blast_resistance = 0.5;
        def.props.map_color = 14;
        def.props.sound = SoundGroup::Grass;
    } else if is_door(id)
        || is_trapdoor(id)
        || is_fence_gate(id)
        || is_rail(id)
        || is_repeater(id)
        || is_comparator(id)
        || is_button(id)
        || is_pressure_plate(id)
        || is_tripwire_hook(id)
        || is_tripwire(id)
        || is_lever_any(id)
    {
        def.props.push = PushReaction::Destroy;
        def.props.spawn_surface = false;
    }
}

fn apply_wave3_static_props(id: BlockStateId, def: &mut BlockDef) {
    if is_wave3_block_entity_block(id) {
        def.props.push = PushReaction::Block;
    }
    if is_furnace_like(id) || is_dispenser(id) || is_dropper(id) || is_crafter(id) {
        def.props.blast_resistance = 3.5;
        def.props.map_color = 11;
        def.props.sound = SoundGroup::Stone;
        def.props.tool_tier = ToolTier::Wood;
        def.props.requires_correct_tool = true;
    } else if is_respawn_anchor(id) {
        def.props.blast_resistance = 1200.0;
        def.props.map_color = 29;
        def.props.sound = SoundGroup::Stone;
        def.props.tool_tier = ToolTier::Diamond;
        def.props.requires_correct_tool = true;
    } else if is_beehive_or_nest(id) {
        def.props.blast_resistance = 0.6;
        def.props.map_color = 13;
        def.props.sound = SoundGroup::Wood;
    }
}

/// Fills Phase-0 gameplay properties with Minecraft values (26.1 data +
/// Wiki). Keyed by block family prefix so state variants share one row;
/// per-state exceptions (map colour by log axis etc.) land with their
/// family waves.
#[allow(clippy::too_many_lines)] // one flat Minecraft data table
/// Wool map colour by dye colour [verify against Wiki list].
fn concrete_map_color(key: &str) -> u8 {
    match key {
        "zc:white_concrete" => 8,
        "zc:orange_concrete" => 15,
        "zc:magenta_concrete" => 16,
        "zc:light_blue_concrete" => 17,
        "zc:yellow_concrete" => 18,
        "zc:lime_concrete" => 19,
        "zc:pink_concrete" => 20,
        "zc:gray_concrete" => 21,
        "zc:light_gray_concrete" => 22,
        "zc:cyan_concrete" => 23,
        "zc:purple_concrete" => 24,
        "zc:blue_concrete" => 25,
        "zc:brown_concrete" => 26,
        "zc:green_concrete" => 27,
        "zc:red_concrete" => 28,
        _ => 29,
    }
}

fn terracotta_map_color(key: &str) -> u8 {
    // Dedicated TERRACOTTA_* range 36-51 in dye order.
    match key {
        "zc:white_terracotta" => 36,
        "zc:orange_terracotta" => 37,
        "zc:magenta_terracotta" => 38,
        "zc:light_blue_terracotta" => 39,
        "zc:yellow_terracotta" => 40,
        "zc:lime_terracotta" => 41,
        "zc:pink_terracotta" => 42,
        "zc:gray_terracotta" => 43,
        "zc:light_gray_terracotta" => 44,
        "zc:cyan_terracotta" => 45,
        "zc:purple_terracotta" => 46,
        "zc:blue_terracotta" => 47,
        "zc:brown_terracotta" => 48,
        "zc:green_terracotta" => 49,
        "zc:red_terracotta" => 50,
        _ => 51,
    }
}

fn wool_map_color(key: &str) -> u8 {
    match key {
        "zc:white_wool" => 8,
        "zc:orange_wool" => 15,
        "zc:magenta_wool" => 16,
        "zc:light_blue_wool" => 17,
        "zc:yellow_wool" => 18,
        "zc:lime_wool" => 19,
        "zc:pink_wool" => 20,
        "zc:gray_wool" => 21,
        "zc:light_gray_wool" => 22,
        "zc:cyan_wool" => 23,
        "zc:purple_wool" => 24,
        "zc:blue_wool" => 25,
        "zc:brown_wool" => 26,
        "zc:red_wool" => 28,
        "zc:green_wool" => 27,
        _ => 29, // black
    }
}

/// Ground plants that pop without support (620..=624).
#[must_use]
pub const fn is_ground_plant(id: BlockStateId) -> bool {
    id.get() >= 621 && id.get() <= 642
}

#[allow(clippy::too_many_lines)] // per-family data table, split by family later
fn apply_minecraft_props(def: &mut BlockDef) {
    let key = def.key;
    let p: &mut BlockProps = &mut def.props;
    // Defaults by shape: full opaque cubes are sight-opaque spawn surfaces.
    p.sight_opaque = def.opacity == 15;
    p.spawn_surface = def.has_collision && def.shape == BlockShape::FullCube;
    // Variant keys (`zc:spruce_log/axis_x`, `.../stage1`) drop the
    // base item; arms below override where Minecraft differs.
    p.drop = Some(key.split('/').next().unwrap_or(key));
    let family = key
        .trim_start_matches("zc:")
        .split(['_', '/'])
        .next()
        .unwrap_or("");
    match key {
        "zc:stone" => {
            p.blast_resistance = 6.0;
            p.map_color = 11;
            p.tool_tier = ToolTier::Wood;
            p.requires_correct_tool = true;
            p.drop = Some("zc:cobblestone");
        }
        "zc:cobblestone" => {
            p.blast_resistance = 6.0;
            p.map_color = 11;
            p.tool_tier = ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:dirt" => {
            p.blast_resistance = 0.5;
            p.map_color = 10;
            p.sound = SoundGroup::Gravel;
        }
        "zc:grass_block" | "zc:grass_block_snowy" => {
            p.blast_resistance = 0.6;
            p.map_color = 7;
            p.sound = SoundGroup::Grass;
            p.random_tick = true;
            p.drop = Some("zc:dirt");
        }
        "zc:sand" => {
            p.blast_resistance = 0.5;
            p.map_color = 2;
            p.sound = SoundGroup::Sand;
            p.gravity = true;
        }
        "zc:red_sand" => {
            p.blast_resistance = 0.5;
            p.map_color = 15; // COLOR_ORANGE, not sand's 2
            p.sound = SoundGroup::Sand;
            p.gravity = true;
        }
        "zc:gravel" => {
            p.blast_resistance = 0.6;
            p.map_color = 11;
            p.sound = SoundGroup::Gravel;
            p.gravity = true;
        }
        "zc:bedrock" => {
            p.blast_resistance = 3_600_000.0;
            p.map_color = 11;
            p.sound = SoundGroup::Stone;
            p.push = PushReaction::Block;
            p.spawn_surface = false; // Minecraft isValidSpawn false
            p.drop = None;
        }
        _ if key.starts_with("zc:spruce_log")
            || key.starts_with("zc:stripped_spruce")
            || key.starts_with("zc:spruce_wood") =>
        {
            p.blast_resistance = 2.0;
            // Descriptor rule: inner 34, lying bark 26.
            p.map_color = if key.contains("stripped") || !key.contains("axis_") {
                34
            } else {
                26
            };
            p.sound = SoundGroup::Wood;
            p.ignite_odds = 5;
            p.burn_odds = 5;
        }
        _ if key.starts_with("zc:birch_log")
            || key.starts_with("zc:stripped_birch")
            || key.starts_with("zc:birch_wood") =>
        {
            p.blast_resistance = 2.0;
            p.map_color = if key.contains("stripped") || !key.contains("axis_") {
                2
            } else {
                14
            };
            p.sound = SoundGroup::Wood;
            p.ignite_odds = 5;
            p.burn_odds = 5;
        }
        _ if key.starts_with("zc:jungle_log")
            || key.starts_with("zc:stripped_jungle")
            || key.starts_with("zc:jungle_wood") =>
        {
            p.blast_resistance = 2.0;
            p.map_color = if key.contains("stripped") || !key.contains("axis_") {
                10
            } else {
                34
            };
            p.sound = SoundGroup::Wood;
            p.ignite_odds = 5;
            p.burn_odds = 5;
        }
        _ if key.starts_with("zc:acacia_log")
            || key.starts_with("zc:stripped_acacia")
            || key.starts_with("zc:acacia_wood") =>
        {
            p.blast_resistance = 2.0;
            p.map_color = if key.contains("stripped") || !key.contains("axis_") {
                15
            } else {
                11
            };
            p.sound = SoundGroup::Wood;
            p.ignite_odds = 5;
            p.burn_odds = 5;
        }
        _ if key.starts_with("zc:cherry_log")
            || key.starts_with("zc:stripped_cherry")
            || key.starts_with("zc:cherry_wood") =>
        {
            p.blast_resistance = 2.0;
            p.map_color = if key.contains("stripped") || !key.contains("axis_") {
                36
            } else {
                43
            };
            p.sound = SoundGroup::CherryWood;
            p.ignite_odds = 5;
            p.burn_odds = 5;
        }
        _ if key.starts_with("zc:dark_oak_log")
            || key.starts_with("zc:stripped_dark_oak")
            || key.starts_with("zc:dark_oak_wood") =>
        {
            p.blast_resistance = 2.0;
            p.map_color = 26; // degenerate pair, all forms/axes
            p.sound = SoundGroup::Wood;
            p.ignite_odds = 5;
            p.burn_odds = 5;
        }
        _ if key.starts_with("zc:mangrove_log")
            || key.starts_with("zc:stripped_mangrove")
            || key.starts_with("zc:mangrove_wood") =>
        {
            p.blast_resistance = 2.0;
            p.map_color = if key.contains("stripped") || !key.contains("axis_") {
                28
            } else {
                34
            };
            p.sound = SoundGroup::Wood;
            p.ignite_odds = 5;
            p.burn_odds = 5;
        }
        _ if key.starts_with("zc:bamboo_block") || key.starts_with("zc:stripped_bamboo_block") => {
            p.blast_resistance = 2.0;
            p.sound = SoundGroup::BambooWood;
            p.ignite_odds = 5;
            p.burn_odds = 5;
        }
        "zc:mangrove_roots" | "zc:mangrove_roots/waterlogged" => {
            p.blast_resistance = 0.7;
            p.map_color = 34;
            p.sound = SoundGroup::MangroveRoots;
            // Dry roots flammable 5/20; waterlogged 0/0.
            if !key.contains("waterlogged") {
                p.ignite_odds = 5;
                p.burn_odds = 20;
            }
            p.spawn_surface = true; // full-cube collision spawns
            p.drop = Some("zc:mangrove_roots");
        }
        _ if key.starts_with("zc:muddy_mangrove_roots") => {
            p.blast_resistance = 0.7;
            p.map_color = 34;
            p.sound = SoundGroup::MuddyMangroveRoots;
        }
        "zc:mud" => {
            p.blast_resistance = 0.5;
            p.map_color = 34;
            p.sound = SoundGroup::Mud;
        }
        "zc:sponge" | "zc:wet_sponge" => {
            p.blast_resistance = 0.6;
            p.map_color = 18; // COLOR_YELLOW both forms
            p.sound = if key == "zc:wet_sponge" {
                SoundGroup::WetSponge
            } else {
                SoundGroup::Sponge
            };
        }
        "zc:lapis_ore" | "zc:deepslate_lapis_ore" => {
            p.blast_resistance = 3.0;
            p.map_color = if key.starts_with("zc:deepslate") {
                59
            } else {
                11
            };
            p.sound = if key.starts_with("zc:deepslate") {
                SoundGroup::Deepslate
            } else {
                SoundGroup::Stone
            };
            p.tool_tier = crate::ToolTier::Stone;
            p.requires_correct_tool = true;
            p.drop = Some("zc:lapis_lazuli");
        }
        "zc:lapis_block" => {
            p.blast_resistance = 3.0;
            p.map_color = 32; // LAPIS, not generic blue
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Stone;
            p.requires_correct_tool = true;
        }
        "zc:sandstone" | "zc:chiseled_sandstone" | "zc:cut_sandstone" => {
            p.blast_resistance = 0.8;
            p.map_color = 2;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:smooth_sandstone" => {
            p.blast_resistance = 6.0;
            p.map_color = 2;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:note_block" => {
            p.blast_resistance = 0.8;
            p.map_color = 13; // WOOD
            p.sound = SoundGroup::Wood;
        }
        _ if key.ends_with("_wool") => {
            p.blast_resistance = 0.8;
            p.map_color = wool_map_color(key);
            p.sound = SoundGroup::Wool;
            p.ignite_odds = 30;
            p.burn_odds = 60;
        }
        "zc:cobweb" => {
            p.blast_resistance = 4.0;
            p.map_color = 3; // WOOL
            p.sound = SoundGroup::Cobweb;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true; // shears/sword only drop
            p.spawn_surface = false;
            p.drop = Some("zc:string");
        }
        _ if matches!(
            key,
            "zc:short_grass" | "zc:fern" | "zc:dead_bush" | "zc:bush" | "zc:short_dry_grass"
        ) =>
        {
            p.blast_resistance = 0.0;
            p.map_color = match key {
                "zc:dead_bush" => 13,
                "zc:short_dry_grass" => 18,
                _ => 7,
            };
            p.sound = SoundGroup::Grass;
            p.ignite_odds = 60;
            p.burn_odds = 100;
            p.push = PushReaction::Destroy;
            p.spawn_surface = false;
            p.replaceable = true;
            p.drop = None; // seeds/sticks loot in items engine
        }
        "zc:dandelion"
        | "zc:golden_dandelion"
        | "zc:torchflower"
        | "zc:poppy"
        | "zc:blue_orchid"
        | "zc:allium"
        | "zc:azure_bluet"
        | "zc:red_tulip"
        | "zc:orange_tulip"
        | "zc:white_tulip"
        | "zc:pink_tulip"
        | "zc:oxeye_daisy"
        | "zc:cornflower"
        | "zc:wither_rose"
        | "zc:lily_of_the_valley" => {
            p.blast_resistance = 0.0;
            p.map_color = 7; // PLANT, not dye colour
            p.sound = SoundGroup::Grass;
            p.ignite_odds = 60;
            p.burn_odds = 100;
            p.push = PushReaction::Destroy;
            p.spawn_surface = false;
            // Small flowers are NOT #replaceable (grass is).
            p.replaceable = false;
        }
        "zc:brown_mushroom" | "zc:red_mushroom" => {
            p.blast_resistance = 0.0;
            p.map_color = if key == "zc:brown_mushroom" { 26 } else { 28 };
            p.sound = SoundGroup::Grass;
            p.push = PushReaction::Destroy;
            p.spawn_surface = false;
            p.replaceable = false;
            p.random_tick = true; // spread (behavior TODO)
        }
        "zc:gold_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 30; // GOLD
            p.sound = SoundGroup::Metal;
            p.tool_tier = crate::ToolTier::Iron;
            p.requires_correct_tool = true;
        }
        "zc:iron_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 6; // METAL
            p.sound = SoundGroup::Iron;
            p.tool_tier = crate::ToolTier::Stone;
            p.requires_correct_tool = true;
        }
        "zc:bricks" => {
            p.blast_resistance = 6.0;
            p.map_color = 28; // COLOR_RED
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:bookshelf" => {
            p.blast_resistance = 1.5;
            p.map_color = 13;
            p.sound = SoundGroup::Wood;
            p.ignite_odds = 30;
            p.burn_odds = 20;
            p.drop = Some("zc:book"); // x3 via loot arm
        }
        "zc:mossy_cobblestone" => {
            p.blast_resistance = 6.0;
            p.map_color = 11;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:diamond_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 28; // [verify diamond map]
            p.sound = SoundGroup::Metal;
            p.tool_tier = crate::ToolTier::Iron;
            p.requires_correct_tool = true;
        }
        "zc:deepslate_diamond_ore" => {
            p.blast_resistance = 3.0;
            p.map_color = 59;
            p.sound = SoundGroup::Deepslate;
            p.tool_tier = crate::ToolTier::Iron;
            p.requires_correct_tool = true;
            p.drop = Some("zc:diamond");
        }
        _ if key.starts_with("zc:farmland") => {
            p.blast_resistance = 0.6;
            p.map_color = 10; // DIRT
            p.sound = SoundGroup::Gravel;
            p.random_tick = true;
            p.drop = Some("zc:dirt");
        }
        _ if key.starts_with("zc:wheat") => {
            p.blast_resistance = 0.0;
            p.map_color = 18;
            p.sound = SoundGroup::Grass;
            p.random_tick = true;
            p.push = PushReaction::Destroy;
            p.spawn_surface = false;
            p.replaceable = false;
            p.drop = None; // age loot in items engine
        }
        "zc:redstone_ore" | "zc:deepslate_redstone_ore" => {
            p.blast_resistance = 3.0;
            p.map_color = if key.starts_with("zc:deepslate") {
                59
            } else {
                11
            };
            p.sound = if key.starts_with("zc:deepslate") {
                SoundGroup::Deepslate
            } else {
                SoundGroup::Stone
            };
            p.tool_tier = crate::ToolTier::Iron;
            p.requires_correct_tool = true;
            p.drop = Some("zc:redstone"); // 4-5 via loot arm
        }
        "zc:clay" => {
            p.blast_resistance = 0.6;
            p.map_color = 9; // CLAY
            p.sound = SoundGroup::Gravel;
            p.drop = Some("zc:clay_ball"); // x4 via loot arm
        }
        "zc:terracotta" => {
            p.blast_resistance = 4.2;
            p.map_color = 15; // COLOR_ORANGE [verify]
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:stone_bricks"
        | "zc:mossy_stone_bricks"
        | "zc:cracked_stone_bricks"
        | "zc:chiseled_stone_bricks" => {
            p.blast_resistance = 6.0;
            p.map_color = 11;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:netherrack" => {
            p.blast_resistance = 0.4;
            p.map_color = 35; // NETHER
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:soul_sand" => {
            p.blast_resistance = 0.5;
            p.map_color = 26;
            p.sound = SoundGroup::Sand;
        }
        "zc:glowstone" => {
            p.blast_resistance = 0.3;
            p.map_color = 2; // SAND
            p.sound = SoundGroup::Glass;
            p.drop = Some("zc:glowstone_dust"); // 2-4 via loot arm
        }
        "zc:melon" => {
            p.blast_resistance = 1.0;
            p.map_color = 19;
            p.sound = SoundGroup::Wood;
            p.drop = Some("zc:melon_slice"); // 3-7 via loot arm
        }
        "zc:mycelium" => {
            p.blast_resistance = 0.6;
            p.map_color = 24;
            p.sound = SoundGroup::Grass;
            p.drop = Some("zc:dirt"); // silk self-drop later
        }
        "zc:nether_bricks" => {
            p.blast_resistance = 6.0;
            p.map_color = 28;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:pumpkin" | "zc:carved_pumpkin" => {
            p.blast_resistance = 1.0;
            p.map_color = 15;
            p.sound = SoundGroup::Wood;
        }
        "zc:hay_block" => {
            p.blast_resistance = 0.5;
            p.map_color = 18;
            p.sound = SoundGroup::Grass;
            p.ignite_odds = 60;
            p.burn_odds = 20;
        }
        "zc:bone_block" => {
            p.blast_resistance = 2.0;
            p.map_color = 2; // SAND
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:end_stone" | "zc:end_stone_bricks" => {
            p.blast_resistance = 9.0;
            p.map_color = 2; // SAND
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:prismarine" | "zc:prismarine_bricks" | "zc:dark_prismarine" => {
            p.blast_resistance = 6.0;
            p.map_color = 23; // COLOR_CYAN [bricks/dark verify]
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:smooth_quartz" => {
            p.blast_resistance = 6.0;
            p.map_color = 14;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:magma_block" => {
            p.blast_resistance = 0.5;
            p.map_color = 35; // NETHER
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:nether_wart_block" => {
            p.blast_resistance = 1.0;
            p.map_color = 28;
            p.sound = SoundGroup::Grass;
        }
        "zc:purpur_block" | "zc:purpur_pillar" => {
            p.blast_resistance = 6.0;
            p.map_color = 24;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:quartz_block" | "zc:chiseled_quartz_block" | "zc:quartz_pillar" => {
            p.blast_resistance = 0.8;
            p.map_color = 14;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        _ if key.ends_with("_concrete") => {
            p.blast_resistance = 1.8;
            p.map_color = concrete_map_color(key);
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        _ if key.ends_with("_concrete_powder") => {
            p.blast_resistance = 0.5;
            p.map_color = concrete_map_color(key.strip_suffix("_powder").unwrap_or(key));
            p.sound = SoundGroup::Sand;
            p.gravity = true;
        }
        _ if key.ends_with("_terracotta") && !key.contains("glazed") => {
            p.blast_resistance = 4.2;
            p.map_color = terracotta_map_color(key);
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        _ if key.contains("_glazed_terracotta") => {
            p.blast_resistance = 1.4;
            p.map_color = concrete_map_color(key.strip_suffix("_glazed_terracotta").map_or(
                key,
                |c| match c {
                    "zc:white" => "zc:white_concrete",
                    "zc:orange" => "zc:orange_concrete",
                    "zc:magenta" => "zc:magenta_concrete",
                    "zc:light_blue" => "zc:light_blue_concrete",
                    "zc:yellow" => "zc:yellow_concrete",
                    "zc:lime" => "zc:lime_concrete",
                    "zc:pink" => "zc:pink_concrete",
                    "zc:gray" => "zc:gray_concrete",
                    "zc:light_gray" => "zc:light_gray_concrete",
                    "zc:cyan" => "zc:cyan_concrete",
                    "zc:purple" => "zc:purple_concrete",
                    "zc:blue" => "zc:blue_concrete",
                    "zc:brown" => "zc:brown_concrete",
                    "zc:green" => "zc:green_concrete",
                    "zc:red" => "zc:red_concrete",
                    _ => "zc:black_concrete",
                },
            ));
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        _ if key.ends_with("_stained_glass") => {
            p.blast_resistance = 0.3;
            p.map_color =
                concrete_map_color(key.strip_suffix("_stained_glass").map_or(key, |c| match c {
                    "zc:white" => "zc:white_concrete",
                    "zc:orange" => "zc:orange_concrete",
                    "zc:magenta" => "zc:magenta_concrete",
                    "zc:light_blue" => "zc:light_blue_concrete",
                    "zc:yellow" => "zc:yellow_concrete",
                    "zc:lime" => "zc:lime_concrete",
                    "zc:pink" => "zc:pink_concrete",
                    "zc:gray" => "zc:gray_concrete",
                    "zc:light_gray" => "zc:light_gray_concrete",
                    "zc:cyan" => "zc:cyan_concrete",
                    "zc:purple" => "zc:purple_concrete",
                    "zc:blue" => "zc:blue_concrete",
                    "zc:brown" => "zc:brown_concrete",
                    "zc:green" => "zc:green_concrete",
                    "zc:red" => "zc:red_concrete",
                    _ => "zc:black_concrete",
                }));
            p.sound = SoundGroup::Glass;
            p.drop = None; // no drop without silk
            p.spawn_surface = false;
        }
        _ if key.ends_with("_carpet") => {
            p.blast_resistance = 0.1;
            p.map_color = wool_map_color(key.strip_suffix("_carpet").map_or(key, |c| match c {
                "zc:white" => "zc:white_wool",
                "zc:orange" => "zc:orange_wool",
                "zc:magenta" => "zc:magenta_wool",
                "zc:light_blue" => "zc:light_blue_wool",
                "zc:yellow" => "zc:yellow_wool",
                "zc:lime" => "zc:lime_wool",
                "zc:pink" => "zc:pink_wool",
                "zc:gray" => "zc:gray_wool",
                "zc:light_gray" => "zc:light_gray_wool",
                "zc:cyan" => "zc:cyan_wool",
                "zc:purple" => "zc:purple_wool",
                "zc:blue" => "zc:blue_wool",
                "zc:brown" => "zc:brown_wool",
                "zc:green" => "zc:green_wool",
                "zc:red" => "zc:red_wool",
                _ => "zc:black_wool",
            }));
            p.sound = SoundGroup::Wool;
            p.ignite_odds = 60;
            p.burn_odds = 20;
            p.spawn_surface = false;
        }
        "zc:redstone_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 28;
            p.sound = SoundGroup::Metal;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:emerald_ore" => {
            p.blast_resistance = 3.0;
            p.map_color = 11;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Iron;
            p.requires_correct_tool = true;
            p.drop = Some("zc:emerald");
        }
        "zc:deepslate_emerald_ore" => {
            p.blast_resistance = 3.0;
            p.map_color = 59;
            p.sound = SoundGroup::Deepslate;
            p.tool_tier = crate::ToolTier::Iron;
            p.requires_correct_tool = true;
            p.drop = Some("zc:emerald");
        }
        "zc:emerald_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 19;
            p.sound = SoundGroup::Metal;
            p.tool_tier = crate::ToolTier::Iron;
            p.requires_correct_tool = true;
        }
        "zc:coal_block"
        | "zc:blackstone"
        | "zc:polished_blackstone"
        | "zc:polished_blackstone_bricks"
        | "zc:gilded_blackstone"
        | "zc:cracked_polished_blackstone_bricks" => {
            p.blast_resistance = 6.0;
            p.map_color = 29;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:basalt" | "zc:smooth_basalt" => {
            p.blast_resistance = 4.2;
            p.map_color = 29;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:copper_ore" => {
            p.blast_resistance = 3.0;
            p.map_color = 11;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Stone;
            p.requires_correct_tool = true;
            p.drop = Some("zc:raw_copper"); // 2-5 via loot arm
        }
        "zc:deepslate_copper_ore" => {
            p.blast_resistance = 3.0;
            p.map_color = 59;
            p.sound = SoundGroup::Deepslate;
            p.tool_tier = crate::ToolTier::Stone;
            p.requires_correct_tool = true;
            p.drop = Some("zc:raw_copper"); // 2-5 via loot arm
        }
        "zc:raw_copper_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 15;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:deepslate" => {
            p.blast_resistance = 6.0;
            p.map_color = 59;
            p.sound = SoundGroup::Deepslate;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
            p.drop = Some("zc:cobbled_deepslate");
        }
        "zc:calcite" => {
            p.blast_resistance = 0.75;
            p.map_color = 36; // TERRACOTTA_WHITE
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:amethyst_block" => {
            p.blast_resistance = 1.5;
            p.map_color = 24;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:budding_amethyst" => {
            p.blast_resistance = 1.5;
            p.map_color = 24;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
            p.drop = None; // unobtainable, piston Block later
        }
        "zc:cobbled_deepslate"
        | "zc:polished_deepslate"
        | "zc:deepslate_bricks"
        | "zc:deepslate_tiles" => {
            p.blast_resistance = 6.0;
            p.map_color = 59;
            p.sound = SoundGroup::Deepslate;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:tuff" | "zc:polished_tuff" | "zc:tuff_bricks" | "zc:chiseled_tuff_bricks" => {
            p.blast_resistance = 6.0;
            p.map_color = 11;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:moss_block" => {
            p.blast_resistance = 0.1;
            p.map_color = 27;
            p.sound = SoundGroup::Grass;
        }
        "zc:dripstone_block" => {
            p.blast_resistance = 1.0;
            p.map_color = 48;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:sculk" => {
            p.blast_resistance = 0.2;
            p.map_color = 29;
            p.sound = SoundGroup::Stone;
            p.drop = None; // XP only without silk
        }
        "zc:packed_mud" => {
            p.blast_resistance = 3.0;
            p.map_color = 10;
            p.sound = SoundGroup::Stone;
        }
        "zc:mud_bricks" => {
            p.blast_resistance = 3.0;
            p.map_color = 44;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:snow_block" => {
            p.blast_resistance = 0.2;
            p.map_color = 8;
            p.sound = SoundGroup::Snow;
            p.drop = Some("zc:snowball"); // x4 via loot arm
        }
        "zc:blue_ice" => {
            p.blast_resistance = 2.8;
            p.map_color = 5;
            p.sound = SoundGroup::Glass;
            p.drop = None; // silk only
            p.friction = 0.989;
        }
        "zc:powder_snow" => {
            p.blast_resistance = 0.25;
            p.map_color = 5;
            p.sound = SoundGroup::Snow;
        }
        "zc:packed_ice" | "zc:ice" => {
            p.blast_resistance = 0.5;
            p.map_color = 5; // ICE
            p.sound = SoundGroup::Glass;
            p.drop = None; // silk only
            p.friction = 0.98;
        }
        "zc:soul_soil" => {
            p.blast_resistance = 0.5;
            p.map_color = 26;
            p.sound = SoundGroup::Sand;
        }
        "zc:warped_wart_block" => {
            p.blast_resistance = 1.0;
            p.map_color = 58;
            p.sound = SoundGroup::Grass;
        }
        "zc:shroomlight" => {
            p.blast_resistance = 1.0;
            p.map_color = 28;
            p.sound = SoundGroup::Grass;
        }
        "zc:crying_obsidian" => {
            p.blast_resistance = 1200.0;
            p.map_color = 29;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Diamond;
            p.requires_correct_tool = true;
            p.push = PushReaction::Block;
        }
        "zc:ancient_debris" => {
            p.blast_resistance = 1200.0;
            p.map_color = 29;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Diamond;
            p.requires_correct_tool = true;
        }
        "zc:netherite_block" => {
            p.blast_resistance = 1200.0;
            p.map_color = 29;
            p.sound = SoundGroup::Metal;
            p.tool_tier = crate::ToolTier::Diamond;
            p.requires_correct_tool = true;
        }
        "zc:lodestone" => {
            p.blast_resistance = 3.5;
            p.map_color = 11;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:sea_lantern" => {
            p.blast_resistance = 0.3;
            p.map_color = 8;
            p.sound = SoundGroup::Glass;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:tube_coral_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 25;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:brain_coral_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 20;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:bubble_coral_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 24;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:fire_coral_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 28;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:horn_coral_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 18;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:dead_tube_coral_block"
        | "zc:dead_brain_coral_block"
        | "zc:dead_bubble_coral_block"
        | "zc:dead_fire_coral_block"
        | "zc:dead_horn_coral_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 21;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        _ if key.contains("copper") => {
            p.blast_resistance = 6.0;
            p.map_color = 15;
            p.sound = SoundGroup::Metal;
            p.tool_tier = crate::ToolTier::Stone;
            p.requires_correct_tool = true;
        }
        "zc:pale_moss_block" => {
            p.blast_resistance = 0.1;
            p.map_color = 8;
            p.sound = SoundGroup::Grass;
        }
        "zc:creaking_heart" => {
            p.blast_resistance = 10.0;
            p.map_color = 26;
            p.sound = SoundGroup::Wood;
        }
        "zc:resin_block" => {
            p.blast_resistance = 0.0;
            p.map_color = 37;
            p.sound = SoundGroup::Stone;
        }
        "zc:resin_bricks" | "zc:chiseled_resin_bricks" => {
            p.blast_resistance = 6.0;
            p.map_color = 37;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:slime_block" => {
            p.blast_resistance = 0.0;
            p.map_color = 19;
            p.sound = SoundGroup::Grass;
            p.friction = 0.8;
        }
        "zc:honey_block" => {
            p.blast_resistance = 0.0;
            p.map_color = 15;
            p.sound = SoundGroup::Grass;
            p.friction = 0.8;
        }
        "zc:target" => {
            p.blast_resistance = 0.5;
            p.map_color = 8;
            p.sound = SoundGroup::Grass;
        }
        "zc:cartography_table"
        | "zc:fletching_table"
        | "zc:smithing_table"
        | "zc:loom"
        | "zc:barrel" => {
            p.blast_resistance = 2.5;
            p.map_color = 13;
            p.sound = SoundGroup::Wood;
        }
        "zc:cactus" => {
            p.blast_resistance = 0.4;
            p.map_color = 19;
            p.sound = SoundGroup::Grass;
        }
        "zc:rooted_dirt" => {
            p.blast_resistance = 0.5;
            p.map_color = 10;
            p.sound = SoundGroup::Gravel;
        }
        "zc:smooth_stone" | "zc:chiseled_tuff" => {
            p.blast_resistance = 6.0;
            p.map_color = 11;
            p.sound = SoundGroup::Stone;
        }
        "zc:red_sandstone"
        | "zc:chiseled_red_sandstone"
        | "zc:cut_red_sandstone"
        | "zc:smooth_red_sandstone" => {
            p.blast_resistance = 0.8;
            p.map_color = 15;
            p.sound = SoundGroup::Stone;
        }
        "zc:crimson_nylium" => {
            p.blast_resistance = 0.4;
            p.map_color = 28;
            p.sound = SoundGroup::Stone;
        }
        "zc:warped_nylium" => {
            p.blast_resistance = 0.4;
            p.map_color = 58;
            p.sound = SoundGroup::Stone;
        }
        "zc:chiseled_nether_bricks" | "zc:cracked_nether_bricks" | "zc:red_nether_bricks" => {
            p.blast_resistance = 6.0;
            p.map_color = 28;
            p.sound = SoundGroup::Stone;
        }
        "zc:crimson_planks" => {
            p.blast_resistance = 3.0;
            p.map_color = 53;
            p.sound = SoundGroup::Wood;
        }
        "zc:warped_planks" => {
            p.blast_resistance = 3.0;
            p.map_color = 55;
            p.sound = SoundGroup::Wood;
        }
        "zc:polished_basalt" => {
            p.blast_resistance = 4.2;
            p.map_color = 26;
            p.sound = SoundGroup::Stone;
        }
        "zc:quartz_bricks" => {
            p.blast_resistance = 0.8;
            p.map_color = 14;
            p.sound = SoundGroup::Stone;
        }
        "zc:infested_deepslate" => {
            p.blast_resistance = 0.75;
            p.map_color = 29;
            p.sound = SoundGroup::Deepslate;
        }
        "zc:infested_stone"
        | "zc:infested_cobblestone"
        | "zc:infested_stone_bricks"
        | "zc:infested_mossy_stone_bricks"
        | "zc:infested_cracked_stone_bricks"
        | "zc:infested_chiseled_stone_bricks" => {
            p.blast_resistance = 0.75;
            p.map_color = 11;
            p.sound = SoundGroup::Stone;
        }
        "zc:reinforced_deepslate" => {
            p.blast_resistance = 1200.0;
            p.map_color = 29;
            p.sound = SoundGroup::Deepslate;
        }
        "zc:chiseled_deepslate" | "zc:cracked_deepslate_bricks" | "zc:cracked_deepslate_tiles" => {
            p.blast_resistance = 6.0;
            p.map_color = 29;
            p.sound = SoundGroup::Deepslate;
        }
        "zc:raw_iron_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 14;
            p.sound = SoundGroup::Stone;
        }
        "zc:raw_gold_block" => {
            p.blast_resistance = 6.0;
            p.map_color = 30;
            p.sound = SoundGroup::Stone;
        }
        "zc:dried_kelp_block" => {
            p.blast_resistance = 2.5;
            p.map_color = 26;
            p.sound = SoundGroup::Grass;
        }
        "zc:honeycomb_block" => {
            p.blast_resistance = 0.6;
            p.map_color = 30;
            p.sound = SoundGroup::Wood;
        }
        "zc:nether_quartz_ore" => {
            p.blast_resistance = 3.0;
            p.map_color = 35;
            p.sound = SoundGroup::Stone;
            p.tool_tier = crate::ToolTier::Wood;
            p.requires_correct_tool = true;
            p.drop = Some("zc:quartz");
        }
        "zc:waxed_cut_copper" | "zc:waxed_chiseled_copper" | "zc:waxed_copper_grate" => {
            p.blast_resistance = 6.0;
            p.map_color = 15;
            p.sound = SoundGroup::Metal;
        }
        "zc:waxed_exposed_copper"
        | "zc:waxed_exposed_cut_copper"
        | "zc:waxed_exposed_chiseled_copper"
        | "zc:waxed_exposed_copper_grate" => {
            p.blast_resistance = 6.0;
            p.map_color = 44;
            p.sound = SoundGroup::Metal;
        }
        "zc:waxed_weathered_copper"
        | "zc:waxed_weathered_cut_copper"
        | "zc:waxed_weathered_chiseled_copper"
        | "zc:waxed_weathered_copper_grate" => {
            p.blast_resistance = 6.0;
            p.map_color = 56;
            p.sound = SoundGroup::Metal;
        }
        "zc:waxed_oxidized_copper"
        | "zc:waxed_oxidized_cut_copper"
        | "zc:waxed_oxidized_chiseled_copper"
        | "zc:waxed_oxidized_copper_grate" => {
            p.blast_resistance = 6.0;
            p.map_color = 55;
            p.sound = SoundGroup::Metal;
        }
        "zc:brown_mushroom_block" => {
            p.blast_resistance = 0.2;
            p.map_color = 26;
            p.sound = SoundGroup::Wood;
        }
        "zc:red_mushroom_block" => {
            p.blast_resistance = 0.2;
            p.map_color = 28;
            p.sound = SoundGroup::Wood;
        }
        "zc:mushroom_stem" => {
            p.blast_resistance = 0.2;
            p.map_color = 14;
            p.sound = SoundGroup::Wood;
        }
        "zc:ochre_froglight" => {
            p.blast_resistance = 0.3;
            p.map_color = 15;
            p.sound = SoundGroup::Froglight;
        }
        "zc:verdant_froglight" => {
            p.blast_resistance = 0.3;
            p.map_color = 7;
            p.sound = SoundGroup::Froglight;
        }
        "zc:pearlescent_froglight" => {
            p.blast_resistance = 0.3;
            p.map_color = 8;
            p.sound = SoundGroup::Froglight;
        }
        _ if key.starts_with("zc:oak_log")
            || key.starts_with("zc:stripped_oak_log")
            || key.starts_with("zc:oak_wood")
            || key.starts_with("zc:stripped_oak_wood") =>
        {
            p.blast_resistance = 2.0;
            // Map colour: end grain WOOD 13 on axis=y / stripped,
            // bark PODZOL 34 on lying log/wood (Minecraft).
            p.map_color = if (key.contains("axis_x") || key.contains("axis_z"))
                && !key.contains("stripped")
            {
                34
            } else {
                13
            };
            p.sound = SoundGroup::Wood;
            p.ignite_odds = 5;
            p.burn_odds = 5;
            p.drop = Some(if key.starts_with("zc:stripped_oak_wood") {
                "zc:stripped_oak_wood"
            } else if key.starts_with("zc:oak_wood") {
                "zc:oak_wood"
            } else if key.starts_with("zc:stripped_oak_log") {
                "zc:stripped_oak_log"
            } else {
                "zc:oak_log"
            });
        }
        "zc:crafting_table" => {
            p.blast_resistance = 2.5;
            p.map_color = 13;
            p.sound = SoundGroup::Wood;
            p.ignite_odds = 5;
            p.burn_odds = 20;
        }
        _ if key.contains("_leaves") => {
            p.blast_resistance = 0.2;
            p.map_color = if key.starts_with("zc:cherry_leaves") {
                20
            } else if key.starts_with("zc:pale_oak_leaves") {
                6 // METAL, not plant
            } else if key.starts_with("zc:mangrove_leaves") {
                28 // COLOR_RED
            } else {
                7
            };
            // Minecraft: grass sound type, cherry leaves dedicated.
            p.sound = if key.starts_with("zc:cherry_leaves") {
                SoundGroup::CherryLeaves
            } else if key.contains("azalea_leaves") {
                SoundGroup::AzaleaLeaves
            } else {
                SoundGroup::Grass
            };
            p.ignite_odds = 30;
            p.burn_odds = 60;
            p.random_tick = true;
            p.push = PushReaction::Destroy;
            p.spawn_surface = false;
            p.drop = None; // sapling/apple/stick loot table (items engine)
        }
        "zc:bamboo_mosaic" => {
            // Not a #planks member; planks-like props, bamboo sound.
            p.blast_resistance = 3.0;
            p.map_color = 18;
            p.sound = SoundGroup::BambooWood;
            p.ignite_odds = 5;
            p.burn_odds = 20;
            p.drop = Some("zc:bamboo_mosaic");
        }
        _ if key.starts_with("zc:pale_oak_log")
            || key.starts_with("zc:stripped_pale_oak")
            || key.starts_with("zc:pale_oak_wood") =>
        {
            p.blast_resistance = 2.0;
            // Wiki-verified pair: inner quartz 14, lying bark 11;
            // stripped forms are 14 on every axis.
            p.map_color = if key.contains("stripped") || !key.contains("axis_") {
                14
            } else {
                11
            };
            p.sound = SoundGroup::Wood;
            p.ignite_odds = 5;
            p.burn_odds = 5;
        }
        _ if key.contains("_sapling") || key.contains("propagule") => {
            p.blast_resistance = 0.0;
            p.map_color = 7;
            p.sound = SoundGroup::Grass;
            p.ignite_odds = 30;
            p.burn_odds = 60;
            p.random_tick = true;
            p.push = PushReaction::Destroy;
            p.spawn_surface = false;
            p.drop = Some(match key {
                _ if key.starts_with("zc:spruce") => "zc:spruce_sapling",
                _ if key.starts_with("zc:birch") => "zc:birch_sapling",
                _ if key.starts_with("zc:jungle") => "zc:jungle_sapling",
                _ if key.starts_with("zc:acacia") => "zc:acacia_sapling",
                _ if key.starts_with("zc:cherry") => "zc:cherry_sapling",
                _ if key.starts_with("zc:dark_oak") => "zc:dark_oak_sapling",
                _ if key.starts_with("zc:pale_oak") => "zc:pale_oak_sapling",
                _ if key.starts_with("zc:mangrove") => "zc:mangrove_propagule",
                _ => "zc:oak_sapling",
            });
        }
        _ if key.ends_with("_planks")
            || key == "zc:oak_slab_bottom"
            || key == "zc:oak_slab_top" =>
        {
            p.blast_resistance = 3.0;
            // Per-species map colours (Wiki planks table; clone traps:
            // birch 2, cherry 36, acacia 15 - never copy oak 13).
            p.map_color = match key {
                "zc:spruce_planks" => 34,
                "zc:birch_planks" => 2,
                "zc:jungle_planks" => 10,
                "zc:acacia_planks" => 15,
                "zc:cherry_planks" => 36,
                "zc:dark_oak_planks" => 26,
                "zc:pale_oak_planks" => 14,
                "zc:mangrove_planks" => 28,
                // Bamboo: COLOR_YELLOW 18 (analyses conflicted 18 vs 22;
                // 22 is light gray, wrong for bamboo - verify before --).
                "zc:bamboo_planks" => 18,
                _ => 13,
            };
            p.sound = if key == "zc:bamboo_planks" {
                SoundGroup::BambooWood
            } else {
                SoundGroup::Wood
            };
            p.ignite_odds = 5;
            p.burn_odds = 20;
            p.drop = Some(if key.ends_with("_planks") {
                key
            } else {
                "zc:oak_slab"
            });
            // Bottom slabs are spawn-proof in Minecraft; top slabs are not.
            p.spawn_surface = key != "zc:oak_slab_bottom";
        }
        "zc:glass" => {
            p.blast_resistance = 0.3;
            p.sound = SoundGroup::Glass;
            p.spawn_surface = false;
            p.sight_opaque = true;
            p.drop = None; // silk touch only
        }
        "zc:coal_ore"
        | "zc:deepslate_coal_ore"
        | "zc:iron_ore"
        | "zc:deepslate_iron_ore"
        | "zc:gold_ore"
        | "zc:deepslate_gold_ore"
        | "zc:nether_gold_ore"
        | "zc:diamond_ore" => {
            p.blast_resistance = 3.0;
            // Deepslate variants map DEEPSLATE 59, nether gold 35
            // [verify], plain ores STONE 11.
            p.map_color = if key.starts_with("zc:deepslate_") {
                59
            } else if key == "zc:nether_gold_ore" {
                35
            } else {
                11
            };
            if key.starts_with("zc:deepslate_") {
                p.sound = SoundGroup::Deepslate;
            }
            p.requires_correct_tool = true;
            // Explicit per-ore tier: nether gold is any-pickaxe
            // (wood), unlike gold_ore iron - no fallthrough defaults.
            p.tool_tier = match key {
                "zc:coal_ore" | "zc:deepslate_coal_ore" | "zc:nether_gold_ore" => ToolTier::Wood,
                "zc:iron_ore" | "zc:deepslate_iron_ore" => ToolTier::Stone,
                _ => ToolTier::Iron,
            };
            p.drop = Some(match key {
                "zc:coal_ore" | "zc:deepslate_coal_ore" => "zc:coal",
                "zc:iron_ore" | "zc:deepslate_iron_ore" => "zc:raw_iron",
                "zc:gold_ore" | "zc:deepslate_gold_ore" => "zc:raw_gold",
                "zc:nether_gold_ore" => "zc:gold_nugget",
                _ => "zc:diamond",
            });
        }
        "zc:torch" => {
            p.sound = SoundGroup::Wood;
            p.push = PushReaction::Destroy;
            p.spawn_surface = false;
        }
        "zc:lantern" => {
            p.blast_resistance = 3.5;
            p.sound = SoundGroup::Metal;
            p.spawn_surface = false;
        }
        "zc:redstone_lamp" | "zc:redstone_lamp_lit" => {
            p.blast_resistance = 0.3;
            p.sound = SoundGroup::Glass;
            p.drop = Some("zc:redstone_lamp");
        }
        "zc:obsidian" => {
            p.blast_resistance = 1200.0;
            p.map_color = 29;
            p.tool_tier = ToolTier::Diamond;
            p.requires_correct_tool = true;
            p.push = PushReaction::Block;
        }
        "zc:tnt" => {
            p.blast_resistance = 0.0;
            p.sound = SoundGroup::Grass;
            p.ignite_odds = 15;
            p.burn_odds = 100;
        }
        "zc:tnt_primed" => {
            p.drop = None;
            p.spawn_surface = false;
        }
        "zc:granite"
        | "zc:polished_granite"
        | "zc:diorite"
        | "zc:polished_diorite"
        | "zc:andesite"
        | "zc:polished_andesite" => {
            p.blast_resistance = 6.0;
            p.map_color = match key {
                "zc:granite" | "zc:polished_granite" => 10,
                "zc:diorite" | "zc:polished_diorite" => 14,
                _ => 11,
            };
            p.sound = SoundGroup::Stone;
            p.tool_tier = ToolTier::Wood;
            p.requires_correct_tool = true;
        }
        "zc:coarse_dirt" => {
            p.blast_resistance = 0.5;
            p.map_color = 10;
            p.sound = SoundGroup::Gravel;
        }
        "zc:podzol" | "zc:podzol_snowy" => {
            p.blast_resistance = 0.5;
            p.map_color = 34;
            p.sound = SoundGroup::Gravel;
            p.drop = Some("zc:dirt");
        }
        _ if key.starts_with("zc:water") || key.starts_with("zc:lava") => {
            p.blast_resistance = 100.0;
            p.sound = SoundGroup::None;
            p.push = PushReaction::Destroy;
            p.replaceable = true;
            p.spawn_surface = false;
            p.drop = None;
        }
        _ if key.starts_with("zc:redstone_wire") => {
            p.push = PushReaction::Destroy;
            p.replaceable = true;
            p.spawn_surface = false;
            p.drop = Some("zc:redstone");
        }
        _ if key.starts_with("zc:redstone_torch") => {
            p.push = PushReaction::Destroy;
            p.spawn_surface = false;
            p.drop = Some("zc:redstone_torch");
        }
        _ if key.starts_with("zc:lever") => {
            def.hardness = 0.5;
            p.blast_resistance = 0.5;
            p.push = PushReaction::Destroy;
            p.spawn_surface = false;
            p.drop = Some("zc:lever");
        }
        _ if key.contains("piston_head") => {
            p.blast_resistance = 1.5;
            p.drop = None;
        }
        _ if family == "piston" || key.starts_with("zc:sticky_piston") => {
            p.blast_resistance = 1.5;
            p.drop = Some(if key.starts_with("zc:sticky") {
                "zc:sticky_piston"
            } else {
                "zc:piston"
            });
        }
        _ if key.contains("command_block") => {
            p.blast_resistance = 3_600_000.0;
            p.push = PushReaction::Block;
            p.drop = None;
        }
        _ => {}
    }
    if key == "zc:dirt_path" {
        p.blast_resistance = 0.65;
        p.map_color = 10;
        p.sound = SoundGroup::Grass;
        p.drop = Some("zc:dirt");
        p.spawn_surface = false;
    } else if key == "zc:note_block/powered" {
        p.blast_resistance = 0.8;
        p.map_color = 13;
        p.sound = SoundGroup::Wood;
        p.drop = Some("zc:note_block");
    } else if let Some(base) = key
        .strip_suffix("_bottom")
        .or_else(|| key.strip_suffix("_top"))
        .or_else(|| key.strip_suffix("_double"))
    {
        if base.ends_with("_slab") {
            p.drop = Some(base);
            p.spawn_surface = !key.ends_with("_bottom");
            if p.blast_resistance == 0.0 {
                p.blast_resistance = if def.tool == ToolTag::Axe { 3.0 } else { 6.0 };
            }
        }
    }
    // Descriptor is map-colour authority for log families (wood
    // form constant cannot be derived in per-species arms).
    if let Some(color) = log_map_color_for_key(key) {
        p.map_color = color;
    }
}

/// Map colour by block key for log-family keys, else `None`.
fn log_map_color_for_key(key: &str) -> Option<u8> {
    let base = key.strip_prefix("zc:")?.split('/').next()?;
    let lying = key.contains("axis_x") || key.contains("axis_z");
    let (stripped, rest) = match base.strip_prefix("stripped_") {
        Some(r) => (true, r),
        None => (false, base),
    };
    let (species_name, form) = if let Some(n) = rest.strip_suffix("_log") {
        (n, u8::from(stripped))
    } else {
        (rest.strip_suffix("_wood")?, if stripped { 3 } else { 2 })
    };
    let sp = WOOD_SPECIES.iter().find(|sp| sp.name == species_name)?;
    Some(match form {
        0 if lying => sp.map_bark,
        2 => sp.map_wood,
        _ => sp.map_inner,
    })
}
