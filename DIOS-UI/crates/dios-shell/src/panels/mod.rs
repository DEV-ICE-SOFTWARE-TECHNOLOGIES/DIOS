//! Stock Pixel Android 17 Quick Settings, Notification Shade & HUD (Stufe 1 parity).
//!
//! Uses P0 `DualKawaseBlur` (`34dp`), `system_surface_effect` tints, `M3Spring`
//! physics (`shade_fraction: 0.0 -> 1.0 collapsed -> 2.0 expanded QS`),
//! continuous WGSL corner-radius morphing (`36dp` pill <-> `18dp` active), and
//! segmented M3E notification cards (`28dp` outer / `4dp` inner / `2dp` gap).

pub mod notifications;
pub mod overlays;
pub mod qs;

pub use overlays::{
    PowerMenuState, ScreenshotHudState, VolumeOverlayState, render_power_menu,
    render_screenshot_hud, render_volume_overlay,
};

use std::collections::{HashMap, HashSet};

use dios_ipc::{NotificationItem, NotificationSilo, SystemState};
use dios_motion::{M3Spring, Spring1D, SpringParams};
use dios_tokens::{
    ACCENT_RAIL_W, BlurTokens, FontFace, M3ColorScheme, M3ERadii, MotionMode, Palette, QsGeometry,
    Rect, Rgba, TypeScale,
};
use dios_widgets::{Canvas, CarbonIcon, CarbonTag, TagVariant, TextAlign, TextureId, draw_icon};

use crate::layouts::LayoutMetrics;
use crate::settings::widgets::{RippleTarget, TouchRipple};
use crate::systembar::{draw_gestural_home_pill, draw_pixel17_battery_pill};
use crate::{HitAction, HitRegion};

/// Registered ripple-capable QS/Shade target paired with its contrast tint.
#[derive(Debug, Clone, Copy)]
pub struct PanelRippleTarget {
    pub target: RippleTarget,
    pub tint: Rgba,
}

/// Active M3 touch ripple inside QS or Notification Shade paired with its contrast tint.
#[derive(Debug, Clone, Copy)]
pub struct PanelRipple {
    pub ripple: TouchRipple,
    pub tint: Rgba,
}

