//! Stock Pixel Android 17 Material 3 / Monet color system (Stufe 1 parity).
//!
//! All hex values for `FRAMEWORK_DEFAULT_DARK`, `FRAMEWORK_DEFAULT_LIGHT`,
//! `SurfaceEffects`, `ScrimTokens`, and `WarmAmberSample` are sourced verbatim
//! from `PIXEL17-PARITY/01-design-tokens-spec.toml` (`framework-res.apk` &
//! `SystemUIGoogle.apk`, `cheetah` `CP4A.261205.008.B2`).

use serde::{Deserialize, Serialize};

use crate::Rgba;

/// Android 17 translucent glass / blur surface effect tokens (`system_surface_effect_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceEffects {
    pub effect_0: Rgba,
    pub effect_0_fallback: Rgba,
    pub effect_1: Rgba,
    pub effect_2: Rgba,
    pub effect_3: Rgba,
    pub effect_4: Rgba,
}

impl SurfaceEffects {
    pub const DARK: Self = Self {
        effect_0: Rgba::from_argb_hex(0x8022_3050),
        effect_0_fallback: Rgba::from_argb_hex(0xFF2A_3042),
        effect_1: Rgba::from_argb_hex(0x8A12_1317),
        effect_2: Rgba::from_argb_hex(0x26D9_E2FF),
        effect_3: Rgba::from_argb_hex(0x1AD9_E2FF),
        effect_4: Rgba::from_argb_hex(0xD9C6_D4FC),
    };

    pub const LIGHT: Self = Self {
        effect_0: Rgba::from_argb_hex(0x80D9_E2FF),
        effect_0_fallback: Rgba::from_argb_hex(0xFFC0_C6DC),
        effect_1: Rgba::from_argb_hex(0x8AFA_F8FE),
        effect_2: Rgba::from_argb_hex(0x52FF_FFFF),
        effect_3: Rgba::from_argb_hex(0x264B_5D8B),
        effect_4: Rgba::from_argb_hex(0xB311_2650),
    };

    pub fn lerp(from: Self, to: Self, t: f32) -> Self {
        Self {
            effect_0: from.effect_0.lerp(to.effect_0, t),
            effect_0_fallback: from.effect_0_fallback.lerp(to.effect_0_fallback, t),
            effect_1: from.effect_1.lerp(to.effect_1, t),
            effect_2: from.effect_2.lerp(to.effect_2, t),
            effect_3: from.effect_3.lerp(to.effect_3, t),
            effect_4: from.effect_4.lerp(to.effect_4, t),
        }
    }
}

/// Scrim opacity tokens extracted from `SystemUIGoogle.apk`.
pub struct ScrimTokens;

impl ScrimTokens {
    pub const LOCKSCREEN_BEHIND_ALPHA: f32 = 0.20;
    pub const SHUTDOWN_BEHIND_ALPHA: f32 = 0.95;
    pub const NOTIFICATION_DIVIDER_ALPHA: f32 = 1.0;
    /// Verified from `BlurPanelColors.kt`: opaque `shade_panel_fallback` (`system_accent2_800` / `200`).
    pub const SHADE_SCRIM_ALPHA_NO_BLUR: f32 = 1.0;
    /// Verified from `Theme.SystemUI.Dialog.GlobalActionsLite`: `android:backgroundDimAmount`.
    pub const POWER_MENU_SCRIM_ALPHA: f32 = 0.60;
}

/// Direct pixel-sampled colors from the Warm-Amber Feather wallpaper reference screenshots.
pub struct WarmAmberSample;

impl WarmAmberSample {
    // Dark mode samples (screenshots 06, 09, 10, 11)
    pub const DARK_SETTINGS_SURFACE: Rgba = Rgba::from_rgb_hex(0x201810);
    pub const DARK_SETTINGS_SEARCH_BAR: Rgba = Rgba::from_rgb_hex(0x000000);
    pub const DARK_SETTINGS_CARD: Rgba = Rgba::from_rgb_hex(0x352A20);
    pub const DARK_SETTINGS_BACK_BTN: Rgba = Rgba::from_rgb_hex(0x2E241A);
    pub const DARK_PRIMARY_ACCENT_FILL: Rgba = Rgba::from_rgb_hex(0xEEBD8C);
    pub const DARK_SWITCH_ON_THUMB: Rgba = Rgba::from_rgb_hex(0x593913);
    pub const DARK_POWER_CARD_BG: Rgba = Rgba::from_rgb_hex(0x19120B);
    pub const DARK_POWER_BTN_BG: Rgba = Rgba::from_rgb_hex(0x2E241A);
    pub const DARK_EMERGENCY_RED_BTN: Rgba = Rgba::from_rgb_hex(0x3A0907);
    pub const DARK_QS_TILE_COMPOSITE: Rgba = Rgba::from_rgb_hex(0x1A1209);

    // Light mode samples (screenshot 12)
    pub const LIGHT_BRIGHTNESS_FILL: Rgba = Rgba::from_rgb_hex(0x825621);
    pub const LIGHT_BRIGHTNESS_TRACK: Rgba = Rgba::from_rgb_hex(0xE9DBD1);
    pub const LIGHT_QS_TILE_COMPOSITE: Rgba = Rgba::from_rgb_hex(0xE9DBD1);
    pub const LIGHT_POWER_BTN: Rgba = Rgba::from_rgb_hex(0x825621);
    pub const LIGHT_SETTINGS_BTN: Rgba = Rgba::from_rgb_hex(0xEBDDD3);
}

