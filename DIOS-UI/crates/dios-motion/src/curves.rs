//! IBM Motion Language curves, staggered cascades, tweens, and touch pulses.

use dios_tokens::Rgba;

/// Official IBM Motion easing curves (Productive vs. Expressive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IbmCurve {
    /// IBM Productive standard: `cubic-bezier(0.2, 0.0, 0.38, 0.9)`
    ProductiveStandard,
    /// IBM Productive entrance: `cubic-bezier(0.0, 0.0, 0.38, 0.9)`
    ProductiveEntrance,
    /// IBM Productive exit: `cubic-bezier(0.2, 0.0, 1.0, 0.9)`
    ProductiveExit,
    /// IBM Expressive standard: `cubic-bezier(0.4, 0.14, 0.3, 1.0)`
    ExpressiveStandard,
    /// IBM Expressive entrance: `cubic-bezier(0.0, 0.0, 0.3, 1.0)`
    ExpressiveEntrance,
    /// IBM Expressive exit: `cubic-bezier(0.4, 0.14, 1.0, 1.0)`
    ExpressiveExit,
}

impl IbmCurve {
    pub fn sample(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        let (x1, y1, x2, y2) = match self {
            IbmCurve::ProductiveStandard => (0.2, 0.0, 0.38, 0.9),
            IbmCurve::ProductiveEntrance => (0.0, 0.0, 0.38, 0.9),
            IbmCurve::ProductiveExit => (0.2, 0.0, 1.0, 0.9),
            IbmCurve::ExpressiveStandard => (0.4, 0.14, 0.3, 1.0),
            IbmCurve::ExpressiveEntrance => (0.0, 0.0, 0.3, 1.0),
            IbmCurve::ExpressiveExit => (0.4, 0.14, 1.0, 1.0),
        };
        cubic_bezier(t, x1, y1, x2, y2)
    }
}

/// Evaluate unit cubic-bézier `y(x)` via Newton-Raphson inversion.
pub fn cubic_bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let mut u = x;
    for _ in 0..6 {
        let inv = 1.0 - u;
        let bx = 3.0 * inv * inv * u * x1 + 3.0 * inv * u * u * x2 + u * u * u;
        let dx = 3.0 * inv * inv * x1 + 6.0 * inv * u * (x2 - x1) + 3.0 * u * u * (1.0 - x2);
        let err = bx - x;
        if err.abs() < 1e-4 || dx.abs() < 1e-5 {
            break;
        }
        u = (u - err / dx).clamp(0.0, 1.0);
    }
    let inv = 1.0 - u;
    (3.0 * inv * inv * u * y1 + 3.0 * inv * u * u * y2 + u * u * u).clamp(0.0, 1.0)
}

/// Compute a staggered cascade progress (`0.0..1.0`) for item `index`.
pub fn stagger_progress(
    master_t: f32,
    index: usize,
    stagger_step: f32,
    span: f32,
    curve: IbmCurve,
) -> f32 {
    let delay = (index as f32 * stagger_step).min(0.65);
    let local = ((master_t - delay) / span.max(0.05)).clamp(0.0, 1.0);
    curve.sample(local)
}

/// Smooth animated scalar driven by an IBM easing curve.
#[derive(Debug, Clone, Copy)]
pub struct Tween {
    from: f32,
    to: f32,
    elapsed: f32,
    duration: f32,
    curve: IbmCurve,
}

impl Tween {
    pub const fn settled(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            elapsed: 1.0,
            duration: 1.0,
            curve: IbmCurve::ProductiveStandard,
        }
    }

    pub fn start(&mut self, to: f32, duration_sec: f32, curve: IbmCurve) {
        self.from = self.value();
        self.to = to;
        self.elapsed = 0.0;
        self.duration = duration_sec.max(0.001);
        self.curve = curve;
    }

    /// Snappy, unexcited IBM Productive transition (140ms) for toggles, panels & settings.
    pub fn start_productive(&mut self, to: f32) {
        self.start(to, 0.14, IbmCurve::ProductiveStandard);
    }

    /// Spatial IBM Expressive transition (280ms) for screen transitions & Architectural Axis.
    pub fn start_expressive(&mut self, to: f32) {
        self.start(to, 0.28, IbmCurve::ExpressiveStandard);
    }

    pub fn restart(&mut self, from: f32, to: f32, duration_sec: f32, curve: IbmCurve) {
        self.from = from;
        self.to = to;
        self.elapsed = 0.0;
        self.duration = duration_sec.max(0.001);
        self.curve = curve;
    }

    pub fn advance(&mut self, dt_sec: f32) -> bool {
        if self.elapsed >= self.duration {
            return false;
        }
        self.elapsed = (self.elapsed + dt_sec.max(0.0)).min(self.duration);
        true
    }

    pub fn is_active(&self) -> bool {
        self.elapsed < self.duration
    }

    pub fn value(&self) -> f32 {
        if self.elapsed >= self.duration {
            return self.to;
        }
        let k = self.curve.sample(self.elapsed / self.duration);
        self.from + (self.to - self.from) * k
    }
}

/// Playful IBM architectural geometric touch feedback pulse.
#[derive(Debug, Clone, Copy)]
pub struct TouchPulse {
    pub x: f32,
    pub y: f32,
    pub elapsed: f32,
    pub duration: f32,
    pub color: Rgba,
}

impl TouchPulse {
    pub fn new(x: f32, y: f32, color: Rgba) -> Self {
        Self {
            x,
            y,
            elapsed: 0.0,
            duration: 0.28,
            color,
        }
    }

    pub fn advance(&mut self, dt: f32) {
        self.elapsed += dt.max(0.0);
    }

    pub fn progress(&self) -> f32 {
        IbmCurve::ProductiveStandard.sample((self.elapsed / self.duration).clamp(0.0, 1.0))
    }

    pub fn is_alive(&self) -> bool {
        self.elapsed < self.duration
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cubic_bezier_endpoints_and_monotonicity() {
        for curve in [
            IbmCurve::ProductiveStandard,
            IbmCurve::ExpressiveStandard,
            IbmCurve::ExpressiveEntrance,
        ] {
            assert_eq!(curve.sample(0.0), 0.0);
            assert_eq!(curve.sample(1.0), 1.0);
            let mut prev = 0.0;
            for i in 1..=20 {
                let t = i as f32 / 20.0;
                let v = curve.sample(t);
                assert!(v >= prev - 1e-5);
                prev = v;
            }
        }
    }

    #[test]
    fn stagger_delays_later_items() {
        let a = stagger_progress(0.3, 0, 0.1, 0.5, IbmCurve::ExpressiveEntrance);
        let b = stagger_progress(0.3, 2, 0.1, 0.5, IbmCurve::ExpressiveEntrance);
        assert!(a > b);
    }
}