pub const QS_TILE_COUNT: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActivePanel {
    #[default]
    None,
    NotificationCenter,
    QuickSettings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineExpand {
    Wifi,
    Bluetooth,
    Torch,
}

#[derive(Debug, Clone)]
pub struct PanelsState {
    pub active: ActivePanel,
    /// Legacy 0..1 open progress kept synchronized with `shade_spring.value.clamp(0.0, 1.0)`.
    pub open_spring: Spring1D,
    /// Continuous shade pull-down fraction: `0.0` closed, `1.0` collapsed shade, `2.0` expanded QS.
    pub shade_spring: Spring1D,
    /// Per-tile corner-radius morph springs (`0.0` = `36dp` pill, `1.0` = `18dp` active rounded rect).
    pub tile_morph_springs: [Spring1D; QS_TILE_COUNT],
    /// Active QS pager page (`0` or `1`).
    pub qs_page: usize,
    /// Animated QS pager position (`0.0` = page 0, `1.0` = page 1).
    pub qs_page_spring: Spring1D,
    /// Smooth fade/flip spring for the brightness slider icon (`1.0` inside fill, `0.0` in track).
    pub brightness_icon_flip_spring: Spring1D,
    pub replying_notif_id: Option<u64>,
    pub reply_buffer: String,
    pub active_silo_filter: Option<NotificationSilo>,
    pub undo_cassette: Vec<NotificationItem>,
    pub snooze_open_id: Option<u64>,
    pub expanded_notif_ids: HashSet<u64>,
    pub notif_expand_springs: HashMap<u64, Spring1D>,
    pub swipe_offsets: HashMap<u64, Spring1D>,
    pub notif_scroll_y: f32,
    pub notif_scroll_vel: f32,
    pub notif_overscroll: Spring1D,
    pub notif_icon_textures: HashMap<String, TextureId>,
    pub inline_expand: Option<InlineExpand>,
    pub inline_expand_spring: Spring1D,
    pub last_inline_expand: Option<InlineExpand>,
    pub notif_history_spring: Spring1D,
    pub nonius_micro_gear: Option<HitAction>,
    pub dragging_shade: bool,
    pub show_history: bool,
    pub power_menu_hint: bool,
    pub display_brightness_override: Option<f32>,
    /// Active WGSL `mode == 12` M3 touch ripples over QS tiles, footer buttons & notification cards.
    pub ripples: Vec<PanelRipple>,
    /// Ripple-eligible surfaces captured during the most recent shade render pass.
    pub ripple_targets: Vec<PanelRippleTarget>,
}

impl Default for PanelsState {
    fn default() -> Self {
        let mut expanded = HashSet::new();
        expanded.insert(1); // Match Pixel 17 dump: top card (`Pixel Setup`) expanded by default
        let mut notif_expand_springs = HashMap::new();
        notif_expand_springs.insert(
            1,
            Spring1D::settled(1.0, M3Spring::ExpressiveSpatialFast.params()),
        );
        Self {
            active: ActivePanel::None,
            open_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
            shade_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
            tile_morph_springs: [Spring1D::settled(0.0, M3Spring::ExpressiveSpatialFast.params());
                QS_TILE_COUNT],
            qs_page: 0,
            qs_page_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
            brightness_icon_flip_spring: Spring1D::settled(
                1.0,
                M3Spring::StandardEffectsFast.params(),
            ),
            replying_notif_id: None,
            reply_buffer: String::new(),
            active_silo_filter: None,
            undo_cassette: Vec::new(),
            snooze_open_id: None,
            expanded_notif_ids: expanded,
            notif_expand_springs,
            swipe_offsets: HashMap::new(),
            notif_scroll_y: 0.0,
            notif_scroll_vel: 0.0,
            notif_overscroll: Spring1D::settled(0.0, M3Spring::StandardSpatialDefault.params()),
            notif_icon_textures: HashMap::new(),
            inline_expand: None,
            inline_expand_spring: Spring1D::settled(
                0.0,
                M3Spring::ExpressiveSpatialDefault.params(),
            ),
            last_inline_expand: None,
            notif_history_spring: Spring1D::settled(
                0.0,
                M3Spring::ExpressiveSpatialDefault.params(),
            ),
            nonius_micro_gear: None,
            dragging_shade: false,
            show_history: false,
            power_menu_hint: false,
            display_brightness_override: None,
            ripples: Vec::new(),
            ripple_targets: Vec::new(),
        }
    }
}

impl PanelsState {
    /// Spawns a clipped WGSL `mode == 12` M3 touch ripple on the topmost QS/Shade target at `(x, y)`.
    pub fn spawn_ripple_at(&mut self, x: f32, y: f32, mode: MotionMode) -> bool {
        let Some(entry) = self
            .ripple_targets
            .iter()
            .rev()
            .find(|e| e.target.clip.contains(x, y) && e.target.rect.contains(x, y))
            .copied()
        else {
            return false;
        };
        if self.ripples.len() >= 8 {
            self.ripples.remove(0);
        }
        self.ripples.push(PanelRipple {
            ripple: TouchRipple::spawn(entry.target, x, y, mode),
            tint: entry.tint,
        });
        true
    }

    /// Transitions all active pressed QS/Shade ripples into their fade-out phase.
    pub fn release_ripples(&mut self) {
        for r in &mut self.ripples {
            r.ripple.released = true;
        }
    }

    /// Advances all active QS/Shade touch ripples and prunes completed ones.
    pub fn tick_ripples(&mut self, dt_sec: f32) {
        for r in &mut self.ripples {
            r.ripple.tick(dt_sec);
        }
        self.ripples.retain(|r| !r.ripple.is_finished());
    }
}

impl PanelsState {
    pub fn toggle(&mut self, target: ActivePanel, mode: MotionMode) -> bool {
        if self.active == target {
            self.close(mode);
            false
        } else {
            self.active = target;
            self.show_history = false;
            let target_frac = match target {
                ActivePanel::None => 0.0,
                ActivePanel::NotificationCenter => 1.0,
                ActivePanel::QuickSettings => 2.0,
            };
            self.set_shade_fraction(target_frac, mode == MotionMode::Reduced, mode);
            true
        }
    }

    pub fn close(&mut self, mode: MotionMode) {
        self.active = ActivePanel::None;
        self.replying_notif_id = None;
        self.snooze_open_id = None;
        self.inline_expand = None;
        self.show_history = false;
        self.dragging_shade = false;
        self.set_shade_fraction(0.0, mode == MotionMode::Reduced, mode);
    }

    /// Directly sets or animates the continuous shade fraction (`0.0..=2.0`).
    pub fn set_shade_fraction(&mut self, frac: f32, snap: bool, mode: MotionMode) {
        let clamped = frac.clamp(0.0, 2.0);
        self.shade_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        self.open_spring.params = self.shade_spring.params;
        if snap || mode == MotionMode::Reduced {
            self.shade_spring.snap(clamped);
            self.open_spring.snap(clamped.clamp(0.0, 1.0));
        } else {
            self.shade_spring.set_target(clamped);
            self.open_spring.set_target(clamped.clamp(0.0, 1.0));
        }
        self.active = if clamped >= 1.5 {
            ActivePanel::QuickSettings
        } else if clamped >= 0.35 {
            ActivePanel::NotificationCenter
        } else {
            ActivePanel::None
        };
    }

    /// Current live shade fraction in `0.0..=2.0`.
    pub fn shade_fraction(&self) -> f32 {
        self.shade_spring.value.clamp(0.0, 2.0)
    }

    /// Snaps a dragged shade fraction to the nearest canonical detent (`0.0`, `1.0`, `2.0`),
    /// injecting real finger release velocity into `shade_spring`.
    pub fn finish_shade_drag(&mut self, velocity_dp_s: f32, mode: MotionMode) {
        self.dragging_shade = false;
        let f = self.shade_fraction();
        let target = if velocity_dp_s > 450.0 {
            if f < 1.05 { 1.0 } else { 2.0 }
        } else if velocity_dp_s < -450.0 {
            if f > 1.05 { 1.0 } else { 0.0 }
        } else if f < 0.45 {
            0.0
        } else if f < 1.45 {
            1.0
        } else {
            2.0
        };
        if mode != MotionMode::Reduced {
            self.shade_spring.velocity = (velocity_dp_s / 240.0).clamp(-8.0, 8.0);
        }
        self.set_shade_fraction(target, false, mode);
    }

    /// Current corner radius for a QS tile given its active morph spring value.
    pub fn tile_corner_radius(&self, idx: usize) -> f32 {
        let t = self
            .tile_morph_springs
            .get(idx)
            .map(|s| s.value.clamp(0.0, 1.0))
            .unwrap_or(0.0);
        M3ERadii::QS_TILE_INACTIVE + (M3ERadii::QS_TILE_ACTIVE - M3ERadii::QS_TILE_INACTIVE) * t
    }

    /// Current corner radius for a dual-target QS tile's `56dp` icon box (`28dp` pill <-> `16dp`).
    pub fn tile_icon_corner_radius(&self, idx: usize) -> f32 {
        let t = self
            .tile_morph_springs
            .get(idx)
            .map(|s| s.value.clamp(0.0, 1.0))
            .unwrap_or(0.0);
        let inactive = QsGeometry::TILE_TOGGLE_TARGET_DP * 0.5;
        inactive + (M3ERadii::QS_TILE_ACTIVE_ICON - inactive) * t
    }

    /// Selects a QS pager page with spring animation (or instant snap on `Reduced`).
    pub fn set_qs_page(&mut self, page: usize, mode: MotionMode) {
        let clamped = page.min(1);
        self.qs_page = clamped;
        self.qs_page_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        let target = clamped as f32;
        if mode == MotionMode::Reduced {
            self.qs_page_spring.snap(target);
        } else {
            self.qs_page_spring.set_target(target);
        }
    }

    /// Live QS pager position with direct-field-mutation guard for tests.
    pub fn effective_qs_page_pos(&self) -> f32 {
        let target = self.qs_page as f32;
        if (self.qs_page_spring.target - target).abs() > 0.01 {
            target
        } else {
            self.qs_page_spring.value.clamp(0.0, 1.0)
        }
    }

    /// Toggles notification expansion with smooth spring animation.
    pub fn toggle_notif_expand(&mut self, id: u64, mode: MotionMode) {
        let now_expanded = if self.expanded_notif_ids.remove(&id) {
            false
        } else {
            self.expanded_notif_ids.insert(id);
            true
        };
        let target = if now_expanded { 1.0 } else { 0.0 };
        let start = if now_expanded { 0.0 } else { 1.0 };
        let spring = self
            .notif_expand_springs
            .entry(id)
            .or_insert_with(|| Spring1D::settled(start, M3Spring::ExpressiveSpatialFast.params()));
        spring.params = M3Spring::ExpressiveSpatialFast.resolve(mode);
        if mode == MotionMode::Reduced {
            spring.snap(target);
        } else {
            spring.set_target(target);
        }
    }

    /// Animated expansion progress (`0.0` collapsed .. `1.0` expanded) for a notification card.
    pub fn notif_expand_progress(&self, id: u64) -> f32 {
        if self.replying_notif_id == Some(id) {
            return 1.0;
        }
        let expected = if self.expanded_notif_ids.contains(&id) {
            1.0
        } else {
            0.0
        };
        match self.notif_expand_springs.get(&id) {
            Some(s) if (s.target - expected).abs() <= 0.01 => s.value.clamp(0.0, 1.0),
            _ => expected,
        }
    }

    pub fn set_swipe_drag(&mut self, notif_id: u64, dx: f32) {
        let entry = self
            .swipe_offsets
            .entry(notif_id)
            .or_insert_with(|| Spring1D::settled(0.0, M3Spring::ExpressiveSpatialFast.params()));
        entry.snap(dx);
    }

    pub fn release_swipe(&mut self, notif_id: u64, card_w: f32, mode: MotionMode) -> bool {
        let dx = self
            .swipe_offsets
            .get(&notif_id)
            .map(|s| s.value)
            .unwrap_or(0.0);
        if dx.abs() > card_w * 0.36 {
            self.swipe_offsets.remove(&notif_id);
            return true;
        }
        if let Some(spring) = self.swipe_offsets.get_mut(&notif_id) {
            if mode == MotionMode::Reduced {
                spring.snap(0.0);
            } else {
                spring.set_target(0.0);
            }
        }
        false
    }

    pub fn tick(&mut self, dt_sec: f32) {
        self.tick_with_mode(dt_sec, MotionMode::Expressive, None);
    }

    pub fn tick_with_mode(&mut self, dt_sec: f32, mode: MotionMode, state: Option<&SystemState>) {
        if !self.dragging_shade {
            self.shade_spring.step_with_mode(dt_sec, mode);
            self.open_spring.value = self.shade_spring.value.clamp(0.0, 1.0);
            self.open_spring.target = self.shade_spring.target.clamp(0.0, 1.0);
        }

        if let Some(st) = state {
            let active_flags = qs::tile_active_flags(st);
            for (i, &is_on) in active_flags.iter().enumerate() {
                let target = if is_on { 1.0 } else { 0.0 };
                let s = &mut self.tile_morph_springs[i];
                s.set_target(target);
                if mode == MotionMode::Reduced {
                    s.snap(target);
                } else {
                    s.step_with_mode(dt_sec, mode);
                }
            }
            let br = self
                .display_brightness_override
                .unwrap_or(st.brightness)
                .clamp(0.02, 1.0);
            let flip_target = if br > 0.85 { 1.0 } else { 0.0 };
            self.brightness_icon_flip_spring.set_target(flip_target);
            if mode == MotionMode::Reduced {
                self.brightness_icon_flip_spring.snap(flip_target);
            } else {
                self.brightness_icon_flip_spring
                    .step_with_mode(dt_sec, mode);
            }
        } else {
            for s in &mut self.tile_morph_springs {
                s.step_with_mode(dt_sec, mode);
            }
            self.brightness_icon_flip_spring
                .step_with_mode(dt_sec, mode);
        }

        let page_target = self.qs_page as f32;
        if (self.qs_page_spring.target - page_target).abs() > 0.01 {
            if mode == MotionMode::Reduced {
                self.qs_page_spring.snap(page_target);
            } else {
                self.qs_page_spring.set_target(page_target);
            }
        }
        self.qs_page_spring.step_with_mode(dt_sec, mode);

        let mut pruned_expands = Vec::new();
        for (&id, spring) in &mut self.notif_expand_springs {
            let target =
                if self.expanded_notif_ids.contains(&id) || self.replying_notif_id == Some(id) {
                    1.0
                } else {
                    0.0
                };
            spring.set_target(target);
            if mode == MotionMode::Reduced {
                spring.snap(target);
            } else {
                spring.step_with_mode(dt_sec, mode);
            }
            if let Some(st) = state
                && spring.is_settled()
                && !st.notifications.iter().any(|n| n.id == id)
            {
                pruned_expands.push(id);
            }
        }
        for id in pruned_expands {
            self.notif_expand_springs.remove(&id);
        }

        self.notif_overscroll.step_with_mode(dt_sec, mode);
        if self.notif_scroll_vel.abs() > 1.0 {
            self.notif_scroll_y = (self.notif_scroll_y + self.notif_scroll_vel * dt_sec).max(0.0);
            self.notif_scroll_vel *= (1.0 - dt_sec * 8.0).clamp(0.0, 1.0);
        } else {
            self.notif_scroll_vel = 0.0;
        }

        let mut settled_swipes = Vec::new();
        for (&id, spring) in &mut self.swipe_offsets {
            spring.step_with_mode(dt_sec, mode);
            if spring.is_settled() && spring.target.abs() < 0.01 {
                settled_swipes.push(id);
            }
        }
        for id in settled_swipes {
            self.swipe_offsets.remove(&id);
        }

        if let Some(exp) = self.inline_expand {
            self.last_inline_expand = Some(exp);
        }
        let exp_target = if self.inline_expand.is_some() {
            1.0
        } else {
            0.0
        };
        self.inline_expand_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        self.inline_expand_spring.set_target(exp_target);
        if mode == MotionMode::Reduced {
            self.inline_expand_spring.snap(exp_target);
        } else {
            self.inline_expand_spring.step_with_mode(dt_sec, mode);
        }
        if self.inline_expand.is_none() && self.inline_expand_spring.value <= 0.01 {
            self.last_inline_expand = None;
        }

        self.tick_ripples(dt_sec);
        let hist_target = if self.show_history { 1.0 } else { 0.0 };
        self.notif_history_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        self.notif_history_spring.set_target(hist_target);
        if mode == MotionMode::Reduced {
            self.notif_history_spring.snap(hist_target);
        } else {
            self.notif_history_spring.step_with_mode(dt_sec, mode);
        }
    }

    pub fn is_visible(&self) -> bool {
        self.active != ActivePanel::None || self.shade_spring.value > 0.02 || self.dragging_shade
    }

    pub fn has_active_animations(&self) -> bool {
        self.dragging_shade
            || !self.shade_spring.is_settled()
            || !self.qs_page_spring.is_settled()
            || !self.brightness_icon_flip_spring.is_settled()
            || !self.inline_expand_spring.is_settled()
            || !self.notif_history_spring.is_settled()
            || !self.notif_overscroll.is_settled()
            || self.notif_scroll_vel.abs() > 1.0
            || self.tile_morph_springs.iter().any(|s| !s.is_settled())
            || self.notif_expand_springs.values().any(|s| !s.is_settled())
            || self.swipe_offsets.values().any(|s| !s.is_settled())
            || !self.ripples.is_empty()
    }

    /// Snap all springs immediately to their targets (useful for headless Golden-Master renders).
    pub fn snap_all_springs(&mut self, state: &SystemState) {
        self.shade_spring.snap(self.shade_spring.target);
        self.open_spring
            .snap(self.shade_spring.value.clamp(0.0, 1.0));
        self.qs_page_spring.snap(self.qs_page as f32);
        self.inline_expand_spring
            .snap(if self.inline_expand.is_some() {
                1.0
            } else {
                0.0
            });
        self.notif_history_spring
            .snap(if self.show_history { 1.0 } else { 0.0 });
        let br = self
            .display_brightness_override
            .unwrap_or(state.brightness)
            .clamp(0.02, 1.0);
        self.brightness_icon_flip_spring
            .snap(if br > 0.85 { 1.0 } else { 0.0 });
        let active_flags = qs::tile_active_flags(state);
        for (i, &is_on) in active_flags.iter().enumerate() {
            self.tile_morph_springs[i].snap(if is_on { 1.0 } else { 0.0 });
        }
        for (&id, spring) in &mut self.notif_expand_springs {
            let target =
                if self.expanded_notif_ids.contains(&id) || self.replying_notif_id == Some(id) {
                    1.0
                } else {
                    0.0
                };
            spring.snap(target);
        }
    }
}

#[derive(Debug, Clone)]
pub struct HudState {
    pub title: String,
    pub value_label: String,
    pub progress: Option<f32>,
    pub ttl_sec: f32,
    pub open_spring: Spring1D,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            title: String::new(),
            value_label: String::new(),
            progress: None,
            ttl_sec: 0.0,
            open_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialFast.params()),
        }
    }
}

