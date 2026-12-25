//! Official IBM Carbon v11 color tokens and 4 official themes (`Gray 100`, `Gray 90`, `Gray 10`, `White`).

use serde::{Deserialize, Serialize};

/// Exact sRGB8 + alpha color token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Construct from packed `0xAARRGGBB` ARGB hex (as stored in Android `resources.arsc`).
    pub const fn from_argb_hex(argb: u32) -> Self {
        Self {
            a: ((argb >> 24) & 0xFF) as u8,
            r: ((argb >> 16) & 0xFF) as u8,
            g: ((argb >> 8) & 0xFF) as u8,
            b: (argb & 0xFF) as u8,
        }
    }

    /// Construct opaque color from packed `0xRRGGBB` RGB hex.
    pub const fn from_rgb_hex(rgb: u32) -> Self {
        Self {
            r: ((rgb >> 16) & 0xFF) as u8,
            g: ((rgb >> 8) & 0xFF) as u8,
            b: (rgb & 0xFF) as u8,
            a: 255,
        }
    }

    /// WCAG 2.1 relative luminance in `[0.0, 1.0]` using linearized sRGB.
    pub fn relative_luminance(self) -> f32 {
        let lin = self.to_linear_f32_array();
        0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]
    }

    /// WCAG 2.1 contrast ratio in `[1.0, 21.0]`.
    pub fn contrast_ratio(self, other: Self) -> f32 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    pub fn with_alpha_f32(self, alpha_scale: f32) -> Self {
        let a = (self.a as f32 * alpha_scale.clamp(0.0, 1.0))
            .round()
            .clamp(0.0, 255.0) as u8;
        Self { a, ..self }
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| -> u8 {
            (a as f32 + (b as f32 - a as f32) * t)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
            a: mix(self.a, other.a),
        }
    }

    /// Normalized `[r, g, b, a]` in sRGB `[0.0, 1.0]`.
    pub fn to_f32_array(self) -> [f32; 4] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            self.a as f32 / 255.0,
        ]
    }

    /// Linearized `[r, g, b, a]` for physically-accurate WGSL blending.
    pub fn to_linear_f32_array(self) -> [f32; 4] {
        fn srgb_to_linear(c: u8) -> f32 {
            let v = c as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        [
            srgb_to_linear(self.r),
            srgb_to_linear(self.g),
            srgb_to_linear(self.b),
            self.a as f32 / 255.0,
        ]
    }
}

/// Official IBM Design Language Color Palette (<https://www.ibm.com/design/language/color>).
pub mod ibm {
    use super::Rgba;

    pub const TRUE_BLACK: Rgba = Rgba::rgb(0x00, 0x00, 0x00);
    pub const WHITE: Rgba = Rgba::rgb(0xFF, 0xFF, 0xFF);
    pub const GRAY_10: Rgba = Rgba::rgb(0xF4, 0xF4, 0xF4);
    pub const GRAY_20: Rgba = Rgba::rgb(0xE0, 0xE0, 0xE0);
    pub const GRAY_30: Rgba = Rgba::rgb(0xC6, 0xC6, 0xC6);
    pub const GRAY_40: Rgba = Rgba::rgb(0xA8, 0xA8, 0xA8);
    pub const GRAY_50: Rgba = Rgba::rgb(0x8D, 0x8D, 0x8D);
    pub const GRAY_60: Rgba = Rgba::rgb(0x6F, 0x6F, 0x6F);
    pub const GRAY_70: Rgba = Rgba::rgb(0x52, 0x52, 0x52);
    pub const GRAY_80: Rgba = Rgba::rgb(0x39, 0x39, 0x39);
    pub const GRAY_90: Rgba = Rgba::rgb(0x26, 0x26, 0x26);
    pub const GRAY_100: Rgba = Rgba::rgb(0x16, 0x16, 0x16);

    // Flush AURA Grid cell & divider tokens
    pub const CELL_DARK: Rgba = Rgba::rgb(0x20, 0x20, 0x20);
    pub const DIVIDER_DARK: Rgba = Rgba::rgb(0x33, 0x33, 0x33);

    // IBM Blue family
    pub const BLUE_20: Rgba = Rgba::rgb(0xD0, 0xE2, 0xFF);
    pub const BLUE_40: Rgba = Rgba::rgb(0x78, 0xA9, 0xFF);
    pub const BLUE_50: Rgba = Rgba::rgb(0x45, 0x89, 0xFF);
    pub const BLUE_60: Rgba = Rgba::rgb(0x0F, 0x62, 0xFE);
    pub const BLUE_70: Rgba = Rgba::rgb(0x00, 0x43, 0xCE);
    pub const BLUE_80: Rgba = Rgba::rgb(0x00, 0x2D, 0x9C);

