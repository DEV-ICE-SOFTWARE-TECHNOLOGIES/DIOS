//! Stock Pixel 7 Pro (`cheetah`) Android 17 display, safe-area, geometry,
//! M3E corner-radius, spacing, and Dual-Kawase blur tokens (Stufe 1 parity).
//!
//! Sourced verbatim from `PIXEL17-PARITY/01-design-tokens-spec.toml`
//! (`CP4A.261205.008.B2`, SDK 37 / 37.2).

use serde::{Deserialize, Serialize};

use crate::Ibm2xGrid;

/// Dual resolution presets matching the Pixel 7 Pro hardware & dump screenshots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Pixel17DisplayMode {
    /// Active dump mode (`1080×2340 @ 420dpi`, exact `2.625x`).
    Fhd420,
    /// Native QHD+ hardware mode (`1440×3120 @ 560dpi`, exact `3.5x`).
    #[default]
    Qhd560,
}

impl Pixel17DisplayMode {
    pub const fn dimensions_px(self) -> (u32, u32) {
        match self {
            Self::Fhd420 => (
                Pixel17Display::DUMP_WIDTH_PX,
                Pixel17Display::DUMP_HEIGHT_PX,
            ),
            Self::Qhd560 => (
                Pixel17Display::NATIVE_WIDTH_PX,
                Pixel17Display::NATIVE_HEIGHT_PX,
            ),
        }
    }

    pub const fn density_dpi(self) -> u32 {
        match self {
            Self::Fhd420 => Pixel17Display::DUMP_DENSITY_DPI,
            Self::Qhd560 => Pixel17Display::NATIVE_DENSITY_DPI,
        }
    }

    pub const fn density_scale(self) -> f32 {
        match self {
            Self::Fhd420 => Pixel17Display::DUMP_DENSITY_SCALE,
            Self::Qhd560 => Pixel17Display::NATIVE_DENSITY_SCALE,
        }
    }

    pub fn logical_viewport_dp(self) -> (f32, f32) {
        let (w, h) = self.dimensions_px();
        let dpi = self.density_dpi();
        (
            Pixel17Display::px_to_dp(w as f32, dpi),
            Pixel17Display::px_to_dp(h as f32, dpi),
        )
    }

    pub fn from_slug(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "pixel17-fhd" | "fhd" | "fhd420" | "1080x2340" => Some(Self::Fhd420),
            "pixel17-qhd" | "qhd" | "qhd560" | "1440x3120" => Some(Self::Qhd560),
            _ => None,
        }
    }
}

/// Verified display, cutout, corner, and system-bar constants for Pixel 7 Pro (`cheetah`).
pub struct Pixel17Display;

impl Pixel17Display {
    pub const DUMP_WIDTH_PX: u32 = 1080;
    pub const DUMP_HEIGHT_PX: u32 = 2340;
    pub const DUMP_DENSITY_DPI: u32 = 420;
    pub const DUMP_DENSITY_SCALE: f32 = 2.625;

    pub const NATIVE_WIDTH_PX: u32 = 1440;
    pub const NATIVE_HEIGHT_PX: u32 = 3120;
    pub const NATIVE_DENSITY_DPI: u32 = 560;
    pub const NATIVE_DENSITY_SCALE: f32 = 3.5;

    pub const LOGICAL_WIDTH_DP: f32 = 1080.0 / 2.625; // 411.42856
    pub const LOGICAL_HEIGHT_DP: f32 = 2340.0 / 2.625; // 891.4286
    pub const SMALLEST_WIDTH_DP: f32 = 411.0;

    pub const RENDER_REFRESH_HZ: f32 = 120.0;
    pub const SUPPORTED_REFRESH_HZ: [f32; 6] = [120.0, 60.0, 40.0, 30.0, 24.0, 20.0];
    pub const HDR_MAX_LUMINANCE_NITS: f32 = 1000.0;
    pub const HDR_MAX_AVG_LUMINANCE_NITS: f32 = 120.0;
    pub const HDR_MIN_LUMINANCE_NITS: f32 = 0.0005;