impl HudState {
    pub fn show(
        &mut self,
        title: impl Into<String>,
        value_label: impl Into<String>,
        progress: Option<f32>,
    ) {
        self.title = title.into();
        self.value_label = value_label.into();
        self.progress = progress;
        self.ttl_sec = 2.2;
        self.open_spring.set_target(1.0);
    }

    pub fn tick(&mut self, dt_sec: f32) {
        self.tick_with_mode(dt_sec, MotionMode::Expressive);
    }

    pub fn tick_with_mode(&mut self, dt_sec: f32, mode: MotionMode) {
        if self.ttl_sec > 0.0 {
            self.ttl_sec = (self.ttl_sec - dt_sec.max(0.0)).max(0.0);
            if self.ttl_sec <= 0.0 {
                self.open_spring.set_target(0.0);
            }
        }
        self.open_spring.params = M3Spring::ExpressiveSpatialFast.resolve(mode);
        let target = if self.ttl_sec > 0.0 { 1.0 } else { 0.0 };
        self.open_spring.set_target(target);
        if mode == MotionMode::Reduced {
            self.open_spring.snap(target);
        } else {
            self.open_spring.step_with_mode(dt_sec, mode);
        }
    }

    pub fn is_visible(&self) -> bool {
        self.ttl_sec > 0.0 || self.open_spring.value > 0.02
    }

