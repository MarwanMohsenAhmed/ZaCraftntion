//! Integration tests for Wave B: all 93 remaining ITEM-LIST logic items,
//! enchantments system (table, anvil, books, 42 enchants, modifiers),
//! villager trading stub, and remaining recipes.

use zc_items::*;
use zc_registry::{builtin, Registry};

const WAVE_B_93_KEYS: &[&str] = &[
    "snowball",
    "egg",
    "blue_egg",
    "brown_egg",
    "armor_stand",
    "totem_of_undying",
    "goat_horn",
    "saddle",
    "wolf_armor",
    "leather_horse_armor",
    "copper_horse_armor",
    "iron_horse_armor",
    "golden_horse_armor",
    "diamond_horse_armor",
    "writable_book",
    "written_book",
    "enchanted_book",
    "knowledge_book",
    "debug_stick",
    "bundle",
    "white_bundle",
    "white_harness",
    "orange_bundle",
    "orange_harness",
    "magenta_bundle",
    "magenta_harness",
    "light_blue_bundle",
    "light_blue_harness",
    "yellow_bundle",
    "yellow_harness",
    "lime_bundle",
    "lime_harness",
    "pink_bundle",
    "pink_harness",
    "gray_bundle",
    "gray_harness",
    "light_gray_bundle",
    "light_gray_harness",
    "cyan_bundle",
    "cyan_harness",
    "purple_bundle",
    "purple_harness",
    "blue_bundle",
    "blue_harness",
    "brown_bundle",
    "brown_harness",
    "green_bundle",
    "green_harness",
    "red_bundle",
    "red_harness",
    "black_bundle",
    "black_harness",
    "minecart",
    "chest_minecart",
    "furnace_minecart",
    "tnt_minecart",
    "hopper_minecart",
    "command_block_minecart",
    "oak_boat",
    "oak_chest_boat",
    "spruce_boat",
    "spruce_chest_boat",
    "birch_boat",
    "birch_chest_boat",
    "jungle_boat",
    "jungle_chest_boat",
    "acacia_boat",
    "acacia_chest_boat",
    "dark_oak_boat",
    "dark_oak_chest_boat",
    "mangrove_boat",
    "mangrove_chest_boat",
    "cherry_boat",
    "cherry_chest_boat",
    "pale_oak_boat",
    "pale_oak_chest_boat",
    "bamboo_raft",
    "bamboo_chest_raft",
    "fire_charge",
    "wind_charge",
    "firework_rocket",
    "firework_star",
    "compass",
    "recovery_compass",
    "clock",
    "map",
    "filled_map",
    "lead",
    "name_tag",
    "item_frame",
    "glow_item_frame",
    "painting",
    "end_crystal",
];

#[test]
fn all_93_wave_b_items_registered_and_classified() {
    assert_eq!(WAVE_B_93_KEYS.len(), 93);
    for &bare in WAVE_B_93_KEYS {
        let full = format!("zc:{bare}");
        assert!(
            item_by_key(&full).is_some(),
            "Wave B item {full} missing from ITEMS"
        );
        assert!(
            wave_b_item_category(&full).is_some(),
            "Wave B item {full} has no logic category"
        );
    }
}

#[test]
fn throwables_fireworks_and_bundles() {
    // Snowball deals 3 damage to blazes, 0 to normal mobs.
    let snow_blaze = resolve_throwable_impact(ThrowableKind::Snowball, true, 100);
    assert_eq!(snow_blaze.entity_damage, 3.0);
    assert_eq!(
        resolve_throwable_impact(ThrowableKind::Snowball, false, 100).entity_damage,
        0.0
    );

    // Eggs hatch temperate/cold/warm variants deterministically.
    assert_eq!(
        resolve_throwable_impact(ThrowableKind::Egg, false, 0).hatched_chicks,
        4
    );
    assert_eq!(
        resolve_throwable_impact(ThrowableKind::BlueEgg, false, 10).chick_variant,
        Some("cold")
    );
    assert_eq!(
        resolve_throwable_impact(ThrowableKind::BrownEgg, false, 10).chick_variant,
        Some("warm")
    );
    assert_eq!(
        resolve_throwable_impact(ThrowableKind::Egg, false, 200).hatched_chicks,
        0
    );

    // Fire charge ignites; wind charge triggers redstone burst.
    assert!(resolve_throwable_impact(ThrowableKind::FireCharge, false, 0).ignites_block);
    assert!(resolve_throwable_impact(ThrowableKind::WindCharge, false, 0).triggers_redstone_burst);

    // Firework rocket: elytra boost vs burst damage with stars.
    let star = FireworkStar {
        shape: FireworkShape::Star,
        color_rgb: 0xFF_00_00,
        fade_rgb: Some(0xFF_FF_00),
        twinkle: true,
        trail: false,
    };
    let rocket = FireworkRocket {
        flight_duration: 2,
        stars: vec![star, star],
    };
    let glide = use_firework_rocket(&rocket, true);
    assert!(glide.elytra_boost_speed > 1.5);
    assert_eq!(glide.fuse_ticks, 30);
    assert_eq!(glide.burst_damage, 7.0);

    // Bundles: 64-weight cap, 16-stack items cost 4 each, LIFO pop.
    let mut bundle = BundleContents::default();
    let mut pearls = ItemStack::new(item_by_key("zc:ender_pearl").unwrap(), 10); // 10 * 4 = 40 weight
    assert_eq!(bundle.insert(&mut pearls), 10);
    assert_eq!(pearls.count, 0);
    assert_eq!(bundle.weight(), 40);
    let mut dirt = ItemStack::new(item_by_key("zc:dirt").unwrap(), 30); // only 24 fit
    assert_eq!(bundle.insert(&mut dirt), 24);
    assert_eq!(dirt.count, 6);
    assert!(bundle.is_full());
    let popped = bundle.remove_last().unwrap();
    assert_eq!(popped.count, 24);
    assert_eq!(bundle.weight(), 40);
}

