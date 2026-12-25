//! IBM Carbon v11 widgets: 0px corners, flush AURA grid cells, 1px dividers, 3px left accent rails.

use std::f32::consts::TAU;

use dios_motion::TileTransform;
use dios_tokens::{
    ACCENT_RAIL_W, FontFace, GRID_UNIT, HAIRLINE_WIDTH, Palette, Rect, Rgba, TypeScale,
};

use crate::canvas::{Canvas, TextAlign};
use crate::icons::{CarbonIcon, draw_icon};

/// Flush AURA-style IBM Carbon Tile container (`#202020` opaque cell, `1px` `#333333` divider,
/// `3px` left vertical accent bar, `IBM Plex Mono` eyebrow + optional normal-case title + 32x32 icon).
#[derive(Debug, Clone)]
pub struct CarbonTile<'a> {
    pub rect: Rect,
    pub eyebrow: &'a str,
    pub title: Option<&'a str>,
    pub subtitle: Option<&'a str>,
    pub transform: TileTransform,
    pub top_accent: Option<Rgba>,
    pub left_accent: Option<Rgba>,
    pub icon: Option<(CarbonIcon, Rgba)>,
}

impl<'a> CarbonTile<'a> {
    pub fn new(rect: Rect, eyebrow: &'a str) -> Self {
        Self {
            rect,
            eyebrow,
            title: None,
            subtitle: None,
            transform: TileTransform::IDENTITY,
            top_accent: None,
            left_accent: None,
            icon: None,
        }
    }

    pub fn with_title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn with_subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }

    pub fn with_transform(mut self, transform: TileTransform) -> Self {
        self.transform = transform;
        self
    }

    pub fn with_top_accent(mut self, color: Rgba) -> Self {
        self.top_accent = Some(color);
        self
    }

    pub fn with_left_accent(mut self, color: Rgba) -> Self {
        self.left_accent = Some(color);
        self
    }

    pub fn with_icon(mut self, icon: CarbonIcon, color: Rgba) -> Self {
        self.icon = Some((icon, color));
        self
    }

    /// Render the flush tile shell and return the inner content `Rect`.
    pub fn render(&self, canvas: &mut Canvas, pal: &Palette) -> Rect {
        canvas.set_tile_transform(self.rect.center(), self.transform);
        canvas.fill_rect(self.rect, pal.cell_surface);
        canvas.stroke_rect(self.rect, HAIRLINE_WIDTH, pal.divider);

        if let Some(accent) = self.top_accent {
            canvas.fill_rect(
                Rect::new(self.rect.x, self.rect.y, self.rect.w, 2.0),
                accent,
            );
        }
        if let Some(accent) = self.left_accent {
            canvas.fill_rect(
                Rect::new(self.rect.x, self.rect.y, ACCENT_RAIL_W, self.rect.h),
                accent,
            );
        }

        let left_pad = if self.left_accent.is_some() {
            GRID_UNIT * 1.75
        } else {
            GRID_UNIT * 1.5
        };
        let pad = GRID_UNIT * 1.5;
        let header_h = if self.title.is_some() {
            GRID_UNIT * 5.5
        } else {
            GRID_UNIT * 3.5
        };
        let icon_reserve = if self.icon.is_some() { 26.0 } else { 0.0 };

        canvas.draw_text(
            Rect::new(
                self.rect.x + left_pad,
                self.rect.y + 6.0,
                (self.rect.w - left_pad - pad - icon_reserve).max(0.0),
                16.0,
            ),
            self.eyebrow,
            FontFace::PlexMonoRegular,
            TypeScale::EYEBROW,
            pal.text_helper,
            TextAlign::Left,
        );

        if let Some(title) = self.title {
            canvas.draw_text(
                Rect::new(
                    self.rect.x + left_pad,
                    self.rect.y + 22.0,
                    (self.rect.w - left_pad - pad - icon_reserve).max(0.0),
                    20.0,
                ),
                title,
                FontFace::PlexSansMedium,
                TypeScale::HEADING_MD,
                pal.text_primary,
                TextAlign::Left,
            );
        }

        if let Some((icon, color)) = self.icon {
            draw_icon(
                canvas,
                icon,
                self.rect.x + self.rect.w - pad - 18.0,
                self.rect.y + 6.0,
                18.0,
                color,
            );
        } else if let Some(sub) = self.subtitle {
            canvas.draw_text(
                Rect::new(
                    self.rect.x + left_pad,
                    self.rect.y + 6.0,
                    (self.rect.w - left_pad - pad).max(0.0),
                    16.0,
                ),
                sub,
                FontFace::PlexMonoRegular,
                TypeScale::EYEBROW,
                pal.text_helper,
                TextAlign::Right,
            );
        }

        let sep_y = self.rect.y + header_h;
        canvas.stroke_line(
            self.rect.x,
            sep_y,
            self.rect.x + self.rect.w,
            sep_y,
            HAIRLINE_WIDTH,
            pal.divider,
        );

        Rect::new(
            self.rect.x + left_pad,
            sep_y + GRID_UNIT,
            (self.rect.w - left_pad - pad).max(0.0),
            (self.rect.h - header_h - pad).max(0.0),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
    Signal,
}

#[derive(Debug, Clone)]
pub struct CarbonButton<'a> {
    pub rect: Rect,
    pub label: &'a str,
    pub variant: ButtonVariant,
    pub hovered: bool,
    pub active: bool,
    pub icon: Option<CarbonIcon>,
}

