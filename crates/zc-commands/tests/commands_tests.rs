//! Integration tests for zc-commands parser, selectors, and execution.
use std::mem::size_of;

use zc_commands::{
    complete, complete_with_context, execute, parse, resolve_block_pos, resolve_position,
    resolve_rotation, CallerContext, Command, CommandEffect, CommandError, CompletionContext,
    CoordError, Coordinate, Coords3, DistanceRange, FillMode, Gamemode, LookAngles, NamespacedId,
    ParseErrorKind, PermissionLevel, Pos3, Rotation, SelectorArg, SelectorBase, SetBlockMode,
    SortOrder, Span, TargetId, TargetSelector, TimeAction, TimeQuery, WorldEdit, WorldTime,
    COMMAND_SPECS, MAX_FILL_VOLUME, MAX_GIVE_COUNT, MAX_INPUT_LEN, MIN_GIVE_COUNT,
};
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World, MAX_Y, MIN_Y};

/// Labelled test double for `CallerContext`.
struct StubCaller {
    name: String,
    pos: Pos3,
    look: LookAngles,
    perm: PermissionLevel,
    seed: u64,
    time: WorldTime,
    online: Vec<String>,
}

impl StubCaller {
    fn new(perm: PermissionLevel) -> Self {
        Self {
            name: "Neon".to_owned(),
            pos: Pos3::new(10.5, 64.0, -4.25),
            look: LookAngles::new(0.0, 0.0),
            perm,
            seed: 0xDEAD_BEEF_CAFE_1234,
            time: WorldTime {
                day_time: 25_000,
                game_time: 100_000,
            },
            online: vec!["Neon".to_owned(), "Muse".to_owned()],
        }
    }
}

impl CallerContext for StubCaller {
    fn caller_name(&self) -> &str {
        &self.name
    }

    fn caller_position(&self) -> Pos3 {
        self.pos
    }

    fn caller_look(&self) -> LookAngles {
        self.look
    }

    fn permission_level(&self) -> PermissionLevel {
        self.perm
    }

    fn world_seed(&self) -> u64 {
        self.seed
    }

    fn world_time(&self) -> WorldTime {
        self.time
    }

    fn resolve_player(&self, name: &str) -> Option<TargetId> {
        self.online
            .iter()
            .find(|p| p.as_str() == name)
            .map(|p| TargetId::new(p.clone()))
    }
}

fn world_with_chunks(chunks: &[(i32, i32)]) -> World {
    let mut world = World::new();
    for &(cx, cz) in chunks {
        world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
    }
    world
}

#[test]
fn canonical_forms_parse_help_tp_time_seed_say() {
    assert_eq!(parse("help").unwrap(), Command::Help { command: None });
    assert_eq!(
        parse("/help fill").unwrap(),
        Command::Help {
            command: Some("fill".to_owned()),
        }
    );
    assert_eq!(
        parse("/tp @s 1.5 ~-2 ~ 90 -15").unwrap(),
        Command::Tp {
            target: TargetSelector::self_entity(),
            destination: Coords3::new(
                Coordinate::Absolute(1.5),
                Coordinate::Relative(-2.0),
                Coordinate::Relative(0.0),
            ),
            rotation: Some(Rotation {
                yaw: Coordinate::Absolute(90.0),
                pitch: Coordinate::Absolute(-15.0),
            }),
        }
    );
    assert_eq!(
        parse("time set day").unwrap(),
        Command::Time {
            action: TimeAction::Set(1_000),
        }
    );
    assert_eq!(
        parse("/time set midnight").unwrap(),
        Command::Time {
            action: TimeAction::Set(18_000),
        }
    );
    assert_eq!(
        parse("time set 4321").unwrap(),
        Command::Time {
            action: TimeAction::Set(4321),
        }
    );
    assert_eq!(
        parse("/time add 500").unwrap(),
        Command::Time {
            action: TimeAction::Add(500),
        }
    );
    assert_eq!(
        parse("time query").unwrap(),
        Command::Time {
            action: TimeAction::Query(TimeQuery::Daytime),
        }
    );
    assert_eq!(
        parse("/time query gametime").unwrap(),
        Command::Time {
            action: TimeAction::Query(TimeQuery::Gametime),
        }
    );
    assert_eq!(parse("seed").unwrap(), Command::Seed);
    assert_eq!(parse("/seed").unwrap(), Command::Seed);
    assert_eq!(
        parse("/say hello   world!").unwrap(),
        Command::Say {
            message: "hello   world!".to_owned(),
        }
    );
}

