//! Stock Pixel Android 17 Launcher, App Drawer, Open Folder & Recents Overview (Stufe 1 parity).
//!
//! Modular layout mirroring `NexusLauncherRelease.apk` and `02/03/04/07_*.xml` bounds:
//! - `homescreen.rs`: At-a-Glance, Weather card, 4-col grid, Hotseat & QSB pill (zero blur)
//! - `drawer.rs`: `30dp` Dual-Kawase blur sheet, live filter, predicted row, 4-col grid & fast-scroll
//! - `folder.rs`: `34dp` Dual-Kawase blur popup (`208dp`+ adaptive width) & editable title footer
//! - `recents.rs`: `30dp` Dual-Kawase blur horizontal task carousel, chips & Screenshot/Select pills
//! - `icons.rs`: Adaptive circular icons (`TextureStore` + Pixel 17 vector fallbacks) & QSB widget

pub mod drawer;
pub mod folder;
pub mod homescreen;
pub mod icons;
pub mod recents;

use std::collections::HashMap;

use dios_motion::{M3Spring, Spring1D};
use dios_tokens::{M3ColorScheme, MotionMode, Rect, Rgba};
use dios_widgets::TextureId;

pub use drawer::render_app_drawer;
pub use folder::render_open_folder;
pub use homescreen::render_homescreen;
pub use recents::render_recents;

/// Runtime interaction & animation state for Homescreen, App Drawer, and Folders.
#[derive(Debug, Clone)]
pub struct LauncherState {
    pub page: usize,
    pub page_spring: Spring1D,
    pub page_dragging: bool,
    pub drawer_spring: Spring1D,
    pub drawer_dragging: bool,
    pub drawer_scroll_y: f32,
    pub drawer_scroll_vel: f32,
    pub drawer_overscroll: Spring1D,
    pub drawer_max_scroll: f32,
    pub fast_scroll_letter: Option<char>,
    pub fast_scroll_y: f32,
    pub open_folder_id: Option<String>,
    pub folder_open_spring: Spring1D,
    pub folder_origin_rect: Option<Rect>,
    pub folder_editing_title: bool,
    pub folder_title_draft: String,
    pub weather_reloading: bool,
    pub show_legacy_homescreen_widgets: bool,
    pub app_icon_textures: HashMap<String, TextureId>,
    pub snapshot_textures: HashMap<String, TextureId>,
}

impl Default for LauncherState {
    fn default() -> Self {
        Self {
            page: 0,
            page_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
            page_dragging: false,
            drawer_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
            drawer_dragging: false,
            drawer_scroll_y: 0.0,
            drawer_scroll_vel: 0.0,
            drawer_overscroll: Spring1D::settled(0.0, M3Spring::StandardSpatialDefault.params()),
            drawer_max_scroll: 0.0,
            fast_scroll_letter: None,
            fast_scroll_y: 0.0,
            open_folder_id: None,
            folder_open_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialFast.params()),
            folder_origin_rect: None,
            folder_editing_title: false,
            folder_title_draft: String::new(),
            weather_reloading: false,
            show_legacy_homescreen_widgets: false,
            app_icon_textures: HashMap::new(),
            snapshot_textures: HashMap::new(),
        }
    }
}

impl LauncherState {
    pub fn tick(&mut self, dt_sec: f32, mode: MotionMode) {
        if !self.page_dragging {
            self.page_spring.step_with_mode(dt_sec, mode);
        }
        if !self.drawer_dragging {
            self.drawer_spring.step_with_mode(dt_sec, mode);
        }
        self.drawer_overscroll.step_with_mode(dt_sec, mode);
        if self.drawer_scroll_vel.abs() > 1.0 {
            let next = self.drawer_scroll_y + self.drawer_scroll_vel * dt_sec;
            if next < 0.0 {
                self.drawer_scroll_y = 0.0;
                self.drawer_scroll_vel = 0.0;
            } else if next > self.drawer_max_scroll {
                self.drawer_scroll_y = self.drawer_max_scroll;
                self.drawer_scroll_vel = 0.0;
            } else {
                self.drawer_scroll_y = next;
                self.drawer_scroll_vel *= (1.0 - dt_sec * 8.0).clamp(0.0, 1.0);
            }
        } else {
            self.drawer_scroll_vel = 0.0;
        }
        self.folder_open_spring.step_with_mode(dt_sec, mode);
        if self.folder_open_spring.target <= 0.01 && self.folder_open_spring.value <= 0.01 {
            self.open_folder_id = None;
            self.folder_editing_title = false;
        }
    }