    // Safe areas & system bar insets
    pub const STATUS_BAR_INSET_PX_420: u32 = 108;
    pub const STATUS_BAR_INSET_DP: f32 = 41.14;
    pub const STATUS_BAR_HEIGHT_DEFAULT_DP: f32 = 36.0;
    pub const STATUS_BAR_PADDING_START_DP: f32 = 6.0;
    pub const STATUS_BAR_PADDING_END_DP: f32 = 6.0;

    pub const NAV_BAR_MODE_DEFAULT: u32 = 2; // gestural
    pub const NAV_BAR_HEIGHT_GESTURAL_PX_420: u32 = 63;
    pub const NAV_BAR_HEIGHT_GESTURAL_DP: f32 = 24.0;
    pub const NAV_BAR_GESTURE_HEIGHT_DP: f32 = 32.0;
    pub const NAV_BAR_FRAME_HEIGHT_DP: f32 = 48.0;
    pub const NAV_BAR_HEIGHT_3BUTTON_DP: f32 = 56.0;
    pub const BACK_GESTURE_INSET_PX_420: u32 = 78;
    pub const BACK_GESTURE_INSET_DP: f32 = 30.0;
    pub const MANDATORY_TOP_GESTURE_INSET_PX_420: u32 = 140;
    pub const MANDATORY_TOP_GESTURE_INSET_DP: f32 = 53.33;

    // Gestural home handle
    pub const HOME_HANDLE_WIDTH_DP: f32 = 108.0;
    pub const HOME_HANDLE_ANIM_EXTRA_WIDTH_DP: f32 = 20.0;
    pub const HOME_HANDLE_ANIM_SHRINK_WIDTH_DP: f32 = 16.0;
    pub const HOME_HANDLE_ANIM_EXTRA_HEIGHT_DP: f32 = 4.0;
    /// Verified from `NavigationHandle.java`: `height = navigation_handle_radius * 2` (`2dp * 2`).
    pub const HOME_HANDLE_THICKNESS_DP: f32 = 4.0;
    /// Verified from `SystemUI/res/values/dimens.xml`: `navigation_handle_bottom`.
    pub const HOME_HANDLE_BOTTOM_DP: f32 = 10.0;

    // Punch-hole cutout
    pub const CUTOUT_TOP_INSET_PX_420: u32 = 108;
    pub const CUTOUT_TOP_INSET_DP: f32 = 41.14;
    pub const CUTOUT_CENTER_X_DP: f32 = 720.0 / 3.5;
    pub const CUTOUT_CENTER_Y_DP: f32 = 72.0 / 3.5;
    pub const CUTOUT_RADIUS_DP: f32 = 12.29;
    pub const CUTOUT_DIAMETER_DP: f32 = 24.57;

    // Uniform physical display corner radius
    pub const DISPLAY_CORNER_RADIUS_PX_420: u32 = 50;
    pub const DISPLAY_CORNER_RADIUS_DP: f32 = 19.05;

    pub const fn px_to_dp(px: f32, dpi: u32) -> f32 {
        px * 160.0 / (dpi as f32)
    }

    pub const fn dp_to_px(dp: f32, dpi: u32) -> f32 {
        dp * (dpi as f32) / 160.0
    }

    /// Exact scale factor for known Pixel 7 Pro resolutions, falling back to `Ibm2xGrid`.
    pub fn scale_for_resolution(width_px: u32, height_px: u32) -> f32 {
        match (width_px, height_px) {
            (Self::DUMP_WIDTH_PX, Self::DUMP_HEIGHT_PX) => Self::DUMP_DENSITY_SCALE,
            (Self::NATIVE_WIDTH_PX, Self::NATIVE_HEIGHT_PX) => Self::NATIVE_DENSITY_SCALE,
            _ => Ibm2xGrid::dp_for_resolution(width_px, height_px),
        }
    }
}

/// Independent per-corner radii `[tl, tr, br, bl]` in logical dp.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct CornerRadii {
    pub tl: f32,
    pub tr: f32,
    pub br: f32,
    pub bl: f32,
}

impl CornerRadii {
    pub const ZERO: Self = Self::uniform(0.0);

    pub const fn new(tl: f32, tr: f32, br: f32, bl: f32) -> Self {
        Self { tl, tr, br, bl }
    }

    pub const fn uniform(r: f32) -> Self {
        Self {
            tl: r,
            tr: r,
            br: r,
            bl: r,
        }
    }

