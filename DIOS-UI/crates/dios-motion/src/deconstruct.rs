//! Tile-Deconstruction physics: staggered Carbon tile scatter & grid snap on screen transitions.

use dios_tokens::{DURATION_DECONSTRUCT, DURATION_FAST, MotionMode, Rect};

use crate::curves::{IbmCurve, stagger_progress};

const GOLDEN_ANGLE: f32 = 2.399_963_2;

/// Per-tile geometric transform emitted during screen transitions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TileTransform {
    pub offset_x: f32,
    pub offset_y: f32,
    pub rotation_rad: f32,
    pub scale: f32,
    pub alpha: f32,
}

impl TileTransform {
    pub const IDENTITY: Self = Self {
        offset_x: 0.0,
        offset_y: 0.0,
        rotation_rad: 0.0,
        scale: 1.0,
        alpha: 1.0,
    };
}

impl Default for TileTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// Current phase of a tile-deconstruction screen transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TransitionPhase {
    #[default]
    Idle,
    Deconstructing,
    Reconstructing,
}

/// Coordinates outgoing tile scatter and incoming tile reconstruction on the 8px grid.
#[derive(Debug, Clone)]
pub struct TileDeconstructor {
    phase: TransitionPhase,
    elapsed: f32,
    duration: f32,
    mode: MotionMode,
    midpoint_fired: bool,
}

impl Default for TileDeconstructor {
    fn default() -> Self {
        Self::new()
    }
}

impl TileDeconstructor {
    pub fn new() -> Self {
        Self {
            phase: TransitionPhase::Idle,
            elapsed: 0.0,
            duration: DURATION_DECONSTRUCT,
            mode: MotionMode::Expressive,
            midpoint_fired: false,
        }
    }

    pub fn phase(&self) -> TransitionPhase {
        self.phase
    }

    pub fn is_active(&self) -> bool {
        self.phase != TransitionPhase::Idle
    }

    /// Start a transition. Returns `true` immediately if already idle.
    pub fn trigger(&mut self, mode: MotionMode) {
        self.mode = mode;
        self.elapsed = 0.0;
        self.midpoint_fired = false;
        self.duration = match mode {
            MotionMode::Expressive => DURATION_DECONSTRUCT,
            MotionMode::Reduced => DURATION_FAST * 2.0,
        };
        self.phase = TransitionPhase::Deconstructing;
    }

    /// Advance the transition by `dt_sec`. Returns `true` on the exact tick the screen
    /// should swap its active content (midpoint between Deconstructing and Reconstructing).
    pub fn tick(&mut self, dt_sec: f32) -> bool {
        if self.phase == TransitionPhase::Idle {
            return false;
        }
        let dt = dt_sec.clamp(0.0, 0.05);
        self.elapsed += dt;
        let half = self.duration * 0.5;
        let mut should_swap = false;

        match self.phase {
            TransitionPhase::Deconstructing => {
                if self.elapsed >= half {
                    if !self.midpoint_fired {
                        self.midpoint_fired = true;
                        should_swap = true;
                    }
                    self.phase = TransitionPhase::Reconstructing;
                }
            }
            TransitionPhase::Reconstructing => {
                if self.elapsed >= self.duration {
                    self.phase = TransitionPhase::Idle;
                    self.elapsed = 0.0;
                }
            }
            TransitionPhase::Idle => {}
        }

        should_swap
    }

    /// Compute the `TileTransform` for tile `index` with bounds `tile_rect` inside `viewport`.
    pub fn transform_for(
        &self,
        index: usize,
        tile_rect: Rect,
        viewport: (f32, f32),
    ) -> TileTransform {
        if self.phase == TransitionPhase::Idle {
            return TileTransform::IDENTITY;
        }

        let half = (self.duration * 0.5).max(0.001);
        let (local_t, is_outgoing) = match self.phase {
            TransitionPhase::Deconstructing => ((self.elapsed / half).clamp(0.0, 1.0), true),
            TransitionPhase::Reconstructing => {
                (((self.elapsed - half) / half).clamp(0.0, 1.0), false)
            }
            TransitionPhase::Idle => return TileTransform::IDENTITY,
        };

        if self.mode == MotionMode::Reduced {
            let k = IbmCurve::ProductiveStandard.sample(local_t);
            let alpha = if is_outgoing { 1.0 - k } else { k };
            return TileTransform {
                alpha,
                ..TileTransform::IDENTITY
            };
        }

        // Expressive AURA tile-deconstruction: staggered radial drift + subtle rotation.
        let p = stagger_progress(local_t, index, 0.06, 0.72, IbmCurve::ExpressiveStandard);
        let amount = if is_outgoing { p } else { 1.0 - p };

        let (tcx, tcy) = tile_rect.center();
        let vcx = viewport.0 * 0.5;
        let vcy = viewport.1 * 0.5;
        let dx = tcx - vcx;
        let dy = tcy - vcy;
        let dist = (dx * dx + dy * dy).sqrt().max(1.0);
        let dir_x = dx / dist;
        let dir_y = dy / dist;

        let jitter_angle = (index as f32 + 1.0) * GOLDEN_ANGLE;
        let drift_mag = 52.0 + (index % 3) as f32 * 14.0;
        let offset_x = (dir_x * 0.78 + jitter_angle.cos() * 0.22) * drift_mag * amount;
        let offset_y = (dir_y * 0.78 + jitter_angle.sin() * 0.22) * drift_mag * amount;

        let sign = if index.is_multiple_of(2) { 1.0 } else { -1.0 };
        let rotation_rad = sign * 0.11 * amount;
        let scale = 1.0 - 0.08 * amount;
        let alpha = (1.0 - amount * 0.92).clamp(0.0, 1.0);

        TileTransform {
            offset_x,
            offset_y,
            rotation_rad,
            scale,
            alpha,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressive_deconstructor_swaps_and_settles() {
        let mut d = TileDeconstructor::new();
        d.trigger(MotionMode::Expressive);
        assert!(d.is_active());

        let tile = Rect::new(24.0, 80.0, 160.0, 120.0);
        let mut swapped = false;
        let mut saw_drift = false;
        for _ in 0..40 {
            if d.tick(1.0 / 60.0) {
                swapped = true;
            }
            let xf = d.transform_for(1, tile, (390.0, 844.0));
            if xf.offset_x.abs() > 1.0 || xf.rotation_rad.abs() > 0.001 {
                saw_drift = true;
            }
        }
        assert!(swapped);
        assert!(saw_drift);
        assert_eq!(d.phase(), TransitionPhase::Idle);
        assert_eq!(
            d.transform_for(1, tile, (390.0, 844.0)),
            TileTransform::IDENTITY
        );
    }

    #[test]
    fn reduced_mode_has_zero_offset_and_rotation() {
        let mut d = TileDeconstructor::new();
        d.trigger(MotionMode::Reduced);
        d.tick(0.05);
        let xf = d.transform_for(0, Rect::new(16.0, 16.0, 120.0, 80.0), (390.0, 844.0));
        assert_eq!(xf.offset_x, 0.0);
        assert_eq!(xf.offset_y, 0.0);
        assert_eq!(xf.rotation_rad, 0.0);
        assert!(xf.alpha < 1.0);
    }
}
