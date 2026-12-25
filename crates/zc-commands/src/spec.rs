use crate::types::{FillMode, Gamemode, PermissionLevel, SetBlockMode, TimePreset, TimeQuery};

/// Subcommands for the `time` command.
pub const TIME_SUBCOMMANDS: &[&str] = &["set", "add", "query"];

/// Argument kind descriptor used by both `help` and `complete` from `COMMAND_SPECS`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ArgKind {
    /// Another command name from `COMMAND_SPECS`.
    CommandName,
    /// Target selector (`@p`, `@a`, `@e`, `@s`, `@r`, or player name).
    Target,
    /// Single coordinate axis (`<n>`, `~[n]`, or `^[n]`).
    Coord,
    /// Single rotation angle (`<deg>` or `~[deg]`).
    Rotation,
    /// Fixed set of literal keyword choices.
    LiteralSet(&'static [&'static str]),
    /// Context-dependent value after `time <subcommand>`.
    TimeValue,
    /// Gamemode keyword.
    Gamemode,
    /// Block or item `NamespacedId`.
    BlockOrItem,
    /// Integer item count.
    Count,
    /// `setblock` placement mode.
    SetBlockMode,
    /// `fill` mode.
    FillMode,
    /// Rest-of-line message text.
    GreedyMessage,
}

/// Positional argument descriptor in a `CommandSpec`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ArgSpec {
    /// Argument placeholder name used in help output.
    pub name: &'static str,
    /// Semantic argument kind used for completion.
    pub kind: ArgKind,
    /// `true` if the argument may be omitted.
    pub optional: bool,
}

/// Declarative specification of one command.
///
/// Single source of truth for `help`, tab-completion (`complete`), permission checks,
/// and unknown-command suggestions.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CommandSpec {
    /// Canonical lowercase command name.
    pub name: &'static str,
    /// Minimum permission level required to execute the command.
    pub permission: PermissionLevel,
    /// Human-readable usage synopsis (without leading `/`).
    pub usage: &'static str,
    /// Short one-line English description.
    pub summary: &'static str,
    /// Positional argument descriptors.
    pub args: &'static [ArgSpec],
}

const HELP_ARGS: &[ArgSpec] = &[ArgSpec {
    name: "command",
    kind: ArgKind::CommandName,
    optional: true,
}];

const TP_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "target",
        kind: ArgKind::Target,
        optional: false,
    },
    ArgSpec {
        name: "x",
        kind: ArgKind::Coord,
        optional: false,
    },
    ArgSpec {
        name: "y",
        kind: ArgKind::Coord,
        optional: false,
    },
    ArgSpec {
        name: "z",
        kind: ArgKind::Coord,
        optional: false,
    },
    ArgSpec {
        name: "yaw",
        kind: ArgKind::Rotation,
        optional: true,
    },
    ArgSpec {
        name: "pitch",
        kind: ArgKind::Rotation,
        optional: true,
    },
];

const TIME_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "action",
        kind: ArgKind::LiteralSet(TIME_SUBCOMMANDS),
        optional: false,
    },
    ArgSpec {
        name: "value",
        kind: ArgKind::TimeValue,
        optional: true,
    },
];

const SEED_ARGS: &[ArgSpec] = &[];

const GAMEMODE_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "mode",
        kind: ArgKind::Gamemode,
        optional: false,
    },
    ArgSpec {
        name: "target",
        kind: ArgKind::Target,
        optional: true,
    },
];

const GIVE_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "target",
        kind: ArgKind::Target,
        optional: false,
    },
    ArgSpec {
        name: "item",
        kind: ArgKind::BlockOrItem,
        optional: false,
    },
    ArgSpec {
        name: "count",
        kind: ArgKind::Count,
        optional: true,
    },
];

const SETBLOCK_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "x",
        kind: ArgKind::Coord,
        optional: false,
    },
    ArgSpec {
        name: "y",
        kind: ArgKind::Coord,
        optional: false,
    },
    ArgSpec {
        name: "z",
        kind: ArgKind::Coord,
        optional: false,
    },
    ArgSpec {
        name: "block",
        kind: ArgKind::BlockOrItem,
        optional: false,
    },
    ArgSpec {
        name: "mode",
        kind: ArgKind::SetBlockMode,
        optional: true,
    },
];

