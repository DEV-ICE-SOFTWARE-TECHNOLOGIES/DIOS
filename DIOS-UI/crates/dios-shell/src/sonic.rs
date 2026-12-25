//! IBM Sonic Brand audio-haptic cue engine for DIOS.
//!
//! Models warm, crystalline marimba/synth harmonic triads and tactile haptics
//! synchronized with motion across all system interactions.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SoundProfile {
    #[default]
    IbmSonic,
    Minimal,
    Silent,
}

impl SoundProfile {
    pub const ALL: [SoundProfile; 3] = [
        SoundProfile::IbmSonic,
        SoundProfile::Minimal,
        SoundProfile::Silent,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SoundProfile::IbmSonic => "IBM SONIC",
            SoundProfile::Minimal => "MINIMAL",
            SoundProfile::Silent => "SILENT",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&p| p == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SonicCue {
    TouchPulse,
    NavBack,
    PillTap,
    PillSwipe,
    PanelOpen,
    PanelClose,
    TileDeconstruct,
    ToggleOn,
    ToggleOff,
    SliderTick,
    LockscreenUnlock,
    RadialSelect,
    PinDigit,
    PinError,
    NotificationChime,
    DialTone(char),
    CallRing,
    CallConnect,
    CallEnd,
    KeyClick,
    BootChime,
}

impl SonicCue {
    pub fn short_label(self) -> &'static str {
        match self {
            SonicCue::TouchPulse => "TOUCH",
            SonicCue::NavBack => "BACK",
            SonicCue::PillTap => "PILL TAP",
            SonicCue::PillSwipe => "PILL SWIPE",
            SonicCue::PanelOpen => "PANEL OPEN",
            SonicCue::PanelClose => "PANEL CLOSE",
            SonicCue::TileDeconstruct => "DECONSTRUCT",
            SonicCue::ToggleOn => "TOGGLE ON",
            SonicCue::ToggleOff => "TOGGLE OFF",
            SonicCue::SliderTick => "SLIDER",
            SonicCue::LockscreenUnlock => "UNLOCK",
            SonicCue::RadialSelect => "RADIAL",
            SonicCue::PinDigit => "PIN DIGIT",
            SonicCue::PinError => "PIN ERROR",
            SonicCue::NotificationChime => "NOTIF CHIME",
            SonicCue::DialTone(_) => "DTMF",
            SonicCue::CallRing => "RING",
            SonicCue::CallConnect => "CONNECT",
            SonicCue::CallEnd => "CALL END",
            SonicCue::KeyClick => "KEY CLICK",
            SonicCue::BootChime => "BOOT CHIME",
        }
    }

    fn is_primary(self) -> bool {
        matches!(
            self,
            SonicCue::NavBack
                | SonicCue::PillTap
                | SonicCue::LockscreenUnlock
                | SonicCue::PinError
                | SonicCue::NotificationChime
                | SonicCue::CallRing
                | SonicCue::CallConnect
                | SonicCue::CallEnd
                | SonicCue::BootChime
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HapticPattern {
    None,
    MicroTick,
    Confirm,
    HeavyPulse,
    ErrorDouble,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SonicEvent {
    pub cue: SonicCue,
    pub haptic: HapticPattern,
    pub harmonic_hz: [f32; 3],
    pub duration_ms: u16,
    pub gain: f32,
}

#[derive(Debug, Clone, Default)]
pub struct SonicEngine {
    profile: SoundProfile,
    queue: Vec<SonicEvent>,
    last_event: Option<SonicEvent>,
}

impl SonicEngine {
    pub fn new(profile: SoundProfile) -> Self {
        Self {
            profile,
            queue: Vec::new(),
            last_event: None,
        }
    }

    pub fn profile(&self) -> SoundProfile {
        self.profile
    }

    pub fn set_profile(&mut self, profile: SoundProfile) {
        self.profile = profile;
    }

    pub fn last_event(&self) -> Option<&SonicEvent> {
        self.last_event.as_ref()
    }

    pub fn drain_events(&mut self) -> Vec<SonicEvent> {
        std::mem::take(&mut self.queue)
    }

    pub fn emit(&mut self, cue: SonicCue) -> Option<SonicEvent> {
        let gain_scale: f32 = match self.profile {
            SoundProfile::Silent => return None,
            SoundProfile::Minimal => {
                if !cue.is_primary() {
                    return None;
                }
                0.45
            }
            SoundProfile::IbmSonic => 1.0,
        };

        let (harmonic_hz, duration_ms, haptic, base_gain) = match cue {
            SonicCue::TouchPulse => ([392.0, 587.3, 0.0], 24, HapticPattern::MicroTick, 0.25),
            SonicCue::NavBack => ([329.6, 261.6, 0.0], 55, HapticPattern::MicroTick, 0.45),
            SonicCue::PillTap => ([440.0, 554.4, 659.3], 65, HapticPattern::Confirm, 0.50),
            SonicCue::PillSwipe => ([392.0, 493.9, 587.3], 85, HapticPattern::Confirm, 0.45),
            SonicCue::PanelOpen => ([329.6, 440.0, 659.3], 110, HapticPattern::MicroTick, 0.48),
            SonicCue::PanelClose => ([587.3, 440.0, 329.6], 95, HapticPattern::MicroTick, 0.40),
            SonicCue::TileDeconstruct => ([261.6, 392.0, 523.3], 140, HapticPattern::Confirm, 0.55),
            SonicCue::ToggleOn => ([440.0, 659.3, 0.0], 50, HapticPattern::Confirm, 0.48),
            SonicCue::ToggleOff => ([440.0, 329.6, 0.0], 50, HapticPattern::MicroTick, 0.40),
            SonicCue::SliderTick => ([523.3, 0.0, 0.0], 18, HapticPattern::MicroTick, 0.22),
            SonicCue::LockscreenUnlock => {
                ([329.6, 440.0, 659.3], 180, HapticPattern::HeavyPulse, 0.65)
            }
            SonicCue::RadialSelect => ([493.9, 659.3, 0.0], 60, HapticPattern::Confirm, 0.50),
            SonicCue::PinDigit => ([587.3, 0.0, 0.0], 28, HapticPattern::MicroTick, 0.42),
            SonicCue::PinError => ([220.0, 207.7, 0.0], 160, HapticPattern::ErrorDouble, 0.60),
            SonicCue::NotificationChime => {
                ([440.0, 554.4, 880.0], 210, HapticPattern::Confirm, 0.62)
            }
            SonicCue::DialTone(ch) => (dtmf_freqs(ch), 75, HapticPattern::MicroTick, 0.48),
            SonicCue::CallRing => ([523.3, 659.3, 784.0], 320, HapticPattern::HeavyPulse, 0.72),
            SonicCue::CallConnect => ([392.0, 523.3, 784.0], 140, HapticPattern::Confirm, 0.60),
            SonicCue::CallEnd => ([493.9, 392.0, 293.7], 160, HapticPattern::HeavyPulse, 0.58),
            SonicCue::KeyClick => ([659.3, 0.0, 0.0], 16, HapticPattern::MicroTick, 0.30),
            SonicCue::BootChime => ([261.6, 392.0, 523.3], 420, HapticPattern::HeavyPulse, 0.75),
        };

        let event = SonicEvent {
            cue,
            haptic,
            harmonic_hz,
            duration_ms,
            gain: (base_gain * gain_scale).clamp(0.0, 1.0),
        };
        self.last_event = Some(event);
        self.queue.push(event);
        Some(event)
    }
}

fn dtmf_freqs(ch: char) -> [f32; 3] {
    match ch {
        '1' => [697.0, 1209.0, 0.0],
        '2' => [697.0, 1336.0, 0.0],
        '3' => [697.0, 1477.0, 0.0],
        '4' => [770.0, 1209.0, 0.0],
        '5' => [770.0, 1336.0, 0.0],
        '6' => [770.0, 1477.0, 0.0],
        '7' => [852.0, 1209.0, 0.0],
        '8' => [852.0, 1336.0, 0.0],
        '9' => [852.0, 1477.0, 0.0],
        '*' => [941.0, 1209.0, 0.0],
        '0' => [941.0, 1336.0, 0.0],
        '#' => [941.0, 1477.0, 0.0],
        _ => [440.0, 0.0, 0.0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sonic_profiles_filter_and_scale_events() {
        let mut engine = SonicEngine::new(SoundProfile::IbmSonic);
        let ev = engine.emit(SonicCue::LockscreenUnlock).unwrap();
        assert_eq!(ev.haptic, HapticPattern::HeavyPulse);
        assert!(ev.gain > 0.5);

        engine.set_profile(SoundProfile::Minimal);
        assert!(engine.emit(SonicCue::KeyClick).is_none());
        let min_ev = engine.emit(SonicCue::NavBack).unwrap();
        assert!(min_ev.gain < 0.3);

        engine.set_profile(SoundProfile::Silent);
        assert!(engine.emit(SonicCue::BootChime).is_none());
        assert_eq!(engine.drain_events().len(), 2);
    }
}