#[test]
fn canonical_forms_parse_gamemode_give_setblock_fill() {
    assert_eq!(
        parse("/gamemode creative").unwrap(),
        Command::Gamemode {
            mode: Gamemode::Creative,
            target: None,
        }
    );
    assert_eq!(
        parse("gamemode spectator Muse").unwrap(),
        Command::Gamemode {
            mode: Gamemode::Spectator,
            target: Some(TargetSelector::PlayerName("Muse".to_owned())),
        }
    );
    assert_eq!(
        parse("/give @s stone").unwrap(),
        Command::Give {
            target: TargetSelector::self_entity(),
            item: NamespacedId::parse("zc:stone").unwrap(),
            count: 1,
        }
    );
    assert_eq!(
        parse("give Muse zc:obsidian 64").unwrap(),
        Command::Give {
            target: TargetSelector::PlayerName("Muse".to_owned()),
            item: NamespacedId::parse("zc:obsidian").unwrap(),
            count: 64,
        }
    );
    assert_eq!(
        parse("/setblock ^0 ^1 ^2 glass destroy").unwrap(),
        Command::SetBlock {
            pos: Coords3::new(
                Coordinate::Local(0.0),
                Coordinate::Local(1.0),
                Coordinate::Local(2.0),
            ),
            block: NamespacedId::parse("zc:glass").unwrap(),
            mode: SetBlockMode::Destroy,
        }
    );
    assert_eq!(
        parse("fill 0 64 0 3 66 3 zc:stone hollow").unwrap(),
        Command::Fill {
            from: Coords3::new(
                Coordinate::Absolute(0.0),
                Coordinate::Absolute(64.0),
                Coordinate::Absolute(0.0),
            ),
            to: Coords3::new(
                Coordinate::Absolute(3.0),
                Coordinate::Absolute(66.0),
                Coordinate::Absolute(3.0),
            ),
            block: NamespacedId::parse("zc:stone").unwrap(),
            mode: FillMode::Hollow,
        }
    );
}

#[test]
fn malformed_variants_report_exact_byte_positions_and_suggestions() {
    let err = parse("   ").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::EmptyInput);
    assert_eq!(err.byte_offset(), 3);

    let err = parse("/").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::EmptyInput);
    assert_eq!(err.byte_offset(), 1);

    for out_of_scope in ["summon zc:pig", "/kill @s", "execute run seed", "effect @s"] {
        let err = parse(out_of_scope).unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::UnknownCommand);
    }

    let err = parse("/setblok 0 0 0 stone").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::UnknownCommand);
    assert_eq!(err.span, Span::new(1, 8));
    assert_eq!(err.suggestion.as_deref(), Some("setblock"));

    let err = parse("tp @s 1 2").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::MissingArgument);
    assert_eq!(err.byte_offset(), 9);

    let err = parse("setblock 1 abc 3 stone").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::InvalidNumber);
    assert_eq!(err.span, Span::new(11, 14));

    let err = parse("tp @s NaN 0 0").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::InvalidNumber);
    assert_eq!(err.span, Span::new(6, 9));

    let err = parse("setblock ^1 ~2 3 stone").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::MixedLocalCoordinates);
    assert_eq!(err.span, Span::new(9, 16));

    let err = parse("tp @s 0 64 0 ^1 0").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::LocalRotationUnsupported);
    assert_eq!(err.span, Span::new(13, 15));

    let err = parse("seed extra").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::TrailingInput);
    assert_eq!(err.span, Span::new(5, 10));

    let oversized = format!("say {}", "a".repeat(MAX_INPUT_LEN));
    let err = parse(&oversized).unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::InputTooLong);
    assert_eq!(err.byte_offset(), MAX_INPUT_LEN);

    let err = parse("gamemode creativ").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::InvalidKeyword);
    assert_eq!(err.span, Span::new(9, 16));
    assert_eq!(err.suggestion.as_deref(), Some("creative"));
}

