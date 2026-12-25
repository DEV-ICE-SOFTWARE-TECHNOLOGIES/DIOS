//! Procedural AURA-inspired GPU kinetic background state and WGSL uniform packing.

use std::f32::consts::TAU;

use bytemuck::{Pod, Zeroable};
use dios_tokens::{MotionMode, Palette};

use crate::curves::IbmCurve;

/// WGSL source for the procedural AURA background shader.
pub const AURA_BG_WGSL: &str = include_str!("shaders/aura_bg.wgsl");

const CHAPTER_DURATION: f32 = 15.0;
const CROSSFADE_SEC: f32 = 3.2;
const CHAPTER_COUNT: usize = 6;
const IMPULSE_LIFETIME: f32 = 1.65;

/// Evolving procedural IBM geometric chapters (including *Architectural Axis* OLED screensaver).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuraChapter {
    OrbitalBonds = 0,
    InfiniteLemniscate = 1,
    QuantumLattice = 2,
    ConcentricPulse = 3,
    GoldenArcDial = 4,
    ArchitecturalAxis = 5,
}

impl AuraChapter {
    pub fn name(idx: usize) -> &'static str {
        match idx % CHAPTER_COUNT {
            0 => "Orbital Bonds",
            1 => "Infinite Lemniscate",
            2 => "Quantum Lattice",
            3 => "Concentric Pulse",
            4 => "Golden Arc Dial",
            _ => "Architectural Axis",
        }
    }
}

/// Interactive touch ripple emitted into the GPU shader.
#[derive(Debug, Clone, Copy)]
pub struct AuraImpulse {
    pub x: f32,
    pub y: f32,
    pub elapsed: f32,
    pub seed: f32,
}

/// 16-byte aligned WGSL uniform buffer (`224` bytes).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct AuraBgUniforms {
    /// `[width, height, time_sec, reduced_motion (0.0 | 1.0)]`
    pub resolution_time: [f32; 4],
    /// Chapter blend weights `w0..w3`
    pub chapter_weights_0: [f32; 4],
    /// `[w4, gyro_x, gyro_y, battery_pulse]`
    pub chapter_weights_1: [f32; 4],
    /// Background base color (linear RGBA)
    pub bg_color: [f32; 4],
    /// Primary IBM accent color (linear RGBA)
    pub accent_primary: [f32; 4],
    /// Secondary IBM accent color (linear RGBA)
    pub accent_secondary: [f32; 4],
    /// Architectural dot-grid color (linear RGBA)
    pub dot_color: [f32; 4],
    /// Up to 4 active touch impulses: `[x, y, normalized_age (0..1), seed]`
    pub impulses: [[f32; 4]; 4],
    /// `[audio_level, time_of_day (0..1), charging_level (0..1), oled_mode (0..1)]`
    pub env_params: [f32; 4],
    /// `[drift_x_px, drift_y_px, edge_tension, grid_phase]`
    pub drift_edge: [f32; 4],
    /// `[w5 (Architectural Axis), 0.0, 0.0, 0.0]`
    pub arch_params: [f32; 4],
}

/// Persistent procedural background timeline and impulse queue.
#[derive(Debug, Clone)]
pub struct AuraBgState {
    pub time: f64,
    pub chapter_offset: usize,
    pub gyro: (f32, f32),
    pub battery_pulse: f32,
    pub audio_level: f32,
    pub time_of_day: f32,
    pub charging: bool,
    pub oled_mode: f32,
    pub edge_tension: f32,
    pub impulses: Vec<AuraImpulse>,
}

impl Default for AuraBgState {
    fn default() -> Self {
        Self {
            time: 1.5,
            chapter_offset: 0,
            gyro: (0.0, 0.0),
            battery_pulse: 0.0,
            audio_level: 0.0,
            time_of_day: 0.85,
            charging: false,
            oled_mode: 0.0,
            edge_tension: 0.0,
            impulses: Vec::new(),
        }
    }
}

impl AuraBgState {
    pub fn tick(&mut self, dt_sec: f32, mode: MotionMode) {
        let dt = dt_sec.clamp(0.0, 0.05);
        let speed = match mode {
            MotionMode::Expressive => 1.0,
            MotionMode::Reduced => 0.15,
        };
        self.time += (dt * speed) as f64;
        self.edge_tension *= (1.0 - dt * 10.0).clamp(0.0, 1.0);
        self.audio_level *= (1.0 - dt * 4.0).clamp(0.0, 1.0);
        self.battery_pulse = if self.charging {
            0.5 + 0.5 * (self.time as f32 * 2.2).sin()
        } else {
            0.0
        };
        for imp in &mut self.impulses {
            imp.elapsed += dt;
        }
        self.impulses.retain(|imp| imp.elapsed < IMPULSE_LIFETIME);
    }

    /// Slow sinusoidal ±6px OLED burn-in protection drift.
    pub fn burn_in_drift(&self) -> (f32, f32) {
        let t = self.time as f32;
        ((t * 0.07).sin() * 6.0, (t * 0.053 + 1.1).cos() * 6.0)
    }

