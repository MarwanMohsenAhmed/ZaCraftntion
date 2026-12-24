use std::fmt;

use crate::coord::{Coordinate, Coords3, Rotation};
use crate::selector::{
    DistanceRange, SelectorArg, SelectorBase, SortOrder, TargetSelector, SELECTOR_ARG_KEYS,
};
use crate::spec::{closest_match, command_names, TIME_SUBCOMMANDS};
use crate::types::{
    Command, FillMode, Gamemode, NamespacedId, SetBlockMode, Span, TimeAction, TimePreset,
    TimeQuery, MAX_INPUT_LEN, MAX_PLAYER_NAME_LEN,
};

/// Classification of a command parse error.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ParseErrorKind {
    /// Input exceeded `MAX_INPUT_LEN` bytes.
    InputTooLong,
    /// Input was empty or contained only `/` and whitespace.
    EmptyInput,
    /// Command name is not in the v1 command set.
    UnknownCommand,
    /// A required positional argument is missing.
    MissingArgument,
    /// Unexpected extra tokens appeared after a complete command.
    TrailingInput,
    /// Numeric argument could not be parsed or was non-finite.
    InvalidNumber,
    /// Coordinate mixed `^` local syntax with absolute or `~` relative syntax.
    MixedLocalCoordinates,
    /// Rotation angle used `^` local syntax.
    LocalRotationUnsupported,
    /// Invalid keyword for a subcommand or enum argument.
    InvalidKeyword,
    /// Invalid namespaced block/item/entity identifier.
    InvalidIdentifier,
    /// Invalid target selector base or player name.
    InvalidTarget,
    /// Unknown key inside selector brackets `[...]`.
    UnknownSelectorArg,
    /// Duplicate key inside selector brackets `[...]`.
    DuplicateSelectorArg,
    /// Invalid value for a known selector argument.
    InvalidSelectorValue,
    /// Malformed or unterminated selector bracket syntax.
    MalformedSelectorSyntax,
}

/// Structured parse error carrying an exact UTF-8 byte span, English message,
/// and optional suggestion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    /// Classification of the parse failure.
    pub kind: ParseErrorKind,
    /// Half-open UTF-8 byte span into the original input (guaranteed char-boundary aligned).
    pub span: Span,
    /// Human-readable English diagnostic message.
    pub message: String,
    /// Optional closest valid command/keyword suggestion.
    pub suggestion: Option<String>,
}

impl ParseError {
    /// Returns the starting UTF-8 byte offset of the error in the original input.
    #[must_use]
    pub const fn byte_offset(&self) -> usize {
        self.span.start
    }

    fn new(kind: ParseErrorKind, span: Span, message: impl Into<String>) -> Self {
        Self {
            kind,
            span,
            message: message.into(),
            suggestion: None,
        }
    }

    fn with_suggestion(mut self, suggestion: Option<&str>) -> Self {
        self.suggestion = suggestion.map(str::to_owned);
        self
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "parse error at {}: {}", self.span, self.message)?;
        if let Some(ref sug) = self.suggestion {
            write!(f, " (did you mean '{sug}'?)")?;
        }
        Ok(())
    }
}

impl std::error::Error for ParseError {}

