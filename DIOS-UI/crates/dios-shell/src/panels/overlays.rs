//! Stock Pixel Android 17 System Overlays (P4):
//! - Right-docked vertical M3E Volume HUD (`60dp` capsule, `34dp` blur) + expanded Mixer Sheet
//! - Centered 3-button Power Menu (`264×318.1dp`, `28dp` radius, `34dp` blur)
//! - Floating bottom-left Screenshot Preview HUD (`34dp` blur, `28dp` radius)

use dios_ipc::{RingerMode, SystemState};
use dios_motion::{M3Spring, Spring1D};
use dios_tokens::{BlurTokens, FontFace, M3ColorScheme, MotionMode, Rect, Rgba, ScrimTokens};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, TextureId, draw_icon};

use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

// Canonical Pixel 17 overlay metrics (verified `SystemUI/res/values/dimens.xml:2228-2267` & `VolumeDialogSliderViewBinder.kt:224-238`)
pub const VOLUME_CAPSULE_W_DP: f32 = 60.0;
pub const VOLUME_CAPSULE_RIGHT_MARGIN_DP: f32 = 12.0;
pub const VOLUME_CAPSULE_PAD_DP: f32 = 6.0;
pub const VOLUME_COMPONENT_SPACING_DP: f32 = 4.0;
pub const VOLUME_CAPSULE_RADIUS_DP: f32 = 30.0;
pub const VOLUME_RINGER_BTN_DP: f32 = 48.0;
pub const VOLUME_SLIDER_W_DP: f32 = 40.0;
pub const VOLUME_SLIDER_H_DP: f32 = 254.0;
pub const VOLUME_THUMB_W_DP: f32 = 52.0;
pub const VOLUME_THUMB_H_DP: f32 = 4.0;
pub const VOLUME_MIXER_BTN_DP: f32 = 48.0;
pub const VOLUME_TRACK_GAP_DP: f32 = 6.0;
pub const VOLUME_TRACK_OUTER_RADIUS_DP: f32 = 12.0;
pub const VOLUME_TRACK_INNER_RADIUS_DP: f32 = 2.0;

pub const POWER_CARD_W_DP: f32 = 264.0;
pub const POWER_CARD_H_DP: f32 = 318.1;
pub const POWER_CARD_RADIUS_DP: f32 = 28.0;
pub const POWER_CARD_PAD_DP: f32 = 24.0;
pub const POWER_BTN_SIZE_DP: f32 = 96.0;

#[derive(Debug, Clone)]
pub struct VolumeOverlayState {
    pub visible: bool,
    pub mixer_open: bool,
    pub dragging_stream: Option<u8>,
    pub open_spring: Spring1D,
    pub mixer_spring: Spring1D,
    /// Critically-damped media slider spring (`VolumeSlider.kt:71`: k=1500, ζ=1.0).
    pub slider_value_spring: Spring1D,
    slider_spring_initialized: bool,
    pub ttl_sec: f32,
    pub stream_value_overrides: [Option<f32>; 4],
}

impl Default for VolumeOverlayState {
    fn default() -> Self {
        Self {
            visible: false,
            mixer_open: false,
            dragging_stream: None,
            // AOSP 17 `VolumeDialogViewBinder.kt:61-65`: SpringForce(700f, 0.9f)
            open_spring: Spring1D::settled(0.0, M3Spring::StandardSpatialDefault.params()),
            mixer_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
            slider_value_spring: Spring1D::settled(
                0.5,
                dios_motion::SpringParams {
                    stiffness: 1500.0,
                    damping: 2.0 * 1500.0_f32.sqrt(),
                },
            ),
            slider_spring_initialized: false,
            ttl_sec: 0.0,
            stream_value_overrides: [None; 4],
        }
    }
}

impl VolumeOverlayState {
    pub fn show(&mut self, mode: MotionMode, snap: bool) {
        self.visible = true;
        self.ttl_sec = 3.5;
        self.open_spring.params = M3Spring::StandardSpatialDefault.resolve(mode);
        if snap || mode == MotionMode::Reduced {
            self.open_spring.snap(1.0);
        } else {
            self.open_spring.set_target(1.0);
        }
    }

    pub fn open_mixer(&mut self, mode: MotionMode, snap: bool) {
        self.show(mode, snap);
        self.mixer_open = true;
        self.mixer_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        if snap || mode == MotionMode::Reduced {
            self.mixer_spring.snap(1.0);
        } else {
            self.mixer_spring.set_target(1.0);
        }
    }

    pub fn toggle_mixer(&mut self, mode: MotionMode) {
        if self.mixer_open {
            self.mixer_open = false;
            self.ttl_sec = 3.5;
            self.mixer_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
            if mode == MotionMode::Reduced {
                self.mixer_spring.snap(0.0);
            } else {
                self.mixer_spring.set_target(0.0);
            }
        } else {
            self.open_mixer(mode, false);
        }
    }