    pub fn drawer_fraction(&self) -> f32 {
        self.drawer_spring.value.clamp(0.0, 1.0)
    }

    pub fn set_drawer_fraction(&mut self, frac: f32, snap: bool, mode: MotionMode) {
        let clamped = frac.clamp(0.0, 1.0);
        self.drawer_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        if snap || mode == MotionMode::Reduced {
            self.drawer_spring.snap(clamped);
        } else {
            self.drawer_spring.set_target(clamped);
        }
    }

    /// Snaps a dragged drawer fraction open (`true`) or closed (`false`).
    pub fn finish_drawer_drag(&mut self, vel_dp_s: f32, mode: MotionMode) -> bool {
        self.drawer_dragging = false;
        let f = self.drawer_fraction();
        let open = if vel_dp_s < -320.0 {
            true
        } else if vel_dp_s > 320.0 {
            false
        } else {
            f >= 0.42
        };
        self.set_drawer_fraction(if open { 1.0 } else { 0.0 }, false, mode);
        open
    }

    pub fn set_page(&mut self, page: usize, mode: MotionMode) {
        let clamped = page.min(1);
        self.page = clamped;
        self.page_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        if mode == MotionMode::Reduced {
            self.page_spring.snap(clamped as f32);
        } else {
            self.page_spring.set_target(clamped as f32);
        }
    }

    pub fn open_folder(&mut self, id: String, origin: Rect, title: String, mode: MotionMode) {
        self.open_folder_id = Some(id);
        self.folder_origin_rect = Some(origin);
        self.folder_title_draft = title;
        self.folder_editing_title = false;
        self.folder_open_spring.params = M3Spring::ExpressiveSpatialFast.resolve(mode);
        if mode == MotionMode::Reduced {
            self.folder_open_spring.snap(1.0);
        } else {
            self.folder_open_spring.set_target(1.0);
        }
    }

    pub fn close_folder(&mut self, mode: MotionMode) {
        self.folder_editing_title = false;
        self.folder_open_spring.params = M3Spring::ExpressiveSpatialFast.resolve(mode);
        if mode == MotionMode::Reduced {
            self.folder_open_spring.snap(0.0);
            self.open_folder_id = None;
        } else {
            self.folder_open_spring.set_target(0.0);
        }
    }

    pub fn is_folder_open(&self) -> bool {
        self.open_folder_id.is_some() && self.folder_open_spring.target > 0.5
    }

    pub fn has_active_animations(&self) -> bool {
        self.page_dragging
            || self.drawer_dragging
            || !self.page_spring.is_settled()
            || !self.drawer_spring.is_settled()
            || !self.drawer_overscroll.is_settled()
            || !self.folder_open_spring.is_settled()
            || self.drawer_scroll_vel.abs() > 1.0
    }

    pub fn snap_all_springs(&mut self) {
        self.page_spring.snap(self.page_spring.target);
        self.drawer_spring.snap(self.drawer_spring.target);
        self.drawer_overscroll.snap(0.0);
        self.folder_open_spring.snap(self.folder_open_spring.target);
        if self.folder_open_spring.value <= 0.01 {
            self.open_folder_id = None;
        }
    }
}

/// Runtime state for the horizontal Pixel 17 Recents / Overview carousel.
#[derive(Debug, Clone)]
pub struct RecentsState {
    pub scroll_spring: Spring1D,
    pub open_spring: Spring1D,
    pub drag_frac: f32,
    pub dragging_open: bool,
    pub selected_index: usize,
    pub split_primary: Option<String>,
    pub dragging_x: bool,
    pub dismiss_index: Option<usize>,
    pub dismiss_offset_y: f32,
    pub dismiss_spring: Spring1D,
    pub select_mode: bool,
    pub card_stride: f32,
}

impl Default for RecentsState {
    fn default() -> Self {
        Self {
            scroll_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
            open_spring: Spring1D::settled(1.0, M3Spring::ExpressiveSpatialDefault.params()),
            drag_frac: 1.0,
            dragging_open: false,
            selected_index: 0,
            split_primary: None,
            dragging_x: false,
            dismiss_index: None,
            dismiss_offset_y: 0.0,
            dismiss_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialFast.params()),
            select_mode: false,
            card_stride: 295.6,
        }
    }
}

impl RecentsState {
    pub fn tick(&mut self, dt_sec: f32) {
        self.tick_with_mode(dt_sec, MotionMode::Expressive);
    }