    pub const fn top(r: f32) -> Self {
        Self {
            tl: r,
            tr: r,
            br: 0.0,
            bl: 0.0,
        }
    }

    pub const fn bottom(r: f32) -> Self {
        Self {
            tl: 0.0,
            tr: 0.0,
            br: r,
            bl: r,
        }
    }

    pub fn pill(width: f32, height: f32) -> Self {
        Self::uniform(width.min(height) * 0.5)
    }

    /// Segmented M3E card-stack radii (`outer` at stack ends, `inner` between adjacent items).
    pub const fn segmented(index: usize, count: usize, outer: f32, inner: f32) -> Self {
        if count <= 1 {
            Self::uniform(outer)
        } else if index == 0 {
            Self::new(outer, outer, inner, inner)
        } else if index + 1 >= count {
            Self::new(inner, inner, outer, outer)
        } else {
            Self::uniform(inner)
        }
    }

    pub fn lerp(from: Self, to: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            tl: from.tl + (to.tl - from.tl) * t,
            tr: from.tr + (to.tr - from.tr) * t,
            br: from.br + (to.br - from.br) * t,
            bl: from.bl + (to.bl - from.bl) * t,
        }
    }

    pub const fn to_array(self) -> [f32; 4] {
        [self.tl, self.tr, self.br, self.bl]
    }
}

/// Official Android 17 Material 3 Expressive corner radius scale (`settingslib_expressive_radius_*`).
pub struct M3ERadii;

impl M3ERadii {
    pub const NONE: f32 = 0.0;
    pub const EXTRA_SMALL_1: f32 = 2.0;
    pub const EXTRA_SMALL_2: f32 = 4.0;
    pub const SMALL: f32 = 8.0;
    pub const MEDIUM: f32 = 12.0;
    pub const LARGE_1: f32 = 16.0;
    pub const LARGE_2: f32 = 20.0;
    pub const LARGE_3: f32 = 24.0;
    pub const EXTRA_LARGE_1: f32 = 28.0;
    pub const EXTRA_LARGE_2: f32 = 32.0;
    pub const EXTRA_LARGE_3: f32 = 42.0;
    pub const FULL: f32 = 360.0;

    // Component-specific verified radii
    pub const QS_CORNER: f32 = 28.0;
    pub const QS_TILE_INACTIVE: f32 = 36.0;
    /// Verified from `SystemUI/res/values/shade_dimens.xml`: `common_tile_default_active_tile_corner_radius`.
    pub const QS_TILE_ACTIVE: f32 = 24.0;
    /// Verified from `SystemUI/res/values/shade_dimens.xml`: `common_tile_default_active_icon_corner_radius`.
    pub const QS_TILE_ACTIVE_ICON: f32 = 16.0;
    pub const NOTIF_OUTER: f32 = 28.0;
    pub const NOTIF_INNER: f32 = 4.0;
    pub const NOTIF_SCRIM: f32 = 32.0;
    pub const SETTINGS_GROUP_OUTER: f32 = 20.0;
    pub const SETTINGS_GROUP_INNER: f32 = 4.0;
    pub const VOLUME_PILL: f32 = 30.0;
    pub const VOLUME_SQUARE: f32 = 12.0;
    pub const POWER_MENU: f32 = 28.0;
    pub const FRAMEWORK_DIALOG: f32 = 28.0;
    /// Verified from `Launcher3/quickstep/.../TaskCornerRadius.java`: `Themes.getDialogCornerRadius(context)`.
    pub const RECENTS_TASK: f32 = 28.0;
    /// Pixel M3E blurred folder radius (`folder_blur_radius=34dp`); AOSP non-blurred `round_rect_folder.xml` uses `8dp`.
    pub const FOLDER: f32 = 28.0;
    /// Verified from `ActivityAllAppsContainerView.java`: `Themes.getDialogCornerRadius(getContext())`.
    pub const DRAWER_SHEET_TOP: f32 = 28.0;
}

/// Official Android 17 Material 3 Expressive spacing scale (`settingslib_expressive_space_*`).
pub struct M3ESpace;