    pub fn close(&mut self, mode: MotionMode) {
        self.visible = false;
        self.mixer_open = false;
        self.dragging_stream = None;
        self.ttl_sec = 0.0;
        self.open_spring.params = M3Spring::StandardSpatialDefault.resolve(mode);
        self.mixer_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        if mode == MotionMode::Reduced {
            self.open_spring.snap(0.0);
            self.mixer_spring.snap(0.0);
        } else {
            self.open_spring.set_target(0.0);
            self.mixer_spring.set_target(0.0);
        }
    }

    pub fn is_visible(&self) -> bool {
        self.visible || self.open_spring.value > 0.02 || self.mixer_spring.value > 0.02
    }

    pub fn has_active_animations(&self) -> bool {
        self.dragging_stream.is_some()
            || !self.open_spring.is_settled()
            || !self.mixer_spring.is_settled()
            || (self.slider_spring_initialized && !self.slider_value_spring.is_settled())
    }

    pub fn sync_media_volume(&mut self, target: f32, mode: MotionMode) {
        let clamped = target.clamp(0.0, 1.0);
        if !self.slider_spring_initialized || mode == MotionMode::Reduced {
            self.slider_value_spring.snap(clamped);
            self.slider_spring_initialized = true;
        } else {
            self.slider_value_spring.set_target(clamped);
        }
    }

    pub fn effective_media_volume(&self, fallback: f32) -> f32 {
        if self.slider_spring_initialized {
            self.slider_value_spring.value.clamp(0.0, 1.0)
        } else {
            fallback.clamp(0.0, 1.0)
        }
    }

    pub fn tick(&mut self, dt_sec: f32, mode: MotionMode) {
        if self.visible && !self.mixer_open && self.dragging_stream.is_none() {
            self.ttl_sec -= dt_sec.max(0.0);
            if self.ttl_sec <= 0.0 {
                self.close(mode);
            }
        }
        self.open_spring.step_with_mode(dt_sec, mode);
        self.mixer_spring.step_with_mode(dt_sec, mode);
        if self.slider_spring_initialized {
            self.slider_value_spring.step_with_mode(dt_sec, mode);
        }
    }
}

#[derive(Debug, Clone)]
pub struct PowerMenuState {
    pub open: bool,
    pub open_spring: Spring1D,
}

impl Default for PowerMenuState {
    fn default() -> Self {
        Self {
            open: false,
            open_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
        }
    }
}

impl PowerMenuState {
    pub fn show(&mut self, mode: MotionMode, snap: bool) {
        self.open = true;
        self.open_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        if snap || mode == MotionMode::Reduced {
            self.open_spring.snap(1.0);
        } else {
            self.open_spring.set_target(1.0);
        }
    }

    pub fn close(&mut self, mode: MotionMode) {
        self.open = false;
        self.open_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        if mode == MotionMode::Reduced {
            self.open_spring.snap(0.0);
        } else {
            self.open_spring.set_target(0.0);
        }
    }

    pub fn is_visible(&self) -> bool {
        self.open || self.open_spring.value > 0.02
    }

    pub fn has_active_animations(&self) -> bool {
        !self.open_spring.is_settled()
    }

    pub fn tick(&mut self, dt_sec: f32, mode: MotionMode) {
        self.open_spring.step_with_mode(dt_sec, mode);
    }
}

#[derive(Debug, Clone)]
pub struct ScreenshotHudState {
    pub visible: bool,
    pub path: String,
    pub timestamp: String,
    pub thumbnail: Option<TextureId>,
    pub open_spring: Spring1D,
    pub ttl_sec: f32,
}

impl Default for ScreenshotHudState {
    fn default() -> Self {
        Self {
            visible: false,
            path: String::new(),
            timestamp: String::new(),
            thumbnail: None,
            open_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
            ttl_sec: 0.0,
        }
    }
}

impl ScreenshotHudState {
    pub fn show(&mut self, path: String, timestamp: String, mode: MotionMode, snap: bool) {
        self.visible = true;
        self.path = path;
        self.timestamp = timestamp;
        self.ttl_sec = 6.0;
        self.open_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        if snap || mode == MotionMode::Reduced {
            self.open_spring.snap(1.0);
        } else {
            self.open_spring.set_target(1.0);
        }
    }

    pub fn close(&mut self, mode: MotionMode) {
        self.visible = false;
        self.ttl_sec = 0.0;
        self.open_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        if mode == MotionMode::Reduced {
            self.open_spring.snap(0.0);
        } else {
            self.open_spring.set_target(0.0);
        }
    }

    pub fn is_visible(&self) -> bool {
        self.visible || self.open_spring.value > 0.02
    }

    pub fn has_active_animations(&self) -> bool {
        !self.open_spring.is_settled()
    }

    pub fn tick(&mut self, dt_sec: f32, mode: MotionMode) {
        if self.visible {
            self.ttl_sec -= dt_sec.max(0.0);
            if self.ttl_sec <= 0.0 {
                self.close(mode);
            }
        }
        self.open_spring.step_with_mode(dt_sec, mode);
    }
}