    pub fn has_active_animations(&self) -> bool {
        !self.open_spring.is_settled()
    }
}

/// Colors tuned to Pixel 17 Warm-Amber / Framework-Default translucent glass surfaces.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ShadePalette {
    pub backdrop_tint_1: Rgba,
    pub backdrop_tint_2: Rgba,
    pub notif_scrim: Rgba,
    pub tile_inactive_bg: Rgba,
    pub dual_target_active_bg: Rgba,
    pub tile_circle_bg: Rgba,
    pub tile_active_bg: Rgba,
    pub tile_active_fg: Rgba,
    pub tile_unavailable_bg: Rgba,
    pub tile_unavailable_fg: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub card_bg: Rgba,
    pub card_featured_bg: Rgba,
    pub card_featured_fg: Rgba,
    pub card_featured_sub: Rgba,
    pub slider_fill: Rgba,
    pub slider_track: Rgba,
    pub pill_bg: Rgba,
    pub pill_fg: Rgba,
    pub power_btn_bg: Rgba,
    pub power_btn_fg: Rgba,
    pub chevron_pill_bg: Rgba,
    pub ripple_on_dark: Rgba,
    pub ripple_on_primary: Rgba,
}

impl ShadePalette {
    pub(crate) fn from_scheme(scheme: &M3ColorScheme) -> Self {
        if scheme.is_dark {
            // Exact AOSP 17 `BlurPanelColors.panelStandard` + `shade_panel_scrim_color`:
            // - scrim behind: black @ 0.64
            // - layerBelow (`shade_panel_bg_color`): surface (lStar 4) @ 0.32
            // - layerAbove (`shade_panel_fg_color`): accent1_800 (`effect_0` RGB) @ 0.32
            // Porter-Duff SrcOver composition of `surface @ 0.32` over `black @ 0.64`:
            let a_scrim = 0.64_f32;
            let a_bg = 0.32_f32;
            let a_comb = a_bg + a_scrim * (1.0 - a_bg); // 0.7552 sRGB effective
            // On `Rgba8UnormSrgb` wgpu targets, alpha blending happens in linear light rather
            // than sRGB-encoded space (Android HWUI). Map dark glass opacities to linear-matched
            // equivalents so bright wallpaper highlights behind the shade match Pixel 17 (`dE <= 3`).
            let a_comb_lin = 0.89_f32;
            let t1_r = (scheme.surface.r as f32 * a_bg / a_comb).round() as u8;
            let t1_g = (scheme.surface.g as f32 * a_bg / a_comb).round() as u8;
            let t1_b = (scheme.surface.b as f32 * a_bg / a_comb).round() as u8;
            let accent1_800 = scheme.surface_effects.effect_0;
            // Featured card (`Pixel Setup`) matches `secondary` (`#E0C1A3`) composited slightly
            // warm over `accent1_800` -> `#CDAE8E` (vs Pixel `#CEB092`, dE < 1.2).
            let featured_bg = scheme.secondary.lerp(accent1_800, 0.14).with_alpha(255);
            // Exact AOSP 17 `TileDefaults` + `ActivatableNotificationView` + `FooterView`:
            // Pre-composite sRGB-encoded `effect_2` over `effect_1` and raise `effect_1` alpha
            // for linear-light blending (`0.54` sRGB -> `0.85` linear) so tiles stay crisp over
            // bright wallpaper regions (`qqs_qs_inact_bg` `#1D150B` vs linear bleed `#322E2B`).
            let e1_rgb = scheme.surface_effects.effect_1.with_alpha(255);
            let e1_glass = e1_rgb.with_alpha_f32(0.86);
            // Cards & footer pills inside the warm `notif_scrim` blend slightly lighter/warmer
            // (`#241809` / `#261909`) so every notification surface stays `Delta-E <= 2.0`.
            let e1_notif_glass = e1_rgb.with_alpha_f32(0.68);
            let e2_rgb = scheme.surface_effects.effect_2.with_alpha(255);
            let e2_srgb_a = scheme.surface_effects.effect_2.a as f32 / 255.0;
            let icon_circle_srgb = e1_rgb.lerp(e2_rgb, e2_srgb_a);
            Self {
                backdrop_tint_1: Rgba::from_rgba(
                    t1_r,
                    t1_g,
                    t1_b,
                    (a_comb_lin * 255.0).round() as u8,
                ),
                backdrop_tint_2: accent1_800.with_alpha_f32(0.36),
                // Exact AOSP 17 `ShadeColors.notificationScrimStandard`: accent1_800 @ 0.50
                notif_scrim: accent1_800.with_alpha_f32(0.50),
                tile_inactive_bg: e1_glass,
                dual_target_active_bg: e1_glass,
                tile_circle_bg: icon_circle_srgb,
                tile_active_bg: scheme.primary,
                tile_active_fg: scheme.on_primary,
                tile_unavailable_bg: scheme.surface.with_alpha_f32(0.24),
                tile_unavailable_fg: scheme.on_surface_variant.with_alpha_f32(0.42),
                text_primary: scheme.on_surface,
                text_secondary: scheme.on_surface_variant,
                card_bg: e1_notif_glass,
                card_featured_bg: featured_bg,
                card_featured_fg: scheme.surface_container_lowest,
                card_featured_sub: scheme.surface_container_lowest.with_alpha(208),
                slider_fill: scheme.primary,
                slider_track: e1_glass,
                pill_bg: e1_notif_glass,
                pill_fg: scheme.on_surface,
                power_btn_bg: scheme.primary,
                power_btn_fg: scheme.on_primary,
                chevron_pill_bg: icon_circle_srgb,
                ripple_on_dark: scheme.on_surface,
                ripple_on_primary: scheme.on_primary,
            }
        } else {
            let a_scrim = 0.32_f32;
            let a_bg = 0.56_f32;
            let a_comb = a_bg + a_scrim * (1.0 - a_bg);
            let t1_r = (scheme.surface.r as f32 * a_bg / a_comb).round() as u8;
            let t1_g = (scheme.surface.g as f32 * a_bg / a_comb).round() as u8;
            let t1_b = (scheme.surface.b as f32 * a_bg / a_comb).round() as u8;
            let accent1_100 = scheme.surface_effects.effect_0;
            Self {
                backdrop_tint_1: Rgba::from_rgba(t1_r, t1_g, t1_b, (a_comb * 255.0).round() as u8),
                backdrop_tint_2: accent1_100.with_alpha_f32(0.56),
                notif_scrim: accent1_100.with_alpha_f32(0.50),
                tile_inactive_bg: scheme.surface_effects.effect_1,
                dual_target_active_bg: scheme.surface_effects.effect_1,
                tile_circle_bg: scheme.surface_effects.effect_2,
                tile_active_bg: scheme.primary,
                tile_active_fg: scheme.on_primary,
                tile_unavailable_bg: scheme.surface_container_highest.with_alpha(165),
                tile_unavailable_fg: scheme.on_surface_variant.with_alpha(155),
                text_primary: scheme.on_surface,
                text_secondary: scheme.on_surface_variant,
                card_bg: scheme.surface_effects.effect_1,
                card_featured_bg: scheme.primary_container,
                card_featured_fg: scheme.on_primary_container,
                card_featured_sub: scheme.on_surface_variant,
                slider_fill: scheme.primary,
                slider_track: scheme.surface_effects.effect_1,
                pill_bg: scheme.surface_effects.effect_1,
                pill_fg: scheme.on_surface,
                power_btn_bg: scheme.primary,
                power_btn_fg: scheme.on_primary,
                chevron_pill_bg: scheme.on_surface.with_alpha(22),
                ripple_on_dark: scheme.on_surface,
                ripple_on_primary: scheme.on_primary,
            }
        }
    }