impl M3ESpace {
    pub const NONE: f32 = 0.0;
    pub const EXTRA_SMALL_1: f32 = 2.0;
    pub const EXTRA_SMALL_2: f32 = 4.0;
    pub const EXTRA_SMALL_3: f32 = 6.0;
    pub const EXTRA_SMALL_4: f32 = 8.0;
    pub const EXTRA_SMALL_5: f32 = 10.0;
    pub const EXTRA_SMALL_6: f32 = 12.0;
    pub const EXTRA_SMALL_7: f32 = 14.0;
    pub const SMALL_1: f32 = 16.0;
    pub const SMALL_2: f32 = 18.0;
    pub const SMALL_3: f32 = 20.0;
    pub const SMALL_4: f32 = 24.0;
    pub const MEDIUM_1: f32 = 32.0;
    pub const MEDIUM_2: f32 = 36.0;
    pub const MEDIUM_3: f32 = 40.0;
    pub const MEDIUM_4: f32 = 48.0;
    pub const MEDIUM_5: f32 = 56.0;
    pub const LARGE_1: f32 = 60.0;
    pub const LARGE_2: f32 = 64.0;
    pub const LARGE_3: f32 = 72.0;
    pub const LARGE_4: f32 = 80.0;
    pub const LARGE_5: f32 = 96.0;
}

/// Quick Settings geometry tokens from `SystemUIGoogle.apk` & UI-XML dumps.
pub struct QsGeometry;

impl QsGeometry {
    pub const SIDE_MARGIN_DP: f32 = 16.0;
    pub const PAGER_WIDTH_DP: f32 = 379.4;
    pub const PAGER_HEIGHT_DP: f32 = 312.0;
    pub const TILE_LARGE_WIDTH_DP: f32 = 185.9;
    pub const TILE_LARGE_HEIGHT_DP: f32 = 72.0;
    pub const TILE_SMALL_WIDTH_DP: f32 = 89.1;
    pub const TILE_SMALL_HEIGHT_DP: f32 = 72.0;
    pub const TILE_GAP_H_DP: f32 = 8.0;
    pub const TILE_GAP_V_DP: f32 = 8.0;
    pub const TILE_TOGGLE_TARGET_DP: f32 = 56.0;
    pub const TILE_LARGE_ICON_DP: f32 = 28.0;
    pub const TILE_SMALL_ICON_DP: f32 = 32.0;
    pub const BRIGHTNESS_SLIDER_WIDTH_DP: f32 = 379.4;
    pub const BRIGHTNESS_SLIDER_HEIGHT_DP: f32 = 40.0;
    pub const BRIGHTNESS_SLIDER_CONTAINER_HEIGHT_DP: f32 = 52.0;
    pub const BRIGHTNESS_THUMB_WIDTH_DP: f32 = 4.0;
    pub const BRIGHTNESS_THUMB_HEIGHT_DP: f32 = 52.0;
    pub const BRIGHTNESS_ICON_DP: f32 = 28.0;
    pub const BRIGHTNESS_OUTER_RADIUS_DP: f32 = 12.0;
    pub const BRIGHTNESS_INNER_RADIUS_DP: f32 = 2.0;
    pub const BRIGHTNESS_GAP_DP: f32 = 6.0;
    pub const EXPANDED_HEADER_HEIGHT_DP: f32 = 120.0;
}

/// Notification Shade geometry tokens.
pub struct NotificationGeometry;

impl NotificationGeometry {
    pub const SIDE_PADDING_DP: f32 = 16.0;
    pub const SIDE_PADDING_SINGLE_DP: f32 = 40.0;
    pub const CARD_WIDTH_DP: f32 = 379.4;
    pub const ROW_COLLAPSED_HEIGHT_DP: f32 = 72.0;
    pub const ROW_EXPANDED_HEIGHT_DP: f32 = 101.3;
    pub const ICON_SIZE_DP: f32 = 40.0;
    pub const RIGHT_ICON_SIZE_DP: f32 = 48.0;
    pub const DIVIDER_HEIGHT_DP: f32 = 2.0;
    pub const SECTION_DIVIDER_SHADE_DP: f32 = 16.0;
    pub const SECTION_DIVIDER_LOCKSCREEN_DP: f32 = 4.0;
    pub const SMART_REPLY_CORNER_RADIUS_DP: f32 = 24.0;
    pub const SMART_REPLY_MIN_HEIGHT_DP: f32 = 48.0;
    pub const FOOTER_CLEAR_ALL_WIDTH_DP: f32 = 243.8;
    pub const FOOTER_CLEAR_ALL_HEIGHT_DP: f32 = 48.0;
    pub const FOOTER_ICON_BTN_HEIGHT_DP: f32 = 48.0;
}