#[derive(Debug, Clone, Copy)]
struct OverlayPalette {
    card_bg: Rgba,
    card_tint: Rgba,
    btn_muted: Rgba,
    track_unfilled: Rgba,
    accent: Rgba,
    on_accent: Rgba,
    text_primary: Rgba,
    text_secondary: Rgba,
    emergency_bg: Rgba,
    emergency_fg: Rgba,
    border: Rgba,
}

impl OverlayPalette {
    fn from_scheme(scheme: &M3ColorScheme) -> Self {
        Self {
            card_bg: scheme.surface_container_low.with_alpha(242),
            card_tint: scheme
                .surface_effects
                .effect_3
                .with_alpha(if scheme.is_dark { 10 } else { 32 }),
            btn_muted: scheme.surface_container_high,
            track_unfilled: scheme.surface_container_high,
            accent: scheme.primary,
            on_accent: scheme.on_primary,
            text_primary: scheme.on_surface,
            text_secondary: scheme.on_surface_variant,
            emergency_bg: if scheme.is_dark {
                Rgba::from_rgb_hex(0xF25C54)
            } else {
                Rgba::from_rgb_hex(0xE0433E)
            },
            emergency_fg: if scheme.is_dark {
                Rgba::from_rgb_hex(0x1E0806)
            } else {
                Rgba::rgb(255, 255, 255)
            },
            border: Rgba::from_rgba(0, 0, 0, 0),
        }
    }
}

