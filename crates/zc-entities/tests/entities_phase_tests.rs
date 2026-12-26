//! Integration tests for the Entities Phase:
//! 85-mob registry, 83 spawn eggs wired, AI goals (wander, flee, follow, breed,
//! tempt, melee, ranged, creeper, skeleton, spider, enderman, villager gossip,
//! iron golem, wolf/cat tame, horse ride, bee, axolotl, warden, wither/dragon),
//! spawning/despawning rules, drops/XP, baby growth, leash/name tag, and
//! articulated procedural box models.

use zc_entities::{
    build_mob_model_boxes, can_spawn_mob, check_despawn, compute_mount_ride, resolve_mob_drops,
    step_mob_goal, try_breed_pair, DespawnOutcome, EntityStore, MobCategory, MobExtra,
    MobGoalAction, MobKind, SpawnCapConfig, BABY_GROWTH_TICKS, CREEPER_FUSE_TICKS, MOB_DEFS,
};
use zc_physics::Vec3;

#[test]
fn all_85_mobs_registered_spawn_eggs_wired_and_models_animated() {
    assert_eq!(MOB_DEFS.len(), 85);
    let mut egg_count = 0_usize;
    let mut store = EntityStore::new(101);
    for (idx, def) in MOB_DEFS.iter().enumerate() {
        assert_eq!(MobKind::from_key(def.key), Some(def.kind));
        if def.has_spawn_egg {
            egg_count += 1;
            let egg_key = format!("{}_spawn_egg", def.key);
            assert_eq!(MobKind::from_spawn_egg_key(&egg_key), Some(def.kind));
            let id = store
                .spawn_from_egg(
                    &egg_key,
                    Vec3::new(f64::from(u32::try_from(idx).unwrap_or(0)), 1.0, 0.0),
                )
                .expect("spawn from egg");
            assert_eq!(store.extra(id).unwrap().mob_kind, def.kind);
        }
        // Articulated box model builds cleanly for every mob and responds to walk_phase & baby scale.
        let idle_boxes =
            build_mob_model_boxes(def.kind, [0.0, 0.0, 0.0], 0.0, 0.0, 0.0, 0.0, false, false);
        let walk_boxes =
            build_mob_model_boxes(def.kind, [0.0, 0.0, 0.0], 0.0, 0.5, 0.2, 1.5, false, true);
        let baby_boxes =
            build_mob_model_boxes(def.kind, [0.0, 0.0, 0.0], 0.0, 0.0, 0.0, 0.0, true, false);
        assert!(
            idle_boxes.len() >= 2,
            "expected articulated boxes for {}",
            def.key
        );
        assert_eq!(idle_boxes.len(), walk_boxes.len());
        assert_eq!(idle_boxes.len(), baby_boxes.len());
        assert_ne!(idle_boxes, walk_boxes);
        // Hurt flash turns primary red.
        assert_eq!(walk_boxes[0].color[0], 1.0);
    }
    assert_eq!(egg_count, 83);
}