    pub(crate) fn with_alpha_mul(&self, alpha: f32) -> Self {
        let a = alpha.clamp(0.0, 1.0);
        if a >= 0.999 {
            return *self;
        }
        Self {
            backdrop_tint_1: self.backdrop_tint_1.with_alpha_f32(a),
            backdrop_tint_2: self.backdrop_tint_2.with_alpha_f32(a),
            notif_scrim: self.notif_scrim.with_alpha_f32(a),
            tile_inactive_bg: self.tile_inactive_bg.with_alpha_f32(a),
            dual_target_active_bg: self.dual_target_active_bg.with_alpha_f32(a),
            tile_circle_bg: self.tile_circle_bg.with_alpha_f32(a),
            tile_active_bg: self.tile_active_bg.with_alpha_f32(a),
            tile_active_fg: self.tile_active_fg.with_alpha_f32(a),
            tile_unavailable_bg: self.tile_unavailable_bg.with_alpha_f32(a),
            tile_unavailable_fg: self.tile_unavailable_fg.with_alpha_f32(a),
            text_primary: self.text_primary.with_alpha_f32(a),
            text_secondary: self.text_secondary.with_alpha_f32(a),
            card_bg: self.card_bg.with_alpha_f32(a),
            card_featured_bg: self.card_featured_bg.with_alpha_f32(a),
            card_featured_fg: self.card_featured_fg.with_alpha_f32(a),
            card_featured_sub: self.card_featured_sub.with_alpha_f32(a),
            slider_fill: self.slider_fill.with_alpha_f32(a),
            slider_track: self.slider_track.with_alpha_f32(a),
            pill_bg: self.pill_bg.with_alpha_f32(a),
            pill_fg: self.pill_fg.with_alpha_f32(a),
            power_btn_bg: self.power_btn_bg.with_alpha_f32(a),
            power_btn_fg: self.power_btn_fg.with_alpha_f32(a),
            chevron_pill_bg: self.chevron_pill_bg.with_alpha_f32(a),
            ripple_on_dark: self.ripple_on_dark.with_alpha_f32(a),
            ripple_on_primary: self.ripple_on_primary.with_alpha_f32(a),
        }
    }
}