/// Renders the right-docked vertical Pixel 17 Volume HUD (`08_volume_hud.png`)
/// and, when expanded, the M3E Volume Mixer sheet.
pub fn render_volume_overlay(
    canvas: &mut Canvas,
    metrics: &LayoutMetrics,
    state: &SystemState,
    vol_state: &VolumeOverlayState,
    scheme: &M3ColorScheme,
    hits: &mut Vec<HitRegion>,
) {
    if !vol_state.is_visible() {
        return;
    }

    let op = OverlayPalette::from_scheme(scheme);
    let vp = metrics.viewport;
    let mixer_t = vol_state.mixer_spring.value.clamp(0.0, 1.0);

    // 1. Compact right-docked vertical capsule (fades away cleanly when mixer sheet opens)
    let capsule_t = (vol_state.open_spring.value * (1.0 - mixer_t * 0.85)).clamp(0.0, 1.0);
    if capsule_t > 0.02 && mixer_t < 0.75 {
        let slider_h = VOLUME_SLIDER_H_DP.min((vp.h - 190.0).max(96.0));
        let cap_h = VOLUME_CAPSULE_PAD_DP
            + VOLUME_RINGER_BTN_DP
            + VOLUME_COMPONENT_SPACING_DP
            + slider_h
            + VOLUME_COMPONENT_SPACING_DP
            + VOLUME_MIXER_BTN_DP
            + VOLUME_CAPSULE_PAD_DP;
        let slide_x = (1.0 - capsule_t) * (VOLUME_CAPSULE_W_DP + VOLUME_CAPSULE_RIGHT_MARGIN_DP);
        let cap_x = vp.x + vp.w - VOLUME_CAPSULE_RIGHT_MARGIN_DP - VOLUME_CAPSULE_W_DP + slide_x;
        let max_y = (vp.h - cap_h - 24.0).max(16.0);
        let min_y = 52.0_f32.min(max_y);
        let cap_y = vp.y + (vp.h * 0.56 - cap_h * 0.5).clamp(min_y, max_y);
        let cap_rect = Rect::new(cap_x, cap_y, VOLUME_CAPSULE_W_DP, cap_h);

        // Tap outside capsule dismisses the HUD; tapping capsule padding absorbs the tap.
        hits.push(HitRegion {
            rect: vp,
            action: HitAction::VolumeClose,
        });
        hits.push(HitRegion {
            rect: cap_rect,
            action: HitAction::NoOp,
        });

        canvas.backdrop_blur_layered(
            cap_rect,
            [VOLUME_CAPSULE_RADIUS_DP; 4],
            BlurTokens::VOLUME_DIALOG_DP * capsule_t,
            op.card_bg.with_alpha_f32(capsule_t),
            op.card_tint.with_alpha_f32(capsule_t),
        );

        // Top circular Ringer-Mode button (48dp)
        let ringer_x = cap_x + (VOLUME_CAPSULE_W_DP - VOLUME_RINGER_BTN_DP) * 0.5;
        let ringer_y = cap_y + VOLUME_CAPSULE_PAD_DP;
        let ringer_rect = Rect::new(
            ringer_x,
            ringer_y,
            VOLUME_RINGER_BTN_DP,
            VOLUME_RINGER_BTN_DP,
        );
        let (ringer_bg, ringer_fg, ringer_icon) = match state.audio.ringer_mode {
            RingerMode::Normal => (op.accent, op.on_accent, CarbonIcon::Bell),
            RingerMode::Vibrate => (op.accent, op.on_accent, CarbonIcon::BellVibrate),
            RingerMode::Silent => (op.btn_muted, op.text_secondary, CarbonIcon::BellOff),
        };
        canvas.fill_rounded_rect(
            ringer_rect,
            [VOLUME_RINGER_BTN_DP * 0.5; 4],
            ringer_bg.with_alpha_f32(capsule_t),
        );
        draw_icon(
            canvas,
            ringer_icon,
            ringer_rect.x + (VOLUME_RINGER_BTN_DP - 22.0) * 0.5,
            ringer_rect.y + (VOLUME_RINGER_BTN_DP - 22.0) * 0.5,
            22.0,
            ringer_fg.with_alpha_f32(capsule_t),
        );
        hits.push(HitRegion {
            rect: ringer_rect,
            action: HitAction::VolumeCycleRinger,
        });

        // Vertical M3E media volume slider (40dp track, 52×4dp thumb, 6dp gap, 12dp/2dp radii)
        let slider_x = cap_x + (VOLUME_CAPSULE_W_DP - VOLUME_SLIDER_W_DP) * 0.5;
        let slider_y = ringer_y + VOLUME_RINGER_BTN_DP + VOLUME_COMPONENT_SPACING_DP;
        let raw_vol = vol_state.stream_value_overrides[0]
            .unwrap_or(state.audio.media_volume)
            .clamp(0.0, 1.0);
        let vol = if vol_state.dragging_stream == Some(0) {
            raw_vol
        } else {
            vol_state.effective_media_volume(raw_vol)
        };
        let thumb_gap = VOLUME_TRACK_GAP_DP;
        let total_gap = VOLUME_THUMB_H_DP + thumb_gap * 2.0;
        let usable_h = (slider_h - total_gap).max(16.0);
        let fill_h = usable_h * vol;
        let unfilled_h = (usable_h - fill_h).max(0.0);
        let thumb_y = slider_y + unfilled_h + thumb_gap;

        if unfilled_h >= 2.0 {
            canvas.fill_rounded_rect(
                Rect::new(slider_x, slider_y, VOLUME_SLIDER_W_DP, unfilled_h),
                [
                    VOLUME_TRACK_OUTER_RADIUS_DP,
                    VOLUME_TRACK_OUTER_RADIUS_DP,
                    VOLUME_TRACK_INNER_RADIUS_DP,
                    VOLUME_TRACK_INNER_RADIUS_DP,
                ],
                op.track_unfilled.with_alpha_f32(capsule_t),
            );
        }

        // Crisp horizontal thumb line (52dp wide × 4dp tall)
        let thumb_x = cap_x + (VOLUME_CAPSULE_W_DP - VOLUME_THUMB_W_DP) * 0.5;
        canvas.fill_rounded_rect(
            Rect::new(thumb_x, thumb_y, VOLUME_THUMB_W_DP, VOLUME_THUMB_H_DP),
            [VOLUME_THUMB_H_DP * 0.5; 4],
            op.accent.with_alpha_f32(capsule_t),
        );

        let fill_y = thumb_y + VOLUME_THUMB_H_DP + thumb_gap;
        if fill_h >= 2.0 {
            canvas.fill_rounded_rect(
                Rect::new(slider_x, fill_y, VOLUME_SLIDER_W_DP, fill_h),
                [
                    VOLUME_TRACK_INNER_RADIUS_DP,
                    VOLUME_TRACK_INNER_RADIUS_DP,
                    VOLUME_TRACK_OUTER_RADIUS_DP,
                    VOLUME_TRACK_OUTER_RADIUS_DP,
                ],
                op.accent.with_alpha_f32(capsule_t),
            );
        }
        // Pixel 17 parity (`06_volume_hud.png`): 20dp MusicNote sits at top of inactive track,
        // falling back inside the filled track only when volume is near 100%.
        let note_sz = 20.0;
        let (note_y, note_col) = if unfilled_h >= 30.0 {
            (slider_y + 10.0, op.text_primary)
        } else {
            (fill_y + 10.0, op.on_accent)
        };
        draw_icon(
            canvas,
            CarbonIcon::MusicNote,
            slider_x + (VOLUME_SLIDER_W_DP - note_sz) * 0.5,
            note_y,
            note_sz,
            note_col.with_alpha_f32(capsule_t),
        );

        // Generous horizontal hit area covering full capsule width
        hits.push(HitRegion {
            rect: Rect::new(cap_x, slider_y, VOLUME_CAPSULE_W_DP, slider_h),
            action: HitAction::VolumeOverlayDrag,
        });

        // Bottom Mixer button (48dp)
        let mixer_btn_x = cap_x + (VOLUME_CAPSULE_W_DP - VOLUME_MIXER_BTN_DP) * 0.5;
        let mixer_btn_y = slider_y + slider_h + VOLUME_COMPONENT_SPACING_DP;
        let mixer_rect = Rect::new(
            mixer_btn_x,
            mixer_btn_y,
            VOLUME_MIXER_BTN_DP,
            VOLUME_MIXER_BTN_DP,
        );
        draw_icon(
            canvas,
            CarbonIcon::Sliders,
            mixer_rect.x + (VOLUME_MIXER_BTN_DP - 24.0) * 0.5,
            mixer_rect.y + (VOLUME_MIXER_BTN_DP - 24.0) * 0.5,
            24.0,
            op.accent.with_alpha_f32(capsule_t),
        );
        hits.push(HitRegion {
            rect: mixer_rect,
            action: HitAction::VolumeToggleMixer,
        });
    }

    // 2. Expanded M3E Volume Mixer Sheet
    if mixer_t > 0.02 {
        canvas.fill_rect(vp, Rgba::from_rgba(0, 0, 0, (120.0 * mixer_t) as u8));
        hits.push(HitRegion {
            rect: vp,
            action: HitAction::VolumeClose,
        });

        let sheet_w = 379.4_f32.min(vp.w - 32.0);
        let sheet_h = 488.0_f32.min(vp.h - 72.0);
        let sheet_x = vp.x + (vp.w - sheet_w) * 0.5;
        let sheet_y = vp.y + vp.h - 24.0 - 16.0 - sheet_h + (1.0 - mixer_t) * 60.0;
        let sheet_rect = Rect::new(sheet_x, sheet_y, sheet_w, sheet_h);

        canvas.backdrop_blur_layered(
            sheet_rect,
            [28.0; 4],
            BlurTokens::VOLUME_DIALOG_DP * mixer_t,
            op.card_bg.with_alpha_f32(mixer_t),
            op.card_tint.with_alpha_f32(mixer_t),
        );
        canvas.stroke_rounded_rect(
            sheet_rect,
            [28.0; 4],
            1.0,
            op.border.with_alpha_f32(mixer_t),
        );
        // Absorb clicks inside sheet body
        hits.push(HitRegion {
            rect: sheet_rect,
            action: HitAction::NoOp,
        });

        // Header
        canvas.draw_text(
            Rect::new(sheet_x + 24.0, sheet_y + 20.0, 200.0, 28.0),
            "Sound & vibration",
            FontFace::PlexSansMedium,
            20.0,
            op.text_primary.with_alpha_f32(mixer_t),
            TextAlign::Left,
        );

        // 3-way Ringer Mode segmented pill
        let seg_y = sheet_y + 58.0;
        let seg_w = (sheet_w - 48.0 - 8.0) / 3.0;
        let modes = [
            (RingerMode::Normal, CarbonIcon::Bell),
            (RingerMode::Vibrate, CarbonIcon::BellVibrate),
            (RingerMode::Silent, CarbonIcon::BellOff),
        ];
        for (i, (mode, icon)) in modes.iter().enumerate() {
            let active = state.audio.ringer_mode == *mode;
            let bx = sheet_x + 24.0 + i as f32 * (seg_w + 4.0);
            let br = Rect::new(bx, seg_y, seg_w, 40.0);
            let bg = if active { op.accent } else { op.btn_muted };
            let fg = if active {
                op.on_accent
            } else {
                op.text_primary
            };
            canvas.fill_rounded_rect(br, [20.0; 4], bg.with_alpha_f32(mixer_t));
            draw_icon(
                canvas,
                *icon,
                bx + 12.0,
                seg_y + 11.0,
                18.0,
                fg.with_alpha_f32(mixer_t),
            );
            canvas.draw_text(
                Rect::new(bx + 32.0, seg_y + 10.0, seg_w - 38.0, 20.0),
                mode.label(),
                FontFace::PlexSansMedium,
                13.0,
                fg.with_alpha_f32(mixer_t),
                TextAlign::Left,
            );
            hits.push(HitRegion {
                rect: br,
                action: HitAction::VolumeSetRinger(*mode),
            });
        }

        // 4 Horizontal M3E stream sliders (Media, Call, Ring, Alarm)
        let streams = [
            (
                0u8,
                "Media",
                CarbonIcon::MusicNote,
                vol_state.stream_value_overrides[0].unwrap_or(state.audio.media_volume),
            ),
            (
                1u8,
                "Call",
                CarbonIcon::Phone,
                vol_state.stream_value_overrides[1].unwrap_or(state.audio.call_volume),
            ),
            (
                2u8,
                "Ring",
                CarbonIcon::Bell,
                vol_state.stream_value_overrides[2].unwrap_or(state.audio.ring_volume),
            ),
            (
                3u8,
                "Alarm",
                CarbonIcon::Alarm,
                vol_state.stream_value_overrides[3].unwrap_or(state.audio.alarm_volume),
            ),
        ];
        let mut sy = seg_y + 56.0;
        for (idx, label, icon, value) in streams {
            canvas.draw_text(
                Rect::new(sheet_x + 24.0, sy, 140.0, 18.0),
                label,
                FontFace::PlexSansMedium,
                13.5,
                op.text_primary.with_alpha_f32(mixer_t),
                TextAlign::Left,
            );
            canvas.draw_text(
                Rect::new(sheet_x + sheet_w - 76.0, sy, 52.0, 18.0),
                format!("{}%", (value.clamp(0.0, 1.0) * 100.0).round() as u32),
                FontFace::PlexSansMedium,
                13.0,
                op.text_secondary.with_alpha_f32(mixer_t),
                TextAlign::Right,
            );

            // AOSP 17 `VolumeSlider.kt:244-250`: 40dp track, 4×52dp thumb, 6dp gap, 24dp icon
            let tr = Rect::new(sheet_x + 24.0, sy + 24.0, sheet_w - 48.0, 40.0);
            let v = value.clamp(0.0, 1.0);
            let thumb_w = 4.0;
            let gap = VOLUME_TRACK_GAP_DP;
            let usable = (tr.w - thumb_w - gap * 2.0).max(16.0);
            let fill_w = usable * v;
            let unfill_x = tr.x + fill_w + gap + thumb_w + gap;
            let unfill_w = (tr.x + tr.w - unfill_x).max(0.0);

            if fill_w >= 2.0 {
                canvas.fill_rounded_rect(
                    Rect::new(tr.x, tr.y, fill_w, tr.h),
                    [
                        VOLUME_TRACK_OUTER_RADIUS_DP,
                        VOLUME_TRACK_INNER_RADIUS_DP,
                        VOLUME_TRACK_INNER_RADIUS_DP,
                        VOLUME_TRACK_OUTER_RADIUS_DP,
                    ],
                    op.accent.with_alpha_f32(mixer_t),
                );
            }
            canvas.fill_rounded_rect(
                Rect::new(tr.x + fill_w + gap, tr.y - 6.0, thumb_w, 52.0),
                [2.0; 4],
                op.accent.with_alpha_f32(mixer_t),
            );
            if unfill_w >= 2.0 {
                canvas.fill_rounded_rect(
                    Rect::new(unfill_x, tr.y, unfill_w, tr.h),
                    [
                        VOLUME_TRACK_INNER_RADIUS_DP,
                        VOLUME_TRACK_OUTER_RADIUS_DP,
                        VOLUME_TRACK_OUTER_RADIUS_DP,
                        VOLUME_TRACK_INNER_RADIUS_DP,
                    ],
                    op.track_unfilled.with_alpha_f32(mixer_t),
                );
            }
            let icon_col = if fill_w >= 40.0 {
                op.on_accent
            } else {
                op.accent
            };
            draw_icon(
                canvas,
                icon,
                tr.x + 8.0,
                tr.y + 8.0,
                24.0,
                icon_col.with_alpha_f32(mixer_t),
            );
            hits.push(HitRegion {
                rect: Rect::new(tr.x, tr.y - 6.0, tr.w, tr.h + 12.0),
                action: HitAction::VolumeMixerDrag(idx),
            });
            sy += 72.0;
        }

        // Bottom row: Live Caption toggle pill + Done pill
        let foot_y = sheet_y + sheet_h - 62.0;
        let lc_on = state.audio.live_caption_enabled;
        let lc_rect = Rect::new(sheet_x + 24.0, foot_y, 168.0, 44.0);
        canvas.fill_rounded_rect(
            lc_rect,
            [22.0; 4],
            (if lc_on { op.accent } else { op.btn_muted }).with_alpha_f32(mixer_t),
        );
        let lc_fg = if lc_on { op.on_accent } else { op.text_primary };
        draw_icon(
            canvas,
            CarbonIcon::Captions,
            lc_rect.x + 14.0,
            lc_rect.y + 13.0,
            18.0,
            lc_fg.with_alpha_f32(mixer_t),
        );
        canvas.draw_text(
            Rect::new(lc_rect.x + 38.0, lc_rect.y + 13.0, 120.0, 20.0),
            "Live Caption",
            FontFace::PlexSansMedium,
            13.5,
            lc_fg.with_alpha_f32(mixer_t),
            TextAlign::Left,
        );
        hits.push(HitRegion {
            rect: lc_rect,
            action: HitAction::VolumeToggleLiveCaption,
        });

        let done_rect = Rect::new(sheet_x + sheet_w - 24.0 - 92.0, foot_y, 92.0, 44.0);
        canvas.fill_rounded_rect(done_rect, [22.0; 4], op.accent.with_alpha_f32(mixer_t));
        canvas.draw_text(
            Rect::new(done_rect.x, done_rect.y + 13.0, done_rect.w, 20.0),
            "Done",
            FontFace::PlexSansMedium,
            14.0,
            op.on_accent.with_alpha_f32(mixer_t),
            TextAlign::Center,
        );
        hits.push(HitRegion {
            rect: done_rect,
            action: HitAction::VolumeClose,
        });
    }
}

