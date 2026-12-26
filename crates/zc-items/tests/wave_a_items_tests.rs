//! Wave A items phase integration tests: full catalog coverage, item logic
//! (eating/hunger, buckets, bow/arrow, ender pearl, armor, shield, elytra stub,
//! fishing stub, potion effects stub, XP levels), and craftable recipes.

use zc_items::*;
use zc_registry::builtin;

#[test]
#[allow(clippy::too_many_lines)]
fn wave_a_item_catalog_registers_all_categories_and_tools_damage() {
    // Verify total count > 1600 (1,212 baseline + 425 Wave A items)
    assert!(
        ITEMS.len() >= 1630,
        "expected >= 1630 items, got {}",
        ITEMS.len()
    );

    // Representative checks across every required Wave A category
    let required_keys = [
        // Swords, copper & netherite tools
        "zc:wooden_sword",
        "zc:stone_sword",
        "zc:copper_sword",
        "zc:iron_sword",
        "zc:golden_sword",
        "zc:diamond_sword",
        "zc:netherite_sword",
        "zc:copper_pickaxe",
        "zc:copper_axe",
        "zc:copper_shovel",
        "zc:copper_hoe",
        "zc:netherite_pickaxe",
        "zc:netherite_axe",
        "zc:netherite_shovel",
        "zc:netherite_hoe",
        // Armor all tiers + special
        "zc:leather_helmet",
        "zc:chainmail_chestplate",
        "zc:copper_leggings",
        "zc:iron_boots",
        "zc:golden_helmet",
        "zc:diamond_chestplate",
        "zc:netherite_leggings",
        "zc:turtle_helmet",
        "zc:wolf_armor",
        "zc:diamond_horse_armor",
        "zc:white_harness",
        // Weapons / utility / equipment
        "zc:bow",
        "zc:crossbow",
        "zc:trident",
        "zc:mace",
        "zc:shield",
        "zc:elytra",
        "zc:fishing_rod",
        "zc:flint_and_steel",
        "zc:brush",
        "zc:spyglass",
        "zc:compass",
        "zc:recovery_compass",
        "zc:clock",
        "zc:totem_of_undying",
        "zc:ender_pearl",
        "zc:ender_eye",
        "zc:firework_rocket",
        "zc:lead",
        "zc:name_tag",
        "zc:saddle",
        "zc:goat_horn",
        "zc:bundle",
        "zc:red_bundle",
        // Food & buckets
        "zc:cooked_beef",
        "zc:golden_apple",
        "zc:enchanted_golden_apple",
        "zc:mushroom_stew",
        "zc:honey_bottle",
        "zc:bucket",
        "zc:water_bucket",
        "zc:lava_bucket",
        "zc:milk_bucket",
        "zc:powder_snow_bucket",
        "zc:axolotl_bucket",
        // Potions & spawn eggs
        "zc:potion",
        "zc:splash_potion",
        "zc:lingering_potion",
        "zc:tipped_arrow",
        "zc:experience_bottle",
        "zc:ominous_bottle",
        "zc:zombie_spawn_egg",
        "zc:warden_spawn_egg",
        "zc:creaking_spawn_egg",
        "zc:happy_ghast_spawn_egg",
        "zc:copper_golem_spawn_egg",
        // Discs, banner patterns, smithing templates, pottery sherds
        "zc:music_disc_pigstep",
        "zc:music_disc_creator",
        "zc:music_disc_tears",
        "zc:creeper_banner_pattern",
        "zc:netherite_upgrade_smithing_template",
        "zc:silence_armor_trim_smithing_template",
        "zc:flow_pottery_sherd",
        // Vehicles, dyes, ingots/nuggets/gems/drops
        "zc:minecart",
        "zc:hopper_minecart",
        "zc:oak_boat",
        "zc:pale_oak_chest_boat",
        "zc:bamboo_raft",
        "zc:white_dye",
        "zc:cyan_dye",
        "zc:copper_ingot",
        "zc:copper_nugget",
        "zc:iron_nugget",
        "zc:netherite_ingot",
        "zc:amethyst_shard",
        "zc:echo_shard",
        "zc:breeze_rod",
        "zc:trial_key",
        "zc:ominous_trial_key",
    ];
    for key in required_keys {
        assert!(item_by_key(key).is_some(), "missing item {key}");
    }

    // Inventory::damage_tool works on weapons and ranged items too
    let mut inv = Inventory::new();
    let gs = item_by_key("zc:golden_sword").unwrap();
    inv.slots[0] = Some(ItemStack::new(gs, 1));
    for _ in 0..31 {
        assert!(!inv.damage_tool(0));
    }
    assert!(inv.damage_tool(0));
    assert!(inv.slots[0].is_none());
}