impl<'a> CarbonButton<'a> {
    pub fn new(rect: Rect, label: &'a str, variant: ButtonVariant) -> Self {
        Self {
            rect,
            label,
            variant,
            hovered: false,
            active: false,
            icon: None,
        }
    }

    pub fn with_icon(mut self, icon: CarbonIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn hit_test(&self, px: f32, py: f32) -> bool {
        self.rect.contains(px, py)
    }

    pub fn render(&self, canvas: &mut Canvas, pal: &Palette) {
        let (bg, fg, border) = match self.variant {
            ButtonVariant::Primary => (
                if self.hovered || self.active {
                    pal.interactive_hover
                } else {
                    pal.interactive
                },
                pal.text_on_color,
                pal.interactive,
            ),
            ButtonVariant::Secondary => (
                if self.hovered || self.active {
                    pal.layer_hover
                } else {
                    pal.cell_surface
                },
                pal.text_primary,
                pal.divider,
            ),
            ButtonVariant::Ghost => (
                if self.hovered || self.active {
                    pal.layer_hover
                } else {
                    pal.background.with_alpha(0)
                },
                pal.link_primary,
                pal.divider,
            ),
            ButtonVariant::Danger => (pal.accent_danger, pal.text_on_color, pal.accent_danger),
            ButtonVariant::Signal => (pal.signal_action, pal.text_on_color, pal.signal_action),
        };

        if bg.a > 0 {
            canvas.fill_rect(self.rect, bg);
        }
        canvas.stroke_rect(self.rect, HAIRLINE_WIDTH, border);
        if let Some(icon) = self.icon {
            let text_r = Rect::new(
                self.rect.x + GRID_UNIT * 1.25,
                self.rect.y,
                (self.rect.w - GRID_UNIT * 4.5).max(0.0),
                self.rect.h,
            );
            canvas.draw_text(
                text_r,
                self.label,
                FontFace::PlexSansMedium,
                TypeScale::BODY,
                fg,
                TextAlign::Left,
            );
            let icon_sz = 16.0_f32.min(self.rect.h - 8.0).max(12.0);
            draw_icon(
                canvas,
                icon,
                self.rect.x + self.rect.w - icon_sz - GRID_UNIT * 1.25,
                self.rect.y + (self.rect.h - icon_sz) * 0.5,
                icon_sz,
                fg,
            );
        } else {
            canvas.draw_text(
                self.rect.inset(4.0),
                self.label,
                FontFace::PlexSansMedium,
                TypeScale::BODY,
                fg,
                TextAlign::Center,
            );
        }
    }
}

/// Flush AURA toggle row: `#262626` active / `#202020` inactive (100% opaque), `1px` `#333333` divider,
/// `3px` left accent bar when checked, normal-case `IBM Plex Sans` label, and a crisp flat Carbon switch.
#[derive(Debug, Clone)]
pub struct CarbonToggle<'a> {
    pub rect: Rect,
    pub label: &'a str,
    pub subtitle: Option<&'a str>,
    pub checked: bool,
    pub accent: Option<Rgba>,
}

