//! Dieter-Rams precision controls: NoniusScale (with Micro-Gear), InlineQuickTile, and CarbonPieWidget.

use std::f32::consts::TAU;

use dios_tokens::{
    ACCENT_RAIL_W, FontFace, HAIRLINE_WIDTH, Palette, Rect, Rgba, TypeScale, truncate_to_width,
};

use crate::canvas::{Canvas, TextAlign};
use crate::icons::{CarbonIcon, draw_icon};

/// Precision Nonius ruler scale: a 1px graduated scale gliding under a fixed needle.
/// Pulling the finger vertically away (>28dp) engages Micro-Gear (1% fine resolution).
#[derive(Debug, Clone)]
pub struct NoniusScale<'a> {
    pub rect: Rect,
    pub label: &'a str,
    pub value: f32,
    pub unit: &'a str,
    pub micro_gear: bool,
}

impl<'a> NoniusScale<'a> {
    pub fn new(rect: Rect, label: &'a str, value: f32) -> Self {
        Self {
            rect,
            label,
            value: value.clamp(0.0, 1.0),
            unit: "%",
            micro_gear: false,
        }
    }

    pub fn with_micro_gear(mut self, micro_gear: bool) -> Self {
        self.micro_gear = micro_gear;
        self
    }

    pub fn with_unit(mut self, unit: &'a str) -> Self {
        self.unit = unit;
        self
    }

    /// Computes new normalized value `[0.0, 1.0]` and whether Micro-Gear is active
    /// given drag deltas `(dx, dy)` from the touch-down position.
    pub fn compute_drag_value(start_val: f32, dx: f32, dy: f32, width: f32) -> (f32, bool) {
        let micro = dy.abs() > 28.0;
        let gain = if micro { 0.25 } else { 1.0 };
        let delta = (dx / width.max(1.0)) * gain;
        ((start_val + delta).clamp(0.0, 1.0), micro)
    }

    pub fn render(&self, canvas: &mut Canvas, pal: &Palette) {
        let header_h = 18.0;
        canvas.draw_text(
            Rect::new(self.rect.x, self.rect.y, self.rect.w * 0.62, header_h),
            self.label,
            FontFace::PlexSansMedium,
            TypeScale::LABEL,
            pal.text_primary,
            TextAlign::Left,
        );

        let val_str = if self.micro_gear {
            format!(
                "MICRO {:>3}{}",
                (self.value * 100.0).round() as u32,
                self.unit
            )
        } else {
            format!("{:>3}{}", (self.value * 100.0).round() as u32, self.unit)
        };
        canvas.draw_text(
            Rect::new(
                self.rect.x + self.rect.w * 0.55,
                self.rect.y,
                self.rect.w * 0.45,
                header_h,
            ),
            val_str,
            FontFace::PlexMonoRegular,
            TypeScale::LABEL,
            if self.micro_gear {
                pal.signal_action
            } else {
                pal.text_secondary
            },
            TextAlign::Right,
        );

        let scale_y = self.rect.y + header_h + 4.0;
        let scale_h = (self.rect.h - header_h - 4.0).max(16.0);
        let scale_rect = Rect::new(self.rect.x, scale_y, self.rect.w, scale_h);
        canvas.fill_rect(scale_rect, pal.background);
        canvas.stroke_rect(
            scale_rect,
            HAIRLINE_WIDTH,
            if self.micro_gear {
                pal.signal_action
            } else {
                pal.divider
            },
        );

        let fill_w = scale_rect.w * self.value;
        canvas.fill_rect(
            Rect::new(scale_rect.x, scale_rect.y + scale_h - 3.0, fill_w, 3.0),
            pal.accent_active,
        );

        let tick_count = if self.micro_gear { 40 } else { 20 };
        let step_px = scale_rect.w / tick_count as f32;
        let center_x = scale_rect.x + scale_rect.w * 0.5;
        let shift_px = (0.5 - self.value) * scale_rect.w * 0.65;

        for i in 0..=tick_count {
            let tx = scale_rect.x + i as f32 * step_px + shift_px;
            if tx <= scale_rect.x + 2.0 || tx >= scale_rect.x + scale_rect.w - 2.0 {
                continue;
            }
            let is_major = i % 5 == 0;
            let tick_h = if is_major {
                scale_h * 0.52
            } else {
                scale_h * 0.28
            };
            canvas.stroke_line(
                tx,
                scale_rect.y + scale_h - tick_h,
                tx,
                scale_rect.y + scale_h,
                HAIRLINE_WIDTH,
                if is_major {
                    pal.text_secondary
                } else {
                    pal.divider
                },
            );
        }

        let needle_col = if self.micro_gear {
            pal.signal_action
        } else {
            pal.accent_active
        };
        canvas.stroke_line(
            center_x,
            scale_rect.y,
            center_x,
            scale_rect.y + scale_h,
            2.0,
            needle_col,
        );
    }
}