    pub fn tick_with_mode(&mut self, dt_sec: f32, mode: MotionMode) {
        if !self.dragging_x {
            self.scroll_spring.step_with_mode(dt_sec, mode);
        }
        if !self.dragging_open {
            self.open_spring.step_with_mode(dt_sec, mode);
        }
        if self.dismiss_index.is_some() {
            self.dismiss_spring.step_with_mode(dt_sec, mode);
            self.dismiss_offset_y = self.dismiss_spring.value;
            if self.dismiss_spring.target.abs() < 0.01 && self.dismiss_spring.is_settled() {
                self.dismiss_index = None;
                self.dismiss_offset_y = 0.0;
            }
        }
    }

    pub fn trigger_open(&mut self, from_frac: f32, mode: MotionMode) {
        self.dragging_open = false;
        self.open_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        if mode == MotionMode::Reduced {
            self.open_spring.snap(1.0);
        } else {
            self.open_spring.snap(from_frac.clamp(0.0, 1.0));
            self.open_spring.set_target(1.0);
        }
    }

    pub fn effective_open_t(&self) -> f32 {
        if self.dragging_open {
            self.drag_frac.clamp(0.0, 1.0)
        } else {
            self.open_spring.value.clamp(0.0, 1.0)
        }
    }

    pub fn focus_index(&mut self, idx: usize, mode: MotionMode) {
        self.selected_index = idx;
        let target = idx as f32 * self.card_stride;
        self.scroll_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        if mode == MotionMode::Reduced {
            self.scroll_spring.snap(target);
        } else {
            self.scroll_spring.set_target(target);
        }
    }

    pub fn snap_all_springs(&mut self) {
        self.scroll_spring.snap(self.scroll_spring.target);
        self.open_spring.snap(self.open_spring.target);
        self.dismiss_spring.snap(self.dismiss_spring.target);
        self.dismiss_offset_y = self.dismiss_spring.value;
    }

    pub fn has_active_animations(&self) -> bool {
        self.dragging_x
            || self.dragging_open
            || !self.scroll_spring.is_settled()
            || !self.open_spring.is_settled()
            || (self.dismiss_index.is_some() && !self.dismiss_spring.is_settled())
    }
}

/// Consistent Dark/Light warm Monet surface palette for Pixel 17 Launcher, Drawer, Folder & Recents.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LauncherPalette {
    pub wallpaper_fg: Rgba,
    pub wallpaper_shadow: Rgba,
    pub qsb_bg: Rgba,
    pub qsb_icon: Rgba,
    pub qsb_hint: Rgba,
    pub weather_card_bg: Rgba,
    pub weather_fg: Rgba,
    pub weather_icon: Rgba,
    pub folder_closed_bg: Rgba,
    pub folder_closed_rim: Rgba,
    pub drawer_top_scrim: Rgba,
    pub drawer_blur_tint_1: Rgba,
    pub drawer_blur_tint_2: Rgba,
    pub drawer_search_bg: Rgba,
    pub drawer_handle: Rgba,
    pub drawer_fg: Rgba,
    pub drawer_fg_muted: Rgba,
    pub folder_scrim: Rgba,
    pub folder_blur_tint_1: Rgba,
    pub folder_blur_tint_2: Rgba,
    pub folder_rim: Rgba,
    pub recents_blur_tint_1: Rgba,
    pub recents_blur_tint_2: Rgba,
    pub recents_chip_bg: Rgba,
    pub recents_action_bg: Rgba,
    pub recents_fg: Rgba,
}