/// Complete Material 3 / Monet color role scheme for Android 17.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct M3ColorScheme {
    pub is_dark: bool,
    pub background: Rgba,
    pub surface: Rgba,
    pub surface_dim: Rgba,
    pub surface_bright: Rgba,
    pub surface_container_lowest: Rgba,
    pub surface_container_low: Rgba,
    pub surface_container: Rgba,
    pub surface_container_high: Rgba,
    pub surface_container_highest: Rgba,
    pub surface_variant: Rgba,
    pub on_surface: Rgba,
    pub on_surface_variant: Rgba,
    pub primary: Rgba,
    pub on_primary: Rgba,
    pub primary_container: Rgba,
    pub on_primary_container: Rgba,
    pub secondary: Rgba,
    pub on_secondary: Rgba,
    pub secondary_container: Rgba,
    pub on_secondary_container: Rgba,
    pub tertiary: Rgba,
    pub on_tertiary: Rgba,
    pub tertiary_container: Rgba,
    pub on_tertiary_container: Rgba,
    pub outline: Rgba,
    pub outline_variant: Rgba,
    pub error: Rgba,
    pub on_error: Rgba,
    pub error_container: Rgba,
    pub on_error_container: Rgba,
    pub surface_tint: Rgba,
    pub control_activated: Rgba,
    pub control_normal: Rgba,
    pub accent1_500: Rgba,
    pub neutral1_900: Rgba,
    pub neutral1_100: Rgba,
    pub neutral1_10: Rgba,
    pub surface_effects: SurfaceEffects,
}

/// Dynamic Monet palette generation style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MonetStyle {
    #[default]
    TonalSpot,
    Vibrant,
    Expressive,
    Neutral,
    Monochrome,
}

/// Wallpaper-extractable seed for dynamic Monet scheme synthesis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonetSeed {
    pub source_color: Rgba,
    pub style: MonetStyle,
}

impl MonetSeed {
    pub const fn new(source_color: Rgba, style: MonetStyle) -> Self {
        Self {
            source_color,
            style,
        }
    }
}

/// Available Pixel-17 Material 3 / Monet palette presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MonetPreset {
    #[default]
    FrameworkDefault,
    WarmAmberFeather,
    Seed(MonetSeed),
}

impl M3ColorScheme {
    /// Exact `[colors.framework_default_dark]` from `framework-res.apk`.
    pub const FRAMEWORK_DEFAULT_DARK: Self = Self {
        is_dark: true,
        background: Rgba::from_argb_hex(0xFF0D_0E12),
        surface: Rgba::from_argb_hex(0xFF0D_0E12),
        surface_dim: Rgba::from_argb_hex(0xFF0D_0E12),
        surface_bright: Rgba::from_argb_hex(0xFF29_2C34),
        surface_container_lowest: Rgba::from_argb_hex(0xFF00_0000),
        surface_container_low: Rgba::from_argb_hex(0xFF12_1318),
        surface_container: Rgba::from_argb_hex(0xFF17_191F),
        surface_container_high: Rgba::from_argb_hex(0xFF1D_1F26),
        surface_container_highest: Rgba::from_argb_hex(0xFF23_262E),
        surface_variant: Rgba::from_argb_hex(0xFF23_262E),
        on_surface: Rgba::from_argb_hex(0xFFE4_E5F0),
        on_surface_variant: Rgba::from_argb_hex(0xFFA9_AAB5),
        primary: Rgba::from_argb_hex(0xFFB8_C6EE),
        on_primary: Rgba::from_argb_hex(0xFF32_3F60),
        primary_container: Rgba::from_argb_hex(0xFF44_5274),
        on_primary_container: Rgba::from_argb_hex(0xFFDA_E3FF),
        secondary: Rgba::from_argb_hex(0xFFC0_C6DC),
        on_secondary: Rgba::from_argb_hex(0xFF39_4052),
        secondary_container: Rgba::from_argb_hex(0xFF35_3B4D),
        on_secondary_container: Rgba::from_argb_hex(0xFFB8_BFD5),
        tertiary: Rgba::from_argb_hex(0xFFED_D8FF),
        on_tertiary: Rgba::from_argb_hex(0xFF5B_4870),
        tertiary_container: Rgba::from_argb_hex(0xFFE1_C8F8),
        on_tertiary_container: Rgba::from_argb_hex(0xFF52_3F67),
        outline: Rgba::from_argb_hex(0xFF73_757F),
        outline_variant: Rgba::from_argb_hex(0xFF45_4850),
        error: Rgba::from_argb_hex(0xFFFA_746F),
        on_error: Rgba::from_argb_hex(0xFF49_0006),
        error_container: Rgba::from_argb_hex(0xFF87_1F21),
        on_error_container: Rgba::from_argb_hex(0xFFFF_9993),
        surface_tint: Rgba::from_argb_hex(0xFFB8_C6EE),
        control_activated: Rgba::from_argb_hex(0xFF44_5274),
        control_normal: Rgba::from_argb_hex(0xFFA9_AAB5),
        accent1_500: Rgba::from_argb_hex(0xFF69_769B),
        neutral1_900: Rgba::from_argb_hex(0xFF1A_1B20),
        neutral1_100: Rgba::from_argb_hex(0xFFE3_E2E7),
        neutral1_10: Rgba::from_argb_hex(0xFFFE_FBFF),
        surface_effects: SurfaceEffects::DARK,
    };

