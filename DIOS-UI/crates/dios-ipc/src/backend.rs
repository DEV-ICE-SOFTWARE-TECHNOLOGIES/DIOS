//! `SystemBackend` trait and realistic `MockBackend` for desktop-first DIOS development.

use crate::state::{
    AppEntry, AppVolumeEntry, AudioProState, AudioState, BatteryState, BridgeCommand, BtAudioCodec,
    BtDeviceEntry, CallLogEntry, CallPhase, CallState, ContactEntry, CredentialAuthResult,
    CredentialType, DeviceMode, DisplayProState, FolderEntry, HomescreenItem, HomescreenItemKind,
    HwCapabilities, KeyguardState, LauncherSnapshot, MediaSessionState, NetworkState,
    NotificationItem, NotificationSilo, PowerHardwareState, RecentTaskInfo, RingerMode,
    ScreenshotRecord, SensorHardwareState, SystemState, TelemetrySnapshot, TouchHardwareState,
    WifiNetworkEntry,
};

pub trait SystemBackend {
    fn state(&self) -> &SystemState;
    fn send(&mut self, cmd: BridgeCommand);
    fn tick(&mut self, dt_sec: f32);
    /// Consumes the latest asynchronous credential/biometric auth result, if any.
    fn take_credential_result(&mut self) -> Option<CredentialAuthResult> {
        None
    }
}

#[derive(Debug, Clone)]
pub struct MockBackend {
    state: SystemState,
    sim_clock: f32,
    call_accum: f32,
    lockout_accum_ms: f32,
    mock_pin: String,
    mock_pattern: String,
    mock_password: String,
    pending_credential_result: Option<CredentialAuthResult>,
}

impl Default for MockBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl MockBackend {
    pub fn with_state(state: SystemState) -> Self {
        Self {
            state,
            ..Self::new()
        }
    }

