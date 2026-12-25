//! 5-Domain DIOS Mischpult Settings:
//! - Max 2 levels deep (5 domains)
//! - Offline DE/EN semantic Live-Action Search (interactive controls in hit rows)
//! - `CORE` / `EXTENDED` inline switch
//! - `MODIFIED` filter (`git diff` for the OS with 1-tap reset)
//! - Context Anchor ("Hier-und-Jetzt")
//! - Hardware capability gating via `state.hw_caps` (no dead switches on GSIs)
//! - Declarative `dios-config.toml` export/import

use dios_ipc::{DeviceMode, SystemState};
use dios_tokens::{
    ACCENT_RAIL_W, FontFace, GRID_CELL_GAP, GRID_GUTTER, HAIRLINE_WIDTH, MotionMode, Palette, Rect,
    ThemeId, TypeScale,
};
use dios_widgets::{
    ButtonVariant, Canvas, CarbonButton, CarbonIcon, CarbonListRow, CarbonTag, CarbonTile,
    CarbonToggle, NoniusScale, TagVariant, TextAlign, draw_icon,
};

use crate::ShellConfig;
use crate::layouts::{LayoutMetrics, NavMode};
use crate::sonic::SoundProfile;
use crate::viewport::AppViewportState;
use crate::{HitAction, HitRegion};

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
            SettingsDomain::RadioNetwork => "Funk & Netz",
            SettingsDomain::DisplayAudioMotion => "Display, Audio & Motion",
            SettingsDomain::PowerPerformance => "Leistung & Energie",
            SettingsDomain::AppsContainer => "Apps & Container",
            SettingsDomain::SecurityModesSystem => "Sicherheit, Modi & System",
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

#[derive(Debug, Clone, Default)]
pub struct SettingsState {
    pub domain: SettingsDomain,
    pub compact_detail_open: bool,
    pub extended_mode: bool,
    pub modified_only: bool,
    pub search_query: String,
    pub search_focused: bool,
    pub scroll_offset: f32,
    pub toml_status: Option<String>,
    pub last_exported_toml: Option<String>,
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
    CycleColorProfile,
    NoniusKelvin,
    CycleGamma,
    NoniusHdrHeadroom,
    ToggleTrueTone,
    ToggleExtraDim,
    ToggleDcDimming,
    ToggleDynamicHz,
    CycleRefreshRate,
    ToggleAod,
    CycleTimeout,
    CycleTheme,
    ToggleMotion,
    ToggleNavMode,
    ToggleHoneycombPortrait,
    ToggleSpatialAudio,
    ToggleHeadTracking,
    CycleBtCodec,
    ToggleUsbDacBitPerfect,
    ToggleMultiAudioRouting,
    Volume,
    CycleSoundProfile,
    CycleChargeLimit,
    ToggleSlowCharge,
    ToggleBypassCharging,
    CyclePerfProfile,
    ToggleForceDark,
    ToggleClipZero,
    ToggleMonoFocus,
    CycleDeviceMode,
    ToggleNotifLedPulse,
    CycleBackTap2x,
    ToggleFlipToShhh,
    TogglePocketGuard,
    NoniusHaptic,
    ExportToml,
    ImportToml,
}

struct SearchDescriptor {
    domain: SettingsDomain,
    title: &'static str,
    keywords: &'static str,
    extended: bool,
    kind: ControlKind,
}