const FILL_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "x1",
        kind: ArgKind::Coord,
        optional: false,
    },
    ArgSpec {
        name: "y1",
        kind: ArgKind::Coord,
        optional: false,
    },
    ArgSpec {
        name: "z1",
        kind: ArgKind::Coord,
        optional: false,
    },
    ArgSpec {
        name: "x2",
        kind: ArgKind::Coord,
        optional: false,
    },
    ArgSpec {
        name: "y2",
        kind: ArgKind::Coord,
        optional: false,
    },
    ArgSpec {
        name: "z2",
        kind: ArgKind::Coord,
        optional: false,
    },
    ArgSpec {
        name: "block",
        kind: ArgKind::BlockOrItem,
        optional: false,
    },
    ArgSpec {
        name: "mode",
        kind: ArgKind::FillMode,
        optional: true,
    },
];

const SAY_ARGS: &[ArgSpec] = &[ArgSpec {
    name: "message",
    kind: ArgKind::GreedyMessage,
    optional: false,
}];

/// Canonical table of all v1 commands.
pub const COMMAND_SPECS: &[CommandSpec] = &[
    CommandSpec {
        name: "help",
        permission: PermissionLevel::ALL,
        usage: "help [command]",
        summary: "Show available commands or detailed usage for one command.",
        args: HELP_ARGS,
    },
    CommandSpec {
        name: "tp",
        permission: PermissionLevel::GAMEMASTER,
        usage: "tp <target> <x> <y> <z> [yaw pitch]",
        summary: "Teleport a target to world, relative, or local coordinates.",
        args: TP_ARGS,
    },
    CommandSpec {
        name: "time",
        permission: PermissionLevel::GAMEMASTER,
        usage: "time <set|add|query> [day|night|noon|midnight|ticks|daytime|gametime]",
        summary: "Set, advance, or query the world clock.",
        args: TIME_ARGS,
    },
    CommandSpec {
        name: "seed",
        permission: PermissionLevel::GAMEMASTER,
        usage: "seed",
        summary: "Display the world generation seed.",
        args: SEED_ARGS,
    },
    CommandSpec {
        name: "gamemode",
        permission: PermissionLevel::GAMEMASTER,
        usage: "gamemode <survival|creative|adventure|spectator> [target]",
        summary: "Change the gamemode of the caller or a named target.",
        args: GAMEMODE_ARGS,
    },
    CommandSpec {
        name: "give",
        permission: PermissionLevel::GAMEMASTER,
        usage: "give <target> <item> [count]",
        summary: "Give registered items to a target (count 1..=6400).",
        args: GIVE_ARGS,
    },
    CommandSpec {
        name: "setblock",
        permission: PermissionLevel::GAMEMASTER,
        usage: "setblock <x> <y> <z> <block> [replace|keep|destroy]",
        summary: "Set a single block in a loaded chunk.",
        args: SETBLOCK_ARGS,
    },
    CommandSpec {
        name: "fill",
        permission: PermissionLevel::GAMEMASTER,
        usage: "fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [replace|keep|hollow|outline]",
        summary: "Fill a box up to 32768 blocks in deterministic YZX order.",
        args: FILL_ARGS,
    },
    CommandSpec {
        name: "say",
        permission: PermissionLevel::MODERATOR,
        usage: "say <message...>",
        summary: "Broadcast a message tagged with the caller name.",
        args: SAY_ARGS,
    },
];

/// Looks up a command specification by exact lowercase name.
#[must_use]
pub fn find_command_spec(name: &str) -> Option<&'static CommandSpec> {
    COMMAND_SPECS.iter().find(|spec| spec.name == name)
}

/// Returns all canonical command names in `COMMAND_SPECS` order.
#[must_use]
pub fn command_names() -> Vec<&'static str> {
    COMMAND_SPECS.iter().map(|spec| spec.name).collect()
}

