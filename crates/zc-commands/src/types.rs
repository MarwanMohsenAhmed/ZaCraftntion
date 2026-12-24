use std::fmt;

use crate::coord::{Coords3, Rotation};
use crate::selector::TargetSelector;

/// Maximum accepted command input length in UTF-8 bytes.
pub const MAX_INPUT_LEN: usize = 4096;

/// Maximum cell volume permitted in a single `fill` command (`32 * 32 * 32`).
pub const MAX_FILL_VOLUME: usize = 32_768;

/// Minimum item count accepted by `give`.
pub const MIN_GIVE_COUNT: u32 = 1;

/// Maximum item count accepted by `give` (100 stacks of 64).
pub const MAX_GIVE_COUNT: u32 = 6_400;

/// Maximum length in ASCII bytes for a plain player name target.
pub const MAX_PLAYER_NAME_LEN: usize = 32;

/// Default namespace prepended to bare block/item/entity identifiers.
pub const DEFAULT_NAMESPACE: &str = "zc";

/// Ticks per in-game day cycle.
pub const TICKS_PER_DAY: u64 = 24_000;

/// Tick value for the `day` time preset (`1,000`).
pub const TIME_DAY: u64 = 1_000;
/// Tick value for the `noon` time preset (`6,000`).
pub const TIME_NOON: u64 = 6_000;
/// Tick value for the `night` time preset (`13,000`).
pub const TIME_NIGHT: u64 = 13_000;
/// Tick value for the `midnight` time preset (`18,000`).
pub const TIME_MIDNIGHT: u64 = 18_000;

/// Half-open UTF-8 byte span `[start, end)` into the original command input string.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Span {
    /// Inclusive start byte offset (always a valid UTF-8 char boundary).
    pub start: usize,
    /// Exclusive end byte offset (always a valid UTF-8 char boundary).
    pub end: usize,
}

impl Span {
    /// Constructs a new byte span.
    #[must_use]
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Constructs a zero-width byte span at `offset`.
    #[must_use]
    pub const fn point(offset: usize) -> Self {
        Self {
            start: offset,
            end: offset,
        }
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.start == self.end {
            write!(f, "byte {}", self.start)
        } else {
            write!(f, "bytes {}..{}", self.start, self.end)
        }
    }
}

/// Caller permission level in `0..=4`.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PermissionLevel(u8);

impl PermissionLevel {
    /// Level 0: all players (read-only help).
    pub const ALL: Self = Self(0);
    /// Level 1: moderator (broadcasts).
    pub const MODERATOR: Self = Self(1);
    /// Level 2: gamemaster / command blocks (world & player commands).
    pub const GAMEMASTER: Self = Self(2);
    /// Level 3: server admin (reserved for future administration commands).
    pub const ADMIN: Self = Self(3);
    /// Level 4: server owner / operator (reserved for future operator commands).
    pub const OWNER: Self = Self(4);

    /// Maximum valid permission level.
    pub const MAX: u8 = 4;

    /// Constructs a validated permission level in `0..=4`.
    #[must_use]
    pub const fn new(level: u8) -> Option<Self> {
        if level <= Self::MAX {
            Some(Self(level))
        } else {
            None
        }
    }

    /// Returns the raw numeric level (`0..=4`).
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }

    /// Returns `true` if `self` satisfies `required` (`self >= required`).
    #[must_use]
    pub const fn satisfies(self, required: Self) -> bool {
        self.0 >= required.0
    }
}

impl fmt::Display for PermissionLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Validated namespaced identifier (`<namespace>:<name>`), defaulting bare names to `zc:<name>`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NamespacedId {
    canonical: String,
    colon_index: usize,
}

impl NamespacedId {
    /// Parses and validates a namespaced or bare identifier.
    ///
    /// - Bare names (no `:`) are prefixed with `"zc:"`.
    /// - Namespace characters must be lowercase ASCII `[a-z0-9_.-]`.
    /// - Name characters must be lowercase ASCII `[a-z0-9_./-]`.
    ///
    /// # Errors
    /// Returns a human-readable reason string if the identifier is empty, contains
    /// more than one `:`, has an empty namespace/name part, or uses disallowed characters.
    pub fn parse(raw: &str) -> Result<Self, &'static str> {
        if raw.is_empty() {
            return Err("identifier cannot be empty");
        }
        let (ns, name) = match raw.find(':') {
            Some(idx) => {
                let ns = &raw[..idx];
                let rest = &raw[idx + 1..];
                if rest.contains(':') {
                    return Err("identifier cannot contain more than one ':'");
                }
                if ns.is_empty() {
                    return Err("namespace before ':' cannot be empty");
                }
                if rest.is_empty() {
                    return Err("name after ':' cannot be empty");
                }
                (ns, rest)
            }
            None => (DEFAULT_NAMESPACE, raw),
        };