/// Launcher / App-Drawer / Folder / Recents geometry tokens.
pub struct LauncherGeometry;

impl LauncherGeometry {
    pub const WORKSPACE_COLUMNS: usize = 4;
    pub const WORKSPACE_CELL_WIDTH_DP: f32 = 82.3;
    pub const WORKSPACE_CELL_HEIGHT_DP: f32 = 93.7;
    pub const WORKSPACE_SIDE_MARGIN_DP: f32 = 19.0;
    pub const SMARTSPACE_ORIGIN_DP: (f32, f32) = (19.0, 52.2);
    pub const SMARTSPACE_SIZE_DP: (f32, f32) = (373.3, 93.3);
    pub const PAGE_INDICATOR_HEIGHT_DP: f32 = 24.0;
    pub const HOTSEAT_HEIGHT_DP: f32 = 188.6;
    pub const HOTSEAT_ICON_CELL_DP: (f32, f32) = (65.9, 74.3);
    pub const QSB_WIDTH_DP: f32 = 352.0;
    pub const QSB_HEIGHT_DP: f32 = 63.0;
    pub const QSB_DEFAULT_HEIGHT_DP: f32 = 52.0;
    pub const QSB_SHADOW_HEIGHT_DP: f32 = 6.0;
    pub const FOLDER_CONTENT_DP: (f32, f32) = (208.0, 117.7);
    pub const FOLDER_FOOTER_HEIGHT_DP: f32 = 56.0;
    pub const FOLDER_FOOTER_HORIZ_PADDING_DP: f32 = 24.0;
    pub const DRAWER_SEARCH_BAR_DP: (f32, f32) = (352.0, 48.0);
    pub const DRAWER_HEADER_PILL_RADIUS_DP: f32 = 12.0;
    pub const DRAWER_RESULT_GROUP_RADIUS_DP: f32 = 20.0;
    pub const DRAWER_RESULT_ITEM_RADIUS_DP: f32 = 4.0;
    pub const RECENTS_SNAPSHOT_CARD_DP: (f32, f32) = (279.6, 605.7);
    pub const RECENTS_SNAPSHOT_ORIGIN_DP: (f32, f32) = (65.9, 103.2);
    pub const RECENTS_HEADER_CHIP_DP: (f32, f32) = (164.2, 52.2);
    pub const RECENTS_ACTIONS_ROW_HEIGHT_DP: f32 = 48.0;
    pub const RECENTS_ACTIONS_BTN_RADIUS_DP: f32 = 28.0;
}

/// Overlay geometry tokens (Volume HUD, Power Menu, Framework Dialogs).
pub struct OverlayGeometry;

impl OverlayGeometry {
    pub const VOLUME_DIALOG_WIDTH_DP: f32 = 60.0;
    pub const VOLUME_RIGHT_MARGIN_DP: f32 = 12.0;
    pub const VOLUME_COMPONENT_SPACING_DP: f32 = 4.0;
    pub const VOLUME_BUTTON_SIZE_DP: f32 = 48.0;
    pub const VOLUME_TRACK_WIDTH_DP: f32 = 40.0;
    pub const VOLUME_SLIDER_WIDTH_DP: f32 = 52.0;
    pub const VOLUME_SLIDER_HEIGHT_DP: f32 = 254.0;
    pub const VOLUME_BG_MARGIN_DP: f32 = 6.0;
    pub const POWER_MENU_CARD_DP: (f32, f32) = (264.0, 318.1);
    pub const POWER_MENU_PADDING_DP: f32 = 24.0;
    pub const POWER_MENU_BUTTON_SIZE_DP: f32 = 96.0;
}

/// Settings geometry tokens (`SettingsGoogle.apk`).
pub struct SettingsGeometry;

