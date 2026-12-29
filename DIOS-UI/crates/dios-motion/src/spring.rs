//! Damped spring physics (1D & 2D) with exact closed-form harmonic oscillator integration
//! and all 12 official Android 17 Material 3 / Material 3 Expressive spring presets.

use dios_tokens::MotionMode;

/// Spring stiffness and raw damping coefficient `c = 2.0 * damping_ratio * sqrt(stiffness)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringParams {
    pub stiffness: f32,
    pub damping: f32,
}

impl SpringParams {
    /// Critically damped, snappy IBM Productive spring (zero overshoot) for toggles, panels & settings.
    pub const PRODUCTIVE: Self = Self {
        stiffness: 540.0,
        damping: 47.0,
    };
    pub const SNAPPY: Self = Self {
        stiffness: 420.0,
        damping: 34.0,
    };
    /// IBM Expressive spring for screen transitions and spatial choreography.
    pub const EXPRESSIVE: Self = Self {
        stiffness: 260.0,
        damping: 22.0,
    };
    pub const GENTLE: Self = Self {
        stiffness: 160.0,
        damping: 20.0,
    };

    // Official Android 17 Material 3 Standard & Expressive Spring Presets
    // (`01-design-tokens-spec.toml` `[motion.*]`, `c = 2 * zeta * sqrt(k)`).
    pub const M3_STANDARD_SPATIAL_FAST: Self = Self::from_stiffness_damping_ratio(1400.0, 0.9);
    pub const M3_STANDARD_SPATIAL_DEFAULT: Self = Self::from_stiffness_damping_ratio(700.0, 0.9);
    pub const M3_STANDARD_SPATIAL_SLOW: Self = Self::from_stiffness_damping_ratio(300.0, 0.9);

    pub const M3_STANDARD_EFFECTS_FAST: Self = Self::from_stiffness_damping_ratio(3800.0, 1.0);
    pub const M3_STANDARD_EFFECTS_DEFAULT: Self = Self::from_stiffness_damping_ratio(1600.0, 1.0);
    pub const M3_STANDARD_EFFECTS_SLOW: Self = Self::from_stiffness_damping_ratio(800.0, 1.0);

    pub const M3_EXPRESSIVE_SPATIAL_FAST: Self = Self::from_stiffness_damping_ratio(800.0, 0.6);
    pub const M3_EXPRESSIVE_SPATIAL_DEFAULT: Self = Self::from_stiffness_damping_ratio(380.0, 0.8);
    pub const M3_EXPRESSIVE_SPATIAL_SLOW: Self = Self::from_stiffness_damping_ratio(200.0, 0.8);

    pub const M3_EXPRESSIVE_EFFECTS_FAST: Self = Self::from_stiffness_damping_ratio(3800.0, 1.0);
    pub const M3_EXPRESSIVE_EFFECTS_DEFAULT: Self = Self::from_stiffness_damping_ratio(1600.0, 1.0);
    pub const M3_EXPRESSIVE_EFFECTS_SLOW: Self = Self::from_stiffness_damping_ratio(800.0, 1.0);

    /// Construct from Android/M3 `stiffness` and dimensionless `damping_ratio` (`zeta`).
    pub const fn from_stiffness_damping_ratio(stiffness: f32, damping_ratio: f32) -> Self {
        let k = if stiffness > 0.0 { stiffness } else { 1.0 };
        let zeta = if damping_ratio > 0.0 {
            damping_ratio
        } else {
            0.0
        };
        Self {
            stiffness: k,
            damping: 2.0 * zeta * const_sqrt_f32(k),
        }
    }

    /// Dimensionless damping ratio `zeta = c / (2 * sqrt(k))`.
    pub fn damping_ratio(self) -> f32 {
        let k = self.stiffness.max(1e-6);
        self.damping / (2.0 * k.sqrt())
    }