    pub fn new() -> Self {
        Self {
            sim_clock: 0.0,
            call_accum: 0.0,
            lockout_accum_ms: 0.0,
            mock_pin: "1234".to_string(),
            mock_pattern: "12369".to_string(),
            mock_password: "dios17".to_string(),
            pending_credential_result: None,
            state: SystemState {
                time_label: "2:01".to_string(),
                date_label: "Fri, Dec 25".to_string(),
                locked: false,
                keyguard: KeyguardState {
                    locked: false,
                    storage_unlocked: true,
                    credential_type: CredentialType::Pin,
                    biometric_available: true,
                    lockout_until_ms: 0,
                    failed_attempts: 0,
                    emergency_only: false,
                    media_on_lockscreen: true,
                    dozing: false,
                    ..KeyguardState::default()
                },
                brightness: 0.42,
                flashlight: false,
                torch_level: 0.65,
                auto_rotate: true,
                dnd_enabled: false,
                display_scale: 1.0,
                battery: BatteryState {
                    percent: 36,
                    charging: true,
                    temp_c: 31.4,
                    wattage_w: 18.5,
                },
                network: NetworkState {
                    wifi_enabled: true,
                    wifi_ssid: Some("DIOS-LAB-6E".to_string()),
                    bluetooth_enabled: true,
                    cellular_type: "5G".to_string(),
                    signal_bars: 4,
                    airplane_mode: false,
                    hotspot_enabled: false,
                    mobile_data_enabled: true,
                    sim_carrier: "DEV-ICE 5G".to_string(),
                    nfc_enabled: true,
                    vpn_active: false,
                    private_dns: "dns.quad9.net".to_string(),
                    wifi_networks: vec![
                        WifiNetworkEntry {
                            ssid: "DIOS-LAB-6E".to_string(),
                            rssi: -46,
                            secured: true,
                            connected: true,
                        },
                        WifiNetworkEntry {
                            ssid: "DEV-ICE-STUDIO".to_string(),
                            rssi: -62,
                            secured: true,
                            connected: false,
                        },
                        WifiNetworkEntry {
                            ssid: "GUEST-OPEN".to_string(),
                            rssi: -74,
                            secured: false,
                            connected: false,
                        },
                    ],
                    bt_devices: vec![
                        BtDeviceEntry {
                            name: "SONY WH-1000XM5".to_string(),
                            address: "AA:BB:CC:11:22:33".to_string(),
                            connected: true,
                        },
                        BtDeviceEntry {
                            name: "Keychron K3 Pro".to_string(),
                            address: "DD:EE:FF:44:55:66".to_string(),
                            connected: false,
                        },
                    ],
                },
                audio: AudioState {
                    media_volume: 0.65,
                    call_volume: 0.80,
                    muted: false,
                    ring_volume: 0.70,
                    notification_volume: 0.65,
                    alarm_volume: 0.80,
                    ringer_mode: RingerMode::Normal,
                    live_caption_enabled: false,
                    volume_overlay_seq: 0,
                    media_max_steps: 25,
                    call_max_steps: 7,
                    ring_max_steps: 7,
                    alarm_max_steps: 7,
                },
                notifications: vec![
                    NotificationItem {
                        id: 1,
                        app_name: "Pixel Setup".to_string(),
                        title: "App updates are ready".to_string(),
                        body: "Connect to a network to continue".to_string(),
                        timestamp: "10m".to_string(),
                        actions: vec![],
                        inline_reply: None,
                        silo: NotificationSilo::Direct,
                        group_key: None,
                        ongoing: false,
                        category: Some("setup".to_string()),
                    },
                    NotificationItem {
                        id: 2,
                        app_name: "Messages".to_string(),
                        title: "DEV-ICE Team 🚀".to_string(),
                        body: "M3E Shade & Umlaute (ÄÖÜäöüß) bereit! 🎉".to_string(),
                        timestamp: "9m".to_string(),
                        actions: vec!["Reply".to_string(), "Mark as read".to_string()],
                        inline_reply: None,
                        silo: NotificationSilo::Direct,
                        group_key: Some("grp_msg".to_string()),
                        ongoing: false,
                        category: Some("msg".to_string()),
                    },
                    NotificationItem {
                        id: 3,
                        app_name: "Android System".to_string(),
                        title: "USB debugging connected".to_string(),
                        body: "Tap to turn off USB debugging".to_string(),
                        timestamp: "9m".to_string(),
                        actions: vec![],
                        inline_reply: None,
                        silo: NotificationSilo::Live,
                        group_key: Some("grp_sys".to_string()),
                        ongoing: true,
                        category: Some("usb".to_string()),
                    },
                    NotificationItem {
                        id: 4,
                        app_name: "Now Playing".to_string(),
                        title: "Try the new Now Playing app 🎵".to_string(),
                        body: "Now Playing has a new home. Your settings, song history, and other features can be found in the dedicated app.".to_string(),
                        timestamp: "10m".to_string(),
                        actions: vec![],
                        inline_reply: None,
                        silo: NotificationSilo::Live,
                        group_key: Some("grp_sys".to_string()),
                        ongoing: false,
                        category: Some("media".to_string()),
                    },
                    NotificationItem {
                        id: 5,
                        app_name: "Google Play Protect".to_string(),
                        title: "Google Play Protect is turned on".to_string(),
                        body: "This feature protects your device from harmful apps".to_string(),
                        timestamp: "10m".to_string(),
                        actions: vec![],
                        inline_reply: None,
                        silo: NotificationSilo::Silent,
                        group_key: Some("grp_silent".to_string()),
                        ongoing: false,
                        category: Some("security".to_string()),
                    },
                    NotificationItem {
                        id: 6,
                        app_name: "Android System".to_string(),
                        title: "Charging this device via USB".to_string(),
                        body: "Tap for more options".to_string(),
                        timestamp: "10m".to_string(),
                        actions: vec![],
                        inline_reply: None,
                        silo: NotificationSilo::Silent,
                        group_key: Some("grp_silent".to_string()),
                        ongoing: true,
                        category: Some("usb".to_string()),
                    },
                ],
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
                apps: vec![
                    AppEntry {
                        package: "org.dios.dialer".to_string(),
                        label: "Dialer".to_string(),
                        pinned: true,
                        icon_key: None,
                        icon_path: None,
                        icon_color: Some(0x1A73E8),
                        badge_count: 0,
                    },
                    AppEntry {
                        package: "org.dios.settings".to_string(),
                        label: "Settings".to_string(),
                        pinned: true,
                        icon_key: None,
                        icon_path: None,
                        icon_color: Some(0x5F6368),
                        badge_count: 0,
                    },
                    AppEntry {
                        package: "org.dios.camera".to_string(),
                        label: "Camera".to_string(),
                        pinned: true,
                        icon_key: None,
                        icon_path: None,
                        icon_color: Some(0x3C4043),
                        badge_count: 0,
                    },
                    AppEntry {
                        package: "org.dios.terminal".to_string(),
                        label: "Terminal".to_string(),
                        pinned: true,
                        icon_key: None,
                        icon_path: None,
                        icon_color: Some(0x202124),
                        badge_count: 0,
                    },
                    AppEntry {
                        package: "org.dios.browser".to_string(),
                        label: "Browser".to_string(),
                        pinned: false,
                        icon_key: None,
                        icon_path: None,
                        icon_color: Some(0x34A853),
                        badge_count: 0,
                    },
                    AppEntry {
                        package: "org.dios.files".to_string(),
                        label: "Files".to_string(),
                        pinned: false,
                        icon_key: None,
                        icon_path: None,
                        icon_color: Some(0x4285F4),
                        badge_count: 0,
                    },
                    AppEntry {
                        package: "org.dios.messages".to_string(),
                        label: "Messages".to_string(),
                        pinned: false,
                        icon_key: None,
                        icon_path: None,
                        icon_color: Some(0x1A73E8),
                        badge_count: 0,
                    },
                    AppEntry {
                        package: "org.dios.notes".to_string(),
                        label: "Notes".to_string(),
                        pinned: false,
                        icon_key: None,
                        icon_path: None,
                        icon_color: Some(0xFBBC04),
                        badge_count: 0,
                    },
                ],
                recent_apps: vec![
                    "org.dios.settings".to_string(),
                    "org.dios.terminal".to_string(),
                    "org.dios.dialer".to_string(),
                ],
                contacts: vec![
                    ContactEntry {
                        name: "Ada Lovelace".to_string(),
                        number: "+49 30 5550101".to_string(),
                        favorite: true,
                    },
                    ContactEntry {
                        name: "DEV-ICE Lab".to_string(),
                        number: "+49 30 5550199".to_string(),
                        favorite: true,
                    },
                    ContactEntry {
                        name: "Grace Hopper".to_string(),
                        number: "+1 415 5550142".to_string(),
                        favorite: false,
                    },
                    ContactEntry {
                        name: "Paul Rand".to_string(),
                        number: "+1 212 5550177".to_string(),
                        favorite: false,
                    },
                ],
                call_log: vec![
                    CallLogEntry {
                        name: "DEV-ICE Lab".to_string(),
                        number: "+49 30 5550199".to_string(),
                        timestamp: "21:40".to_string(),
                        missed: false,
                    },
                    CallLogEntry {
                        name: "Ada Lovelace".to_string(),
                        number: "+49 30 5550101".to_string(),
                        timestamp: "19:12".to_string(),
                        missed: true,
                    },
                    CallLogEntry {
                        name: "Grace Hopper".to_string(),
                        number: "+1 415 5550142".to_string(),
                        timestamp: "16:05".to_string(),
                        missed: false,
                    },
                ],
                telemetry: TelemetrySnapshot {
                    cpu_percent: 14.2,
                    ram_used_mb: 2180,
                    ram_total_mb: 8192,
                    refresh_hz: 120,
                    zram_enabled: true,
                    bt_codec: "LDAC 990k".to_string(),
                    display_gamut: "DISPLAY P3".to_string(),
                    cam_active: false,
                    mic_active: false,
                    gps_active: true,
                    cam_kill_switch: false,
                    mic_kill_switch: false,
                    gps_kill_switch: false,
                },
                hw_caps: HwCapabilities {
                    wide_gamut_p3: true,
                    hdr10: true,
                    hbm_peak_brightness: true,
                    dc_dimming: true,
                    ltpo_dynamic_hz: true,
                    min_refresh_hz: 10,
                    max_refresh_hz: 120,
                    true_tone_sensor: true,
                    spatial_audio: true,
                    head_tracking: true,
                    usb_dac_connected: false,
                    bt_connected_device: Some("SONY WH-1000XM5".to_string()),
                    dimmed_led_pulse: true,
                    stepless_torch: true,
                    charge_limit: true,
                    slow_charge: true,
                    bypass_charging: true,
                    back_tap: true,
                    flip_to_shhh: true,
                    pocket_guard: true,
                    haptics: true,
                    xiaomi_touch: false,
                },
                display_pro: DisplayProState::default(),
                audio_pro: AudioProState {
                    spatial_audio: true,
                    head_tracking: false,
                    bt_codec: BtAudioCodec::Ldac,
                    usb_dac_bit_perfect: false,
                    multi_audio_routing: false,
                    app_volumes: vec![
                        AppVolumeEntry {
                            package: "org.dios.music".to_string(),
                            label: "Music".to_string(),
                            volume: 0.78,
                        },
                        AppVolumeEntry {
                            package: "org.dios.browser".to_string(),
                            label: "Browser".to_string(),
                            volume: 0.52,
                        },
                        AppVolumeEntry {
                            package: "org.dios.dialer".to_string(),
                            label: "Calls".to_string(),
                            volume: 0.85,
                        },
                    ],
                },
                power_hw: PowerHardwareState::default(),
                sensors_hw: SensorHardwareState::default(),
                touch_hw: TouchHardwareState::default(),
                device_mode: DeviceMode::Normal,
                battery_saver: false,
                location_enabled: true,
                quick_share_enabled: false,
                alarm_active: false,
                dark_theme: true,
                build_label: "17 (CP4A.261205.010)".to_string(),
                media: MediaSessionState {
                    active: true,
                    title: "Midnight Signals".to_string(),
                    artist: "DEV-ICE Radio".to_string(),
                    app_name: "Music".to_string(),
                    output_device: "SONY WH-1000XM5".to_string(),
                    playing: true,
                    progress: 0.42,
                },
                launcher: LauncherSnapshot {
                    at_a_glance_subtitle: None,
                    weather_label: None,
                    hotseat_apps: vec![
                        "org.dios.dialer".to_string(),
                        "org.dios.messages".to_string(),
                        "org.dios.browser".to_string(),
                        "org.dios.camera".to_string(),
                    ],
                    predicted_apps: vec![
                        "org.dios.messages".to_string(),
                        "org.dios.browser".to_string(),
                        "org.dios.settings".to_string(),
                        "org.dios.files".to_string(),
                    ],
                    workspace_items: vec![
                        HomescreenItem {
                            page: 0,
                            col: 0,
                            row: 4,
                            kind: HomescreenItemKind::App("org.dios.terminal".to_string()),
                        },
                        HomescreenItem {
                            page: 0,
                            col: 1,
                            row: 4,
                            kind: HomescreenItemKind::App("org.dios.files".to_string()),
                        },
                        HomescreenItem {
                            page: 0,
                            col: 2,
                            row: 4,
                            kind: HomescreenItemKind::App("org.dios.notes".to_string()),
                        },
                        HomescreenItem {
                            page: 0,
                            col: 3,
                            row: 4,
                            kind: HomescreenItemKind::Folder("tools".to_string()),
                        },
                        HomescreenItem {
                            page: 1,
                            col: 0,
                            row: 0,
                            kind: HomescreenItemKind::App("org.dios.settings".to_string()),
                        },
                    ],
                    folders: vec![FolderEntry {
                        id: "tools".to_string(),
                        title: "Tools".to_string(),
                        apps: vec![
                            "org.dios.terminal".to_string(),
                            "org.dios.files".to_string(),
                            "org.dios.notes".to_string(),
                            "org.dios.settings".to_string(),
                        ],
                    }],
                    recent_tasks: vec![
                        RecentTaskInfo {
                            task_id: 1,
                            package: "org.dios.settings".to_string(),
                            label: "Settings".to_string(),
                            snapshot_key: None,
                            accent_color: Some(0x5F6368),
                        },
                        RecentTaskInfo {
                            task_id: 2,
                            package: "org.dios.terminal".to_string(),
                            label: "Terminal".to_string(),
                            snapshot_key: None,
                            accent_color: Some(0x202124),
                        },
                        RecentTaskInfo {
                            task_id: 3,
                            package: "org.dios.dialer".to_string(),
                            label: "Dialer".to_string(),
                            snapshot_key: None,
                            accent_color: Some(0x1A73E8),
                        },
                    ],
                    wallpaper_seed_rgb: Some(0xA67542),
                    wallpaper_path: None,
                },
                last_screenshot: None,
                shell_in_foreground: false,
            },
        }
    }

    pub fn new_locked() -> Self {
        let mut backend = Self::new();
        backend.state.locked = true;
        backend.state.keyguard.locked = true;
        backend
    }

    /// Reference snapshot tuned for 1:1 visual comparison against
    /// `refs/pixel17-dump/screenshots/{02,05,06,12}_*.png`.
    pub fn pixel17_reference(is_dark: bool, include_media: bool) -> Self {
        let mut backend = Self::new();
        backend.state.dark_theme = is_dark;
        backend.state.keyguard.media_on_lockscreen = include_media;
        backend.state.network.wifi_enabled = false;
        backend.state.network.wifi_ssid = None;
        backend.state.network.bluetooth_enabled = false;
        backend.state.network.mobile_data_enabled = false;
        backend.state.network.sim_carrier = "No service".to_string();
        backend.state.network.cellular_type = String::new();
        backend.state.auto_rotate = false;
        backend.state.flashlight = false;
        backend.state.battery_saver = false;
        backend.state.quick_share_enabled = false;
        backend.state.dnd_enabled = false;
        backend.state.brightness = 0.42;
        backend.state.battery.percent = 36;
        backend.state.battery.charging = true;
        backend.state.media.active = include_media;
        backend.state.telemetry.cam_active = false;
        backend.state.telemetry.mic_active = false;
        backend.state.telemetry.gps_active = false;
        backend
    }