#[test]
fn eating_hunger_regen_starvation_milk_and_potions() {
    let mut hunger = HungerState {
        food_level: 10,
        saturation: 0.0,
        exhaustion: 0.0,
        regen_timer: 0,
    };
    let mut effects = ActiveEffects::default();

    let steak = item_by_key("zc:cooked_beef").unwrap();
    assert!(can_eat(steak, &hunger));
    let res = eat_food(steak, &mut hunger, &mut effects).unwrap();
    assert_eq!(res.nutrition_added, 8);
    assert_eq!(hunger.food_level, 18);
    assert!(hunger.saturation > 12.0);
    assert_eq!(res.container_remainder, None);

    // Stew returns bowl
    let stew = item_by_key("zc:mushroom_stew").unwrap();
    let res2 = eat_food(stew, &mut hunger, &mut effects).unwrap();
    assert_eq!(hunger.food_level, 20);
    assert_eq!(res2.container_remainder, Some("zc:bowl"));

    // Standard food refused at full hunger, golden apple always edible
    assert!(!can_eat(steak, &hunger));
    let gapple = item_by_key("zc:golden_apple").unwrap();
    assert!(can_eat(gapple, &hunger));
    let res3 = eat_food(gapple, &mut hunger, &mut effects).unwrap();
    assert_ne!(res3.applied_effects.len(), 0);
    assert!(effects.has(StatusEffectKind::Regeneration));
    assert!(effects.has(StatusEffectKind::Absorption));

    // Potion stub applies effect and returns glass bottle for drinkable
    let ret = apply_potion_stub(
        PotionForm::Drinkable,
        StatusEffectInstance {
            kind: StatusEffectKind::Speed,
            duration_ticks: 200,
            amplifier: 0,
        },
        &mut effects,
    );
    assert_eq!(ret, Some("zc:glass_bottle"));
    assert!(effects.has(StatusEffectKind::Speed));

    // Milk bucket clears all effects and returns empty bucket
    let milk = item_by_key("zc:milk_bucket").unwrap();
    let mres = eat_food(milk, &mut hunger, &mut effects).unwrap();
    assert!(mres.cleared_effects);
    assert_eq!(mres.container_remainder, Some("zc:bucket"));
    assert!(!effects.has(StatusEffectKind::Speed));
    assert!(!effects.has(StatusEffectKind::Regeneration));

    // Natural regen at food 20 + saturation > 0 (every 10 ticks)
    let mut hp = 15.0_f32;
    let mut healed = 0.0_f32;
    for _ in 0..10 {
        healed += tick_hunger_regen(&mut hunger, &mut hp, 20.0);
    }
    assert!((healed - 1.0).abs() < 1e-5);
    assert!((hp - 16.0).abs() < 1e-5);

    // Starvation at food 0
    hunger.food_level = 0;
    hunger.saturation = 0.0;
    hunger.regen_timer = 0;
    let mut starved = 0.0_f32;
    for _ in 0..80 {
        starved += tick_hunger_regen(&mut hunger, &mut hp, 20.0);
    }
    assert!((starved + 1.0).abs() < 1e-5);
}

