//! AURA-Wireframe-Einklinken: expands a crisp 1px Carbon wireframe from a launcher
//! tile into the full Instrumenten-Viewport (and collapses back on close).

use dios_tokens::{MotionMode, Rect};

use crate::curves::IbmCurve;

const WIREFRAME_DURATION: f32 = 0.28;

#[derive(Debug, Clone)]
pub struct WireframeLaunchState {
    pub active: bool,
    pub closing: bool,
    pub source_rect: Rect,
    pub progress: f32,
    pub app_label: String,
    mode: MotionMode,
}

impl Default for WireframeLaunchState {
    fn default() -> Self {
        Self::new()
    }
}

impl WireframeLaunchState {
    pub fn new() -> Self {
        Self {
            active: false,
            closing: false,
            source_rect: Rect::new(0.0, 0.0, 100.0, 100.0),
            progress: 0.0,
            app_label: String::new(),
            mode: MotionMode::Expressive,
        }
    }

    pub fn trigger_open(&mut self, source: Rect, label: impl Into<String>, mode: MotionMode) {
        self.source_rect = source;
        self.app_label = label.into();
        self.closing = false;
        self.mode = mode;
        if mode == MotionMode::Reduced {
            self.progress = 1.0;
            self.active = false;
        } else {
            self.progress = 0.0;
            self.active = true;
        }
    }

    pub fn trigger_close(&mut self, target: Rect, label: impl Into<String>, mode: MotionMode) {
        self.source_rect = target;
        self.app_label = label.into();
        self.closing = true;
        self.mode = mode;
        if mode == MotionMode::Reduced {
            self.progress = 0.0;
            self.active = false;
        } else {
            self.progress = 1.0;
            self.active = true;
        }
    }

    pub fn tick(&mut self, dt_sec: f32) {
        if !self.active {
            return;
        }
        let dt = dt_sec.clamp(0.0, 0.05) / WIREFRAME_DURATION;
        if self.closing {
            self.progress = (self.progress - dt).max(0.0);
            if self.progress <= 0.0 {
                self.active = false;
            }
        } else {
            self.progress = (self.progress + dt).min(1.0);
            if self.progress >= 1.0 {
                self.active = false;
            }
        }
    }

    /// Interpolated wireframe rectangle between `source_rect` and `viewport`.
    pub fn current_rect(&self, viewport: Rect) -> Rect {
        let k = IbmCurve::ExpressiveStandard.sample(self.progress);
        let lerp = |a: f32, b: f32| a + (b - a) * k;
        Rect::new(
            lerp(self.source_rect.x, viewport.x),
            lerp(self.source_rect.y, viewport.y),
            lerp(self.source_rect.w, viewport.w),
            lerp(self.source_rect.h, viewport.h),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wireframe_interpolates_and_completes() {
        let mut wf = WireframeLaunchState::new();
        let src = Rect::new(40.0, 120.0, 120.0, 60.0);
        let vp = Rect::new(0.0, 0.0, 390.0, 844.0);
        wf.trigger_open(src, "TERMINAL", MotionMode::Expressive);
        assert!(wf.active);
        wf.tick(0.14);
        let mid = wf.current_rect(vp);
        assert!(mid.w > src.w && mid.w < vp.w);
        for _ in 0..20 {
            wf.tick(0.02);
        }
        assert!(!wf.active);
    }
}