    /// Reference snapshot tuned for 1:1 visual comparison against
    /// `refs/pixel17-dump/screenshots/{08_volume_hud,09_power_menu}.png`.
    pub fn pixel17_overlays_reference(is_dark: bool) -> Self {
        let mut backend = Self::pixel17_launcher_reference(is_dark);
        backend.state.time_label = "11:38".to_string();
        backend.state.battery.percent = 100;
        backend.state.battery.charging = true;
        backend.state.audio = AudioState {
            media_volume: 0.78,
            call_volume: 0.80,
            muted: false,
            ring_volume: 0.70,
            notification_volume: 0.60,
            alarm_volume: 0.85,
            ringer_mode: RingerMode::Vibrate,
            live_caption_enabled: false,
            volume_overlay_seq: 0,
            media_max_steps: 25,
            call_max_steps: 7,
            ring_max_steps: 7,
            alarm_max_steps: 7,
        };
        backend
    }

    /// Reference snapshot tuned for 1:1 visual comparison against
    /// `refs/pixel17-dump/screenshots/{10_settings_main,11_settings_sub}.png`.
    pub fn pixel17_settings_reference(is_dark: bool) -> Self {
        let mut backend = Self::pixel17_overlays_reference(is_dark);
        backend.state.dark_theme = is_dark;
        backend.state.brightness = 0.36;
        backend.state.display_pro.adaptive_brightness = true;
        backend.state.display_pro.enhanced_hdr_brightness = true;
        backend.state.display_pro.aod_enabled = false;
        backend.state.display_pro.screen_timeout_sec = 30;
        backend.state.telemetry.cam_active = false;
        backend.state.telemetry.mic_active = false;
        backend.state.telemetry.gps_active = false;
        backend
    }

    /// Reference snapshot tuned for 1:1 visual comparison against
    /// `refs/pixel17-dump/screenshots/01_lockscreen.png`.
    pub fn pixel17_lockscreen_reference(
        is_dark: bool,
        locked_out: bool,
        fbe_locked: bool,
        credential_type: CredentialType,
        include_media: bool,
    ) -> Self {
        let mut backend = Self::new_locked();
        backend.state.dark_theme = is_dark;
        backend.state.time_label = "2:01".to_string();
        backend.state.date_label = "Fri, Dec 25".to_string();
        backend.state.battery = BatteryState {
            percent: 35,
            charging: true,
            temp_c: 30.2,
            wattage_w: 2.5,
        };
        backend.state.network.wifi_enabled = false;
        backend.state.network.wifi_ssid = None;
        backend.state.network.bluetooth_enabled = false;
        backend.state.network.mobile_data_enabled = false;
        backend.state.network.signal_bars = 0;
        backend.state.network.sim_carrier = "No SIM — No service".to_string();
        backend.state.network.cellular_type = String::new();
        backend.state.flashlight = false;
        backend.state.dnd_enabled = false;
        backend.state.telemetry.cam_active = false;
        backend.state.telemetry.mic_active = false;
        backend.state.telemetry.gps_active = false;
        backend.state.media.active = include_media && !fbe_locked;
        backend.state.keyguard = KeyguardState {
            locked: true,
            storage_unlocked: !fbe_locked,
            credential_type,
            biometric_available: !fbe_locked && !locked_out,
            lockout_until_ms: if locked_out { 28_000 } else { 0 },
            failed_attempts: if locked_out { 5 } else { 0 },
            emergency_only: fbe_locked,
            media_on_lockscreen: include_media,
            dozing: false,
            ..KeyguardState::default()
        };
        backend.state.notifications = if fbe_locked {
            Vec::new()
        } else {
            vec![
                NotificationItem {
                    id: 1,
                    app_name: "Pixel Setup".to_string(),
                    title: "App updates are ready".to_string(),
                    body: "Connect to a network to continue".to_string(),
                    timestamp: "10m".to_string(),
                    actions: vec![],
                    inline_reply: None,
                    silo: NotificationSilo::Direct,
                    group_key: None,
                    ongoing: false,
                    category: Some("setup".to_string()),
                },
                NotificationItem {
                    id: 2,
                    app_name: "Android System".to_string(),
                    title: "USB debugging connected".to_string(),
                    body: "Tap to turn off USB debugging".to_string(),
                    timestamp: "9m".to_string(),
                    actions: vec![],
                    inline_reply: None,
                    silo: NotificationSilo::Live,
                    group_key: None,
                    ongoing: true,
                    category: Some("usb".to_string()),
                },
                NotificationItem {
                    id: 3,
                    app_name: "SIM Manager".to_string(),
                    title: "No SIM inserted".to_string(),
                    body: "Emergency calls only".to_string(),
                    timestamp: "12m".to_string(),
                    actions: vec![],
                    inline_reply: None,
                    silo: NotificationSilo::Silent,
                    group_key: None,
                    ongoing: true,
                    category: Some("system".to_string()),
                },
                NotificationItem {
                    id: 4,
                    app_name: "Now Playing".to_string(),
                    title: "Listening for music".to_string(),
                    body: "Tap to view song history".to_string(),
                    timestamp: "15m".to_string(),
                    actions: vec![],
                    inline_reply: None,
                    silo: NotificationSilo::Silent,
                    group_key: None,
                    ongoing: false,
                    category: Some("media".to_string()),
                },
            ]
        };
        backend
    }