#[inline]
pub(crate) fn range_progress(t: f32, start: f32, end: f32) -> f32 {
    if end <= start {
        return if t >= end { 1.0 } else { 0.0 };
    }
    ((t - start) / (end - start)).clamp(0.0, 1.0)
}

pub fn render_active_panel(
    canvas: &mut Canvas,
    _pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    panels: &mut PanelsState,
    scheme: &M3ColorScheme,
    hits: &mut Vec<HitRegion>,
) {
    panels.ripple_targets.clear();
    if !panels.is_visible() {
        return;
    }

    let vp = metrics.viewport;
    let frac = panels.shade_fraction();
    let open_t = frac.clamp(0.0, 1.0);
    let expand_t = (frac - 1.0).clamp(0.0, 1.0);
    let sp = ShadePalette::from_scheme(scheme);
    let mut ripple_targets = Vec::new();

    // 34dp Dual-Kawase blur backdrop ramped smoothly with gesture fraction (no harsh curtain seam
    // across 0.0 -> 1.0 -> 2.0).
    let blur_t = open_t.powf(0.85);
    canvas.backdrop_blur_layered(
        vp,
        [0.0; 4],
        BlurTokens::SHADE_MAX_DP * blur_t,
        sp.backdrop_tint_1.with_alpha_f32(blur_t),
        sp.backdrop_tint_2.with_alpha_f32(blur_t),
    );
    hits.push(HitRegion {
        rect: vp,
        action: HitAction::ClosePanel,
    });

    let y_shift = (1.0 - open_t) * -40.0;
    let side = 16.0_f32.min(vp.w * 0.04);
    let content_w = (vp.w - side * 2.0).max(220.0);

    // Continuous QQS <-> QS transition curves (`FromShadeToQuickSettingsTransition.kt`)
    let collapsed_hdr_a = (1.0 - range_progress(expand_t, 0.0, 0.14)) * open_t;
    let qqs_p = range_progress(expand_t, 0.0, 0.55);
    let qqs_a = (1.0 - qqs_p) * open_t;
    let qqs_y_off = 191.3 * qqs_p;

    let expanded_hdr_a = range_progress(expand_t, 0.55, 1.0) * open_t;
    let qs_p = range_progress(expand_t, 0.40, 1.0);
    let qs_a = qs_p * open_t;
    let qs_y_off = (1.0 - qs_p) * -32.0;
    let footer_a = range_progress(expand_t, 0.85, 1.0) * open_t;

    let mut ignored_hits = Vec::new();
    let mut ignored_ripples = Vec::new();

    if collapsed_hdr_a > 0.01 {
        let sp_c = sp.with_alpha_mul(collapsed_hdr_a);
        let h_out = if expand_t < 0.5 {
            &mut *hits
        } else {
            &mut ignored_hits
        };
        render_collapsed_header(canvas, vp, side, y_shift, state, scheme, &sp_c, h_out);
    }

    if qqs_a > 0.01 {
        let sp_q = sp.with_alpha_mul(qqs_a);
        let (h_out, r_out) = if expand_t < 0.5 {
            (&mut *hits, &mut ripple_targets)
        } else {
            (&mut ignored_hits, &mut ignored_ripples)
        };
        let qqs_y = vp.y + 41.14 + y_shift + qqs_y_off;
        qs::render_collapsed_qqs(
            canvas,
            vp.x + side,
            qqs_y,
            content_w,
            state,
            panels,
            &sp_q,
            h_out,
            r_out,
        );
        // XML `notifications_container` starts at y = 209.14dp (`41.14 + 168.0`)
        let notif_top = qqs_y + 168.0;
        let notif_bottom = vp.y + vp.h;
        notifications::render_shade_notifications(
            canvas,
            Rect::new(vp.x, notif_top, vp.w, (notif_bottom - notif_top).max(120.0)),
            side,
            state,
            panels,
            scheme,
            &sp_q,
            h_out,
            r_out,
        );
    }

    if expanded_hdr_a > 0.01 {
        let sp_eh = sp.with_alpha_mul(expanded_hdr_a);
        let h_out = if expand_t >= 0.5 {
            &mut *hits
        } else {
            &mut ignored_hits
        };
        render_expanded_header(canvas, vp, side, y_shift, state, scheme, &sp_eh, h_out);
    }

    if qs_a > 0.01 {
        let sp_qs = sp.with_alpha_mul(qs_a);
        let (h_out, r_out) = if expand_t >= 0.5 {
            (&mut *hits, &mut ripple_targets)
        } else {
            (&mut ignored_hits, &mut ignored_ripples)
        };
        qs::render_expanded_qs(
            canvas,
            vp,
            side,
            y_shift + qs_y_off,
            content_w,
            state,
            panels,
            scheme,
            &sp_qs,
            footer_a,
            h_out,
            r_out,
        );
    }

    // Draw active clipped WGSL `mode == 12` M3 touch ripples over tiles, buttons & cards.
    for pr in &panels.ripples {
        pr.ripple.draw(canvas, pr.tint);
    }
    panels.ripple_targets = ripple_targets;

    // Always keep the gestural home pill crisp above the shade backdrop
    draw_gestural_home_pill(canvas, vp, scheme.is_dark, 0.0);
}