    pub fn spawn_impulse(&mut self, x: f32, y: f32) {
        if self.impulses.len() >= 4 {
            self.impulses.remove(0);
        }
        let seed = ((self.time * 3.17).fract() as f32) * TAU;
        self.impulses.push(AuraImpulse {
            x,
            y,
            elapsed: 0.0,
            seed,
        });
    }

    pub fn next_chapter(&mut self) {
        self.chapter_offset = (self.chapter_offset + 1) % CHAPTER_COUNT;
    }

    pub fn current_chapter_name(&self) -> &'static str {
        if self.oled_mode > 0.5 {
            return AuraChapter::name(AuraChapter::ArchitecturalAxis as usize);
        }
        let idx =
            ((self.time / CHAPTER_DURATION as f64) as usize + self.chapter_offset) % CHAPTER_COUNT;
        AuraChapter::name(idx)
    }

    pub fn chapter_weights(&self) -> [f32; CHAPTER_COUNT] {
        if self.oled_mode > 0.5 {
            let mut weights = [0.0f32; CHAPTER_COUNT];
            weights[AuraChapter::ArchitecturalAxis as usize] = 1.0;
            return weights;
        }
        let cycle_pos = self.time / CHAPTER_DURATION as f64;
        let ch_idx = (cycle_pos.floor() as usize + self.chapter_offset) % CHAPTER_COUNT;
        let local_sec = (cycle_pos.fract() as f32) * CHAPTER_DURATION;
        let next_idx = (ch_idx + 1) % CHAPTER_COUNT;

        let mut weights = [0.0f32; CHAPTER_COUNT];
        if local_sec > CHAPTER_DURATION - CROSSFADE_SEC {
            let u =
                ((local_sec - (CHAPTER_DURATION - CROSSFADE_SEC)) / CROSSFADE_SEC).clamp(0.0, 1.0);
            let k = IbmCurve::ExpressiveStandard.sample(u);
            weights[ch_idx] = 1.0 - k;
            weights[next_idx] = k;
        } else {
            weights[ch_idx] = 1.0;
        }
        weights
    }

    pub fn to_uniforms(
        &self,
        width: f32,
        height: f32,
        palette: Palette,
        _is_dark: bool,
        mode: MotionMode,
    ) -> AuraBgUniforms {
        let weights = self.chapter_weights();
        let accent_primary = palette.interactive;
        let accent_secondary = palette.link_primary;
        let dot_color = palette.border_strong;
        let drift = self.burn_in_drift();

        let mut impulse_arr = [[0.0f32; 4]; 4];
        for (i, imp) in self.impulses.iter().take(4).enumerate() {
            impulse_arr[i] = [
                imp.x,
                imp.y,
                (imp.elapsed / IMPULSE_LIFETIME).clamp(0.0, 1.0),
                imp.seed,
            ];
        }

        AuraBgUniforms {
            resolution_time: [
                width.max(1.0),
                height.max(1.0),
                self.time as f32,
                if mode == MotionMode::Reduced {
                    1.0
                } else {
                    0.0
                },
            ],
            chapter_weights_0: [weights[0], weights[1], weights[2], weights[3]],
            chapter_weights_1: [weights[4], self.gyro.0, self.gyro.1, self.battery_pulse],
            bg_color: palette.background.to_linear_f32_array(),
            accent_primary: accent_primary.to_linear_f32_array(),
            accent_secondary: accent_secondary.to_linear_f32_array(),
            dot_color: dot_color.to_linear_f32_array(),
            impulses: impulse_arr,
            env_params: [
                self.audio_level.clamp(0.0, 1.0),
                self.time_of_day.clamp(0.0, 1.0),
                if self.charging { 1.0 } else { 0.0 },
                self.oled_mode.clamp(0.0, 1.0),
            ],
            drift_edge: [
                drift.0,
                drift.1,
                self.edge_tension.clamp(-1.0, 1.0),
                (self.time as f32 * 0.25).fract(),
            ],
            arch_params: [weights[5], 0.0, 0.0, 0.0],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dios_tokens::ThemeId;

    #[test]
    fn uniforms_size_is_multiple_of_16_bytes() {
        let size = std::mem::size_of::<AuraBgUniforms>();
        assert_eq!(size % 16, 0);
        assert_eq!(size, 224);
    }

    #[test]
    fn chapter_cycling_and_impulse_expiry() {
        let mut bg = AuraBgState::default();
        let first = bg.current_chapter_name();
        bg.next_chapter();
        assert_ne!(first, bg.current_chapter_name());

        bg.spawn_impulse(120.0, 240.0);
        assert_eq!(bg.impulses.len(), 1);
        for _ in 0..120 {
            bg.tick(0.02, MotionMode::Expressive);
        }
        assert!(bg.impulses.is_empty());

        let u = bg.to_uniforms(
            390.0,
            844.0,
            ThemeId::Gray100.palette(),
            true,
            MotionMode::Expressive,
        );
        let sum: f32 =
            u.chapter_weights_0.iter().sum::<f32>() + u.chapter_weights_1[0] + u.arch_params[0];
        assert!((sum - 1.0).abs() < 1e-4);
    }
}
