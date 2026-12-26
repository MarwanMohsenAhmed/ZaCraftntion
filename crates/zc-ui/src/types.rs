//! Core UI types: screens, input events, typed actions, settings, and context.

use zc_registry::{BlockStateId, Registry};

/// Number of hotbar slots displayed and selectable in the UI (`1..=9`).
pub const HOTBAR_SLOTS: usize = 9;

/// Number of hearts rendered in the HUD health row (2.0 health per heart).
pub const HEART_COUNT: usize = 10;

/// Default maximum player health (20.0 = 10 full hearts).
pub const DEFAULT_MAX_HEALTH: f32 = 20.0;

/// Minimum allowed vertical field of view in degrees.
pub const FOV_MIN: f32 = 60.0;
/// Maximum allowed vertical field of view in degrees.
pub const FOV_MAX: f32 = 110.0;
/// Step increment for vertical field of view adjustments in degrees.
pub const FOV_STEP: f32 = 5.0;
/// Default vertical field of view in degrees.
pub const DEFAULT_FOV: f32 = 75.0;

/// Minimum allowed mouse look sensitivity multiplier.
pub const SENSITIVITY_MIN: f32 = 0.5;
/// Maximum allowed mouse look sensitivity multiplier.
pub const SENSITIVITY_MAX: f32 = 2.0;
/// Step increment for mouse look sensitivity adjustments.
pub const SENSITIVITY_STEP: f32 = 0.25;
/// Default mouse look sensitivity multiplier.
pub const DEFAULT_SENSITIVITY: f32 = 1.0;

/// Ordered day-length presets in simulation ticks (at 20 TPS: 5m, 10m, 20m, 40m, 60m).
pub const DAY_LENGTH_PRESETS: [u64; 5] = [6_000, 12_000, 24_000, 48_000, 72_000];
/// Default day length in simulation ticks (20 minutes at 20 TPS).
pub const DEFAULT_DAY_LENGTH: u64 = 24_000;

/// Maximum number of characters accepted in the creative inventory search box.
pub const MAX_SEARCH_CHARS: usize = 64;

/// Static control reference lines shown on [`Screen::Help`].
pub const HELP_LINES: [&str; 12] = [
    "W A S D        : Move",
    "Space / Ctrl   : Jump / Sneak",
    "Shift / F      : Sprint / Toggle Fly",
    "LMB / RMB      : Break / Place Block",
    "1 - 9          : Select Hotbar Slot",
    "E              : Creative Inventory",
    "Esc            : Pause / Close Menu",
    "F5 / F9        : Save / Load World",
    "F3             : Toggle Debug HUD",
    "/              : Open Command Input",
    "Arrows / Enter : Navigate / Confirm",
    "Tab            : Toggle Search Digits",
];

/// Active modal screen in [`crate::UiState`].
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Screen {
    /// No modal menu open; HUD extras are drawn.
    #[default]
    None,
    /// Pause menu overlay.
    Pause,
    /// Creative block palette with search, tile icons, and hotbar slot picking.
    Inventory,
    /// Settings menu (FOV, sensitivity, day length).
    Settings,
    /// Player death overlay with Respawn action.
    Death,
    /// Static controls and help reference screen.
    Help,
    /// Simple container / workstation slot grid overlay (Wave 3).
    Container,
}

/// Abstract keyboard inputs fed into [`crate::UiState::handle`].
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum UiKey {
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Enter / Return key.
    Enter,
    /// Escape key.
    Escape,
    /// Tab key.
    Tab,
    /// Printable character input.
    Char(char),
    /// Backspace key.
    Backspace,
}

/// Abstract UI events fed by the host viewer into [`crate::UiState::handle`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum UiEvent {
    /// Key press event.
    Key(UiKey),
    /// Primary mouse button click at viewport pixel coordinates `(x, y)`.
    Click {
        /// Horizontal cursor position in viewport pixels.
        x: f32,
        /// Vertical cursor position in viewport pixels.
        y: f32,
    },
    /// Mouse pointer movement at viewport pixel coordinates `(x, y)`.
    MouseMove {
        /// Horizontal cursor position in viewport pixels.
        x: f32,
        /// Vertical cursor position in viewport pixels.
        y: f32,
    },
}

