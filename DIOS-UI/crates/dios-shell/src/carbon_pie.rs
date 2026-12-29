//! Carbon-Pie / Eck-Fadenkreuz: corner-anchored geometric quick menu.

use dios_motion::{M3Spring, Spring1D};
use dios_tokens::{MotionMode, Palette};
use dios_widgets::{Canvas, CarbonPieWidget};

use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarbonPieAction {
    Screenshot,
    SplitScreen,
    RotateLock,
    Torch,
    MonoFocus,
    ToggleAod,
}

impl CarbonPieAction {
    pub const ALL: [CarbonPieAction; 6] = [
        CarbonPieAction::Screenshot,
        CarbonPieAction::SplitScreen,
        CarbonPieAction::RotateLock,
        CarbonPieAction::Torch,
        CarbonPieAction::MonoFocus,
        CarbonPieAction::ToggleAod,
    ];

    pub const LABELS: [&'static str; 6] = ["SHOT", "SPLIT", "ROT", "TORCH", "MONO", "AOD"];
}

#[derive(Debug, Clone)]
pub struct CarbonPieState {
    pub open: bool,
    pub active_sector: Option<usize>,
    pub open_spring: Spring1D,
}

impl Default for CarbonPieState {
    fn default() -> Self {
        Self {
            open: false,
            active_sector: None,
            open_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialFast.params()),
        }
    }
}

impl CarbonPieState {
    pub fn tick(&mut self, dt_sec: f32, mode: MotionMode) {
        let target = if self.open { 1.0 } else { 0.0 };
        self.open_spring.params = M3Spring::ExpressiveSpatialFast.resolve(mode);
        self.open_spring.set_target(target);
        if mode == MotionMode::Reduced {
            self.open_spring.snap(target);
        } else {
            self.open_spring.step_with_mode(dt_sec, mode);
        }
    }

    pub fn has_active_animations(&self) -> bool {
        !self.open_spring.is_settled()
    }
}

pub fn render_carbon_pie(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    pie: &CarbonPieState,
    hits: &mut Vec<HitRegion>,
) {
    let t = if pie.open && pie.open_spring.value <= 0.001 && pie.open_spring.target <= 0.001 {
        1.0
    } else {
        pie.open_spring.value.clamp(0.0, 1.15)
    };
    if !pie.open && t <= 0.02 {
        return;
    }
    let alpha = t.clamp(0.0, 1.0);

    let area = metrics.content_area;
    canvas.fill_rect(area, pal.scrim.with_alpha_f32(alpha));
    if pie.open {
        hits.push(HitRegion {
            rect: area,
            action: HitAction::ToggleCarbonPie,
        });
    }

    let base_r = (area.w.min(area.h) * 0.24).clamp(66.0, 108.0);
    let radius = base_r * (0.72 + 0.28 * t);
    let cx = (area.x + area.w - base_r - 42.0).max(area.x + base_r + 42.0);
    let cy = (area.y + area.h - base_r - 34.0).max(area.y + base_r + 34.0);

    let mut widget = CarbonPieWidget::new((cx, cy), radius, CarbonPieAction::LABELS);
    widget.active_index = pie.active_sector;
    widget.render(canvas, pal);

    if pie.open {
        for (i, action) in CarbonPieAction::ALL.iter().enumerate() {
            hits.push(HitRegion {
                rect: widget.sector_rect(i),
                action: HitAction::CarbonPieSelect(*action),
            });
        }
    }
}
