//! Pure layout-agnostic DIOS system state, commands, and bridge events.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatteryState {
    pub percent: u8,
    pub charging: bool,
    pub temp_c: f32,
    #[serde(default)]
    pub wattage_w: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct WifiNetworkEntry {
    pub ssid: String,
    pub rssi: i32,
    pub secured: bool,
    pub connected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BtDeviceEntry {
    pub name: String,
    pub address: String,
    pub connected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NetworkState {
    pub wifi_enabled: bool,
    pub wifi_ssid: Option<String>,
    pub bluetooth_enabled: bool,
    pub cellular_type: String,
    pub signal_bars: u8,
    pub airplane_mode: bool,
    pub hotspot_enabled: bool,
    pub mobile_data_enabled: bool,
    pub sim_carrier: String,
    #[serde(default)]
    pub nfc_enabled: bool,
    #[serde(default)]
    pub vpn_active: bool,
    #[serde(default)]
    pub private_dns: String,
    #[serde(default)]
    pub wifi_networks: Vec<WifiNetworkEntry>,
    #[serde(default)]
    pub bt_devices: Vec<BtDeviceEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RingerMode {
    #[default]
    Normal,
    Vibrate,
    Silent,
}

impl RingerMode {
    pub fn label(self) -> &'static str {
        match self {
            RingerMode::Normal => "Ring",
            RingerMode::Vibrate => "Vibrate",
            RingerMode::Silent => "Silent",
        }
    }

    pub fn next(self) -> Self {
        match self {
            RingerMode::Normal => RingerMode::Vibrate,
            RingerMode::Vibrate => RingerMode::Silent,
            RingerMode::Silent => RingerMode::Normal,
        }
    }
}

fn default_ring_volume() -> f32 {
    0.70
}

fn default_notification_volume() -> f32 {
    0.65
}

fn default_alarm_volume() -> f32 {
    0.80
}

fn default_media_max_steps() -> u32 {
    15
}

fn default_stream_max_steps() -> u32 {
    7
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioState {
    pub media_volume: f32,
    pub call_volume: f32,
    pub muted: bool,
    #[serde(default = "default_ring_volume")]
    pub ring_volume: f32,
    #[serde(default = "default_notification_volume")]
    pub notification_volume: f32,
    #[serde(default = "default_alarm_volume")]
    pub alarm_volume: f32,
    #[serde(default)]
    pub ringer_mode: RingerMode,
    #[serde(default)]
    pub live_caption_enabled: bool,
    #[serde(default)]
    pub volume_overlay_seq: u64,
    #[serde(default = "default_media_max_steps")]
    pub media_max_steps: u32,
    #[serde(default = "default_stream_max_steps")]
    pub call_max_steps: u32,
    #[serde(default = "default_stream_max_steps")]
    pub ring_max_steps: u32,
    #[serde(default = "default_stream_max_steps")]
    pub alarm_max_steps: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ScreenshotRecord {
    pub id: u64,
    pub path: String,
    pub timestamp: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NotificationSilo {
    Direct,
    Live,
    #[default]
    Silent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaSessionState {
    pub active: bool,
    pub title: String,
    pub artist: String,
    pub app_name: String,
    pub output_device: String,
    pub playing: bool,
    pub progress: f32,
}

impl Default for MediaSessionState {
    fn default() -> Self {
        Self {
            active: false,
            title: String::new(),
            artist: String::new(),
            app_name: String::new(),
            output_device: String::new(),
            playing: false,
            progress: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationItem {
    pub id: u64,
    pub app_name: String,
    pub title: String,
    pub body: String,
    pub timestamp: String,
    pub actions: Vec<String>,
    pub inline_reply: Option<String>,
    #[serde(default)]
    pub silo: NotificationSilo,
    #[serde(default)]
    pub group_key: Option<String>,
    #[serde(default)]
    pub ongoing: bool,
    #[serde(default)]
    pub category: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactEntry {
    pub name: String,
    pub number: String,
    pub favorite: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallLogEntry {
    pub name: String,
    pub number: String,
    pub timestamp: String,
    pub missed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallPhase {
    Idle,
    Ringing,
    Active,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallState {
    pub phase: CallPhase,
    pub peer_label: String,
    pub duration_sec: u32,
    pub muted: bool,
    pub speaker: bool,
    pub bluetooth_audio: bool,
    pub dtmf_digits: String,
    pub minimized: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AppEntry {
    pub package: String,
    pub label: String,
    pub pinned: bool,
    #[serde(default)]
    pub icon_key: Option<String>,
    #[serde(default)]
    pub icon_path: Option<String>,
    #[serde(default)]
    pub icon_color: Option<u32>,
    #[serde(default)]
    pub badge_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FolderEntry {
    pub id: String,
    pub title: String,
    pub apps: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HomescreenItemKind {
    App(String),
    Folder(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomescreenItem {
    pub page: u8,
    pub col: u8,
    pub row: u8,
    pub kind: HomescreenItemKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RecentTaskInfo {
    pub task_id: i32,
    pub package: String,
    pub label: String,
    pub snapshot_key: Option<String>,
    pub accent_color: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LauncherSnapshot {
    pub at_a_glance_subtitle: Option<String>,
    pub weather_label: Option<String>,
    pub hotseat_apps: Vec<String>,
    pub predicted_apps: Vec<String>,
    pub workspace_items: Vec<HomescreenItem>,
    pub folders: Vec<FolderEntry>,
    pub recent_tasks: Vec<RecentTaskInfo>,
    pub wallpaper_seed_rgb: Option<u32>,
    #[serde(default)]
    pub wallpaper_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub cpu_percent: f32,
    pub ram_used_mb: u32,
    pub ram_total_mb: u32,
    pub refresh_hz: u32,
    pub zram_enabled: bool,
    #[serde(default)]
    pub bt_codec: String,
    #[serde(default)]
    pub display_gamut: String,
    #[serde(default)]
    pub cam_active: bool,
    #[serde(default)]
    pub mic_active: bool,
    #[serde(default)]
    pub gps_active: bool,
    #[serde(default)]
    pub cam_kill_switch: bool,
    #[serde(default)]
    pub mic_kill_switch: bool,
    #[serde(default)]
    pub gps_kill_switch: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DisplayColorProfile {
    SrgbReference,
    #[default]
    DisplayP3,
    ScRgb,
    Bt2020,
    Hdr10,
    Hdr10Plus,
    Hlg,
}

impl DisplayColorProfile {
    pub fn label(self) -> &'static str {
        match self {
            DisplayColorProfile::SrgbReference => "SRGB REF",
            DisplayColorProfile::DisplayP3 => "DISPLAY P3",
            DisplayColorProfile::ScRgb => "SCRGB",
            DisplayColorProfile::Bt2020 => "BT.2020",
            DisplayColorProfile::Hdr10 => "HDR10",
            DisplayColorProfile::Hdr10Plus => "HDR10+",
            DisplayColorProfile::Hlg => "HLG",
        }
    }

    pub fn next(self) -> Self {
        match self {
            DisplayColorProfile::SrgbReference => DisplayColorProfile::DisplayP3,
            DisplayColorProfile::DisplayP3 => DisplayColorProfile::ScRgb,
            DisplayColorProfile::ScRgb => DisplayColorProfile::Bt2020,
            DisplayColorProfile::Bt2020 => DisplayColorProfile::Hdr10,
            DisplayColorProfile::Hdr10 => DisplayColorProfile::Hdr10Plus,
            DisplayColorProfile::Hdr10Plus => DisplayColorProfile::Hlg,
            DisplayColorProfile::Hlg => DisplayColorProfile::SrgbReference,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GammaCurve {
    Gamma20,
    #[default]
    Gamma22,
    Gamma24,
    Pq,
}

impl GammaCurve {
    pub fn label(self) -> &'static str {
        match self {
            GammaCurve::Gamma20 => "2.0",
            GammaCurve::Gamma22 => "2.2",
            GammaCurve::Gamma24 => "2.4",
            GammaCurve::Pq => "PQ",
        }
    }

    pub fn next(self) -> Self {
        match self {
            GammaCurve::Gamma20 => GammaCurve::Gamma22,
            GammaCurve::Gamma22 => GammaCurve::Gamma24,
            GammaCurve::Gamma24 => GammaCurve::Pq,
            GammaCurve::Pq => GammaCurve::Gamma20,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BtAudioCodec {
    #[default]
    Auto,
    Ldac,
    AptxAdaptive,
    AptxLossless,
    Lhdc,
    Lc3,
}

impl BtAudioCodec {
    pub fn label(self) -> &'static str {
        match self {
            BtAudioCodec::Auto => "AUTO",
            BtAudioCodec::Ldac => "LDAC",
            BtAudioCodec::AptxAdaptive => "APTX ADAPTIVE",
            BtAudioCodec::AptxLossless => "APTX LOSSLESS",
            BtAudioCodec::Lhdc => "LHDC",
            BtAudioCodec::Lc3 => "LC3 (LE)",
        }
    }

    pub fn next(self) -> Self {
        match self {
            BtAudioCodec::Auto => BtAudioCodec::Ldac,
            BtAudioCodec::Ldac => BtAudioCodec::AptxAdaptive,
            BtAudioCodec::AptxAdaptive => BtAudioCodec::AptxLossless,
            BtAudioCodec::AptxLossless => BtAudioCodec::Lhdc,
            BtAudioCodec::Lhdc => BtAudioCodec::Lc3,
            BtAudioCodec::Lc3 => BtAudioCodec::Auto,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DeviceMode {
    #[default]
    Normal,
    Dnd,
    Bedtime,
    Focus,
    Gaming,
    Cinema,
}

impl DeviceMode {
    pub const ALL: [DeviceMode; 6] = [
        DeviceMode::Normal,
        DeviceMode::Dnd,
        DeviceMode::Bedtime,
        DeviceMode::Focus,
        DeviceMode::Gaming,
        DeviceMode::Cinema,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DeviceMode::Normal => "NORMAL",
            DeviceMode::Dnd => "DND",
            DeviceMode::Bedtime => "BEDTIME",
            DeviceMode::Focus => "FOCUS",
            DeviceMode::Gaming => "GAMING",
            DeviceMode::Cinema => "CINEMA",
        }
    }

    pub fn next(self) -> Self {
        match self {
            DeviceMode::Normal => DeviceMode::Dnd,
            DeviceMode::Dnd => DeviceMode::Bedtime,
            DeviceMode::Bedtime => DeviceMode::Focus,
            DeviceMode::Focus => DeviceMode::Gaming,
            DeviceMode::Gaming => DeviceMode::Cinema,
            DeviceMode::Cinema => DeviceMode::Normal,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PerfProfile {
    Efficiency,
    #[default]
    Balanced,
    Performance,
}

impl PerfProfile {
    pub fn label(self) -> &'static str {
        match self {
            PerfProfile::Efficiency => "EFFICIENCY",
            PerfProfile::Balanced => "BALANCED",
            PerfProfile::Performance => "PERFORMANCE",
        }
    }

    pub fn next(self) -> Self {
        match self {
            PerfProfile::Efficiency => PerfProfile::Balanced,
            PerfProfile::Balanced => PerfProfile::Performance,
            PerfProfile::Performance => PerfProfile::Efficiency,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BackTapAction {
    None,
    #[default]
    Screenshot,
    Torch,
    CarbonPie,
    Camera,
}

impl BackTapAction {
    pub fn label(self) -> &'static str {
        match self {
            BackTapAction::None => "OFF",
            BackTapAction::Screenshot => "SCREENSHOT",
            BackTapAction::Torch => "TORCH",
            BackTapAction::CarbonPie => "CARBON PIE",
            BackTapAction::Camera => "CAMERA",
        }
    }

    pub fn next(self) -> Self {
        match self {
            BackTapAction::None => BackTapAction::Screenshot,
            BackTapAction::Screenshot => BackTapAction::Torch,
            BackTapAction::Torch => BackTapAction::CarbonPie,
            BackTapAction::CarbonPie => BackTapAction::Camera,
            BackTapAction::Camera => BackTapAction::None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HwCapabilities {
    pub wide_gamut_p3: bool,
    pub hdr10: bool,
    pub hbm_peak_brightness: bool,
    pub dc_dimming: bool,
    pub ltpo_dynamic_hz: bool,
    pub min_refresh_hz: u32,
    pub max_refresh_hz: u32,
    pub true_tone_sensor: bool,
    pub spatial_audio: bool,
    pub head_tracking: bool,
    pub usb_dac_connected: bool,
    pub bt_connected_device: Option<String>,
    pub dimmed_led_pulse: bool,
    pub stepless_torch: bool,
    pub charge_limit: bool,
    pub slow_charge: bool,
    pub bypass_charging: bool,
    pub back_tap: bool,
    pub flip_to_shhh: bool,
    pub pocket_guard: bool,
    pub haptics: bool,
    #[serde(default)]
    pub xiaomi_touch: bool,
}

impl Default for HwCapabilities {
    fn default() -> Self {
        Self {
            wide_gamut_p3: true,
            hdr10: false,
            hbm_peak_brightness: false,
            dc_dimming: false,
            ltpo_dynamic_hz: false,
            min_refresh_hz: 60,
            max_refresh_hz: 60,
            true_tone_sensor: false,
            spatial_audio: false,
            head_tracking: false,
            usb_dac_connected: false,
            bt_connected_device: None,
            dimmed_led_pulse: false,
            stepless_torch: false,
            charge_limit: false,
            slow_charge: false,
            bypass_charging: false,
            back_tap: false,
            flip_to_shhh: false,
            pocket_guard: false,
            haptics: true,
            xiaomi_touch: false,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplayProState {
    pub color_profile: DisplayColorProfile,
    pub hdr_headroom: f32,
    pub kelvin: u32,
    pub gamma: GammaCurve,
    pub contrast: f32,
    pub saturation: f32,
    pub true_tone: bool,
    pub extra_dim: bool,
    pub dc_dimming: bool,
    pub dynamic_hz_pacer: bool,
    pub aod_enabled: bool,
    pub screen_timeout_sec: u32,
    #[serde(default = "default_true")]
    pub adaptive_brightness: bool,
    #[serde(default = "default_true")]
    pub enhanced_hdr_brightness: bool,
}

impl Default for DisplayProState {
    fn default() -> Self {
        Self {
            color_profile: DisplayColorProfile::DisplayP3,
            hdr_headroom: 1.0,
            kelvin: 6500,
            gamma: GammaCurve::Gamma22,
            contrast: 1.0,
            saturation: 1.0,
            true_tone: false,
            extra_dim: false,
            dc_dimming: false,
            dynamic_hz_pacer: true,
            aod_enabled: true,
            screen_timeout_sec: 60,
            adaptive_brightness: true,
            enhanced_hdr_brightness: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppVolumeEntry {
    pub package: String,
    pub label: String,
    pub volume: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioProState {
    pub spatial_audio: bool,
    pub head_tracking: bool,
    pub bt_codec: BtAudioCodec,
    pub usb_dac_bit_perfect: bool,
    pub multi_audio_routing: bool,
    pub app_volumes: Vec<AppVolumeEntry>,
}

impl Default for AudioProState {
    fn default() -> Self {
        Self {
            spatial_audio: false,
            head_tracking: false,
            bt_codec: BtAudioCodec::Auto,
            usb_dac_bit_perfect: false,
            multi_audio_routing: false,
            app_volumes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PowerHardwareState {
    pub charge_limit_pct: u8,
    pub slow_charge: bool,
    pub bypass_charging: bool,
    pub perf_profile: PerfProfile,
}

impl Default for PowerHardwareState {
    fn default() -> Self {
        Self {
            charge_limit_pct: 100,
            slow_charge: false,
            bypass_charging: false,
            perf_profile: PerfProfile::Balanced,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TouchHardwareState {
    pub dt2w: bool,
    pub st2w: bool,
    pub sofod: bool,
    pub htsr: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SensorHardwareState {
    pub notif_led_pulse: bool,
    pub notif_led_strength_pct: u8,
    pub back_tap_2x: BackTapAction,
    pub back_tap_3x: BackTapAction,
    pub flip_to_shhh: bool,
    pub pocket_guard: bool,
    pub haptic_strength: f32,
}

impl Default for SensorHardwareState {
    fn default() -> Self {
        Self {
            notif_led_pulse: false,
            notif_led_strength_pct: 3,
            back_tap_2x: BackTapAction::Screenshot,
            back_tap_3x: BackTapAction::Torch,
            flip_to_shhh: true,
            pocket_guard: true,
            haptic_strength: 0.85,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CredentialType {
    None,
    #[default]
    Pin,
    Pattern,
    Password,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialAuthResult {
    pub matched: bool,
    pub lockout_until_ms: u64,
    pub failed_attempts: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyguardState {
    pub locked: bool,
    pub storage_unlocked: bool,
    pub credential_type: CredentialType,
    pub biometric_available: bool,
    /// Remaining lockout duration in milliseconds (`0` when not throttled;
    /// computed on Android from `LockPatternUtils.getLockoutEndTime - elapsedRealtime`).
    pub lockout_until_ms: u64,
    pub failed_attempts: u32,
    pub emergency_only: bool,
    pub media_on_lockscreen: bool,
    pub dozing: bool,
    pub occluded: bool,
    /// Normalized UDFPS sensor center X scaled by 10000 (`0` = fallback).
    pub udfps_center_x_bp: u32,
    /// Normalized UDFPS sensor center Y scaled by 10000 (`0` = fallback).
    pub udfps_center_y_bp: u32,
    /// Sensor radius in dp scaled by 100 (`0` = fallback).
    pub udfps_radius_x100_dp: u32,
    /// True for ultrasonic UDFPS (e.g. `myron`), false for optical (e.g. `cheetah`).
    pub udfps_ultrasonic: bool,
}

impl Default for KeyguardState {
    fn default() -> Self {
        Self {
            locked: false,
            storage_unlocked: true,
            credential_type: CredentialType::Pin,
            biometric_available: false,
            lockout_until_ms: 0,
            failed_attempts: 0,
            emergency_only: false,
            media_on_lockscreen: true,
            dozing: false,
            occluded: false,
            udfps_center_x_bp: 0,
            udfps_center_y_bp: 0,
            udfps_radius_x100_dp: 0,
            udfps_ultrasonic: false,
        }
    }
}

impl KeyguardState {
    /// Returns `(center_x_norm, center_y_norm, radius_dp)` if hardware UDFPS coordinates are known.
    pub fn udfps_geometry(&self) -> Option<(f32, f32, f32)> {
        if self.udfps_center_x_bp > 0 && self.udfps_center_y_bp > 0 && self.udfps_radius_x100_dp > 0
        {
            Some((
                self.udfps_center_x_bp as f32 / 10_000.0,
                self.udfps_center_y_bp as f32 / 10_000.0,
                self.udfps_radius_x100_dp as f32 / 100.0,
            ))
        } else {
            None
        }
    }
}

impl KeyguardState {
    pub fn is_locked_out(&self) -> bool {
        self.lockout_until_ms > 0
    }

    pub fn lockout_remaining_secs(&self) -> u32 {
        self.lockout_until_ms.div_ceil(1000) as u32
    }

    pub fn can_use_biometric(&self) -> bool {
        self.biometric_available && self.storage_unlocked && !self.is_locked_out()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SystemState {
    pub time_label: String,
    pub date_label: String,
    pub locked: bool,
    #[serde(default)]
    pub keyguard: KeyguardState,
    pub brightness: f32,
    pub flashlight: bool,
    #[serde(default)]
    pub torch_level: f32,
    pub auto_rotate: bool,
    pub dnd_enabled: bool,
    pub display_scale: f32,
    pub battery: BatteryState,
    pub network: NetworkState,
    pub audio: AudioState,
    pub notifications: Vec<NotificationItem>,
    pub call: CallState,
    pub apps: Vec<AppEntry>,
    pub recent_apps: Vec<String>,
    pub contacts: Vec<ContactEntry>,
    pub call_log: Vec<CallLogEntry>,
    pub telemetry: TelemetrySnapshot,
    #[serde(default)]
    pub hw_caps: HwCapabilities,
    #[serde(default)]
    pub display_pro: DisplayProState,
    #[serde(default)]
    pub audio_pro: AudioProState,
    #[serde(default)]
    pub power_hw: PowerHardwareState,
    #[serde(default)]
    pub sensors_hw: SensorHardwareState,
    #[serde(default)]
    pub touch_hw: TouchHardwareState,
    #[serde(default)]
    pub device_mode: DeviceMode,
    #[serde(default)]
    pub battery_saver: bool,
    #[serde(default)]
    pub location_enabled: bool,
    #[serde(default)]
    pub quick_share_enabled: bool,
    #[serde(default)]
    pub alarm_active: bool,
    #[serde(default)]
    pub dark_theme: bool,
    #[serde(default)]
    pub build_label: String,
    #[serde(default)]
    pub media: MediaSessionState,
    #[serde(default)]
    pub launcher: LauncherSnapshot,
    #[serde(default)]
    pub last_screenshot: Option<ScreenshotRecord>,
    #[serde(default)]
    pub shell_in_foreground: bool,
}

impl SystemState {
    pub fn is_locked(&self) -> bool {
        self.locked || self.keyguard.locked
    }

    /// Clean initial state while `dios-shell` is connecting to `DIOSBridge`.
    pub fn offline_default() -> Self {
        Self {
            time_label: "--:--".to_string(),
            date_label: "DIOS".to_string(),
            locked: false,
            keyguard: KeyguardState::default(),
            brightness: 0.75,
            flashlight: false,
            torch_level: 0.65,
            auto_rotate: true,
            dnd_enabled: false,
            display_scale: 1.0,
            battery: BatteryState {
                percent: 100,
                charging: false,
                temp_c: 25.0,
                wattage_w: 0.0,
            },
            network: NetworkState {
                wifi_enabled: false,
                wifi_ssid: None,
                bluetooth_enabled: false,
                cellular_type: String::new(),
                signal_bars: 0,
                airplane_mode: false,
                hotspot_enabled: false,
                mobile_data_enabled: false,
                sim_carrier: String::new(),
                nfc_enabled: false,
                vpn_active: false,
                private_dns: String::from("AUTO"),
                wifi_networks: Vec::new(),
                bt_devices: Vec::new(),
            },
            audio: AudioState {
                media_volume: 0.5,
                call_volume: 0.5,
                muted: false,
                ring_volume: default_ring_volume(),
                notification_volume: default_notification_volume(),
                alarm_volume: default_alarm_volume(),
                ringer_mode: RingerMode::Normal,
                live_caption_enabled: false,
                volume_overlay_seq: 0,
                media_max_steps: default_media_max_steps(),
                call_max_steps: default_stream_max_steps(),
                ring_max_steps: default_stream_max_steps(),
                alarm_max_steps: default_stream_max_steps(),
            },
            notifications: Vec::new(),
            call: CallState {
                phase: CallPhase::Idle,
                peer_label: String::new(),
                duration_sec: 0,
                muted: false,
                speaker: false,
                bluetooth_audio: false,
                dtmf_digits: String::new(),
                minimized: false,
            },
            apps: Vec::new(),
            recent_apps: Vec::new(),
            contacts: Vec::new(),
            call_log: Vec::new(),
            telemetry: TelemetrySnapshot {
                cpu_percent: 0.0,
                ram_used_mb: 0,
                ram_total_mb: 0,
                refresh_hz: 60,
                zram_enabled: false,
                bt_codec: String::new(),
                display_gamut: "DISPLAY P3".to_string(),
                cam_active: false,
                mic_active: false,
                gps_active: false,
                cam_kill_switch: false,
                mic_kill_switch: false,
                gps_kill_switch: false,
            },
            hw_caps: HwCapabilities::default(),
            display_pro: DisplayProState::default(),
            audio_pro: AudioProState::default(),
            power_hw: PowerHardwareState::default(),
            sensors_hw: SensorHardwareState::default(),
            touch_hw: TouchHardwareState::default(),
            device_mode: DeviceMode::Normal,
            battery_saver: false,
            location_enabled: false,
            quick_share_enabled: false,
            alarm_active: false,
            dark_theme: true,
            build_label: "17 (CP4A.261205.010)".to_string(),
            media: MediaSessionState::default(),
            launcher: LauncherSnapshot::default(),
            last_screenshot: None,
            shell_in_foreground: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BridgeCommand {
    RequestStateSync,
    SetWifi(bool),
    ScanWifi,
    ConnectWifi {
        ssid: String,
        password: String,
    },
    SetBluetooth(bool),
    SetAirplaneMode(bool),
    SetHotspot(bool),
    SetMobileData(bool),
    SetFlashlight(bool),
    SetTorchLevel(f32),
    SetAutoRotate(bool),
    SetDnd(bool),
    SetBrightness(f32),
    SetTemporaryBrightness(f32),
    SetMediaVolume(f32),
    SetRingVolume(f32),
    SetNotificationVolume(f32),
    SetAlarmVolume(f32),
    SetCallVolume(f32),
    SetRingerMode(RingerMode),
    SetLiveCaption(bool),
    PowerOff,
    Reboot,
    OpenEmergencyDialer,
    OpenSystemSettings(String),
    ShareScreenshot(String),
    EditScreenshot(String),
    DeleteScreenshot(String),
    SetRefreshRate(u32),
    SetDisplayScale(f32),
    SetNfc(bool),
    SetVpn(bool),
    SetPrivateDns(String),
    SetDisplayColorProfile(DisplayColorProfile),
    SetHdrHeadroom(f32),
    SetDisplayKelvin(u32),
    SetDisplayGamma(GammaCurve),
    SetDisplayContrast(f32),
    SetDisplaySaturation(f32),
    SetTrueTone(bool),
    SetExtraDim(bool),
    SetDcDimming(bool),
    SetDynamicHzPacer(bool),
    SetAodEnabled(bool),
    SetScreenTimeout(u32),
    SetAdaptiveBrightness(bool),
    SetEnhancedHdrBrightness(bool),
    SetSpatialAudio(bool),
    SetHeadTracking(bool),
    SetBtCodec(BtAudioCodec),
    SetUsbDacBitPerfect(bool),
    SetMultiAudioRouting(bool),
    SetAppVolume {
        package: String,
        volume: f32,
    },
    SetChargeLimit(u8),
    SetSlowCharge(bool),
    SetBypassCharging(bool),
    SetPerfProfile(PerfProfile),
    SetNotifLedPulse(bool),
    SetNotifLedStrength(u8),
    SetBackTap2x(BackTapAction),
    SetBackTap3x(BackTapAction),
    SetFlipToShhh(bool),
    SetPocketGuard(bool),
    SetHapticStrength(f32),
    SetDt2w(bool),
    SetSt2w(bool),
    SetSofod(bool),
    SetHtsr(bool),
    SetDeviceMode(DeviceMode),
    SetBatterySaver(bool),
    SetLocationEnabled(bool),
    SetQuickShare(bool),
    SetDarkTheme(bool),
    ClearSilentNotifications,
    MediaTogglePlayPause,
    MediaNext,
    MediaPrev,
    OpenPowerMenu,
    ToggleCamKillSwitch,
    ToggleMicKillSwitch,
    ToggleGpsKillSwitch,
    LaunchApp(String),
    CloseRecentApp(String),
    SwitchTask(i32),
    CloseTask(i32),
    ClearAllRecents,
    TakeScreenshot,
    RenameFolder {
        folder_id: String,
        title: String,
    },
    LaunchCameraSecure,
    DismissNotification(u64),
    RestoreNotification(NotificationItem),
    ReplyNotification {
        id: u64,
        text: String,
    },
    ClearAllNotifications,
    Lock,
    Unlock,
    VerifyPin(String),
    TriggerBiometric,
    VerifyCredential {
        credential_type: CredentialType,
        secret: String,
    },
    NotifyKeyguardShown(bool),
    SetShellForeground(bool),
    RequestBiometricPrompt,
    DismissKeyguard,
    WakeFromAod,
    UdfpsPointerDown,
    UdfpsPointerUp,
    DialNumber(String),
    AcceptCall,
    EndCall,
    SimulateIncomingCall(String),
    ToggleCallMute,
    ToggleCallSpeaker,
    ToggleCallBluetooth,
    SendDtmf(char),
    ImeCommitText(String),
    ImeBackspace,
    ImeEnter,
    ImeHide,
    TriggerSonic {
        harmonic_hz: [f32; 3],
        duration_ms: u16,
        gain: f32,
        haptic_kind: u8,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BridgeEvent {
    StateSync(Box<SystemState>),
    TelemetryUpdate(TelemetrySnapshot),
    NotificationPosted(NotificationItem),
    ImeVisibilityChanged(bool),
    CredentialResult(CredentialAuthResult),
}
