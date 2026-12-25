//! AURA-inspired motion physics, IBM cubic-bézier curves, tile-deconstruction,
//! and procedural WGSL kinetic background engine for DIOS.

pub mod aura_bg;
pub mod curves;
pub mod deconstruct;
pub mod pointer;
pub mod spring;
pub mod wireframe;

pub use aura_bg::{AURA_BG_WGSL, AuraBgState, AuraBgUniforms, AuraChapter, AuraImpulse};
pub use curves::{IbmCurve, TouchPulse, Tween, cubic_bezier, stagger_progress};
pub use deconstruct::{TileDeconstructor, TileTransform, TransitionPhase};
pub use pointer::{PointerShard, TouchPointerState};
pub use spring::{M3Spring, Spring1D, Spring2D, SpringParams};
pub use wireframe::WireframeLaunchState;