#[test]
fn coordinates_resolve_absolute_relative_local_and_negative_floor() {
    let origin = Pos3::new(10.25, 64.0, -3.75);
    let look_north = LookAngles::new(0.0, 0.0);

    let coords = Coords3::new(
        Coordinate::Absolute(-0.1),
        Coordinate::Relative(-1.5),
        Coordinate::Relative(0.0),
    );
    let pos = resolve_position(coords, origin, look_north).unwrap();
    assert!((pos.x - (-0.1)).abs() < 1e-12);
    assert!((pos.y - 62.5).abs() < 1e-12);
    assert!((pos.z - (-3.75)).abs() < 1e-12);

    let bpos = resolve_block_pos(coords, origin, look_north).unwrap();
    assert_eq!(bpos, BlockPos::new(-1, 62, -4));

    let neg_exact = resolve_block_pos(
        Coords3::new(
            Coordinate::Absolute(-1.0),
            Coordinate::Absolute(-1.0001),
            Coordinate::Absolute(-0.0),
        ),
        Pos3::default(),
        look_north,
    )
    .unwrap();
    assert_eq!(neg_exact, BlockPos::new(-1, -2, 0));

    let local = Coords3::new(
        Coordinate::Local(2.0),
        Coordinate::Local(3.0),
        Coordinate::Local(4.0),
    );
    let resolved_north = resolve_position(local, Pos3::new(1.0, 2.0, 3.0), look_north).unwrap();
    assert!((resolved_north.x - (-1.0)).abs() < 1e-12);
    assert!((resolved_north.y - 5.0).abs() < 1e-12);
    assert!((resolved_north.z - (-1.0)).abs() < 1e-12);

    let look_east = LookAngles::from_degrees(90.0, 0.0);
    let resolved_east = resolve_position(local, Pos3::default(), look_east).unwrap();
    assert!((resolved_east.x - 4.0).abs() < 1e-12);
    assert!((resolved_east.y - 3.0).abs() < 1e-12);
    assert!((resolved_east.z - (-2.0)).abs() < 1e-12);

    let rot = resolve_rotation(
        Rotation {
            yaw: Coordinate::Relative(90.0),
            pitch: Coordinate::Absolute(-30.0),
        },
        LookAngles::from_degrees(45.0, 10.0),
    )
    .unwrap();
    let (yaw_deg, pitch_deg) = rot.to_degrees();
    assert!((yaw_deg - 135.0).abs() < 1e-9);
    assert!((pitch_deg - (-30.0)).abs() < 1e-9);

    let oob = resolve_block_pos(
        Coords3::new(
            Coordinate::Absolute(1e15),
            Coordinate::Absolute(0.0),
            Coordinate::Absolute(0.0),
        ),
        Pos3::default(),
        look_north,
    );
    assert_eq!(oob, Err(CoordError::OutOfBlockBounds));
}