/// Parses a single command line into a typed `Command` AST.
///
/// Accepts an optional leading `/` and ignores leading/trailing Unicode whitespace
/// (`char::is_whitespace`). Rejects inputs longer than `MAX_INPUT_LEN` bytes.
/// Never panics on any UTF-8 input, and every returned `ParseError::span` lies on
/// valid UTF-8 character boundaries of `input`.
///
/// # Errors
/// Returns a `ParseError` with the exact offending UTF-8 byte span, an English message,
/// and a suggestion when a close known keyword/command exists.
pub fn parse(input: &str) -> Result<Command, ParseError> {
    if input.len() > MAX_INPUT_LEN {
        let start = floor_char_boundary(input, MAX_INPUT_LEN);
        return Err(ParseError::new(
            ParseErrorKind::InputTooLong,
            Span::new(start, input.len()),
            format!(
                "command input is {} bytes, exceeding the {MAX_INPUT_LEN}-byte limit",
                input.len()
            ),
        ));
    }

    let mut cur = Cursor::new(input);
    cur.skip_ws();
    if cur.is_eof() {
        return Err(ParseError::new(
            ParseErrorKind::EmptyInput,
            Span::point(cur.pos),
            "command cannot be empty",
        ));
    }

    if cur.peek_char() == Some('/') {
        cur.advance_char();
        // Leading '/' must immediately precede the command name (no whitespace after '/').
        if cur.is_eof() || cur.peek_char().is_some_and(char::is_whitespace) {
            return Err(ParseError::new(
                ParseErrorKind::EmptyInput,
                Span::point(cur.pos),
                "expected command name after '/'",
            ));
        }
    }

    let (cmd_name, cmd_span) = cur.read_word().ok_or_else(|| {
        ParseError::new(
            ParseErrorKind::EmptyInput,
            Span::point(cur.pos),
            "expected command name",
        )
    })?;

    match cmd_name {
        "help" => parse_help(&mut cur),
        "tp" => parse_tp(&mut cur),
        "time" => parse_time(&mut cur),
        "seed" => parse_seed(&mut cur),
        "gamemode" => parse_gamemode(&mut cur),
        "give" => parse_give(&mut cur),
        "setblock" => parse_setblock(&mut cur),
        "fill" => parse_fill(&mut cur),
        "say" => parse_say(&mut cur),
        other => {
            let names = command_names();
            let sug = closest_match(other, &names, 2);
            Err(ParseError::new(
                ParseErrorKind::UnknownCommand,
                cmd_span,
                format!("unknown command '{other}'"),
            )
            .with_suggestion(sug))
        }
    }
}

