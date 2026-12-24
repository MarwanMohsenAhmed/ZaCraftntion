//! Hand-parsed CLI options for the `viewer` example (zero external CLI crates).

use std::fmt;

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

/// Parsed CLI configuration for `examples/viewer.rs`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ViewerArgs {
    /// World generation seed.
    pub seed: u64,
    /// Chunk radius around spawn chunk, clamped to `1..=6`.
    pub radius: u32,
    /// Initial window width in pixels.
    pub width: u32,
    /// Initial window height in pixels.
    pub height: u32,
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
    /// Short usage text printed on `--help` or invalid arguments.
    pub const USAGE: &'static str = "\
Usage: viewer [OPTIONS]
  --seed <u64>       World seed (decimal or 0x... hex; default 0x5A43523220260001)
  --radius <u32>     Chunk radius around spawn, clamped to 1..=6 (default 3 = 7x7)
  --width <u32>      Window width in pixels (default 1280, min 320)
  --height <u32>     Window height in pixels (default 720, min 240)
  -h, --help         Show this help message";

    /// Parses CLI arguments (excluding `argv[0]`).
    pub fn parse<I, S>(args: I) -> Result<Self, CliError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut out = Self::default();
        let mut iter = args.into_iter();
        while let Some(arg) = iter.next() {
            let s = arg.as_ref();
            match s {
                "-h" | "--help" => {
                    out.show_help = true;
                    return Ok(out);
                }
                "--seed" => {
                    let val = iter.next().ok_or_else(|| CliError {
                        message: "missing value for --seed".to_owned(),
                    })?;
                    out.seed = parse_u64(val.as_ref()).ok_or_else(|| CliError {
                        message: format!("invalid --seed value '{}': expected u64", val.as_ref()),
                    })?;
                }
                "--radius" => {
                    let val = iter.next().ok_or_else(|| CliError {
                        message: "missing value for --radius".to_owned(),
                    })?;
                    let parsed: u32 = val.as_ref().parse().map_err(|_| CliError {
                        message: format!(
                            "invalid --radius value '{}': expected integer 1..=6",
                            val.as_ref()
                        ),
                    })?;
                    out.radius = parsed.clamp(MIN_RADIUS, MAX_RADIUS);
                }
                "--width" => {
                    let val = iter.next().ok_or_else(|| CliError {
                        message: "missing value for --width".to_owned(),
                    })?;
                    let parsed: u32 = val.as_ref().parse().map_err(|_| CliError {
                        message: format!("invalid --width value '{}': expected u32", val.as_ref()),
                    })?;
                    if !(320..=7680).contains(&parsed) {
                        return Err(CliError {
                            message: format!("--width {parsed} out of supported range 320..=7680"),
                        });
                    }
                    out.width = parsed;
                }
                "--height" => {
                    let val = iter.next().ok_or_else(|| CliError {
                        message: "missing value for --height".to_owned(),
                    })?;
                    let parsed: u32 = val.as_ref().parse().map_err(|_| CliError {
                        message: format!("invalid --height value '{}': expected u32", val.as_ref()),
                    })?;
                    if !(240..=4320).contains(&parsed) {
                        return Err(CliError {
                            message: format!("--height {parsed} out of supported range 240..=4320"),
                        });
                    }
                    out.height = parsed;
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

fn parse_u64(s: &str) -> Option<u64> {
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).ok()
    } else {
        s.parse::<u64>().ok()
    }
}
