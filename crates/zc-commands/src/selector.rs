use std::fmt;

use crate::types::NamespacedId;

/// Valid selector argument keys in canonical declaration order.
pub const SELECTOR_ARG_KEYS: &[&str] = &["type", "distance", "limit", "sort", "name"];

/// Base variable of a `@` entity selector.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SelectorBase {
    /// `@p` — nearest player.
    NearestPlayer,
    /// `@a` — all players.
    AllPlayers,
    /// `@e` — all entities.
    AllEntities,
    /// `@s` — executing caller.
    SelfEntity,
    /// `@r` — random player.
    RandomPlayer,
}

impl SelectorBase {
    /// All canonical selector base tokens in declaration order.
    pub const TOKENS: &'static [&'static str] = &["@p", "@a", "@e", "@s", "@r"];

    /// Parses a single selector variable character following `@`.
    #[must_use]
    pub const fn from_char(c: char) -> Option<Self> {
        match c {
            'p' => Some(Self::NearestPlayer),
            'a' => Some(Self::AllPlayers),
            'e' => Some(Self::AllEntities),
            's' => Some(Self::SelfEntity),
            'r' => Some(Self::RandomPlayer),
            _ => None,
        }
    }

    /// Returns the canonical `@x` token string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NearestPlayer => "@p",
            Self::AllPlayers => "@a",
            Self::AllEntities => "@e",
            Self::SelfEntity => "@s",
            Self::RandomPlayer => "@r",
        }
    }
}

impl fmt::Display for SelectorBase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Sort order for target selector `sort=` argument.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SortOrder {
    /// Closest to execution origin first.
    Nearest,
    /// Furthest from execution origin first.
    Furthest,
    /// Deterministic pseudo-random order.
    Random,
    /// Unsorted / engine-native order.
    Arbitrary,
}

impl SortOrder {
    /// All canonical sort names in declaration order.
    pub const NAMES: &'static [&'static str] = &["nearest", "furthest", "random", "arbitrary"];

    /// Parses a canonical sort order string.
    #[must_use]
    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "nearest" => Some(Self::Nearest),
            "furthest" => Some(Self::Furthest),
            "random" => Some(Self::Random),
            "arbitrary" => Some(Self::Arbitrary),
            _ => None,
        }
    }

    /// Returns the canonical lowercase name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Nearest => "nearest",
            Self::Furthest => "furthest",
            Self::Random => "random",
            Self::Arbitrary => "arbitrary",
        }
    }
}

impl fmt::Display for SortOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Inclusive distance range parsed from `distance=<value|..max|min..|min..max>`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct DistanceRange {
    /// Inclusive lower bound (if present).
    pub min: Option<f64>,
    /// Inclusive upper bound (if present).
    pub max: Option<f64>,
}

impl DistanceRange {
    /// Returns `true` if `distance` is finite, non-negative, and satisfies all finite bounds.
    ///
    /// Non-finite (`NaN` / `±inf`) bounds never match.
    #[must_use]
    pub fn contains(self, distance: f64) -> bool {
        if !distance.is_finite() || distance < 0.0 {
            return false;
        }
        if let Some(lo) = self.min {
            if !lo.is_finite() || distance < lo {
                return false;
            }
        }
        if let Some(hi) = self.max {
            if !hi.is_finite() || distance > hi {
                return false;
            }
        }
        true
    }
}

/// Single parsed bracket argument inside `@x[...]`.
#[derive(Clone, Debug, PartialEq)]
pub enum SelectorArg {
    /// `type=[!]<namespaced_id>` entity type filter.
    Type {
        /// Canonical namespaced entity type identifier.
        id: NamespacedId,
        /// `true` if prefixed with `!` (exclude matching type).
        negated: bool,
    },
    /// `distance=<range>` inclusive distance filter.
    Distance(DistanceRange),
    /// `limit=<positive u32>` maximum target count.
    Limit(u32),
    /// `sort=<nearest|furthest|random|arbitrary>` target ordering.
    Sort(SortOrder),
    /// `name=[!]<plain_or_quoted_string>` entity/player name filter.
    Name {
        /// Target name string (unescaped if quoted).
        value: String,
        /// `true` if prefixed with `!` (exclude matching name).
        negated: bool,
    },
}

impl SelectorArg {
    /// Returns the argument key name.
    #[must_use]
    pub const fn key(&self) -> &'static str {
        match self {
            Self::Type { .. } => "type",
            Self::Distance(_) => "distance",
            Self::Limit(_) => "limit",
            Self::Sort(_) => "sort",
            Self::Name { .. } => "name",
        }
    }
}

/// Target selector AST: either a plain player name or a `@` entity selector.
#[derive(Clone, Debug, PartialEq)]
pub enum TargetSelector {
    /// Plain player name (ASCII `[A-Za-z0-9_]{1..=32}`).
    PlayerName(String),
    /// `@p`, `@a`, `@e`, `@s`, or `@r` with optional bracket filter arguments.
    Entity {
        /// Selector base variable (`@p`, `@a`, `@e`, `@s`, or `@r`).
        base: SelectorBase,
        /// Parsed bracket filter arguments in source order.
        args: Vec<SelectorArg>,
    },
}

impl TargetSelector {
    /// Convenience constructor for `@s` with no bracket arguments.
    #[must_use]
    pub const fn self_entity() -> Self {
        Self::Entity {
            base: SelectorBase::SelfEntity,
            args: Vec::new(),
        }
    }
}