    /// Exact `[colors.framework_default_light]` from `framework-res.apk`.
    pub const FRAMEWORK_DEFAULT_LIGHT: Self = Self {
        is_dark: false,
        background: Rgba::from_argb_hex(0xFFFA_F8FE),
        surface: Rgba::from_argb_hex(0xFFFA_F8FE),
        surface_dim: Rgba::from_argb_hex(0xFFD8_D9E4),
        surface_bright: Rgba::from_argb_hex(0xFFFA_F8FE),
        surface_container_lowest: Rgba::from_argb_hex(0xFFFF_FFFF),
        surface_container_low: Rgba::from_argb_hex(0xFFF3_F3FA),
        surface_container: Rgba::from_argb_hex(0xFFED_EDF6),
        surface_container_high: Rgba::from_argb_hex(0xFFE7_E7F1),
        surface_container_highest: Rgba::from_argb_hex(0xFFE1_E2ED),
        surface_variant: Rgba::from_argb_hex(0xFFE1_E2ED),
        on_surface: Rgba::from_argb_hex(0xFF30_323A),
        on_surface_variant: Rgba::from_argb_hex(0xFF5D_5F68),
        primary: Rgba::from_argb_hex(0xFF4C_5E8B),
        on_primary: Rgba::from_argb_hex(0xFFF9_F8FF),
        primary_container: Rgba::from_argb_hex(0xFFB9_CBFF),
        on_primary_container: Rgba::from_argb_hex(0xFF30_436E),
        secondary: Rgba::from_argb_hex(0xFF58_5F72),
        on_secondary: Rgba::from_argb_hex(0xFFF9_F8FF),
        secondary_container: Rgba::from_argb_hex(0xFFDC_E2F9),
        on_secondary_container: Rgba::from_argb_hex(0xFF4B_5164),
        tertiary: Rgba::from_argb_hex(0xFF6B_5780),
        on_tertiary: Rgba::from_argb_hex(0xFFFF_F6FF),
        tertiary_container: Rgba::from_argb_hex(0xFFE1_C8F8),
        on_tertiary_container: Rgba::from_argb_hex(0xFF52_3F67),
        outline: Rgba::from_argb_hex(0xFF78_7A84),
        outline_variant: Rgba::from_argb_hex(0xFFB0_B1BC),
        error: Rgba::from_argb_hex(0xFFA8_3836),
        on_error: Rgba::from_argb_hex(0xFFFF_F7F6),
        error_container: Rgba::from_argb_hex(0xFFFA_746F),
        on_error_container: Rgba::from_argb_hex(0xFF6E_0A12),
        surface_tint: Rgba::from_argb_hex(0xFF4C_5E8B),
        control_activated: Rgba::from_argb_hex(0xFFB9_CBFF),
        control_normal: Rgba::from_argb_hex(0xFF5D_5F68),
        accent1_500: Rgba::from_argb_hex(0xFF64_76A5),
        neutral1_900: Rgba::from_argb_hex(0xFF1A_1B20),
        neutral1_100: Rgba::from_argb_hex(0xFFE3_E2E7),
        neutral1_10: Rgba::from_argb_hex(0xFFFE_FBFF),
        surface_effects: SurfaceEffects::LIGHT,
    };

    /// Warm-Amber Feather Dark reference preset grounded in `WarmAmberSample`.
    /// Note: raw Monet seed hex is `TODO_VERIFY` in the dump; non-sampled roles
    /// are harmonized to preserve luminance hierarchy and WCAG AA contrast.
    pub const WARM_AMBER_DARK: Self = Self {
        is_dark: true,
        background: WarmAmberSample::DARK_SETTINGS_SURFACE,
        surface: WarmAmberSample::DARK_SETTINGS_SURFACE,
        surface_dim: WarmAmberSample::DARK_POWER_CARD_BG,
        surface_bright: Rgba::from_rgb_hex(0x403428),
        surface_container_lowest: WarmAmberSample::DARK_SETTINGS_SEARCH_BAR,
        surface_container_low: WarmAmberSample::DARK_POWER_CARD_BG,
        surface_container: WarmAmberSample::DARK_SETTINGS_BACK_BTN,
        surface_container_high: WarmAmberSample::DARK_SETTINGS_CARD,
        surface_container_highest: Rgba::from_rgb_hex(0x42362B),
        surface_variant: WarmAmberSample::DARK_SETTINGS_CARD,
        on_surface: Rgba::from_rgb_hex(0xEFE0D2),
        on_surface_variant: Rgba::from_rgb_hex(0xCBBAA9),
        primary: WarmAmberSample::DARK_PRIMARY_ACCENT_FILL,
        on_primary: Rgba::from_rgb_hex(0x42280B),
        primary_container: WarmAmberSample::DARK_SWITCH_ON_THUMB,
        on_primary_container: Rgba::from_rgb_hex(0xFFDDBA),
        secondary: Rgba::from_rgb_hex(0xDEC2A5),
        on_secondary: Rgba::from_rgb_hex(0x3D2D1B),
        secondary_container: WarmAmberSample::DARK_POWER_BTN_BG,
        on_secondary_container: Rgba::from_rgb_hex(0xF6DEC5),
        tertiary: Rgba::from_rgb_hex(0xBACFA2),
        on_tertiary: Rgba::from_rgb_hex(0x273517),
        tertiary_container: Rgba::from_rgb_hex(0x3C4C2B),
        on_tertiary_container: Rgba::from_rgb_hex(0xD6ECBD),
        outline: Rgba::from_rgb_hex(0x9C8E80),
        outline_variant: Rgba::from_rgb_hex(0x524539),
        error: Rgba::from_rgb_hex(0xFFB4AB),
        on_error: Rgba::from_rgb_hex(0x690005),
        error_container: WarmAmberSample::DARK_EMERGENCY_RED_BTN,
        on_error_container: Rgba::from_rgb_hex(0xFFDAD6),
        surface_tint: WarmAmberSample::DARK_PRIMARY_ACCENT_FILL,
        control_activated: WarmAmberSample::DARK_PRIMARY_ACCENT_FILL,
        control_normal: Rgba::from_rgb_hex(0xCBBAA9),
        accent1_500: Rgba::from_rgb_hex(0xA67542),
        neutral1_900: WarmAmberSample::DARK_QS_TILE_COMPOSITE,
        neutral1_100: Rgba::from_rgb_hex(0xEFE0D2),
        neutral1_10: Rgba::from_rgb_hex(0xFFF8F3),
        surface_effects: SurfaceEffects {
            effect_0: Rgba::from_argb_hex(0x8035_2A20),
            effect_0_fallback: WarmAmberSample::DARK_SETTINGS_CARD,
            effect_1: Rgba::from_argb_hex(0x9E19_120B),
            effect_2: Rgba::from_argb_hex(0x26EE_BD8C),
            effect_3: Rgba::from_argb_hex(0x1AEE_BD8C),
            effect_4: Rgba::from_argb_hex(0xD9EE_BD8C),
        },
    };