        if !ns.bytes().all(is_valid_namespace_byte) {
            return Err("namespace may only contain lowercase ASCII [a-z0-9_.-]");
        }
        if !name.bytes().all(is_valid_name_byte) {
            return Err("identifier name may only contain lowercase ASCII [a-z0-9_./-]");
        }

        let mut canonical = String::with_capacity(ns.len() + 1 + name.len());
        canonical.push_str(ns);
        canonical.push(':');
        canonical.push_str(name);
        Ok(Self {
            colon_index: ns.len(),
            canonical,
        })
    }

    /// Returns the canonical `"<namespace>:<name>"` string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.canonical
    }

    /// Returns the namespace portion before `:`.
    #[must_use]
    pub fn namespace(&self) -> &str {
        &self.canonical[..self.colon_index]
    }

    /// Returns the name portion after `:`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.canonical[self.colon_index + 1..]
    }
}

impl fmt::Display for NamespacedId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.canonical)
    }
}

#[must_use]
const fn is_valid_namespace_byte(b: u8) -> bool {
    matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-')
}

#[must_use]
const fn is_valid_name_byte(b: u8) -> bool {
    matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'/' | b'-')
}

/// Player gamemode values supported by `gamemode`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Gamemode {
    /// Standard survival play.
    Survival,
    /// Creative flight and instant building.
    Creative,
    /// Adventure mode with restricted block interaction.
    Adventure,
    /// Free-flying spectator mode.
    Spectator,
}

impl Gamemode {
    /// All canonical gamemode names in declaration order.
    pub const NAMES: &'static [&'static str] = &["survival", "creative", "adventure", "spectator"];

    /// Parses a canonical gamemode string.
    #[must_use]
    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "survival" => Some(Self::Survival),
            "creative" => Some(Self::Creative),
            "adventure" => Some(Self::Adventure),
            "spectator" => Some(Self::Spectator),
            _ => None,
        }
    }

    /// Returns the canonical lowercase name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Survival => "survival",
            Self::Creative => "creative",
            Self::Adventure => "adventure",
            Self::Spectator => "spectator",
        }
    }
}

impl fmt::Display for Gamemode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Placement mode for `setblock`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum SetBlockMode {
    /// Overwrite the target cell unconditionally (default).
    #[default]
    Replace,
    /// Place only if the target cell is currently `zc:air`.
    Keep,
    /// Replace the target cell and emit a `BlockDestroyed` effect if it was non-air and changed.
    Destroy,
}

impl SetBlockMode {
    /// All canonical mode names in declaration order.
    pub const NAMES: &'static [&'static str] = &["replace", "keep", "destroy"];

    /// Parses a canonical `setblock` mode string.
    #[must_use]
    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "replace" => Some(Self::Replace),
            "keep" => Some(Self::Keep),
            "destroy" => Some(Self::Destroy),
            _ => None,
        }
    }

    /// Returns the canonical lowercase name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Replace => "replace",
            Self::Keep => "keep",
            Self::Destroy => "destroy",
        }
    }
}

impl fmt::Display for SetBlockMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Fill behavior mode for `fill`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum FillMode {
    /// Set every cell in the bounding box to the target block (default).
    #[default]
    Replace,
    /// Set only cells currently holding `zc:air`.
    Keep,
    /// Set the 6-face outer shell to the target block and clear interior cells to `zc:air`.
    Hollow,
    /// Set only the 6-face outer shell to the target block, leaving interior cells untouched.
    Outline,
}

impl FillMode {
    /// All canonical mode names in declaration order.
    pub const NAMES: &'static [&'static str] = &["replace", "keep", "hollow", "outline"];

    /// Parses a canonical `fill` mode string.
    #[must_use]
    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "replace" => Some(Self::Replace),
            "keep" => Some(Self::Keep),
            "hollow" => Some(Self::Hollow),
            "outline" => Some(Self::Outline),
            _ => None,
        }
    }

    /// Returns the canonical lowercase name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Replace => "replace",
            Self::Keep => "keep",
            Self::Hollow => "hollow",
            Self::Outline => "outline",
        }
    }
}

impl fmt::Display for FillMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Named presets accepted by `time set`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum TimePreset {
    /// Morning (`1,000` ticks).
    Day,
    /// Midday (`6,000` ticks).
    Noon,
    /// Nightfall (`13,000` ticks).
    Night,
    /// Midnight (`18,000` ticks).
    Midnight,
}