    // Support & Data Visualization families
    pub const CYAN_40: Rgba = Rgba::rgb(0x33, 0xB1, 0xFF);
    pub const TEAL_40: Rgba = Rgba::rgb(0x08, 0xBD, 0xBA);
    pub const TEAL_60: Rgba = Rgba::rgb(0x00, 0x7D, 0x79);
    pub const GREEN_40: Rgba = Rgba::rgb(0x42, 0xBE, 0x65);
    pub const GREEN_50: Rgba = Rgba::rgb(0x24, 0xA1, 0x48);
    pub const GREEN_60: Rgba = Rgba::rgb(0x19, 0x80, 0x38);
    pub const YELLOW_30: Rgba = Rgba::rgb(0xF1, 0xC2, 0x1B);
    pub const ORANGE_40: Rgba = Rgba::rgb(0xFF, 0x83, 0x2B);
    pub const BRAUN_ORANGE: Rgba = Rgba::rgb(0xFF, 0x6F, 0x00);
    pub const RED_50: Rgba = Rgba::rgb(0xFA, 0x4D, 0x56);
    pub const RED_60: Rgba = Rgba::rgb(0xDA, 0x1E, 0x28);
    pub const PURPLE_50: Rgba = Rgba::rgb(0xA5, 0x6E, 0xFF);
}

/// The four official IBM Carbon v11 themes — zero non-IBM deviations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeId {
    #[default]
    #[serde(alias = "g100", alias = "carbon-gray-100")]
    Gray100,
    #[serde(alias = "g90")]
    Gray90,
    #[serde(alias = "g10")]
    Gray10,
    #[serde(alias = "w", alias = "paper-white")]
    White,
}

