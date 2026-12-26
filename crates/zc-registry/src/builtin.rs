//! Built-in seed block set and stable ID constants for [`Registry::builtin`].

use crate::{
    face_mask, BlockDef, BlockProps, BlockShape, BlockStateId, PushReaction, Registry,
    RegistryBuilder, RenderLayer, SoundGroup, ToolTag, ToolTier,
};

/// Total number of block states in [`Registry::builtin`] (air + 123 blocks,
/// including fluid levels, redstone wire powers, piston orientations, and
/// command blocks).
pub const BUILTIN_COUNT: usize = 1053;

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

static BUILTIN_DEFS: [BlockDef; 1052] = [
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

const _: () = assert!(BUILTIN_DEFS.len() + 1 == BUILTIN_COUNT);

pub(crate) fn build_builtin_registry() -> Registry {
    let mut b = RegistryBuilder::with_capacity(BUILTIN_COUNT);
    for mut def in BUILTIN_DEFS {
        apply_minecraft_props(&mut def);
        b.register(def)
            .expect("built-in block definitions are statically valid");
    }
    b.build()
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