/// Formats the overview help lines from `COMMAND_SPECS`.
#[must_use]
pub fn format_help_all() -> Vec<String> {
    let mut lines = Vec::with_capacity(COMMAND_SPECS.len() + 1);
    lines.push(format!("Available commands ({}):", COMMAND_SPECS.len()));
    for spec in COMMAND_SPECS {
        lines.push(format!(
            "/{} (level {}) - {}",
            spec.usage, spec.permission, spec.summary
        ));
    }
    lines
}

/// Formats detailed help lines for a single command from `COMMAND_SPECS`.
#[must_use]
pub fn format_help_command(name: &str) -> Option<Vec<String>> {
    let spec = find_command_spec(name)?;
    let mut lines = vec![
        format!("Usage: /{}", spec.usage),
        format!("Permission level: {}", spec.permission),
        format!("Description: {}", spec.summary),
    ];
    if !spec.args.is_empty() {
        let mut arg_summary = String::from("Arguments:");
        for arg in spec.args {
            arg_summary.push(' ');
            if arg.optional {
                arg_summary.push('[');
                arg_summary.push_str(arg.name);
                arg_summary.push(']');
            } else {
                arg_summary.push('<');
                arg_summary.push_str(arg.name);
                arg_summary.push('>');
            }
        }
        lines.push(arg_summary);
    }
    Some(lines)
}

/// All `time` value literals across subcommands (`set` presets plus
/// `query` targets, `day` deduplicated). Subcommand-specific completion
/// should prefer [`time_value_literals`].
pub const TIME_VALUE_LITERALS: &[&str] =
    &["day", "noon", "night", "midnight", "daytime", "gametime"];

/// Returns keyword choices for a given `ArgKind`, when fixed.
#[must_use]
pub const fn arg_kind_literals(kind: ArgKind) -> &'static [&'static str] {
    match kind {
        ArgKind::LiteralSet(items) => items,
        ArgKind::Gamemode => Gamemode::NAMES,
        ArgKind::SetBlockMode => SetBlockMode::NAMES,
        ArgKind::FillMode => FillMode::NAMES,
        ArgKind::TimeValue => TIME_VALUE_LITERALS,
        _ => &[],
    }
}

/// Returns keyword choices for `time <subcommand> <value>`.
#[must_use]
pub fn time_value_literals(subcommand: &str) -> &'static [&'static str] {
    match subcommand {
        "set" => TimePreset::NAMES,
        "query" => TimeQuery::NAMES,
        _ => &[],
    }
}

/// Finds the closest candidate in `candidates` within `max_distance` Levenshtein edits.
///
/// Ties are broken deterministically by candidate slice order.
#[must_use]
pub fn closest_match<'a>(
    input: &str,
    candidates: &[&'a str],
    max_distance: usize,
) -> Option<&'a str> {
    if input.is_empty() {
        return None;
    }
    let lowered = input.to_ascii_lowercase();
    let input_chars = lowered.chars().count();
    let mut best: Option<(&'a str, usize)> = None;
    for &candidate in candidates {
        let cand_chars = candidate.chars().count();
        if input_chars.abs_diff(cand_chars) > max_distance {
            continue;
        }
        let dist = levenshtein(&lowered, candidate);
        if dist <= max_distance {
            let replace = match best {
                None => true,
                Some((_, best_dist)) => dist < best_dist,
            };
            if replace {
                best = Some((candidate, dist));
            }
        }
    }
    best.map(|(name, _)| name)
}

/// Computes Levenshtein edit distance over Unicode scalar values.
#[must_use]
pub fn levenshtein(a: &str, b: &str) -> usize {
    let b_chars: Vec<char> = b.chars().collect();
    let m = b_chars.len();
    let mut prev: Vec<usize> = (0..=m).collect();
    let mut curr = vec![0usize; m + 1];

    for (i, ca) in a.chars().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b_chars.iter().enumerate() {
            let cost = usize::from(ca != cb);
            let del = prev[j + 1] + 1;
            let ins = curr[j] + 1;
            let sub = prev[j] + cost;
            curr[j + 1] = del.min(ins).min(sub);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[m]
}