#[test]
#[allow(clippy::too_many_lines)]
fn mount_gear_vehicles_books_navigation_and_entities() {
    let reg = Registry::builtin();

    // Mount gear: saddle, horse armor, wolf armor, harness.
    let mut horse_gear = MountEquipment::default();
    equip_mount_gear(
        MountKind::Horse,
        &mut horse_gear,
        single_stack_by_key("zc:saddle").unwrap(),
    )
    .unwrap();
    equip_mount_gear(
        MountKind::Horse,
        &mut horse_gear,
        single_stack_by_key("zc:diamond_horse_armor").unwrap(),
    )
    .unwrap();
    assert!(horse_gear.saddle);
    assert_eq!(horse_armor_defense("zc:diamond_horse_armor"), Some(11));

    let mut wolf_gear = MountEquipment::default();
    equip_mount_gear(
        MountKind::Wolf,
        &mut wolf_gear,
        single_stack_by_key("zc:wolf_armor").unwrap(),
    )
    .unwrap();
    assert_eq!(absorb_wolf_armor_damage(&mut wolf_gear, 20), (0, false));
    assert_eq!(absorb_wolf_armor_damage(&mut wolf_gear, 50), (6, true));
    assert!(wolf_gear.wolf_armor.is_none());

    let mut ghast_gear = MountEquipment::default();
    equip_mount_gear(
        MountKind::HappyGhast,
        &mut ghast_gear,
        single_stack_by_key("zc:cyan_harness").unwrap(),
    )
    .unwrap();
    assert!(ghast_gear.harness.is_some());

    // Minecart placement & TNT fuse.
    assert!(place_minecart_on_rail(&reg, "zc:tnt_minecart", builtin::STONE, [0.0; 3]).is_err());
    let rail_state = reg.id_by_key("zc:rail").unwrap();
    let mut cart =
        place_minecart_on_rail(&reg, "zc:tnt_minecart", rail_state, [0.0, 64.0, 0.0]).unwrap();
    cart.vel = [0.1, 0.0, 0.0];
    cart.fuse_ticks = Some(2);
    assert!(!step_minecart(&mut cart, true));
    assert!(step_minecart(&mut cart, true));

    // Boats & bamboo raft.
    let mut raft = place_boat("zc:bamboo_chest_raft", [0.0, 63.0, 0.0], 0.0).unwrap();
    assert!(raft.spec.is_raft && raft.spec.has_chest);
    assert_eq!(raft.max_passengers, 1);
    step_boat(&mut raft, 1.0, 0.0, true);
    assert!(raft.pos[2] > 0.0);

    // Books & debug stick.
    let mut wb = WritableBook::default();
    wb.set_page(0, "Hello ZaCraftntion".to_owned()).unwrap();
    let signed = wb
        .sign("Guide".to_owned(), "Steve".to_owned())
        .expect("sign");
    let copy1 = signed.copy_book().unwrap();
    let copy2 = copy1.copy_book().unwrap();
    assert_eq!(copy2.generation, 2);
    assert!(copy2.copy_book().is_err());

    let kb = KnowledgeBook {
        recipes: vec!["zc:anvil", "zc:beacon"],
    };
    let mut unlocked = vec!["zc:anvil"];
    assert_eq!(use_knowledge_book(&kb, &mut unlocked), 1);
    assert_eq!(unlocked.len(), 2);

    let wheat0 = reg.id_by_key("zc:wheat/a0").unwrap();
    let wheat1 = debug_stick_cycle_state(&reg, wheat0).expect("cycles wheat age");
    assert_ne!(wheat1, wheat0);

    // Navigation, clock & maps.
    let angle = compass_angle_rad([0.0, 0.0], [10.0, 0.0]);
    assert!((angle - std::f32::consts::FRAC_PI_2).abs() < 1e-4);
    assert!(recovery_compass_angle_rad(0, [0.0, 0.0], Some((1, [5.0, 5.0]))).is_none());
    assert!(recovery_compass_angle_rad(0, [0.0, 0.0], Some((0, [5.0, 5.0]))).is_some());
    assert_eq!(clock_dial(6000).1, ClockPhase::Day);
    assert_eq!(clock_dial(18000).1, ClockPhase::Night);

    let mut fmap = activate_empty_map(1, 10, -20);
    fmap.zoom_out().unwrap();
    assert_eq!(fmap.scale, 1);
    fmap.lock();
    assert!(fmap.zoom_out().is_err());

    // Totem, goat horn, armor stand, lead, name tag, item frame, painting, end crystal.
    let mut offhand = single_stack_by_key("zc:totem_of_undying");
    let mut effects = ActiveEffects::default();
    let rescue = try_trigger_totem_of_undying(&mut offhand, 4.0, 10.0, &mut effects);
    assert!(rescue.triggered);
    assert_eq!(rescue.resulting_health, 1.0);
    assert!(offhand.is_none());
    assert!(effects.has(StatusEffectKind::Regeneration));
    assert!(effects.has(StatusEffectKind::Absorption));
    assert!(effects.has(StatusEffectKind::FireResistance));

    let mut horn = GoatHornState {
        variant: GoatHornVariant::Ponder,
        cooldown_ticks: 0,
    };
    assert_eq!(horn.blow(), Some(3));
    assert_eq!(horn.blow(), None);
    for _ in 0..GOAT_HORN_COOLDOWN_TICKS {
        horn.tick();
    }
    assert_eq!(horn.blow(), Some(3));

    let mut stand = ArmorStandState::default();
    stand
        .equip_armor(single_stack_by_key("zc:iron_helmet").unwrap())
        .unwrap();
    assert!(stand.take_armor(ArmorSlot::Helmet).is_some());

    let mut lead = LeadState::attach(42, [0.0, 64.0, 0.0]);
    assert!(!lead.step_check_snap([5.0, 64.0, 0.0]));
    assert!(lead.step_check_snap([12.0, 64.0, 0.0]));
    assert!(!lead.active);

    assert!(apply_name_tag("   ").is_err());
    assert_eq!(
        apply_name_tag("Dinnerbone").unwrap(),
        ("Dinnerbone".to_owned(), true)
    );

    let mut frame = ItemFrameState::new(true);
    assert_eq!(frame.comparator_signal(), 0);
    assert!(frame.interact(single_stack_by_key("zc:diamond")));
    assert_eq!(frame.comparator_signal(), 1);
    assert!(!frame.interact(None));
    assert_eq!(frame.comparator_signal(), 2);

    let motif = select_painting_motif(4, 4, 0).unwrap();
    assert_eq!((motif.width, motif.height), (4, 4));

    assert!(place_end_crystal(builtin::STONE, [0.0; 3]).is_err());
    let crystal = place_end_crystal(builtin::OBSIDIAN, [0.0, 65.0, 0.0]).unwrap();
    assert_eq!(crystal.explosion_power, 6.0);
}