    /// Warm-Amber Feather Light reference preset grounded in `WarmAmberSample`.
    /// Note: raw Monet seed hex is `TODO_VERIFY` in the dump.
    pub const WARM_AMBER_LIGHT: Self = Self {
        is_dark: false,
        background: Rgba::from_rgb_hex(0xFFF8F3),
        surface: Rgba::from_rgb_hex(0xFFF8F3),
        surface_dim: Rgba::from_rgb_hex(0xE1D4C8),
        surface_bright: Rgba::from_rgb_hex(0xFFF8F3),
        surface_container_lowest: Rgba::from_rgb_hex(0xFFFFFF),
        surface_container_low: Rgba::from_rgb_hex(0xFAF1E8),
        surface_container: Rgba::from_rgb_hex(0xF3E8DD),
        surface_container_high: WarmAmberSample::LIGHT_SETTINGS_BTN,
        surface_container_highest: WarmAmberSample::LIGHT_BRIGHTNESS_TRACK,
        surface_variant: WarmAmberSample::LIGHT_BRIGHTNESS_TRACK,
        on_surface: Rgba::from_rgb_hex(0x221A12),
        on_surface_variant: Rgba::from_rgb_hex(0x524539),
        primary: WarmAmberSample::LIGHT_BRIGHTNESS_FILL,
        on_primary: Rgba::from_rgb_hex(0xFFFFFF),
        primary_container: Rgba::from_rgb_hex(0xFFDDBA),
        on_primary_container: Rgba::from_rgb_hex(0x2C1600),
        secondary: Rgba::from_rgb_hex(0x705B45),
        on_secondary: Rgba::from_rgb_hex(0xFFFFFF),
        secondary_container: WarmAmberSample::LIGHT_QS_TILE_COMPOSITE,
        on_secondary_container: Rgba::from_rgb_hex(0x281808),
        tertiary: Rgba::from_rgb_hex(0x54643E),
        on_tertiary: Rgba::from_rgb_hex(0xFFFFFF),
        tertiary_container: Rgba::from_rgb_hex(0xD7E9B9),
        on_tertiary_container: Rgba::from_rgb_hex(0x131F04),
        outline: Rgba::from_rgb_hex(0x837568),
        outline_variant: Rgba::from_rgb_hex(0xD4C4B6),
        error: Rgba::from_rgb_hex(0xBA1A1A),
        on_error: Rgba::from_rgb_hex(0xFFFFFF),
        error_container: Rgba::from_rgb_hex(0xFFDAD6),
        on_error_container: Rgba::from_rgb_hex(0x410002),
        surface_tint: WarmAmberSample::LIGHT_BRIGHTNESS_FILL,
        control_activated: WarmAmberSample::LIGHT_POWER_BTN,
        control_normal: Rgba::from_rgb_hex(0x524539),
        accent1_500: Rgba::from_rgb_hex(0xA67542),
        neutral1_900: Rgba::from_rgb_hex(0x221A12),
        neutral1_100: Rgba::from_rgb_hex(0xEFE0D2),
        neutral1_10: Rgba::from_rgb_hex(0xFFF8F3),
        surface_effects: SurfaceEffects {
            effect_0: Rgba::from_argb_hex(0x80EB_DDD3),
            effect_0_fallback: WarmAmberSample::LIGHT_QS_TILE_COMPOSITE,
            effect_1: Rgba::from_argb_hex(0xA8FF_F8F3),
            effect_2: Rgba::from_argb_hex(0x52FF_FFFF),
            effect_3: Rgba::from_argb_hex(0x2682_5621),
            effect_4: Rgba::from_argb_hex(0xB32C_1600),
        },
    };