    /// Reference snapshot tuned for 1:1 visual comparison against
    /// `refs/pixel17-dump/screenshots/{02,03,04,07}_*.png`.
    pub fn pixel17_launcher_reference(is_dark: bool) -> Self {
        let mut backend = Self::pixel17_reference(is_dark, false);
        backend.state.time_label = "2:01".to_string();
        backend.state.date_label = "Fri, Dec 25".to_string();
        backend.state.dark_theme = is_dark;
        backend.state.battery = BatteryState {
            percent: 36,
            charging: true,
            temp_c: 30.8,
            wattage_w: 14.0,
        };
        backend.state.network.wifi_enabled = false;
        backend.state.network.wifi_ssid = None;
        backend.state.network.bluetooth_enabled = false;
        backend.state.network.mobile_data_enabled = false;
        backend.state.network.signal_bars = 0;
        backend.state.network.sim_carrier = "No service".to_string();
        backend.state.network.cellular_type = String::new();
        backend.state.media.active = false;

        let mk_app = |pkg: &str, label: &str, pinned: bool, color: u32, badge: u32| AppEntry {
            package: pkg.to_string(),
            label: label.to_string(),
            pinned,
            icon_key: Some(pkg.to_string()),
            icon_path: None,
            icon_color: Some(color),
            badge_count: badge,
        };

        backend.state.apps = vec![
            mk_app(
                "com.google.android.calculator",
                "Calculator",
                false,
                0x4285F4,
                0,
            ),
            mk_app(
                "com.google.android.calendar",
                "Calendar",
                false,
                0x1A73E8,
                0,
            ),
            mk_app(
                "com.google.android.GoogleCamera",
                "Camera",
                true,
                0x3C4043,
                0,
            ),
            mk_app("com.android.chrome", "Chrome", true, 0x34A853, 0),
            mk_app("com.google.android.deskclock", "Clock", false, 0x4E6EF2, 0),
            mk_app(
                "com.google.android.contacts",
                "Contacts",
                false,
                0x1A73E8,
                0,
            ),
            mk_app("com.google.android.apps.docs", "Drive", false, 0x34A853, 0),
            mk_app(
                "com.google.android.apps.nbu.files",
                "Files",
                false,
                0x4285F4,
                0,
            ),
            mk_app("com.google.android.gm", "Gmail", false, 0xEA4335, 0),
            mk_app(
                "com.google.android.googlequicksearchbox",
                "Google",
                false,
                0x4285F4,
                0,
            ),
            mk_app("com.google.android.videos", "Google TV", false, 0x4285F4, 0),
            mk_app("com.google.android.apps.maps", "Maps", false, 0x34A853, 0),
            mk_app(
                "com.google.android.apps.messaging",
                "Messages",
                true,
                0x1A73E8,
                0,
            ),
            mk_app(
                "com.google.android.apps.tips",
                "My Pixel",
                false,
                0x3F51B5,
                0,
            ),
            mk_app(
                "com.google.android.apps.sense",
                "Now Playing",
                false,
                0x4285F4,
                0,
            ),
            mk_app("com.google.android.dialer", "Phone", true, 0x1A73E8, 0),
            mk_app(
                "com.google.android.apps.photos",
                "Photos",
                false,
                0xFBBC04,
                0,
            ),
            mk_app("com.android.vending", "Play Store", false, 0x34A853, 1),
            mk_app(
                "com.google.android.apps.recorder",
                "Recorder",
                false,
                0xD93025,
                0,
            ),
            mk_app(
                "com.google.android.apps.safetyhub",
                "Safety",
                false,
                0xEA4335,
                0,
            ),
            mk_app("com.android.settings", "Settings", false, 0x5E7CE2, 0),
            mk_app(
                "com.google.android.apps.weather",
                "Weather",
                false,
                0x4285F4,
                0,
            ),
            mk_app("com.google.android.youtube", "YouTube", false, 0xFF0000, 0),
            mk_app(
                "com.google.android.apps.youtube.music",
                "YT Music",
                false,
                0xFF0000,
                0,
            ),
        ];

        backend.state.launcher = LauncherSnapshot {
            at_a_glance_subtitle: None,
            weather_label: None,
            hotseat_apps: vec![
                "com.google.android.dialer".to_string(),
                "com.google.android.apps.messaging".to_string(),
                "com.android.chrome".to_string(),
                "com.google.android.GoogleCamera".to_string(),
            ],
            predicted_apps: vec![
                "com.google.android.gm".to_string(),
                "com.google.android.youtube".to_string(),
                "com.android.settings".to_string(),
                "com.android.vending".to_string(),
            ],
            workspace_items: vec![
                HomescreenItem {
                    page: 0,
                    col: 0,
                    row: 4,
                    kind: HomescreenItemKind::App("com.android.vending".to_string()),
                },
                HomescreenItem {
                    page: 0,
                    col: 1,
                    row: 4,
                    kind: HomescreenItemKind::App("com.google.android.gm".to_string()),
                },
                HomescreenItem {
                    page: 0,
                    col: 2,
                    row: 4,
                    kind: HomescreenItemKind::App("com.google.android.apps.photos".to_string()),
                },
                HomescreenItem {
                    page: 0,
                    col: 3,
                    row: 4,
                    kind: HomescreenItemKind::Folder("google".to_string()),
                },
                HomescreenItem {
                    page: 1,
                    col: 0,
                    row: 0,
                    kind: HomescreenItemKind::App("com.google.android.calendar".to_string()),
                },
                HomescreenItem {
                    page: 1,
                    col: 1,
                    row: 0,
                    kind: HomescreenItemKind::App("com.google.android.deskclock".to_string()),
                },
                HomescreenItem {
                    page: 1,
                    col: 2,
                    row: 0,
                    kind: HomescreenItemKind::App("com.google.android.apps.nbu.files".to_string()),
                },
                HomescreenItem {
                    page: 1,
                    col: 3,
                    row: 0,
                    kind: HomescreenItemKind::App("com.google.android.apps.maps".to_string()),
                },
                HomescreenItem {
                    page: 1,
                    col: 0,
                    row: 1,
                    kind: HomescreenItemKind::App("com.google.android.apps.recorder".to_string()),
                },
                HomescreenItem {
                    page: 1,
                    col: 1,
                    row: 1,
                    kind: HomescreenItemKind::App("com.android.settings".to_string()),
                },
                HomescreenItem {
                    page: 1,
                    col: 2,
                    row: 1,
                    kind: HomescreenItemKind::App("com.google.android.apps.weather".to_string()),
                },
                HomescreenItem {
                    page: 1,
                    col: 3,
                    row: 1,
                    kind: HomescreenItemKind::App(
                        "com.google.android.apps.youtube.music".to_string(),
                    ),
                },
            ],
            folders: vec![FolderEntry {
                id: "google".to_string(),
                title: "Google".to_string(),
                apps: vec![
                    "com.google.android.apps.photos".to_string(),
                    "com.google.android.youtube".to_string(),
                    "com.google.android.apps.docs".to_string(),
                    "com.google.android.apps.maps".to_string(),
                ],
            }],
            recent_tasks: vec![
                RecentTaskInfo {
                    task_id: 101,
                    package: "com.google.android.apps.messaging".to_string(),
                    label: "Messages".to_string(),
                    snapshot_key: Some("com.google.android.apps.messaging".to_string()),
                    accent_color: Some(0x1A73E8),
                },
                RecentTaskInfo {
                    task_id: 102,
                    package: "com.google.android.dialer".to_string(),
                    label: "Phone".to_string(),
                    snapshot_key: Some("com.google.android.dialer".to_string()),
                    accent_color: Some(0x1A73E8),
                },
                RecentTaskInfo {
                    task_id: 103,
                    package: "com.android.settings".to_string(),
                    label: "Settings".to_string(),
                    snapshot_key: Some("com.android.settings".to_string()),
                    accent_color: Some(0x5F6368),
                },
                RecentTaskInfo {
                    task_id: 104,
                    package: "com.android.chrome".to_string(),
                    label: "Chrome".to_string(),
                    snapshot_key: Some("com.android.chrome".to_string()),
                    accent_color: Some(0x34A853),
                },
            ],
            wallpaper_seed_rgb: Some(0xA67542),
            wallpaper_path: None,
        };
        backend.state.recent_apps = backend
            .state
            .launcher
            .recent_tasks
            .iter()
            .map(|t| t.package.clone())
            .collect();
        backend
    }

    fn verify_credential(&mut self, credential_type: CredentialType, secret: &str) {
        if self.state.keyguard.is_locked_out() {
            self.pending_credential_result = Some(CredentialAuthResult {
                matched: false,
                lockout_until_ms: self.state.keyguard.lockout_until_ms,
                failed_attempts: self.state.keyguard.failed_attempts,
            });
            return;
        }
        let matched = match credential_type {
            CredentialType::None => true,
            CredentialType::Pin => secret == self.mock_pin,
            CredentialType::Pattern => secret == self.mock_pattern,
            CredentialType::Password => secret == self.mock_password,
        };
        if matched {
            self.state.locked = false;
            self.state.keyguard.locked = false;
            self.state.keyguard.storage_unlocked = true;
            self.state.keyguard.failed_attempts = 0;
            self.state.keyguard.lockout_until_ms = 0;
            self.state.keyguard.emergency_only = false;
            self.lockout_accum_ms = 0.0;
        } else {
            self.state.keyguard.failed_attempts += 1;
            if self.state.keyguard.failed_attempts >= 5 {
                self.state.keyguard.lockout_until_ms = 30_000;
                self.lockout_accum_ms = 0.0;
            }
        }
        self.pending_credential_result = Some(CredentialAuthResult {
            matched,
            lockout_until_ms: self.state.keyguard.lockout_until_ms,
            failed_attempts: self.state.keyguard.failed_attempts,
        });
    }
}

impl SystemBackend for MockBackend {
    fn state(&self) -> &SystemState {
        &self.state
    }

    fn take_credential_result(&mut self) -> Option<CredentialAuthResult> {
        self.pending_credential_result.take()
    }