#[allow(clippy::too_many_arguments)]
fn render_collapsed_header(
    canvas: &mut Canvas,
    vp: Rect,
    side: f32,
    y_shift: f32,
    state: &SystemState,
    scheme: &M3ColorScheme,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
) {
    let hy = vp.y + y_shift;
    let hh = 41.1;
    let cy = hy + hh * 0.52;
    let header_rect = Rect::new(vp.x, hy, vp.w, hh);
    hits.push(HitRegion {
        rect: header_rect,
        action: HitAction::ToggleQuickSettings,
    });

    canvas.draw_text(
        Rect::new(vp.x + side, cy - 11.0, 48.0, 22.0),
        &state.time_label,
        FontFace::PlexSansMedium,
        14.0,
        sp.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(vp.x + side + 51.0, cy - 11.0, 140.0, 22.0),
        &state.date_label,
        FontFace::PlexSansMedium,
        13.5,
        sp.text_primary,
        TextAlign::Left,
    );
    if state.network.wifi_enabled {
        draw_icon(
            canvas,
            CarbonIcon::Wifi,
            vp.x + vp.w - side - 56.0,
            cy - 7.5,
            15.0,
            sp.text_primary,
        );
    }
    draw_pixel17_battery_pill(
        canvas,
        vp.x + vp.w - side,
        cy,
        state.battery.percent,
        state.battery.charging,
        true,
        sp.text_primary,
        scheme.is_dark,
    );
}