impl ThemeId {
    pub const ALL: [ThemeId; 4] = [
        ThemeId::Gray100,
        ThemeId::Gray90,
        ThemeId::Gray10,
        ThemeId::White,
    ];

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&t| t == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemeId::Gray100 => "Gray 100",
            ThemeId::Gray90 => "Gray 90",
            ThemeId::Gray10 => "Gray 10",
            ThemeId::White => "White",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            ThemeId::Gray100 => "g100",
            ThemeId::Gray90 => "g90",
            ThemeId::Gray10 => "g10",
            ThemeId::White => "white",
        }
    }

    pub fn from_slug(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "g100" | "gray100" | "gray-100" | "gray_100" | "carbon_gray_100"
            | "carbon-gray-100" | "carbon-dark" | "dark" => Some(Self::Gray100),
            "g90" | "gray90" | "gray-90" | "gray_90" => Some(Self::Gray90),
            "g10" | "gray10" | "gray-10" | "gray_10" => Some(Self::Gray10),
            "white" | "w" | "carbon-white" | "paper-white" | "paper_white" | "light" => {
                Some(Self::White)
            }
            _ => None,
        }
    }

    pub const fn is_dark(self) -> bool {
        matches!(self, ThemeId::Gray100 | ThemeId::Gray90)
    }

    pub const fn palette(self) -> Palette {
        match self {
            ThemeId::Gray100 => Palette {
                background: ibm::GRAY_100,
                cell_surface: ibm::CELL_DARK,
                layer_01: ibm::GRAY_90,
                layer_02: ibm::GRAY_80,
                layer_hover: Rgba::rgb(0x33, 0x33, 0x33),
                layer_selected: Rgba::rgb(0x35, 0x35, 0x35),
                shell_header: ibm::GRAY_100,
                shell_border: ibm::DIVIDER_DARK,
                divider: ibm::DIVIDER_DARK,
                border_subtle: ibm::GRAY_80,
                border_strong: ibm::GRAY_60,
                text_primary: ibm::GRAY_10,
                text_secondary: ibm::GRAY_30,
                text_helper: ibm::GRAY_40,
                text_on_color: ibm::WHITE,
                interactive: ibm::BLUE_60,
                interactive_hover: ibm::BLUE_70,
                link_primary: ibm::BLUE_40,
                button_secondary: ibm::GRAY_70,
                button_danger: ibm::RED_60,
                support_success: ibm::GREEN_40,
                support_warning: ibm::YELLOW_30,
                support_error: ibm::RED_50,
                support_info: ibm::BLUE_50,
                accent_active: ibm::BLUE_60,
                accent_pass: ibm::GREEN_50,
                accent_danger: ibm::RED_60,
                signal_action: ibm::BRAUN_ORANGE,
                signal_privacy: ibm::RED_50,
                signal_connected: ibm::GREEN_50,
                scrim: Rgba::from_rgba(0x00, 0x00, 0x00, 204),
                tag_blue_bg: ibm::BLUE_80,
                tag_blue_fg: ibm::BLUE_20,
                tag_green_bg: Rgba::rgb(0x0E, 0x60, 0x27),
                tag_green_fg: Rgba::rgb(0xA7, 0xF0, 0xBA),
                tag_gray_bg: ibm::GRAY_80,
                tag_gray_fg: ibm::GRAY_20,
            },
            ThemeId::Gray90 => Palette {
                background: ibm::GRAY_90,
                cell_surface: Rgba::rgb(0x2E, 0x2E, 0x2E),
                layer_01: ibm::GRAY_80,
                layer_02: ibm::GRAY_70,
                layer_hover: Rgba::rgb(0x47, 0x47, 0x47),
                layer_selected: Rgba::rgb(0x4C, 0x4C, 0x4C),
                shell_header: ibm::GRAY_100,
                shell_border: ibm::GRAY_80,
                divider: Rgba::rgb(0x47, 0x47, 0x47),
                border_subtle: ibm::GRAY_70,
                border_strong: ibm::GRAY_50,
                text_primary: ibm::GRAY_10,
                text_secondary: ibm::GRAY_30,
                text_helper: ibm::GRAY_40,
                text_on_color: ibm::WHITE,
                interactive: ibm::BLUE_60,
                interactive_hover: ibm::BLUE_70,
                link_primary: ibm::BLUE_40,
                button_secondary: ibm::GRAY_60,
                button_danger: ibm::RED_60,
                support_success: ibm::GREEN_40,
                support_warning: ibm::YELLOW_30,
                support_error: ibm::RED_50,
                support_info: ibm::BLUE_50,
                accent_active: ibm::BLUE_60,
                accent_pass: ibm::GREEN_50,
                accent_danger: ibm::RED_60,
                signal_action: ibm::BRAUN_ORANGE,
                signal_privacy: ibm::RED_50,
                signal_connected: ibm::GREEN_50,
                scrim: Rgba::from_rgba(0x00, 0x00, 0x00, 204),
                tag_blue_bg: ibm::BLUE_80,
                tag_blue_fg: ibm::BLUE_20,
                tag_green_bg: Rgba::rgb(0x0E, 0x60, 0x27),
                tag_green_fg: Rgba::rgb(0xA7, 0xF0, 0xBA),
                tag_gray_bg: ibm::GRAY_70,
                tag_gray_fg: ibm::GRAY_10,
            },
            ThemeId::Gray10 => Palette {
                background: ibm::GRAY_10,
                cell_surface: ibm::WHITE,
                layer_01: ibm::WHITE,
                layer_02: ibm::GRAY_20,
                layer_hover: Rgba::rgb(0xE8, 0xE8, 0xE8),
                layer_selected: ibm::GRAY_20,
                shell_header: ibm::GRAY_100,
                shell_border: ibm::GRAY_80,
                divider: ibm::GRAY_20,
                border_subtle: ibm::GRAY_20,
                border_strong: ibm::GRAY_50,
                text_primary: ibm::GRAY_100,
                text_secondary: ibm::GRAY_70,
                text_helper: ibm::GRAY_60,
                text_on_color: ibm::WHITE,
                interactive: ibm::BLUE_60,
                interactive_hover: ibm::BLUE_70,
                link_primary: ibm::BLUE_60,
                button_secondary: ibm::GRAY_80,
                button_danger: ibm::RED_60,
                support_success: ibm::GREEN_60,
                support_warning: ibm::YELLOW_30,
                support_error: ibm::RED_60,
                support_info: ibm::BLUE_60,
                accent_active: ibm::BLUE_60,
                accent_pass: ibm::GREEN_60,
                accent_danger: ibm::RED_60,
                signal_action: ibm::BRAUN_ORANGE,
                signal_privacy: ibm::RED_60,
                signal_connected: ibm::GREEN_60,
                scrim: Rgba::from_rgba(0x00, 0x00, 0x00, 204),
                tag_blue_bg: ibm::BLUE_20,
                tag_blue_fg: ibm::BLUE_80,
                tag_green_bg: Rgba::rgb(0xA7, 0xF0, 0xBA),
                tag_green_fg: Rgba::rgb(0x0E, 0x60, 0x27),
                tag_gray_bg: ibm::GRAY_20,
                tag_gray_fg: ibm::GRAY_100,
            },
            ThemeId::White => Palette {
                background: ibm::WHITE,
                cell_surface: ibm::GRAY_10,
                layer_01: ibm::GRAY_10,
                layer_02: ibm::GRAY_20,
                layer_hover: Rgba::rgb(0xE8, 0xE8, 0xE8),
                layer_selected: ibm::GRAY_20,
                shell_header: ibm::GRAY_100,
                shell_border: ibm::GRAY_80,
                divider: ibm::GRAY_20,
                border_subtle: ibm::GRAY_20,
                border_strong: ibm::GRAY_50,
                text_primary: ibm::GRAY_100,
                text_secondary: ibm::GRAY_70,
                text_helper: ibm::GRAY_60,
                text_on_color: ibm::WHITE,
                interactive: ibm::BLUE_60,
                interactive_hover: ibm::BLUE_70,
                link_primary: ibm::BLUE_60,
                button_secondary: ibm::GRAY_80,
                button_danger: ibm::RED_60,
                support_success: ibm::GREEN_60,
                support_warning: ibm::YELLOW_30,
                support_error: ibm::RED_60,
                support_info: ibm::BLUE_60,
                accent_active: ibm::BLUE_60,
                accent_pass: ibm::GREEN_60,
                accent_danger: ibm::RED_60,
                signal_action: ibm::BRAUN_ORANGE,
                signal_privacy: ibm::RED_60,
                signal_connected: ibm::GREEN_60,
                scrim: Rgba::from_rgba(0x00, 0x00, 0x00, 204),
                tag_blue_bg: ibm::BLUE_20,
                tag_blue_fg: ibm::BLUE_80,
                tag_green_bg: Rgba::rgb(0xA7, 0xF0, 0xBA),
                tag_green_fg: Rgba::rgb(0x0E, 0x60, 0x27),
                tag_gray_bg: ibm::GRAY_20,
                tag_gray_fg: ibm::GRAY_100,
            },
        }
    }
}