#[test]
fn enchantments_table_anvil_books_and_modifiers() {
    assert_eq!(ALL_ENCHANTMENTS.len(), 42);
    assert!(Enchantment::SilkTouch.conflicts_with(Enchantment::Fortune));
    assert!(Enchantment::Sharpness.conflicts_with(Enchantment::Smite));
    assert!(Enchantment::Protection.conflicts_with(Enchantment::BlastProtection));
    assert!(Enchantment::Infinity.conflicts_with(Enchantment::Mending));

    // Enchanting table offers scale with bookshelves and deduct lapis + XP.
    let pick_id = item_by_key("zc:diamond_pickaxe").unwrap();
    let offers_0 = generate_table_offers(pick_id, 0, 12345);
    let offers_15 = generate_table_offers(pick_id, 15, 12345);
    let top_15 = offers_15[2].as_ref().expect("slot 3 offer");
    let top_0 = offers_0[2].as_ref().expect("slot 3 offer");
    assert!(top_15.required_level >= top_0.required_level);
    assert_eq!(top_15.lapis_cost, 3);

    let mut xp = XpState {
        level: 30,
        xp_in_level: 0,
        total_xp: 1395,
    };
    let mut lapis = 5_u8;
    let rolled = apply_table_offer(top_15, &mut xp, &mut lapis, false).unwrap();
    assert!(!rolled.is_empty());
    assert_eq!(xp.level, 27);
    assert_eq!(lapis, 2);

    // Anvil: apply enchanted book to sword, rename, and verify prior work penalty & TooExpensive.
    let sword = single_stack_by_key("zc:diamond_sword").unwrap();
    let book_stack = single_stack_by_key("zc:enchanted_book").unwrap();
    let sharp_book = EnchantedBook::single(Enchantment::Sharpness, 4);

    let left = AnvilInput {
        item: sword,
        enchantments: ItemEnchantments::default(),
        prior_work_penalty: 0,
        custom_name: None,
    };
    let right = AnvilInput {
        item: book_stack,
        enchantments: sharp_book.stored,
        prior_work_penalty: 0,
        custom_name: None,
    };
    let combined = anvil_combine(&left, Some(&right), Some("Excalibur"), false).unwrap();
    assert_eq!(combined.enchantments.level_of(Enchantment::Sharpness), 4);
    assert_eq!(combined.custom_name.as_deref(), Some("Excalibur"));
    assert_eq!(combined.prior_work_penalty, 1);

    let expensive_left = AnvilInput {
        item: sword,
        enchantments: combined.enchantments.clone(),
        prior_work_penalty: 39,
        custom_name: None,
    };
    assert!(matches!(
        anvil_combine(&expensive_left, None, Some("TooCostly"), false),
        Err(AnvilError::TooExpensive(_))
    ));
    assert!(anvil_combine(&expensive_left, None, Some("TooCostly"), true).is_ok());

    // Modifiers: Sharpness/Smite, Protection EPF cap, Efficiency, Unbreaking, Fortune, Power.
    assert!((melee_enchant_damage_bonus(&combined.enchantments, false, false) - 2.5).abs() < 1e-4);
    let mut prot = ItemEnchantments::default();
    prot.add_or_upgrade(Enchantment::Protection, 4);
    let mut ff = ItemEnchantments::default();
    ff.add_or_upgrade(Enchantment::FeatherFalling, 4);
    assert_eq!(
        protection_epf(&[&prot, &prot, &prot, &ff], DamageKind::Fall),
        20
    );
    assert!((apply_protection_epf(10.0, 20) - 2.0).abs() < 1e-4);
    assert_eq!(efficiency_speed_bonus(5), 26.0);
    assert!(unbreaking_skips_damage(3, false, 1));
    assert!(!unbreaking_skips_damage(3, false, 0));
    assert_eq!(fortune_bonus_drops(3, 4), 3);
    assert!((power_bow_damage_multiplier(5) - 2.5).abs() < 1e-4);
}

