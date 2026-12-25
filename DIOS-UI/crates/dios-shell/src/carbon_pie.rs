//! Carbon-Pie / Eck-Fadenkreuz: corner-anchored geometric quick menu.

use dios_tokens::Palette;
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

#[derive(Debug, Clone, Default)]
pub struct CarbonPieState {
    pub open: bool,
    pub active_sector: Option<usize>,
}

pub fn render_carbon_pie(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    pie: &CarbonPieState,
    hits: &mut Vec<HitRegion>,
) {
    if !pie.open {
        return;
    }

    let area = metrics.content_area;
    canvas.fill_rect(area, pal.scrim);
    hits.push(HitRegion {
        rect: area,
        action: HitAction::ToggleCarbonPie,
    });

    let radius = (area.w.min(area.h) * 0.24).clamp(66.0, 108.0);
    let cx = (area.x + area.w - radius - 42.0).max(area.x + radius + 42.0);
    let cy = (area.y + area.h - radius - 34.0).max(area.y + radius + 34.0);

    let mut widget = CarbonPieWidget::new((cx, cy), radius, CarbonPieAction::LABELS);
    widget.active_index = pie.active_sector;
    widget.render(canvas, pal);

    for (i, action) in CarbonPieAction::ALL.iter().enumerate() {
        hits.push(HitRegion {
            rect: widget.sector_rect(i),
            action: HitAction::CarbonPieSelect(*action),
        });
    }
}