impl LauncherPalette {
    pub(crate) fn from_scheme(scheme: &M3ColorScheme) -> Self {
        if scheme.is_dark {
            Self {
                wallpaper_fg: Rgba::rgb(248, 248, 252),
                wallpaper_shadow: Rgba::from_rgba(0, 0, 0, 128),
                qsb_bg: scheme.surface_container_high.with_alpha(228),
                qsb_icon: scheme.primary,
                qsb_hint: scheme.on_surface_variant.with_alpha(190),
                weather_card_bg: scheme.surface_container_high.with_alpha(238),
                weather_fg: scheme.on_surface,
                weather_icon: scheme.on_surface_variant,
                folder_closed_bg: scheme.surface_container_high.with_alpha(212),
                folder_closed_rim: scheme.outline_variant.with_alpha(48),
                drawer_top_scrim: scheme.surface_dim.with_alpha(232),
                drawer_blur_tint_1: scheme.surface.with_alpha(226),
                drawer_blur_tint_2: scheme.surface_effects.effect_3.with_alpha(12),
                drawer_search_bg: scheme.surface_container_high.with_alpha(236),
                drawer_handle: scheme.on_surface_variant.with_alpha(180),
                drawer_fg: scheme.on_surface,
                drawer_fg_muted: scheme.on_surface_variant,
                folder_scrim: Rgba::from_rgba(0, 0, 0, 84),
                folder_blur_tint_1: scheme.surface_container.with_alpha(242),
                folder_blur_tint_2: scheme.surface_effects.effect_3.with_alpha(16),
                folder_rim: scheme.outline_variant.with_alpha(40),
                recents_blur_tint_1: scheme.surface.with_alpha(210),
                recents_blur_tint_2: scheme.surface_effects.effect_3.with_alpha(14),
                recents_chip_bg: scheme.surface_container_high.with_alpha(242),
                recents_action_bg: scheme.surface_container_high.with_alpha(232),
                recents_fg: scheme.on_surface,
            }
        } else {
            Self {
                wallpaper_fg: scheme.on_surface,
                wallpaper_shadow: Rgba::from_rgba(255, 255, 255, 140),
                qsb_bg: scheme.surface_container_lowest.with_alpha(236),
                qsb_icon: scheme.primary,
                qsb_hint: scheme.on_surface_variant,
                weather_card_bg: scheme.surface_container_low.with_alpha(242),
                weather_fg: scheme.on_surface,
                weather_icon: scheme.on_surface_variant,
                folder_closed_bg: scheme.surface_container_low.with_alpha(228),
                folder_closed_rim: scheme.outline_variant.with_alpha(48),
                drawer_top_scrim: scheme.surface_dim.with_alpha(190),
                drawer_blur_tint_1: scheme.surface.with_alpha(232),
                drawer_blur_tint_2: scheme.surface_effects.effect_2.with_alpha(36),
                drawer_search_bg: scheme.surface_container_lowest.with_alpha(242),
                drawer_handle: scheme.on_surface_variant.with_alpha(160),
                drawer_fg: scheme.on_surface,
                drawer_fg_muted: scheme.on_surface_variant,
                folder_scrim: Rgba::from_rgba(0, 0, 0, 48),
                folder_blur_tint_1: scheme.surface_container_low.with_alpha(244),
                folder_blur_tint_2: scheme.surface_effects.effect_2.with_alpha(32),
                folder_rim: scheme.outline_variant.with_alpha(40),
                recents_blur_tint_1: scheme.surface_container.with_alpha(204),
                recents_blur_tint_2: scheme.surface_effects.effect_2.with_alpha(32),
                recents_chip_bg: scheme.surface_container_lowest.with_alpha(244),
                recents_action_bg: scheme.surface_container_lowest.with_alpha(238),
                recents_fg: scheme.on_surface,
            }
        }
    }
}

/// Evaluates simple arithmetic expressions after `=` (supports `+`, `-`, `*`, `/`).
pub fn eval_thumb_calc(expr: &str) -> Option<f64> {
    let s: String = expr.chars().filter(|c| !c.is_whitespace()).collect();
    if s.is_empty() {
        return None;
    }
    for op in ['+', '-'] {
        if let Some(pos) = s.rfind(op)
            && pos > 0
        {
            let lhs = eval_thumb_calc(&s[..pos])?;
            let rhs = eval_thumb_calc(&s[pos + 1..])?;
            return Some(if op == '+' { lhs + rhs } else { lhs - rhs });
        }
    }
    for op in ['*', '/'] {
        if let Some(pos) = s.rfind(op)
            && pos > 0
        {
            let lhs = eval_thumb_calc(&s[..pos])?;
            let rhs = eval_thumb_calc(&s[pos + 1..])?;
            if op == '/' && rhs.abs() < 1e-12 {
                return None;
            }
            return Some(if op == '*' { lhs * rhs } else { lhs / rhs });
        }
    }
    s.parse::<f64>().ok()
}

/// Computes the horizontal & vertical coordinate scale relative to canonical Pixel 17 `411.43×891.43dp`.
#[inline]
pub(crate) fn launcher_scale(vp: Rect) -> (f32, f32) {
    let sx = (vp.w / 411.43).clamp(0.75, 2.2);
    let sy = (vp.h / 891.43).clamp(0.7, 1.8);
    (sx, sy)
}