#[test]
fn villager_trading_and_wave_b_recipes() {
    let mut farmer = VillagerMerchant::new(VillagerProfession::Farmer, 7);
    let mut inv = Inventory::new();
    let wheat = item_by_key("zc:wheat").unwrap();
    let emerald = item_by_key("zc:emerald").unwrap();
    inv.add(ItemStack::new(wheat, 64));
    inv.add(ItemStack::new(wheat, 64));

    // Trade 5 times (2 XP each = 10 XP -> levels up to Apprentice).
    let mut leveled = false;
    for _ in 0..5 {
        let res = farmer.execute_trade(0, &mut inv).unwrap();
        if res.leveled_up {
            leveled = true;
        }
    }
    assert!(leveled);
    assert_eq!(farmer.level, VillagerLevel::Apprentice);
    assert_eq!(inv.count_of(emerald), 5);
    assert!(farmer.offers.len() >= 4);

    // Exhaust offer and restock.
    farmer.offers[0].uses = farmer.offers[0].max_uses;
    assert_eq!(
        farmer.execute_trade(0, &mut inv),
        Err(TradeError::OfferExhausted)
    );
    farmer.restock();
    assert_eq!(farmer.offers[0].uses, 0);

    // Verify WanderingTrader offers resolve cleanly.
    let trader = VillagerMerchant::new(VillagerProfession::WanderingTrader, 99);
    assert_eq!(trader.offers.len(), 4);
    for o in &trader.offers {
        assert!(item_by_key(o.cost_a.0).is_some());
        assert!(item_by_key(o.result.0).is_some());
    }

    // Verify total recipes count and craftability of Wave B recipes.
    assert_eq!(RECIPES.len(), 321);
    let mut c_inv = Inventory::new();
    c_inv.add(ItemStack::new(item_by_key("zc:bundle").unwrap(), 1));
    c_inv.add(ItemStack::new(item_by_key("zc:red_dye").unwrap(), 1));
    let (res, cnt, _) = c_inv.craft_first(false).unwrap();
    assert_eq!((res, cnt), ("zc:red_bundle", 1));
}