impl<'a> CarbonToggle<'a> {
    pub fn new(rect: Rect, label: &'a str, checked: bool) -> Self {
        Self {
            rect,
            label,
            subtitle: None,
            checked,
            accent: None,
        }
    }

    pub fn with_subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }

    pub fn with_accent(mut self, color: Rgba) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn hit_test(&self, px: f32, py: f32) -> bool {
        self.rect.contains(px, py)
    }

    pub fn render(&self, canvas: &mut Canvas, pal: &Palette) {
        let accent = self.accent.unwrap_or(pal.accent_active);
        canvas.fill_rect(
            self.rect,
            if self.checked {
                pal.layer_01
            } else {
                pal.cell_surface
            },
        );
        canvas.stroke_rect(self.rect, HAIRLINE_WIDTH, pal.divider);
        if self.checked {
            canvas.fill_rect(
                Rect::new(self.rect.x, self.rect.y, ACCENT_RAIL_W, self.rect.h),
                accent,
            );
        }

        let text_x = self.rect.x + 12.0;
        let switch_w = 34.0;
        let switch_h = 16.0;
        let switch_x = self.rect.x + self.rect.w - switch_w - 12.0;
        let text_w = (switch_x - text_x - 8.0).max(0.0);

        if let Some(sub) = self.subtitle {
            canvas.draw_text(
                Rect::new(text_x, self.rect.y + 4.0, text_w, self.rect.h * 0.5),
                self.label,
                FontFace::PlexSansMedium,
                TypeScale::BODY,
                pal.text_primary,
                TextAlign::Left,
            );
            canvas.draw_text(
                Rect::new(
                    text_x,
                    self.rect.y + self.rect.h * 0.52,
                    text_w,
                    self.rect.h * 0.42,
                ),
                sub,
                FontFace::PlexMonoRegular,
                TypeScale::EYEBROW,
                pal.text_helper,
                TextAlign::Left,
            );
        } else {
            canvas.draw_text(
                Rect::new(text_x, self.rect.y, text_w, self.rect.h),
                self.label,
                FontFace::PlexSansRegular,
                TypeScale::BODY,
                pal.text_primary,
                TextAlign::Left,
            );
        }

        // Flat 0px IBM Carbon switch (zero nested boxes or ASCII brackets)
        let sw_rect = Rect::new(
            switch_x,
            self.rect.y + (self.rect.h - switch_h) * 0.5,
            switch_w,
            switch_h,
        );
        canvas.fill_rect(sw_rect, if self.checked { accent } else { pal.layer_02 });
        let knob_sz = switch_h - 4.0;
        let knob_x = if self.checked {
            sw_rect.x + sw_rect.w - knob_sz - 2.0
        } else {
            sw_rect.x + 2.0
        };
        canvas.fill_rect(
            Rect::new(knob_x, sw_rect.y + 2.0, knob_sz, knob_sz),
            pal.text_on_color,
        );
    }
}

#[derive(Debug, Clone)]
pub struct CarbonSlider<'a> {
    pub rect: Rect,
    pub label: &'a str,
    /// Normalized value `[0.0, 1.0]`.
    pub value: f32,
}

impl<'a> CarbonSlider<'a> {
    pub fn new(rect: Rect, label: &'a str, value: f32) -> Self {
        Self {
            rect,
            label,
            value: value.clamp(0.0, 1.0),
        }
    }

    pub fn hit_test_value(&self, px: f32, py: f32) -> Option<f32> {
        if !self.rect.contains(px, py) {
            return None;
        }
        let track_x = self.rect.x;
        let track_w = self.rect.w.max(1.0);
        Some(((px - track_x) / track_w).clamp(0.0, 1.0))
    }