    /// Resolve a scheme for the requested preset and dark/light mode.
    pub fn for_preset(preset: MonetPreset, is_dark: bool) -> Self {
        match (preset, is_dark) {
            (MonetPreset::FrameworkDefault, true) => Self::FRAMEWORK_DEFAULT_DARK,
            (MonetPreset::FrameworkDefault, false) => Self::FRAMEWORK_DEFAULT_LIGHT,
            (MonetPreset::WarmAmberFeather, true) => Self::WARM_AMBER_DARK,
            (MonetPreset::WarmAmberFeather, false) => Self::WARM_AMBER_LIGHT,
            (MonetPreset::Seed(seed), dark) => Self::from_seed(seed, dark),
        }
    }

    /// Deterministically synthesize a full M3 tonal palette from a seed color and style,
    /// using Android 17 `ColorSpec2025` phone surface tones and chroma multipliers.
    ///
    /// Guarantees monotonic `surface_container_lowest..highest` luminance order and
    /// WCAG AA (`>= 4.5:1`) contrast on primary/surface/error text pairings.
    pub fn from_seed(seed: MonetSeed, is_dark: bool) -> Self {
        let (hue, raw_sat, _) = rgb_to_hsl(seed.source_color);
        let base_sat = raw_sat.clamp(0.18, 0.85);

        let (p_sat, s_sat, t_sat, n_sat, t_hue_shift, c_mult) = match seed.style {
            MonetStyle::TonalSpot => (
                base_sat * 0.78,
                base_sat * 0.32,
                base_sat * 0.48,
                0.08,
                60.0,
                [1.0_f32, 1.25, 1.4, 1.5, 1.7],
            ),
            MonetStyle::Vibrant => (
                (base_sat * 1.15).min(0.92),
                base_sat * 0.48,
                base_sat * 0.62,
                0.10,
                35.0,
                [1.0_f32, 1.08, 1.15, 1.22, 1.29],
            ),
            MonetStyle::Expressive => (
                base_sat * 0.88,
                base_sat * 0.42,
                base_sat * 0.68,
                0.12,
                120.0,
                [1.0_f32, 1.15, 1.3, 1.45, 1.6],
            ),
            MonetStyle::Neutral => (
                base_sat * 0.25,
                base_sat * 0.14,
                base_sat * 0.18,
                0.04,
                30.0,
                [1.0_f32, 1.3, 1.6, 1.9, 2.2],
            ),
            MonetStyle::Monochrome => (0.0, 0.0, 0.0, 0.0, 0.0, [0.0; 5]),
        };

        let s_hue = hue;
        let t_hue = (hue + t_hue_shift).rem_euclid(360.0);
        let tone = |h: f32, s: f32, l: f32| hsl_to_rgb(h, s, l);
        let surface_tone = |t: f32, mult: f32| {
            hsl_to_rgb(
                hue,
                (n_sat * mult).clamp(0.0, 1.0),
                lstar_to_hsl_lightness(t),
            )
        };

        if is_dark {
            let bg = surface_tone(4.0, c_mult[0]);
            let primary = ensure_contrast(tone(hue, p_sat, 0.80), tone(hue, p_sat, 0.18), 4.8);
            let on_primary = ensure_contrast(tone(hue, p_sat, 0.16), primary, 4.8);
            let primary_container = tone(hue, p_sat * 0.9, 0.24);
            let on_primary_container =
                ensure_contrast(tone(hue, p_sat, 0.90), primary_container, 4.8);
            let secondary = tone(s_hue, s_sat, 0.78);
            let on_secondary = ensure_contrast(tone(s_hue, s_sat, 0.16), secondary, 4.8);
            let secondary_container = tone(s_hue, s_sat, 0.26);
            let on_secondary_container =
                ensure_contrast(tone(s_hue, s_sat, 0.90), secondary_container, 4.8);
            let tertiary = tone(t_hue, t_sat, 0.82);
            let on_tertiary = ensure_contrast(tone(t_hue, t_sat, 0.16), tertiary, 4.8);
            let tertiary_container = tone(t_hue, t_sat, 0.27);
            let on_tertiary_container =
                ensure_contrast(tone(t_hue, t_sat, 0.90), tertiary_container, 4.8);
            let on_surface = ensure_contrast(tone(hue, n_sat, 0.91), bg, 7.0);
            let error = Rgba::from_rgb_hex(0xFFB4AB);
            let on_error = ensure_contrast(Rgba::from_rgb_hex(0x690005), error, 4.8);

            Self {
                is_dark: true,
                background: bg,
                surface: bg,
                surface_dim: surface_tone(4.0, c_mult[0]),
                surface_bright: surface_tone(18.0, c_mult[4]),
                surface_container_lowest: Rgba::from_rgb_hex(0x000000),
                surface_container_low: surface_tone(6.0, c_mult[1]),
                surface_container: surface_tone(9.0, c_mult[2]),
                surface_container_high: surface_tone(12.0, c_mult[3]),
                surface_container_highest: surface_tone(15.0, c_mult[4]),
                surface_variant: surface_tone(15.0, c_mult[4]),
                on_surface,
                on_surface_variant: ensure_contrast(tone(hue, n_sat * 1.3, 0.72), bg, 4.5),
                primary,
                on_primary,
                primary_container,
                on_primary_container,
                secondary,
                on_secondary,
                secondary_container,
                on_secondary_container,
                tertiary,
                on_tertiary,
                tertiary_container,
                on_tertiary_container,
                outline: tone(hue, n_sat * 1.3, 0.54),
                outline_variant: tone(hue, n_sat * 1.2, 0.30),
                error,
                on_error,
                error_container: Rgba::from_rgb_hex(0x93000A),
                on_error_container: Rgba::from_rgb_hex(0xFFDAD6),
                surface_tint: primary,
                control_activated: primary_container,
                control_normal: tone(hue, n_sat * 1.3, 0.72),
                accent1_500: tone(hue, p_sat, 0.50),
                neutral1_900: surface_tone(10.0, c_mult[0]),
                neutral1_100: tone(hue, n_sat, 0.89),
                neutral1_10: tone(hue, n_sat, 0.99),
                surface_effects: SurfaceEffects {
                    effect_0: primary_container.with_alpha(0x80),
                    effect_0_fallback: surface_tone(18.0, c_mult[4]),
                    effect_1: surface_tone(6.0, c_mult[1]).with_alpha(0x8A),
                    effect_2: primary.with_alpha(0x26),
                    effect_3: primary.with_alpha(0x1A),
                    effect_4: primary.with_alpha(0xD9),
                },
            }
        } else {
            let (surf_t, dim_t) = if seed.style == MonetStyle::Vibrant {
                (97.0, 85.0)
            } else {
                (98.0, 87.0)
            };
            let bg = surface_tone(surf_t, c_mult[0]);
            let primary = ensure_contrast(tone(hue, p_sat, 0.36), bg, 4.8);
            let on_primary = ensure_contrast(Rgba::from_rgb_hex(0xFFFFFF), primary, 4.8);
            let primary_container = tone(hue, p_sat, 0.88);
            let on_primary_container =
                ensure_contrast(tone(hue, p_sat, 0.18), primary_container, 4.8);
            let secondary = ensure_contrast(tone(s_hue, s_sat, 0.38), bg, 4.8);
            let on_secondary = ensure_contrast(Rgba::from_rgb_hex(0xFFFFFF), secondary, 4.8);
            let secondary_container = tone(s_hue, s_sat, 0.88);
            let on_secondary_container =
                ensure_contrast(tone(s_hue, s_sat, 0.18), secondary_container, 4.8);
            let tertiary = ensure_contrast(tone(t_hue, t_sat, 0.36), bg, 4.8);
            let on_tertiary = ensure_contrast(Rgba::from_rgb_hex(0xFFFFFF), tertiary, 4.8);
            let tertiary_container = tone(t_hue, t_sat, 0.88);
            let on_tertiary_container =
                ensure_contrast(tone(t_hue, t_sat, 0.18), tertiary_container, 4.8);
            let on_surface = ensure_contrast(tone(hue, n_sat, 0.12), bg, 7.0);
            let error = Rgba::from_rgb_hex(0xBA1A1A);
            let on_error = Rgba::from_rgb_hex(0xFFFFFF);

            Self {
                is_dark: false,
                background: bg,
                surface: bg,
                surface_dim: surface_tone(dim_t, c_mult[4]),
                surface_bright: bg,
                surface_container_lowest: Rgba::from_rgb_hex(0xFFFFFF),
                surface_container_low: surface_tone(96.0, c_mult[1]),
                surface_container: surface_tone(94.0, c_mult[2]),
                surface_container_high: surface_tone(92.0, c_mult[3]),
                surface_container_highest: surface_tone(90.0, c_mult[4]),
                surface_variant: surface_tone(90.0, c_mult[4]),
                on_surface,
                on_surface_variant: ensure_contrast(tone(hue, n_sat * 1.3, 0.34), bg, 4.5),
                primary,
                on_primary,
                primary_container,
                on_primary_container,
                secondary,
                on_secondary,
                secondary_container,
                on_secondary_container,
                tertiary,
                on_tertiary,
                tertiary_container,
                on_tertiary_container,
                outline: tone(hue, n_sat * 1.2, 0.48),
                outline_variant: tone(hue, n_sat * 1.2, 0.76),
                error,
                on_error,
                error_container: Rgba::from_rgb_hex(0xFFDAD6),
                on_error_container: Rgba::from_rgb_hex(0x410002),
                surface_tint: primary,
                control_activated: primary_container,
                control_normal: tone(hue, n_sat * 1.3, 0.34),
                accent1_500: tone(hue, p_sat, 0.48),
                neutral1_900: surface_tone(10.0, c_mult[0]),
                neutral1_100: tone(hue, n_sat, 0.89),
                neutral1_10: tone(hue, n_sat, 0.99),
                surface_effects: SurfaceEffects {
                    effect_0: primary_container.with_alpha(0x80),
                    effect_0_fallback: secondary_container,
                    effect_1: bg.with_alpha(0x8A),
                    effect_2: Rgba::from_argb_hex(0x52FF_FFFF),
                    effect_3: primary.with_alpha(0x26),
                    effect_4: on_primary_container.with_alpha(0xB3),
                },
            }
        }
    }

