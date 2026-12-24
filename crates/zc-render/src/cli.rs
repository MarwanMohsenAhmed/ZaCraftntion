//! Hand-parsed CLI options and seed-control state machine for `examples/viewer.rs`
//! (zero external CLI crates).
//!
//! Seeds may be supplied as:
//! - Decimal `u64` (e.g. `--seed 42`) — exact numeric value.
//! - Hexadecimal `u64` with `0x` / `0X` prefix (e.g. `--seed 0x1234`) — exact numeric value.
//! - Arbitrary non-empty UTF-8 text (e.g. `--seed forest-valley`) — deterministically
//!   hashed with 64-bit FNV-1a (`offset = 0xcbf29ce484222325`, `prime = 0x0100000001b3`).

use std::fmt;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Default world seed matching the terrain/meshing benchmark seed.
pub const DEFAULT_SEED: u64 = 0x5A43_5232_2026_0001;

/// Default chunk radius (`3` -> `7×7 = 49` chunks).
pub const DEFAULT_RADIUS: u32 = 3;

/// Minimum allowed chunk radius (`1` -> `3×3 = 9` chunks).
pub const MIN_RADIUS: u32 = 1;

/// Maximum allowed chunk radius (`6` -> `13×13 = 169` chunks).
pub const MAX_RADIUS: u32 = 6;

/// Default initial window width in physical/logical pixels.
pub const DEFAULT_WIDTH: u32 = 1280;

/// Default initial window height in physical/logical pixels.
pub const DEFAULT_HEIGHT: u32 = 720;

/// Maximum character length accepted in interactive seed entry mode.
pub const MAX_SEED_INPUT_CHARS: usize = 64;

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0100_0000_01b3;

/// Deterministically hashes a UTF-8 text seed into a `u64` using 64-bit FNV-1a.
///
/// Cross-platform and allocation-free: identical input bytes always yield the
/// identical `u64` on every OS and architecture.
#[must_use]
pub fn hash_seed_text(text: &str) -> u64 {
    let mut hash = FNV1A_OFFSET_BASIS;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV1A_PRIME);
    }
    hash
}

/// Parses a CLI or interactive seed string into a `u64`.
///
/// Precedence:
/// 1. Empty string -> `Err(CliError)`
/// 2. `0x...` or `0X...` valid hexadecimal `u64` -> exact value
/// 3. Valid unsigned decimal `u64` -> exact value
/// 4. Any other non-empty text -> deterministic [`hash_seed_text`] (FNV-1a 64-bit)
pub fn parse_seed(input: &str) -> Result<u64, CliError> {
    if input.is_empty() {
        return Err(CliError {
            message: "seed value cannot be empty".to_owned(),
        });
    }
    if let Some(hex) = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
    {
        if let Ok(v) = u64::from_str_radix(hex, 16) {
            return Ok(v);
        }
    }
    if let Ok(v) = input.parse::<u64>() {
        return Ok(v);
    }
    Ok(hash_seed_text(input))
}

/// Parsed CLI configuration for `examples/viewer.rs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewerArgs {
    /// World generation seed.
    pub seed: u64,
    /// Chunk radius around spawn, clamped to `1..=6`.
    pub radius: u32,
    /// Initial window width in pixels.
    pub width: u32,
    /// Initial window height in pixels.
    pub height: u32,
    /// Optional folder resource-pack directory (`--resource-pack <dir>`).
    pub resource_pack: Option<PathBuf>,
    /// If true, `--help` / `-h` was requested.
    pub show_help: bool,
}

impl Default for ViewerArgs {
    fn default() -> Self {
        Self {
            seed: DEFAULT_SEED,
            radius: DEFAULT_RADIUS,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            resource_pack: None,
            show_help: false,
        }
    }
}

/// CLI argument parsing error with human-readable usage guidance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CliError {
    /// Error reason.
    pub message: String,
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}\n\n{}", self.message, ViewerArgs::USAGE)
    }
}

impl std::error::Error for CliError {}