const SEARCH_INDEX: &[SearchDescriptor] = &[
    SearchDescriptor {
        domain: SettingsDomain::RadioNetwork,
        title: "WI-FI 6E",
        keywords: "wifi wlan internet wireless funk netz",
        extended: false,
        kind: ControlKind::ToggleWifi,
    },
    SearchDescriptor {
        domain: SettingsDomain::RadioNetwork,
        title: "BLUETOOTH",
        keywords: "bluetooth bt kopfhörer headphones audio wireless",
        extended: false,
        kind: ControlKind::ToggleBluetooth,
    },
    SearchDescriptor {
        domain: SettingsDomain::RadioNetwork,
        title: "MOBILE DATA",
        keywords: "mobile data 5g lte mobilfunk sim",
        extended: false,
        kind: ControlKind::ToggleMobileData,
    },
    SearchDescriptor {
        domain: SettingsDomain::RadioNetwork,
        title: "HOTSPOT",
        keywords: "hotspot tethering ap access point",
        extended: false,
        kind: ControlKind::ToggleHotspot,
    },
    SearchDescriptor {
        domain: SettingsDomain::RadioNetwork,
        title: "NFC",
        keywords: "nfc contactless bezahlen tap",
        extended: false,
        kind: ControlKind::ToggleNfc,
    },
    SearchDescriptor {
        domain: SettingsDomain::RadioNetwork,
        title: "VPN TUNNEL",
        keywords: "vpn wireguard privacy tunnel sicherheit",
        extended: true,
        kind: ControlKind::ToggleVpn,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "BRIGHTNESS",
        keywords: "brightness helligkeit dunkel display screen",
        extended: false,
        kind: ControlKind::Brightness,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "SCREEN TIMEOUT",
        keywords: "display geht zu schnell aus timeout ruhezustand sperre sleep screen off",
        extended: false,
        kind: ControlKind::CycleTimeout,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "COLOR PROFILE (HWC)",
        keywords: "color farbraum srgb p3 scrgb bt2020 hdr10 hlg",
        extended: false,
        kind: ControlKind::CycleColorProfile,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "KELVIN WHITEPOINT",
        keywords: "kelvin farbtemperatur warm kalt blaufilter night light",
        extended: true,
        kind: ControlKind::NoniusKelvin,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "GAMMA CURVE",
        keywords: "gamma 2.0 2.2 2.4 pq kalibrierung calibration",
        extended: true,
        kind: ControlKind::CycleGamma,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "HDR HEADROOM",
        keywords: "hdr headroom peak brightness hbm nits",
        extended: true,
        kind: ControlKind::NoniusHdrHeadroom,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "TRUE-TONE ADAPTIVE",
        keywords: "true tone umgebungslicht ambient sensor farbtemperatur",
        extended: false,
        kind: ControlKind::ToggleTrueTone,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "EXTRA-DIM",
        keywords: "extra dim dunkel nacht augenschutz minimum brightness",
        extended: false,
        kind: ControlKind::ToggleExtraDim,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "HARDWARE DC-DIMMING",
        keywords: "dc dimming pwm flimmern flicker augen oled",
        extended: true,
        kind: ControlKind::ToggleDcDimming,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "DYNAMIC HZ PACER (LTPO)",
        keywords: "ltpo pacer dynamic hz bildwiederholrate akku sparen",
        extended: true,
        kind: ControlKind::ToggleDynamicHz,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "REFRESH RATE",
        keywords: "refresh rate 60hz 90hz 120hz 144hz hz",
        extended: false,
        kind: ControlKind::CycleRefreshRate,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "ALWAYS-ON DISPLAY (AOD)",
        keywords: "aod always on display uhr screensaver oled",
        extended: false,
        kind: ControlKind::ToggleAod,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "CARBON PALETTE",
        keywords: "theme palette farbe oled blueprint amber paper white",
        extended: false,
        kind: ControlKind::CycleTheme,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "MOTION ENGINE",
        keywords: "motion animation expressive reduced aura federphysik",
        extended: false,
        kind: ControlKind::ToggleMotion,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "SPATIAL AUDIO",
        keywords: "spatial audio raumklang 3d kopfhörer sound",
        extended: false,
        kind: ControlKind::ToggleSpatialAudio,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "BT CODEC",
        keywords: "ldac aptx lhdc lc3 bluetooth codec hi-res kopfhörer",
        extended: true,
        kind: ControlKind::CycleBtCodec,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "MEDIA VOLUME",
        keywords: "volume lautstärke ton audio musik",
        extended: false,
        kind: ControlKind::Volume,
    },
    SearchDescriptor {
        domain: SettingsDomain::DisplayAudioMotion,
        title: "IBM SONIC PROFILE",
        keywords: "sonic sound klicks audio haptik",
        extended: false,
        kind: ControlKind::CycleSoundProfile,
    },
    SearchDescriptor {
        domain: SettingsDomain::PowerPerformance,
        title: "CHARGE LIMIT",
        keywords: "akku laden 80% ladelimit battery schutz",
        extended: false,
        kind: ControlKind::CycleChargeLimit,
    },
    SearchDescriptor {
        domain: SettingsDomain::PowerPerformance,
        title: "SLOW CHARGE",
        keywords: "slow charge nacht laden schonend strom",
        extended: false,
        kind: ControlKind::ToggleSlowCharge,
    },
    SearchDescriptor {
        domain: SettingsDomain::PowerPerformance,
        title: "BYPASS CHARGING",
        keywords: "bypass charging netzstrom gaming akku kalt",
        extended: true,
        kind: ControlKind::ToggleBypassCharging,
    },
    SearchDescriptor {
        domain: SettingsDomain::PowerPerformance,
        title: "diosd PERF PROFILE",
        keywords: "performance governor leistung effizienz akku",
        extended: true,
        kind: ControlKind::CyclePerfProfile,
    },
    SearchDescriptor {
        domain: SettingsDomain::AppsContainer,
        title: "CONTAINER FORCE-DARK",
        keywords: "force dark oled app sandbox container",
        extended: false,
        kind: ControlKind::ToggleForceDark,
    },
    SearchDescriptor {
        domain: SettingsDomain::AppsContainer,
        title: "CONTAINER 0PX CLIP",
        keywords: "0px ecken clipping abgerundet container",
        extended: true,
        kind: ControlKind::ToggleClipZero,
    },
    SearchDescriptor {
        domain: SettingsDomain::AppsContainer,
        title: "MONOCHROM FOCUS",
        keywords: "monochrom grau fokus ablenkung app",
        extended: false,
        kind: ControlKind::ToggleMonoFocus,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "DEVICE MODE",
        keywords: "mode modus dnd schlafenszeit bedtime fokus gaming kino",
        extended: false,
        kind: ControlKind::CycleDeviceMode,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "DIMMED LED PULSE",
        keywords: "led kamera blitz benachrichtigung puls notification",
        extended: false,
        kind: ControlKind::ToggleNotifLedPulse,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "BACK-TAP 2X",
        keywords: "back tap klopfen rückseite geste screenshot",
        extended: false,
        kind: ControlKind::CycleBackTap2x,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "FLIP-TO-SHHH",
        keywords: "flip shhh umdrehen stumm dnd",
        extended: false,
        kind: ControlKind::ToggleFlipToShhh,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "POCKET GUARD",
        keywords: "pocket tasche proximity sperre",
        extended: false,
        kind: ControlKind::TogglePocketGuard,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "HAPTIC STRENGTH",
        keywords: "haptik vibration feedback stärke",
        extended: true,
        kind: ControlKind::NoniusHaptic,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "EXPORT dios-config.toml",
        keywords: "toml export backup config konfiguration",
        extended: false,
        kind: ControlKind::ExportToml,
    },
    SearchDescriptor {
        domain: SettingsDomain::SecurityModesSystem,
        title: "IMPORT dios-config.toml",
        keywords: "toml import restore wiederherstellen",
        extended: false,
        kind: ControlKind::ImportToml,
    },
];