#[test]
fn selectors_parse_all_bases_args_ranges_and_reject_bad_syntax() {
    for (tok, expected_base) in [
        ("@p", SelectorBase::NearestPlayer),
        ("@a", SelectorBase::AllPlayers),
        ("@e", SelectorBase::AllEntities),
        ("@s", SelectorBase::SelfEntity),
        ("@r", SelectorBase::RandomPlayer),
    ] {
        let cmd = parse(&format!("tp {tok} 0 64 0")).unwrap();
        let Command::Tp { target, .. } = cmd else {
            panic!("expected Tp");
        };
        assert_eq!(
            target,
            TargetSelector::Entity {
                base: expected_base,
                args: Vec::new()
            }
        );
    }

    let cmd = parse(
        r#"/tp @e[type=!zc:player,distance=2..5.5,limit=3,sort=furthest,name="Big Boss"] 0 64 0"#,
    )
    .unwrap();
    let Command::Tp { target, .. } = cmd else {
        panic!("expected Tp");
    };
    assert_eq!(
        target,
        TargetSelector::Entity {
            base: SelectorBase::AllEntities,
            args: vec![
                SelectorArg::Type {
                    id: NamespacedId::parse("zc:player").unwrap(),
                    negated: true,
                },
                SelectorArg::Distance(DistanceRange {
                    min: Some(2.0),
                    max: Some(5.5),
                }),
                SelectorArg::Limit(3),
                SelectorArg::Sort(SortOrder::Furthest),
                SelectorArg::Name {
                    value: "Big Boss".to_owned(),
                    negated: false,
                },
            ],
        }
    );

    for (input, expected_range) in [
        (
            "tp @a[distance=..5] 0 0 0",
            DistanceRange {
                min: None,
                max: Some(5.0),
            },
        ),
        (
            "tp @a[distance=2..] 0 0 0",
            DistanceRange {
                min: Some(2.0),
                max: None,
            },
        ),
        (
            "tp @a[distance=4] 0 0 0",
            DistanceRange {
                min: Some(4.0),
                max: Some(4.0),
            },
        ),
    ] {
        let Command::Tp {
            target: TargetSelector::Entity { args, .. },
            ..
        } = parse(input).unwrap()
        else {
            panic!("expected entity selector");
        };
        assert_eq!(args, vec![SelectorArg::Distance(expected_range)]);
    }

    let err = parse("tp @e[limt=2] 0 0 0").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::UnknownSelectorArg);
    assert_eq!(err.span, Span::new(6, 10));
    assert_eq!(err.suggestion.as_deref(), Some("limit"));

    let err = parse("tp @e[limit=2 0 0 0").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::MalformedSelectorSyntax);

    let err = parse("tp @e[limit=1,limit=2] 0 0 0").unwrap_err();
    assert_eq!(err.kind, ParseErrorKind::DuplicateSelectorArg);

    assert_eq!(
        parse("tp @e[distance=5..2] 0 0 0").unwrap_err().kind,
        ParseErrorKind::InvalidSelectorValue
    );
    assert_eq!(
        parse("tp @e[limit=0] 0 0 0").unwrap_err().kind,
        ParseErrorKind::InvalidSelectorValue
    );
}

