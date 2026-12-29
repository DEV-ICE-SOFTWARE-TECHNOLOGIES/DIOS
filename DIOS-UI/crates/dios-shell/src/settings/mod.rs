//! Stock Android 17 (Pixel 17) M3E Settings (P5 — Stufe 1 parity).
//!
//! Renders the 1:1 Android 17 Settings homepage (`10_settings_main.png`) and
//! all 11 core subpages (`11_settings_sub.png`) with live Android APIs and
//! strictly capability-gated `diosd-hw` hardware controls.
//!
//! Preserves `SettingsDomain`, `SettingKey`, `ModifiedEntry`,
//! `collect_modified_entries`, and `search_settings_entries` for backward
//! compatibility and offline DE/EN Live-Action Search.

pub mod homepage;
pub mod subpages;
pub mod widgets;

use std::collections::HashMap;

use dios_ipc::{DeviceMode, SystemState};
use dios_motion::{M3Spring, Spring1D};
use dios_tokens::{FontFace, M3ColorScheme, MotionMode, Palette, Rect, Rgba, ThemeId};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use crate::ShellConfig;
use crate::layouts::{LayoutMetrics, NavMode};
use crate::sonic::SoundProfile;
use crate::systembar::draw_gestural_home_pill;
use crate::viewport::AppViewportState;
use crate::{HitAction, HitRegion};