/// Flush AURA Quick-Settings tile: `#262626` active / `#202020` inactive (100% opaque),
/// `1px` `#333333` divider, `3px` left vertical accent bar (`#0F62FE` / `#24A148`),
/// 32x32 IBM Carbon vector icon, normal-case `IBM Plex Sans` title, and `IBM Plex Mono` subtitle.
#[derive(Debug, Clone)]
pub struct InlineQuickTile<'a> {
    pub rect: Rect,
    pub label: &'a str,
    pub subtitle: &'a str,
    pub active: bool,
    pub expanded: bool,
    pub icon: Option<CarbonIcon>,
    pub accent_color: Option<Rgba>,
}

impl<'a> InlineQuickTile<'a> {
    pub fn new(rect: Rect, label: &'a str, subtitle: &'a str, active: bool) -> Self {
        Self {
            rect,
            label,
            subtitle,
            active,
            expanded: false,
            icon: None,
            accent_color: None,
        }
    }

    pub fn with_expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn with_icon(mut self, icon: CarbonIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_accent_color(mut self, color: Rgba) -> Self {
        self.accent_color = Some(color);
        self
    }

    pub fn toggle_rect(&self) -> Rect {
        let expand_w = (self.rect.w * 0.24).clamp(28.0, 40.0);
        Rect::new(
            self.rect.x,
            self.rect.y,
            (self.rect.w - expand_w).max(0.0),
            self.rect.h,
        )
    }

    pub fn expand_rect(&self) -> Rect {
        let expand_w = (self.rect.w * 0.24).clamp(28.0, 40.0);
        Rect::new(
            self.rect.x + self.rect.w - expand_w,
            self.rect.y,
            expand_w,
            self.rect.h,
        )
    }

    pub fn render(&self, canvas: &mut Canvas, pal: &Palette) {
        let bg = if self.expanded || self.active {
            pal.layer_01
        } else {
            pal.cell_surface
        };
        canvas.fill_rect(self.rect, bg);
        canvas.stroke_rect(self.rect, HAIRLINE_WIDTH, pal.divider);

        let accent = self.accent_color.unwrap_or(pal.accent_active);
        if self.active || self.expanded {
            canvas.fill_rect(
                Rect::new(self.rect.x, self.rect.y, ACCENT_RAIL_W, self.rect.h),
                accent,
            );
        }

        let toggle_r = self.toggle_rect();
        let expand_r = self.expand_rect();
        let mut text_x = toggle_r.x + 10.0;

        if let Some(icon) = self.icon {
            let isz = 18.0;
            draw_icon(
                canvas,
                icon,
                text_x,
                toggle_r.y + (toggle_r.h - isz) * 0.5,
                isz,
                if self.active {
                    accent
                } else {
                    pal.text_secondary
                },
            );
            text_x += isz + 8.0;
        }

        let text_w = (toggle_r.x + toggle_r.w - text_x - 4.0).max(0.0);
        let fit_label = truncate_to_width(self.label, FontFace::PlexSansMedium, 13.0, text_w);
        let fit_sub = truncate_to_width(
            self.subtitle,
            FontFace::PlexMonoRegular,
            TypeScale::EYEBROW,
            text_w,
        );

        canvas.draw_text(
            Rect::new(text_x, toggle_r.y + 6.0, text_w, 16.0),
            fit_label,
            FontFace::PlexSansMedium,
            13.0,
            pal.text_primary,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(text_x, toggle_r.y + 24.0, text_w, 14.0),
            fit_sub,
            FontFace::PlexMonoRegular,
            TypeScale::EYEBROW,
            if self.active {
                pal.link_primary
            } else {
                pal.text_helper
            },
            TextAlign::Left,
        );

        canvas.stroke_line(
            expand_r.x,
            expand_r.y + 6.0,
            expand_r.x,
            expand_r.y + expand_r.h - 6.0,
            HAIRLINE_WIDTH,
            pal.divider,
        );
        let chev = if self.expanded {
            CarbonIcon::ChevronDown
        } else {
            CarbonIcon::ChevronRight
        };
        let csz = 14.0;
        draw_icon(
            canvas,
            chev,
            expand_r.x + (expand_r.w - csz) * 0.5,
            expand_r.y + (expand_r.h - csz) * 0.5,
            csz,
            if self.expanded {
                accent
            } else {
                pal.text_secondary
            },
        );
    }
}

/// Geometric 6-sector Carbon crosshair pie menu anchored near a corner.
#[derive(Debug, Clone)]
pub struct CarbonPieWidget {
    pub center: (f32, f32),
    pub radius: f32,
    pub labels: [&'static str; 6],
    pub active_index: Option<usize>,
}

impl CarbonPieWidget {
    pub fn new(center: (f32, f32), radius: f32, labels: [&'static str; 6]) -> Self {
        Self {
            center,
            radius,
            labels,
            active_index: None,
        }
    }

    pub fn sector_rect(&self, idx: usize) -> Rect {
        let angle = -std::f32::consts::FRAC_PI_2 + (idx as f32 / 6.0) * TAU;
        let sx = self.center.0 + angle.cos() * self.radius;
        let sy = self.center.1 + angle.sin() * self.radius;
        Rect::new(sx - 34.0, sy - 14.0, 68.0, 28.0)
    }

    pub fn hit_test(&self, px: f32, py: f32) -> Option<usize> {
        (0..6).find(|&i| self.sector_rect(i).contains(px, py))
    }

    pub fn render(&self, canvas: &mut Canvas, pal: &Palette) {
        canvas.stroke_circle(
            self.center.0,
            self.center.1,
            self.radius,
            HAIRLINE_WIDTH,
            pal.border_strong,
        );
        canvas.stroke_line(
            self.center.0 - self.radius,
            self.center.1,
            self.center.0 + self.radius,
            self.center.1,
            HAIRLINE_WIDTH,
            pal.divider,
        );
        canvas.stroke_line(
            self.center.0,
            self.center.1 - self.radius,
            self.center.0,
            self.center.1 + self.radius,
            HAIRLINE_WIDTH,
            pal.divider,
        );
        canvas.fill_rect(
            Rect::new(self.center.0 - 5.0, self.center.1 - 5.0, 10.0, 10.0),
            pal.accent_active,
        );

        for (i, label) in self.labels.iter().enumerate() {
            let r = self.sector_rect(i);
            let active = self.active_index == Some(i);
            canvas.fill_rect(
                r,
                if active {
                    pal.interactive
                } else {
                    pal.cell_surface
                },
            );
            canvas.stroke_rect(
                r,
                HAIRLINE_WIDTH,
                if active {
                    pal.accent_active
                } else {
                    pal.divider
                },
            );
            canvas.draw_text(
                r,
                *label,
                FontFace::PlexMonoRegular,
                10.0,
                if active {
                    pal.text_on_color
                } else {
                    pal.text_primary
                },
                TextAlign::Center,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dios_tokens::ThemeId;

    #[test]
    fn nonius_micro_gear_reduces_sensitivity_on_vertical_pull() {
        let (normal_val, normal_micro) = NoniusScale::compute_drag_value(0.5, 50.0, 4.0, 200.0);
        let (micro_val, is_micro) = NoniusScale::compute_drag_value(0.5, 50.0, 40.0, 200.0);
        assert!(!normal_micro);
        assert!(is_micro);
        assert!((normal_val - 0.75).abs() < 1e-4);
        assert!((micro_val - 0.5625).abs() < 1e-4);
    }

    #[test]
    fn inline_tile_split_hit_regions_do_not_overlap() {
        let tile = InlineQuickTile::new(Rect::new(10.0, 10.0, 160.0, 46.0), "Wi-Fi", "DIOS", true);
        let t = tile.toggle_rect();
        let e = tile.expand_rect();
        assert!(t.x + t.w <= e.x + 0.01);
        assert!(t.contains(20.0, 25.0));
        assert!(e.contains(155.0, 25.0));
    }

    #[test]
    fn carbon_pie_renders_and_hits_all_sectors() {
        let pie = CarbonPieWidget::new(
            (200.0, 200.0),
            76.0,
            ["SHOT", "SPLIT", "ROT", "TORCH", "MONO", "AOD"],
        );
        let mut canvas = Canvas::new(400.0, 400.0);
        pie.render(&mut canvas, &ThemeId::Gray100.palette());
        assert!(!canvas.commands().is_empty());
        for i in 0..6 {
            let (cx, cy) = pie.sector_rect(i).center();
            assert_eq!(pie.hit_test(cx, cy), Some(i));
        }
    }
}