    fn send(&mut self, cmd: BridgeCommand) {
        match cmd {
            BridgeCommand::RequestStateSync => {}
            BridgeCommand::SetShellForeground(fg) => {
                self.state.shell_in_foreground = fg;
            }
            BridgeCommand::SetWifi(on) => {
                self.state.network.wifi_enabled = on;
                self.state.network.wifi_ssid = if on {
                    Some("DIOS-LAB-6E".to_string())
                } else {
                    None
                };
            }
            BridgeCommand::ScanWifi => {
                self.state.network.wifi_enabled = true;
            }
            BridgeCommand::ConnectWifi { ssid, .. } => {
                self.state.network.wifi_enabled = true;
                self.state.network.wifi_ssid = Some(ssid.clone());
                for net in &mut self.state.network.wifi_networks {
                    net.connected = net.ssid == ssid;
                }
            }
            BridgeCommand::SetBluetooth(on) => {
                self.state.network.bluetooth_enabled = on;
            }
            BridgeCommand::SetAirplaneMode(on) => {
                self.state.network.airplane_mode = on;
                if on {
                    self.state.network.wifi_enabled = false;
                    self.state.network.wifi_ssid = None;
                    self.state.network.bluetooth_enabled = false;
                    self.state.network.hotspot_enabled = false;
                }
            }
            BridgeCommand::SetHotspot(on) => {
                self.state.network.hotspot_enabled = on;
            }
            BridgeCommand::SetMobileData(on) => {
                self.state.network.mobile_data_enabled = on;
            }
            BridgeCommand::SetFlashlight(on) => {
                self.state.flashlight = on;
            }
            BridgeCommand::SetTorchLevel(lv) => {
                self.state.torch_level = lv.clamp(0.01, 1.0);
                self.state.flashlight = self.state.torch_level > 0.01;
            }
            BridgeCommand::SetAutoRotate(on) => {
                self.state.auto_rotate = on;
            }
            BridgeCommand::SetDnd(on) => {
                self.state.dnd_enabled = on;
            }
            BridgeCommand::SetBrightness(v) | BridgeCommand::SetTemporaryBrightness(v) => {
                self.state.brightness = v.clamp(0.02, 1.0);
            }
            BridgeCommand::SetMediaVolume(v) => {
                self.state.audio.media_volume = v.clamp(0.0, 1.0);
                self.state.audio.muted = self.state.audio.media_volume <= 0.001;
            }
            BridgeCommand::SetRefreshRate(hz) => {
                self.state.telemetry.refresh_hz = match hz {
                    60 | 90 | 120 => hz,
                    _ => 120,
                };
            }
            BridgeCommand::SetDisplayScale(scale) => {
                self.state.display_scale = scale.clamp(0.85, 1.25);
            }
            BridgeCommand::SetNfc(on) => self.state.network.nfc_enabled = on,
            BridgeCommand::SetVpn(on) => self.state.network.vpn_active = on,
            BridgeCommand::SetPrivateDns(dns) => self.state.network.private_dns = dns,
            BridgeCommand::SetDisplayColorProfile(p) => {
                self.state.display_pro.color_profile = p;
                self.state.telemetry.display_gamut = p.label().to_string();
            }
            BridgeCommand::SetHdrHeadroom(v) => {
                self.state.display_pro.hdr_headroom = v.clamp(0.5, 2.0);
            }
            BridgeCommand::SetDisplayKelvin(k) => {
                self.state.display_pro.kelvin = k.clamp(3500, 7500);
            }
            BridgeCommand::SetDisplayGamma(g) => self.state.display_pro.gamma = g,
            BridgeCommand::SetDisplayContrast(c) => {
                self.state.display_pro.contrast = c.clamp(0.75, 1.35);
            }
            BridgeCommand::SetDisplaySaturation(s) => {
                self.state.display_pro.saturation = s.clamp(0.0, 1.5);
            }
            BridgeCommand::SetTrueTone(on) => self.state.display_pro.true_tone = on,
            BridgeCommand::SetExtraDim(on) => self.state.display_pro.extra_dim = on,
            BridgeCommand::SetDcDimming(on) => self.state.display_pro.dc_dimming = on,
            BridgeCommand::SetDynamicHzPacer(on) => self.state.display_pro.dynamic_hz_pacer = on,
            BridgeCommand::SetAodEnabled(on) => self.state.display_pro.aod_enabled = on,
            BridgeCommand::SetAdaptiveBrightness(on) => {
                self.state.display_pro.adaptive_brightness = on;
            }
            BridgeCommand::SetEnhancedHdrBrightness(on) => {
                self.state.display_pro.enhanced_hdr_brightness = on;
            }
            BridgeCommand::SetScreenTimeout(sec) => {
                self.state.display_pro.screen_timeout_sec = sec.clamp(15, 600);
            }
            BridgeCommand::SetSpatialAudio(on) => self.state.audio_pro.spatial_audio = on,
            BridgeCommand::SetHeadTracking(on) => self.state.audio_pro.head_tracking = on,
            BridgeCommand::SetBtCodec(c) => {
                self.state.audio_pro.bt_codec = c;
                self.state.telemetry.bt_codec = c.label().to_string();
            }
            BridgeCommand::SetUsbDacBitPerfect(on) => {
                self.state.audio_pro.usb_dac_bit_perfect = on;
            }
            BridgeCommand::SetMultiAudioRouting(on) => {
                self.state.audio_pro.multi_audio_routing = on;
            }
            BridgeCommand::SetAppVolume { package, volume } => {
                let clamped = volume.clamp(0.0, 1.0);
                if let Some(entry) = self
                    .state
                    .audio_pro
                    .app_volumes
                    .iter_mut()
                    .find(|e| e.package == package)
                {
                    entry.volume = clamped;
                }
            }
            BridgeCommand::SetChargeLimit(pct) => {
                self.state.power_hw.charge_limit_pct = pct.clamp(50, 100);
            }
            BridgeCommand::SetSlowCharge(on) => self.state.power_hw.slow_charge = on,
            BridgeCommand::SetBypassCharging(on) => self.state.power_hw.bypass_charging = on,
            BridgeCommand::SetPerfProfile(p) => self.state.power_hw.perf_profile = p,
            BridgeCommand::SetNotifLedPulse(on) => self.state.sensors_hw.notif_led_pulse = on,
            BridgeCommand::SetNotifLedStrength(pct) => {
                self.state.sensors_hw.notif_led_strength_pct = pct.clamp(1, 5);
            }
            BridgeCommand::SetBackTap2x(act) => self.state.sensors_hw.back_tap_2x = act,
            BridgeCommand::SetBackTap3x(act) => self.state.sensors_hw.back_tap_3x = act,
            BridgeCommand::SetFlipToShhh(on) => self.state.sensors_hw.flip_to_shhh = on,
            BridgeCommand::SetPocketGuard(on) => self.state.sensors_hw.pocket_guard = on,
            BridgeCommand::SetHapticStrength(v) => {
                self.state.sensors_hw.haptic_strength = v.clamp(0.0, 1.0);
            }
            BridgeCommand::SetDt2w(on) => {
                if self.state.hw_caps.xiaomi_touch {
                    self.state.touch_hw.dt2w = on;
                }
            }
            BridgeCommand::SetSt2w(on) => {
                if self.state.hw_caps.xiaomi_touch {
                    self.state.touch_hw.st2w = on;
                }
            }
            BridgeCommand::SetSofod(on) => {
                if self.state.hw_caps.xiaomi_touch {
                    self.state.touch_hw.sofod = on;
                }
            }
            BridgeCommand::SetHtsr(on) => {
                if self.state.hw_caps.xiaomi_touch {
                    self.state.touch_hw.htsr = on;
                }
            }
            BridgeCommand::SetDeviceMode(mode) => {
                self.state.device_mode = mode;
                self.state.dnd_enabled = matches!(mode, DeviceMode::Dnd | DeviceMode::Bedtime);
            }
            BridgeCommand::SetBatterySaver(on) => {
                self.state.battery_saver = on;
            }
            BridgeCommand::SetLocationEnabled(on) => {
                self.state.location_enabled = on;
                self.state.telemetry.gps_active = on;
            }
            BridgeCommand::SetQuickShare(on) => {
                self.state.quick_share_enabled = on;
            }
            BridgeCommand::SetDarkTheme(on) => {
                self.state.dark_theme = on;
            }
            BridgeCommand::ClearSilentNotifications => {
                self.state
                    .notifications
                    .retain(|n| n.silo != NotificationSilo::Silent);
            }
            BridgeCommand::MediaTogglePlayPause => {
                if self.state.media.active {
                    self.state.media.playing = !self.state.media.playing;
                }
            }
            BridgeCommand::MediaNext => {
                if self.state.media.active {
                    self.state.media.progress = 0.0;
                    self.state.media.title = "Pulse Horizon".to_string();
                }
            }
            BridgeCommand::MediaPrev => {
                if self.state.media.active {
                    self.state.media.progress = 0.0;
                    self.state.media.title = "Midnight Signals".to_string();
                }
            }
            BridgeCommand::OpenPowerMenu => {}
            BridgeCommand::ToggleCamKillSwitch => {
                self.state.telemetry.cam_kill_switch = !self.state.telemetry.cam_kill_switch;
                if self.state.telemetry.cam_kill_switch {
                    self.state.telemetry.cam_active = false;
                }
            }
            BridgeCommand::ToggleMicKillSwitch => {
                self.state.telemetry.mic_kill_switch = !self.state.telemetry.mic_kill_switch;
                if self.state.telemetry.mic_kill_switch {
                    self.state.telemetry.mic_active = false;
                }
            }
            BridgeCommand::ToggleGpsKillSwitch => {
                self.state.telemetry.gps_kill_switch = !self.state.telemetry.gps_kill_switch;
                if self.state.telemetry.gps_kill_switch {
                    self.state.telemetry.gps_active = false;
                }
            }
            BridgeCommand::LaunchApp(pkg) => {
                self.state.recent_apps.retain(|p| p != &pkg);
                self.state.recent_apps.insert(0, pkg.clone());
                if let Some(pos) = self
                    .state
                    .launcher
                    .recent_tasks
                    .iter()
                    .position(|t| t.package == pkg)
                {
                    let task = self.state.launcher.recent_tasks.remove(pos);
                    self.state.launcher.recent_tasks.insert(0, task);
                } else {
                    let app_meta = self.state.apps.iter().find(|a| a.package == pkg);
                    let label = app_meta
                        .map(|a| a.label.clone())
                        .unwrap_or_else(|| pkg.clone());
                    let accent_color = app_meta.and_then(|a| a.icon_color);
                    let next_id = self
                        .state
                        .launcher
                        .recent_tasks
                        .iter()
                        .map(|t| t.task_id)
                        .max()
                        .unwrap_or(100)
                        + 1;
                    self.state.launcher.recent_tasks.insert(
                        0,
                        RecentTaskInfo {
                            task_id: next_id,
                            package: pkg.clone(),
                            label,
                            snapshot_key: Some(pkg),
                            accent_color,
                        },
                    );
                }
            }
            BridgeCommand::CloseRecentApp(pkg) => {
                self.state.recent_apps.retain(|p| p != &pkg);
                self.state
                    .launcher
                    .recent_tasks
                    .retain(|t| t.package != pkg);
            }
            BridgeCommand::SwitchTask(task_id) => {
                if let Some(pos) = self
                    .state
                    .launcher
                    .recent_tasks
                    .iter()
                    .position(|t| t.task_id == task_id)
                {
                    let task = self.state.launcher.recent_tasks.remove(pos);
                    let pkg = task.package.clone();
                    self.state.launcher.recent_tasks.insert(0, task);
                    self.state.recent_apps.retain(|p| p != &pkg);
                    self.state.recent_apps.insert(0, pkg);
                }
            }
            BridgeCommand::CloseTask(task_id) => {
                if let Some(pos) = self
                    .state
                    .launcher
                    .recent_tasks
                    .iter()
                    .position(|t| t.task_id == task_id)
                {
                    let removed = self.state.launcher.recent_tasks.remove(pos);
                    self.state.recent_apps.retain(|p| p != &removed.package);
                }
            }
            BridgeCommand::ClearAllRecents => {
                self.state.recent_apps.clear();
                self.state.launcher.recent_tasks.clear();
            }
            BridgeCommand::TakeScreenshot => {
                let next_id = self
                    .state
                    .last_screenshot
                    .as_ref()
                    .map(|s| s.id + 1)
                    .unwrap_or(1);
                self.state.last_screenshot = Some(ScreenshotRecord {
                    id: next_id,
                    path: format!("/sdcard/Pictures/Screenshots/DIOS_{next_id:04}.png"),
                    timestamp: self.state.time_label.clone(),
                    width: 1080,
                    height: 2340,
                });
            }
            BridgeCommand::SetRingVolume(v) => {
                self.state.audio.ring_volume = v.clamp(0.0, 1.0);
            }
            BridgeCommand::SetNotificationVolume(v) => {
                self.state.audio.notification_volume = v.clamp(0.0, 1.0);
            }
            BridgeCommand::SetAlarmVolume(v) => {
                self.state.audio.alarm_volume = v.clamp(0.0, 1.0);
            }
            BridgeCommand::SetCallVolume(v) => {
                self.state.audio.call_volume = v.clamp(0.0, 1.0);
            }
            BridgeCommand::SetRingerMode(mode) => {
                self.state.audio.ringer_mode = mode;
            }
            BridgeCommand::SetLiveCaption(enabled) => {
                self.state.audio.live_caption_enabled = enabled;
            }
            BridgeCommand::PowerOff
            | BridgeCommand::Reboot
            | BridgeCommand::OpenEmergencyDialer
            | BridgeCommand::OpenSystemSettings(_) => {}
            BridgeCommand::ShareScreenshot(_) | BridgeCommand::EditScreenshot(_) => {}
            BridgeCommand::DeleteScreenshot(path) => {
                if self
                    .state
                    .last_screenshot
                    .as_ref()
                    .is_some_and(|s| s.path == path || path.is_empty())
                {
                    self.state.last_screenshot = None;
                }
            }
            BridgeCommand::RenameFolder { folder_id, title } => {
                let trimmed = title.trim();
                if !trimmed.is_empty()
                    && let Some(folder) = self
                        .state
                        .launcher
                        .folders
                        .iter_mut()
                        .find(|f| f.id == folder_id)
                {
                    folder.title = trimmed.to_string();
                }
            }
            BridgeCommand::LaunchCameraSecure => {
                let pkg = "org.dios.camera".to_string();
                self.state.recent_apps.retain(|p| p != &pkg);
                self.state.recent_apps.insert(0, pkg);
            }
            BridgeCommand::DismissNotification(id) => {
                self.state.notifications.retain(|n| n.id != id);
            }
            BridgeCommand::RestoreNotification(item) => {
                if !self.state.notifications.iter().any(|n| n.id == item.id) {
                    self.state.notifications.insert(0, item);
                }
            }
            BridgeCommand::ReplyNotification { id, text } => {
                if let Some(n) = self.state.notifications.iter_mut().find(|n| n.id == id) {
                    n.inline_reply = Some(text);
                }
            }
            BridgeCommand::ClearAllNotifications => {
                self.state.notifications.clear();
            }
            BridgeCommand::Lock => {
                self.state.locked = true;
                self.state.keyguard.locked = true;
            }
            BridgeCommand::Unlock => {
                self.state.locked = false;
                self.state.keyguard.locked = false;
                self.state.keyguard.failed_attempts = 0;
                self.state.keyguard.lockout_until_ms = 0;
                self.lockout_accum_ms = 0.0;
            }
            BridgeCommand::VerifyPin(pin) => {
                self.verify_credential(CredentialType::Pin, &pin);
            }
            BridgeCommand::VerifyCredential {
                credential_type,
                secret,
            } => {
                self.verify_credential(credential_type, &secret);
            }
            BridgeCommand::TriggerBiometric | BridgeCommand::RequestBiometricPrompt => {
                if self.state.keyguard.can_use_biometric() {
                    self.state.locked = false;
                    self.state.keyguard.locked = false;
                    self.state.keyguard.failed_attempts = 0;
                    self.pending_credential_result = Some(CredentialAuthResult {
                        matched: true,
                        lockout_until_ms: 0,
                        failed_attempts: 0,
                    });
                } else {
                    self.pending_credential_result = Some(CredentialAuthResult {
                        matched: false,
                        lockout_until_ms: self.state.keyguard.lockout_until_ms,
                        failed_attempts: self.state.keyguard.failed_attempts,
                    });
                }
            }
            BridgeCommand::WakeFromAod => {
                self.state.keyguard.dozing = false;
            }
            BridgeCommand::UdfpsPointerDown | BridgeCommand::UdfpsPointerUp => {}
            BridgeCommand::DismissKeyguard => {
                if self.state.keyguard.credential_type == CredentialType::None {
                    self.state.locked = false;
                    self.state.keyguard.locked = false;
                }
            }
            BridgeCommand::NotifyKeyguardShown(shown) => {
                if shown {
                    self.state.locked = true;
                    self.state.keyguard.locked = true;
                } else if self.state.keyguard.credential_type == CredentialType::None {
                    self.state.locked = false;
                    self.state.keyguard.locked = false;
                }
            }
            BridgeCommand::DialNumber(num) => {
                let trimmed = num.trim();
                if !trimmed.is_empty() {
                    let label = self
                        .state
                        .contacts
                        .iter()
                        .find(|c| c.number == trimmed)
                        .map(|c| c.name.clone())
                        .unwrap_or_else(|| trimmed.to_string());
                    self.state.call = CallState {
                        phase: CallPhase::Active,
                        peer_label: label.clone(),
                        duration_sec: 0,
                        muted: false,
                        speaker: false,
                        bluetooth_audio: false,
                        dtmf_digits: String::new(),
                        minimized: false,
                    };
                    self.call_accum = 0.0;
                    self.state.call_log.insert(
                        0,
                        CallLogEntry {
                            name: label,
                            number: trimmed.to_string(),
                            timestamp: self.state.time_label.clone(),
                            missed: false,
                        },
                    );
                }
            }
            BridgeCommand::SimulateIncomingCall(peer) => {
                self.state.call = CallState {
                    phase: CallPhase::Ringing,
                    peer_label: peer,
                    duration_sec: 0,
                    muted: false,
                    speaker: false,
                    bluetooth_audio: false,
                    dtmf_digits: String::new(),
                    minimized: false,
                };
                self.call_accum = 0.0;
            }
            BridgeCommand::AcceptCall => {
                if self.state.call.phase == CallPhase::Ringing {
                    self.state.call.phase = CallPhase::Active;
                    self.state.call.duration_sec = 0;
                    self.call_accum = 0.0;
                }
            }
            BridgeCommand::EndCall => {
                self.state.call = CallState {
                    phase: CallPhase::Idle,
                    peer_label: String::new(),
                    duration_sec: 0,
                    muted: false,
                    speaker: false,
                    bluetooth_audio: false,
                    dtmf_digits: String::new(),
                    minimized: false,
                };
                self.call_accum = 0.0;
            }
            BridgeCommand::ToggleCallMute => {
                self.state.call.muted = !self.state.call.muted;
            }
            BridgeCommand::ToggleCallSpeaker => {
                self.state.call.speaker = !self.state.call.speaker;
            }
            BridgeCommand::ToggleCallBluetooth => {
                self.state.call.bluetooth_audio = !self.state.call.bluetooth_audio;
            }
            BridgeCommand::SendDtmf(ch) => {
                self.state.call.dtmf_digits.push(ch);
            }
            BridgeCommand::ImeCommitText(_)
            | BridgeCommand::ImeBackspace
            | BridgeCommand::ImeEnter
            | BridgeCommand::ImeHide
            | BridgeCommand::TriggerSonic { .. } => {}
        }
    }

