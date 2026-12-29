//! Magnetische DIOS-Kante (Magnetic Edge Shelf): holds pinned text, screenshots,
//! or file tags on the right screen edge across app switches so they can be dropped into inputs.

use dios_motion::{M3Spring, Spring1D};
use dios_tokens::{FontFace, HAIRLINE_WIDTH, MotionMode, Palette, Rect, TypeScale};
use dios_widgets::{ButtonVariant, Canvas, CarbonButton, TextAlign};

use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

#[derive(Debug, Clone)]
pub struct MagneticClipItem {
    pub tag: String,
    pub payload: String,
}

#[derive(Debug, Clone)]
pub struct MagneticEdgeState {
    pub expanded: bool,
    pub items: Vec<MagneticClipItem>,
    pub open_spring: Spring1D,
}

impl Default for MagneticEdgeState {
    fn default() -> Self {
        Self {
            expanded: false,
            items: vec![
                MagneticClipItem {
                    tag: "TXT".to_string(),
                    payload: "DIOS-LAB-6E".to_string(),
                },
                MagneticClipItem {
                    tag: "IMG".to_string(),
                    payload: "screenshot_2155.png".to_string(),
                },
            ],
            open_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialFast.params()),
        }
    }
}

impl MagneticEdgeState {
    pub fn tick(&mut self, dt_sec: f32, mode: MotionMode) {
        let target = if self.expanded { 1.0 } else { 0.0 };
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
    pub fn pin(&mut self, tag: impl Into<String>, payload: impl Into<String>) {
        if self.items.len() >= 4 {
            self.items.pop();
        }
        self.items.insert(
            0,
            MagneticClipItem {
                tag: tag.into(),
                payload: payload.into(),
            },
        );
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.expanded = false;
    }
}

pub fn render_magnetic_edge(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    edge: &MagneticEdgeState,
    hits: &mut Vec<HitRegion>,
) {
    let area = metrics.content_area;
    let tab_w = 22.0;
    let tab_h = 72.0;
    let tab_y = area.y + area.h * 0.42;
    let tab_rect = Rect::new(area.x + area.w - tab_w, tab_y, tab_w, tab_h);

    canvas.fill_rect(
        tab_rect,
        if edge.expanded {
            pal.interactive
        } else {
            pal.cell_surface
        },
    );
    canvas.stroke_rect(
        tab_rect,
        HAIRLINE_WIDTH,
        if edge.items.is_empty() {
            pal.border_strong
        } else {
            pal.signal_action
        },
    );
    let tab_label = if edge.items.is_empty() {
        "M".to_string()
    } else {
        format!("M{}", edge.items.len())
    };
    canvas.draw_text(
        tab_rect,
        tab_label,
        FontFace::PlexMonoRegular,
        10.0,
        if edge.expanded {
            pal.text_on_color
        } else {
            pal.text_primary
        },
        TextAlign::Center,
    );
    hits.push(HitRegion {
        rect: tab_rect,
        action: HitAction::ToggleMagneticEdge,
    });

    let t = if edge.expanded && edge.open_spring.value <= 0.001 && edge.open_spring.target <= 0.001
    {
        1.0
    } else {
        edge.open_spring.value.clamp(0.0, 1.1)
    };
    if !edge.expanded && t <= 0.02 {
        return;
    }

    let shelf_w = 200.0_f32.min(area.w - 36.0);
    let shelf_h = (68.0 + edge.items.len() as f32 * 44.0).clamp(112.0, 250.0);
    let shelf_x = tab_rect.x - shelf_w - 4.0 + (1.0 - t) * (shelf_w + 16.0);
    let shelf_y = (tab_y - 24.0).clamp(area.y + 8.0, area.y + area.h - shelf_h - 8.0);
    let shelf = Rect::new(shelf_x, shelf_y, shelf_w, shelf_h);
    let alpha = t.clamp(0.0, 1.0);

    canvas.fill_rect(shelf, pal.background.with_alpha_f32(alpha));
    canvas.stroke_rect(shelf, HAIRLINE_WIDTH, pal.divider.with_alpha_f32(alpha));
    hits.push(HitRegion {
        rect: shelf,
        action: HitAction::NoOp,
    });

    canvas.draw_text(
        Rect::new(shelf.x + 8.0, shelf.y + 6.0, shelf.w - 64.0, 20.0),
        "MAGNETIC EDGE",
        FontFace::PlexMonoRegular,
        10.0,
        pal.signal_action,
        TextAlign::Left,
    );
    let clr_rect = Rect::new(shelf.x + shelf.w - 54.0, shelf.y + 4.0, 48.0, 20.0);
    CarbonButton::new(clr_rect, "CLR", ButtonVariant::Ghost).render(canvas, pal);
    hits.push(HitRegion {
        rect: clr_rect,
        action: HitAction::MagneticClear,
    });

    let mut y = shelf.y + 30.0;
    if edge.items.is_empty() {
        canvas.draw_text(
            Rect::new(shelf.x + 8.0, y + 6.0, shelf.w - 16.0, 20.0),
            "SHELF EMPTY",
            FontFace::PlexMonoRegular,
            TypeScale::LABEL,
            pal.text_helper,
            TextAlign::Center,
        );
    } else {
        for (idx, item) in edge.items.iter().enumerate() {
            let row = Rect::new(shelf.x + 8.0, y, shelf.w - 16.0, 36.0);
            canvas.fill_rect(row, pal.layer_02);
            canvas.stroke_rect(row, HAIRLINE_WIDTH, pal.border_strong);
            canvas.draw_text(
                Rect::new(row.x + 6.0, row.y + 2.0, row.w - 52.0, 14.0),
                &item.tag,
                FontFace::PlexMonoRegular,
                10.0,
                pal.link_primary,
                TextAlign::Left,
            );
            canvas.draw_text(
                Rect::new(row.x + 6.0, row.y + 16.0, row.w - 52.0, 16.0),
                &item.payload,
                FontFace::PlexSansRegular,
                TypeScale::LABEL,
                pal.text_primary,
                TextAlign::Left,
            );
            let drop_r = Rect::new(row.x + row.w - 44.0, row.y + 6.0, 40.0, 24.0);
            CarbonButton::new(drop_r, "USE", ButtonVariant::Primary).render(canvas, pal);
            hits.push(HitRegion {
                rect: drop_r,
                action: HitAction::MagneticDropIndex(idx),
            });
            y += 42.0;
        }
    }

    let pin_r = Rect::new(
        shelf.x + 8.0,
        shelf.y + shelf.h - 32.0,
        shelf.w - 16.0,
        24.0,
    );
    CarbonButton::new(pin_r, "+ PIN CURRENT CONTEXT", ButtonVariant::Secondary).render(canvas, pal);
    hits.push(HitRegion {
        rect: pin_r,
        action: HitAction::MagneticPinSample,
    });
}