fn is_control_supported(kind: ControlKind, state: &SystemState) -> bool {
    let c = &state.hw_caps;
    match kind {
        ControlKind::NoniusHdrHeadroom => c.hdr10 || c.hbm_peak_brightness,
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
        ControlKind::NoniusHaptic => c.haptics,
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
            label: "Farbschema",
            default_val: "Gray 100",
            current_val: config.theme.label().to_string(),
        });
    }
    if config.motion_mode != MotionMode::Expressive {
        out.push(ModifiedEntry {
            key: SettingKey::MotionMode,
            label: "MOTION ENGINE",
            default_val: "EXPRESSIVE",
            current_val: config.motion_mode.label().to_string(),
        });
    }
    if config.nav_mode != NavMode::TwoButtonHybrid {
        out.push(ModifiedEntry {
            key: SettingKey::NavMode,
            label: "NAV MODE",
            default_val: "2-BUTTON",
            current_val: config.nav_mode.label().to_string(),
        });
    }
    if config.honeycomb_portrait_bottom {
        out.push(ModifiedEntry {
            key: SettingKey::HoneycombBottom,
            label: "PORTRAIT HONEYCOMB",
            default_val: "OFF",
            current_val: "ON".to_string(),
        });
    }
    if config.sound_profile != SoundProfile::IbmSonic {
        out.push(ModifiedEntry {
            key: SettingKey::SoundProfile,
            label: "SONIC PROFILE",
            default_val: "IBM SONIC",
            current_val: config.sound_profile.label().to_string(),
        });
    }
    if state.display_pro.kelvin != 6500 {
        out.push(ModifiedEntry {
            key: SettingKey::Kelvin,
            label: "WHITEPOINT KELVIN",
            default_val: "6500 K",
            current_val: format!("{} K", state.display_pro.kelvin),
        });
    }
    if state.display_pro.extra_dim {
        out.push(ModifiedEntry {
            key: SettingKey::ExtraDim,
            label: "EXTRA-DIM",
            default_val: "OFF",
            current_val: "ON".to_string(),
        });
    }
    if state.display_pro.dc_dimming {
        out.push(ModifiedEntry {
            key: SettingKey::DcDimming,
            label: "DC-DIMMING",
            default_val: "OFF",
            current_val: "ON".to_string(),
        });
    }
    if state.display_pro.screen_timeout_sec != 60 {
        out.push(ModifiedEntry {
            key: SettingKey::ScreenTimeout,
            label: "SCREEN TIMEOUT",
            default_val: "60 S",
            current_val: format!("{} S", state.display_pro.screen_timeout_sec),
        });
    }
    if state.power_hw.charge_limit_pct != 100 {
        out.push(ModifiedEntry {
            key: SettingKey::ChargeLimit,
            label: "CHARGE LIMIT",
            default_val: "100%",
            current_val: format!("{}%", state.power_hw.charge_limit_pct),
        });
    }
    if state.power_hw.slow_charge {
        out.push(ModifiedEntry {
            key: SettingKey::SlowCharge,
            label: "SLOW CHARGE",
            default_val: "OFF",
            current_val: "ON".to_string(),
        });
    }
    if state.power_hw.bypass_charging {
        out.push(ModifiedEntry {
            key: SettingKey::BypassCharging,
            label: "BYPASS CHARGING",
            default_val: "OFF",
            current_val: "ON".to_string(),
        });
    }
    if state.sensors_hw.notif_led_pulse {
        out.push(ModifiedEntry {
            key: SettingKey::NotifLedPulse,
            label: "DIMMED LED PULSE",
            default_val: "OFF",
            current_val: format!("{}%", state.sensors_hw.notif_led_strength_pct),
        });
    }
    if state.device_mode != DeviceMode::Normal {
        out.push(ModifiedEntry {
            key: SettingKey::DeviceMode,
            label: "DEVICE MODE",
            default_val: "NORMAL",
            current_val: state.device_mode.label().to_string(),
        });
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub fn render_settings(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    config: &ShellConfig,
    state: &SystemState,
    settings: &SettingsState,
    viewport: &AppViewportState,
    chapter_name: &str,
    hits: &mut Vec<HitRegion>,
) {
    let area = metrics.content_area;
    // 100% opaque #161616 surface so background shader never bleeds through Settings
    canvas.fill_rect(area, pal.background);

    let pad = GRID_GUTTER;
    let gap = GRID_GUTTER;

    let modified = collect_modified_entries(config, state);
    let eyebrow_r = Rect::new(area.x + pad, area.y + 10.0, area.w - pad * 2.0, 14.0);
    canvas.draw_text(
        eyebrow_r,
        "DIOS MISCHPULT · 5 DOMÄNEN",
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.link_primary,
        TextAlign::Left,
    );
    let title_r = Rect::new(area.x + pad, eyebrow_r.y + 16.0, area.w - pad * 2.0, 28.0);
    canvas.draw_text(
        title_r,
        "Einstellungen",
        FontFace::PlexSansLight,
        22.0,
        pal.text_primary,
        TextAlign::Left,
    );

    let header_h = 36.0;
    let header_rect = Rect::new(area.x + pad, title_r.y + 30.0, area.w - pad * 2.0, header_h);
    render_settings_header(canvas, pal, header_rect, settings, modified.len(), hits);

    let body_y = header_rect.y + header_h + 8.0;
    let body_h = (area.y + area.h - pad - body_y).max(160.0);

    // Live-Action Search Mode replaces domain panes with instant interactive controls
    if !settings.search_query.trim().is_empty() {
        let search_rect = Rect::new(area.x + pad, body_y, area.w - pad * 2.0, body_h);
        render_search_results(
            canvas,
            pal,
            search_rect,
            config,
            state,
            settings,
            viewport,
            hits,
        );
        canvas.clear_tile_transform();
        return;
    }

    // MODIFIED Diff Filter View
    if settings.modified_only {
        let mod_rect = Rect::new(area.x + pad, body_y, area.w - pad * 2.0, body_h);
        render_modified_diff(canvas, pal, mod_rect, &modified, hits);
        canvas.clear_tile_transform();
        return;
    }

    if metrics.is_master_detail {
        let master_w = (area.w * 0.32).clamp(210.0, 310.0);
        let detail_w = (area.w - pad * 2.0 - gap - master_w).max(200.0);
        let master = Rect::new(area.x + pad, body_y, master_w, body_h);
        let detail = Rect::new(area.x + pad + master_w + gap, body_y, detail_w, body_h);
        render_master_domains(canvas, pal, master, settings.domain, hits);
        render_domain_detail(
            canvas,
            pal,
            detail,
            config,
            state,
            settings,
            viewport,
            chapter_name,
            false,
            hits,
        );
    } else {
        let full = Rect::new(area.x + pad, body_y, area.w - pad * 2.0, body_h);
        if settings.compact_detail_open {
            render_domain_detail(
                canvas,
                pal,
                full,
                config,
                state,
                settings,
                viewport,
                chapter_name,
                true,
                hits,
            );
        } else {
            render_master_domains(canvas, pal, full, settings.domain, hits);
        }
    }
    canvas.clear_tile_transform();
}

fn render_settings_header(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
    settings: &SettingsState,
    modified_count: usize,
    hits: &mut Vec<HitRegion>,
) {
    canvas.fill_rect(rect, pal.cell_surface);
    canvas.stroke_rect(rect, HAIRLINE_WIDTH, pal.divider);

    let ext_w = 72.0;
    let mod_w = 88.0;
    let search_w = (rect.w - ext_w - mod_w - 20.0).max(110.0);
    let search_r = Rect::new(rect.x + 4.0, rect.y + 4.0, search_w, rect.h - 8.0);
    canvas.fill_rect(search_r, pal.background);
    canvas.stroke_rect(
        search_r,
        HAIRLINE_WIDTH,
        if settings.search_focused {
            pal.accent_active
        } else {
            pal.divider
        },
    );
    let search_text = if settings.search_query.is_empty() {
        "Suchen (DE/EN)..."
    } else {
        settings.search_query.as_str()
    };
    canvas.draw_text(
        Rect::new(search_r.x + 8.0, search_r.y + 5.0, search_r.w - 34.0, 20.0),
        search_text,
        FontFace::PlexSansRegular,
        TypeScale::LABEL,
        if settings.search_query.is_empty() {
            pal.text_helper
        } else {
            pal.text_primary
        },
        TextAlign::Left,
    );
    hits.push(HitRegion {
        rect: search_r,
        action: HitAction::SettingsFocusSearch,
    });

    if !settings.search_query.is_empty() {
        let clr_r = Rect::new(search_r.x + search_r.w - 28.0, search_r.y + 2.0, 24.0, 24.0);
        draw_icon(
            canvas,
            CarbonIcon::Close,
            clr_r.x + 5.0,
            clr_r.y + 5.0,
            14.0,
            pal.text_secondary,
        );
        hits.push(HitRegion {
            rect: clr_r,
            action: HitAction::SettingsClearSearch,
        });
    }

    let ext_r = Rect::new(
        search_r.x + search_w + 6.0,
        rect.y + 4.0,
        ext_w,
        rect.h - 8.0,
    );
    CarbonButton::new(
        ext_r,
        if settings.extended_mode {
            "EXT"
        } else {
            "CORE"
        },
        if settings.extended_mode {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        },
    )
    .render(canvas, pal);
    hits.push(HitRegion {
        rect: ext_r,
        action: HitAction::SettingsToggleExtended,
    });

    let mod_r = Rect::new(ext_r.x + ext_w + 6.0, rect.y + 4.0, mod_w, rect.h - 8.0);
    CarbonButton::new(
        mod_r,
        &format!("DIFF ({modified_count})"),
        if settings.modified_only {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        },
    )
    .render(canvas, pal);
    hits.push(HitRegion {
        rect: mod_r,
        action: HitAction::SettingsToggleModified,
    });
}

fn domain_icon(dom: SettingsDomain) -> CarbonIcon {
    match dom {
        SettingsDomain::RadioNetwork => CarbonIcon::Wifi,
        SettingsDomain::DisplayAudioMotion => CarbonIcon::Display,
        SettingsDomain::PowerPerformance => CarbonIcon::Battery,
        SettingsDomain::AppsContainer => CarbonIcon::Layers,
        SettingsDomain::SecurityModesSystem => CarbonIcon::Shield,
    }
}

fn render_master_domains(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
    selected: SettingsDomain,
    hits: &mut Vec<HitRegion>,
) {
    let inner = CarbonTile::new(rect, "MISCHPULT-DOMÄNEN")
        .with_subtitle("5 BEREICHE")
        .with_icon(CarbonIcon::Settings, pal.link_primary)
        .render(canvas, pal);

    let row_h = ((inner.h - 16.0) / SettingsDomain::ALL.len() as f32).clamp(48.0, 62.0);
    for (idx, dom) in SettingsDomain::ALL.iter().enumerate() {
        let r = Rect::new(
            inner.x,
            inner.y + idx as f32 * (row_h + GRID_CELL_GAP),
            inner.w,
            row_h,
        );
        if r.y + r.h > rect.y + rect.h - 6.0 {
            break;
        }
        let is_sel = *dom == selected;
        canvas.fill_rect(
            r,
            if is_sel {
                pal.layer_01
            } else {
                pal.cell_surface
            },
        );
        canvas.stroke_rect(r, HAIRLINE_WIDTH, pal.divider);
        if is_sel {
            canvas.fill_rect(Rect::new(r.x, r.y, ACCENT_RAIL_W, r.h), pal.accent_active);
        }
        draw_icon(
            canvas,
            domain_icon(*dom),
            r.x + 12.0,
            r.y + (r.h - 18.0) * 0.5,
            18.0,
            if is_sel {
                pal.accent_active
            } else {
                pal.text_secondary
            },
        );
        canvas.draw_text(
            Rect::new(r.x + 40.0, r.y + 8.0, (r.w - 68.0).max(0.0), 14.0),
            dom.index_code(),
            FontFace::PlexMonoRegular,
            TypeScale::EYEBROW,
            pal.text_helper,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(r.x + 40.0, r.y + 22.0, (r.w - 68.0).max(0.0), 22.0),
            dom.label(),
            FontFace::PlexSansMedium,
            TypeScale::BODY,
            pal.text_primary,
            TextAlign::Left,
        );
        draw_icon(
            canvas,
            CarbonIcon::ChevronRight,
            r.x + r.w - 24.0,
            r.y + (r.h - 14.0) * 0.5,
            14.0,
            pal.text_helper,
        );
        hits.push(HitRegion {
            rect: r,
            action: HitAction::SettingsSelectDomain(*dom),
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn render_domain_detail(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
    config: &ShellConfig,
    state: &SystemState,
    settings: &SettingsState,
    viewport: &AppViewportState,
    chapter_name: &str,
    show_back_btn: bool,
    hits: &mut Vec<HitRegion>,
) {
    let sub = if settings.extended_mode {
        "EXTENDED"
    } else {
        "CORE"
    };
    let inner = CarbonTile::new(rect, settings.domain.index_code())
        .with_title(settings.domain.label())
        .with_subtitle(sub)
        .render(canvas, pal);

    let mut y = inner.y - settings.scroll_offset;
    let max_y = rect.y + rect.h - 8.0;

    if show_back_btn {
        let back_r = Rect::new(inner.x, inner.y, 116.0, 28.0);
        CarbonButton::new(back_r, "Domänen", ButtonVariant::Secondary)
            .with_icon(CarbonIcon::ChevronLeft)
            .render(canvas, pal);
        hits.push(HitRegion {
            rect: back_r,
            action: HitAction::SettingsBackToList,
        });
        y += 36.0;
    }

    let clip_top = if show_back_btn {
        inner.y + 34.0
    } else {
        inner.y
    };
    canvas.push_clip(Rect::new(
        inner.x,
        clip_top,
        inner.w,
        (max_y - clip_top).max(40.0),
    ));

    // Context Anchor ("Hier-und-Jetzt")
    if let Some(anchor) = context_anchor_label(state, viewport) {
        let anc_r = Rect::new(inner.x, y, inner.w, 30.0);
        if anc_r.y >= inner.y - 4.0 && anc_r.y + anc_r.h <= max_y {
            canvas.fill_rect(anc_r, pal.layer_02);
            canvas.stroke_rect(anc_r, HAIRLINE_WIDTH, pal.signal_action);
            CarbonTag::new(
                Rect::new(anc_r.x + 6.0, anc_r.y + 5.0, 92.0, 20.0),
                "LIVE ANCHOR",
                TagVariant::Signal,
            )
            .render(canvas, pal);
            canvas.draw_text(
                Rect::new(anc_r.x + 106.0, anc_r.y + 6.0, anc_r.w - 114.0, 18.0),
                &anchor,
                FontFace::PlexMonoRegular,
                TypeScale::MONO_TELEMETRY,
                pal.text_primary,
                TextAlign::Left,
            );
        }
        y += 36.0;
    }

    let controls: Vec<ControlKind> = match settings.domain {
        SettingsDomain::RadioNetwork => {
            let mut list = vec![
                ControlKind::ToggleWifi,
                ControlKind::ToggleBluetooth,
                ControlKind::ToggleMobileData,
                ControlKind::ToggleHotspot,
                ControlKind::ToggleNfc,
            ];
            if settings.extended_mode {
                list.push(ControlKind::ToggleVpn);
            }
            list
        }
        SettingsDomain::DisplayAudioMotion => {
            let mut list = vec![
                ControlKind::Brightness,
                ControlKind::CycleColorProfile,
                ControlKind::CycleRefreshRate,
                ControlKind::ToggleAod,
                ControlKind::CycleTimeout,
                ControlKind::CycleTheme,
                ControlKind::ToggleMotion,
                ControlKind::Volume,
                ControlKind::CycleSoundProfile,
                ControlKind::ToggleSpatialAudio,
            ];
            if state.hw_caps.true_tone_sensor {
                list.push(ControlKind::ToggleTrueTone);
            }
            list.push(ControlKind::ToggleExtraDim);
            if settings.extended_mode {
                list.push(ControlKind::NoniusKelvin);
                list.push(ControlKind::CycleGamma);
                list.push(ControlKind::NoniusHdrHeadroom);
                list.push(ControlKind::ToggleDcDimming);
                list.push(ControlKind::ToggleDynamicHz);
                list.push(ControlKind::ToggleHeadTracking);
                list.push(ControlKind::CycleBtCodec);
                list.push(ControlKind::ToggleUsbDacBitPerfect);
                list.push(ControlKind::ToggleMultiAudioRouting);
                list.push(ControlKind::ToggleNavMode);
                list.push(ControlKind::ToggleHoneycombPortrait);
            }
            list
        }
        SettingsDomain::PowerPerformance => {
            let mut list = vec![ControlKind::CycleChargeLimit, ControlKind::ToggleSlowCharge];
            if settings.extended_mode {
                list.push(ControlKind::ToggleBypassCharging);
                list.push(ControlKind::CyclePerfProfile);
            }
            list
        }
        SettingsDomain::AppsContainer => {
            let mut list = vec![ControlKind::ToggleForceDark, ControlKind::ToggleMonoFocus];
            if settings.extended_mode {
                list.push(ControlKind::ToggleClipZero);
            }
            list
        }
        SettingsDomain::SecurityModesSystem => {
            let mut list = vec![
                ControlKind::CycleDeviceMode,
                ControlKind::ToggleNotifLedPulse,
                ControlKind::CycleBackTap2x,
                ControlKind::ToggleFlipToShhh,
                ControlKind::TogglePocketGuard,
                ControlKind::ExportToml,
                ControlKind::ImportToml,
            ];
            if settings.extended_mode {
                list.push(ControlKind::NoniusHaptic);
            }
            list
        }
    };

    for kind in controls {
        if !is_control_supported(kind, state) {
            continue;
        }
        let h = control_height(kind);
        let row = Rect::new(inner.x, y, inner.w, h);
        if row.y >= inner.y - 2.0 && row.y + row.h <= max_y {
            render_control(canvas, pal, row, kind, config, state, viewport, hits);
        }
        y += h + 6.0;
    }

    // Domain info footer & live Wi-Fi / Bluetooth device lists when space permits
    if settings.domain == SettingsDomain::RadioNetwork {
        let scan_r = Rect::new(inner.x, y, inner.w, 30.0);
        if scan_r.y >= inner.y - 2.0 && scan_r.y + scan_r.h <= max_y {
            CarbonButton::new(scan_r, "Scan Wi-Fi Networks", ButtonVariant::Secondary)
                .with_icon(CarbonIcon::Wifi)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect: scan_r,
                action: HitAction::ScanWifi,
            });
        }
        y += 36.0;

        for (idx, net) in state.network.wifi_networks.iter().take(5).enumerate() {
            let row = Rect::new(inner.x, y, inner.w, 30.0);
            if row.y >= inner.y - 2.0 && row.y + row.h <= max_y {
                let tag = if net.connected {
                    "CONNECTED"
                } else if net.secured {
                    "WPA"
                } else {
                    "OPEN"
                };
                CarbonListRow::new(row, &net.ssid, &format!("{tag} · {} dBm", net.rssi))
                    .render(canvas, pal);
                hits.push(HitRegion {
                    rect: row,
                    action: HitAction::ConnectWifiIndex(idx),
                });
            }
            y += 34.0;
        }

        for dev in state.network.bt_devices.iter().take(4) {
            let row = Rect::new(inner.x, y, inner.w, 28.0);
            if row.y >= inner.y - 2.0 && row.y + row.h <= max_y {
                CarbonListRow::new(
                    row,
                    &dev.name,
                    if dev.connected { "CONNECTED" } else { "PAIRED" },
                )
                .render(canvas, pal);
            }
            y += 32.0;
        }
    } else if settings.domain == SettingsDomain::DisplayAudioMotion && y + 28.0 <= max_y {
        let ch_btn = Rect::new(inner.x, y, inner.w, 28.0);
        CarbonButton::new(
            ch_btn,
            &format!("AURA CHAPTER: {chapter_name}"),
            ButtonVariant::Ghost,
        )
        .render(canvas, pal);
        hits.push(HitRegion {
            rect: ch_btn,
            action: HitAction::NextChapter,
        });
    } else if settings.domain == SettingsDomain::PowerPerformance && y + 28.0 <= max_y {
        CarbonListRow::new(
            Rect::new(inner.x, y, inner.w, 26.0),
            "BATTERY / POWER",
            &format!(
                "{}% · +{:.1}W · {:.1}C",
                state.battery.percent, state.battery.wattage_w, state.battery.temp_c
            ),
        )
        .render(canvas, pal);
    } else if settings.domain == SettingsDomain::SecurityModesSystem
        && let Some(msg) = &settings.toml_status
        && y + 26.0 <= max_y
    {
        CarbonListRow::new(Rect::new(inner.x, y, inner.w, 26.0), "TOML-Status", msg)
            .render(canvas, pal);
    }
    canvas.pop_clip();
}

#[allow(clippy::too_many_arguments)]
fn render_search_results(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
    config: &ShellConfig,
    state: &SystemState,
    settings: &SettingsState,
    viewport: &AppViewportState,
    hits: &mut Vec<HitRegion>,
) {
    let matches: Vec<&SearchDescriptor> = {
        let q = settings.search_query.trim().to_ascii_lowercase();
        let terms: Vec<&str> = q.split_whitespace().collect();
        SEARCH_INDEX
            .iter()
            .filter(|d| is_control_supported(d.kind, state))
            .filter(|d| {
                let title_l = d.title.to_ascii_lowercase();
                terms
                    .iter()
                    .all(|t| title_l.contains(t) || d.keywords.contains(t))
                    || terms
                        .iter()
                        .any(|t| t.len() >= 4 && (title_l.contains(t) || d.keywords.contains(t)))
            })
            .collect()
    };

    let inner = CarbonTile::new(rect, "LIVE-ACTION SEARCH")
        .with_subtitle(&format!("{} HITS", matches.len()))
        .render(canvas, pal);

    if matches.is_empty() {
        CarbonListRow::new(
            Rect::new(inner.x, inner.y, inner.w, 30.0),
            "NO MATCH",
            "TRY: TIMEOUT, KELVIN, 80%, GAMING",
        )
        .render(canvas, pal);
        return;
    }

    let mut y = inner.y;
    let max_y = rect.y + rect.h - 8.0;
    for desc in matches {
        let h = control_height(desc.kind);
        if y + h > max_y {
            break;
        }
        let domain_tag_w = 104.0;
        let tag_r = Rect::new(inner.x, y + 4.0, domain_tag_w, 22.0);
        CarbonTag::new(
            tag_r,
            desc.domain.short_label(),
            if desc.extended {
                TagVariant::Signal
            } else {
                TagVariant::Gray
            },
        )
        .render(canvas, pal);

        let ctrl_r = Rect::new(
            inner.x + domain_tag_w + 8.0,
            y,
            (inner.w - domain_tag_w - 8.0).max(120.0),
            h,
        );
        render_control(
            canvas, pal, ctrl_r, desc.kind, config, state, viewport, hits,
        );
        y += h + 6.0;
    }
}

fn render_modified_diff(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
    modified: &[ModifiedEntry],
    hits: &mut Vec<HitRegion>,
) {
    let inner = CarbonTile::new(rect, "MODIFIED PARAMETERS (DIFF)")
        .with_subtitle(&format!("{} CHANGED", modified.len()))
        .render(canvas, pal);

    if modified.is_empty() {
        CarbonListRow::new(
            Rect::new(inner.x, inner.y, inner.w, 30.0),
            "CLEAN",
            "ALL PARAMETERS AT FACTORY DEFAULT",
        )
        .render(canvas, pal);
        return;
    }

    let mut y = inner.y;
    let max_y = rect.y + rect.h - 40.0;
    for entry in modified {
        if y + 32.0 > max_y {
            break;
        }
        let row_r = Rect::new(inner.x, y, inner.w - 76.0, 30.0);
        CarbonListRow::new(
            row_r,
            entry.label,
            &format!("{} -> {}", entry.default_val, entry.current_val),
        )
        .render(canvas, pal);
        let rst_r = Rect::new(inner.x + inner.w - 70.0, y, 70.0, 30.0);
        CarbonButton::new(rst_r, "RESET", ButtonVariant::Secondary).render(canvas, pal);
        hits.push(HitRegion {
            rect: rst_r,
            action: HitAction::SettingsResetKey(entry.key),
        });
        y += 34.0;
    }

    let all_r = Rect::new(inner.x, rect.y + rect.h - 36.0, inner.w, 30.0);
    CarbonButton::new(
        all_r,
        "RESET ALL TO FACTORY DEFAULTS",
        ButtonVariant::Danger,
    )
    .render(canvas, pal);
    hits.push(HitRegion {
        rect: all_r,
        action: HitAction::SettingsResetAll,
    });
}

fn context_anchor_label(state: &SystemState, viewport: &AppViewportState) -> Option<String> {
    if let Some(bt) = &state.hw_caps.bt_connected_device {
        return Some(format!("{bt} · {}", state.audio_pro.bt_codec.label()));
    }
    if state.hw_caps.usb_dac_connected {
        return Some(format!(
            "USB-DAC · BIT-PERFECT {}",
            if state.audio_pro.usb_dac_bit_perfect {
                "ON"
            } else {
                "OFF"
            }
        ));
    }
    if !viewport.active_package.is_empty() {
        return Some(format!("APP CONTAINER · {}", viewport.active_label));
    }
    None
}

fn control_height(kind: ControlKind) -> f32 {
    match kind {
        ControlKind::Brightness
        | ControlKind::Volume
        | ControlKind::NoniusKelvin
        | ControlKind::NoniusHdrHeadroom
        | ControlKind::NoniusHaptic => 42.0,
        ControlKind::ToggleWifi | ControlKind::ToggleBluetooth | ControlKind::ToggleMobileData => {
            42.0
        }
        _ => 34.0,
    }
}

#[allow(clippy::too_many_arguments)]
fn render_control(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
    kind: ControlKind,
    config: &ShellConfig,
    state: &SystemState,
    viewport: &AppViewportState,
    hits: &mut Vec<HitRegion>,
) {
    match kind {
        ControlKind::ToggleWifi => {
            let sub = if !state.network.wifi_enabled {
                "Wireless radio disabled"
            } else {
                state.network.wifi_ssid.as_deref().unwrap_or("Scanning...")
            };
            CarbonToggle::new(rect, "Wi-Fi", state.network.wifi_enabled)
                .with_subtitle(sub)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleWifi,
            });
        }
        ControlKind::ToggleBluetooth => {
            let sub = if !state.network.bluetooth_enabled {
                "Bluetooth radio off"
            } else {
                state
                    .hw_caps
                    .bt_connected_device
                    .as_deref()
                    .unwrap_or("Discoverable / Ready")
            };
            CarbonToggle::new(rect, "Bluetooth", state.network.bluetooth_enabled)
                .with_subtitle(sub)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleBluetooth,
            });
        }
        ControlKind::ToggleMobileData => {
            let sub = if state.network.sim_carrier.is_empty() {
                "Cellular data"
            } else {
                state.network.sim_carrier.as_str()
            };
            CarbonToggle::new(rect, "Mobile Data", state.network.mobile_data_enabled)
                .with_subtitle(sub)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleMobileData,
            });
        }
        ControlKind::ToggleHotspot => {
            CarbonToggle::new(rect, "Hotspot", state.network.hotspot_enabled).render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleHotspot,
            });
        }
        ControlKind::ToggleNfc => {
            CarbonToggle::new(rect, "NFC", state.network.nfc_enabled).render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleNfc,
            });
        }
        ControlKind::ToggleVpn => {
            CarbonToggle::new(rect, "VPN-Tunnel", state.network.vpn_active).render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleVpn,
            });
        }
        ControlKind::Brightness => {
            NoniusScale::new(rect, "Helligkeit", state.brightness).render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::SetBrightness,
            });
        }
        ControlKind::CycleColorProfile => {
            CarbonButton::new(
                rect,
                &format!("Farbprofil: {}", state.display_pro.color_profile.label()),
                ButtonVariant::Secondary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::CycleDisplayColorProfile,
            });
        }
        ControlKind::NoniusKelvin => {
            let norm = ((state.display_pro.kelvin as f32 - 3500.0) / 4000.0).clamp(0.0, 1.0);
            NoniusScale::new(
                rect,
                &format!("Weißpunkt: {} K", state.display_pro.kelvin),
                norm,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::SetDisplayKelvin,
            });
        }
        ControlKind::CycleGamma => {
            CarbonButton::new(
                rect,
                &format!("Gamma-Kurve: {}", state.display_pro.gamma.label()),
                ButtonVariant::Secondary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::CycleDisplayGamma,
            });
        }
        ControlKind::NoniusHdrHeadroom => {
            let norm = ((state.display_pro.hdr_headroom - 0.5) / 1.5).clamp(0.0, 1.0);
            NoniusScale::new(
                rect,
                &format!("HDR-Headroom: {:.2}x", state.display_pro.hdr_headroom),
                norm,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::SetHdrHeadroom,
            });
        }
        ControlKind::ToggleTrueTone => {
            CarbonToggle::new(rect, "True-Tone adaptiv", state.display_pro.true_tone)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleTrueTone,
            });
        }
        ControlKind::ToggleExtraDim => {
            CarbonToggle::new(rect, "Extra-Dim (4×4-Matrix)", state.display_pro.extra_dim)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleExtraDim,
            });
        }
        ControlKind::ToggleDcDimming => {
            CarbonToggle::new(rect, "Hardware DC-Dimming", state.display_pro.dc_dimming)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleDcDimming,
            });
        }
        ControlKind::ToggleDynamicHz => {
            CarbonToggle::new(
                rect,
                "LTPO Dynamic Hz Pacer",
                state.display_pro.dynamic_hz_pacer,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleDynamicHzPacer,
            });
        }
        ControlKind::CycleRefreshRate => {
            CarbonButton::new(
                rect,
                &format!("Bildwiederholrate: {} Hz", state.telemetry.refresh_hz),
                ButtonVariant::Secondary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::CycleRefreshRate,
            });
        }
        ControlKind::ToggleAod => {
            CarbonToggle::new(rect, "Always-On Display", state.display_pro.aod_enabled)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleAodEnabled,
            });
        }
        ControlKind::CycleTimeout => {
            CarbonButton::new(
                rect,
                &format!(
                    "Display-Timeout: {} s",
                    state.display_pro.screen_timeout_sec
                ),
                ButtonVariant::Secondary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::CycleScreenTimeout,
            });
        }
        ControlKind::CycleTheme => {
            CarbonButton::new(
                rect,
                &format!("Farbschema: {}", config.theme.label()),
                ButtonVariant::Primary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::CycleTheme,
            });
        }
        ControlKind::ToggleMotion => {
            CarbonButton::new(
                rect,
                &format!("Motion: {}", config.motion_mode.label()),
                ButtonVariant::Secondary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleMotion,
            });
        }
        ControlKind::ToggleNavMode => {
            CarbonButton::new(
                rect,
                &format!("Navigation: {}", config.nav_mode.label()),
                ButtonVariant::Secondary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleNavMode,
            });
        }
        ControlKind::ToggleHoneycombPortrait => {
            CarbonToggle::new(
                rect,
                "Honeycomb unten (Hochformat)",
                config.honeycomb_portrait_bottom,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleHoneycombPortrait,
            });
        }
        ControlKind::ToggleSpatialAudio => {
            CarbonToggle::new(rect, "Spatial Audio", state.audio_pro.spatial_audio)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleSpatialAudio,
            });
        }
        ControlKind::ToggleHeadTracking => {
            CarbonToggle::new(rect, "Head-Tracking", state.audio_pro.head_tracking)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleHeadTracking,
            });
        }
        ControlKind::CycleBtCodec => {
            CarbonButton::new(
                rect,
                &format!("Bluetooth-Codec: {}", state.audio_pro.bt_codec.label()),
                ButtonVariant::Secondary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::CycleBtCodec,
            });
        }
        ControlKind::ToggleUsbDacBitPerfect => {
            CarbonToggle::new(
                rect,
                "USB-DAC Bit-Perfect",
                state.audio_pro.usb_dac_bit_perfect,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleUsbDacBitPerfect,
            });
        }
        ControlKind::ToggleMultiAudioRouting => {
            CarbonToggle::new(
                rect,
                "Multi-Audio-Routing",
                state.audio_pro.multi_audio_routing,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleMultiAudioRouting,
            });
        }
        ControlKind::Volume => {
            NoniusScale::new(rect, "Lautstärke", state.audio.media_volume).render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::SetVolume,
            });
        }
        ControlKind::CycleSoundProfile => {
            CarbonButton::new(
                rect,
                &format!("Klangprofil: {}", config.sound_profile.label()),
                ButtonVariant::Secondary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::CycleSoundProfile,
            });
        }
        ControlKind::CycleChargeLimit => {
            let lbl = if state.power_hw.charge_limit_pct >= 100 {
                "Ladelimit: Aus (100%)".to_string()
            } else {
                format!("Ladelimit: {}%", state.power_hw.charge_limit_pct)
            };
            CarbonButton::new(rect, &lbl, ButtonVariant::Secondary).render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::CycleChargeLimit,
            });
        }
        ControlKind::ToggleSlowCharge => {
            CarbonToggle::new(rect, "Schonendes Laden", state.power_hw.slow_charge)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleSlowCharge,
            });
        }
        ControlKind::ToggleBypassCharging => {
            CarbonToggle::new(rect, "Bypass-Charging", state.power_hw.bypass_charging)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleBypassCharging,
            });
        }
        ControlKind::CyclePerfProfile => {
            CarbonButton::new(
                rect,
                &format!("diosd-Profil: {}", state.power_hw.perf_profile.label()),
                ButtonVariant::Primary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::CyclePerfProfile,
            });
        }
        ControlKind::ToggleForceDark => {
            CarbonToggle::new(
                rect,
                "Viewport Force-Dark",
                viewport.active_profile().force_dark,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ViewportToggleForceDark,
            });
        }
        ControlKind::ToggleClipZero => {
            CarbonToggle::new(
                rect,
                "Viewport 0px-Clipping",
                viewport.active_profile().clip_zero_px,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ViewportToggleClipZero,
            });
        }
        ControlKind::ToggleMonoFocus => {
            CarbonToggle::new(
                rect,
                "Monochrom-Fokus",
                viewport.active_profile().mono_focus,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ViewportToggleMonoFocus,
            });
        }
        ControlKind::CycleDeviceMode => {
            CarbonButton::new(
                rect,
                &format!("Geräte-Modus: {}", state.device_mode.label()),
                ButtonVariant::Primary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::CycleDeviceMode,
            });
        }
        ControlKind::ToggleNotifLedPulse => {
            CarbonToggle::new(
                rect,
                &format!(
                    "Kamera-LED-Puls ({}%)",
                    state.sensors_hw.notif_led_strength_pct
                ),
                state.sensors_hw.notif_led_pulse,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleNotifLedPulse,
            });
        }
        ControlKind::CycleBackTap2x => {
            CarbonButton::new(
                rect,
                &format!("Back-Tap 2×: {}", state.sensors_hw.back_tap_2x.label()),
                ButtonVariant::Secondary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::CycleBackTap2x,
            });
        }
        ControlKind::ToggleFlipToShhh => {
            CarbonToggle::new(rect, "Flip-to-Shhh", state.sensors_hw.flip_to_shhh)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::ToggleFlipToShhh,
            });
        }
        ControlKind::TogglePocketGuard => {
            CarbonToggle::new(rect, "Taschenschutz", state.sensors_hw.pocket_guard)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::TogglePocketGuard,
            });
        }
        ControlKind::NoniusHaptic => {
            NoniusScale::new(rect, "Haptik-Stärke", state.sensors_hw.haptic_strength)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::SetHapticStrength,
            });
        }
        ControlKind::ExportToml => {
            CarbonButton::new(rect, "Export dios-config.toml", ButtonVariant::Secondary)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::SettingsExportToml,
            });
        }
        ControlKind::ImportToml => {
            CarbonButton::new(rect, "Import dios-config.toml", ButtonVariant::Ghost)
                .render(canvas, pal);
            hits.push(HitRegion {
                rect,
                action: HitAction::SettingsImportToml,
            });
        }
    }
}