    pub fn render(&self, canvas: &mut Canvas, pal: &Palette) {
        let label_h = 18.0;
        canvas.draw_text(
            Rect::new(self.rect.x, self.rect.y, self.rect.w * 0.7, label_h),
            self.label,
            FontFace::PlexSansRegular,
            TypeScale::LABEL,
            pal.text_secondary,
            TextAlign::Left,
        );
        let pct = format!("{:>3}%", (self.value * 100.0).round() as u32);
        canvas.draw_text(
            Rect::new(
                self.rect.x + self.rect.w * 0.7,
                self.rect.y,
                self.rect.w * 0.3,
                label_h,
            ),
            pct,
            FontFace::PlexMonoRegular,
            TypeScale::LABEL,
            pal.text_primary,
            TextAlign::Right,
        );

        let track_y = self.rect.y + label_h + 10.0;
        let track_h = 4.0;
        let track_rect = Rect::new(self.rect.x, track_y, self.rect.w, track_h);
        canvas.fill_rect(track_rect, pal.layer_02);
        canvas.fill_rect(
            Rect::new(
                self.rect.x,
                track_y,
                self.rect.w * self.value.clamp(0.0, 1.0),
                track_h,
            ),
            pal.interactive,
        );

        let thumb_s = 14.0;
        let thumb_x = (self.rect.x + self.rect.w * self.value - thumb_s * 0.5).clamp(
            self.rect.x,
            (self.rect.x + self.rect.w - thumb_s).max(self.rect.x),
        );
        canvas.fill_rect(
            Rect::new(
                thumb_x,
                track_y - (thumb_s - track_h) * 0.5,
                thumb_s,
                thumb_s,
            ),
            pal.text_primary,
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagVariant {
    Blue,
    Green,
    Warning,
    Danger,
    Signal,
    Gray,
}

/// Flat IBM Carbon mono micro-badge (zero nested border).
#[derive(Debug, Clone)]
pub struct CarbonTag<'a> {
    pub rect: Rect,
    pub text: &'a str,
    pub variant: TagVariant,
}

impl<'a> CarbonTag<'a> {
    pub fn new(rect: Rect, text: &'a str, variant: TagVariant) -> Self {
        Self {
            rect,
            text,
            variant,
        }
    }

    pub fn render(&self, canvas: &mut Canvas, pal: &Palette) {
        let (bg, fg) = match self.variant {
            TagVariant::Blue => (pal.tag_blue_bg, pal.tag_blue_fg),
            TagVariant::Green => (pal.tag_green_bg, pal.tag_green_fg),
            TagVariant::Warning => (pal.support_warning, pal.shell_header),
            TagVariant::Danger => (pal.accent_danger, pal.text_on_color),
            TagVariant::Signal => (pal.signal_action, pal.text_on_color),
            TagVariant::Gray => (pal.tag_gray_bg, pal.tag_gray_fg),
        };
        canvas.fill_rect(self.rect, bg);
        canvas.draw_text(
            self.rect,
            self.text,
            FontFace::PlexMonoRegular,
            TypeScale::BADGE,
            fg,
            TextAlign::Center,
        );
    }
}

/// Flush AURA key-value row with `1px` bottom divider, normal-case `IBM Plex Sans` label, `IBM Plex Mono` value.
#[derive(Debug, Clone)]
pub struct CarbonListRow<'a> {
    pub rect: Rect,
    pub label: &'a str,
    pub value: &'a str,
}

impl<'a> CarbonListRow<'a> {
    pub fn new(rect: Rect, label: &'a str, value: &'a str) -> Self {
        Self { rect, label, value }
    }

    pub fn render(&self, canvas: &mut Canvas, pal: &Palette) {
        canvas.draw_text(
            Rect::new(self.rect.x, self.rect.y, self.rect.w * 0.55, self.rect.h),
            self.label,
            FontFace::PlexSansRegular,
            TypeScale::BODY,
            pal.text_secondary,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(
                self.rect.x + self.rect.w * 0.55,
                self.rect.y,
                self.rect.w * 0.45,
                self.rect.h,
            ),
            self.value,
            FontFace::PlexMonoRegular,
            TypeScale::LABEL,
            pal.text_primary,
            TextAlign::Right,
        );
        canvas.stroke_line(
            self.rect.x,
            self.rect.y + self.rect.h,
            self.rect.x + self.rect.w,
            self.rect.y + self.rect.h,
            HAIRLINE_WIDTH,
            pal.divider,
        );
    }
}

/// Target node around a `DotRadialMenu`.
#[derive(Debug, Clone)]
pub struct DotRadialTarget {
    pub id: &'static str,
    pub label: &'static str,
}

/// Interactive orbital dot-radial menu (used in Quick Actions).
#[derive(Debug, Clone)]
pub struct DotRadialMenu {
    pub center: (f32, f32),
    pub radius: f32,
    pub targets: Vec<DotRadialTarget>,
    pub active_index: Option<usize>,
}

impl DotRadialMenu {
    pub fn new(center: (f32, f32), radius: f32, targets: Vec<DotRadialTarget>) -> Self {
        Self {
            center,
            radius,
            targets,
            active_index: None,
        }
    }