/// Official IBM Carbon v11 semantic color token set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub background: Rgba,
    /// Flush AURA grid cell surface (`#202020` in Gray 100).
    pub cell_surface: Rgba,
    pub layer_01: Rgba,
    pub layer_02: Rgba,
    pub layer_hover: Rgba,
    pub layer_selected: Rgba,
    /// IBM Carbon UI Shell Header stays Gray 100 (`#161616`) across all 4 themes.
    pub shell_header: Rgba,
    pub shell_border: Rgba,
    /// Flush 1px cell divider (`#333333` in Gray 100).
    pub divider: Rgba,
    pub border_subtle: Rgba,
    pub border_strong: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_helper: Rgba,
    pub text_on_color: Rgba,
    pub interactive: Rgba,
    pub interactive_hover: Rgba,
    pub link_primary: Rgba,
    pub button_secondary: Rgba,
    pub button_danger: Rgba,
    pub support_success: Rgba,
    pub support_warning: Rgba,
    pub support_error: Rgba,
    pub support_info: Rgba,
    /// Left 3px accent bar for active selection (`#0F62FE`).
    pub accent_active: Rgba,
    /// Left 3px accent bar for connected / pass (`#24A148`).
    pub accent_pass: Rgba,
    /// Left 3px accent bar for warning / destructive (`#DA1E28`).
    pub accent_danger: Rgba,
    pub signal_action: Rgba,
    pub signal_privacy: Rgba,
    pub signal_connected: Rgba,
    /// Opaque-feeling modal dim backdrop (`#000000` @ 80%).
    pub scrim: Rgba,
    pub tag_blue_bg: Rgba,
    pub tag_blue_fg: Rgba,
    pub tag_green_bg: Rgba,
    pub tag_green_fg: Rgba,
    pub tag_gray_bg: Rgba,
    pub tag_gray_fg: Rgba,
}