    /// Critically-damped variant preserving stiffness with zero overshoot.
    pub fn critically_damped(self) -> Self {
        Self::from_stiffness_damping_ratio(self.stiffness, 1.0)
    }
}

/// Const-friendly Newton-Raphson sqrt for `const` M3 spring preset initialization.
const fn const_sqrt_f32(x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let mut g = x * 0.5;
    if g < 1.0 {
        g = 1.0;
    }
    let mut i = 0;
    while i < 16 {
        g = 0.5 * (g + x / g);
        i += 1;
    }
    g
}

/// All 12 official Android 17 Material 3 / Material 3 Expressive spring presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum M3Spring {
    StandardSpatialFast,
    StandardSpatialDefault,
    StandardSpatialSlow,
    StandardEffectsFast,
    StandardEffectsDefault,
    StandardEffectsSlow,
    ExpressiveSpatialFast,
    ExpressiveSpatialDefault,
    ExpressiveSpatialSlow,
    ExpressiveEffectsFast,
    ExpressiveEffectsDefault,
    ExpressiveEffectsSlow,
}

impl M3Spring {
    pub const ALL: [Self; 12] = [
        Self::StandardSpatialFast,
        Self::StandardSpatialDefault,
        Self::StandardSpatialSlow,
        Self::StandardEffectsFast,
        Self::StandardEffectsDefault,
        Self::StandardEffectsSlow,
        Self::ExpressiveSpatialFast,
        Self::ExpressiveSpatialDefault,
        Self::ExpressiveSpatialSlow,
        Self::ExpressiveEffectsFast,
        Self::ExpressiveEffectsDefault,
        Self::ExpressiveEffectsSlow,
    ];

    pub const fn stiffness(self) -> f32 {
        match self {
            Self::StandardSpatialFast => 1400.0,
            Self::StandardSpatialDefault => 700.0,
            Self::StandardSpatialSlow => 300.0,
            Self::StandardEffectsFast | Self::ExpressiveEffectsFast => 3800.0,
            Self::StandardEffectsDefault | Self::ExpressiveEffectsDefault => 1600.0,
            Self::StandardEffectsSlow | Self::ExpressiveEffectsSlow => 800.0,
            Self::ExpressiveSpatialFast => 800.0,
            Self::ExpressiveSpatialDefault => 380.0,
            Self::ExpressiveSpatialSlow => 200.0,
        }
    }

    pub const fn damping_ratio(self) -> f32 {
        match self {
            Self::StandardSpatialFast
            | Self::StandardSpatialDefault
            | Self::StandardSpatialSlow => 0.9,
            Self::StandardEffectsFast
            | Self::StandardEffectsDefault
            | Self::StandardEffectsSlow
            | Self::ExpressiveEffectsFast
            | Self::ExpressiveEffectsDefault
            | Self::ExpressiveEffectsSlow => 1.0,
            Self::ExpressiveSpatialFast => 0.6,
            Self::ExpressiveSpatialDefault | Self::ExpressiveSpatialSlow => 0.8,
        }
    }

    pub const fn params(self) -> SpringParams {
        SpringParams::from_stiffness_damping_ratio(self.stiffness(), self.damping_ratio())
    }

    /// Resolve spring parameters honoring `MotionMode::Reduced` (no overshoot).
    pub const fn resolve(self, mode: MotionMode) -> SpringParams {
        match mode {
            MotionMode::Expressive => self.params(),
            MotionMode::Reduced => {
                SpringParams::from_stiffness_damping_ratio(self.stiffness(), 1.0)
            }
        }
    }
}