#[test]
fn execution_effects_for_help_tp_time_seed_and_say() {
    let reg = Registry::builtin();
    let mut world = world_with_chunks(&[(0, 0)]);
    let caller = StubCaller::new(PermissionLevel::GAMEMASTER);

    let out = execute(&parse("help").unwrap(), &caller, &mut world, &reg).unwrap();
    assert_eq!(out.messages.len(), COMMAND_SPECS.len() + 1);
    let out = execute(&parse("help setblock").unwrap(), &caller, &mut world, &reg).unwrap();
    assert!(out.messages[0].contains("/setblock"));

    let out = execute(
        &parse("tp @s ~1 ~-2 ~3 90 0").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    assert_eq!(out.effects.len(), 1);
    let CommandEffect::Teleport {
        target,
        pos,
        yaw,
        pitch,
    } = &out.effects[0]
    else {
        panic!("expected Teleport");
    };
    assert_eq!(target.as_str(), "Neon");
    assert!((pos.x - 11.5).abs() < 1e-12);
    assert!((pos.y - 62.0).abs() < 1e-12);
    assert!((pos.z - (-1.25)).abs() < 1e-12);
    assert!((yaw.unwrap() - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    assert!(pitch.unwrap().abs() < 1e-12);

    let out = execute(&parse("time set noon").unwrap(), &caller, &mut world, &reg).unwrap();
    assert_eq!(out.effects, vec![CommandEffect::TimeSet { ticks: 6_000 }]);

    let out = execute(&parse("time add 250").unwrap(), &caller, &mut world, &reg).unwrap();
    assert_eq!(out.effects, vec![CommandEffect::TimeAdd { ticks: 250 }]);

    let out = execute(
        &parse("time query daytime").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    assert!(out.messages[0].contains("1000"));
    let out = execute(&parse("time query day").unwrap(), &caller, &mut world, &reg).unwrap();
    assert!(out.messages[0].contains('1'));
    let out = execute(
        &parse("time query gametime").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    assert!(out.messages[0].contains("100000"));

    let out = execute(&parse("seed").unwrap(), &caller, &mut world, &reg).unwrap();
    assert!(out.messages[0].contains(&caller.seed.to_string()));

    let out = execute(
        &parse("say Hello ZaCraftntion").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    assert_eq!(out.messages, vec!["[Neon] Hello ZaCraftntion"]);
    assert_eq!(
        out.effects,
        vec![CommandEffect::Broadcast {
            sender: "Neon".to_owned(),
            message: "Hello ZaCraftntion".to_owned(),
        }]
    );
}

#[test]
fn execution_effects_for_gamemode_give_bounds_and_deferred_selectors() {
    let reg = Registry::builtin();
    let mut world = world_with_chunks(&[(0, 0)]);
    let caller = StubCaller::new(PermissionLevel::GAMEMASTER);

    let out = execute(
        &parse("gamemode creative").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    assert_eq!(
        out.effects,
        vec![CommandEffect::GamemodeChange {
            target: TargetId::new("Neon"),
            mode: Gamemode::Creative,
        }]
    );

    let out = execute(
        &parse("gamemode adventure Muse").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    assert_eq!(
        out.effects,
        vec![CommandEffect::GamemodeChange {
            target: TargetId::new("Muse"),
            mode: Gamemode::Adventure,
        }]
    );

    let out = execute(
        &parse("give @s stone 16").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    assert_eq!(
        out.effects,
        vec![CommandEffect::GiveItem {
            target: TargetId::new("Neon"),
            item: NamespacedId::parse("zc:stone").unwrap(),
            block_state: builtin::STONE,
            count: 16,
        }]
    );

    assert_eq!(
        execute(
            &parse("give @s stone 0").unwrap(),
            &caller,
            &mut world,
            &reg
        )
        .unwrap_err(),
        CommandError::InvalidCount {
            count: 0,
            min: MIN_GIVE_COUNT,
            max: MAX_GIVE_COUNT,
        }
    );
    assert_eq!(
        execute(
            &parse("give @s stone 6401").unwrap(),
            &caller,
            &mut world,
            &reg
        )
        .unwrap_err(),
        CommandError::InvalidCount {
            count: 6401,
            min: MIN_GIVE_COUNT,
            max: MAX_GIVE_COUNT,
        }
    );
    assert_eq!(
        execute(
            &parse("give @s nonexistent 1").unwrap(),
            &caller,
            &mut world,
            &reg
        )
        .unwrap_err(),
        CommandError::UnknownItem {
            name: "zc:nonexistent".to_owned()
        }
    );

    assert_eq!(
        execute(&parse("tp @a 0 64 0").unwrap(), &caller, &mut world, &reg).unwrap_err(),
        CommandError::EntitySelectorsUnavailable {
            base: SelectorBase::AllPlayers
        }
    );
}

#[test]
fn setblock_replace_keep_destroy_and_unknown_block_error() {
    let reg = Registry::builtin();
    let mut world = world_with_chunks(&[(0, 0)]);
    let caller = StubCaller::new(PermissionLevel::GAMEMASTER);

    let err = execute(
        &parse("setblock 1 64 1 zc:does_not_exist").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap_err();
    assert_eq!(
        err,
        CommandError::UnknownBlock {
            name: "zc:does_not_exist".to_owned()
        }
    );
    assert_eq!(world.get_block(BlockPos::new(1, 64, 1)), builtin::AIR);

    let out = execute(
        &parse("setblock 2 64 2 stone replace").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    assert_eq!(
        out.edits,
        vec![WorldEdit {
            pos: BlockPos::new(2, 64, 2),
            old_state: builtin::AIR,
            new_state: builtin::STONE,
        }]
    );

    let out = execute(
        &parse("setblock 2 64 2 dirt keep").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    assert_eq!(out.edits, Vec::<WorldEdit>::new());
    assert_eq!(world.get_block(BlockPos::new(2, 64, 2)), builtin::STONE);

    let out = execute(
        &parse("setblock 2 64 2 glass destroy").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    assert_eq!(out.edits.len(), 1);
    assert_eq!(
        out.effects,
        vec![CommandEffect::BlockDestroyed {
            pos: BlockPos::new(2, 64, 2),
            old_state: builtin::STONE,
        }]
    );
}

#[test]
fn fill_hollow_outline_deterministic_order_cap_and_partial_skip_counts() {
    let reg = Registry::builtin();
    let mut world = world_with_chunks(&[(0, 0)]);
    let caller = StubCaller::new(PermissionLevel::GAMEMASTER);

    let out = execute(
        &parse("fill 4 64 4 6 66 6 stone outline").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    let stats = out.fill_stats.unwrap();
    assert_eq!(stats.volume, 27);
    assert_eq!(stats.placed, 26);
    assert_eq!(stats.skipped_mode, 1);
    assert_eq!(out.edits.len(), 26);
    for pair in out.edits.windows(2) {
        let a = (pair[0].pos.y, pair[0].pos.z, pair[0].pos.x);
        let b = (pair[1].pos.y, pair[1].pos.z, pair[1].pos.x);
        assert!(a < b, "edits not in ascending YZX order: {a:?} vs {b:?}");
    }

    world
        .set_block(BlockPos::new(5, 65, 5), builtin::DIRT, &reg)
        .unwrap();
    let out = execute(
        &parse("fill 4 64 4 6 66 6 glass hollow").unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    let stats = out.fill_stats.unwrap();
    assert_eq!(stats.placed, 27);
    assert_eq!(world.get_block(BlockPos::new(5, 65, 5)), builtin::AIR);
    assert_eq!(world.get_block(BlockPos::new(4, 64, 4)), builtin::GLASS);

    let out = execute(
        &parse(&format!("fill 15 {MAX_Y} 0 16 {} 0 stone", MAX_Y + 1)).unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap();
    let stats = out.fill_stats.unwrap();
    assert_eq!(stats.volume, 4);
    assert_eq!(stats.placed, 1);
    assert_eq!(stats.skipped_unloaded, 1);
    assert_eq!(stats.skipped_out_of_bounds, 2);
    assert_eq!(stats.skipped(), 3);

    let err = execute(
        &parse(&format!("fill 0 {MIN_Y} 0 32 {} 31 stone", MIN_Y + 31)).unwrap(),
        &caller,
        &mut world,
        &reg,
    )
    .unwrap_err();
    assert_eq!(
        err,
        CommandError::FillVolumeExceeded {
            volume: 33_792,
            max: MAX_FILL_VOLUME,
        }
    );
    assert_eq!(world.get_block(BlockPos::new(0, MIN_Y, 0)), builtin::AIR);
}

#[test]
fn permission_levels_zero_through_four_enforce_access_before_execution() {
    let reg = Registry::builtin();
    let mut world = world_with_chunks(&[(0, 0)]);

    let help_cmd = parse("help").unwrap();
    let say_cmd = parse("say hi").unwrap();
    let setblock_bad_block = parse("setblock 0 64 0 zc:nonexistent").unwrap();

    let l0 = StubCaller::new(PermissionLevel::ALL);
    assert!(execute(&help_cmd, &l0, &mut world, &reg).is_ok());
    assert_eq!(
        execute(&say_cmd, &l0, &mut world, &reg).unwrap_err(),
        CommandError::PermissionDenied {
            command: "say",
            required: PermissionLevel::MODERATOR,
            actual: PermissionLevel::ALL,
        }
    );
    assert_eq!(
        execute(&setblock_bad_block, &l0, &mut world, &reg).unwrap_err(),
        CommandError::PermissionDenied {
            command: "setblock",
            required: PermissionLevel::GAMEMASTER,
            actual: PermissionLevel::ALL,
        }
    );

    let l1 = StubCaller::new(PermissionLevel::MODERATOR);
    assert!(execute(&help_cmd, &l1, &mut world, &reg).is_ok());
    assert!(execute(&say_cmd, &l1, &mut world, &reg).is_ok());
    assert!(matches!(
        execute(&setblock_bad_block, &l1, &mut world, &reg),
        Err(CommandError::PermissionDenied { .. })
    ));

    for lvl in [
        PermissionLevel::GAMEMASTER,
        PermissionLevel::ADMIN,
        PermissionLevel::OWNER,
    ] {
        let caller = StubCaller::new(lvl);
        assert!(execute(&help_cmd, &caller, &mut world, &reg).is_ok());
        assert!(execute(&say_cmd, &caller, &mut world, &reg).is_ok());
        assert!(matches!(
            execute(&setblock_bad_block, &caller, &mut world, &reg),
            Err(CommandError::UnknownBlock { .. })
        ));
    }

    assert_eq!(PermissionLevel::new(5), None);
}

#[test]
fn completion_generates_from_spec_table_for_commands_subcommands_modes_and_blocks() {
    let blocks = &["zc:stone", "zc:sand", "zc:dirt", "zc:oak_planks"];
    let players = &["Neon", "Muse"];
    let ctx = CompletionContext::new(blocks, players);

    assert_eq!(complete("/s", blocks), vec!["/seed", "/setblock", "/say"]);
    assert_eq!(complete("g", blocks), vec!["gamemode", "give"]);
    assert_eq!(complete("/", blocks).len(), COMMAND_SPECS.len());

    assert_eq!(complete("/time ", blocks), vec!["set", "add", "query"]);
    assert_eq!(complete("/time set n", blocks), vec!["noon", "night"]);
    assert_eq!(complete("/time query d", blocks), vec!["daytime", "day"]);

    assert_eq!(
        complete("/gamemode ", blocks),
        vec!["survival", "creative", "adventure", "spectator"]
    );
    assert_eq!(
        complete("/gamemode s", blocks),
        vec!["survival", "spectator"]
    );

    assert_eq!(
        complete("/setblock 0 64 0 s", blocks),
        vec!["zc:stone", "zc:sand"]
    );
    assert_eq!(complete("/setblock 0 64 0 zc:st", blocks), vec!["zc:stone"]);
    assert_eq!(
        complete("/fill 0 64 0 1 64 1 stone ", blocks),
        vec!["replace", "keep", "hollow", "outline"]
    );

    assert_eq!(complete_with_context("/tp N", &ctx), vec!["Neon"]);
    assert_eq!(
        complete_with_context("/tp @", &ctx),
        vec!["@p", "@a", "@e", "@s", "@r"]
    );
}

#[test]
fn fuzz_10k_deterministic_pseudo_random_utf8_strings_never_panic() {
    let alphabet: &[char] = &[
        '/', ' ', '\t', '\n', 'a', 'z', '0', '9', '-', '.', '~', '^', '@', '[', ']', '=', ',', '!',
        '"', '\\', ':', 'p', 's', 'e', 'r', 'é', '中', '🦀', '\0',
    ];
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next_u64 = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        state
    };

    let blocks = &["zc:stone", "zc:dirt"];
    for i in 0..10_000 {
        let len = usize::try_from(next_u64() % 96).unwrap_or(0);
        let mut s = String::with_capacity(len * 2);
        if i % 5 == 0 {
            let cmd = COMMAND_SPECS[i % COMMAND_SPECS.len()].name;
            s.push('/');
            s.push_str(cmd);
            s.push(' ');
        }
        for _ in 0..len {
            let idx = usize::try_from(next_u64() % (alphabet.len() as u64)).unwrap_or(0);
            s.push(alphabet[idx]);
        }
        let _ = parse(&s);
        let _ = complete(&s, blocks);
    }
}

#[test]
fn documented_type_sizes_are_compact() {
    assert_eq!(size_of::<PermissionLevel>(), 1);
    assert_eq!(size_of::<Gamemode>(), 1);
    assert_eq!(size_of::<SetBlockMode>(), 1);
    assert_eq!(size_of::<FillMode>(), 1);
    assert_eq!(size_of::<SelectorBase>(), 1);
    assert_eq!(size_of::<SortOrder>(), 1);
    assert_eq!(size_of::<WorldEdit>(), 16);
    assert_eq!(size_of::<Span>(), 16);
    assert_eq!(size_of::<Pos3>(), 24);
    assert_eq!(size_of::<LookAngles>(), 16);
}