impl SettingsGeometry {
    pub const SEARCH_BAR_WIDTH_DP: f32 = 379.4;
    pub const SEARCH_BAR_HEIGHT_DP: f32 = 72.0;
    pub const SEARCH_BAR_CONTAINER_HEIGHT_DP: f32 = 56.0;
    pub const SEARCH_BAR_CORNER_RADIUS_DP: f32 = 28.0;
    pub const SUGGESTION_CARD_HEIGHT_DP: f32 = 72.0;
    pub const CATEGORY_ICON_SIZE_DP: f32 = 40.0;
    pub const GROUP_ITEM_GAP_DP: f32 = 2.0;
    pub const SWITCH_TOUCH_TARGET_DP: (f32, f32) = (52.2, 48.0);
}

/// Background Dual-Kawase blur radii in logical dp (`01-design-tokens-spec.toml` `[blur]`).
pub struct BlurTokens;

impl BlurTokens {
    pub const SUPPORTS_BACKGROUND_BLUR: bool = true;
    pub const SHADE_MAX_DP: f32 = 34.0;
    pub const NOTIFICATION_BG_DP: f32 = 34.0;
    pub const BOTTOMSHEET_DP: f32 = 34.0;
    pub const GLOBAL_ACTIONS_DP: f32 = 34.0;
    pub const KEYGUARD_SHORTCUTS_DP: f32 = 34.0;
    pub const VOLUME_DIALOG_DP: f32 = 34.0;
    pub const FOLDER_DP: f32 = 34.0;
    pub const POPUP_DP: f32 = 34.0;
    pub const DEPTH_BLUR_ENHANCED_DP: f32 = 30.0;
    pub const LETTERBOX_WALLPAPER_DP: f32 = 38.0;
    pub const DREAM_OVERLAY_ANIM_DP: f32 = 50.0;
    pub const HOME_ORGANIZER_DP: f32 = 60.0;
    pub const WALLPAPER_REVEAL_DP: f32 = 75.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SafeAreaInsets;

    #[test]
    fn fhd_and_qhd_produce_identical_logical_viewport() {
        let (fhd_w, fhd_h) = Pixel17DisplayMode::Fhd420.logical_viewport_dp();
        let (qhd_w, qhd_h) = Pixel17DisplayMode::Qhd560.logical_viewport_dp();
        assert!((fhd_w - 411.43).abs() < 0.01);
        assert!((fhd_h - 891.43).abs() < 0.01);
        assert!((fhd_w - qhd_w).abs() < 0.001);
        assert!((fhd_h - qhd_h).abs() < 0.001);

        assert!(
            (Pixel17Display::px_to_dp(108.0, 420) - Pixel17Display::STATUS_BAR_INSET_DP).abs()
                < 0.01
        );
        assert!(
            (Pixel17Display::px_to_dp(63.0, 420) - Pixel17Display::NAV_BAR_HEIGHT_GESTURAL_DP)
                .abs()
                < 0.01
        );
        assert!((Pixel17Display::dp_to_px(24.0, 560) - 84.0).abs() < 0.01);

        let safe = SafeAreaInsets::pixel17_gestural();
        assert_eq!(safe.top, 41.14);
        assert_eq!(safe.bottom, 24.0);
        assert_eq!(Pixel17Display::scale_for_resolution(1080, 2340), 2.625);
        assert_eq!(Pixel17Display::scale_for_resolution(1440, 3120), 3.5);
    }

    #[test]
    fn corner_radii_segmented_and_morph_work() {
        assert_eq!(
            CornerRadii::segmented(0, 1, 28.0, 4.0).to_array(),
            [28.0, 28.0, 28.0, 28.0]
        );
        assert_eq!(
            CornerRadii::segmented(0, 3, 28.0, 4.0).to_array(),
            [28.0, 28.0, 4.0, 4.0]
        );
        assert_eq!(
            CornerRadii::segmented(1, 3, 28.0, 4.0).to_array(),
            [4.0, 4.0, 4.0, 4.0]
        );
        assert_eq!(
            CornerRadii::segmented(2, 3, 28.0, 4.0).to_array(),
            [4.0, 4.0, 28.0, 28.0]
        );
        let mid = CornerRadii::lerp(
            CornerRadii::uniform(M3ERadii::QS_TILE_INACTIVE),
            CornerRadii::uniform(M3ERadii::QS_TILE_ACTIVE),
            0.5,
        );
        assert_eq!(mid.tl, 30.0);
        assert_eq!(BlurTokens::SHADE_MAX_DP, 34.0);
        assert_eq!(BlurTokens::DEPTH_BLUR_ENHANCED_DP, 30.0);
    }
}