    pub fn target_position(&self, index: usize) -> (f32, f32) {
        let count = self.targets.len().max(1);
        let angle = -std::f32::consts::FRAC_PI_2 + (index as f32 / count as f32) * TAU;
        (
            self.center.0 + angle.cos() * self.radius,
            self.center.1 + angle.sin() * self.radius,
        )
    }

    pub fn hit_test(&self, px: f32, py: f32) -> Option<usize> {
        let hit_r = 22.0;
        for i in 0..self.targets.len() {
            let (tx, ty) = self.target_position(i);
            let dx = px - tx;
            let dy = py - ty;
            if dx * dx + dy * dy <= hit_r * hit_r {
                return Some(i);
            }
        }
        None
    }

    pub fn render(&self, canvas: &mut Canvas, pal: &Palette) {
        canvas.stroke_circle(
            self.center.0,
            self.center.1,
            self.radius,
            HAIRLINE_WIDTH,
            pal.border_strong,
        );
        canvas.fill_circle(self.center.0, self.center.1, 10.0, pal.interactive);
        canvas.stroke_circle(
            self.center.0,
            self.center.1,
            16.0,
            HAIRLINE_WIDTH,
            pal.border_strong,
        );

        for (i, target) in self.targets.iter().enumerate() {
            let (tx, ty) = self.target_position(i);
            let is_active = self.active_index == Some(i);
            let dot_col = if is_active {
                pal.interactive
            } else {
                pal.layer_02
            };
            canvas.fill_circle(tx, ty, 14.0, dot_col);
            canvas.stroke_circle(
                tx,
                ty,
                14.0,
                HAIRLINE_WIDTH,
                if is_active {
                    pal.text_primary
                } else {
                    pal.border_strong
                },
            );
            canvas.draw_text(
                Rect::new(tx - 24.0, ty + 16.0, 48.0, 16.0),
                target.label,
                FontFace::PlexMonoRegular,
                10.0,
                if is_active {
                    pal.text_primary
                } else {
                    pal.text_secondary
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
    fn button_and_slider_hit_testing() {
        let btn = CarbonButton::new(
            Rect::new(10.0, 20.0, 120.0, 40.0),
            "Test",
            ButtonVariant::Primary,
        );
        assert!(btn.hit_test(50.0, 35.0));
        assert!(!btn.hit_test(5.0, 35.0));

        let slider = CarbonSlider::new(Rect::new(100.0, 100.0, 200.0, 40.0), "Volume", 0.5);
        let v = slider.hit_test_value(200.0, 120.0).unwrap();
        assert!((v - 0.5).abs() < 1e-5);
        assert!(slider.hit_test_value(50.0, 120.0).is_none());
    }

    #[test]
    fn dot_radial_menu_hit_and_render() {
        let menu = DotRadialMenu::new(
            (200.0, 200.0),
            64.0,
            vec![
                DotRadialTarget {
                    id: "unlock",
                    label: "UNL",
                },
                DotRadialTarget {
                    id: "cam",
                    label: "CAM",
                },
                DotRadialTarget {
                    id: "torch",
                    label: "LIT",
                },
                DotRadialTarget {
                    id: "phone",
                    label: "TEL",
                },
            ],
        );
        let (x, y) = menu.target_position(1);
        assert_eq!(menu.hit_test(x, y), Some(1));

        let mut canvas = Canvas::new(400.0, 400.0);
        menu.render(&mut canvas, &ThemeId::Gray100.palette());
        assert!(!canvas.commands().is_empty());
    }
}