fn floor_char_boundary(s: &str, mut index: usize) -> usize {
    if index >= s.len() {
        return s.len();
    }
    while index > 0 && !s.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn parse_help(cur: &mut Cursor<'_>) -> Result<Command, ParseError> {
    cur.skip_ws();
    if cur.is_eof() {
        return Ok(Command::Help { command: None });
    }
    let (arg, arg_span) = cur.read_word().ok_or_else(|| {
        ParseError::new(
            ParseErrorKind::MissingArgument,
            Span::point(cur.pos),
            "expected command name",
        )
    })?;
    let stripped = arg.strip_prefix('/').unwrap_or(arg);
    if stripped.is_empty() {
        return Err(ParseError::new(
            ParseErrorKind::InvalidKeyword,
            arg_span,
            "expected command name after '/' in help argument",
        ));
    }
    ensure_eof(cur)?;
    Ok(Command::Help {
        command: Some(stripped.to_owned()),
    })
}

fn parse_tp(cur: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let target = parse_target_arg(cur, "target")?;
    let destination = parse_coords3(cur, "x", "y", "z")?;
    cur.skip_ws();
    let rotation = if cur.is_eof() {
        None
    } else {
        let yaw = parse_rotation_coord(cur, "yaw")?;
        let pitch = parse_rotation_coord(cur, "pitch")?;
        Some(Rotation { yaw, pitch })
    };
    ensure_eof(cur)?;
    Ok(Command::Tp {
        target,
        destination,
        rotation,
    })
}

fn parse_time(cur: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let (sub, sub_span) = cur.read_word_required("subcommand (set, add, or query)")?;
    let action = match sub {
        "set" => {
            let (val, val_span) =
                cur.read_word_required("time preset (day, noon, night, midnight) or ticks")?;
            if let Some(preset) = TimePreset::from_name(val) {
                TimeAction::Set(preset.ticks())
            } else {
                let ticks = val.parse::<u64>().map_err(|_| {
                    let looks_numeric = val
                        .as_bytes()
                        .first()
                        .is_some_and(|&b| b.is_ascii_digit() || b == b'-' || b == b'+');
                    if looks_numeric {
                        ParseError::new(
                            ParseErrorKind::InvalidNumber,
                            val_span,
                            format!(
                                "invalid tick value '{val}'; expected a non-negative 64-bit integer"
                            ),
                        )
                    } else {
                        let sug = closest_match(val, TimePreset::NAMES, 2);
                        ParseError::new(
                            ParseErrorKind::InvalidKeyword,
                            val_span,
                            format!(
                                "expected time preset (day, noon, night, midnight) or non-negative integer ticks, got '{val}'"
                            ),
                        )
                        .with_suggestion(sug)
                    }
                })?;
                TimeAction::Set(ticks)
            }
        }
        "add" => {
            let (val, val_span) = cur.read_word_required("non-negative integer ticks")?;
            let ticks = val.parse::<u64>().map_err(|_| {
                ParseError::new(
                    ParseErrorKind::InvalidNumber,
                    val_span,
                    format!("expected non-negative integer ticks for 'time add', got '{val}'"),
                )
            })?;
            TimeAction::Add(ticks)
        }
        "query" => {
            cur.skip_ws();
            if cur.is_eof() {
                TimeAction::Query(TimeQuery::Daytime)
            } else {
                let (val, val_span) =
                    cur.read_word_required("time query (daytime, gametime, day)")?;
                let query = TimeQuery::from_name(val).ok_or_else(|| {
                    let sug = closest_match(val, TimeQuery::NAMES, 2);
                    ParseError::new(
                        ParseErrorKind::InvalidKeyword,
                        val_span,
                        format!("unknown time query '{val}'; expected daytime, gametime, or day"),
                    )
                    .with_suggestion(sug)
                })?;
                TimeAction::Query(query)
            }
        }
        other => {
            let sug = closest_match(other, TIME_SUBCOMMANDS, 2);
            return Err(ParseError::new(
                ParseErrorKind::InvalidKeyword,
                sub_span,
                format!("unknown time subcommand '{other}'; expected set, add, or query"),
            )
            .with_suggestion(sug));
        }
    };
    ensure_eof(cur)?;
    Ok(Command::Time { action })
}

fn parse_seed(cur: &mut Cursor<'_>) -> Result<Command, ParseError> {
    ensure_eof(cur)?;
    Ok(Command::Seed)
}

fn parse_gamemode(cur: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let (mode_tok, mode_span) =
        cur.read_word_required("gamemode (survival, creative, adventure, or spectator)")?;
    let mode = Gamemode::from_name(mode_tok).ok_or_else(|| {
        let sug = closest_match(mode_tok, Gamemode::NAMES, 2);
        ParseError::new(
            ParseErrorKind::InvalidKeyword,
            mode_span,
            format!(
                "unknown gamemode '{mode_tok}'; expected survival, creative, adventure, or spectator"
            ),
        )
        .with_suggestion(sug)
    })?;
    cur.skip_ws();
    let target = if cur.is_eof() {
        None
    } else {
        Some(parse_target_arg(cur, "target")?)
    };
    ensure_eof(cur)?;
    Ok(Command::Gamemode { mode, target })
}

fn parse_give(cur: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let target = parse_target_arg(cur, "target")?;
    let item = parse_namespaced_arg(cur, "item")?;
    cur.skip_ws();
    let count = if cur.is_eof() {
        1
    } else {
        let (tok, span) = cur.read_word_required("count")?;
        tok.parse::<u32>().map_err(|_| {
            ParseError::new(
                ParseErrorKind::InvalidNumber,
                span,
                format!("invalid item count '{tok}'; expected an unsigned 32-bit integer"),
            )
        })?
    };
    ensure_eof(cur)?;
    Ok(Command::Give {
        target,
        item,
        count,
    })
}

fn parse_setblock(cur: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let pos = parse_coords3(cur, "x", "y", "z")?;
    let block = parse_namespaced_arg(cur, "block")?;
    cur.skip_ws();
    let mode = if cur.is_eof() {
        SetBlockMode::Replace
    } else {
        let (tok, span) = cur.read_word_required("mode (replace, keep, or destroy)")?;
        SetBlockMode::from_name(tok).ok_or_else(|| {
            let sug = closest_match(tok, SetBlockMode::NAMES, 2);
            ParseError::new(
                ParseErrorKind::InvalidKeyword,
                span,
                format!("unknown setblock mode '{tok}'; expected replace, keep, or destroy"),
            )
            .with_suggestion(sug)
        })?
    };
    ensure_eof(cur)?;
    Ok(Command::SetBlock { pos, block, mode })
}

fn parse_fill(cur: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let from = parse_coords3(cur, "x1", "y1", "z1")?;
    let to = parse_coords3(cur, "x2", "y2", "z2")?;
    let block = parse_namespaced_arg(cur, "block")?;
    cur.skip_ws();
    let mode = if cur.is_eof() {
        FillMode::Replace
    } else {
        let (tok, span) = cur.read_word_required("mode (replace, keep, hollow, or outline)")?;
        FillMode::from_name(tok).ok_or_else(|| {
            let sug = closest_match(tok, FillMode::NAMES, 2);
            ParseError::new(
                ParseErrorKind::InvalidKeyword,
                span,
                format!("unknown fill mode '{tok}'; expected replace, keep, hollow, or outline"),
            )
            .with_suggestion(sug)
        })?
    };
    ensure_eof(cur)?;
    Ok(Command::Fill {
        from,
        to,
        block,
        mode,
    })
}

fn parse_say(cur: &mut Cursor<'_>) -> Result<Command, ParseError> {
    cur.skip_ws();
    if cur.is_eof() {
        return Err(ParseError::new(
            ParseErrorKind::MissingArgument,
            Span::point(cur.pos),
            "missing message for 'say'",
        ));
    }
    let rest = cur.rest().trim_end();
    if rest.is_empty() {
        return Err(ParseError::new(
            ParseErrorKind::MissingArgument,
            Span::point(cur.pos),
            "missing message for 'say'",
        ));
    }
    Ok(Command::Say {
        message: rest.to_owned(),
    })
}

fn ensure_eof(cur: &mut Cursor<'_>) -> Result<(), ParseError> {
    cur.skip_ws();
    if cur.is_eof() {
        Ok(())
    } else {
        let start = cur.pos;
        let end = cur.input.trim_end().len().max(start);
        Err(ParseError::new(
            ParseErrorKind::TrailingInput,
            Span::new(start, end),
            format!("unexpected trailing input '{}'", &cur.input[start..end]),
        ))
    }
}

fn parse_namespaced_arg(cur: &mut Cursor<'_>, label: &str) -> Result<NamespacedId, ParseError> {
    let (tok, span) = cur.read_word_required(label)?;
    NamespacedId::parse(tok).map_err(|reason| {
        ParseError::new(
            ParseErrorKind::InvalidIdentifier,
            span,
            format!("invalid {label} identifier '{tok}': {reason}"),
        )
    })
}

fn parse_coords3(
    cur: &mut Cursor<'_>,
    lx: &str,
    ly: &str,
    lz: &str,
) -> Result<Coords3, ParseError> {
    cur.skip_ws();
    let group_start = cur.pos;
    let x = parse_coordinate(cur, lx)?;
    let y = parse_coordinate(cur, ly)?;
    let z = parse_coordinate(cur, lz)?;
    let group_end = cur.pos;
    let coords = Coords3::new(x, y, z);
    if coords.is_mixed_local() {
        return Err(ParseError::new(
            ParseErrorKind::MixedLocalCoordinates,
            Span::new(group_start, group_end),
            "cannot mix '^' local coordinates with absolute or '~' relative coordinates",
        ));
    }
    Ok(coords)
}

fn parse_coordinate(cur: &mut Cursor<'_>, label: &str) -> Result<Coordinate, ParseError> {
    let (tok, span) = cur.read_word_required(label)?;
    if let Some(rest) = tok.strip_prefix('~') {
        if rest.is_empty() {
            return Ok(Coordinate::Relative(0.0));
        }
        let val = parse_finite_f64(rest, span, label)?;
        Ok(Coordinate::Relative(val))
    } else if let Some(rest) = tok.strip_prefix('^') {
        if rest.is_empty() {
            return Ok(Coordinate::Local(0.0));
        }
        let val = parse_finite_f64(rest, span, label)?;
        Ok(Coordinate::Local(val))
    } else {
        let val = parse_finite_f64(tok, span, label)?;
        Ok(Coordinate::Absolute(val))
    }
}

fn parse_rotation_coord(cur: &mut Cursor<'_>, label: &str) -> Result<Coordinate, ParseError> {
    let start_before = {
        cur.skip_ws();
        cur.pos
    };
    let coord = parse_coordinate(cur, label)?;
    let end_after = cur.pos;
    if coord.is_local() {
        return Err(ParseError::new(
            ParseErrorKind::LocalRotationUnsupported,
            Span::new(start_before, end_after),
            format!("local '^' syntax is not valid for rotation argument '{label}'"),
        ));
    }
    Ok(coord)
}

fn parse_finite_f64(raw: &str, span: Span, label: &str) -> Result<f64, ParseError> {
    let val = raw.parse::<f64>().map_err(|_| {
        ParseError::new(
            ParseErrorKind::InvalidNumber,
            span,
            format!("invalid number '{raw}' for {label}"),
        )
    })?;
    if !val.is_finite() {
        return Err(ParseError::new(
            ParseErrorKind::InvalidNumber,
            span,
            format!("non-finite number '{raw}' for {label}"),
        ));
    }
    Ok(val)
}

fn parse_target_arg(cur: &mut Cursor<'_>, label: &str) -> Result<TargetSelector, ParseError> {
    cur.skip_ws();
    if cur.is_eof() {
        return Err(ParseError::new(
            ParseErrorKind::MissingArgument,
            Span::point(cur.pos),
            format!("missing required argument <{label}>"),
        ));
    }

    if cur.peek_char() == Some('@') {
        parse_entity_selector(cur)
    } else {
        let (tok, span) = cur.read_word_required(label)?;
        if tok.len() > MAX_PLAYER_NAME_LEN {
            return Err(ParseError::new(
                ParseErrorKind::InvalidTarget,
                span,
                format!(
                    "player name '{tok}' exceeds maximum length of {MAX_PLAYER_NAME_LEN} characters"
                ),
            ));
        }
        if !tok.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(ParseError::new(
                ParseErrorKind::InvalidTarget,
                span,
                format!("invalid player name '{tok}'; expected ASCII letters, digits, or '_'"),
            ));
        }
        Ok(TargetSelector::PlayerName(tok.to_owned()))
    }
}

