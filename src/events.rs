//! Signals shared between modules.

use app::prelude::*;

use crate::model::Curve;
use crate::smooth::Range;

/// Ask the sensor for one reading. Ignored while a reading is pending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Signal)]
pub struct ReadLux;

/// Switch the sensor's integration time. Ignored if the sensor has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Signal)]
pub struct SetRange(pub Range);

/// One sensor reading in lux, or the error text.
#[derive(Debug, Clone, PartialEq, Signal)]
pub struct LuxRead(pub Result<f64, String>);

/// The user sets the brightness (perceived, clamped into `[minimum, 1]`).
#[derive(Debug, Clone, Copy, PartialEq, Signal)]
pub struct UserSetBrightness(pub f64);

/// The user turns automatic brightness on or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Signal)]
pub struct UserSetAuto(pub bool);

/// Dim the screen (`true`) or stop: for now only, as a session about to
/// go idle asks. It never changes the user's level or what is saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Signal)]
pub struct SetDimmed(pub bool);

/// The settings to start with: once, when the namespace opened, or the
/// defaults if it did not.
#[derive(Debug, Clone, PartialEq, Signal)]
pub struct SettingsLoaded(pub Settings);

/// New settings, from the config file.
#[derive(Debug, Clone, PartialEq, Signal)]
pub struct SettingsApplied(pub Settings);

/// What the daemon shows: sent whenever any field changes.
#[derive(Debug, Clone, PartialEq, Signal)]
pub struct Published {
    /// The level being faded to (perceived).
    pub brightness: f64,
    pub auto: bool,
    pub minimum: f64,
    /// Smoothed sensor lux, `None` until a reading arrives or without a sensor.
    pub ambient_lux: Option<f64>,
    pub auto_available: bool,
    /// Dimmed for now: the backlight is at the level times the dim ratio
    /// (never below the minimum), while `brightness` stays the level it
    /// goes back to.
    pub dimmed: bool,
}

/// The user's levels, to persist: sent on every user change.
#[derive(Debug, Clone, Copy, PartialEq, Signal)]
pub struct SaveState {
    pub auto: bool,
    pub offset: f64,
    pub manual: f64,
}

/// Daemon settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub auto: bool,
    pub offset: f64,
    pub manual: f64,
    pub minimum: f64,
    /// While dimmed, the level times this (perceived), never below
    /// [`Settings::minimum`].
    pub dim_ratio: f64,
    pub gamma: f64,
    pub curve: Curve,
    /// Backlight name under `/sys/class/backlight`, else picked by type.
    pub backlight: Option<String>,
    /// IIO device name of the light sensor, else the first with lux.
    pub sensor: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            auto: true,
            offset: 0.0,
            manual: 0.5,
            minimum: 0.05,
            // About a third of the light (0.6^2.2).
            dim_ratio: 0.6,
            gamma: 2.2,
            curve: Curve::default(),
            backlight: None,
            sensor: None,
        }
    }
}