impl ViewerArgs {
    /// Usage text printed on `--help` or invalid arguments, including seed
    /// formats, examples, and in-window seed controls.
    pub const USAGE: &'static str = "\
Usage: viewer [OPTIONS]

Options:
  --seed <value>     World seed: decimal u64 (42), hex (0x1234), or text
                     (\"forest-valley\", hashed deterministically via FNV-1a 64).
                     Default: 0x5A43523220260001
  --radius <u32>     Chunk radius around spawn, clamped to 1..=6 (default 3 = 7x7)
  --width <u32>      Window width in pixels (default 1280, range 320..=7680)
  --height <u32>     Window height in pixels (default 720, range 240..=4320)
  --resource-pack <dir>
                     Folder resource pack with pack.toml (default: procedural)
  -h, --help         Show this help message

Seed examples:
  viewer --seed 42
  viewer --seed 0xDEADBEEF --radius 3
  viewer --seed \"alpine-lake\"

In-window seed controls:
  R                  Next seed (seed + 1)
  Shift+R            Random seed (system-time derived, printed to console)
  Backspace / B      Previous seed (seed history)
  G                  Type a custom seed (decimal, 0x hex, or text; Enter=apply, Esc=cancel)";

    /// Parses CLI arguments (excluding `argv[0]`).
    ///
    /// Supports both `--flag value` and `--flag=value` forms.
    #[allow(clippy::too_many_lines)] // single flat CLI flag dispatch match
    pub fn parse<I, S>(args: I) -> Result<Self, CliError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut out = Self::default();
        let mut iter = args.into_iter();
        while let Some(arg) = iter.next() {
            let s = arg.as_ref();
            let (flag, inline_val) = match s.split_once('=') {
                Some((k, v)) if k.starts_with("--") => (k, Some(v)),
                _ => (s, None),
            };
            match flag {
                "-h" | "--help" => {
                    out.show_help = true;
                    return Ok(out);
                }
                "--seed" => {
                    let owned_val;
                    let val = if let Some(v) = inline_val {
                        v
                    } else {
                        owned_val = iter.next().ok_or_else(|| CliError {
                            message: "missing value for --seed".to_owned(),
                        })?;
                        owned_val.as_ref()
                    };
                    out.seed = parse_seed(val)?;
                }
                "--radius" => {
                    let owned_val;
                    let val = if let Some(v) = inline_val {
                        v
                    } else {
                        owned_val = iter.next().ok_or_else(|| CliError {
                            message: "missing value for --radius".to_owned(),
                        })?;
                        owned_val.as_ref()
                    };
                    let parsed: u32 = val.parse().map_err(|_| CliError {
                        message: format!("invalid --radius value '{val}': expected integer 1..=6"),
                    })?;
                    out.radius = parsed.clamp(MIN_RADIUS, MAX_RADIUS);
                }
                "--width" => {
                    let owned_val;
                    let val = if let Some(v) = inline_val {
                        v
                    } else {
                        owned_val = iter.next().ok_or_else(|| CliError {
                            message: "missing value for --width".to_owned(),
                        })?;
                        owned_val.as_ref()
                    };
                    let parsed: u32 = val.parse().map_err(|_| CliError {
                        message: format!("invalid --width value '{val}': expected u32"),
                    })?;
                    if !(320..=7680).contains(&parsed) {
                        return Err(CliError {
                            message: format!("--width {parsed} out of supported range 320..=7680"),
                        });
                    }
                    out.width = parsed;
                }
                "--height" => {
                    let owned_val;
                    let val = if let Some(v) = inline_val {
                        v
                    } else {
                        owned_val = iter.next().ok_or_else(|| CliError {
                            message: "missing value for --height".to_owned(),
                        })?;
                        owned_val.as_ref()
                    };
                    let parsed: u32 = val.parse().map_err(|_| CliError {
                        message: format!("invalid --height value '{val}': expected u32"),
                    })?;
                    if !(240..=4320).contains(&parsed) {
                        return Err(CliError {
                            message: format!("--height {parsed} out of supported range 240..=4320"),
                        });
                    }
                    out.height = parsed;
                }
                "--resource-pack" => {
                    let owned_val;
                    let val = if let Some(v) = inline_val {
                        v
                    } else {
                        owned_val = iter.next().ok_or_else(|| CliError {
                            message: "missing value for --resource-pack".to_owned(),
                        })?;
                        owned_val.as_ref()
                    };
                    if val.trim().is_empty() {
                        return Err(CliError {
                            message: "--resource-pack directory path cannot be empty".to_owned(),
                        });
                    }
                    out.resource_pack = Some(PathBuf::from(val));
                }
                other => {
                    return Err(CliError {
                        message: format!("unknown argument '{other}'"),
                    });
                }
            }
        }
        Ok(out)
    }
}

/// Pure, GPU-free seed history and interactive typed-seed entry state machine.
///
/// Used by `examples/viewer.rs` (and reusable by `zc-game`) to manage `R`
/// (next seed), `Shift+R` (random seed), `Backspace`/`B` (previous seed),
/// and `G` (typed seed entry).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeedController {
    current: u64,
    history: Vec<u64>,
    editing: bool,
    edit_buffer: String,
    rng_counter: u64,
}