fn parse_entity_selector(cur: &mut Cursor<'_>) -> Result<TargetSelector, ParseError> {
    let start = cur.pos;
    cur.advance_char(); // consume '@'
    let Some(base_char) = cur.peek_char() else {
        return Err(ParseError::new(
            ParseErrorKind::InvalidTarget,
            Span::new(start, cur.pos),
            "incomplete target selector '@'; expected @p, @a, @e, @s, or @r",
        ));
    };
    let Some(base) = SelectorBase::from_char(base_char) else {
        let (_, word_span) = read_rest_of_word(cur, start);
        let bad = &cur.input[word_span.start..word_span.end];
        let sug = closest_match(bad, SelectorBase::TOKENS, 1);
        return Err(ParseError::new(
            ParseErrorKind::InvalidTarget,
            word_span,
            format!("unknown target selector '{bad}'; expected @p, @a, @e, @s, or @r"),
        )
        .with_suggestion(sug));
    };
    cur.advance_char();

    // After `@x`, next char must be EOF, whitespace, or '['.
    match cur.peek_char() {
        None => Ok(TargetSelector::Entity {
            base,
            args: Vec::new(),
        }),
        Some(c) if c.is_whitespace() => Ok(TargetSelector::Entity {
            base,
            args: Vec::new(),
        }),
        Some('[') => {
            let args = parse_selector_brackets(cur)?;
            // After ']', next char must be EOF or whitespace.
            if let Some(next_c) = cur.peek_char() {
                if !next_c.is_whitespace() {
                    let bad_start = cur.pos;
                    let (_, bad_span) = read_rest_of_word(cur, bad_start);
                    return Err(ParseError::new(
                        ParseErrorKind::MalformedSelectorSyntax,
                        bad_span,
                        format!(
                            "unexpected characters '{}' immediately after selector ']'",
                            &cur.input[bad_span.start..bad_span.end]
                        ),
                    ));
                }
            }
            Ok(TargetSelector::Entity { base, args })
        }
        Some(_) => {
            let (_, bad_span) = read_rest_of_word(cur, start);
            Err(ParseError::new(
                ParseErrorKind::InvalidTarget,
                bad_span,
                format!(
                    "invalid selector '{}'; expected whitespace or '[' after '{}'",
                    &cur.input[bad_span.start..bad_span.end],
                    base.as_str()
                ),
            ))
        }
    }
}