    pub fn lerp(from: Self, to: Self, t: f32) -> Self {
        if t <= 0.0 {
            return from;
        }
        if t >= 1.0 {
            return to;
        }
        Self {
            is_dark: if t < 0.5 { from.is_dark } else { to.is_dark },
            background: from.background.lerp(to.background, t),
            surface: from.surface.lerp(to.surface, t),
            surface_dim: from.surface_dim.lerp(to.surface_dim, t),
            surface_bright: from.surface_bright.lerp(to.surface_bright, t),
            surface_container_lowest: from
                .surface_container_lowest
                .lerp(to.surface_container_lowest, t),
            surface_container_low: from.surface_container_low.lerp(to.surface_container_low, t),
            surface_container: from.surface_container.lerp(to.surface_container, t),
            surface_container_high: from
                .surface_container_high
                .lerp(to.surface_container_high, t),
            surface_container_highest: from
                .surface_container_highest
                .lerp(to.surface_container_highest, t),
            surface_variant: from.surface_variant.lerp(to.surface_variant, t),
            on_surface: from.on_surface.lerp(to.on_surface, t),
            on_surface_variant: from.on_surface_variant.lerp(to.on_surface_variant, t),
            primary: from.primary.lerp(to.primary, t),
            on_primary: from.on_primary.lerp(to.on_primary, t),
            primary_container: from.primary_container.lerp(to.primary_container, t),
            on_primary_container: from.on_primary_container.lerp(to.on_primary_container, t),
            secondary: from.secondary.lerp(to.secondary, t),
            on_secondary: from.on_secondary.lerp(to.on_secondary, t),
            secondary_container: from.secondary_container.lerp(to.secondary_container, t),
            on_secondary_container: from
                .on_secondary_container
                .lerp(to.on_secondary_container, t),
            tertiary: from.tertiary.lerp(to.tertiary, t),
            on_tertiary: from.on_tertiary.lerp(to.on_tertiary, t),
            tertiary_container: from.tertiary_container.lerp(to.tertiary_container, t),
            on_tertiary_container: from.on_tertiary_container.lerp(to.on_tertiary_container, t),
            outline: from.outline.lerp(to.outline, t),
            outline_variant: from.outline_variant.lerp(to.outline_variant, t),
            error: from.error.lerp(to.error, t),
            on_error: from.on_error.lerp(to.on_error, t),
            error_container: from.error_container.lerp(to.error_container, t),
            on_error_container: from.on_error_container.lerp(to.on_error_container, t),
            surface_tint: from.surface_tint.lerp(to.surface_tint, t),
            control_activated: from.control_activated.lerp(to.control_activated, t),
            control_normal: from.control_normal.lerp(to.control_normal, t),
            accent1_500: from.accent1_500.lerp(to.accent1_500, t),
            neutral1_900: from.neutral1_900.lerp(to.neutral1_900, t),
            neutral1_100: from.neutral1_100.lerp(to.neutral1_100, t),
            neutral1_10: from.neutral1_10.lerp(to.neutral1_10, t),
            surface_effects: SurfaceEffects::lerp(from.surface_effects, to.surface_effects, t),
        }
    }
}