/// Exact analytical step for a damped harmonic oscillator `x'' + 2*zeta*w0*x' + w0^2*x = 0`.
fn step_exact(
    displacement: f32,
    velocity: f32,
    stiffness: f32,
    damping: f32,
    dt: f32,
) -> (f32, f32) {
    let k = stiffness.max(1e-6) as f64;
    let c = damping.max(0.0) as f64;
    let w0 = k.sqrt();
    let zeta = c / (2.0 * w0);
    let x0 = displacement as f64;
    let v0 = velocity as f64;
    let t = dt as f64;

    let (x, v) = if (zeta - 1.0).abs() < 1e-4 {
        // Critically damped (exact zero overshoot for monotonic starts)
        let exp = (-w0 * t).exp();
        let b = v0 + w0 * x0;
        let x = (x0 + b * t) * exp;
        let v = (v0 - w0 * b * t) * exp;
        (x, v)
    } else if zeta < 1.0 {
        // Underdamped
        let wd = w0 * (1.0 - zeta * zeta).sqrt();
        let exp = (-zeta * w0 * t).exp();
        let cos = (wd * t).cos();
        let sin = (wd * t).sin();
        let b = (v0 + zeta * w0 * x0) / wd;
        let x = exp * (x0 * cos + b * sin);
        let v = exp * ((b * wd - zeta * w0 * x0) * cos - (x0 * wd + zeta * w0 * b) * sin);
        (x, v)
    } else {
        // Overdamped
        let root = (zeta * zeta - 1.0).sqrt();
        let r1 = -w0 * (zeta - root);
        let r2 = -w0 * (zeta + root);
        let c2 = (v0 - r1 * x0) / (r2 - r1);
        let c1 = x0 - c2;
        let e1 = (r1 * t).exp();
        let e2 = (r2 * t).exp();
        let x = c1 * e1 + c2 * e2;
        let v = c1 * r1 * e1 + c2 * r2 * e2;
        (x, v)
    };

    (x as f32, v as f32)
}

/// 1D spring oscillator using exact closed-form integration (unconditionally stable at 60/120 Hz).
#[derive(Debug, Clone, Copy)]
pub struct Spring1D {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
    pub params: SpringParams,
}

impl Spring1D {
    pub const fn settled(value: f32, params: SpringParams) -> Self {
        Self {
            value,
            velocity: 0.0,
            target: value,
            params,
        }
    }

    pub const fn settled_m3(value: f32, spring: M3Spring) -> Self {
        Self::settled(value, spring.params())
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    pub fn snap(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    pub fn step(&mut self, dt_sec: f32) -> f32 {
        self.step_with_params(dt_sec, self.params)
    }

    /// Advance spring while respecting `MotionMode::Reduced` (critically-damped, no overshoot).
    pub fn step_with_mode(&mut self, dt_sec: f32, mode: MotionMode) -> f32 {
        let params = match mode {
            MotionMode::Expressive => self.params,
            MotionMode::Reduced => self.params.critically_damped(),
        };
        self.step_with_params(dt_sec, params)
    }

    fn step_with_params(&mut self, dt_sec: f32, params: SpringParams) -> f32 {
        let dt = dt_sec.clamp(0.0, 0.05);
        if dt <= 0.0 || self.is_settled() {
            return self.value;
        }
        let disp = self.value - self.target;
        let (next_disp, next_vel) =
            step_exact(disp, self.velocity, params.stiffness, params.damping, dt);
        self.value = self.target + next_disp;
        self.velocity = next_vel;
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
        }
        self.value
    }

    pub fn is_settled(&self) -> bool {
        self.is_settled_with_eps(0.002, 0.01)
    }

    pub fn is_settled_with_eps(&self, pos_eps: f32, vel_eps: f32) -> bool {
        (self.value - self.target).abs() < pos_eps && self.velocity.abs() < vel_eps
    }
}

/// 2D spring oscillator for tile positions and orbital targets.
#[derive(Debug, Clone, Copy)]
pub struct Spring2D {
    pub x: Spring1D,
    pub y: Spring1D,
}

impl Spring2D {
    pub const fn settled(x: f32, y: f32, params: SpringParams) -> Self {
        Self {
            x: Spring1D::settled(x, params),
            y: Spring1D::settled(y, params),
        }
    }