/// Typed action returned by [`crate::UiState::handle`] for the host to execute.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub enum UiAction {
    /// No host action required.
    #[default]
    None,
    /// Resume gameplay and close the pause overlay.
    Resume,
    /// Save the current world (F5).
    Save,
    /// Load the saved world (F9).
    Load,
    /// Start or stop replay recording.
    ToggleRecord,
    /// Start or stop replay playback.
    TogglePlayback,
    /// Quit the application cleanly.
    Quit,
    /// Respawn the player after death.
    Respawn,
    /// Place `state` into the active hotbar slot.
    PickBlock {
        /// Registry block state chosen from the creative inventory.
        state: BlockStateId,
    },
    /// Change the active hotbar target slot (`0..=8`).
    SelectSlot(u8),
    /// Update vertical FOV in degrees (clamped to `60.0..=110.0`).
    SetFov(f32),
    /// Update mouse look sensitivity multiplier (clamped to `0.5..=2.0`).
    SetSensitivity(f32),
    /// Update day-cycle length in simulation ticks.
    SetDayLength(u64),
    /// Screen transition notification so the host can manage cursor grab/focus.
    OpenScreen(Screen),
}

/// Ordered items in [`Screen::Pause`].
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PauseItem {
    /// Resume gameplay.
    Resume,
    /// Save world (F5).
    Save,
    /// Load world (F9).
    Load,
    /// Toggle replay recording.
    ToggleRecord,
    /// Toggle replay playback.
    TogglePlayback,
    /// Open creative inventory.
    Inventory,
    /// Open settings menu.
    Settings,
    /// Open controls help screen.
    Help,
    /// Quit application.
    Quit,
}

impl PauseItem {
    /// All pause menu entries in top-to-bottom display order.
    pub const ALL: [Self; 9] = [
        Self::Resume,
        Self::Save,
        Self::Load,
        Self::ToggleRecord,
        Self::TogglePlayback,
        Self::Inventory,
        Self::Settings,
        Self::Help,
        Self::Quit,
    ];

    /// Display label for this pause menu button.
    #[must_use]
    pub const fn label(self, recording: bool, playback: bool) -> &'static str {
        match self {
            Self::Resume => "Resume",
            Self::Save => "Save (F5)",
            Self::Load => "Load (F9)",
            Self::ToggleRecord => {
                if recording {
                    "Record: ON"
                } else {
                    "Record: OFF"
                }
            }
            Self::TogglePlayback => {
                if playback {
                    "Playback: ON"
                } else {
                    "Playback: OFF"
                }
            }
            Self::Inventory => "Inventory",
            Self::Settings => "Settings",
            Self::Help => "Help",
            Self::Quit => "Quit",
        }
    }
}

/// Ordered rows in [`Screen::Settings`].
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SettingsRow {
    /// Field of view (`60..=110` deg, step `5`).
    Fov,
    /// Mouse sensitivity (`0.5..=2.0`, step `0.25`).
    Sensitivity,
    /// Day length preset in ticks.
    DayLength,
    /// Return to pause menu.
    Back,
}

impl SettingsRow {
    /// All settings screen rows in top-to-bottom display order.
    pub const ALL: [Self; 4] = [Self::Fov, Self::Sensitivity, Self::DayLength, Self::Back];
}

/// Editable gameplay settings passed into [`UiCtx`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct UiSettings {
    /// Vertical field of view in degrees (`60.0..=110.0`).
    pub fov_deg: f32,
    /// Mouse look sensitivity multiplier (`0.5..=2.0`).
    pub sensitivity: f32,
    /// Day-cycle duration in simulation ticks.
    pub day_length_ticks: u64,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            fov_deg: DEFAULT_FOV,
            sensitivity: DEFAULT_SENSITIVITY,
            day_length_ticks: DEFAULT_DAY_LENGTH,
        }
    }
}