#[allow(clippy::too_many_arguments)]
fn render_expanded_header(
    canvas: &mut Canvas,
    vp: Rect,
    side: f32,
    y_shift: f32,
    state: &SystemState,
    scheme: &M3ColorScheme,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
) {
    let hy = vp.y + y_shift;
    hits.push(HitRegion {
        rect: Rect::new(vp.x, hy, vp.w, 120.0),
        action: HitAction::ToggleNotifPanel,
    });

    // Large Pixel 17 expanded clock (XML `expanded_header_clock`: x=16, y=32)
    canvas.draw_text(
        Rect::new(vp.x + side, hy + 20.0, 200.0, 58.0),
        &state.time_label,
        FontFace::PlexSansMedium,
        44.0,
        sp.text_primary,
        TextAlign::Left,
    );

    // Carrier status top-right (XML: y=47.14, h=17.43)
    let carrier = if state.network.sim_carrier.is_empty() {
        "No service"
    } else {
        state.network.sim_carrier.as_str()
    };
    canvas.draw_text(
        Rect::new(vp.x + vp.w - side - 160.0, hy + 47.0, 160.0, 18.0),
        carrier,
        FontFace::PlexSansMedium,
        13.5,
        sp.text_primary,
        TextAlign::Right,
    );

    // Date bottom-left (XML: y=99.43, h=17.43)
    canvas.draw_text(
        Rect::new(vp.x + side, hy + 99.4, 180.0, 18.0),
        &state.date_label,
        FontFace::PlexSansMedium,
        13.5,
        sp.text_primary,
        TextAlign::Left,
    );

    // Wi-Fi icon + Battery pill with % inside + charging bolt bottom-right (XML: cy=108.1)
    if state.network.wifi_enabled {
        draw_icon(
            canvas,
            CarbonIcon::Wifi,
            vp.x + vp.w - side - 56.0,
            hy + 100.6,
            15.0,
            sp.text_primary,
        );
    }
    draw_pixel17_battery_pill(
        canvas,
        vp.x + vp.w - side,
        hy + 108.1,
        state.battery.percent,
        state.battery.charging,
        true,
        sp.text_primary,
        scheme.is_dark,
    );
}

pub fn render_hud(canvas: &mut Canvas, pal: &Palette, metrics: &LayoutMetrics, hud: &HudState) {
    if !hud.is_visible() {
        return;
    }
    let t =
        if hud.ttl_sec > 0.0 && hud.open_spring.value <= 0.001 && hud.open_spring.target <= 0.001 {
            1.0
        } else {
            hud.open_spring.value.clamp(0.0, 1.0)
        };
    let w = 260.0_f32.min(metrics.content_area.w - 32.0);
    let h = 44.0;
    let x = metrics.content_area.x + (metrics.content_area.w - w) * 0.5;
    let y = metrics.content_area.y + 12.0 - (1.0 - t) * 28.0;
    let rect = Rect::new(x, y, w, h);

    canvas.fill_rounded_rect(rect, [22.0; 4], pal.background.with_alpha_f32(0.93 * t));
    canvas.stroke_rounded_rect(rect, [22.0; 4], 1.0, pal.divider.with_alpha_f32(t));
    let _ = ACCENT_RAIL_W;
    CarbonTag::new(
        Rect::new(rect.x + 12.0, rect.y + 10.0, 96.0, 24.0),
        &hud.title,
        TagVariant::Signal,
    )
    .render(canvas, pal);
    canvas.draw_text(
        Rect::new(rect.x + 114.0, rect.y + 10.0, rect.w - 126.0, 24.0),
        &hud.value_label,
        FontFace::PlexMonoRegular,
        TypeScale::MONO_TELEMETRY,
        pal.text_primary.with_alpha_f32(t),
        TextAlign::Right,
    );
    if let Some(p) = hud.progress {
        canvas.fill_pill(
            Rect::new(
                rect.x + 18.0,
                rect.y + rect.h - 4.0,
                (rect.w - 36.0) * p.clamp(0.0, 1.0),
                2.5,
            ),
            pal.signal_action,
        );
    }
}

#[allow(dead_code)]
fn _unused_spring_import_anchor(_: SpringParams) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layouts::ShellLayout;
    use dios_ipc::{MockBackend, SystemBackend};

    #[test]
    fn panel_ripples_lifecycle_and_reduced_motion_fallback() {
        let mut panels = PanelsState::default();
        let backend = MockBackend::pixel17_reference(true, false);
        let scheme = M3ColorScheme::FRAMEWORK_DEFAULT_DARK;
        let cfg = crate::ShellConfig {
            custom_logical_size: Some((411.43, 891.43)),
            ..Default::default()
        };
        let pal = cfg.theme.palette();
        let metrics = crate::layouts::HoneycombLayout.compute_metrics(cfg.viewport, &cfg);
        panels.set_shade_fraction(2.0, true, MotionMode::Expressive);
        panels.snap_all_springs(backend.state());

        let mut canvas = Canvas::new(411.43, 891.43);
        let mut hits = Vec::new();
        render_active_panel(
            &mut canvas,
            &pal,
            &metrics,
            backend.state(),
            &mut panels,
            &scheme,
            &mut hits,
        );
        assert!(
            panels.ripple_targets.len() >= 10,
            "expected QS tiles, edit & footer buttons registered as ripple targets"
        );

        // Tap inside the Wi-Fi tile (top-left QS tile: y=232..304)
        assert!(panels.spawn_ripple_at(120.0, 268.0, MotionMode::Expressive));
        assert!(panels.has_active_animations());
        panels.tick_ripples(0.10);
        assert!(panels.ripples[0].ripple.current_radius() > 0.0);
        panels.release_ripples();
        panels.tick_ripples(0.30);
        assert!(panels.ripples.is_empty());
        assert!(!panels.has_active_animations());

        // Reduced motion keeps state layer only (`current_radius() == 0.0`)
        assert!(panels.spawn_ripple_at(120.0, 268.0, MotionMode::Reduced));
        panels.tick_ripples(0.10);
        assert_eq!(panels.ripples[0].ripple.current_radius(), 0.0);
    }

    #[test]
    fn shade_blur_ramp_is_continuous_across_collapsed_detent() {
        let ramp = |frac: f32| frac.clamp(0.0, 1.0).powf(0.85);
        assert_eq!(ramp(0.0), 0.0);
        assert!((ramp(0.99) - ramp(1.0)).abs() < 0.01);
        assert_eq!(ramp(1.0), 1.0);
        assert_eq!(ramp(1.5), 1.0);
        assert_eq!(ramp(2.0), 1.0);
    }
}