    pub fn set_target(&mut self, tx: f32, ty: f32) {
        self.x.set_target(tx);
        self.y.set_target(ty);
    }

    pub fn step(&mut self, dt_sec: f32) -> (f32, f32) {
        (self.x.step(dt_sec), self.y.step(dt_sec))
    }

    pub fn is_settled(&self) -> bool {
        self.x.is_settled() && self.y.is_settled()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak_overshoot(params: SpringParams, dt: f32, steps: usize) -> f32 {
        let mut s = Spring1D::settled(0.0, params);
        s.set_target(1.0);
        let mut max_val = 0.0f32;
        for _ in 0..steps {
            let v = s.step(dt);
            max_val = max_val.max(v);
        }
        max_val - 1.0
    }

    #[test]
    fn spring_converges_to_target() {
        let mut s = Spring1D::settled(0.0, SpringParams::EXPRESSIVE);
        s.set_target(100.0);
        for _ in 0..180 {
            s.step(1.0 / 60.0);
        }
        assert!(s.is_settled());
        assert!((s.value - 100.0).abs() < 0.01);
    }

    #[test]
    fn all_12_m3_springs_match_spec_and_converge_at_60_and_120hz() {
        assert_eq!(M3Spring::ALL.len(), 12);
        for spring in M3Spring::ALL {
            let p = spring.params();
            assert!((p.stiffness - spring.stiffness()).abs() < 1e-4);
            assert!(
                (p.damping_ratio() - spring.damping_ratio()).abs() < 1e-4,
                "{spring:?} damping_ratio mismatch"
            );

            for (dt, steps) in [(1.0 / 60.0, 240), (1.0 / 120.0, 480)] {
                let mut s = Spring1D::settled_m3(0.0, spring);
                s.set_target(1.0);
                for _ in 0..steps {
                    s.step(dt);
                }
                assert!(s.is_settled(), "{spring:?} did not settle at dt={dt}");
                assert!((s.value - 1.0).abs() < 0.001);
            }
        }
    }

    #[test]
    fn m3_overshoot_ordering_and_effects_zero_overshoot() {
        let fast_expr = peak_overshoot(M3Spring::ExpressiveSpatialFast.params(), 1.0 / 120.0, 240);
        let def_expr = peak_overshoot(
            M3Spring::ExpressiveSpatialDefault.params(),
            1.0 / 120.0,
            240,
        );
        let def_std = peak_overshoot(M3Spring::StandardSpatialDefault.params(), 1.0 / 120.0, 240);
        assert!(
            fast_expr > def_expr,
            "expected fast_expr ({fast_expr}) > def_expr ({def_expr})"
        );
        assert!(
            def_expr > def_std,
            "expected def_expr ({def_expr}) > def_std ({def_std})"
        );
        assert!(
            def_std > 0.0,
            "expected standard spatial (zeta=0.9) to overshoot slightly"
        );

        for effects in [
            M3Spring::StandardEffectsFast,
            M3Spring::StandardEffectsDefault,
            M3Spring::StandardEffectsSlow,
            M3Spring::ExpressiveEffectsFast,
            M3Spring::ExpressiveEffectsDefault,
            M3Spring::ExpressiveEffectsSlow,
        ] {
            let mut s = Spring1D::settled_m3(0.0, effects);
            s.set_target(1.0);
            for _ in 0..240 {
                let v = s.step(1.0 / 120.0);
                assert!(v <= 1.00001, "{effects:?} must never overshoot (got {v})");
            }
        }
    }

    #[test]
    fn reduced_motion_eliminates_expressive_overshoot() {
        let mut s = Spring1D::settled_m3(0.0, M3Spring::ExpressiveSpatialFast);
        s.set_target(1.0);
        for _ in 0..240 {
            let v = s.step_with_mode(1.0 / 120.0, MotionMode::Reduced);
            assert!(v <= 1.00001, "Reduced motion must not overshoot (got {v})");
        }
        assert!(s.is_settled());
    }
}
