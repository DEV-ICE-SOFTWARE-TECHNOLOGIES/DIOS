//! Motion mode, intent, and duration tokens (IBM Productive vs. IBM Expressive).

use serde::{Deserialize, Serialize};

pub const DURATION_FAST: f32 = 0.11;
pub const DURATION_PRODUCTIVE: f32 = 0.14;
pub const DURATION_MODERATE: f32 = 0.24;
pub const DURATION_EXPRESSIVE: f32 = 0.36;
pub const DURATION_DECONSTRUCT: f32 = 0.42;

/// Semantic motion intent separating snappy Productive UI from Expressive spatial choreography.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionIntent {
    /// Toggles, Quick Settings, lists, and Settings controls (snappy, zero overshoot).
    Productive,
    /// Screen transitions, background shader, and Architectural Axis OLED screensaver.
    Expressive,
}

/// Runtime-switchable motion intensity preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MotionMode {
    #[default]
    Expressive,
    Reduced,
}

impl MotionMode {
    pub fn toggle(self) -> Self {
        match self {
            MotionMode::Expressive => MotionMode::Reduced,
            MotionMode::Reduced => MotionMode::Expressive,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            MotionMode::Expressive => "Expressive (AURA)",
            MotionMode::Reduced => "Productive (Reduced)",
        }
    }
}