/// Renders the centered 3-button Stock Pixel 17 Power Menu (`09_power_menu.png`).
pub fn render_power_menu(
    canvas: &mut Canvas,
    metrics: &LayoutMetrics,
    menu: &PowerMenuState,
    scheme: &M3ColorScheme,
    hits: &mut Vec<HitRegion>,
) {
    if !menu.is_visible() {
        return;
    }
    let t = menu.open_spring.value.clamp(0.0, 1.0);
    let op = OverlayPalette::from_scheme(scheme);
    let vp = metrics.viewport;

    // Dim scrim behind card (Theme.SystemUI.Dialog.GlobalActionsLite: backgroundDimAmount=0.6)
    canvas.fill_rect(
        vp,
        Rgba::from_rgba(
            0,
            0,
            0,
            (255.0 * ScrimTokens::POWER_MENU_SCRIM_ALPHA * t) as u8,
        ),
    );
    hits.push(HitRegion {
        rect: vp,
        action: HitAction::ClosePowerMenu,
    });

    let scale = 0.94 + 0.06 * t;
    let card_w = POWER_CARD_W_DP * scale;
    let card_h = POWER_CARD_H_DP * scale;
    let card_x = vp.x + (vp.w - card_w) * 0.5;
    let card_y = vp.y + (vp.h - card_h) * 0.5;
    let card_rect = Rect::new(card_x, card_y, card_w, card_h);

    canvas.backdrop_blur_layered(
        card_rect,
        [POWER_CARD_RADIUS_DP; 4],
        BlurTokens::GLOBAL_ACTIONS_DP * t,
        op.card_bg.with_alpha_f32(t),
        op.card_tint.with_alpha_f32(t),
    );
    canvas.stroke_rounded_rect(
        card_rect,
        [POWER_CARD_RADIUS_DP; 4],
        1.0,
        op.border.with_alpha_f32(t),
    );
    hits.push(HitRegion {
        rect: card_rect,
        action: HitAction::NoOp,
    });

    let pad = POWER_CARD_PAD_DP * scale;
    let btn_sz = POWER_BTN_SIZE_DP * scale;
    let col_gap = (card_w - pad * 2.0 - btn_sz * 2.0).max(16.0);
    let top_y = card_y + pad;

    let draw_action = |canvas: &mut Canvas,
                       hits: &mut Vec<HitRegion>,
                       x: f32,
                       y: f32,
                       bg: Rgba,
                       fg: Rgba,
                       icon: CarbonIcon,
                       label: &str,
                       action: HitAction| {
        let br = Rect::new(x, y, btn_sz, btn_sz);
        canvas.fill_rounded_rect(br, [btn_sz * 0.5; 4], bg.with_alpha_f32(t));
        let icon_sz = 26.0 * scale;
        draw_icon(
            canvas,
            icon,
            br.x + (btn_sz - icon_sz) * 0.5,
            br.y + (btn_sz - icon_sz) * 0.5,
            icon_sz,
            fg.with_alpha_f32(t),
        );
        canvas.draw_text(
            Rect::new(br.x - 8.0, br.y + btn_sz + 8.0 * scale, btn_sz + 16.0, 22.0),
            label,
            FontFace::PlexSansMedium,
            14.0,
            op.text_primary.with_alpha_f32(t),
            TextAlign::Center,
        );
        hits.push(HitRegion {
            rect: Rect::new(br.x, br.y, btn_sz, btn_sz + 30.0),
            action,
        });
    };

    // Row 1: Emergency (coral red) + Power off
    draw_action(
        canvas,
        hits,
        card_x + pad,
        top_y,
        op.emergency_bg,
        op.emergency_fg,
        CarbonIcon::EmergencyStar,
        "Emergency",
        HitAction::PowerMenuEmergency,
    );
    draw_action(
        canvas,
        hits,
        card_x + pad + btn_sz + col_gap,
        top_y,
        op.btn_muted,
        op.text_primary,
        CarbonIcon::Power,
        "Power off",
        HitAction::PowerMenuPowerOff,
    );

    // Row 2: Restart (centered)
    let bot_x = card_x + (card_w - btn_sz) * 0.5;
    let bot_y = top_y + btn_sz + 48.0 * scale;
    draw_action(
        canvas,
        hits,
        bot_x,
        bot_y,
        op.btn_muted,
        op.text_primary,
        CarbonIcon::Restart,
        "Restart",
        HitAction::PowerMenuRestart,
    );
}