use widgets::{
    RippleTarget, TouchRipple, draw_setting_row, draw_subpage_header, group_corner_radii,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsCategory {
    NetworkInternet,
    ConnectedDevices,
    Apps,
    Notifications,
    SoundVibration,
    Modes,
    #[default]
    DisplayTouch,
    WallpaperStyle,
    Battery,
    SecurityPrivacy,
    System,
}

impl SettingsCategory {
    pub const ALL: [SettingsCategory; 11] = [
        SettingsCategory::NetworkInternet,
        SettingsCategory::ConnectedDevices,
        SettingsCategory::Apps,
        SettingsCategory::Notifications,
        SettingsCategory::SoundVibration,
        SettingsCategory::Modes,
        SettingsCategory::DisplayTouch,
        SettingsCategory::WallpaperStyle,
        SettingsCategory::Battery,
        SettingsCategory::SecurityPrivacy,
        SettingsCategory::System,
    ];

    pub fn title(self) -> &'static str {
        match self {
            SettingsCategory::NetworkInternet => "Network & internet",
            SettingsCategory::ConnectedDevices => "Connected devices",
            SettingsCategory::Apps => "Apps",
            SettingsCategory::Notifications => "Notifications",
            SettingsCategory::SoundVibration => "Sound & vibration",
            SettingsCategory::Modes => "Modes",
            SettingsCategory::DisplayTouch => "Display & touch",
            SettingsCategory::WallpaperStyle => "Wallpaper & style",
            SettingsCategory::Battery => "Battery",
            SettingsCategory::SecurityPrivacy => "Security & privacy",
            SettingsCategory::System => "System",
        }
    }

    pub fn subtitle(self, state: &SystemState, config: &ShellConfig) -> String {
        match self {
            SettingsCategory::NetworkInternet => {
                if state.network.airplane_mode {
                    "Airplane mode on".to_string()
                } else {
                    "Mobile, Wi-Fi, hotspot".to_string()
                }
            }
            SettingsCategory::ConnectedDevices => "Bluetooth, pairing".to_string(),
            SettingsCategory::Apps => "Assistant, recent apps, default apps".to_string(),
            SettingsCategory::Notifications => "Notification history, conversations".to_string(),
            SettingsCategory::SoundVibration => "Volume and haptics".to_string(),
            SettingsCategory::Modes => {
                if state.device_mode == DeviceMode::Normal {
                    "Do Not Disturb, Bedtime, Driving".to_string()
                } else {
                    format!("{} active", state.device_mode.label())
                }
            }
            SettingsCategory::DisplayTouch => "Dark theme, font size, touch".to_string(),
            SettingsCategory::WallpaperStyle => "Colors, themed icons, app grid".to_string(),
            SettingsCategory::Battery => {
                let status = if state.battery.charging {
                    "Charging"
                } else {
                    "Battery"
                };
                format!("{}% — {}", state.battery.percent, status)
            }
            SettingsCategory::SecurityPrivacy => "App security, device unlock".to_string(),
            SettingsCategory::System => {
                let nav = match config.nav_mode {
                    NavMode::FullGesture => "Gestures",
                    NavMode::TwoButtonHybrid => "2-button",
                };
                format!("Languages, {nav}, backup")
            }
        }
    }

    pub fn domain(self) -> SettingsDomain {
        match self {
            SettingsCategory::NetworkInternet | SettingsCategory::ConnectedDevices => {
                SettingsDomain::RadioNetwork
            }
            SettingsCategory::DisplayTouch
            | SettingsCategory::SoundVibration
            | SettingsCategory::WallpaperStyle => SettingsDomain::DisplayAudioMotion,
            SettingsCategory::Battery => SettingsDomain::PowerPerformance,
            SettingsCategory::Apps | SettingsCategory::Notifications => {
                SettingsDomain::AppsContainer
            }
            SettingsCategory::Modes
            | SettingsCategory::SecurityPrivacy
            | SettingsCategory::System => SettingsDomain::SecurityModesSystem,
        }
    }

    pub fn icon_spec(self) -> (CarbonIcon, Rgba, Rgba) {
        // Exact Stock Pixel 17 colorful 40dp circular badges + tonal fg glyphs sampled from `10_settings_main.png`
        match self {
            SettingsCategory::NetworkInternet => (
                CarbonIcon::Wifi,
                Rgba::from_rgb_hex(0x67D4FF),
                Rgba::from_rgb_hex(0x004D68),
            ),
            SettingsCategory::ConnectedDevices => (
                CarbonIcon::Devices,
                Rgba::from_rgb_hex(0x67D4FF),
                Rgba::from_rgb_hex(0x004D68),
            ),
            SettingsCategory::Apps => (
                CarbonIcon::Apps,
                Rgba::from_rgb_hex(0xA1C9FF),
                Rgba::from_rgb_hex(0x04409F),
            ),
            SettingsCategory::Notifications => (
                CarbonIcon::Bell,
                Rgba::from_rgb_hex(0xFFAEE4),
                Rgba::from_rgb_hex(0x8D0053),
            ),
            SettingsCategory::SoundVibration => (
                CarbonIcon::Volume,
                Rgba::from_rgb_hex(0xFFAEE4),
                Rgba::from_rgb_hex(0x8D0053),
            ),
            SettingsCategory::Modes => (
                CarbonIcon::DoNotDisturb,
                Rgba::from_rgb_hex(0xFFAEE4),
                Rgba::from_rgb_hex(0x8D0053),
            ),
            SettingsCategory::DisplayTouch => (
                CarbonIcon::Sun,
                Rgba::from_rgb_hex(0xFFB683),
                Rgba::from_rgb_hex(0x753403),
            ),
            SettingsCategory::WallpaperStyle => (
                CarbonIcon::Palette,
                Rgba::from_rgb_hex(0xFFB683),
                Rgba::from_rgb_hex(0x753403),
            ),
            SettingsCategory::Battery => (
                CarbonIcon::Battery,
                Rgba::from_rgb_hex(0x88D99B),
                Rgba::from_rgb_hex(0x005226),
            ),
            SettingsCategory::SecurityPrivacy => (
                CarbonIcon::Shield,
                Rgba::from_rgb_hex(0x88D99B),
                Rgba::from_rgb_hex(0x005226),
            ),
            SettingsCategory::System => (
                CarbonIcon::InfoCircle,
                Rgba::from_rgb_hex(0xD8CFC7),
                Rgba::from_rgb_hex(0x3F3730),
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsDomain {
    RadioNetwork,
    #[default]
    DisplayAudioMotion,
    PowerPerformance,
    AppsContainer,
    SecurityModesSystem,
}

impl SettingsDomain {
    pub const ALL: [SettingsDomain; 5] = [
        SettingsDomain::RadioNetwork,
        SettingsDomain::DisplayAudioMotion,
        SettingsDomain::PowerPerformance,
        SettingsDomain::AppsContainer,
        SettingsDomain::SecurityModesSystem,
    ];

    pub fn index_code(self) -> &'static str {
        match self {
            SettingsDomain::RadioNetwork => "01",
            SettingsDomain::DisplayAudioMotion => "02",
            SettingsDomain::PowerPerformance => "03",
            SettingsDomain::AppsContainer => "04",
            SettingsDomain::SecurityModesSystem => "05",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SettingsDomain::RadioNetwork => "Network & Radio",
            SettingsDomain::DisplayAudioMotion => "Display, Audio & Motion",
            SettingsDomain::PowerPerformance => "Power & Performance",
            SettingsDomain::AppsContainer => "Apps & Containers",
            SettingsDomain::SecurityModesSystem => "Security, Modes & System",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            SettingsDomain::RadioNetwork => "FUNK",
            SettingsDomain::DisplayAudioMotion => "DISPLAY",
            SettingsDomain::PowerPerformance => "ENERGIE",
            SettingsDomain::AppsContainer => "APPS",
            SettingsDomain::SecurityModesSystem => "SYSTEM",
        }
    }

    pub fn default_category(self) -> SettingsCategory {
        match self {
            SettingsDomain::RadioNetwork => SettingsCategory::NetworkInternet,
            SettingsDomain::DisplayAudioMotion => SettingsCategory::DisplayTouch,
            SettingsDomain::PowerPerformance => SettingsCategory::Battery,
            SettingsDomain::AppsContainer => SettingsCategory::Apps,
            SettingsDomain::SecurityModesSystem => SettingsCategory::System,
        }
    }
}

/// Identifier for individual settings parameters (used for `MODIFIED` diff & 1-tap reset).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingKey {
    Wifi,
    Bluetooth,
    MobileData,
    Hotspot,
    Nfc,
    Vpn,
    ColorProfile,
    HdrHeadroom,
    Kelvin,
    Gamma,
    Contrast,
    Saturation,
    TrueTone,
    ExtraDim,
    DcDimming,
    DynamicHzPacer,
    RefreshRate,
    AodEnabled,
    ScreenTimeout,
    Theme,
    MotionMode,
    NavMode,
    HoneycombBottom,
    SpatialAudio,
    HeadTracking,
    BtCodec,
    UsbDacBitPerfect,
    MultiAudioRouting,
    SoundProfile,
    ChargeLimit,
    SlowCharge,
    BypassCharging,
    PerfProfile,
    NotifLedPulse,
    BackTap2x,
    FlipToShhh,
    PocketGuard,
    HapticStrength,
    DeviceMode,
}

#[derive(Debug, Clone)]
pub struct ModifiedEntry {
    pub key: SettingKey,
    pub label: &'static str,
    pub default_val: &'static str,
    pub current_val: String,
}

#[derive(Debug, Clone)]
pub struct SettingsState {
    pub domain: SettingsDomain,
    pub category: SettingsCategory,
    pub compact_detail_open: bool,
    pub extended_mode: bool,
    pub modified_only: bool,
    pub search_query: String,
    pub search_focused: bool,
    pub scroll_offset: f32,
    pub homepage_scroll_offset: f32,
    pub homepage_max_scroll: f32,
    pub subpage_scroll_offset: f32,
    pub subpage_max_scroll: f32,
    pub search_scroll_offset: f32,
    pub search_max_scroll: f32,
    pub toml_status: Option<String>,
    pub last_exported_toml: Option<String>,
    pub detail_spring: Spring1D,
    pub switch_springs: HashMap<&'static str, Spring1D>,
    pub brightness_override: Option<f32>,
    pub brightness_slider_expanded: bool,
    pub volume_overrides: [Option<f32>; 4],
    pub ripples: Vec<TouchRipple>,
    pub ripple_targets: Vec<RippleTarget>,
    switches_initialized: bool,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            domain: SettingsDomain::default(),
            category: SettingsCategory::default(),
            compact_detail_open: false,
            extended_mode: false,
            modified_only: false,
            search_query: String::new(),
            search_focused: false,
            scroll_offset: 0.0,
            homepage_scroll_offset: 0.0,
            homepage_max_scroll: 0.0,
            subpage_scroll_offset: 0.0,
            subpage_max_scroll: 0.0,
            search_scroll_offset: 0.0,
            search_max_scroll: 0.0,
            toml_status: None,
            last_exported_toml: None,
            detail_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
            switch_springs: HashMap::new(),
            brightness_override: None,
            brightness_slider_expanded: false,
            volume_overrides: [None; 4],
            ripples: Vec::new(),
            ripple_targets: Vec::new(),
            switches_initialized: false,
        }
    }
}