    fn tick(&mut self, dt_sec: f32) {
        let dt = dt_sec.max(0.0);
        self.sim_clock += dt;
        self.state.telemetry.cpu_percent = 12.0 + 4.5 * (self.sim_clock * 0.7).sin().abs();
        if self.state.keyguard.lockout_until_ms > 0 {
            self.lockout_accum_ms += dt * 1000.0;
            let elapsed_ms = self.lockout_accum_ms.floor() as u64;
            if elapsed_ms > 0 {
                self.lockout_accum_ms -= elapsed_ms as f32;
                self.state.keyguard.lockout_until_ms = self
                    .state
                    .keyguard
                    .lockout_until_ms
                    .saturating_sub(elapsed_ms);
            }
        }
        if self.state.call.phase == CallPhase::Active {
            self.call_accum += dt;
            while self.call_accum >= 1.0 {
                self.call_accum -= 1.0;
                self.state.call.duration_sec += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DisplayColorProfile;

    #[test]
    fn mock_backend_handles_commands() {
        let mut backend = MockBackend::new();
        assert!(backend.state().network.wifi_enabled);
        backend.send(BridgeCommand::SetWifi(false));
        assert!(!backend.state().network.wifi_enabled);
        assert!(backend.state().network.wifi_ssid.is_none());

        backend.send(BridgeCommand::SetBrightness(0.42));
        assert!((backend.state().brightness - 0.42).abs() < 1e-5);

        backend.send(BridgeCommand::SetMediaVolume(1.5));
        assert_eq!(backend.state().audio.media_volume, 1.0);
    }

    #[test]
    fn mock_backend_handles_lock_pin_and_call_lifecycle() {
        let mut backend = MockBackend::new_locked();
        assert!(backend.state().locked);
        backend.send(BridgeCommand::VerifyPin("0000".to_string()));
        assert!(backend.state().locked);
        backend.send(BridgeCommand::VerifyPin("1234".to_string()));
        assert!(!backend.state().locked);

        backend.send(BridgeCommand::SimulateIncomingCall(
            "Ada Lovelace".to_string(),
        ));
        assert_eq!(backend.state().call.phase, CallPhase::Ringing);
        backend.send(BridgeCommand::AcceptCall);
        assert_eq!(backend.state().call.phase, CallPhase::Active);
        backend.tick(2.2);
        assert_eq!(backend.state().call.duration_sec, 2);
        backend.send(BridgeCommand::ToggleCallMute);
        assert!(backend.state().call.muted);
        backend.send(BridgeCommand::EndCall);
        assert_eq!(backend.state().call.phase, CallPhase::Idle);
    }

    #[test]
    fn system_state_backward_compat_and_hw_commands() {
        let mut backend = MockBackend::new();
        backend.send(BridgeCommand::SetDisplayColorProfile(
            DisplayColorProfile::Hdr10,
        ));
        assert_eq!(
            backend.state().display_pro.color_profile,
            DisplayColorProfile::Hdr10
        );
        backend.send(BridgeCommand::SetChargeLimit(80));
        assert_eq!(backend.state().power_hw.charge_limit_pct, 80);
        backend.send(BridgeCommand::SetDeviceMode(DeviceMode::Bedtime));
        assert_eq!(backend.state().device_mode, DeviceMode::Bedtime);
        assert!(backend.state().dnd_enabled);

        let json = serde_json::to_string(backend.state()).expect("serialize state");
        let parsed: SystemState = serde_json::from_str(&json).expect("deserialize state");
        assert_eq!(parsed.power_hw.charge_limit_pct, 80);
        assert_eq!(parsed.device_mode, DeviceMode::Bedtime);
    }

    #[test]
    fn p1_legacy_json_deserializes_with_defaults_and_new_commands_work() {
        let mut backend = MockBackend::new();
        let mut val: serde_json::Value =
            serde_json::to_value(backend.state()).expect("state to value");
        if let Some(obj) = val.as_object_mut() {
            for k in [
                "battery_saver",
                "location_enabled",
                "quick_share_enabled",
                "alarm_active",
                "dark_theme",
                "build_label",
                "media",
            ] {
                obj.remove(k);
            }
        }
        let legacy: SystemState = serde_json::from_value(val).expect("legacy json deserializes");
        assert!(!legacy.battery_saver);
        assert!(!legacy.media.active);
        assert!(legacy.build_label.is_empty());

        backend.send(BridgeCommand::SetBatterySaver(true));
        backend.send(BridgeCommand::SetLocationEnabled(false));
        backend.send(BridgeCommand::SetQuickShare(true));
        backend.send(BridgeCommand::SetDarkTheme(false));
        assert!(backend.state().battery_saver);
        assert!(!backend.state().location_enabled);
        assert!(backend.state().quick_share_enabled);
        assert!(!backend.state().dark_theme);

        backend.send(BridgeCommand::MediaTogglePlayPause);
        assert!(!backend.state().media.playing);
        let before = backend.state().notifications.len();
        backend.send(BridgeCommand::ClearSilentNotifications);
        assert!(backend.state().notifications.len() < before);
        assert!(
            backend
                .state()
                .notifications
                .iter()
                .all(|n| n.silo != NotificationSilo::Silent)
        );
    }

    #[test]
    fn p2_legacy_keyguard_serde_roundtrip_and_commands() {
        let backend = MockBackend::new_locked();
        let mut val: serde_json::Value =
            serde_json::to_value(backend.state()).expect("state to value");
        if let Some(obj) = val.as_object_mut() {
            obj.remove("keyguard");
        }
        let legacy: SystemState = serde_json::from_value(val).expect("legacy json deserializes");
        assert!(legacy.keyguard.storage_unlocked);
        assert_eq!(legacy.keyguard.credential_type, CredentialType::Pin);
        assert_eq!(legacy.keyguard.lockout_until_ms, 0);
        assert!(legacy.keyguard.media_on_lockscreen);
        assert!(legacy.is_locked());

        for cmd in [
            BridgeCommand::VerifyCredential {
                credential_type: CredentialType::Pattern,
                secret: "12369".to_string(),
            },
            BridgeCommand::NotifyKeyguardShown(true),
            BridgeCommand::RequestBiometricPrompt,
            BridgeCommand::DismissKeyguard,
        ] {
            let enc = serde_json::to_string(&cmd).expect("encode command");
            let dec: BridgeCommand = serde_json::from_str(&enc).expect("decode command");
            assert_eq!(dec, cmd);
        }
    }

    #[test]
    fn p2_lockout_fbe_pattern_password_and_dismiss() {
        // 1. Lockout after 5 failed attempts blocks even the valid PIN until tick clears it.
        let mut backend = MockBackend::new_locked();
        for _ in 0..5 {
            backend.send(BridgeCommand::VerifyPin("0000".to_string()));
        }
        assert!(backend.state().keyguard.is_locked_out());
        assert_eq!(backend.state().keyguard.lockout_until_ms, 30_000);
        assert_eq!(backend.state().keyguard.failed_attempts, 5);
        assert!(!backend.state().keyguard.can_use_biometric());

        backend.send(BridgeCommand::VerifyPin("1234".to_string()));
        assert!(backend.state().is_locked());
        backend.send(BridgeCommand::RequestBiometricPrompt);
        assert!(backend.state().is_locked());

        backend.tick(31.0);
        assert!(!backend.state().keyguard.is_locked_out());
        backend.send(BridgeCommand::VerifyPin("1234".to_string()));
        assert!(!backend.state().is_locked());
        assert_eq!(backend.state().keyguard.failed_attempts, 0);

        // 2. BFU (FBE locked) rejects biometric until credential unlocks storage.
        let mut bfu =
            MockBackend::pixel17_lockscreen_reference(true, false, true, CredentialType::Pin, true);
        assert!(!bfu.state().keyguard.storage_unlocked);
        assert!(bfu.state().keyguard.emergency_only);
        assert!(bfu.state().notifications.is_empty());
        assert!(!bfu.state().media.active);
        bfu.send(BridgeCommand::RequestBiometricPrompt);
        assert!(bfu.state().is_locked());
        bfu.send(BridgeCommand::VerifyCredential {
            credential_type: CredentialType::Pin,
            secret: "1234".to_string(),
        });
        assert!(!bfu.state().is_locked());
        assert!(bfu.state().keyguard.storage_unlocked);
        assert!(!bfu.state().keyguard.emergency_only);

        // 3. Pattern & Password verification.
        let mut pat = MockBackend::pixel17_lockscreen_reference(
            true,
            false,
            false,
            CredentialType::Pattern,
            false,
        );
        pat.send(BridgeCommand::VerifyCredential {
            credential_type: CredentialType::Pattern,
            secret: "1234".to_string(),
        });
        assert!(pat.state().is_locked());
        pat.send(BridgeCommand::VerifyCredential {
            credential_type: CredentialType::Pattern,
            secret: "12369".to_string(),
        });
        assert!(!pat.state().is_locked());

        let mut pwd = MockBackend::pixel17_lockscreen_reference(
            false,
            false,
            false,
            CredentialType::Password,
            false,
        );
        pwd.send(BridgeCommand::VerifyCredential {
            credential_type: CredentialType::Password,
            secret: "dios17".to_string(),
        });
        assert!(!pwd.state().is_locked());

        // 4. DismissKeyguard unlocks None but refuses Pin.
        let mut sec = MockBackend::new_locked();
        sec.send(BridgeCommand::DismissKeyguard);
        assert!(sec.state().is_locked());

        let mut non_sec = MockBackend::pixel17_lockscreen_reference(
            true,
            false,
            false,
            CredentialType::None,
            false,
        );
        non_sec.send(BridgeCommand::DismissKeyguard);
        assert!(!non_sec.state().is_locked());
    }

    #[test]
    fn p3_legacy_launcher_serde_roundtrip_and_commands() {
        let mut backend = MockBackend::pixel17_launcher_reference(true);
        assert_eq!(backend.state().apps.len(), 24);
        assert_eq!(backend.state().launcher.hotseat_apps.len(), 4);
        assert_eq!(backend.state().launcher.predicted_apps.len(), 4);
        assert_eq!(backend.state().launcher.recent_tasks.len(), 4);

        // Legacy JSON without `launcher` or extended AppEntry fields deserializes cleanly.
        let mut val: serde_json::Value =
            serde_json::to_value(backend.state()).expect("state to value");
        if let Some(obj) = val.as_object_mut() {
            obj.remove("launcher");
            if let Some(apps) = obj.get_mut("apps").and_then(|v| v.as_array_mut()) {
                for app in apps {
                    if let Some(a) = app.as_object_mut() {
                        a.remove("icon_key");
                        a.remove("icon_color");
                        a.remove("badge_count");
                    }
                }
            }
        }
        let legacy: SystemState = serde_json::from_value(val).expect("legacy json deserializes");
        assert!(legacy.launcher.hotseat_apps.is_empty());
        assert_eq!(legacy.apps.len(), 24);
        assert_eq!(legacy.apps[0].badge_count, 0);
        assert!(legacy.apps[0].icon_key.is_none());

        // Round-trip new commands.
        for cmd in [
            BridgeCommand::SwitchTask(102),
            BridgeCommand::CloseTask(104),
            BridgeCommand::ClearAllRecents,
            BridgeCommand::TakeScreenshot,
            BridgeCommand::RenameFolder {
                folder_id: "google".to_string(),
                title: "Media".to_string(),
            },
        ] {
            let enc = serde_json::to_string(&cmd).expect("encode");
            let dec: BridgeCommand = serde_json::from_str(&enc).expect("decode");
            assert_eq!(dec, cmd);
        }

        // Verify mock mutations.
        backend.send(BridgeCommand::SwitchTask(102));
        assert_eq!(backend.state().launcher.recent_tasks[0].task_id, 102);
        assert_eq!(backend.state().recent_apps[0], "com.google.android.dialer");

        backend.send(BridgeCommand::CloseTask(104));
        assert!(
            backend
                .state()
                .launcher
                .recent_tasks
                .iter()
                .all(|t| t.task_id != 104)
        );

        backend.send(BridgeCommand::RenameFolder {
            folder_id: "google".to_string(),
            title: "Pixel Apps".to_string(),
        });
        assert_eq!(backend.state().launcher.folders[0].title, "Pixel Apps");

        backend.send(BridgeCommand::ClearAllRecents);
        assert!(backend.state().launcher.recent_tasks.is_empty());
        assert!(backend.state().recent_apps.is_empty());
    }

    #[test]
    fn p4_legacy_audio_serde_and_overlay_commands() {
        let mut backend = MockBackend::pixel17_overlays_reference(true);
        let mut val: serde_json::Value =
            serde_json::to_value(backend.state()).expect("state to value");
        if let Some(obj) = val.as_object_mut() {
            obj.remove("last_screenshot");
            if let Some(audio) = obj.get_mut("audio").and_then(|v| v.as_object_mut()) {
                for k in [
                    "ring_volume",
                    "notification_volume",
                    "alarm_volume",
                    "ringer_mode",
                    "live_caption_enabled",
                ] {
                    audio.remove(k);
                }
            }
        }
        let legacy: SystemState = serde_json::from_value(val).expect("legacy audio deserializes");
        assert!((legacy.audio.ring_volume - 0.70).abs() < 1e-5);
        assert!((legacy.audio.notification_volume - 0.65).abs() < 1e-5);
        assert!((legacy.audio.alarm_volume - 0.80).abs() < 1e-5);
        assert_eq!(legacy.audio.ringer_mode, RingerMode::Normal);
        assert!(!legacy.audio.live_caption_enabled);
        assert!(legacy.last_screenshot.is_none());

        for cmd in [
            BridgeCommand::SetRingVolume(0.45),
            BridgeCommand::SetNotificationVolume(0.35),
            BridgeCommand::SetAlarmVolume(0.95),
            BridgeCommand::SetCallVolume(0.55),
            BridgeCommand::SetRingerMode(RingerMode::Silent),
            BridgeCommand::SetLiveCaption(true),
            BridgeCommand::PowerOff,
            BridgeCommand::Reboot,
            BridgeCommand::OpenEmergencyDialer,
            BridgeCommand::ShareScreenshot("/tmp/a.png".to_string()),
            BridgeCommand::EditScreenshot("/tmp/a.png".to_string()),
            BridgeCommand::DeleteScreenshot("/tmp/a.png".to_string()),
        ] {
            let enc = serde_json::to_string(&cmd).expect("encode");
            let dec: BridgeCommand = serde_json::from_str(&enc).expect("decode");
            assert_eq!(dec, cmd);
        }

        backend.send(BridgeCommand::SetRingVolume(1.5));
        assert_eq!(backend.state().audio.ring_volume, 1.0);
        backend.send(BridgeCommand::SetNotificationVolume(0.3));
        assert!((backend.state().audio.notification_volume - 0.3).abs() < 1e-5);
        backend.send(BridgeCommand::SetAlarmVolume(0.9));
        assert!((backend.state().audio.alarm_volume - 0.9).abs() < 1e-5);
        backend.send(BridgeCommand::SetCallVolume(0.4));
        assert!((backend.state().audio.call_volume - 0.4).abs() < 1e-5);
        backend.send(BridgeCommand::SetRingerMode(RingerMode::Silent));
        assert_eq!(backend.state().audio.ringer_mode, RingerMode::Silent);
        backend.send(BridgeCommand::SetLiveCaption(true));
        assert!(backend.state().audio.live_caption_enabled);

        backend.send(BridgeCommand::TakeScreenshot);
        let shot_path = backend
            .state()
            .last_screenshot
            .as_ref()
            .expect("screenshot populated")
            .path
            .clone();
        backend.send(BridgeCommand::DeleteScreenshot(shot_path));
        assert!(backend.state().last_screenshot.is_none());
    }

    #[test]
    fn p5_legacy_display_pro_serde_and_settings_commands() {
        let mut backend = MockBackend::pixel17_settings_reference(true);
        let mut val: serde_json::Value =
            serde_json::to_value(backend.state()).expect("state to value");
        if let Some(dp) = val.get_mut("display_pro").and_then(|v| v.as_object_mut()) {
            dp.remove("adaptive_brightness");
            dp.remove("enhanced_hdr_brightness");
        }
        let legacy: SystemState = serde_json::from_value(val).expect("legacy display_pro");
        assert!(legacy.display_pro.adaptive_brightness);
        assert!(legacy.display_pro.enhanced_hdr_brightness);

        for cmd in [
            BridgeCommand::SetAdaptiveBrightness(false),
            BridgeCommand::SetEnhancedHdrBrightness(false),
        ] {
            let enc = serde_json::to_string(&cmd).expect("encode");
            let dec: BridgeCommand = serde_json::from_str(&enc).expect("decode");
            assert_eq!(dec, cmd);
        }

        backend.send(BridgeCommand::SetAdaptiveBrightness(false));
        backend.send(BridgeCommand::SetEnhancedHdrBrightness(false));
        assert!(!backend.state().display_pro.adaptive_brightness);
        assert!(!backend.state().display_pro.enhanced_hdr_brightness);
    }

    #[test]
    fn xiaomi_touch_ipc_backward_compat_and_gating() {
        let mut backend = MockBackend::new();
        assert!(!backend.state().hw_caps.xiaomi_touch);
        assert!(!backend.state().touch_hw.dt2w);

        // Legacy JSON missing `xiaomi_touch` and `touch_hw` deserializes safely.
        let mut val: serde_json::Value =
            serde_json::to_value(backend.state()).expect("state to value");
        if let Some(obj) = val.as_object_mut() {
            obj.remove("touch_hw");
            if let Some(caps) = obj.get_mut("hw_caps").and_then(|v| v.as_object_mut()) {
                caps.remove("xiaomi_touch");
            }
        }
        let legacy: SystemState = serde_json::from_value(val).expect("legacy touch json");
        assert!(!legacy.hw_caps.xiaomi_touch);
        assert!(!legacy.touch_hw.dt2w);
        assert!(!legacy.touch_hw.st2w);
        assert!(!legacy.touch_hw.sofod);
        assert!(!legacy.touch_hw.htsr);

        // Round-trip commands.
        for cmd in [
            BridgeCommand::SetDt2w(true),
            BridgeCommand::SetSt2w(true),
            BridgeCommand::SetSofod(true),
            BridgeCommand::SetHtsr(true),
        ] {
            let enc = serde_json::to_string(&cmd).expect("encode");
            let dec: BridgeCommand = serde_json::from_str(&enc).expect("decode");
            assert_eq!(dec, cmd);
        }

        // Defensively gated when xiaomi_touch is unavailable.
        backend.send(BridgeCommand::SetDt2w(true));
        backend.send(BridgeCommand::SetHtsr(true));
        assert!(!backend.state().touch_hw.dt2w);
        assert!(!backend.state().touch_hw.htsr);

        // Updates cleanly when xiaomi_touch capability is active.
        backend.state.hw_caps.xiaomi_touch = true;
        backend.send(BridgeCommand::SetDt2w(true));
        backend.send(BridgeCommand::SetSt2w(true));
        backend.send(BridgeCommand::SetSofod(true));
        backend.send(BridgeCommand::SetHtsr(true));
        assert!(backend.state().touch_hw.dt2w);
        assert!(backend.state().touch_hw.st2w);
        assert!(backend.state().touch_hw.sofod);
        assert!(backend.state().touch_hw.htsr);
    }
}