/// Renders the floating bottom-left Screenshot Preview HUD (P4).
pub fn render_screenshot_hud(
    canvas: &mut Canvas,
    metrics: &LayoutMetrics,
    shot: &ScreenshotHudState,
    scheme: &M3ColorScheme,
    hits: &mut Vec<HitRegion>,
) {
    if !shot.is_visible() {
        return;
    }
    let t = shot.open_spring.value.clamp(0.0, 1.0);
    let op = OverlayPalette::from_scheme(scheme);
    let vp = metrics.viewport;

    let card_w = 246.0_f32.min(vp.w - 32.0);
    let card_h = 188.0;
    let slide_x = (1.0 - t) * -(card_w + 24.0);
    let card_x = vp.x + 16.0 + slide_x;
    let card_y = vp.y + vp.h - 24.0 - 16.0 - card_h;
    let card_rect = Rect::new(card_x, card_y, card_w, card_h);

    canvas.backdrop_blur_layered(
        card_rect,
        [28.0; 4],
        BlurTokens::VOLUME_DIALOG_DP * t,
        op.card_bg.with_alpha_f32(t),
        op.card_tint.with_alpha_f32(t),
    );
    canvas.stroke_rounded_rect(card_rect, [28.0; 4], 1.0, op.border.with_alpha_f32(t));

    // Left thumbnail preview frame (80×164dp)
    let thumb_rect = Rect::new(card_x + 12.0, card_y + 12.0, 80.0, 164.0);
    if let Some(tex_id) = shot.thumbnail {
        canvas.draw_image(
            thumb_rect,
            tex_id,
            [16.0; 4],
            Rgba::rgb(255, 255, 255).with_alpha_f32(t),
        );
    } else {
        // Clean miniature Pixel-17 screen preview fallback
        canvas.fill_rounded_rect(
            thumb_rect,
            [16.0; 4],
            Rgba::from_rgb_hex(0x282018).with_alpha_f32(t),
        );
        canvas.fill_rounded_rect(
            Rect::new(thumb_rect.x + 8.0, thumb_rect.y + 12.0, 64.0, 26.0),
            [8.0; 4],
            op.accent.with_alpha_f32(0.85 * t),
        );
        canvas.fill_rounded_rect(
            Rect::new(thumb_rect.x + 8.0, thumb_rect.y + 46.0, 64.0, 44.0),
            [10.0; 4],
            Rgba::from_rgb_hex(0x3B2E22).with_alpha_f32(t),
        );
        canvas.fill_rounded_rect(
            Rect::new(thumb_rect.x + 8.0, thumb_rect.y + 98.0, 29.0, 29.0),
            [14.5; 4],
            Rgba::from_rgb_hex(0x4E3D2D).with_alpha_f32(t),
        );
        canvas.fill_rounded_rect(
            Rect::new(thumb_rect.x + 43.0, thumb_rect.y + 98.0, 29.0, 29.0),
            [14.5; 4],
            op.accent.with_alpha_f32(0.75 * t),
        );
        canvas.fill_rounded_rect(
            Rect::new(thumb_rect.x + 10.0, thumb_rect.y + 142.0, 60.0, 12.0),
            [6.0; 4],
            Rgba::from_rgb_hex(0x47382A).with_alpha_f32(t),
        );
    }
    canvas.stroke_rounded_rect(
        thumb_rect,
        [16.0; 4],
        1.5,
        op.accent.with_alpha_f32(0.65 * t),
    );

    // Dismiss × button top-left corner of thumbnail
    let close_rect = Rect::new(thumb_rect.x - 4.0, thumb_rect.y - 4.0, 24.0, 24.0);
    canvas.fill_rounded_rect(
        close_rect,
        [12.0; 4],
        Rgba::from_rgb_hex(0x3B2E22).with_alpha_f32(t),
    );
    draw_icon(
        canvas,
        CarbonIcon::Close,
        close_rect.x + 5.0,
        close_rect.y + 5.0,
        14.0,
        op.text_primary.with_alpha_f32(t),
    );
    hits.push(HitRegion {
        rect: close_rect,
        action: HitAction::ScreenshotDismiss,
    });

    // Right stacked action pills
    let pill_x = thumb_rect.x + thumb_rect.w + 12.0;
    let pill_w = card_x + card_w - 12.0 - pill_x;
    let actions = [
        (CarbonIcon::Share, "Share", HitAction::ScreenshotShare),
        (CarbonIcon::EditPen, "Edit", HitAction::ScreenshotEdit),
        (
            CarbonIcon::CaptureMore,
            "Capture more",
            HitAction::ScreenshotCaptureMore,
        ),
        (CarbonIcon::Trash, "Delete", HitAction::ScreenshotDelete),
    ];
    for (i, (icon, label, action)) in actions.iter().enumerate() {
        let py = card_y + 14.0 + i as f32 * 41.0;
        let pr = Rect::new(pill_x, py, pill_w, 35.0);
        let is_del = matches!(action, HitAction::ScreenshotDelete);
        canvas.fill_rounded_rect(
            pr,
            [17.5; 4],
            (if is_del {
                Rgba::from_rgba(242, 92, 84, 38)
            } else {
                op.btn_muted
            })
            .with_alpha_f32(t),
        );
        let fg = if is_del {
            op.emergency_bg
        } else {
            op.text_primary
        };
        draw_icon(
            canvas,
            *icon,
            pr.x + 11.0,
            pr.y + 9.5,
            16.0,
            fg.with_alpha_f32(t),
        );
        canvas.draw_text(
            Rect::new(pr.x + 33.0, pr.y + 9.0, pr.w - 40.0, 18.0),
            *label,
            FontFace::PlexSansMedium,
            12.5,
            fg.with_alpha_f32(t),
            TextAlign::Left,
        );
        hits.push(HitRegion {
            rect: pr,
            action: *action,
        });
    }
}