fn ensure_contrast(fg: Rgba, bg: Rgba, min_ratio: f32) -> Rgba {
    if fg.contrast_ratio(bg) >= min_ratio {
        return fg;
    }
    let white = Rgba::rgb(255, 255, 255);
    let black = Rgba::rgb(0, 0, 0);
    let target = if white.contrast_ratio(bg) >= black.contrast_ratio(bg) {
        white
    } else {
        black
    };
    for step in 1..=20 {
        let candidate = fg.lerp(target, step as f32 / 20.0);
        if candidate.contrast_ratio(bg) >= min_ratio {
            return candidate;
        }
    }
    target
}

fn rgb_to_hsl(c: Rgba) -> (f32, f32, f32) {
    let r = c.r as f32 / 255.0;
    let g = c.g as f32 / 255.0;
    let b = c.b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) * 0.5;
    if (max - min).abs() < 1e-6 {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - r).abs() < 1e-6 {
        ((g - b) / d + if g < b { 6.0 } else { 0.0 }) * 60.0
    } else if (max - g).abs() < 1e-6 {
        ((b - r) / d + 2.0) * 60.0
    } else {
        ((r - g) / d + 4.0) * 60.0
    };
    (h.rem_euclid(360.0), s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

fn lstar_to_hsl_lightness(tone: f32) -> f32 {
    let t = tone.clamp(0.0, 100.0);
    let y = if t > 8.0 {
        let f = (t + 16.0) / 116.0;
        f * f * f
    } else {
        t / 903.3
    };
    let srgb = if y <= 0.003_130_8 {
        12.92 * y
    } else {
        1.055 * y.powf(1.0 / 2.4) - 0.055
    };
    srgb.clamp(0.0, 1.0)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Rgba {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = l - c * 0.5;
    let (r1, g1, b1) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Rgba::rgb(
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_surface_container_order(scheme: M3ColorScheme, name: &str) {
        let levels = [
            scheme.surface_container_lowest.relative_luminance(),
            scheme.surface_container_low.relative_luminance(),
            scheme.surface_container.relative_luminance(),
            scheme.surface_container_high.relative_luminance(),
            scheme.surface_container_highest.relative_luminance(),
        ];
        for pair in levels.windows(2) {
            if scheme.is_dark {
                assert!(
                    pair[0] <= pair[1],
                    "{name} dark surface container luminance must ascend: {levels:?}"
                );
            } else {
                assert!(
                    pair[0] >= pair[1],
                    "{name} light surface container luminance must descend: {levels:?}"
                );
            }
        }
    }

    fn assert_aa_contrast(scheme: M3ColorScheme, name: &str) {
        assert!(
            scheme.on_surface.contrast_ratio(scheme.surface) >= 4.5,
            "{name} on_surface/surface contrast below 4.5"
        );
        assert!(
            scheme.on_primary.contrast_ratio(scheme.primary) >= 4.5,
            "{name} on_primary/primary contrast below 4.5"
        );
        assert!(
            scheme
                .on_primary_container
                .contrast_ratio(scheme.primary_container)
                >= 4.5,
            "{name} on_primary_container/primary_container contrast below 4.5"
        );
        assert!(
            scheme.on_error.contrast_ratio(scheme.error) >= 4.5,
            "{name} on_error/error contrast below 4.5"
        );
    }

    #[test]
    fn framework_default_matches_spec_toml() {
        let dark = M3ColorScheme::FRAMEWORK_DEFAULT_DARK;
        assert_eq!(dark.background, Rgba::from_argb_hex(0xFF0D_0E12));
        assert_eq!(
            dark.surface_container_lowest,
            Rgba::from_argb_hex(0xFF00_0000)
        );
        assert_eq!(
            dark.surface_container_highest,
            Rgba::from_argb_hex(0xFF23_262E)
        );
        assert_eq!(dark.primary, Rgba::from_argb_hex(0xFFB8_C6EE));
        assert_eq!(dark.primary_container, Rgba::from_argb_hex(0xFF44_5274));
        assert_eq!(dark.error, Rgba::from_argb_hex(0xFFFA_746F));
        assert_eq!(
            dark.surface_effects.effect_0,
            Rgba::from_argb_hex(0x8022_3050)
        );
        assert_eq!(
            dark.surface_effects.effect_1,
            Rgba::from_argb_hex(0x8A12_1317)
        );
        assert_eq!(
            dark.surface_effects.effect_4,
            Rgba::from_argb_hex(0xD9C6_D4FC)
        );

        let light = M3ColorScheme::FRAMEWORK_DEFAULT_LIGHT;
        assert_eq!(light.background, Rgba::from_argb_hex(0xFFFA_F8FE));
        assert_eq!(
            light.surface_container_lowest,
            Rgba::from_argb_hex(0xFFFF_FFFF)
        );
        assert_eq!(
            light.surface_container_highest,
            Rgba::from_argb_hex(0xFFE1_E2ED)
        );
        assert_eq!(light.primary, Rgba::from_argb_hex(0xFF4C_5E8B));
        assert_eq!(light.primary_container, Rgba::from_argb_hex(0xFFB9_CBFF));
        assert_eq!(
            light.surface_effects.effect_0,
            Rgba::from_argb_hex(0x80D9_E2FF)
        );
        assert_eq!(
            light.surface_effects.effect_1,
            Rgba::from_argb_hex(0x8AFA_F8FE)
        );
        assert_eq!(
            light.surface_effects.effect_4,
            Rgba::from_argb_hex(0xB311_2650)
        );
    }

    #[test]
    fn dark_and_light_presets_preserve_hierarchy_and_contrast() {
        for (name, scheme) in [
            ("framework_dark", M3ColorScheme::FRAMEWORK_DEFAULT_DARK),
            ("framework_light", M3ColorScheme::FRAMEWORK_DEFAULT_LIGHT),
            ("warm_amber_dark", M3ColorScheme::WARM_AMBER_DARK),
            ("warm_amber_light", M3ColorScheme::WARM_AMBER_LIGHT),
        ] {
            assert_surface_container_order(scheme, name);
            assert_aa_contrast(scheme, name);
        }

        assert_eq!(
            WarmAmberSample::DARK_SETTINGS_SURFACE,
            Rgba::from_rgb_hex(0x201810)
        );
        assert_eq!(
            WarmAmberSample::DARK_PRIMARY_ACCENT_FILL,
            Rgba::from_rgb_hex(0xEEBD8C)
        );
        assert_eq!(
            WarmAmberSample::LIGHT_BRIGHTNESS_FILL,
            Rgba::from_rgb_hex(0x825621)
        );
    }

    #[test]
    fn dynamic_monet_seed_synthesis_passes_contrast_and_hierarchy() {
        let seeds = [
            Rgba::from_rgb_hex(0xC98B4B),
            Rgba::from_rgb_hex(0x3B7BF2),
            Rgba::from_rgb_hex(0x2BA86C),
            Rgba::from_rgb_hex(0xB84A62),
        ];
        let styles = [
            MonetStyle::TonalSpot,
            MonetStyle::Vibrant,
            MonetStyle::Expressive,
            MonetStyle::Neutral,
            MonetStyle::Monochrome,
        ];
        for seed in seeds {
            for style in styles {
                for is_dark in [true, false] {
                    let scheme = M3ColorScheme::from_seed(MonetSeed::new(seed, style), is_dark);
                    assert_surface_container_order(scheme, "seed");
                    assert_aa_contrast(scheme, "seed");
                    if is_dark {
                        assert_eq!(
                            scheme.surface_container_lowest,
                            Rgba::from_rgb_hex(0x000000)
                        );
                    } else {
                        assert_eq!(
                            scheme.surface_container_lowest,
                            Rgba::from_rgb_hex(0xFFFFFF)
                        );
                    }
                }
            }
        }
    }
}