fn parse_selector_brackets(cur: &mut Cursor<'_>) -> Result<Vec<SelectorArg>, ParseError> {
    let open_pos = cur.pos;
    cur.advance_char(); // consume '['
    let mut args: Vec<SelectorArg> = Vec::new();
    let mut seen_keys: Vec<&'static str> = Vec::new();

    cur.skip_ws();
    if cur.peek_char() == Some(']') {
        cur.advance_char();
        return Ok(args);
    }

    loop {
        cur.skip_ws();
        if cur.is_eof() {
            return Err(ParseError::new(
                ParseErrorKind::MalformedSelectorSyntax,
                Span::new(open_pos, cur.pos),
                "unterminated '[' in target selector",
            ));
        }

        let key_start = cur.pos;
        while let Some(c) = cur.peek_char() {
            if c == '=' || c == ',' || c == ']' || c.is_whitespace() {
                break;
            }
            cur.advance_char();
        }
        let key_end = cur.pos;
        let key = &cur.input[key_start..key_end];
        let key_span = Span::new(key_start, key_end);

        if key.is_empty() {
            return Err(ParseError::new(
                ParseErrorKind::MalformedSelectorSyntax,
                Span::point(key_start),
                "expected selector argument key before '='",
            ));
        }

        cur.skip_ws();
        if cur.peek_char() != Some('=') {
            return Err(ParseError::new(
                ParseErrorKind::MalformedSelectorSyntax,
                Span::point(cur.pos),
                format!("expected '=' after selector argument key '{key}'"),
            ));
        }
        cur.advance_char(); // consume '='
        cur.skip_ws();

        // Check duplicate known keys before parsing their value so `@e[limit=1,limit=bad]`
        // reports DuplicateSelectorArg rather than masking it as InvalidSelectorValue.
        if let Some(&canonical_key) = seen_keys.iter().find(|&&k| k == key) {
            return Err(ParseError::new(
                ParseErrorKind::DuplicateSelectorArg,
                key_span,
                format!("duplicate selector argument '{canonical_key}'"),
            ));
        }

        let arg = parse_selector_arg_value(cur, key, key_span)?;
        seen_keys.push(arg.key());
        args.push(arg);

        cur.skip_ws();
        match cur.peek_char() {
            Some(',') => {
                cur.advance_char();
                cur.skip_ws();
                if cur.peek_char() == Some(']') {
                    return Err(ParseError::new(
                        ParseErrorKind::MalformedSelectorSyntax,
                        Span::point(cur.pos),
                        "trailing ',' before ']' in target selector",
                    ));
                }
            }
            Some(']') => {
                cur.advance_char();
                return Ok(args);
            }
            None => {
                return Err(ParseError::new(
                    ParseErrorKind::MalformedSelectorSyntax,
                    Span::new(open_pos, cur.pos),
                    "unterminated '[' in target selector",
                ));
            }
            Some(c) => {
                return Err(ParseError::new(
                    ParseErrorKind::MalformedSelectorSyntax,
                    Span::point(cur.pos),
                    format!("expected ',' or ']' in target selector, found '{c}'"),
                ));
            }
        }
    }
}