impl SettingsState {
    pub fn select_category(&mut self, cat: SettingsCategory) {
        self.category = cat;
        self.domain = cat.domain();
        self.scroll_offset = 0.0;
        self.subpage_scroll_offset = 0.0;
    }

    pub fn select_domain(&mut self, dom: SettingsDomain) {
        self.domain = dom;
        self.category = dom.default_category();
        self.scroll_offset = 0.0;
        self.subpage_scroll_offset = 0.0;
    }

    pub fn set_detail_open(&mut self, open: bool, mode: MotionMode) {
        self.compact_detail_open = open;
        self.detail_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        let target = if open { 1.0 } else { 0.0 };
        if mode == MotionMode::Reduced {
            self.detail_spring.snap(target);
        } else {
            self.detail_spring.set_target(target);
        }
    }

    /// Direct-mutation guard so tests setting `compact_detail_open` directly render cleanly.
    pub fn effective_detail_t(&self) -> f32 {
        let expected = if self.compact_detail_open { 1.0 } else { 0.0 };
        if (self.detail_spring.target - expected).abs() > 0.01 {
            expected
        } else {
            self.detail_spring.value.clamp(0.0, 1.0)
        }
    }

    pub fn switch_progress(&self, key: &str, checked: bool) -> f32 {
        let expected = if checked { 1.0 } else { 0.0 };
        match self.switch_springs.get(key) {
            Some(s) if (s.target - expected).abs() <= 0.01 => s.value.clamp(0.0, 1.0),
            _ => expected,
        }
    }

    pub fn has_active_animations(&self) -> bool {
        !self.detail_spring.is_settled()
            || self.switch_springs.values().any(|s| !s.is_settled())
            || !self.ripples.is_empty()
    }

    pub fn spawn_ripple_at(&mut self, x: f32, y: f32, mode: MotionMode) {
        if let Some(&target) = self
            .ripple_targets
            .iter()
            .rev()
            .find(|t| t.clip.contains(x, y) && t.rect.contains(x, y))
        {
            self.ripples.push(TouchRipple::spawn(target, x, y, mode));
            if self.ripples.len() > 6 {
                self.ripples.remove(0);
            }
        }
    }

    pub fn release_ripples(&mut self) {
        for r in &mut self.ripples {
            r.released = true;
        }
    }