impl UiSettings {
    /// Clamps FOV and sensitivity to their valid ranges, replacing non-finite
    /// floats with their defaults.
    #[must_use]
    pub fn clamped(self) -> Self {
        let fov = if self.fov_deg.is_finite() {
            self.fov_deg.clamp(FOV_MIN, FOV_MAX)
        } else {
            DEFAULT_FOV
        };
        let sens = if self.sensitivity.is_finite() {
            self.sensitivity.clamp(SENSITIVITY_MIN, SENSITIVITY_MAX)
        } else {
            DEFAULT_SENSITIVITY
        };
        Self {
            fov_deg: fov,
            sensitivity: sens,
            day_length_ticks: self.day_length_ticks,
        }
    }
}

/// Read-only per-frame context borrowed by [`crate::UiState::handle`] and
/// [`crate::UiState::draw`].
pub struct UiCtx<'a> {
    /// Viewport width in pixels.
    pub viewport_width: u32,
    /// Viewport height in pixels.
    pub viewport_height: u32,
    /// Immutable block state registry used to populate the creative inventory.
    pub registry: &'a Registry,
    /// Caller-supplied mapping from `BlockStateId` to atlas tile ID for
    /// [`crate::DrawCmd::Tile`].
    pub tile_for_state: &'a dyn Fn(BlockStateId) -> u16,
    /// Current 9-slot player hotbar.
    pub hotbar: [BlockStateId; HOTBAR_SLOTS],
    /// Currently selected hotbar slot index (`0..=8`).
    pub selected_slot: u8,
    /// Current player health (`0.0..=20.0`, where 2.0 = 1 full heart).
    pub health: f32,
    /// Current user settings values.
    pub settings: UiSettings,
    /// Whether the debug HUD line (FPS, position, seed, day ticks) is visible.
    pub show_debug: bool,
    /// Whether replay recording is currently active.
    pub recording: bool,
    /// Number of recorded replay ticks when `recording` is `true`.
    pub record_ticks: u64,
    /// Whether replay playback is currently active.
    pub playback: bool,
    /// Current replay playback tick when `playback` is `true`.
    pub playback_tick: u64,
    /// Total replay playback duration in ticks when `playback` is `true`.
    pub playback_duration: u64,
    /// Smoothed frames per second displayed in the debug HUD line.
    pub fps: f32,
    /// Player world position `[x, y, z]` displayed in the debug HUD line.
    pub position: [f64; 3],
    /// Current world seed displayed in the debug HUD line.
    pub seed: u64,
    /// Current time-of-day tick counter displayed in the debug HUD line.
    pub day_ticks: u64,
    /// Active command-bar input buffer, if open.
    pub command_input: Option<&'a str>,
    /// Active transient toast notification message, if any.
    pub toast: Option<&'a str>,
}

impl<'a> UiCtx<'a> {
    /// Constructs a `UiCtx` with default HUD/settings values for the given
    /// viewport, registry, and tile-mapping closure.
    #[must_use]
    pub fn new(
        viewport_width: u32,
        viewport_height: u32,
        registry: &'a Registry,
        tile_for_state: &'a dyn Fn(BlockStateId) -> u16,
    ) -> Self {
        Self {
            viewport_width,
            viewport_height,
            registry,
            tile_for_state,
            hotbar: [BlockStateId::AIR; HOTBAR_SLOTS],
            selected_slot: 0,
            health: DEFAULT_MAX_HEALTH,
            settings: UiSettings::default(),
            show_debug: false,
            recording: false,
            record_ticks: 0,
            playback: false,
            playback_tick: 0,
            playback_duration: 0,
            fps: 0.0,
            position: [0.0, 0.0, 0.0],
            seed: 0,
            day_ticks: 0,
            command_input: None,
            toast: None,
        }
    }
}