fn parse_selector_arg_value(
    cur: &mut Cursor<'_>,
    key: &str,
    key_span: Span,
) -> Result<SelectorArg, ParseError> {
    match key {
        "type" => {
            let (raw, span) = read_selector_raw_value(cur, "type")?;
            let (negated, body) = match raw.strip_prefix('!') {
                Some(rest) => (true, rest),
                None => (false, raw),
            };
            let id = NamespacedId::parse(body).map_err(|reason| {
                ParseError::new(
                    ParseErrorKind::InvalidSelectorValue,
                    span,
                    format!("invalid selector type '{raw}': {reason}"),
                )
            })?;
            Ok(SelectorArg::Type { id, negated })
        }
        "distance" => {
            let (raw, span) = read_selector_raw_value(cur, "distance")?;
            let range = parse_distance_range(raw, span)?;
            Ok(SelectorArg::Distance(range))
        }
        "limit" => {
            let (raw, span) = read_selector_raw_value(cur, "limit")?;
            let limit = raw.parse::<u32>().map_err(|_| {
                ParseError::new(
                    ParseErrorKind::InvalidSelectorValue,
                    span,
                    format!("invalid selector limit '{raw}'; expected a positive integer"),
                )
            })?;
            if limit == 0 {
                return Err(ParseError::new(
                    ParseErrorKind::InvalidSelectorValue,
                    span,
                    "selector limit must be at least 1",
                ));
            }
            Ok(SelectorArg::Limit(limit))
        }
        "sort" => {
            let (raw, span) = read_selector_raw_value(cur, "sort")?;
            let sort = SortOrder::from_name(raw).ok_or_else(|| {
                let sug = closest_match(raw, SortOrder::NAMES, 2);
                ParseError::new(
                    ParseErrorKind::InvalidSelectorValue,
                    span,
                    format!(
                        "unknown selector sort '{raw}'; expected nearest, furthest, random, or arbitrary"
                    ),
                )
                .with_suggestion(sug)
            })?;
            Ok(SelectorArg::Sort(sort))
        }
        "name" => {
            let (value, negated) = read_selector_name_value(cur)?;
            Ok(SelectorArg::Name { value, negated })
        }
        other => {
            let sug = closest_match(other, SELECTOR_ARG_KEYS, 2);
            Err(ParseError::new(
                ParseErrorKind::UnknownSelectorArg,
                key_span,
                format!("unknown selector argument '{other}'"),
            )
            .with_suggestion(sug))
        }
    }
}

