//! Damped spring physics (1D & 2D) with clamped dt for stable 60/120 Hz animation.

/// Spring stiffness and damping coefficients.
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
}

/// 1D spring oscillator using semi-implicit Euler integration with sub-stepping.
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

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    pub fn snap(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    pub fn step(&mut self, dt_sec: f32) -> f32 {
        let dt = dt_sec.clamp(0.0, 0.05);
        if dt <= 0.0 || self.is_settled() {
            return self.value;
        }
        // Sub-step at <= 1/120s for numerical stability across 60/120 Hz.
        let substeps = ((dt / (1.0 / 120.0)).ceil() as usize).clamp(1, 8);
        let h = dt / substeps as f32;
        for _ in 0..substeps {
            let accel = -self.params.stiffness * (self.value - self.target)
                - self.params.damping * self.velocity;
            self.velocity += accel * h;
            self.value += self.velocity * h;
        }
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
        }
        self.value
    }

    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() < 0.0005 && self.velocity.abs() < 0.002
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
}