impl Palette {
    pub fn lerp(from: Self, to: Self, t: f32) -> Self {
        if t <= 0.0 {
            return from;
        }
        if t >= 1.0 {
            return to;
        }
        Self {
            background: from.background.lerp(to.background, t),
            cell_surface: from.cell_surface.lerp(to.cell_surface, t),
            layer_01: from.layer_01.lerp(to.layer_01, t),
            layer_02: from.layer_02.lerp(to.layer_02, t),
            layer_hover: from.layer_hover.lerp(to.layer_hover, t),
            layer_selected: from.layer_selected.lerp(to.layer_selected, t),
            shell_header: from.shell_header.lerp(to.shell_header, t),
            shell_border: from.shell_border.lerp(to.shell_border, t),
            divider: from.divider.lerp(to.divider, t),
            border_subtle: from.border_subtle.lerp(to.border_subtle, t),
            border_strong: from.border_strong.lerp(to.border_strong, t),
            text_primary: from.text_primary.lerp(to.text_primary, t),
            text_secondary: from.text_secondary.lerp(to.text_secondary, t),
            text_helper: from.text_helper.lerp(to.text_helper, t),
            text_on_color: from.text_on_color.lerp(to.text_on_color, t),
            interactive: from.interactive.lerp(to.interactive, t),
            interactive_hover: from.interactive_hover.lerp(to.interactive_hover, t),
            link_primary: from.link_primary.lerp(to.link_primary, t),
            button_secondary: from.button_secondary.lerp(to.button_secondary, t),
            button_danger: from.button_danger.lerp(to.button_danger, t),
            support_success: from.support_success.lerp(to.support_success, t),
            support_warning: from.support_warning.lerp(to.support_warning, t),
            support_error: from.support_error.lerp(to.support_error, t),
            support_info: from.support_info.lerp(to.support_info, t),
            accent_active: from.accent_active.lerp(to.accent_active, t),
            accent_pass: from.accent_pass.lerp(to.accent_pass, t),
            accent_danger: from.accent_danger.lerp(to.accent_danger, t),
            signal_action: from.signal_action.lerp(to.signal_action, t),
            signal_privacy: from.signal_privacy.lerp(to.signal_privacy, t),
            signal_connected: from.signal_connected.lerp(to.signal_connected, t),
            scrim: from.scrim.lerp(to.scrim, t),
            tag_blue_bg: from.tag_blue_bg.lerp(to.tag_blue_bg, t),
            tag_blue_fg: from.tag_blue_fg.lerp(to.tag_blue_fg, t),
            tag_green_bg: from.tag_green_bg.lerp(to.tag_green_bg, t),
            tag_green_fg: from.tag_green_fg.lerp(to.tag_green_fg, t),
            tag_gray_bg: from.tag_gray_bg.lerp(to.tag_gray_bg, t),
            tag_gray_fg: from.tag_gray_fg.lerp(to.tag_gray_fg, t),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_ibm_carbon_palettes_match_aura_spec() {
        let g100 = ThemeId::Gray100.palette();
        assert_eq!(g100.background, Rgba::rgb(0x16, 0x16, 0x16));
        assert_eq!(g100.cell_surface, Rgba::rgb(0x20, 0x20, 0x20));
        assert_eq!(g100.layer_01, Rgba::rgb(0x26, 0x26, 0x26));
        assert_eq!(g100.divider, Rgba::rgb(0x33, 0x33, 0x33));
        assert_eq!(g100.accent_active, Rgba::rgb(0x0F, 0x62, 0xFE));
        assert_eq!(g100.accent_pass, Rgba::rgb(0x24, 0xA1, 0x48));
        assert_eq!(g100.accent_danger, Rgba::rgb(0xDA, 0x1E, 0x28));
        assert_eq!(g100.scrim, Rgba::from_rgba(0x00, 0x00, 0x00, 204));

        assert_eq!(ThemeId::Gray90.palette().background, ibm::GRAY_90);
        assert_eq!(ThemeId::Gray10.palette().background, ibm::GRAY_10);
        assert_eq!(ThemeId::White.palette().background, ibm::WHITE);
        assert_eq!(ThemeId::White.palette().shell_header, ibm::GRAY_100);
        assert!(ThemeId::Gray90.is_dark());
        assert!(!ThemeId::Gray10.is_dark());
        assert!(!ThemeId::White.is_dark());
    }

    #[test]
    fn rgba_lerp_endpoints_and_midpoint() {
        let a = Rgba::rgb(0, 0, 0);
        let b = Rgba::rgb(200, 100, 50);
        assert_eq!(a.lerp(b, 0.0), a);
        assert_eq!(a.lerp(b, 1.0), b);
        assert_eq!(a.lerp(b, 0.5), Rgba::rgb(100, 50, 25));
    }

    #[test]
    fn theme_cycle_and_slugs_work() {
        let mut t = ThemeId::default();
        assert_eq!(t, ThemeId::Gray100);
        assert_eq!(ThemeId::ALL.len(), 4);
        for _ in 0..ThemeId::ALL.len() {
            t = t.next();
        }
        assert_eq!(t, ThemeId::Gray100);
        assert_eq!(ThemeId::from_slug("g90"), Some(ThemeId::Gray90));
        assert_eq!(ThemeId::from_slug("g10"), Some(ThemeId::Gray10));
        assert_eq!(ThemeId::from_slug("white"), Some(ThemeId::White));
    }
}