fn read_selector_raw_value<'a>(
    cur: &mut Cursor<'a>,
    key: &str,
) -> Result<(&'a str, Span), ParseError> {
    let start = cur.pos;
    while let Some(c) = cur.peek_char() {
        if c == ',' || c == ']' || c.is_whitespace() {
            break;
        }
        cur.advance_char();
    }
    let end = cur.pos;
    if start == end {
        return Err(ParseError::new(
            ParseErrorKind::InvalidSelectorValue,
            Span::point(start),
            format!("missing value for selector argument '{key}'"),
        ));
    }
    Ok((&cur.input[start..end], Span::new(start, end)))
}

fn read_selector_name_value(cur: &mut Cursor<'_>) -> Result<(String, bool), ParseError> {
    let negated = if cur.peek_char() == Some('!') {
        cur.advance_char();
        true
    } else {
        false
    };

    if cur.peek_char() == Some('"') {
        let open_pos = cur.pos;
        cur.advance_char(); // consume opening '"'
        let mut out = String::new();
        let mut escape_start: Option<usize> = None;
        while let Some(c) = cur.peek_char() {
            let char_pos = cur.pos;
            cur.advance_char();
            if let Some(esc_pos) = escape_start.take() {
                match c {
                    '"' | '\\' => out.push(c),
                    other => {
                        return Err(ParseError::new(
                            ParseErrorKind::MalformedSelectorSyntax,
                            Span::new(esc_pos, cur.pos),
                            format!("unsupported escape sequence '\\{other}' in selector name"),
                        ));
                    }
                }
            } else if c == '\\' {
                escape_start = Some(char_pos);
            } else if c == '"' {
                if out.is_empty() {
                    return Err(ParseError::new(
                        ParseErrorKind::InvalidSelectorValue,
                        Span::new(open_pos, cur.pos),
                        "selector name cannot be empty",
                    ));
                }
                return Ok((out, negated));
            } else {
                out.push(c);
            }
        }
        Err(ParseError::new(
            ParseErrorKind::MalformedSelectorSyntax,
            Span::new(open_pos, cur.pos),
            "unterminated quoted string in selector 'name='",
        ))
    } else {
        let (raw, span) = read_selector_raw_value(cur, "name")?;
        if raw.is_empty() {
            return Err(ParseError::new(
                ParseErrorKind::InvalidSelectorValue,
                span,
                "selector name cannot be empty",
            ));
        }
        if raw.chars().any(|c| matches!(c, '!' | '"' | '[' | '=')) {
            return Err(ParseError::new(
                ParseErrorKind::InvalidSelectorValue,
                span,
                format!(
                    "unquoted selector name '{raw}' contains reserved character; quote it with \"...\""
                ),
            ));
        }
        Ok((raw.to_owned(), negated))
    }
}