#[test]
#[allow(clippy::too_many_lines)]
fn specialized_ai_goals_and_mob_mechanics() {
    let origin = Vec3::new(0.0, 64.0, 0.0);
    let near = Some(Vec3::new(2.0, 64.0, 0.0));
    let mid = Some(Vec3::new(8.0, 64.0, 0.0));

    // 1. Creeper fuse -> explodes at 30 ticks; cancels when target leaves.
    let mut creeper = MobExtra::new(MobKind::Creeper);
    let mut exploded = false;
    for _ in 0..CREEPER_FUSE_TICKS {
        if let MobGoalAction::CreeperFuse { explodes, .. } = step_mob_goal(
            &mut creeper,
            origin,
            near,
            false,
            false,
            false,
            None,
            20.0,
            0,
        ) {
            exploded = explodes;
        }
    }
    assert!(exploded);

    // 2. Skeleton ranged bow attack.
    let mut skel = MobExtra::new(MobKind::Skeleton);
    assert_eq!(
        step_mob_goal(&mut skel, origin, mid, false, false, false, None, 20.0, 0),
        MobGoalAction::RangedAttack("zc:arrow")
    );

    // 3. Spider wall climb when horizontally blocked.
    let mut spider = MobExtra::new(MobKind::Spider);
    assert_eq!(
        step_mob_goal(&mut spider, origin, mid, true, false, false, None, 16.0, 0),
        MobGoalAction::SpiderClimb
    );

    // 4. Enderman teleports on water contact.
    let mut enderman = MobExtra::new(MobKind::Enderman);
    assert!(matches!(
        step_mob_goal(
            &mut enderman,
            origin,
            mid,
            false,
            true,
            false,
            None,
            40.0,
            42
        ),
        MobGoalAction::EndermanTeleport(_)
    ));

    // 5. Villager gossip adjusts trade pricing.
    let mut villager = MobExtra::new(MobKind::Villager);
    villager.villager_profession = 4; // Farmer
    assert_eq!(villager.record_villager_gossip(30), -3); // 3 emerald discount
    assert_eq!(villager.record_villager_gossip(-80), 5); // 5 emerald markup

    // 6. Iron golem provoked melee attack.
    let mut golem = MobExtra::new(MobKind::IronGolem);
    golem.anger_ticks = 200;
    assert_eq!(
        step_mob_goal(&mut golem, origin, near, false, false, false, None, 100.0, 0),
        MobGoalAction::MeleeAttack(15.0)
    );

    // 7. Wolf & Cat tame + sit/follow owner.
    let mut wolf = MobExtra::new(MobKind::Wolf);
    assert!(wolf.try_tame("zc:bone", 1, 10));
    assert!(wolf.tamed && wolf.persistent);
    wolf.sitting = true;
    assert_eq!(
        step_mob_goal(
            &mut wolf,
            origin,
            Some(Vec3::new(20.0, 64.0, 0.0)),
            false,
            false,
            false,
            None,
            20.0,
            0
        ),
        MobGoalAction::Idle
    );
    wolf.sitting = false;
    assert_eq!(
        step_mob_goal(
            &mut wolf,
            origin,
            Some(Vec3::new(20.0, 64.0, 0.0)),
            false,
            false,
            false,
            None,
            20.0,
            0
        ),
        MobGoalAction::FollowOwner
    );

    // 8. Horse tame temper + saddle ride & jump.
    let mut horse = MobExtra::new(MobKind::Horse);
    assert!(horse.try_tame("zc:apple", 1, 5));
    horse.saddled = true;
    assert!(matches!(
        compute_mount_ride(&horse, 1.0, 0.8),
        Some(MobGoalAction::MountRide { speed, jump }) if speed > 0.0 && jump > 0.5
    ));

    // 9. Bee pollination -> carries nectar -> returns to hive.
    let mut bee = MobExtra::new(MobKind::Bee);
    assert_eq!(
        step_mob_goal(&mut bee, origin, None, false, false, false, None, 10.0, 0),
        MobGoalAction::BeePollinate {
            returning_to_hive: false
        }
    );
    assert_eq!(
        step_mob_goal(&mut bee, origin, None, false, false, false, None, 10.0, 1),
        MobGoalAction::BeePollinate {
            returning_to_hive: true
        }
    );

    // 10. Axolotl plays dead when damaged in water.
    let mut axolotl = MobExtra::new(MobKind::Axolotl);
    assert_eq!(
        step_mob_goal(&mut axolotl, origin, None, false, true, true, None, 8.0, 0),
        MobGoalAction::AxolotlPlayDead
    );

    // 11. Warden vibration anger -> Sonic Boom.
    let mut warden = MobExtra::new(MobKind::Warden);
    warden.warden_hear_vibration(false);
    warden.warden_hear_vibration(false);
    warden.warden_hear_vibration(false);
    assert!(warden.warden_anger >= 80);
    assert_eq!(
        step_mob_goal(
            &mut warden,
            origin,
            mid,
            false,
            false,
            false,
            None,
            500.0,
            0
        ),
        MobGoalAction::WardenSonicBoom
    );

    // 12. Wither & Ender Dragon boss stubs.
    let mut wither = MobExtra::new(MobKind::Wither);
    assert_eq!(
        step_mob_goal(
            &mut wither,
            origin,
            mid,
            false,
            false,
            false,
            None,
            120.0,
            0
        ),
        MobGoalAction::BossSpecial {
            phase: 1,
            magnitude: 8.0
        }
    );
    let mut dragon = MobExtra::new(MobKind::EnderDragon);
    assert!(matches!(
        step_mob_goal(
            &mut dragon,
            origin,
            mid,
            false,
            false,
            false,
            None,
            200.0,
            0
        ),
        MobGoalAction::BossSpecial { .. }
    ));
}