impl SeedController {
    /// Creates a new seed controller starting at `initial_seed`.
    #[must_use]
    pub fn new(initial_seed: u64) -> Self {
        Self {
            current: initial_seed,
            history: Vec::new(),
            editing: false,
            edit_buffer: String::new(),
            rng_counter: 0,
        }
    }

    /// Currently active world seed.
    #[must_use]
    pub const fn current(&self) -> u64 {
        self.current
    }

    /// Number of prior seeds stored in the history stack.
    #[must_use]
    pub fn history_len(&self) -> usize {
        self.history.len()
    }

    /// Returns `true` while interactive typed seed entry mode is active.
    #[must_use]
    pub const fn is_editing(&self) -> bool {
        self.editing
    }

    /// Current text typed in interactive seed entry mode.
    #[must_use]
    pub fn edit_buffer(&self) -> &str {
        &self.edit_buffer
    }

    /// Advances to `current.wrapping_add(1)` (`R`), pushing the previous seed to history.
    pub fn next_seed(&mut self) -> u64 {
        self.history.push(self.current);
        self.current = self.current.wrapping_add(1);
        self.current
    }

    /// Switches to a system-time-derived random seed (`Shift+R`), guaranteed
    /// distinct from the current seed, pushing the previous seed to history.
    pub fn random_seed(&mut self) -> u64 {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| {
            u64::try_from(d.as_nanos() & u128::from(u64::MAX)).unwrap_or(0)
        });
        self.random_seed_from_entropy(nanos)
    }

    /// Deterministic testable core for [`Self::random_seed`]: mixes `entropy`,
    /// `self.current`, and an internal counter through `SplitMix64`.
    pub fn random_seed_from_entropy(&mut self, entropy: u64) -> u64 {
        self.rng_counter = self.rng_counter.wrapping_add(1);
        let mut mixed = splitmix64(
            entropy
                ^ self.current.rotate_left(17)
                ^ self.rng_counter.wrapping_mul(0x9E37_79B9_7F4A_7C15),
        );
        if mixed == self.current {
            mixed = mixed.wrapping_add(1);
        }
        self.history.push(self.current);
        self.current = mixed;
        self.current
    }

    /// Pops and restores the previous seed (`Backspace` / `B`), returning `None`
    /// if already at the initial seed.
    pub fn previous_seed(&mut self) -> Option<u64> {
        let prev = self.history.pop()?;
        self.current = prev;
        Some(prev)
    }

    /// Enters interactive typed seed entry mode (`G`), clearing any stale draft.
    pub fn begin_edit(&mut self) {
        self.editing = true;
        self.edit_buffer.clear();
    }

    /// Appends a printable non-control character to the edit buffer if editing
    /// and under [`MAX_SEED_INPUT_CHARS`]. Returns `true` if accepted.
    pub fn push_edit_char(&mut self, ch: char) -> bool {
        if !self.editing || ch.is_control() {
            return false;
        }
        if self.edit_buffer.chars().count() >= MAX_SEED_INPUT_CHARS {
            return false;
        }
        self.edit_buffer.push(ch);
        true
    }

    /// Removes the last character from the edit buffer (`Backspace` while editing).
    pub fn pop_edit_char(&mut self) -> bool {
        if !self.editing {
            return false;
        }
        self.edit_buffer.pop().is_some()
    }

    /// Cancels interactive typed seed entry (`Esc`) without changing the seed.
    pub fn cancel_edit(&mut self) {
        self.editing = false;
        self.edit_buffer.clear();
    }

    /// Submits the current edit buffer (`Enter`).
    ///
    /// - If not editing or buffer is empty (after trimming nothing): cancels cleanly
    ///   and returns `Ok(None)`.
    /// - Otherwise parses via [`parse_seed`], updates the active seed (pushing
    ///   the old seed onto history if changed), exits edit mode, and returns
    ///   `Ok(Some((new_seed, raw_input)))`.
    pub fn submit_edit(&mut self) -> Result<Option<(u64, String)>, CliError> {
        if !self.editing {
            return Ok(None);
        }
        let raw = std::mem::take(&mut self.edit_buffer);
        self.editing = false;
        if raw.is_empty() {
            return Ok(None);
        }
        let parsed = parse_seed(&raw)?;
        if parsed != self.current {
            self.history.push(self.current);
            self.current = parsed;
        }
        Ok(Some((parsed, raw)))
    }
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}