fn parse_distance_range(raw: &str, span: Span) -> Result<DistanceRange, ParseError> {
    if let Some(idx) = raw.find("..") {
        let lo_str = &raw[..idx];
        let hi_str = &raw[idx + 2..];
        if hi_str.contains("..") || hi_str.starts_with('.') {
            return Err(ParseError::new(
                ParseErrorKind::InvalidSelectorValue,
                span,
                format!("invalid distance range '{raw}': malformed '..' separator"),
            ));
        }
        if lo_str.is_empty() && hi_str.is_empty() {
            return Err(ParseError::new(
                ParseErrorKind::InvalidSelectorValue,
                span,
                "distance range '..' must specify at least one bound",
            ));
        }
        let min = if lo_str.is_empty() {
            None
        } else {
            Some(parse_non_negative_distance(lo_str, span)?)
        };
        let max = if hi_str.is_empty() {
            None
        } else {
            Some(parse_non_negative_distance(hi_str, span)?)
        };
        if let (Some(lo), Some(hi)) = (min, max) {
            if lo > hi {
                return Err(ParseError::new(
                    ParseErrorKind::InvalidSelectorValue,
                    span,
                    format!("distance range minimum ({lo}) cannot exceed maximum ({hi})"),
                ));
            }
        }
        Ok(DistanceRange { min, max })
    } else {
        let exact = parse_non_negative_distance(raw, span)?;
        Ok(DistanceRange {
            min: Some(exact),
            max: Some(exact),
        })
    }
}

fn parse_non_negative_distance(raw: &str, span: Span) -> Result<f64, ParseError> {
    if raw.starts_with('-') {
        return Err(ParseError::new(
            ParseErrorKind::InvalidSelectorValue,
            span,
            format!("distance '{raw}' must be a finite non-negative number"),
        ));
    }
    let val = raw.parse::<f64>().map_err(|_| {
        ParseError::new(
            ParseErrorKind::InvalidSelectorValue,
            span,
            format!("invalid distance value '{raw}'"),
        )
    })?;
    if !val.is_finite() || val < 0.0 {
        return Err(ParseError::new(
            ParseErrorKind::InvalidSelectorValue,
            span,
            format!("distance '{raw}' must be a finite non-negative number"),
        ));
    }
    Ok(val)
}

fn read_rest_of_word<'a>(cur: &mut Cursor<'a>, start: usize) -> (&'a str, Span) {
    while let Some(c) = cur.peek_char() {
        if c.is_whitespace() {
            break;
        }
        cur.advance_char();
    }
    let end = cur.pos;
    (&cur.input[start..end], Span::new(start, end))
}

struct Cursor<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Cursor<'a> {
    const fn new(input: &'a str) -> Self {
        Self { input, pos: 0 }
    }

    const fn is_eof(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn rest(&self) -> &'a str {
        &self.input[self.pos..]
    }

    fn peek_char(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn advance_char(&mut self) -> Option<char> {
        let c = self.peek_char()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn skip_ws(&mut self) {
        while let Some(c) = self.peek_char() {
            if c.is_whitespace() {
                self.pos += c.len_utf8();
            } else {
                break;
            }
        }
    }

    fn read_word(&mut self) -> Option<(&'a str, Span)> {
        self.skip_ws();
        if self.is_eof() {
            return None;
        }
        let start = self.pos;
        while let Some(c) = self.peek_char() {
            if c.is_whitespace() {
                break;
            }
            self.pos += c.len_utf8();
        }
        let end = self.pos;
        Some((&self.input[start..end], Span::new(start, end)))
    }

    fn read_word_required(&mut self, expected: &str) -> Result<(&'a str, Span), ParseError> {
        self.skip_ws();
        let err_pos = self.pos;
        self.read_word().ok_or_else(|| {
            ParseError::new(
                ParseErrorKind::MissingArgument,
                Span::point(err_pos),
                format!("missing required argument <{expected}>"),
            )
        })
    }
}