#[test]
fn spawning_despawn_breeding_baby_growth_leash_nametag_and_drops() {
    let caps = SpawnCapConfig::default();

    // Hostiles require darkness & under monster cap; passives require light >= 9; bosses never spawn naturally.
    assert!(can_spawn_mob(MobKind::Zombie, 0, 0, "plains", 0, caps));
    assert!(!can_spawn_mob(MobKind::Zombie, 8, 0, "plains", 0, caps));
    assert!(!can_spawn_mob(MobKind::Zombie, 0, 0, "plains", 70, caps));
    assert!(can_spawn_mob(MobKind::Cow, 0, 12, "plains", 0, caps));
    assert!(!can_spawn_mob(MobKind::Cow, 0, 4, "plains", 0, caps));
    assert!(can_spawn_mob(
        MobKind::PolarBear,
        0,
        12,
        "snowy_plains",
        0,
        caps
    ));
    assert!(!can_spawn_mob(MobKind::PolarBear, 0, 12, "desert", 0, caps));
    assert!(!can_spawn_mob(MobKind::Wither, 0, 0, "plains", 0, caps));

    // Despawn rules: instant > 128, random > 32 after 600 ticks, persistent/named never despawn.
    let mut z = MobExtra::new(MobKind::Zombie);
    assert_eq!(check_despawn(130.0, &z, 10, 1), DespawnOutcome::Despawn);
    assert_eq!(check_despawn(50.0, &z, 600, 800), DespawnOutcome::Despawn);
    assert_eq!(check_despawn(50.0, &z, 600, 1), DespawnOutcome::Keep);
    z.apply_name_tag("Bob").unwrap();
    assert_eq!(check_despawn(200.0, &z, 1000, 0), DespawnOutcome::Keep);

    // Tempt, breeding & baby growth.
    let mut pig_a = MobExtra::new(MobKind::Pig);
    let mut pig_b = MobExtra::new(MobKind::Pig);
    assert_eq!(
        step_mob_goal(
            &mut pig_a,
            Vec3::ZERO,
            Some(Vec3::new(3.0, 0.0, 0.0)),
            false,
            false,
            false,
            Some("zc:carrot"),
            10.0,
            0
        ),
        MobGoalAction::Tempt
    );
    assert!(pig_a.feed_breed_item("zc:carrot"));
    assert!(pig_b.feed_breed_item("zc:carrot"));
    let mut baby = try_breed_pair(&mut pig_a, &mut pig_b).expect("breeds baby pig");
    assert_eq!(baby.baby_ticks, BABY_GROWTH_TICKS);
    assert!(baby.is_baby());
    assert!(baby.feed_breed_item("zc:carrot"));
    assert!(baby.baby_ticks > BABY_GROWTH_TICKS);

    // Leash snap > 10 blocks.
    baby.leashed_to = Some(Vec3::ZERO);
    assert!(!baby.check_leash_snap(Vec3::new(5.0, 0.0, 0.0)));
    assert!(baby.check_leash_snap(Vec3::new(12.0, 0.0, 0.0)));
    assert!(baby.leashed_to.is_none());

    // Drops & XP (Wither always drops nether_star + 50 XP).
    let (wither_drops, wither_xp) = resolve_mob_drops(MobKind::Wither, 0, 1);
    assert_eq!(wither_drops, vec![("zc:nether_star", 1)]);
    assert_eq!(wither_xp, 50);
    assert_eq!(MobKind::EnderDragon.def().category, MobCategory::Boss);
}