#[test]
fn buckets_bow_pearl_armor_shield_elytra_fishing_and_xp() {
    // 1. Bucket fill & empty
    let fill_w = bucket_fill_from_block(builtin::WATER).unwrap();
    assert_eq!(fill_w.result_item, "zc:water_bucket");
    assert_eq!(fill_w.new_block_state, builtin::AIR);

    let empty_wl = bucket_empty_to_block(BucketContents::Water, builtin::HEAVY_CORE).unwrap();
    assert_eq!(empty_wl.result_item, "zc:bucket");
    assert_eq!(empty_wl.new_block_state, builtin::HEAVY_CORE_WATERLOGGED);

    let fill_wl = bucket_fill_from_block(builtin::HEAVY_CORE_WATERLOGGED).unwrap();
    assert_eq!(fill_wl.result_item, "zc:water_bucket");
    assert_eq!(fill_wl.new_block_state, builtin::HEAVY_CORE);

    let empty_lava = bucket_empty_to_block(BucketContents::Lava, builtin::AIR).unwrap();
    assert_eq!(empty_lava.new_block_state, builtin::LAVA);

    // 2. Bow charge & arrow launch
    assert!((bow_charge_power(20) - 1.0).abs() < 1e-5);
    let mut inv = Inventory::new();
    let arrow = item_by_key("zc:arrow").unwrap();
    inv.add(ItemStack::new(arrow, 2));
    assert!(compute_arrow_launch(2, &mut inv, false).is_none()); // under-drawn
    let shot = compute_arrow_launch(20, &mut inv, false).unwrap();
    assert!(shot.critical);
    assert!((shot.speed_blocks_per_tick - 3.0).abs() < 1e-5);
    assert_eq!(inv.count_of(arrow), 1);

    // 3. Ender pearl impact
    let imp_mite = ender_pearl_impact([10.5, 64.0, -3.5], 2);
    assert!((imp_mite.fall_damage - 5.0).abs() < 1e-5);
    assert!(imp_mite.spawn_endermite);
    let imp_clean = ender_pearl_impact([10.5, 64.0, -3.5], 50);
    assert!(!imp_clean.spawn_endermite);

    // 4. Armor equip & exact 1.9+ damage reduction
    let mut armor = ArmorLoadout::default();
    for key in [
        "zc:netherite_helmet",
        "zc:netherite_chestplate",
        "zc:netherite_leggings",
        "zc:netherite_boots",
    ] {
        let id = item_by_key(key).unwrap();
        assert!(armor.equip(ItemStack::new(id, 1)).is_ok());
    }
    assert_eq!(armor.total_defense(), 20);
    assert!((armor.total_toughness() - 12.0).abs() < 1e-5);
    assert!((armor.total_knockback_resistance() - 0.4).abs() < 1e-5);
    let reduced = armor_damage_reduction(10.0, armor.total_defense(), armor.total_toughness());
    assert!(reduced > 2.0 && reduced < 4.0);

    // 5. Shield block & axe disable
    let mut shield = ShieldState {
        raising: true,
        disable_ticks: 0,
    };
    let blk = resolve_shield_block(&mut shield, 8.0, 0.8, false);
    assert!(blk.blocked);
    assert!((blk.remaining_damage).abs() < 1e-5);
    assert_eq!(blk.shield_wear, 9);
    let axe_blk = resolve_shield_block(&mut shield, 6.0, 0.5, true);
    assert!(axe_blk.disabled_by_axe);
    assert_eq!(shield.disable_ticks, 100);
    assert!(!shield.is_active());

    // 6. Elytra glide stub (stops at 1 durability left)
    let mut elytra_state = ElytraState::default();
    let mut elytra_stack = ItemStack::new(item_by_key("zc:elytra").unwrap(), 1);
    elytra_stack.damage = 430; // 2 durability left -> 1 tick of wear hits cap 431
    for _ in 0..20 {
        let st = step_elytra_glide(
            &mut elytra_state,
            Some(&mut elytra_stack),
            false,
            0.0,
            false,
        );
        assert!(st.gliding);
    }
    assert_eq!(elytra_stack.damage, 431);
    let broken_step = step_elytra_glide(
        &mut elytra_state,
        Some(&mut elytra_stack),
        false,
        0.0,
        false,
    );
    assert!(!broken_step.gliding);

    // 7. Fishing rod stub
    let mut fish = FishingRodState::default();
    let mut rng = |b: u64| 0 % b.max(1);
    cast_fishing_rod(&mut fish, &mut rng);
    assert_eq!(fish.phase, FishingPhase::Waiting);
    for _ in 0..100 {
        let _ = step_fishing_stub(&mut fish, false, &mut rng);
    }
    assert_eq!(fish.phase, FishingPhase::Biting);
    let caught = step_fishing_stub(&mut fish, true, &mut rng);
    assert_eq!(caught, Some("zc:cod"));
    assert_eq!(fish.phase, FishingPhase::Idle);

    // 8. XP levels & curve
    assert_eq!(xp_for_next_level(0), 7);
    assert_eq!(xp_for_next_level(15), 37);
    assert_eq!(xp_for_next_level(16), 42);
    assert_eq!(xp_for_next_level(30), 112);
    assert_eq!(xp_for_next_level(31), 121);
    assert_eq!(total_xp_for_level(30), 1395);

    let mut xp = XpState::default();
    xp.add_xp(1395);
    assert_eq!(xp.level, 30);
    assert_eq!(xp.xp_in_level, 0);
    assert!(xp.spend_levels(3));
    assert_eq!(xp.level, 27);
}

#[test]
fn wave_a_craftable_recipes_work() {
    // Craft a mace from heavy_core + breeze_rod (2x2 inventory craft)
    let mut inv = Inventory::new();
    inv.add(ItemStack::new(item_by_key("zc:heavy_core").unwrap(), 1));
    inv.add(ItemStack::new(item_by_key("zc:breeze_rod").unwrap(), 1));
    let (res, count, _) = inv.craft_first(false).unwrap();
    assert_eq!((res, count), ("zc:mace", 1));

    // Craft a bow from 3 sticks + 3 string at a crafting table
    let mut inv2 = Inventory::new();
    inv2.add(ItemStack::new(item_by_key("zc:stick").unwrap(), 3));
    inv2.add(ItemStack::new(item_by_key("zc:string").unwrap(), 3));
    let (res2, count2, _) = inv2.craft_first(true).unwrap();
    assert_eq!((res2, count2), ("zc:bow", 1));
}
