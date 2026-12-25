//! Dynamic geometric Carbon rectangle touch pointer (`0px` corners, `1px` hairline)
//! that rotates around the finger/cursor and shatters into 4 corner shards on release.

use std::f32::consts::FRAC_PI_2;

use crate::spring::{Spring1D, SpringParams};

const SHARD_LIFETIME_SEC: f32 = 0.28;

/// Individual hairline corner shard emitted when the pointer is released.
#[derive(Debug, Clone, Copy)]
pub struct PointerShard {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub size: f32,
    pub alpha: f32,
}

/// Persistent touch-pointer state with continuous rotation and release burst.
#[derive(Debug, Clone)]
pub struct TouchPointerState {
    pub active: bool,
    pub pos: (f32, f32),
    pub angle_rad: f32,
    pub scale_spring: Spring1D,
    shards: Vec<(PointerShard, f32)>,
}

impl Default for TouchPointerState {
    fn default() -> Self {
        Self::new()
    }
}

impl TouchPointerState {
    pub fn new() -> Self {
        Self {
            active: false,
            pos: (0.0, 0.0),
            angle_rad: 0.0,
            scale_spring: Spring1D::settled(0.0, SpringParams::SNAPPY),
            shards: Vec::with_capacity(8),
        }
    }

    pub fn on_down(&mut self, x: f32, y: f32) {
        self.active = true;
        self.pos = (x, y);
        self.scale_spring.set_target(1.0);
    }

    pub fn on_move(&mut self, x: f32, y: f32) {
        let dx = x - self.pos.0;
        let dy = y - self.pos.1;
        self.pos = (x, y);
        if self.active {
            self.angle_rad += (dx + dy) * 0.015;
        }
    }

    pub fn on_up(&mut self, x: f32, y: f32) {
        self.pos = (x, y);
        if self.active {
            self.active = false;
            self.scale_spring.set_target(0.0);
            for i in 0..4 {
                let a = self.angle_rad + i as f32 * FRAC_PI_2 + 0.785;
                self.shards.push((
                    PointerShard {
                        x,
                        y,
                        vx: a.cos() * 76.0,
                        vy: a.sin() * 76.0,
                        angle: a,
                        size: 9.0,
                        alpha: 1.0,
                    },
                    0.0,
                ));
            }
        }
    }

    pub fn tick(&mut self, dt_sec: f32) {
        let dt = dt_sec.clamp(0.0, 0.05);
        self.scale_spring.step(dt);
        if self.active {
            self.angle_rad += dt * 1.85;
        }
        for (shard, age) in &mut self.shards {
            *age += dt;
            shard.x += shard.vx * dt;
            shard.y += shard.vy * dt;
            shard.alpha = (1.0 - (*age / SHARD_LIFETIME_SEC)).clamp(0.0, 1.0);
            shard.size = (9.0 * (1.0 - (*age / SHARD_LIFETIME_SEC) * 0.45)).max(2.0);
        }
        self.shards.retain(|(_, age)| *age < SHARD_LIFETIME_SEC);
    }

    pub fn shards(&self) -> impl Iterator<Item = &PointerShard> {
        self.shards.iter().map(|(s, _)| s)
    }

    pub fn has_visuals(&self) -> bool {
        self.active || self.scale_spring.value > 0.04 || !self.shards.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_rotates_and_shatters_on_release() {
        let mut p = TouchPointerState::new();
        p.on_down(100.0, 200.0);
        assert!(p.active);
        let initial_angle = p.angle_rad;
        p.tick(0.05);
        p.on_move(112.0, 208.0);
        assert!(p.angle_rad > initial_angle);

        p.on_up(112.0, 208.0);
        assert!(!p.active);
        assert_eq!(p.shards().count(), 4);
        for _ in 0..30 {
            p.tick(0.02);
        }
        assert_eq!(p.shards().count(), 0);
    }
}