    pub fn tick_with_state(
        &mut self,
        dt_sec: f32,
        mode: MotionMode,
        config: &ShellConfig,
        state: &SystemState,
        viewport: &AppViewportState,
    ) {
        let d_target = if self.compact_detail_open { 1.0 } else { 0.0 };
        if (self.detail_spring.target - d_target).abs() > 0.01 {
            self.detail_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
            if mode == MotionMode::Reduced {
                self.detail_spring.snap(d_target);
            } else {
                self.detail_spring.set_target(d_target);
            }
        }
        self.detail_spring.step_with_mode(dt_sec, mode);

        let prof = viewport.active_profile();
        let pairs: [(&'static str, bool); 37] = [
            ("Adaptive brightness", state.display_pro.adaptive_brightness),
            (
                "Enhanced HDR brightness",
                state.display_pro.enhanced_hdr_brightness,
            ),
            ("Always-on display", state.display_pro.aod_enabled),
            ("Dark theme", config.theme.is_dark()),
            (
                "Expressive motion",
                config.motion_mode != MotionMode::Reduced,
            ),
            ("Extra dim", state.display_pro.extra_dim),
            ("True-Tone adaptive", state.display_pro.true_tone),
            ("Hardware DC-Dimming", state.display_pro.dc_dimming),
            ("Dynamic Hz pacer", state.display_pro.dynamic_hz_pacer),
            ("Double tap to wake (DT2W)", state.touch_hw.dt2w),
            ("Single tap to wake (ST2W)", state.touch_hw.st2w),
            ("High touch sampling rate (HTSR)", state.touch_hw.htsr),
            (
                "Screen-off fingerprint unlock (SOFOD)",
                state.touch_hw.sofod,
            ),
            ("Internet (Wi-Fi)", state.network.wifi_enabled),
            ("Mobile data", state.network.mobile_data_enabled),
            ("Airplane mode", state.network.airplane_mode),
            ("Hotspot & tethering", state.network.hotspot_enabled),
            ("VPN", state.network.vpn_active),
            ("Bluetooth", state.network.bluetooth_enabled),
            ("NFC", state.network.nfc_enabled),
            ("Quick Share", state.quick_share_enabled),
            ("Force dark in apps", prof.force_dark),
            ("Monochrome focus", prof.mono_focus),
            (
                "Dimmed LED pulse (diosd-hw)",
                state.sensors_hw.notif_led_pulse,
            ),
            ("Live Caption", state.audio.live_caption_enabled),
            ("Spatial Audio", state.audio_pro.spatial_audio),
            ("Head tracking", state.audio_pro.head_tracking),
            ("USB-DAC bit-perfect", state.audio_pro.usb_dac_bit_perfect),
            ("Do Not Disturb", state.dnd_enabled),
            ("Battery Saver", state.battery_saver),
            ("Slow charge", state.power_hw.slow_charge),
            ("Bypass charging", state.power_hw.bypass_charging),
            ("Location", state.location_enabled),
            (
                "Camera access kill-switch",
                !state.telemetry.cam_kill_switch,
            ),
            (
                "Microphone access kill-switch",
                !state.telemetry.mic_kill_switch,
            ),
            ("Flip to Shhh", state.sensors_hw.flip_to_shhh),
            ("Pocket guard", state.sensors_hw.pocket_guard),
        ];

        for (key, checked) in pairs {
            let target = if checked { 1.0 } else { 0.0 };
            let entry = self.switch_springs.entry(key).or_insert_with(|| {
                Spring1D::settled(target, M3Spring::ExpressiveSpatialFast.params())
            });
            if !self.switches_initialized || mode == MotionMode::Reduced {
                entry.snap(target);
            } else {
                entry.params = M3Spring::ExpressiveSpatialFast.resolve(mode);
                entry.set_target(target);
                entry.step_with_mode(dt_sec, mode);
            }
        }
        self.switches_initialized = true;
        for r in &mut self.ripples {
            r.tick(dt_sec);
        }
        self.ripples.retain(|r| !r.is_finished());
    }
}

/// Colors matching Stock Pixel Android 17 Warm-Amber M3E (`10`/`11`) and Light M3.
#[derive(Debug, Clone, Copy)]
pub struct SettingsPalette {
    pub is_dark: bool,
    pub bg: Rgba,
    pub search_bg: Rgba,
    pub search_border: Rgba,
    pub card_bg: Rgba,
    pub back_btn_bg: Rgba,
    pub accent: Rgba,
    pub on_accent: Rgba,
    pub switch_on_track: Rgba,
    pub switch_on_thumb: Rgba,
    pub switch_on_icon: Rgba,
    pub switch_off_track: Rgba,
    pub switch_off_outline: Rgba,
    pub switch_off_thumb: Rgba,
    pub switch_off_icon: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub divider: Rgba,
}

impl SettingsPalette {
    /// Derives both Dark and Light Settings M3E palettes strictly from `M3ColorScheme`.
    /// Matches Stock Pixel 17 Dark (`bg = surfaceContainer #201810`, `search = lowest #000000`,
    /// `card = surfaceBright #352A20`, `back = highest #2E241A`, `divider = outline #817366`).
    pub fn from_scheme(scheme: &M3ColorScheme) -> Self {
        Self {
            is_dark: scheme.is_dark,
            bg: scheme.surface_container,
            search_bg: scheme.surface_container_lowest,
            search_border: scheme.outline_variant,
            card_bg: if scheme.is_dark {
                scheme.surface_bright
            } else {
                scheme.surface_container_lowest
            },
            back_btn_bg: scheme.surface_container_highest,
            accent: scheme.primary,
            on_accent: scheme.on_primary,
            switch_on_track: scheme.primary,
            switch_on_thumb: scheme.on_primary,
            switch_on_icon: scheme.primary,
            switch_off_track: scheme.surface_container_highest,
            switch_off_outline: scheme.outline,
            switch_off_thumb: scheme.outline,
            switch_off_icon: scheme.surface_container_highest,
            text_primary: scheme.on_surface,
            text_secondary: scheme.on_surface_variant,
            divider: scheme.outline,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum ControlKind {
    ToggleWifi,
    ToggleBluetooth,
    ToggleMobileData,
    ToggleHotspot,
    ToggleNfc,
    ToggleVpn,
    Brightness,
    ToggleAdaptiveBrightness,
    ToggleEnhancedHdrBrightness,
    CycleColorProfile,
    NoniusKelvin,
    ToggleTrueTone,
    ToggleExtraDim,
    ToggleDcDimming,
    ToggleDynamicHz,
    CycleRefreshRate,
    ToggleAod,
    CycleTimeout,
    ToggleDarkTheme,
    ToggleMotion,
    ToggleNavMode,
    ToggleSpatialAudio,
    ToggleHeadTracking,
    CycleBtCodec,
    ToggleUsbDacBitPerfect,
    Volume,
    CycleChargeLimit,
    ToggleSlowCharge,
    ToggleBypassCharging,
    CyclePerfProfile,
    CycleDeviceMode,
    ToggleNotifLedPulse,
    CycleBackTap2x,
    ToggleFlipToShhh,
    TogglePocketGuard,
    ToggleDt2w,
    ToggleSt2w,
    ToggleSofod,
    ToggleHtsr,
    ExportToml,
    ImportToml,
}

struct SearchDescriptor {
    domain: SettingsDomain,
    title: &'static str,
    keywords: &'static str,
    extended: bool,
    kind: ControlKind,
    action: HitAction,
}

const SEARCH_INDEX: &[SearchDescriptor] = &[
    SearchDescriptor {
        domain: SettingsDomain::RadioNetwork,
        title: "Wi-Fi",
        keywords: "wifi wlan internet wireless funk netz",
        extended: false,
        kind: ControlKind::ToggleWifi,
        action: HitAction::ToggleWifi,
    },
    SearchDescriptor {
        domain: SettingsDomain::RadioNetwork,
        title: "Bluetooth",
        keywords: "bluetooth bt kopfhörer headphones audio wireless",
        extended: false,
        kind: ControlKind::ToggleBluetooth,
        action: HitAction::ToggleBluetooth,
    },
    SearchDescriptor {
        domain: SettingsDomain::RadioNetwork,
        title: "Mobile data",
        keywords: "mobile data 5g lte mobilfunk sim",
        extended: false,
        kind: ControlKind::ToggleMobileData,
        action: HitAction::ToggleMobileData,
    },
    SearchDescriptor {
        domain: SettingsDomain::RadioNetwork,
        title: "Hotspot",
        keywords: "hotspot tethering ap access point",
        extended: false,
        kind: ControlKind::ToggleHotspot,
        action: HitAction::ToggleHotspot,
    },
    SearchDescriptor {
        domain: SettingsDomain::RadioNetwork,
        title: "NFC",
        keywords: "nfc contactless bezahlen tap",
        extended: false,
        kind: ControlKind::ToggleNfc,
        action: HitAction::ToggleNfc,
    },
    SearchDescriptor {
        domain: SettingsDomain::RadioNetwork,
        title: "VPN",
        keywords: "vpn wireguard privacy tunnel sicherheit",
        extended: true,
        kind: ControlKind::ToggleVpn,
        action: HitAction::ToggleVpn,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Brightness level",
        keywords: "brightness helligkeit dunkel display screen",
        extended: false,
        kind: ControlKind::Brightness,
        action: HitAction::SetBrightness,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Adaptive brightness",
        keywords: "adaptive brightness auto helligkeit",
        extended: false,
        kind: ControlKind::ToggleAdaptiveBrightness,
        action: HitAction::ToggleAdaptiveBrightness,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Enhanced HDR brightness",
        keywords: "hdr enhanced brightness hbm nits",
        extended: false,
        kind: ControlKind::ToggleEnhancedHdrBrightness,
        action: HitAction::ToggleEnhancedHdrBrightness,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Screen timeout",
        keywords: "display geht zu schnell aus timeout ruhezustand sperre sleep screen off",
        extended: false,
        kind: ControlKind::CycleTimeout,
        action: HitAction::CycleScreenTimeout,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Dark theme",
        keywords: "dark theme light mode palette farbe dunkel hell",
        extended: false,
        kind: ControlKind::ToggleDarkTheme,
        action: HitAction::ToggleDarkTheme,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Always-on display",
        keywords: "aod always on display uhr screensaver oled",
        extended: false,
        kind: ControlKind::ToggleAod,
        action: HitAction::ToggleAodEnabled,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Refresh rate",
        keywords: "refresh rate 60hz 90hz 120hz 144hz hz",
        extended: false,
        kind: ControlKind::CycleRefreshRate,
        action: HitAction::CycleRefreshRate,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Color profile",
        keywords: "color farbraum srgb p3 scrgb bt2020 hdr10 hlg",
        extended: false,
        kind: ControlKind::CycleColorProfile,
        action: HitAction::CycleDisplayColorProfile,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Whitepoint Kelvin",
        keywords: "kelvin farbtemperatur warm kalt blaufilter night light",
        extended: true,
        kind: ControlKind::NoniusKelvin,
        action: HitAction::SetDisplayKelvin,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "True-Tone",
        keywords: "true tone umgebungslicht ambient sensor",
        extended: false,
        kind: ControlKind::ToggleTrueTone,
        action: HitAction::ToggleTrueTone,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Extra dim",
        keywords: "extra dim dunkel nacht augenschutz",
        extended: false,
        kind: ControlKind::ToggleExtraDim,
        action: HitAction::ToggleExtraDim,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Hardware DC-Dimming",
        keywords: "dc dimming pwm flimmern flicker augen oled",
        extended: true,
        kind: ControlKind::ToggleDcDimming,
        action: HitAction::ToggleDcDimming,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Dynamic Hz Pacer",
        keywords: "ltpo pacer dynamic hz bildwiederholrate",
        extended: true,
        kind: ControlKind::ToggleDynamicHz,
        action: HitAction::ToggleDynamicHzPacer,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Motion mode",
        keywords: "motion animation expressive reduced",
        extended: false,
        kind: ControlKind::ToggleMotion,
        action: HitAction::ToggleMotion,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Navigation mode",
        keywords: "navigation gesture 2-button gesten",
        extended: false,
        kind: ControlKind::ToggleNavMode,
        action: HitAction::ToggleNavMode,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Spatial Audio",
        keywords: "spatial audio raumklang 3d kopfhörer sound",
        extended: false,
        kind: ControlKind::ToggleSpatialAudio,
        action: HitAction::ToggleSpatialAudio,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Head tracking",
        keywords: "head tracking spatial audio",
        extended: true,
        kind: ControlKind::ToggleHeadTracking,
        action: HitAction::ToggleHeadTracking,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Bluetooth codec",
        keywords: "ldac aptx lhdc lc3 bluetooth codec",
        extended: true,
        kind: ControlKind::CycleBtCodec,
        action: HitAction::CycleBtCodec,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "USB-DAC bit-perfect",
        keywords: "usb dac bit perfect hifi",
        extended: true,
        kind: ControlKind::ToggleUsbDacBitPerfect,
        action: HitAction::ToggleUsbDacBitPerfect,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Media volume",
        keywords: "volume lautstärke ton audio musik",
        extended: false,
        kind: ControlKind::Volume,
        action: HitAction::SetVolume,
    },
    SearchDescriptor {
        domain: SettingsDomain::PowerPerformance,
        title: "Charge limit",
        keywords: "akku laden 80% ladelimit battery schutz",
        extended: false,
        kind: ControlKind::CycleChargeLimit,
        action: HitAction::CycleChargeLimit,
    },
    SearchDescriptor {
        domain: SettingsDomain::PowerPerformance,
        title: "Slow charge",
        keywords: "slow charge nacht laden schonend strom",
        extended: false,
        kind: ControlKind::ToggleSlowCharge,
        action: HitAction::ToggleSlowCharge,
    },
    SearchDescriptor {
        domain: SettingsDomain::PowerPerformance,
        title: "Bypass charging",
        keywords: "bypass charging netzstrom gaming akku",
        extended: true,
        kind: ControlKind::ToggleBypassCharging,
        action: HitAction::ToggleBypassCharging,
    },
    SearchDescriptor {
        domain: SettingsDomain::PowerPerformance,
        title: "Performance profile",
        keywords: "performance governor leistung effizienz akku",
        extended: true,
        kind: ControlKind::CyclePerfProfile,
        action: HitAction::CyclePerfProfile,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "Modes",
        keywords: "mode modus dnd bedtime focus gaming cinema",
        extended: false,
        kind: ControlKind::CycleDeviceMode,
        action: HitAction::CycleDeviceMode,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "Dimmed LED pulse",
        keywords: "led kamera blitz benachrichtigung puls",
        extended: false,
        kind: ControlKind::ToggleNotifLedPulse,
        action: HitAction::ToggleNotifLedPulse,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "Quick Tap (2x)",
        keywords: "back tap klopfen rückseite geste screenshot",
        extended: false,
        kind: ControlKind::CycleBackTap2x,
        action: HitAction::CycleBackTap2x,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "Flip to Shhh",
        keywords: "flip shhh umdrehen stumm dnd",
        extended: false,
        kind: ControlKind::ToggleFlipToShhh,
        action: HitAction::ToggleFlipToShhh,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "Pocket guard",
        keywords: "pocket tasche proximity sperre",
        extended: false,
        kind: ControlKind::TogglePocketGuard,
        action: HitAction::TogglePocketGuard,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "Export config",
        keywords: "toml export backup config konfiguration",
        extended: false,
        kind: ControlKind::ExportToml,
        action: HitAction::SettingsExportToml,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "Import config",
        keywords: "toml import restore wiederherstellen",
        extended: false,
        kind: ControlKind::ImportToml,
        action: HitAction::SettingsImportToml,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Double tap to wake (DT2W)",
        keywords: "dt2w double tap wake touch display myron",
        extended: false,
        kind: ControlKind::ToggleDt2w,
        action: HitAction::ToggleDt2w,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "Single tap to wake (ST2W)",
        keywords: "st2w single tap wake touch display myron",
        extended: false,
        kind: ControlKind::ToggleSt2w,
        action: HitAction::ToggleSt2w,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "High touch sampling rate (HTSR)",
        keywords: "htsr touch sampling gaming latency myron",
        extended: false,
        kind: ControlKind::ToggleHtsr,
        action: HitAction::ToggleHtsr,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "Screen-off fingerprint unlock (SOFOD)",
        keywords: "sofod udfps fingerprint screen off unlock myron",
        extended: false,
        kind: ControlKind::ToggleSofod,
        action: HitAction::ToggleSofod,
    },
];

fn is_control_supported(kind: ControlKind, state: &SystemState) -> bool {
    let c = &state.hw_caps;
    match kind {
        ControlKind::ToggleEnhancedHdrBrightness => c.hdr10 || c.hbm_peak_brightness,
        ControlKind::ToggleTrueTone => c.true_tone_sensor,
        ControlKind::ToggleDcDimming => c.dc_dimming,
        ControlKind::ToggleDynamicHz => c.ltpo_dynamic_hz,
        ControlKind::ToggleSpatialAudio => c.spatial_audio,
        ControlKind::ToggleHeadTracking => c.head_tracking,
        ControlKind::ToggleUsbDacBitPerfect => c.usb_dac_connected,
        ControlKind::CycleChargeLimit => c.charge_limit,
        ControlKind::ToggleSlowCharge => c.slow_charge,
        ControlKind::ToggleBypassCharging => c.bypass_charging,
        ControlKind::ToggleNotifLedPulse => c.dimmed_led_pulse,
        ControlKind::CycleBackTap2x => c.back_tap,
        ControlKind::ToggleFlipToShhh => c.flip_to_shhh,
        ControlKind::TogglePocketGuard => c.pocket_guard,
        ControlKind::ToggleDt2w
        | ControlKind::ToggleSt2w
        | ControlKind::ToggleSofod
        | ControlKind::ToggleHtsr => c.xiaomi_touch,
        _ => true,
    }
}

/// Returns semantic search matches for `query`, filtered by hardware capabilities.
pub fn search_settings_entries(
    query: &str,
    state: &SystemState,
    extended_mode: bool,
) -> Vec<(SettingsDomain, &'static str, bool)> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let terms: Vec<&str> = q.split_whitespace().collect();
    SEARCH_INDEX
        .iter()
        .filter(|d| is_control_supported(d.kind, state))
        .filter(|d| extended_mode || !d.extended || terms.iter().any(|t| d.keywords.contains(t)))
        .filter(|d| {
            let title_l = d.title.to_ascii_lowercase();
            terms
                .iter()
                .all(|t| title_l.contains(t) || d.keywords.contains(t))
                || terms
                    .iter()
                    .any(|t| t.len() >= 4 && (title_l.contains(t) || d.keywords.contains(t)))
        })
        .map(|d| (d.domain, d.title, d.extended))
        .collect()
}

/// Computes the `MODIFIED` diff against DIOS factory defaults (`git diff` for the OS).
pub fn collect_modified_entries(config: &ShellConfig, state: &SystemState) -> Vec<ModifiedEntry> {
    let mut out = Vec::new();
    if config.theme != ThemeId::Gray100 {
        out.push(ModifiedEntry {
            key: SettingKey::Theme,
            label: "Theme",
            default_val: "Dark",
            current_val: config.theme.label().to_string(),
        });
    }
    if config.motion_mode != MotionMode::Expressive {
        out.push(ModifiedEntry {
            key: SettingKey::MotionMode,
            label: "Motion mode",
            default_val: "Expressive",
            current_val: config.motion_mode.label().to_string(),
        });
    }
    if config.nav_mode != NavMode::FullGesture {
        out.push(ModifiedEntry {
            key: SettingKey::NavMode,
            label: "Navigation mode",
            default_val: "Gestures",
            current_val: config.nav_mode.label().to_string(),
        });
    }
    if config.honeycomb_portrait_bottom {
        out.push(ModifiedEntry {
            key: SettingKey::HoneycombBottom,
            label: "Portrait Honeycomb",
            default_val: "Off",
            current_val: "On".to_string(),
        });
    }
    if config.sound_profile != SoundProfile::IbmSonic {
        out.push(ModifiedEntry {
            key: SettingKey::SoundProfile,
            label: "Sound profile",
            default_val: "IBM Sonic",
            current_val: config.sound_profile.label().to_string(),
        });
    }
    if state.display_pro.kelvin != 6500 {
        out.push(ModifiedEntry {
            key: SettingKey::Kelvin,
            label: "Whitepoint Kelvin",
            default_val: "6500 K",
            current_val: format!("{} K", state.display_pro.kelvin),
        });
    }
    if state.display_pro.extra_dim {
        out.push(ModifiedEntry {
            key: SettingKey::ExtraDim,
            label: "Extra dim",
            default_val: "Off",
            current_val: "On".to_string(),
        });
    }
    if state.display_pro.dc_dimming {
        out.push(ModifiedEntry {
            key: SettingKey::DcDimming,
            label: "DC-Dimming",
            default_val: "Off",
            current_val: "On".to_string(),
        });
    }
    if state.display_pro.screen_timeout_sec != 60 {
        out.push(ModifiedEntry {
            key: SettingKey::ScreenTimeout,
            label: "Screen timeout",
            default_val: "60 s",
            current_val: format!("{} s", state.display_pro.screen_timeout_sec),
        });
    }
    if state.power_hw.charge_limit_pct != 100 {
        out.push(ModifiedEntry {
            key: SettingKey::ChargeLimit,
            label: "Charge limit",
            default_val: "100%",
            current_val: format!("{}%", state.power_hw.charge_limit_pct),
        });
    }
    if state.power_hw.slow_charge {
        out.push(ModifiedEntry {
            key: SettingKey::SlowCharge,
            label: "Slow charge",
            default_val: "Off",
            current_val: "On".to_string(),
        });
    }
    if state.power_hw.bypass_charging {
        out.push(ModifiedEntry {
            key: SettingKey::BypassCharging,
            label: "Bypass charging",
            default_val: "Off",
            current_val: "On".to_string(),
        });
    }
    if state.sensors_hw.notif_led_pulse {
        out.push(ModifiedEntry {
            key: SettingKey::NotifLedPulse,
            label: "Dimmed LED pulse",
            default_val: "Off",
            current_val: format!("{}%", state.sensors_hw.notif_led_strength_pct),
        });
    }
    if state.device_mode != DeviceMode::Normal {
        out.push(ModifiedEntry {
            key: SettingKey::DeviceMode,
            label: "Device mode",
            default_val: "Normal",
            current_val: state.device_mode.label().to_string(),
        });
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub fn render_settings(
    canvas: &mut Canvas,
    _pal: &Palette,
    metrics: &LayoutMetrics,
    config: &ShellConfig,
    state: &SystemState,
    settings: &mut SettingsState,
    viewport: &AppViewportState,
    _chapter_name: &str,
    scheme: &M3ColorScheme,
    hits: &mut Vec<HitRegion>,
) {
    let vp = metrics.viewport;
    let sp = SettingsPalette::from_scheme(scheme);
    settings.ripple_targets.clear();
    let mut ripple_targets = Vec::new();

    // Fill entire viewport (including under status bar & gestural nav bar)
    canvas.fill_rect(vp, sp.bg);

    let top_inset = metrics.status_bar.map(|r| r.y + r.h).unwrap_or(41.14);
    let bot_inset = metrics.nav_bar.h.max(24.0);
    let body = Rect::new(
        vp.x,
        vp.y + top_inset,
        vp.w,
        (vp.h - top_inset - bot_inset).max(200.0),
    );
    let modified = collect_modified_entries(config, state);

    // Live-Action Search view (activates on focus OR non-empty query)
    if settings.search_focused || !settings.search_query.trim().is_empty() {
        render_search_results(
            canvas,
            body,
            state,
            settings,
            &sp,
            hits,
            &mut ripple_targets,
        );
        for r in &settings.ripples {
            r.draw(canvas, sp.text_primary);
        }
        settings.ripple_targets = ripple_targets;
        canvas.fill_rect(Rect::new(vp.x, vp.y, vp.w, top_inset), sp.bg);
        draw_gestural_home_pill(canvas, vp, sp.is_dark, 0.0);
        return;
    }

    // MODIFIED Diff Filter View
    if settings.modified_only {
        render_modified_diff(canvas, body, &modified, &sp, hits, &mut ripple_targets);
        for r in &settings.ripples {
            r.draw(canvas, sp.text_primary);
        }
        settings.ripple_targets = ripple_targets;
        canvas.fill_rect(Rect::new(vp.x, vp.y, vp.w, top_inset), sp.bg);
        draw_gestural_home_pill(canvas, vp, sp.is_dark, 0.0);
        return;
    }

    if metrics.is_master_detail {
        let master_w = (body.w * 0.36).clamp(260.0, 380.0);
        let master = Rect::new(body.x, body.y, master_w, body.h);
        let detail = Rect::new(
            body.x + master_w,
            body.y,
            (body.w - master_w).max(240.0),
            body.h,
        );
        homepage::render_homepage(
            canvas,
            master,
            config,
            state,
            settings,
            &sp,
            true,
            hits,
            &mut ripple_targets,
        );
        subpages::render_subpage(
            canvas,
            detail,
            config,
            state,
            settings,
            viewport,
            &sp,
            false,
            hits,
            &mut ripple_targets,
        );
    } else {
        let detail_t = settings.effective_detail_t();
        if detail_t <= 0.01 {
            homepage::render_homepage(
                canvas,
                body,
                config,
                state,
                settings,
                &sp,
                false,
                hits,
                &mut ripple_targets,
            );
        } else if detail_t >= 0.99 {
            subpages::render_subpage(
                canvas,
                body,
                config,
                state,
                settings,
                viewport,
                &sp,
                true,
                hits,
                &mut ripple_targets,
            );
        } else {
            // Shared-Axis-X compact transition (`homepage` slides left, `subpage` glides in)
            let mut ignored_hits = Vec::new();
            let mut ignored_ripples = Vec::new();
            let home_area = Rect::new(body.x - detail_t * body.w * 0.25, body.y, body.w, body.h);
            let sub_x = body.x + (1.0 - detail_t) * body.w * 0.35;
            let sub_area = Rect::new(sub_x, body.y, body.w, body.h);

            let (home_hits, home_rips) = if settings.compact_detail_open {
                (&mut ignored_hits, &mut ignored_ripples)
            } else {
                (&mut *hits, &mut ripple_targets)
            };
            homepage::render_homepage(
                canvas, home_area, config, state, settings, &sp, false, home_hits, home_rips,
            );

            canvas.fill_rect(
                Rect::new(sub_x, body.y, body.w, body.h),
                sp.bg.with_alpha_f32(detail_t),
            );
            let (sub_hits, sub_rips) = if settings.compact_detail_open {
                (&mut *hits, &mut ripple_targets)
            } else {
                (&mut ignored_hits, &mut ignored_ripples)
            };
            subpages::render_subpage(
                canvas, sub_area, config, state, settings, viewport, &sp, true, sub_hits, sub_rips,
            );
        }
    }

    for r in &settings.ripples {
        r.draw(canvas, sp.text_primary);
    }
    settings.ripple_targets = ripple_targets;

    // Solid top status-bar mask so scrolled items never bleed behind the status bar
    canvas.fill_rect(Rect::new(vp.x, vp.y, vp.w, top_inset), sp.bg);
    draw_gestural_home_pill(canvas, vp, sp.is_dark, 0.0);
}

fn render_search_results(
    canvas: &mut Canvas,
    area: Rect,
    state: &SystemState,
    settings: &mut SettingsState,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) {
    let pad = 16.0;
    let content_w = (area.w - pad * 2.0).max(200.0);

    // AOSP 17 Search Pill (`72dp` height, `40dp` radius, `20sp` text) + Back/Clear controls
    let bar = Rect::new(area.x + pad, area.y + 8.0, content_w, 72.0);
    canvas.fill_rounded_rect(bar, [40.0; 4], sp.search_bg);
    canvas.stroke_rounded_rect(bar, [40.0; 4], 1.0, sp.accent);
    let back_r = Rect::new(bar.x + 12.0, bar.y + 16.0, 40.0, 40.0);
    draw_icon(
        canvas,
        CarbonIcon::ArrowLeft,
        back_r.x + 12.0,
        back_r.y + 12.0,
        16.0,
        sp.text_primary,
    );
    hits.push(HitRegion {
        rect: back_r,
        action: HitAction::SettingsClearSearch,
    });

    let q_trim = settings.search_query.trim();
    let label = if q_trim.is_empty() {
        "Search Settings"
    } else {
        settings.search_query.as_str()
    };
    canvas.draw_text(
        Rect::new(bar.x + 56.0, bar.y + 22.0, (bar.w - 116.0).max(80.0), 28.0),
        label,
        FontFace::PlexSansRegular,
        20.0,
        if q_trim.is_empty() {
            sp.text_secondary
        } else {
            sp.text_primary
        },
        TextAlign::Left,
    );
    let clear_r = Rect::new(bar.x + bar.w - 52.0, bar.y + 16.0, 40.0, 40.0);
    draw_icon(
        canvas,
        CarbonIcon::Close,
        clear_r.x + 10.0,
        clear_r.y + 10.0,
        20.0,
        sp.text_secondary,
    );
    hits.push(HitRegion {
        rect: clear_r,
        action: HitAction::SettingsClearSearch,
    });

    let list_clip = Rect::new(
        area.x,
        bar.y + bar.h + 10.0,
        area.w,
        (area.y + area.h - (bar.y + bar.h + 10.0)).max(60.0),
    );
    let q = q_trim.to_ascii_lowercase();
    let matches: Vec<&SearchDescriptor> = if q.is_empty() {
        SEARCH_INDEX
            .iter()
            .filter(|d| is_control_supported(d.kind, state) && !d.extended)
            .take(8)
            .collect()
    } else {
        let terms: Vec<&str> = q.split_whitespace().collect();
        SEARCH_INDEX
            .iter()
            .filter(|d| is_control_supported(d.kind, state))
            .filter(|d| {
                settings.extended_mode
                    || !d.extended
                    || terms.iter().any(|t| d.keywords.contains(t))
            })
            .filter(|d| {
                let tl = d.title.to_ascii_lowercase();
                terms
                    .iter()
                    .all(|t| tl.contains(t) || d.keywords.contains(t))
                    || terms
                        .iter()
                        .any(|t| t.len() >= 4 && (tl.contains(t) || d.keywords.contains(t)))
            })
            .collect()
    };

    if matches.is_empty() {
        settings.search_max_scroll = 0.0;
        canvas.draw_text(
            Rect::new(area.x + pad, list_clip.y + 24.0, content_w, 28.0),
            "No matching settings",
            FontFace::PlexSansRegular,
            15.0,
            sp.text_secondary,
            TextAlign::Center,
        );
        return;
    }

    canvas.push_clip(list_clip);
    let start_y = list_clip.y + 4.0 - settings.search_scroll_offset;
    let mut y = start_y;
    let total = matches.len();
    for (i, d) in matches.iter().enumerate() {
        let r = Rect::new(area.x + pad, y, content_w, 72.0);
        let radii = group_corner_radii(i, total);
        // Clicking a slider search hit opens its target category instead of setting value from click X.
        let hit_action = match d.kind {
            ControlKind::Brightness | ControlKind::NoniusKelvin => {
                HitAction::SettingsSelectCategory(SettingsCategory::DisplayTouch)
            }
            ControlKind::Volume => {
                HitAction::SettingsSelectCategory(SettingsCategory::SoundVibration)
            }
            _ => d.action,
        };
        draw_setting_row(
            canvas,
            r,
            list_clip,
            radii,
            d.title,
            Some(d.domain.label()),
            sp,
            None,
            hit_action,
            hits,
            ripples,
        );
        y += 74.0;
    }
    let total_h = (y - start_y) + 16.0;
    settings.search_max_scroll = (total_h - list_clip.h).max(0.0);
    canvas.pop_clip();
}

fn render_modified_diff(
    canvas: &mut Canvas,
    area: Rect,
    modified: &[ModifiedEntry],
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) {
    let pad = 16.0;
    let content_w = (area.w - pad * 2.0).max(200.0);
    let header_bottom =
        draw_subpage_header(canvas, area, "Modified settings", true, sp, hits, ripples);
    let clip = Rect::new(
        area.x,
        header_bottom,
        area.w,
        (area.y + area.h - header_bottom).max(60.0),
    );
    let mut y = header_bottom + 8.0;

    if modified.is_empty() {
        canvas.draw_text(
            Rect::new(area.x + pad, y + 24.0, content_w, 28.0),
            "All settings match defaults",
            FontFace::PlexSansRegular,
            15.0,
            sp.text_secondary,
            TextAlign::Center,
        );
        return;
    }

    canvas.push_clip(clip);
    let total = modified.len();
    for (i, m) in modified.iter().enumerate() {
        let r = Rect::new(area.x + pad, y, content_w, 72.0);
        let radii = group_corner_radii(i, total);
        let summary = format!("{} → {}", m.default_val, m.current_val);
        draw_setting_row(
            canvas,
            r,
            clip,
            radii,
            m.label,
            Some(summary.as_str()),
            sp,
            None,
            HitAction::SettingsResetKey(m.key),
            hits,
            ripples,
        );
        y += 74.0;
        if y + 72.0 > area.y + area.h - 60.0 {
            break;
        }
    }
    canvas.pop_clip();

    let reset_r = Rect::new(area.x + pad, y + 12.0, content_w, 48.0);
    canvas.fill_rounded_rect(reset_r, [24.0; 4], sp.accent);
    canvas.draw_text(
        Rect::new(reset_r.x, reset_r.y + 14.0, reset_r.w, 20.0),
        "Reset all to defaults",
        FontFace::PlexSansMedium,
        14.0,
        sp.on_accent,
        TextAlign::Center,
    );
    hits.push(HitRegion {
        rect: reset_r,
        action: HitAction::SettingsResetAll,
    });
}
