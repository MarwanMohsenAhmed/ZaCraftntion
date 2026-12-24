use crate::selector::SelectorBase;
use crate::spec::{
    arg_kind_literals, find_command_spec, time_value_literals, ArgKind, COMMAND_SPECS,
};
use crate::types::{DEFAULT_NAMESPACE, MAX_INPUT_LEN};

/// Optional caller-provided completion lists (block/item keys and online player names).
#[derive(Copy, Clone, Debug, Default)]
pub struct CompletionContext<'a> {
    /// Known block/item names (e.g. `["zc:stone", "zc:dirt"]` or bare names).
    pub blocks: &'a [&'a str],
    /// Known player names for target completion.
    pub players: &'a [&'a str],
}

impl<'a> CompletionContext<'a> {
    /// Creates a context carrying a block/item list.
    #[must_use]
    pub const fn with_blocks(blocks: &'a [&'a str]) -> Self {
        Self {
            blocks,
            players: &[],
        }
    }

    /// Creates a context carrying both block/item and player lists.
    #[must_use]
    pub const fn new(blocks: &'a [&'a str], players: &'a [&'a str]) -> Self {
        Self { blocks, players }
    }
}

/// Generates tab-completion suggestions for `input` using `COMMAND_SPECS` and
/// an optional slice of known block/item names.
#[must_use]
pub fn complete(input: &str, blocks: &[&str]) -> Vec<String> {
    complete_with_context(input, &CompletionContext::with_blocks(blocks))
}

/// Generates tab-completion suggestions for `input` using `COMMAND_SPECS` and
/// a `CompletionContext` (blocks/items and player names).
///
/// Suggestions are returned as candidate tokens for the active word in deterministic order.
#[must_use]
pub fn complete_with_context(input: &str, ctx: &CompletionContext<'_>) -> Vec<String> {
    if input.len() > MAX_INPUT_LEN {
        return Vec::new();
    }

    let trimmed_start = input.trim_start();
    let (has_slash, body) = match trimmed_start.strip_prefix('/') {
        Some(rest) => (true, rest),
        None => (false, trimmed_start),
    };

    if body.is_empty() {
        return COMMAND_SPECS
            .iter()
            .map(|spec| {
                if has_slash {
                    format!("/{}", spec.name)
                } else {
                    spec.name.to_owned()
                }
            })
            .collect();
    }

    let trailing_ws = body.chars().last().is_some_and(char::is_whitespace);
    let tokens: Vec<&str> = body.split_whitespace().collect();
    if tokens.is_empty() {
        return Vec::new();
    }

    // Still typing the command name itself.
    if tokens.len() == 1 && !trailing_ws {
        let prefix = tokens[0];
        return COMMAND_SPECS
            .iter()
            .filter(|spec| spec.name.starts_with(prefix))
            .map(|spec| {
                if has_slash {
                    format!("/{}", spec.name)
                } else {
                    spec.name.to_owned()
                }
            })
            .collect();
    }

    let Some(spec) = find_command_spec(tokens[0]) else {
        return Vec::new();
    };

    // Determine which argument slot (0-based in `spec.args`) is being completed.
    let (arg_index, prefix) = if trailing_ws {
        (tokens.len() - 1, "")
    } else {
        (tokens.len() - 2, tokens[tokens.len() - 1])
    };

    let Some(arg_spec) = spec.args.get(arg_index) else {
        return Vec::new();
    };

    match arg_spec.kind {
        ArgKind::CommandName => COMMAND_SPECS
            .iter()
            .filter(|c| c.name.starts_with(prefix))
            .map(|c| c.name.to_owned())
            .collect(),
        ArgKind::Target => {
            let mut out = Vec::new();
            for &base in SelectorBase::TOKENS {
                if base.starts_with(prefix) {
                    out.push(base.to_owned());
                }
            }
            for &player in ctx.players {
                if player.starts_with(prefix) && !out.iter().any(|s| s == player) {
                    out.push(player.to_owned());
                }
            }
            out
        }
        ArgKind::TimeValue => {
            let sub = tokens.get(1).copied().unwrap_or("");
            time_value_literals(sub)
                .iter()
                .filter(|lit| lit.starts_with(prefix))
                .map(|&lit| lit.to_owned())
                .collect()
        }
        ArgKind::BlockOrItem => complete_block_names(prefix, ctx.blocks),
        ArgKind::LiteralSet(_) | ArgKind::Gamemode | ArgKind::SetBlockMode | ArgKind::FillMode => {
            arg_kind_literals(arg_spec.kind)
                .iter()
                .filter(|lit| lit.starts_with(prefix))
                .map(|&lit| lit.to_owned())
                .collect()
        }
        ArgKind::Coord | ArgKind::Rotation | ArgKind::Count | ArgKind::GreedyMessage => Vec::new(),
    }
}

fn complete_block_names(prefix: &str, blocks: &[&str]) -> Vec<String> {
    let ns_prefix = format!("{DEFAULT_NAMESPACE}:");
    let mut out = Vec::new();
    for &entry in blocks {
        let bare = entry.strip_prefix(&ns_prefix);
        let matches = if prefix.contains(':') {
            entry.starts_with(prefix)
        } else {
            entry.starts_with(prefix) || bare.is_some_and(|b| b.starts_with(prefix))
        };
        if matches && !out.iter().any(|s| s == entry) {
            out.push(entry.to_owned());
        }
    }
    out
}
