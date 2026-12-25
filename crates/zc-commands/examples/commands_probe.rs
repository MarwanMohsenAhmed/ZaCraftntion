//! Hands-on probe for `zc-commands`: parse + execute the 9 commands
//! against a small world, permission refusal, tab completion, and
//! parse-error suggestions.
//!
//! Run: `cargo run -p zc-commands --example commands_probe`

#![forbid(unsafe_code)]

use zc_commands::{
    complete, execute, parse, CallerContext, LookAngles, PermissionLevel, Pos3, TargetId, WorldTime,
};
use zc_registry::Registry;
use zc_world::{ChunkColumn, ChunkPos, World};

struct ProbeCaller {
    perm: PermissionLevel,
}

impl CallerContext for ProbeCaller {
    fn caller_name(&self) -> &'static str {
        "mark"
    }
    fn caller_position(&self) -> Pos3 {
        Pos3::new(8.5, 2.0, 8.5)
    }
    fn caller_look(&self) -> LookAngles {
        LookAngles::new(0.0, 0.0)
    }
    fn permission_level(&self) -> PermissionLevel {
        self.perm
    }
    fn world_seed(&self) -> u64 {
        0x5a43_5232_2026_0001
    }
    fn world_time(&self) -> WorldTime {
        WorldTime {
            day_time: 6_000,
            game_time: 54_000,
        }
    }
    fn resolve_player(&self, name: &str) -> Option<TargetId> {
        (name == "mark").then(|| TargetId::new(name.to_owned()))
    }
}

fn run(input: &str, caller: &ProbeCaller, world: &mut World, reg: &Registry) {
    match parse(input) {
        Ok(command) => match execute(&command, caller, world, reg) {
            Ok(outcome) => {
                println!(
                    "{input:<38} -> edits={} effects={:?} messages={:?}",
                    outcome.edits.len(),
                    outcome.effects,
                    outcome.messages
                );
            }
            Err(err) => println!("{input:<38} -> refused: {err}"),
        },
        Err(err) => println!("{input:<38} -> parse error: {err}"),
    }
}

fn main() {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    let owner = ProbeCaller {
        perm: PermissionLevel::OWNER,
    };
    let guest = ProbeCaller {
        perm: PermissionLevel::ALL,
    };

    println!("== zc-commands probe ==");
    run("/setblock 8 1 8 stone", &owner, &mut world, &reg);
    run("/fill 6 1 6 10 1 10 grass_block", &owner, &mut world, &reg);
    run("/fill 6 2 6 10 2 10 glass hollow", &owner, &mut world, &reg);
    run("/time set noon", &owner, &mut world, &reg);
    run("/time query daytime", &owner, &mut world, &reg);
    run("/seed", &owner, &mut world, &reg);
    run("/give @s glowstone 64", &owner, &mut world, &reg);
    run("/tp @s ~ ~5 ~", &owner, &mut world, &reg);
    run("/gamemode creative @s", &owner, &mut world, &reg);
    run("/say hello world", &owner, &mut world, &reg);
    println!();
    println!("-- permissions and errors --");
    run("/setblock 8 1 8 tnt", &guest, &mut world, &reg);
    run("/help", &guest, &mut world, &reg);
    run("/setblok 8 1 8 stone", &owner, &mut world, &reg);
    run("/give @e stone 1", &owner, &mut world, &reg);
    run("/fill 0 0 0 100 100 100 stone", &owner, &mut world, &reg);
    println!();
    println!("-- tab completion --");
    let blocks = ["stone", "grass_block", "glass", "glowstone"];
    for partial in [
        "/t",
        "/time set ",
        "/time query ",
        "/setblock 8 1 8 g",
        "/tp @",
    ] {
        println!("{partial:<18} -> {:?}", complete(partial, &blocks));
    }
}