impl TimePreset {
    /// All canonical preset names in declaration order.
    pub const NAMES: &'static [&'static str] = &["day", "noon", "night", "midnight"];

    /// Parses a canonical time preset name.
    #[must_use]
    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "day" => Some(Self::Day),
            "noon" => Some(Self::Noon),
            "night" => Some(Self::Night),
            "midnight" => Some(Self::Midnight),
            _ => None,
        }
    }

    /// Returns the tick value represented by this preset.
    #[must_use]
    pub const fn ticks(self) -> u64 {
        match self {
            Self::Day => TIME_DAY,
            Self::Noon => TIME_NOON,
            Self::Night => TIME_NIGHT,
            Self::Midnight => TIME_MIDNIGHT,
        }
    }

    /// Returns the canonical lowercase name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Noon => "noon",
            Self::Night => "night",
            Self::Midnight => "midnight",
        }
    }
}

/// Query targets accepted by `time query`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimeQuery {
    /// Time of day modulo `TICKS_PER_DAY` (default if omitted).
    #[default]
    Daytime,
    /// Total elapsed game ticks.
    Gametime,
    /// Elapsed in-game days (`day_time / TICKS_PER_DAY`).
    Day,
}

impl TimeQuery {
    /// All canonical query names in declaration order.
    pub const NAMES: &'static [&'static str] = &["daytime", "gametime", "day"];

    /// Parses a canonical time query target.
    #[must_use]
    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "daytime" => Some(Self::Daytime),
            "gametime" => Some(Self::Gametime),
            "day" => Some(Self::Day),
            _ => None,
        }
    }

    /// Returns the canonical lowercase name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Daytime => "daytime",
            Self::Gametime => "gametime",
            Self::Day => "day",
        }
    }
}

/// Sub-action for the `time` command.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum TimeAction {
    /// Set the world day-time clock to exact `ticks`.
    Set(u64),
    /// Advance the world day-time clock by `ticks`.
    Add(u64),
    /// Query the world clock.
    Query(TimeQuery),
}

/// Parsed v1 command AST.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// `help [command]`
    Help {
        /// Optional specific command name to describe.
        command: Option<String>,
    },
    /// `tp <target> <x> <y> <z> [yaw pitch]`
    Tp {
        /// Target selector to teleport.
        target: TargetSelector,
        /// Destination coordinates.
        destination: Coords3,
        /// Optional destination yaw and pitch angles (in degrees).
        rotation: Option<Rotation>,
    },
    /// `time set|add|query ...`
    Time {
        /// Requested clock mutation or query.
        action: TimeAction,
    },
    /// `seed`
    Seed,
    /// `gamemode <survival|creative|adventure|spectator> [target]`
    Gamemode {
        /// Target gamemode to apply.
        mode: Gamemode,
        /// Optional target selector (defaults to caller if omitted).
        target: Option<TargetSelector>,
    },
    /// `give <target> <item> [count]`
    Give {
        /// Target selector receiving the items.
        target: TargetSelector,
        /// Registered item/block identifier.
        item: NamespacedId,
        /// Item count (validated at execution time against `MIN_GIVE_COUNT..=MAX_GIVE_COUNT`).
        count: u32,
    },
    /// `setblock <x> <y> <z> <block> [replace|keep|destroy]`
    SetBlock {
        /// Target block coordinates.
        pos: Coords3,
        /// Block state identifier to place.
        block: NamespacedId,
        /// Placement mode (`replace`, `keep`, or `destroy`).
        mode: SetBlockMode,
    },
    /// `fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [replace|keep|hollow|outline]`
    Fill {
        /// First bounding-box corner.
        from: Coords3,
        /// Opposite bounding-box corner.
        to: Coords3,
        /// Block state identifier to place.
        block: NamespacedId,
        /// Fill mode (`replace`, `keep`, `hollow`, or `outline`).
        mode: FillMode,
    },
    /// `say <message...>`
    Say {
        /// Non-empty message text (trailing whitespace trimmed).
        message: String,
    },
}

impl Command {
    /// Returns the canonical command name as listed in `COMMAND_SPECS`.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Help { .. } => "help",
            Self::Tp { .. } => "tp",
            Self::Time { .. } => "time",
            Self::Seed => "seed",
            Self::Gamemode { .. } => "gamemode",
            Self::Give { .. } => "give",
            Self::SetBlock { .. } => "setblock",
            Self::Fill { .. } => "fill",
            Self::Say { .. } => "say",
        }
    }

    /// Returns the required permission level for this command from the single spec table.
    #[must_use]
    pub fn required_permission(&self) -> PermissionLevel {
        crate::spec::find_command_spec(self.name())
            .map_or(PermissionLevel::OWNER, |spec| spec.permission)
    }
}
