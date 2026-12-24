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

    // Match the parser rule: leading '/' must immediately precede the command name.
    if has_slash && body.chars().next().is_some_and(char::is_whitespace) {
        return Vec::new();
    }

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

    let (tokens, trailing_ws) = tokenize_for_completion(body);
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
        ArgKind::CommandName => {
            let clean_prefix = prefix.strip_prefix('/').unwrap_or(prefix);
            COMMAND_SPECS
                .iter()
                .filter(|c| c.name.starts_with(clean_prefix))
                .map(|c| c.name.to_owned())
                .collect()
        }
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

/// Splits `body` into command tokens while keeping selector `[...]` brackets
/// and quoted `"..."` strings intact as a single token.
///
/// Returns `(tokens, trailing_ws)` where `trailing_ws` is `true` only when the
/// input ends with whitespace outside open brackets and quotes.
fn tokenize_for_completion(body: &str) -> (Vec<&str>, bool) {
    let mut tokens = Vec::new();
    let mut token_start: Option<usize> = None;
    let mut in_brackets = false;
    let mut in_quotes = false;
    let mut escaped = false;

    for (idx, c) in body.char_indices() {
        if token_start.is_none() {
            if c.is_whitespace() {
                continue;
            }
            token_start = Some(idx);
        }

        if in_quotes {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_quotes = false;
            }
        } else if in_brackets {
            if c == '"' {
                in_quotes = true;
            } else if c == ']' {
                in_brackets = false;
            }
        } else if c == '[' {
            in_brackets = true;
        } else if c.is_whitespace() {
            if let Some(start) = token_start.take() {
                tokens.push(&body[start..idx]);
            }
        }
    }

    let trailing_ws = if let Some(start) = token_start {
        tokens.push(&body[start..]);
        false
    } else {
        !in_brackets && !in_quotes && body.chars().last().is_some_and(char::is_whitespace)
    };

    (tokens, trailing_ws)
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
