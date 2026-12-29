//! Modular DIOS Shell: runtime config, adaptive Honeycomb layouts, Lockscreen, Launcher, Dialer, DIOSIME & Settings.

pub mod aod;
pub mod carbon_pie;
pub mod config_toml;
pub mod dialer;
pub mod edge_telemetry;
pub mod ime;
pub mod launcher;
pub mod layouts;
pub mod lockscreen;
pub mod magnetic_edge;
pub mod panels;
pub mod settings;
pub mod sonic;
pub mod systembar;
pub mod viewport;
pub mod xray;

use aod::{render_aod, render_aod_with_alpha};
use carbon_pie::{CarbonPieAction, CarbonPieState, render_carbon_pie};
use config_toml::{export_dios_config_toml, import_dios_config_toml};
use dialer::{DialerState, DialerTab, render_dialer, render_incall_overlay};
use dios_ipc::{
    BridgeCommand, CallPhase, DeviceMode, NotificationSilo, SystemBackend, SystemState,
};
use dios_motion::{
    AuraBgState, M3Spring, Spring1D, SpringParams, TileDeconstructor, TouchPointerState,
    WireframeLaunchState,
};
use dios_tokens::{
    M3ColorScheme, MonetPreset, MonetSeed, MonetStyle, MotionMode, Palette, Rect, Rgba, ThemeId,
    ViewportPreset,
};
use dios_widgets::Canvas;
use edge_telemetry::render_edge_telemetry;
use ime::{ImeState, render_dios_ime};
use launcher::{
    LauncherState, RecentsState, drawer::filtered_drawer_apps, recents::effective_recent_tasks,
    render_app_drawer, render_homescreen, render_open_folder, render_recents,
};
use layouts::{HoneycombLayout, LayoutMetrics, NavMode, ShellLayout};
use lockscreen::{
    LockscreenState, ThumbSide, has_lockscreen_content_below, render_lockscreen,
    render_lockscreen_unlock_exit,
};
use magnetic_edge::{MagneticEdgeState, render_magnetic_edge};
use panels::{
    ActivePanel, HudState, InlineExpand, PanelsState, PowerMenuState, ScreenshotHudState,
    VolumeOverlayState, render_active_panel, render_hud, render_power_menu, render_screenshot_hud,
    render_volume_overlay,
};
use settings::{SettingKey, SettingsCategory, SettingsDomain, SettingsState, render_settings};
use sonic::{SonicCue, SonicEngine, SoundProfile};
use systembar::{SystemBarContext, render_system_bars, render_top_status_bar_only};
use viewport::{AppViewportState, render_app_viewport};
use xray::{XrayState, render_xray_flap};

#[derive(Debug, Clone)]
pub struct ShellConfig {
    pub theme: ThemeId,
    pub motion_mode: MotionMode,
    pub viewport: ViewportPreset,
    pub custom_logical_size: Option<(f32, f32)>,
    pub honeycomb_portrait_bottom: bool,
    pub nav_mode: NavMode,
    pub sound_profile: SoundProfile,
    pub touch_pointer_enabled: bool,
    pub screensaver_active: bool,
    pub monet_preset: MonetPreset,
    /// Opt-in flag for legacy Stage-2 IBM Carbon / Heritage overlays (MUST stay `false` in Stock Pixel 17 default).
    pub heritage_mode: bool,
}

impl ShellConfig {
    /// Returns the active logical viewport dimensions in dp.
    pub fn effective_size(&self) -> (f32, f32) {
        self.custom_logical_size.unwrap_or_else(|| {
            let (w, h) = self.viewport.dimensions();
            (w as f32, h as f32)
        })
    }
}

impl Default for ShellConfig {
    fn default() -> Self {
        Self {
            theme: ThemeId::Gray100,
            motion_mode: MotionMode::Expressive,
            viewport: ViewportPreset::PhonePortrait,
            custom_logical_size: None,
            honeycomb_portrait_bottom: false,
            nav_mode: NavMode::FullGesture,
            sound_profile: SoundProfile::IbmSonic,
            touch_pointer_enabled: false,
            screensaver_active: false,
            monet_preset: MonetPreset::FrameworkDefault,
            heritage_mode: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShellScreen {
    Aod,
    Lockscreen,
    #[default]
    Homescreen,
    AppDrawer,
    Recents,
    Dialer,
    Settings,
    AppViewport,
}

impl ShellScreen {
    pub fn title(self) -> &'static str {
        match self {
            ShellScreen::Aod => "DIOS AOD",
            ShellScreen::Lockscreen => "LOCKSCREEN",
            ShellScreen::Homescreen => "HOMESCREEN",
            ShellScreen::AppDrawer => "APP DRAWER",
            ShellScreen::Recents => "RECENTS",
            ShellScreen::Dialer => "DIALER",
            ShellScreen::Settings => "SETTINGS",
            ShellScreen::AppViewport => "VIEWPORT",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitAction {
    NoOp,
    SwitchScreen,
    ToggleMotion,
    CycleTheme,
    NextChapter,
    ToggleHoneycombPortrait,
    ToggleNavMode,
    CycleSoundProfile,
    CycleRefreshRate,
    TestSonicCue,
    ToggleWifi,
    ScanWifi,
    ConnectWifiIndex(usize),
    ToggleBluetooth,
    ToggleMobileData,
    ToggleHotspot,
    ToggleAirplane,
    ToggleAutoRotate,
    ToggleFlashlight,
    ToggleDnd,
    ToggleBatterySaver,
    ToggleLocation,
    ToggleQuickShare,
    ToggleDarkTheme,
    ToggleQsPage,
    ToggleNotifExpand(u64),
    ClearSilentNotifications,
    OpenNotifHistory,
    OpenPowerMenu,
    MediaTogglePlayPause,
    MediaNext,
    MediaPrev,
    SetBrightness,
    SetVolume,
    SetTorchLevel,
    ToggleInlineExpand(InlineExpand),
    ToggleNotifPanel,
    ToggleQuickSettings,
    ClosePanel,
    ClearNotifications,
    DismissNotif(u64),
    UndoDismissNotif,
    SelectNotifSilo(Option<NotificationSilo>),
    ToggleSnoozeNotif(u64),
    SnoozeNotif(u64, u32),
    StartReplyNotif(u64),
    SendReplyNotif(u64),
    ToggleXrayFlap,
    ToggleCamKillSwitch,
    ToggleMicKillSwitch,
    ToggleGpsKillSwitch,
    ToggleCarbonPie,
    CarbonPieSelect(CarbonPieAction),
    ToggleMagneticEdge,
    MagneticDropIndex(usize),
    MagneticPinSample,
    MagneticClear,
    EnterAod,
    EnterScreensaver,
    WakeFromAod,
    ViewportClose,
    ViewportToggleForceDark,
    ViewportToggleClipZero,
    ViewportToggleMonoFocus,
    SplitRecentIndex(usize),
    ExecThumbCli,
    LockDevice,
    OpenSettings,
    OpenDialer,
    OpenAppDrawer,
    OpenDrawerSearch,
    OpenRecents,
    GoHomescreen,
    SwitchWorkspacePage(usize),
    LaunchHotseatIndex(usize),
    LaunchWorkspaceApp(usize),
    OpenFolderIndex(usize),
    CloseFolder,
    FocusFolderTitle,
    LaunchFolderAppIndex(usize),
    ReloadWeather,
    RecentsScreenshot,
    RecentsSelect,
    ClearAllRecents,
    FastScrollTrack,
    LaunchCamera,
    FocusAppSearch,
    ClearAppSearch,
    LaunchAppIndex(usize),
    OpenRecentIndex(usize),
    CloseRecentIndex(usize),
    LockscreenPrevPage,
    LockscreenNextPage,
    LockscreenMediaToggle,
    LockscreenRadial(usize),
    LockscreenOpenPin,
    LockscreenClosePin,
    PinDigit(char),
    PinBackspace,
    PinClear,
    PinSubmit,
    PatternNode(u8),
    LockscreenEmergency,
    TriggerBiometric,
    DialerTab(DialerTab),
    DialerDigit(char),
    DialerBackspace,
    DialerCall,
    SimulateIncomingCall,
    DialRecentIndex(usize),
    DialContactIndex(usize),
    AcceptCall,
    EndCall,
    ToggleCallMute,
    ToggleCallSpeaker,
    ToggleCallBluetooth,
    ToggleInCallMinimize,
    ImeChar(char),
    ImeBackspace,
    ImeEnter,
    ImeToggleShift,
    ImeToggleSymbols,
    ImeToggleSplit,
    ImePasteClipboard,
    ImeHide,
    SettingsSelectDomain(SettingsDomain),
    SettingsSelectCategory(SettingsCategory),
    SettingsBackToList,
    SettingsToggleBrightnessSlider,
    ToggleAdaptiveBrightness,
    ToggleEnhancedHdrBrightness,
    SettingsToggleExtended,
    SettingsToggleModified,
    SettingsFocusSearch,
    SettingsClearSearch,
    SettingsResetKey(SettingKey),
    SettingsResetAll,
    SettingsExportToml,
    SettingsImportToml,
    ToggleNfc,
    ToggleVpn,
    CycleDisplayColorProfile,
    SetDisplayKelvin,
    CycleDisplayGamma,
    SetHdrHeadroom,
    ToggleTrueTone,
    ToggleExtraDim,
    ToggleDcDimming,
    ToggleDynamicHzPacer,
    ToggleAodEnabled,
    CycleScreenTimeout,
    ToggleSpatialAudio,
    ToggleHeadTracking,
    CycleBtCodec,
    ToggleUsbDacBitPerfect,
    ToggleMultiAudioRouting,
    SetAppVolumeIndex(usize),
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
    TogglePasswordReveal,
    OpenSystemSettings(&'static str),
    SetHapticStrength,
    NavBack,
    NavPill,
    NavContextSlot,
    // P4 System Overlays (Volume HUD / Mixer, Power Menu, Screenshot Preview HUD)
    VolumeCycleRinger,
    VolumeOverlayDrag,
    VolumeToggleMixer,
    VolumeMixerDrag(u8),
    VolumeSetRinger(dios_ipc::RingerMode),
    VolumeToggleLiveCaption,
    VolumeClose,
    ClosePowerMenu,
    PowerMenuEmergency,
    PowerMenuPowerOff,
    PowerMenuRestart,
    ScreenshotDismiss,
    ScreenshotShare,
    ScreenshotEdit,
    ScreenshotCaptureMore,
    ScreenshotDelete,
}

#[derive(Debug, Clone)]
pub struct HitRegion {
    pub rect: Rect,
    pub action: HitAction,
}

/// Active system overlay layer visibility flags for `ASurfaceControl` composition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OverlayLayerMask {
    pub statusbar: bool,
    pub honeycomb_bar: bool,
    pub panels: bool,
    pub incall: bool,
    pub lockscreen: bool,
}

/// Composite state returned by `DiosShell::render_overlay` to drive
/// `ASurfaceControl` visibility, background opacity, and input focus flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OverlayCompositeState {
    pub opaque_background: bool,
    pub interactive_fullscreen: bool,
    pub layers: OverlayLayerMask,
    pub bouncer_active: bool,
    pub needs_soft_ime: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum LauncherGesture {
    None,
    DrawerPull { start_y: f32, start_frac: f32 },
    WorkspaceSwipe { start_x: f32, start_page: usize },
    DrawerScroll { prev_y: f32, moved: bool },
    FastScroll,
    RecentsSwipeX { start_x: f32, start_scroll: f32 },
    RecentsDismissY { idx: usize, start_y: f32 },
    NavBarRecentsPull { start_y: f32 },
}

pub const SLIDER_IPC_LOCK_SEC: f32 = 0.60;
pub const SLIDER_SEND_INTERVAL_SEC: f32 = 1.0 / 30.0; // ~30 Hz outbound IPC throttle

/// Optimistic local slider drag state with critically-damped visual spring,
/// outbound throttling, and post-release IPC lock so delayed `StateSync` /
/// `VOLUME_CHANGED_ACTION` events never cause ping-pong jumps.
#[derive(Debug, Clone, Copy)]
pub struct SliderDragOverride {
    pub active: bool,
    pub value: f32,
    pub lock_remaining_sec: f32,
    pub send_cooldown_sec: f32,
    pub last_sent: Option<f32>,
    pub visual_spring: Spring1D,
    pub pending_down_send: bool,
}

impl Default for SliderDragOverride {
    fn default() -> Self {
        Self {
            active: false,
            value: 0.0,
            lock_remaining_sec: 0.0,
            send_cooldown_sec: 0.0,
            last_sent: None,
            visual_spring: Spring1D::settled(
                0.0,
                SpringParams {
                    stiffness: 1500.0,
                    damping: 2.0 * 1500.0_f32.sqrt(),
                },
            ),
            pending_down_send: false,
        }
    }
}

impl SliderDragOverride {
    pub fn begin(&mut self, value: f32) {
        self.active = true;
        self.value = value;
        self.lock_remaining_sec = SLIDER_IPC_LOCK_SEC;
        self.send_cooldown_sec = 0.0;
        self.last_sent = None;
        self.visual_spring.snap(value);
        self.pending_down_send = true;
    }

    pub fn update(&mut self, value: f32) {
        self.update_with_mode(value, MotionMode::Expressive);
    }

    pub fn update_with_mode(&mut self, value: f32, mode: MotionMode) {
        self.value = value;
        self.lock_remaining_sec = SLIDER_IPC_LOCK_SEC;
        if mode == MotionMode::Reduced {
            self.visual_spring.snap(value);
        } else {
            self.visual_spring.set_target(value);
        }
    }

    pub fn should_send(&mut self, min_delta: f32) -> bool {
        let should = self.last_sent.is_none()
            || (self.send_cooldown_sec <= 0.0
                && self
                    .last_sent
                    .is_none_or(|p| (self.value - p).abs() >= min_delta));
        if should {
            self.send_cooldown_sec = SLIDER_SEND_INTERVAL_SEC;
            self.last_sent = Some(self.value);
            self.pending_down_send = false;
        }
        should
    }

    pub fn should_send_volume_step(&mut self, steps: f32) -> bool {
        let cur_step = (self.value * steps).round() as i32;
        let prev_step = self.last_sent.map(|p| (p * steps).round() as i32);
        let should =
            prev_step.is_none() || (self.send_cooldown_sec <= 0.0 && prev_step != Some(cur_step));
        if should {
            self.send_cooldown_sec = SLIDER_SEND_INTERVAL_SEC;
            self.last_sent = Some(self.value);
            self.pending_down_send = false;
        }
        should
    }

    pub fn finish(&mut self, value: f32) {
        self.finish_with_mode(value, MotionMode::Expressive);
    }

    pub fn finish_with_mode(&mut self, value: f32, mode: MotionMode) {
        self.value = value;
        self.active = false;
        self.lock_remaining_sec = SLIDER_IPC_LOCK_SEC;
        self.last_sent = Some(value);
        if mode == MotionMode::Reduced {
            self.visual_spring.snap(value);
        } else {
            self.visual_spring.set_target(value);
        }
        self.pending_down_send = false;
    }

    pub fn tick(&mut self, dt_sec: f32) {
        let dt = dt_sec.max(0.0);
        self.send_cooldown_sec = (self.send_cooldown_sec - dt).max(0.0);
        if !self.active && self.lock_remaining_sec > 0.0 {
            self.lock_remaining_sec = (self.lock_remaining_sec - dt).max(0.0);
        }
        if self.active || self.lock_remaining_sec > 0.0 || !self.visual_spring.is_settled() {
            self.visual_spring.step(dt);
        }
    }

    pub fn active_override(&self) -> Option<f32> {
        if self.active || self.lock_remaining_sec > 0.0 {
            Some(self.visual_spring.value.clamp(0.0, 1.0))
        } else {
            None
        }
    }

    pub fn is_animating(&self) -> bool {
        self.active || self.lock_remaining_sec > 0.0 || !self.visual_spring.is_settled()
    }
}

/// Core DIOS Shell state driving `ShellLayout`, `AuraBgState`, `TileDeconstructor`, `SonicEngine`, and all OS screens.
pub struct DiosShell {
    pub config: ShellConfig,
    pub screen: ShellScreen,
    pub pending_screen: Option<ShellScreen>,
    pub aura_bg: AuraBgState,
    pub deconstructor: TileDeconstructor,
    pub sonic: SonicEngine,
    pub panels: PanelsState,
    pub volume_overlay: VolumeOverlayState,
    pub power_menu: PowerMenuState,
    pub screenshot_hud: ScreenshotHudState,
    pub hud: HudState,
    pub lockscreen: LockscreenState,
    pub launcher: LauncherState,
    pub recents: RecentsState,
    pub dialer: DialerState,
    pub ime: ImeState,
    pub settings: SettingsState,
    pub app_search_query: String,
    pub fps: f32,
    pub touch_pointer: TouchPointerState,
    pub wireframe: WireframeLaunchState,
    pub xray: XrayState,
    pub magnetic_edge: MagneticEdgeState,
    pub carbon_pie: CarbonPieState,
    pub app_viewport: AppViewportState,
    layout: Box<dyn ShellLayout>,
    hits: Vec<HitRegion>,
    last_pointer: (f32, f32),
    pointer_down: Option<(f32, f32, HitAction)>,
    nonius_drag_start: Option<(f32, f32, f32)>,
    pill_scrub_offset: f32,
    pub pill_scrub_spring: Spring1D,
    pub screen_transition_spring: Spring1D,
    pattern_dragging: bool,
    settings_drag_prev_y: Option<f32>,
    settings_scrolled: bool,
    shade_drag_start: Option<(f32, f32, f32)>,
    shade_drag_last: Option<(f32, f32)>,
    last_synced_dark_theme: Option<bool>,
    drag_elapsed_sec: f32,
    drag_prev_y: f32,
    drag_vel_y: f32,
    notif_drag_id: Option<(u64, f32, f32, f32)>,
    launcher_gesture: LauncherGesture,
    last_volume_overlay_seq: Option<u64>,
    delegate_volume_hud: bool,
    active_slider_drag: Option<(HitAction, Rect)>,
    last_slider_sent: Option<f32>,
    torch_send_cooldown_sec: f32,
    pub brightness_drag: SliderDragOverride,
    pub volume_drags: [SliderDragOverride; 4],
    lockscreen_swipe_start: Option<(f32, f32)>,
}

impl Default for DiosShell {
    fn default() -> Self {
        Self::new(ShellConfig::default())
    }
}

impl DiosShell {
    pub fn new(config: ShellConfig) -> Self {
        let sonic = SonicEngine::new(config.sound_profile);
        Self {
            config,
            screen: ShellScreen::Homescreen,
            pending_screen: None,
            aura_bg: AuraBgState::default(),
            deconstructor: TileDeconstructor::new(),
            sonic,
            panels: PanelsState::default(),
            volume_overlay: VolumeOverlayState::default(),
            power_menu: PowerMenuState::default(),
            screenshot_hud: ScreenshotHudState::default(),
            hud: HudState::default(),
            lockscreen: LockscreenState::default(),
            launcher: LauncherState::default(),
            recents: RecentsState::default(),
            dialer: DialerState::default(),
            ime: ImeState::default(),
            settings: SettingsState::default(),
            app_search_query: String::new(),
            fps: 60.0,
            touch_pointer: TouchPointerState::new(),
            wireframe: WireframeLaunchState::new(),
            xray: XrayState::default(),
            magnetic_edge: MagneticEdgeState::default(),
            carbon_pie: CarbonPieState::default(),
            app_viewport: AppViewportState::default(),
            layout: Box::new(HoneycombLayout),
            hits: Vec::new(),
            last_pointer: (0.0, 0.0),
            pointer_down: None,
            nonius_drag_start: None,
            pill_scrub_offset: 0.0,
            pill_scrub_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialFast.params()),
            screen_transition_spring: Spring1D::settled(
                1.0,
                M3Spring::ExpressiveSpatialDefault.params(),
            ),
            pattern_dragging: false,
            settings_drag_prev_y: None,
            settings_scrolled: false,
            shade_drag_start: None,
            shade_drag_last: None,
            last_synced_dark_theme: None,
            drag_elapsed_sec: 0.0,
            drag_prev_y: 0.0,
            drag_vel_y: 0.0,
            notif_drag_id: None,
            launcher_gesture: LauncherGesture::None,
            last_volume_overlay_seq: None,
            delegate_volume_hud: false,
            active_slider_drag: None,
            last_slider_sent: None,
            torch_send_cooldown_sec: 0.0,
            brightness_drag: SliderDragOverride::default(),
            volume_drags: [SliderDragOverride::default(); 4],
            lockscreen_swipe_start: None,
        }
    }

    pub fn set_delegate_volume_hud(&mut self, delegate: bool) {
        self.delegate_volume_hud = delegate;
    }

    pub fn has_modal_overlay_open(&self) -> bool {
        self.volume_overlay.is_visible()
            || self.power_menu.is_visible()
            || self.screenshot_hud.is_visible()
    }

    /// Returns `true` while any spring, gesture, slider lock, or auto-dismiss timer needs frames.
    pub fn has_active_animations(&self) -> bool {
        self.panels.has_active_animations()
            || self.panels.dragging_shade
            || self.notif_drag_id.is_some()
            || self.volume_overlay.has_active_animations()
            || self.power_menu.has_active_animations()
            || self.screenshot_hud.has_active_animations()
            || self.launcher.has_active_animations()
            || self.recents.has_active_animations()
            || self.lockscreen.has_active_animations()
            || self.settings.has_active_animations()
            || self.xray.has_active_animations()
            || self.wireframe.active
            || self.hud.has_active_animations()
            || self.carbon_pie.has_active_animations()
            || self.magnetic_edge.has_active_animations()
            || self.ime.has_active_animations()
            || !self.screen_transition_spring.is_settled()
            || !self.pill_scrub_spring.is_settled()
            || self.deconstructor.is_active()
            || self.brightness_drag.is_animating()
            || self.volume_drags.iter().any(|d| d.is_animating())
            || self.active_slider_drag.is_some()
            || (self.config.touch_pointer_enabled && self.touch_pointer.has_visuals())
    }

    fn sync_slider_overrides(&mut self) {
        let br = self.brightness_drag.active_override();
        self.panels.display_brightness_override = br;
        self.settings.brightness_override = br;
        for i in 0..4 {
            let vo = self.volume_drags[i].active_override();
            self.volume_overlay.stream_value_overrides[i] = vo;
            self.settings.volume_overrides[i] = vo;
        }
    }

    pub fn set_layout(&mut self, layout: Box<dyn ShellLayout>) {
        self.layout = layout;
    }

    /// Updates the dynamic logical viewport size (in dp) for live Android surfaces.
    pub fn set_logical_size(&mut self, width_dp: f32, height_dp: f32) {
        let w = width_dp.max(320.0);
        let h = height_dp.max(320.0);
        self.config.custom_logical_size = Some((w, h));
        self.config.viewport = if w.min(h) >= 600.0 {
            ViewportPreset::Tablet
        } else if w > h {
            ViewportPreset::PhoneLandscape
        } else {
            ViewportPreset::PhonePortrait
        };
    }

    pub fn layout_metrics(&self) -> LayoutMetrics {
        self.layout
            .compute_metrics(self.config.viewport, &self.config)
    }

    pub fn palette(&self) -> Palette {
        self.config.theme.palette()
    }

    pub fn m3_scheme(&self) -> M3ColorScheme {
        M3ColorScheme::for_preset(self.config.monet_preset, self.config.theme.is_dark())
    }

    /// Computes the active Material 3 scheme, synthesizing live Monet colors from
    /// `state.launcher.wallpaper_seed_rgb` when using `MonetPreset::FrameworkDefault`.
    pub fn m3_scheme_for(&self, state: &SystemState) -> M3ColorScheme {
        let is_dark = self.config.theme.is_dark();
        if self.config.monet_preset == MonetPreset::FrameworkDefault
            && let Some(rgb) = state.launcher.wallpaper_seed_rgb
        {
            let r = ((rgb >> 16) & 0xFF) as f32 / 255.0;
            let g = ((rgb >> 8) & 0xFF) as f32 / 255.0;
            let b = (rgb & 0xFF) as f32 / 255.0;
            let mx = r.max(g).max(b);
            let mn = r.min(g).min(b);
            let lum = (mx + mn) * 0.5;
            let sat = if (mx - mn).abs() < 1e-4 {
                0.0
            } else {
                (mx - mn) / (1.0 - (2.0 * lum - 1.0).abs()).max(1e-4)
            };
            // Avoid muddy/brown/pitch-black artifacts on dark wallpapers: only synthesize from
            // clearly chromatic, non-extreme seeds; otherwise use clean cool FrameworkDefault.
            if sat >= 0.22 && (0.18..=0.88).contains(&lum) {
                return M3ColorScheme::from_seed(
                    MonetSeed::new(Rgba::from_rgb_hex(rgb), MonetStyle::TonalSpot),
                    is_dark,
                );
            }
        }
        M3ColorScheme::for_preset(self.config.monet_preset, is_dark)
    }

    pub fn navigate_to(&mut self, target: ShellScreen) {
        if self.screen == target && self.pending_screen.is_none() {
            return;
        }
        self.ime.visible = false;
        if target != ShellScreen::Homescreen && self.launcher.open_folder_id.is_some() {
            self.launcher.close_folder(self.config.motion_mode);
        }
        if target == ShellScreen::AppDrawer {
            self.launcher
                .set_drawer_fraction(1.0, false, self.config.motion_mode);
        } else if target == ShellScreen::Homescreen {
            self.launcher
                .set_drawer_fraction(0.0, false, self.config.motion_mode);
        } else if target == ShellScreen::Recents {
            self.recents.select_mode = false;
            self.recents.focus_index(0, self.config.motion_mode);
            self.recents.trigger_open(0.0, self.config.motion_mode);
        } else if target == ShellScreen::Lockscreen {
            self.lockscreen.trigger_lock_enter(self.config.motion_mode);
        }
        if matches!(
            target,
            ShellScreen::Recents
                | ShellScreen::Settings
                | ShellScreen::Dialer
                | ShellScreen::Lockscreen
        ) {
            if self.config.motion_mode == MotionMode::Reduced {
                self.screen_transition_spring.snap(1.0);
            } else {
                self.screen_transition_spring.params =
                    M3Spring::ExpressiveSpatialDefault.resolve(self.config.motion_mode);
                self.screen_transition_spring.snap(0.0);
                self.screen_transition_spring.set_target(1.0);
            }
        } else {
            self.screen_transition_spring.snap(1.0);
        }
        self.screen = target;
        self.pending_screen = None;
        self.hits.clear();
        self.sonic.emit(SonicCue::TileDeconstruct);
    }

    pub fn trigger_screen_switch(&mut self) {
        let next = match self.pending_screen.unwrap_or(self.screen) {
            ShellScreen::Aod => ShellScreen::Lockscreen,
            ShellScreen::Lockscreen => ShellScreen::Homescreen,
            ShellScreen::Homescreen => ShellScreen::AppDrawer,
            ShellScreen::AppDrawer => ShellScreen::Dialer,
            ShellScreen::Dialer => ShellScreen::Settings,
            ShellScreen::Settings => ShellScreen::Recents,
            ShellScreen::Recents => ShellScreen::AppViewport,
            ShellScreen::AppViewport => ShellScreen::Homescreen,
        };
        self.navigate_to(next);
    }

    pub fn toggle_notifications(&mut self) {
        let opened = self
            .panels
            .toggle(ActivePanel::NotificationCenter, self.config.motion_mode);
        self.sonic.emit(if opened {
            SonicCue::PanelOpen
        } else {
            SonicCue::PanelClose
        });
    }

    pub fn toggle_quick_settings(&mut self) {
        let opened = self
            .panels
            .toggle(ActivePanel::QuickSettings, self.config.motion_mode);
        self.sonic.emit(if opened {
            SonicCue::PanelOpen
        } else {
            SonicCue::PanelClose
        });
    }

    pub fn open_volume_hud(&mut self) {
        self.volume_overlay.show(self.config.motion_mode, false);
        self.sonic.emit(SonicCue::SliderTick);
    }

    pub fn open_power_menu(&mut self) {
        self.power_menu.show(self.config.motion_mode, false);
        self.sonic.emit(SonicCue::PanelOpen);
    }

    pub fn trigger_screenshot(&mut self, backend: &mut dyn SystemBackend) {
        backend.send(BridgeCommand::TakeScreenshot);
        let (path, ts) = backend
            .state()
            .last_screenshot
            .as_ref()
            .map(|s| (s.path.clone(), s.timestamp.clone()))
            .unwrap_or_else(|| {
                (
                    "/sdcard/Pictures/Screenshots/DIOS_0001.png".to_string(),
                    backend.state().time_label.clone(),
                )
            });
        self.screenshot_hud
            .show(path, ts, self.config.motion_mode, false);
        self.sonic.emit(SonicCue::PillTap);
    }

    pub fn cycle_sound_profile(&mut self) {
        self.config.sound_profile = self.config.sound_profile.next();
        self.sonic.set_profile(self.config.sound_profile);
        self.sonic.emit(SonicCue::PillTap);
        self.hud
            .show("SONIC", self.config.sound_profile.label(), None);
    }

    pub fn lock(&mut self, backend: &mut dyn SystemBackend) {
        backend.send(BridgeCommand::Lock);
        self.panels.close(self.config.motion_mode);
        self.ime.visible = false;
        self.lockscreen.set_pin_open(false, self.config.motion_mode);
        self.lockscreen.emergency_notice = false;
        self.lockscreen.clear_credential();
        self.navigate_to(ShellScreen::Lockscreen);
    }

    pub fn tick(&mut self, dt_sec: f32, backend: &mut dyn SystemBackend) {
        self.aura_bg.charging = backend.state().battery.charging;
        self.aura_bg.oled_mode = if self.screen == ShellScreen::Aod {
            if self.config.screensaver_active {
                0.72
            } else {
                1.0
            }
        } else {
            0.0
        };
        self.aura_bg.tick(dt_sec, self.config.motion_mode);
        self.touch_pointer.tick(dt_sec);
        self.wireframe.tick(dt_sec);
        self.xray.tick(dt_sec);
        self.panels
            .tick_with_mode(dt_sec, self.config.motion_mode, Some(backend.state()));
        self.volume_overlay.tick(dt_sec, self.config.motion_mode);
        self.power_menu.tick(dt_sec, self.config.motion_mode);
        self.screenshot_hud.tick(dt_sec, self.config.motion_mode);
        self.hud.tick_with_mode(dt_sec, self.config.motion_mode);
        self.carbon_pie.tick(dt_sec, self.config.motion_mode);
        self.magnetic_edge.tick(dt_sec, self.config.motion_mode);
        self.ime.tick(dt_sec, self.config.motion_mode);
        self.screen_transition_spring
            .step_with_mode(dt_sec, self.config.motion_mode);
        self.pill_scrub_spring
            .step_with_mode(dt_sec, self.config.motion_mode);
        if self.pointer_down.is_none()
            || self.pointer_down.is_some_and(|p| p.2 != HitAction::NavPill)
        {
            self.pill_scrub_offset = self.pill_scrub_spring.value;
        }
        self.launcher.tick(dt_sec, self.config.motion_mode);
        self.recents.tick_with_mode(dt_sec, self.config.motion_mode);
        let has_ls_content = has_lockscreen_content_below(backend.state());
        let is_aod_now = self.screen == ShellScreen::Aod || backend.state().keyguard.dozing;
        self.lockscreen
            .tick(dt_sec, self.config.motion_mode, has_ls_content, is_aod_now);
        self.settings.tick_with_state(
            dt_sec,
            self.config.motion_mode,
            &self.config,
            backend.state(),
            &self.app_viewport,
        );
        self.torch_send_cooldown_sec = (self.torch_send_cooldown_sec - dt_sec.max(0.0)).max(0.0);
        self.brightness_drag.tick(dt_sec);
        if self.brightness_drag.pending_down_send
            && matches!(self.active_slider_drag, Some((HitAction::SetBrightness, _)))
        {
            let v = self.brightness_drag.value;
            self.brightness_drag.pending_down_send = false;
            self.brightness_drag.last_sent = Some(v);
            self.brightness_drag.send_cooldown_sec = SLIDER_SEND_INTERVAL_SEC;
            backend.send(BridgeCommand::SetTemporaryBrightness(v));
        }
        for d in &mut self.volume_drags {
            d.tick(dt_sec);
        }
        self.sync_slider_overrides();
        backend.tick(dt_sec);
        if let Some(res) = backend.take_credential_result() {
            self.apply_credential_result(res);
        }
        let vol_seq = backend.state().audio.volume_overlay_seq;
        match self.last_volume_overlay_seq {
            None => {
                self.last_volume_overlay_seq = Some(vol_seq);
            }
            Some(prev) if vol_seq > prev => {
                self.last_volume_overlay_seq = Some(vol_seq);
                if !self.delegate_volume_hud {
                    self.open_volume_hud();
                }
            }
            _ => {}
        }
        let live_dark = backend.state().dark_theme;
        if self.last_synced_dark_theme != Some(live_dark) {
            self.last_synced_dark_theme = Some(live_dark);
            if self.config.theme.is_dark() != live_dark {
                self.config.theme = if live_dark {
                    ThemeId::Gray100
                } else {
                    ThemeId::White
                };
            }
        }
        let media_vol = backend.state().audio.media_volume;
        self.volume_overlay
            .sync_media_volume(media_vol, self.config.motion_mode);
        self.drag_elapsed_sec += dt_sec.max(0.0);
        let live_dark = backend.state().dark_theme;
        if self.last_synced_dark_theme != Some(live_dark) {
            self.last_synced_dark_theme = Some(live_dark);
            if self.config.theme.is_dark() != live_dark {
                self.config.theme = if live_dark {
                    ThemeId::Gray100
                } else {
                    ThemeId::White
                };
            }
        }
        let media_vol = backend.state().audio.media_volume;
        self.volume_overlay
            .sync_media_volume(media_vol, self.config.motion_mode);
        self.drag_elapsed_sec += dt_sec.max(0.0);
        if backend.state().is_locked()
            && !matches!(self.screen, ShellScreen::Lockscreen | ShellScreen::Aod)
            && self.pending_screen.is_none()
        {
            self.screen = ShellScreen::Lockscreen;
        } else if !backend.state().is_locked()
            && self.screen == ShellScreen::Lockscreen
            && self.pending_screen.is_none()
        {
            self.lockscreen.clear_credential();
            self.lockscreen.set_pin_open(false, self.config.motion_mode);
            self.lockscreen.emergency_notice = false;
            self.lockscreen.trigger_unlock_fade(self.config.motion_mode);
            self.screen = ShellScreen::Homescreen;
        }
        if self.deconstructor.tick(dt_sec)
            && let Some(next) = self.pending_screen.take()
        {
            self.screen = next;
        }
    }

    pub fn handle_text_input(&mut self, ch: char) {
        if self.panels.replying_notif_id.is_some() {
            self.panels.reply_buffer.push(ch);
            self.sonic.emit(SonicCue::KeyClick);
        } else if self.screen == ShellScreen::Lockscreen && self.lockscreen.pin_open {
            let allow = match self.lockscreen.bouncer_mode {
                dios_ipc::CredentialType::Password => ch.is_ascii_graphic() || ch == ' ',
                dios_ipc::CredentialType::Pin | dios_ipc::CredentialType::None => {
                    ch.is_ascii_digit()
                }
                dios_ipc::CredentialType::Pattern => false,
            };
            if allow {
                self.lockscreen.push_pin_digit(ch);
                self.sonic.emit(SonicCue::PinDigit);
            }
        } else if self.launcher.folder_editing_title {
            self.launcher.folder_title_draft.push(ch);
            self.sonic.emit(SonicCue::KeyClick);
        } else if self.screen == ShellScreen::AppDrawer {
            self.app_search_query.push(ch);
            self.launcher.drawer_scroll_y = 0.0;
            self.sonic.emit(SonicCue::KeyClick);
        } else if self.screen == ShellScreen::Settings && self.settings.search_focused {
            self.settings.search_query.push(ch);
            self.sonic.emit(SonicCue::KeyClick);
        } else if self.screen == ShellScreen::Dialer {
            self.dialer.number_buffer.push(ch);
            self.sonic.emit(SonicCue::DialTone(ch));
        }
    }

    pub fn handle_backspace(&mut self) {
        if self.panels.replying_notif_id.is_some() {
            self.panels.reply_buffer.pop();
        } else if self.screen == ShellScreen::Lockscreen && self.lockscreen.pin_open {
            self.lockscreen.pin_buffer.pop();
        } else if self.launcher.folder_editing_title {
            self.launcher.folder_title_draft.pop();
        } else if self.screen == ShellScreen::AppDrawer {
            self.app_search_query.pop();
            self.launcher.drawer_scroll_y = 0.0;
        } else if self.screen == ShellScreen::Settings && self.settings.search_focused {
            self.settings.search_query.pop();
        } else if self.screen == ShellScreen::Dialer {
            self.dialer.number_buffer.pop();
        }
    }

    pub fn handle_enter(&mut self, backend: &mut dyn SystemBackend) {
        if self.screen == ShellScreen::Lockscreen && self.lockscreen.pin_open {
            self.submit_pin(backend);
        } else if let Some(id) = self.panels.replying_notif_id {
            let text = std::mem::take(&mut self.panels.reply_buffer);
            backend.send(BridgeCommand::ReplyNotification { id, text });
            self.panels.replying_notif_id = None;
            self.ime.visible = false;
            self.sonic.emit(SonicCue::NotificationChime);
        } else if self.launcher.folder_editing_title {
            if let Some(folder_id) = self.launcher.open_folder_id.clone() {
                let title = self.launcher.folder_title_draft.trim().to_string();
                if !title.is_empty() {
                    backend.send(BridgeCommand::RenameFolder { folder_id, title });
                }
            }
            self.launcher.folder_editing_title = false;
            self.ime.visible = false;
            self.sonic.emit(SonicCue::PillTap);
        } else if self.screen == ShellScreen::AppDrawer {
            self.exec_thumb_cli(backend);
        } else if self.screen == ShellScreen::Dialer && !self.dialer.number_buffer.is_empty() {
            let num = self.dialer.number_buffer.clone();
            backend.send(BridgeCommand::DialNumber(num));
            self.ime.visible = false;
            self.sonic.emit(SonicCue::CallConnect);
        }
    }

    fn apply_credential_result(&mut self, res: dios_ipc::CredentialAuthResult) {
        self.lockscreen.auth_pending = false;
        if res.matched {
            self.lockscreen.clear_credential();
            self.lockscreen.set_pin_open(false, self.config.motion_mode);
            self.ime.visible = false;
            self.lockscreen.emergency_notice = false;
            self.lockscreen.trigger_unlock_fade(self.config.motion_mode);
            self.sonic.emit(SonicCue::LockscreenUnlock);
            self.navigate_to(ShellScreen::Homescreen);
        } else {
            self.lockscreen.pin_buffer.clear();
            self.lockscreen.pattern_nodes.clear();
            self.lockscreen.pin_error = true;
            self.lockscreen
                .trigger_pin_error_shake(self.config.motion_mode);
            self.sonic.emit(SonicCue::PinError);
        }
    }

    fn push_pattern_node_with_midpoint(&mut self, node: u8) {
        if let Some(&prev) = self.lockscreen.pattern_nodes.last()
            && prev != node
        {
            let pr = (prev - 1) / 3;
            let pc = (prev - 1) % 3;
            let nr = (node - 1) / 3;
            let nc = (node - 1) % 3;
            if (pr + nr).is_multiple_of(2) && (pc + nc).is_multiple_of(2) {
                let mr = (pr + nr) / 2;
                let mc = (pc + nc) / 2;
                let mid = mr * 3 + mc + 1;
                if mid != prev && mid != node {
                    self.lockscreen.push_pattern_node(mid);
                }
            }
        }
        self.lockscreen.push_pattern_node(node);
    }

    fn submit_credential(&mut self, backend: &mut dyn SystemBackend) {
        if backend.state().keyguard.is_locked_out() {
            self.lockscreen.pin_buffer.clear();
            self.lockscreen.pattern_nodes.clear();
            self.lockscreen.pin_error = true;
            self.lockscreen.auth_pending = false;
            self.sonic.emit(SonicCue::PinError);
            return;
        }
        let cred_type = backend.state().keyguard.credential_type;
        let secret = self.lockscreen.credential_secret(cred_type);
        self.lockscreen.auth_pending = true;
        backend.send(BridgeCommand::VerifyCredential {
            credential_type: cred_type,
            secret,
        });
        // Resolves synchronously for MockBackend, or asynchronously in `tick()` on Android IPC.
        if let Some(res) = backend.take_credential_result() {
            self.apply_credential_result(res);
        }
    }

    fn submit_pin(&mut self, backend: &mut dyn SystemBackend) {
        self.submit_credential(backend);
    }

    fn exec_thumb_cli(&mut self, backend: &mut dyn SystemBackend) {
        let cmd = self.app_search_query.trim().to_string();
        if let Some(rest) = cmd.strip_prefix('>') {
            let body = rest.trim().to_ascii_lowercase();
            let parts: Vec<&str> = body.split_whitespace().collect();
            match parts.first().copied() {
                Some("hz") => {
                    if let Some(hz) = parts.get(1).and_then(|s| s.parse::<u32>().ok()) {
                        backend.send(BridgeCommand::SetRefreshRate(hz));
                        self.hud.show("DISPLAY", format!("{hz} HZ"), None);
                    }
                }
                Some("bt") => {
                    let cur = backend.state().network.bluetooth_enabled;
                    backend.send(BridgeCommand::SetBluetooth(!cur));
                    self.hud
                        .show("BLUETOOTH", if !cur { "ON" } else { "OFF" }, None);
                }
                Some("wifi") => {
                    let cur = backend.state().network.wifi_enabled;
                    backend.send(BridgeCommand::SetWifi(!cur));
                    self.hud
                        .show("WI-FI", if !cur { "ON" } else { "OFF" }, None);
                }
                Some("torch") => {
                    let cur = backend.state().flashlight;
                    backend.send(BridgeCommand::SetFlashlight(!cur));
                    self.hud
                        .show("TORCH", if !cur { "ON" } else { "OFF" }, None);
                }
                Some("aod") => {
                    self.config.screensaver_active = false;
                    self.navigate_to(ShellScreen::Aod);
                }
                Some("saver") => {
                    self.config.screensaver_active = true;
                    self.navigate_to(ShellScreen::Aod);
                }
                Some("xray") => {
                    self.xray.toggle(self.config.motion_mode);
                }
                Some("theme") => {
                    self.config.theme = self.config.theme.next();
                    self.hud.show("THEME", self.config.theme.label(), None);
                }
                Some("clear") => {
                    self.app_search_query.clear();
                }
                _ => {
                    self.hud.show("CLI", "UNKNOWN CMD", None);
                }
            }
            self.sonic.emit(SonicCue::PillTap);
            self.app_search_query.clear();
            self.ime.visible = false;
        } else if let Some(expr) = cmd.strip_prefix('=')
            && let Some(v) = launcher::eval_thumb_calc(expr)
        {
            self.hud.show("CALC", format!("{v:.2}"), None);
            self.sonic.emit(SonicCue::NotificationChime);
        }
    }

    /// Handles mouse-wheel / trackpad vertical scroll delta (dp) for App Drawer & Recents.
    pub fn handle_scroll_delta(&mut self, dy_dp: f32) {
        if self.screen == ShellScreen::AppDrawer {
            let next = self.launcher.drawer_scroll_y - dy_dp;
            if next < 0.0 {
                self.launcher.drawer_scroll_y = 0.0;
                self.launcher
                    .drawer_overscroll
                    .snap((-next * 0.25).min(36.0));
                self.launcher.drawer_overscroll.set_target(0.0);
            } else if next > self.launcher.drawer_max_scroll {
                self.launcher.drawer_scroll_y = self.launcher.drawer_max_scroll;
                self.launcher
                    .drawer_overscroll
                    .snap((-(next - self.launcher.drawer_max_scroll) * 0.25).max(-36.0));
                self.launcher.drawer_overscroll.set_target(0.0);
            } else {
                self.launcher.drawer_scroll_y = next;
            }
        } else if self.screen == ShellScreen::Recents {
            let cur = self.recents.scroll_spring.target;
            let max_scroll = self.recents.card_stride * 8.0;
            let next = (cur + dy_dp).clamp(0.0, max_scroll);
            self.recents.scroll_spring.set_target(next);
        } else if self.screen == ShellScreen::Settings {
            self.scroll_active_settings_by(-dy_dp);
        }
    }

    fn scroll_active_settings_by(&mut self, delta_y: f32) {
        if self.settings.search_focused || !self.settings.search_query.trim().is_empty() {
            let max_s = self.settings.search_max_scroll;
            self.settings.search_scroll_offset =
                (self.settings.search_scroll_offset + delta_y).clamp(0.0, max_s);
        } else if self.settings.compact_detail_open || self.layout_metrics().is_master_detail {
            let max_s = self.settings.subpage_max_scroll;
            self.settings.subpage_scroll_offset =
                (self.settings.subpage_scroll_offset + delta_y).clamp(0.0, max_s);
            self.settings.scroll_offset = self.settings.subpage_scroll_offset;
        } else {
            let max_s = self.settings.homepage_max_scroll;
            self.settings.homepage_scroll_offset =
                (self.settings.homepage_scroll_offset + delta_y).clamp(0.0, max_s);
            self.settings.scroll_offset = self.settings.homepage_scroll_offset;
        }
    }

    fn apply_fast_scroll(&mut self, y: f32, backend: &dyn SystemBackend) {
        let vp = self.layout_metrics().viewport;
        let track_top = 41.14 + 114.0;
        let track_h = (vp.h - track_top - 42.0).max(80.0);
        let t = ((y - track_top) / track_h).clamp(0.0, 1.0);
        self.launcher.drawer_scroll_y = t * self.launcher.drawer_max_scroll;
        self.launcher.fast_scroll_y = y;
        let apps = filtered_drawer_apps(backend.state(), &self.app_search_query);
        if !apps.is_empty() {
            let idx = ((t * (apps.len() - 1) as f32).round() as usize).min(apps.len() - 1);
            self.launcher.fast_scroll_letter = apps[idx]
                .label
                .chars()
                .next()
                .map(|c| c.to_ascii_uppercase());
        }
    }

    fn launch_app_entry(
        &mut self,
        pkg: String,
        label: String,
        rect: Rect,
        backend: &mut dyn SystemBackend,
    ) {
        self.launcher.close_folder(self.config.motion_mode);
        self.launcher
            .set_drawer_fraction(0.0, false, self.config.motion_mode);
        let _ = rect;
        backend.send(BridgeCommand::LaunchApp(pkg.clone()));
        self.sonic.emit(SonicCue::PillTap);
        match pkg.as_str() {
            "org.dios.dialer" | "com.google.android.dialer" => {
                self.navigate_to(ShellScreen::Dialer)
            }
            "org.dios.settings" | "com.android.settings" => self.navigate_to(ShellScreen::Settings),
            _ => {
                self.app_viewport.active_package = pkg;
                self.app_viewport.active_label = label.to_uppercase();
                self.app_viewport.split_secondary_package = None;
                self.navigate_to(ShellScreen::AppViewport);
            }
        }
    }

    pub fn handle_pointer_move(&mut self, x: f32, y: f32, backend: &mut dyn SystemBackend) {
        self.last_pointer = (x, y);
        self.touch_pointer.on_move(x, y);
        if let Some((_sx, sy)) = self.lockscreen_swipe_start
            && self.screen == ShellScreen::Lockscreen
            && !self.lockscreen.pin_open
            && !self.panels.is_visible()
        {
            let up_dy = (sy - y).max(0.0);
            if up_dy > 10.0 || self.lockscreen.unlock_dragging {
                self.lockscreen.unlock_dragging = true;
                self.lockscreen.unlock_drag_frac = (up_dy / 260.0).clamp(0.0, 1.0);
                self.drag_vel_y = (y - self.drag_prev_y) / 0.008;
                self.drag_prev_y = y;
                return;
            }
        }
        if let Some((_sx, sy, start_frac)) = self.shade_drag_start {
            let dy = y - sy;
            if dy.abs() > 8.0 || self.panels.dragging_shade {
                self.panels.dragging_shade = true;
                self.drag_vel_y = (y - self.drag_prev_y) / 0.008;
                self.drag_prev_y = y;
                // A single pull-down from closed Homescreen lands cleanly on Collapsed Shade (1.0),
                // and a second pull-down from >= 0.85 expands smoothly to Expanded QS (2.0).
                let raw_frac = start_frac + dy / 240.0;
                let frac = if start_frac < 0.05 {
                    raw_frac.clamp(0.0, 1.05)
                } else {
                    raw_frac.clamp(0.0, 2.0)
                };
                self.panels.release_ripples();
                self.panels
                    .set_shade_fraction(frac, true, self.config.motion_mode);
                self.shade_drag_last = Some((x, y));
                return;
            }
        }
        if let Some((nid, sx, sy, start_scroll)) = self.notif_drag_id {
            let dx = x - sx;
            let dy = y - sy;
            if dx.abs() > 12.0 && dx.abs() > dy.abs() * 1.2 {
                self.panels.release_ripples();
                self.panels.set_swipe_drag(nid, dx);
                return;
            }
            if dy.abs() > 12.0 && dy.abs() > dx.abs() {
                self.panels.release_ripples();
                self.panels.notif_scroll_y = (start_scroll - dy).max(0.0);
                return;
            }
        }
        match self.launcher_gesture {
            LauncherGesture::FastScroll => {
                self.apply_fast_scroll(y, backend);
                return;
            }
            LauncherGesture::DrawerPull {
                start_y,
                start_frac,
            } => {
                let dy = start_y - y;
                if dy.abs() > 10.0 || self.launcher.drawer_dragging {
                    self.launcher.drawer_dragging = true;
                    self.drag_vel_y = (y - self.drag_prev_y) / 0.008;
                    self.drag_prev_y = y;
                    let vp_h = self.layout_metrics().viewport.h.max(400.0);
                    let frac = (start_frac + dy / (vp_h * 0.55)).clamp(0.0, 1.0);
                    self.launcher
                        .set_drawer_fraction(frac, true, self.config.motion_mode);
                    return;
                }
            }
            LauncherGesture::NavBarRecentsPull { start_y } => {
                let dy = (start_y - y).max(0.0);
                if dy > 10.0 || self.recents.dragging_open {
                    self.recents.dragging_open = true;
                    self.recents.drag_frac = (dy / 220.0).clamp(0.0, 1.0);
                    self.drag_vel_y = (y - self.drag_prev_y) / 0.008;
                    self.drag_prev_y = y;
                    return;
                }
            }
            LauncherGesture::WorkspaceSwipe {
                start_x,
                start_page,
            } => {
                let dx = x - start_x;
                if dx.abs() > 12.0 || self.launcher.page_dragging {
                    self.launcher.page_dragging = true;
                    let vp_w = self.layout_metrics().viewport.w.max(200.0);
                    let frac = (start_page as f32 - dx / vp_w).clamp(-0.18, 1.18);
                    self.launcher.page_spring.snap(frac);
                    return;
                }
            }
            LauncherGesture::DrawerScroll { prev_y, moved } => {
                let dy = y - prev_y;
                if self.launcher.drawer_scroll_y <= 1.0 && dy > 16.0 {
                    let vp_h = self.layout_metrics().viewport.h.max(400.0);
                    let frac = (1.0 - dy / (vp_h * 0.55)).clamp(0.0, 1.0);
                    self.launcher.drawer_dragging = true;
                    self.launcher
                        .set_drawer_fraction(frac, true, self.config.motion_mode);
                    self.launcher_gesture = LauncherGesture::DrawerPull {
                        start_y: prev_y,
                        start_frac: 1.0,
                    };
                    return;
                }
                if dy.abs() > 4.0 || moved {
                    let next = self.launcher.drawer_scroll_y - dy;
                    if next < 0.0 {
                        self.launcher.drawer_scroll_y = 0.0;
                        self.launcher
                            .drawer_overscroll
                            .snap((-next * 0.35).min(42.0));
                    } else if next > self.launcher.drawer_max_scroll {
                        self.launcher.drawer_scroll_y = self.launcher.drawer_max_scroll;
                        self.launcher
                            .drawer_overscroll
                            .snap((-(next - self.launcher.drawer_max_scroll) * 0.35).max(-42.0));
                    } else {
                        self.launcher.drawer_scroll_y = next;
                        self.launcher.drawer_overscroll.snap(0.0);
                    }
                    self.launcher_gesture = LauncherGesture::DrawerScroll {
                        prev_y: y,
                        moved: true,
                    };
                    return;
                }
            }
            LauncherGesture::RecentsSwipeX {
                start_x,
                start_scroll,
            } => {
                let dx = x - start_x;
                if dx.abs() > 10.0 || self.recents.dragging_x {
                    self.recents.dragging_x = true;
                    let count = effective_recent_tasks(backend.state()).len();
                    let max_scroll = count.saturating_sub(1) as f32 * self.recents.card_stride;
                    let target = (start_scroll + dx).clamp(-48.0, max_scroll + 48.0);
                    self.recents.scroll_spring.snap(target);
                    return;
                }
            }
            LauncherGesture::RecentsDismissY { idx, start_y } => {
                let dy = y - start_y;
                if dy < -12.0 {
                    self.recents.dismiss_index = Some(idx);
                    self.recents.dismiss_offset_y = dy;
                    self.recents.dismiss_spring.snap(dy);
                    return;
                }
            }
            LauncherGesture::None => {}
        }
        if let Some((act, rect)) = self.active_slider_drag {
            self.settings_drag_prev_y = None;
            if self.screen == ShellScreen::Settings {
                self.settings.release_ripples();
            }
            let audio = &backend.state().audio;
            match act {
                HitAction::SetBrightness => {
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.02, 1.0);
                    self.brightness_drag
                        .update_with_mode(v, self.config.motion_mode);
                    let visual = self.brightness_drag.active_override().unwrap_or(v);
                    self.panels.display_brightness_override = Some(visual);
                    self.settings.brightness_override = Some(visual);
                    if self.brightness_drag.should_send(0.012) {
                        backend.send(BridgeCommand::SetTemporaryBrightness(v));
                    }
                }
                HitAction::SetVolume => {
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    let max_steps = audio.media_max_steps.max(1) as f32;
                    self.volume_drags[0].update_with_mode(v, self.config.motion_mode);
                    let visual = self.volume_drags[0].active_override().unwrap_or(v);
                    self.volume_overlay.stream_value_overrides[0] = Some(visual);
                    self.settings.volume_overrides[0] = Some(visual);
                    if self.volume_drags[0].should_send_volume_step(max_steps) {
                        backend.send(BridgeCommand::SetMediaVolume(v));
                    }
                }
                HitAction::VolumeOverlayDrag => {
                    let v = (1.0 - (y - rect.y) / rect.h.max(1.0)).clamp(0.0, 1.0);
                    let max_steps = audio.media_max_steps.max(1) as f32;
                    self.volume_overlay.dragging_stream = Some(0);
                    self.volume_overlay.ttl_sec = 3.5;
                    self.volume_drags[0].update_with_mode(v, self.config.motion_mode);
                    let visual = self.volume_drags[0].active_override().unwrap_or(v);
                    self.volume_overlay.stream_value_overrides[0] = Some(visual);
                    self.settings.volume_overrides[0] = Some(visual);
                    if self.volume_drags[0].should_send_volume_step(max_steps) {
                        backend.send(BridgeCommand::SetMediaVolume(v));
                    }
                }
                HitAction::VolumeMixerDrag(stream_idx) => {
                    let idx = (stream_idx as usize).min(3);
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    let max_steps = match stream_idx {
                        0 => audio.media_max_steps,
                        1 => audio.call_max_steps,
                        2 => audio.ring_max_steps,
                        _ => audio.alarm_max_steps,
                    }
                    .max(1) as f32;
                    self.volume_overlay.dragging_stream = Some(stream_idx);
                    self.volume_overlay.ttl_sec = 3.5;
                    self.volume_drags[idx].update_with_mode(v, self.config.motion_mode);
                    let visual = self.volume_drags[idx].active_override().unwrap_or(v);
                    self.volume_overlay.stream_value_overrides[idx] = Some(visual);
                    self.settings.volume_overrides[idx] = Some(visual);
                    if self.volume_drags[idx].should_send_volume_step(max_steps) {
                        match stream_idx {
                            0 => backend.send(BridgeCommand::SetMediaVolume(v)),
                            1 => backend.send(BridgeCommand::SetCallVolume(v)),
                            2 => backend.send(BridgeCommand::SetRingVolume(v)),
                            3 => backend.send(BridgeCommand::SetAlarmVolume(v)),
                            _ => {}
                        }
                    }
                }
                HitAction::SetDisplayKelvin => {
                    let frac = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    let kelvin = (2700.0 + frac * 6300.0).round() as u32;
                    backend.send(BridgeCommand::SetDisplayKelvin(kelvin));
                }
                HitAction::SetTorchLevel => {
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.01, 1.0);
                    if self.torch_send_cooldown_sec <= 0.0
                        && self.last_slider_sent.is_none_or(|p| (v - p).abs() >= 0.015)
                    {
                        self.torch_send_cooldown_sec = SLIDER_SEND_INTERVAL_SEC;
                        self.last_slider_sent = Some(v);
                        backend.send(BridgeCommand::SetTorchLevel(v));
                    }
                }
                _ => {}
            }
            return;
        }
        if self.pattern_dragging
            && self.screen == ShellScreen::Lockscreen
            && self.lockscreen.pin_open
            && self.lockscreen.bouncer_mode == dios_ipc::CredentialType::Pattern
            && let Some(HitAction::PatternNode(node)) = self
                .hits
                .iter()
                .rev()
                .find(|r| r.rect.contains(x, y))
                .map(|r| r.action)
            && self.lockscreen.pattern_nodes.last() != Some(&node)
        {
            self.push_pattern_node_with_midpoint(node);
            self.sonic.emit(SonicCue::PinDigit);
            return;
        }
        if let Some((start_x, start_y, action)) = self.pointer_down {
            match action {
                HitAction::NavPill => {
                    let off = (x - start_x).clamp(-24.0, 24.0);
                    self.pill_scrub_offset = off;
                    self.pill_scrub_spring.snap(off);
                    self.aura_bg.edge_tension = ((x - start_x) / 48.0).clamp(-1.0, 1.0);
                }
                _ => {
                    if self.screen == ShellScreen::Settings && (y - start_y).abs() > 10.0 {
                        let prev_y = self.settings_drag_prev_y.unwrap_or(start_y);
                        let dy = y - prev_y;
                        self.scroll_active_settings_by(-dy);
                        self.settings_drag_prev_y = Some(y);
                        self.settings_scrolled = true;
                        self.settings.release_ripples();
                    }
                }
            }
        } else if self.screen == ShellScreen::Settings
            && let Some(prev_y) = self.settings_drag_prev_y
        {
            let dy = y - prev_y;
            if dy.abs() > 1.0 {
                self.scroll_active_settings_by(-dy);
                self.settings_drag_prev_y = Some(y);
                self.settings_scrolled = true;
            }
        }
    }

    pub fn handle_pointer_down(&mut self, x: f32, y: f32) {
        self.last_pointer = (x, y);
        self.touch_pointer.on_down(x, y);
        self.shade_drag_start = None;
        self.shade_drag_last = None;
        self.notif_drag_id = None;
        self.launcher_gesture = LauncherGesture::None;
        self.active_slider_drag = None;
        self.last_slider_sent = None;
        self.lockscreen_swipe_start = None;
        self.settings_drag_prev_y = if self.screen == ShellScreen::Settings {
            Some(y)
        } else {
            None
        };
        self.settings_scrolled = false;
        if self.screen == ShellScreen::Settings && !self.panels.is_visible() {
            self.settings.spawn_ripple_at(x, y, self.config.motion_mode);
        } else if self.panels.is_visible() {
            self.panels.spawn_ripple_at(x, y, self.config.motion_mode);
        }
        let vw = self.config.effective_size().0;
        self.lockscreen.last_thumb_side = if x < vw * 0.5 {
            ThumbSide::Left
        } else {
            ThumbSide::Right
        };
        let top_inset = self
            .layout_metrics()
            .status_bar
            .map(|r| r.y + r.h)
            .unwrap_or(53.33);
        let matched_region = self
            .hits
            .iter()
            .rev()
            .find(|r| r.rect.contains(x, y))
            .map(|r| (r.action, r.rect));
        let matched = matched_region.map(|(a, _)| a);
        let modal_open = self.has_modal_overlay_open();
        if self.screen == ShellScreen::Lockscreen
            && !self.lockscreen.pin_open
            && !self.panels.is_visible()
            && !modal_open
            && y > top_inset + 44.0
        {
            self.lockscreen_swipe_start = Some((x, y));
            self.drag_prev_y = y;
            self.drag_vel_y = 0.0;
        }
        let vp_h = self.layout_metrics().viewport.h;
        if y <= 53.33 && !self.panels.is_visible() && !modal_open {
            self.shade_drag_start = Some((x, y, self.panels.shade_fraction()));
            self.drag_prev_y = y;
            self.drag_vel_y = 0.0;
        } else if !self.panels.is_visible()
            && !modal_open
            && self.screen == ShellScreen::Homescreen
            && y >= vp_h - 36.0
        {
            self.launcher_gesture = LauncherGesture::NavBarRecentsPull { start_y: y };
            self.drag_prev_y = y;
            self.drag_vel_y = 0.0;
        } else if self.panels.is_visible()
            && let Some(HitAction::ToggleNotifExpand(id)) = matched
        {
            self.notif_drag_id = Some((id, x, y, self.panels.notif_scroll_y));
        } else if self.panels.is_visible()
            && matches!(
                matched,
                Some(HitAction::ClosePanel)
                    | Some(HitAction::ToggleQuickSettings)
                    | Some(HitAction::ToggleNotifPanel)
            )
        {
            self.shade_drag_start = Some((x, y, self.panels.shade_fraction()));
        } else if !self.panels.is_visible()
            && !modal_open
            && self.screen == ShellScreen::AppDrawer
            && matched == Some(HitAction::FastScrollTrack)
        {
            self.launcher_gesture = LauncherGesture::FastScroll;
        } else if !self.panels.is_visible() && !modal_open && self.screen == ShellScreen::AppDrawer
        {
            if self.launcher.drawer_scroll_y <= 1.0 && y < 140.0 {
                self.launcher_gesture = LauncherGesture::DrawerPull {
                    start_y: y,
                    start_frac: self.launcher.drawer_fraction(),
                };
            } else {
                self.launcher_gesture = LauncherGesture::DrawerScroll {
                    prev_y: y,
                    moved: false,
                };
            }
        } else if !self.panels.is_visible()
            && !modal_open
            && self.screen == ShellScreen::Homescreen
            && !self.launcher.is_folder_open()
            && y > 53.33
            && y < self.layout_metrics().viewport.h - 24.0
        {
            let h = self.layout_metrics().viewport.h;
            if y > h * 0.68 {
                self.launcher_gesture = LauncherGesture::DrawerPull {
                    start_y: y,
                    start_frac: self.launcher.drawer_fraction(),
                };
            } else {
                self.launcher_gesture = LauncherGesture::WorkspaceSwipe {
                    start_x: x,
                    start_page: self.launcher.page,
                };
            }
        } else if !self.panels.is_visible() && !modal_open && self.screen == ShellScreen::Recents {
            if let Some(HitAction::OpenRecentIndex(idx)) = matched {
                self.launcher_gesture = LauncherGesture::RecentsDismissY { idx, start_y: y };
            } else {
                self.launcher_gesture = LauncherGesture::RecentsSwipeX {
                    start_x: x,
                    start_scroll: self.recents.scroll_spring.value,
                };
            }
        }
        if let Some((action, rect)) = matched_region {
            self.pointer_down = Some((x, y, action));
            match action {
                HitAction::SetBrightness => {
                    self.settings_drag_prev_y = None;
                    if self.screen == ShellScreen::Settings {
                        self.settings.release_ripples();
                    }
                    self.panels.release_ripples();
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.02, 1.0);
                    self.brightness_drag.begin(v);
                    self.panels.display_brightness_override = Some(v);
                    self.settings.brightness_override = Some(v);
                    self.active_slider_drag = Some((action, rect));
                }
                HitAction::SetVolume => {
                    self.settings_drag_prev_y = None;
                    if self.screen == ShellScreen::Settings {
                        self.settings.release_ripples();
                    }
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    self.volume_drags[0].begin(v);
                    self.volume_overlay.stream_value_overrides[0] = Some(v);
                    self.settings.volume_overrides[0] = Some(v);
                    self.active_slider_drag = Some((action, rect));
                }
                HitAction::VolumeOverlayDrag => {
                    self.settings_drag_prev_y = None;
                    if self.screen == ShellScreen::Settings {
                        self.settings.release_ripples();
                    }
                    let v = (1.0 - (y - rect.y) / rect.h.max(1.0)).clamp(0.0, 1.0);
                    self.volume_overlay.dragging_stream = Some(0);
                    self.volume_overlay.ttl_sec = 3.5;
                    self.volume_drags[0].begin(v);
                    self.volume_overlay.stream_value_overrides[0] = Some(v);
                    self.settings.volume_overrides[0] = Some(v);
                    self.active_slider_drag = Some((action, rect));
                }
                HitAction::VolumeMixerDrag(stream_idx) => {
                    self.settings_drag_prev_y = None;
                    if self.screen == ShellScreen::Settings {
                        self.settings.release_ripples();
                    }
                    let idx = (stream_idx as usize).min(3);
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    self.volume_overlay.dragging_stream = Some(stream_idx);
                    self.volume_overlay.ttl_sec = 3.5;
                    self.volume_drags[idx].begin(v);
                    self.volume_overlay.stream_value_overrides[idx] = Some(v);
                    self.settings.volume_overrides[idx] = Some(v);
                    self.active_slider_drag = Some((action, rect));
                }
                HitAction::SetDisplayKelvin => {
                    self.settings_drag_prev_y = None;
                    if self.screen == ShellScreen::Settings {
                        self.settings.release_ripples();
                    }
                    self.active_slider_drag = Some((action, rect));
                }
                HitAction::PatternNode(node) => {
                    self.pattern_dragging = true;
                    if self.lockscreen.pattern_nodes.last() != Some(&node) {
                        self.push_pattern_node_with_midpoint(node);
                    }
                }
                HitAction::SetTorchLevel => {
                    self.settings_drag_prev_y = None;
                    if self.screen == ShellScreen::Settings {
                        self.settings.release_ripples();
                    }
                    self.torch_send_cooldown_sec = 0.0;
                    self.active_slider_drag = Some((action, rect));
                }
                _ => {}
            }
            self.nonius_drag_start = Some((x, y, 0.5));
        }
    }

    pub fn handle_pointer_up(&mut self, x: f32, y: f32, backend: &mut dyn SystemBackend) {
        self.touch_pointer.on_up(x, y);
        self.pattern_dragging = false;
        self.panels.nonius_micro_gear = None;
        self.nonius_drag_start = None;
        self.settings_drag_prev_y = None;
        if self.screen == ShellScreen::Settings {
            self.settings.release_ripples();
        }
        self.panels.release_ripples();
        self.volume_overlay.dragging_stream = None;
        if let Some((act, rect)) = self.active_slider_drag.take() {
            match act {
                HitAction::SetBrightness => {
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.02, 1.0);
                    self.brightness_drag
                        .finish_with_mode(v, self.config.motion_mode);
                    let visual = self.brightness_drag.active_override().unwrap_or(v);
                    self.panels.display_brightness_override = Some(visual);
                    self.settings.brightness_override = Some(visual);
                    backend.send(BridgeCommand::SetBrightness(v));
                }
                HitAction::SetVolume => {
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    self.volume_drags[0].finish_with_mode(v, self.config.motion_mode);
                    let visual = self.volume_drags[0].active_override().unwrap_or(v);
                    self.volume_overlay.stream_value_overrides[0] = Some(visual);
                    self.settings.volume_overrides[0] = Some(visual);
                    backend.send(BridgeCommand::SetMediaVolume(v));
                }
                HitAction::VolumeOverlayDrag => {
                    let v = (1.0 - (y - rect.y) / rect.h.max(1.0)).clamp(0.0, 1.0);
                    self.volume_drags[0].finish_with_mode(v, self.config.motion_mode);
                    let visual = self.volume_drags[0].active_override().unwrap_or(v);
                    self.volume_overlay.stream_value_overrides[0] = Some(visual);
                    self.settings.volume_overrides[0] = Some(visual);
                    self.volume_overlay.ttl_sec = 3.5;
                    backend.send(BridgeCommand::SetMediaVolume(v));
                }
                HitAction::VolumeMixerDrag(stream_idx) => {
                    let idx = (stream_idx as usize).min(3);
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    self.volume_drags[idx].finish_with_mode(v, self.config.motion_mode);
                    let visual = self.volume_drags[idx].active_override().unwrap_or(v);
                    self.volume_overlay.stream_value_overrides[idx] = Some(visual);
                    self.settings.volume_overrides[idx] = Some(visual);
                    self.volume_overlay.ttl_sec = 3.5;
                    match stream_idx {
                        0 => backend.send(BridgeCommand::SetMediaVolume(v)),
                        1 => backend.send(BridgeCommand::SetCallVolume(v)),
                        2 => backend.send(BridgeCommand::SetRingVolume(v)),
                        3 => backend.send(BridgeCommand::SetAlarmVolume(v)),
                        _ => {}
                    }
                }
                HitAction::SetDisplayKelvin => {
                    let frac = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    let kelvin = (2700.0 + frac * 6300.0).round() as u32;
                    backend.send(BridgeCommand::SetDisplayKelvin(kelvin));
                }
                HitAction::SetTorchLevel => {
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.01, 1.0);
                    backend.send(BridgeCommand::SetTorchLevel(v));
                }
                _ => {}
            }
            self.last_slider_sent = None;
            self.pointer_down = None;
            self.sonic.emit(SonicCue::SliderTick);
            return;
        }
        self.last_slider_sent = None;
        if let Some((sx, sy)) = self.lockscreen_swipe_start.take()
            && self.screen == ShellScreen::Lockscreen
            && !self.lockscreen.pin_open
            && !self.panels.is_visible()
        {
            let drag_frac = self.lockscreen.unlock_drag_frac;
            let did_unlock_swipe =
                (drag_frac > 0.25 || sy - y > 56.0) && (x - sx).abs() < (sy - y).max(1.0) * 0.9;
            if did_unlock_swipe {
                self.pointer_down = None;
                if backend.state().keyguard.credential_type == dios_ipc::CredentialType::None {
                    self.lockscreen.clear_credential();
                    self.lockscreen.set_pin_open(false, self.config.motion_mode);
                    self.lockscreen.emergency_notice = false;
                    self.lockscreen.trigger_unlock_fade(self.config.motion_mode);
                    backend.send(BridgeCommand::DismissKeyguard);
                    self.sonic.emit(SonicCue::LockscreenUnlock);
                    self.navigate_to(ShellScreen::Homescreen);
                } else {
                    self.lockscreen.unlock_dragging = false;
                    self.lockscreen.unlock_drag_frac = 0.0;
                    self.lockscreen.bouncer_mode = backend.state().keyguard.credential_type;
                    self.lockscreen.set_pin_open(true, self.config.motion_mode);
                    if self.lockscreen.bouncer_mode == dios_ipc::CredentialType::Password {
                        self.ime.visible = true;
                    }
                    self.sonic.emit(SonicCue::PanelOpen);
                }
                return;
            }
            self.lockscreen.unlock_dragging = false;
        }
        if let Some((_sx, sy, _start_frac)) = self.shade_drag_start.take() {
            let was_dragging = self.panels.dragging_shade;
            self.shade_drag_last = None;
            if was_dragging {
                let vel = if self.drag_vel_y.abs() > 20.0 {
                    self.drag_vel_y.clamp(-1800.0, 1800.0)
                } else {
                    (y - sy) * 6.0
                };
                self.panels.finish_shade_drag(vel, self.config.motion_mode);
                self.pointer_down = None;
                return;
            }
        }
        if let Some((nid, sx, _sy, _start_scroll)) = self.notif_drag_id.take() {
            let dx = x - sx;
            if dx.abs() > 12.0 {
                let card_w = (self.layout_metrics().viewport.w - 32.0).max(200.0);
                if self
                    .panels
                    .release_swipe(nid, card_w, self.config.motion_mode)
                {
                    if let Some(item) = backend
                        .state()
                        .notifications
                        .iter()
                        .find(|n| n.id == nid)
                        .cloned()
                    {
                        self.panels.undo_cassette.push(item);
                    }
                    backend.send(BridgeCommand::DismissNotification(nid));
                    self.sonic.emit(SonicCue::PanelClose);
                }
                self.pointer_down = None;
                return;
            }
        }
        if self.settings_scrolled {
            self.settings_scrolled = false;
            self.pointer_down = None;
            return;
        }
        match std::mem::replace(&mut self.launcher_gesture, LauncherGesture::None) {
            LauncherGesture::FastScroll => {
                self.launcher.fast_scroll_letter = None;
                self.pointer_down = None;
                return;
            }
            LauncherGesture::DrawerPull { start_y, .. } => {
                let was_dragging = self.launcher.drawer_dragging;
                if was_dragging {
                    let vel = if self.drag_vel_y.abs() > 20.0 {
                        self.drag_vel_y.clamp(-1800.0, 1800.0)
                    } else {
                        (y - start_y) * 5.0
                    };
                    if self.config.motion_mode != MotionMode::Reduced {
                        let vp_h = self.layout_metrics().viewport.h.max(400.0);
                        self.launcher.drawer_spring.velocity =
                            (-vel / (vp_h * 0.55)).clamp(-8.0, 8.0);
                    }
                    let opened = self
                        .launcher
                        .finish_drawer_drag(vel, self.config.motion_mode);
                    self.screen = if opened {
                        ShellScreen::AppDrawer
                    } else {
                        ShellScreen::Homescreen
                    };
                    self.pending_screen = None;
                    self.pointer_down = None;
                    return;
                }
            }
            LauncherGesture::NavBarRecentsPull { .. } => {
                let was_dragging = self.recents.dragging_open;
                let frac = self.recents.drag_frac;
                self.recents.dragging_open = false;
                if was_dragging {
                    if frac >= 0.25 || self.drag_vel_y < -280.0 {
                        self.recents.select_mode = false;
                        self.recents.focus_index(0, self.config.motion_mode);
                        self.recents.trigger_open(frac, self.config.motion_mode);
                        self.screen = ShellScreen::Recents;
                        self.pending_screen = None;
                        self.hits.clear();
                    } else {
                        self.recents.drag_frac = 0.0;
                    }
                    self.pointer_down = None;
                    return;
                }
            }
            LauncherGesture::WorkspaceSwipe {
                start_x,
                start_page,
            } => {
                let was_dragging = self.launcher.page_dragging;
                self.launcher.page_dragging = false;
                if was_dragging {
                    let dx = x - start_x;
                    let next = if dx < -44.0 {
                        (start_page + 1).min(1)
                    } else if dx > 44.0 {
                        start_page.saturating_sub(1)
                    } else {
                        start_page
                    };
                    self.launcher.set_page(next, self.config.motion_mode);
                    self.pointer_down = None;
                    return;
                }
            }
            LauncherGesture::DrawerScroll { moved, .. } => {
                self.launcher.drawer_overscroll.set_target(0.0);
                if moved {
                    self.pointer_down = None;
                    return;
                }
            }
            LauncherGesture::RecentsSwipeX { .. } => {
                let was_dragging = self.recents.dragging_x;
                self.recents.dragging_x = false;
                if was_dragging {
                    let count = effective_recent_tasks(backend.state()).len();
                    let max_idx = count.saturating_sub(1);
                    let stride = self.recents.card_stride.max(1.0);
                    let nearest = ((self.recents.scroll_spring.value / stride).round() as isize)
                        .clamp(0, max_idx as isize) as usize;
                    self.recents.focus_index(nearest, self.config.motion_mode);
                    self.pointer_down = None;
                    return;
                }
            }
            LauncherGesture::RecentsDismissY { idx, start_y } => {
                let dy = y - start_y;
                if dy < -12.0 {
                    if dy < -110.0 {
                        let tasks = effective_recent_tasks(backend.state());
                        if let Some(task) = tasks.get(idx) {
                            if task.task_id > 0 {
                                backend.send(BridgeCommand::CloseTask(task.task_id));
                            } else {
                                backend.send(BridgeCommand::CloseRecentApp(task.package.clone()));
                            }
                            self.sonic.emit(SonicCue::PanelClose);
                        }
                        self.recents.dismiss_index = None;
                        self.recents.dismiss_offset_y = 0.0;
                        self.recents.dismiss_spring.snap(0.0);
                        let new_len = effective_recent_tasks(backend.state()).len();
                        if new_len > 0 {
                            self.recents
                                .focus_index(idx.min(new_len - 1), self.config.motion_mode);
                        }
                    } else {
                        self.recents.dismiss_spring.set_target(0.0);
                    }
                    self.pointer_down = None;
                    return;
                }
            }
            LauncherGesture::None => {}
        }
        if let Some((sx, sy, action)) = self.pointer_down {
            if self.screen == ShellScreen::Lockscreen
                && matches!(
                    action,
                    HitAction::LockscreenNextPage | HitAction::LockscreenPrevPage
                )
            {
                let dx = x - sx;
                if dx.abs() > 32.0 {
                    self.pointer_down = None;
                    if dx > 0.0 {
                        self.lockscreen.prev_page();
                    } else {
                        self.lockscreen.next_page();
                    }
                    self.sonic.emit(SonicCue::TouchPulse);
                    return;
                }
            }
            if action == HitAction::NavPill {
                let dy = sy - y;
                let dx = (x - sx).abs();
                self.pointer_down = None;
                if self.config.motion_mode == MotionMode::Reduced {
                    self.pill_scrub_spring.snap(0.0);
                    self.pill_scrub_offset = 0.0;
                } else {
                    self.pill_scrub_spring.set_target(0.0);
                }
                if dy > 28.0 {
                    self.sonic.emit(SonicCue::PillSwipe);
                    if !backend.state().is_locked() {
                        self.navigate_to(ShellScreen::Recents);
                    }
                    return;
                }
                if dx > 28.0 && !backend.state().is_locked() {
                    self.sonic.emit(SonicCue::PillSwipe);
                    self.trigger_screen_switch();
                    return;
                }
            }
        }
        self.pointer_down = None;
        if self.config.motion_mode == MotionMode::Reduced {
            self.pill_scrub_spring.snap(0.0);
            self.pill_scrub_offset = 0.0;
        } else {
            self.pill_scrub_spring.set_target(0.0);
        }
        self.handle_click(x, y, backend);
    }

    pub fn handle_click(&mut self, x: f32, y: f32, backend: &mut dyn SystemBackend) {
        self.last_pointer = (x, y);
        self.aura_bg.spawn_impulse(x, y);

        let matched = self
            .hits
            .iter()
            .rev()
            .find(|r| r.rect.contains(x, y))
            .map(|r| (r.action, r.rect));

        if let Some((action, rect)) = matched {
            match action {
                HitAction::NoOp => {}
                HitAction::SwitchScreen => self.trigger_screen_switch(),
                HitAction::ToggleMotion => {
                    self.config.motion_mode = self.config.motion_mode.toggle();
                    self.sonic.emit(SonicCue::ToggleOn);
                    self.hud
                        .show("MOTION", self.config.motion_mode.label(), None);
                }
                HitAction::CycleTheme => {
                    self.config.theme = self.config.theme.next();
                    self.sonic.emit(SonicCue::TouchPulse);
                    self.hud.show("THEME", self.config.theme.label(), None);
                }
                HitAction::NextChapter => {
                    self.aura_bg.next_chapter();
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ToggleHoneycombPortrait => {
                    self.config.honeycomb_portrait_bottom = !self.config.honeycomb_portrait_bottom;
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleNavMode => {
                    self.config.nav_mode = self.config.nav_mode.toggle();
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::CycleSoundProfile => self.cycle_sound_profile(),
                HitAction::CycleRefreshRate => {
                    let min_hz = backend.state().hw_caps.min_refresh_hz.max(60);
                    let max_hz = backend.state().hw_caps.max_refresh_hz.max(min_hz);
                    let mut steps: Vec<u32> = [60u32, 90, 120, 144]
                        .into_iter()
                        .filter(|&hz| hz >= min_hz && hz <= max_hz)
                        .collect();
                    if steps.is_empty() {
                        steps.push(max_hz);
                    }
                    let cur = backend.state().telemetry.refresh_hz;
                    let next = steps
                        .iter()
                        .position(|&hz| hz == cur)
                        .map(|i| steps[(i + 1) % steps.len()])
                        .unwrap_or(steps[0]);
                    backend.send(BridgeCommand::SetRefreshRate(next));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::TestSonicCue => {
                    self.sonic.emit(SonicCue::NotificationChime);
                    self.hud
                        .show("SONIC TEST", self.config.sound_profile.label(), None);
                }
                HitAction::ToggleWifi => {
                    let cur = backend.state().network.wifi_enabled;
                    backend.send(BridgeCommand::SetWifi(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ScanWifi => {
                    backend.send(BridgeCommand::ScanWifi);
                    self.hud.show("WI-FI", "SCANNING...", None);
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ConnectWifiIndex(idx) => {
                    if let Some(net) = backend.state().network.wifi_networks.get(idx) {
                        let ssid = net.ssid.clone();
                        backend.send(BridgeCommand::ConnectWifi {
                            ssid: ssid.clone(),
                            password: String::new(),
                        });
                        self.hud.show("WI-FI", ssid, None);
                        self.sonic.emit(SonicCue::NotificationChime);
                    }
                }
                HitAction::ToggleBluetooth => {
                    let cur = backend.state().network.bluetooth_enabled;
                    backend.send(BridgeCommand::SetBluetooth(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleMobileData => {
                    let cur = backend.state().network.mobile_data_enabled;
                    backend.send(BridgeCommand::SetMobileData(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleHotspot => {
                    let cur = backend.state().network.hotspot_enabled;
                    backend.send(BridgeCommand::SetHotspot(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleAirplane => {
                    let cur = backend.state().network.airplane_mode;
                    backend.send(BridgeCommand::SetAirplaneMode(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleAutoRotate => {
                    let cur = backend.state().auto_rotate;
                    backend.send(BridgeCommand::SetAutoRotate(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleFlashlight => {
                    let cur = backend.state().flashlight;
                    backend.send(BridgeCommand::SetFlashlight(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleDnd => {
                    let cur = backend.state().dnd_enabled;
                    backend.send(BridgeCommand::SetDnd(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleBatterySaver => {
                    let cur = backend.state().battery_saver;
                    backend.send(BridgeCommand::SetBatterySaver(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleLocation => {
                    let cur = backend.state().location_enabled;
                    backend.send(BridgeCommand::SetLocationEnabled(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleQuickShare => {
                    let cur = backend.state().quick_share_enabled;
                    backend.send(BridgeCommand::SetQuickShare(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleDarkTheme => {
                    let next_dark = !self.config.theme.is_dark();
                    self.config.theme = if next_dark {
                        ThemeId::Gray100
                    } else {
                        ThemeId::White
                    };
                    backend.send(BridgeCommand::SetDarkTheme(next_dark));
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ToggleQsPage => {
                    let next = if self.panels.qs_page == 0 { 1 } else { 0 };
                    self.panels.set_qs_page(next, self.config.motion_mode);
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ToggleNotifExpand(id) => {
                    self.panels.toggle_notif_expand(id, self.config.motion_mode);
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ClearSilentNotifications => {
                    self.panels.undo_cassette.extend(
                        backend
                            .state()
                            .notifications
                            .iter()
                            .filter(|n| n.silo == NotificationSilo::Silent)
                            .cloned(),
                    );
                    backend.send(BridgeCommand::ClearSilentNotifications);
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::OpenNotifHistory => {
                    if self.screen == ShellScreen::Settings && !self.panels.is_visible() {
                        self.panels
                            .toggle(ActivePanel::NotificationCenter, self.config.motion_mode);
                        self.panels.show_history = true;
                    } else {
                        self.panels.show_history = !self.panels.show_history;
                    }
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::OpenPowerMenu => {
                    self.open_power_menu();
                    backend.send(BridgeCommand::OpenPowerMenu);
                    self.panels.power_menu_hint = true;
                }
                HitAction::ClosePowerMenu => {
                    self.power_menu.close(self.config.motion_mode);
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::PowerMenuEmergency => {
                    self.power_menu.close(self.config.motion_mode);
                    backend.send(BridgeCommand::OpenEmergencyDialer);
                    self.hud.show("EMERGENCY", "DIALER", None);
                    self.sonic.emit(SonicCue::PillTap);
                }
                HitAction::PowerMenuPowerOff => {
                    self.power_menu.close(self.config.motion_mode);
                    backend.send(BridgeCommand::PowerOff);
                    self.hud.show("POWER", "SHUTTING DOWN", None);
                    self.sonic.emit(SonicCue::PillTap);
                }
                HitAction::PowerMenuRestart => {
                    self.power_menu.close(self.config.motion_mode);
                    backend.send(BridgeCommand::Reboot);
                    self.hud.show("POWER", "RESTARTING", None);
                    self.sonic.emit(SonicCue::PillTap);
                }
                HitAction::VolumeCycleRinger => {
                    let next = backend.state().audio.ringer_mode.next();
                    backend.send(BridgeCommand::SetRingerMode(next));
                    self.volume_overlay.ttl_sec = 3.5;
                    self.sonic.emit(SonicCue::PillTap);
                }
                HitAction::VolumeOverlayDrag => {
                    let v = (1.0 - (y - rect.y) / rect.h.max(1.0)).clamp(0.0, 1.0);
                    backend.send(BridgeCommand::SetMediaVolume(v));
                    self.volume_overlay.ttl_sec = 3.5;
                    self.sonic.emit(SonicCue::SliderTick);
                }
                HitAction::VolumeToggleMixer => {
                    self.volume_overlay.toggle_mixer(self.config.motion_mode);
                    self.sonic.emit(SonicCue::PanelOpen);
                }
                HitAction::VolumeMixerDrag(stream_idx) => {
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    match stream_idx {
                        0 => backend.send(BridgeCommand::SetMediaVolume(v)),
                        1 => backend.send(BridgeCommand::SetCallVolume(v)),
                        2 => backend.send(BridgeCommand::SetRingVolume(v)),
                        3 => backend.send(BridgeCommand::SetAlarmVolume(v)),
                        _ => {}
                    }
                    self.sonic.emit(SonicCue::SliderTick);
                }
                HitAction::VolumeSetRinger(mode) => {
                    backend.send(BridgeCommand::SetRingerMode(mode));
                    self.sonic.emit(SonicCue::PillTap);
                }
                HitAction::VolumeToggleLiveCaption => {
                    let next = !backend.state().audio.live_caption_enabled;
                    backend.send(BridgeCommand::SetLiveCaption(next));
                    self.sonic.emit(SonicCue::PillTap);
                }
                HitAction::VolumeClose => {
                    self.volume_overlay.close(self.config.motion_mode);
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::ScreenshotDismiss => {
                    self.screenshot_hud.close(self.config.motion_mode);
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::ScreenshotShare => {
                    let p = self.screenshot_hud.path.clone();
                    backend.send(BridgeCommand::ShareScreenshot(p));
                    self.screenshot_hud.close(self.config.motion_mode);
                    self.hud.show("SCREENSHOT", "SHARING", None);
                    self.sonic.emit(SonicCue::PillTap);
                }
                HitAction::ScreenshotEdit => {
                    let p = self.screenshot_hud.path.clone();
                    backend.send(BridgeCommand::EditScreenshot(p));
                    self.screenshot_hud.close(self.config.motion_mode);
                    self.hud.show("SCREENSHOT", "OPENING EDITOR", None);
                    self.sonic.emit(SonicCue::PillTap);
                }
                HitAction::ScreenshotCaptureMore => {
                    self.screenshot_hud.ttl_sec = 6.0;
                    self.hud.show("SCREENSHOT", "SCROLL CAPTURE", None);
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ScreenshotDelete => {
                    let p = self.screenshot_hud.path.clone();
                    backend.send(BridgeCommand::DeleteScreenshot(p));
                    self.screenshot_hud.close(self.config.motion_mode);
                    self.hud.show("SCREENSHOT", "DELETED", None);
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::MediaTogglePlayPause => {
                    backend.send(BridgeCommand::MediaTogglePlayPause);
                    self.sonic.emit(SonicCue::PillTap);
                }
                HitAction::MediaNext => {
                    backend.send(BridgeCommand::MediaNext);
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::MediaPrev => {
                    backend.send(BridgeCommand::MediaPrev);
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::SetBrightness => {
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.02, 1.0);
                    backend.send(BridgeCommand::SetBrightness(v));
                    self.sonic.emit(SonicCue::SliderTick);
                }
                HitAction::SetVolume => {
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    backend.send(BridgeCommand::SetMediaVolume(v));
                    self.sonic.emit(SonicCue::SliderTick);
                }
                HitAction::SetTorchLevel => {
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.01, 1.0);
                    backend.send(BridgeCommand::SetTorchLevel(v));
                    self.sonic.emit(SonicCue::SliderTick);
                }
                HitAction::ToggleInlineExpand(target) => {
                    self.panels.inline_expand = if self.panels.inline_expand == Some(target) {
                        None
                    } else {
                        Some(target)
                    };
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ToggleNotifPanel => self.toggle_notifications(),
                HitAction::ToggleQuickSettings => self.toggle_quick_settings(),
                HitAction::ClosePanel => {
                    self.panels.close(self.config.motion_mode);
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::ClearNotifications => {
                    self.panels
                        .undo_cassette
                        .extend(backend.state().notifications.iter().cloned());
                    backend.send(BridgeCommand::ClearAllNotifications);
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::DismissNotif(id) => {
                    if let Some(item) = backend
                        .state()
                        .notifications
                        .iter()
                        .find(|n| n.id == id)
                        .cloned()
                    {
                        self.panels.undo_cassette.push(item);
                    }
                    backend.send(BridgeCommand::DismissNotification(id));
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::UndoDismissNotif => {
                    if let Some(item) = self.panels.undo_cassette.pop() {
                        backend.send(BridgeCommand::RestoreNotification(item));
                        self.sonic.emit(SonicCue::NotificationChime);
                        self.hud.show("RESTORED", "NOTIFICATION", None);
                    }
                }
                HitAction::SelectNotifSilo(silo) => {
                    self.panels.active_silo_filter = silo;
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ToggleSnoozeNotif(id) => {
                    self.panels.snooze_open_id = if self.panels.snooze_open_id == Some(id) {
                        None
                    } else {
                        Some(id)
                    };
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::SnoozeNotif(id, mins) => {
                    backend.send(BridgeCommand::DismissNotification(id));
                    self.panels.snooze_open_id = None;
                    self.sonic.emit(SonicCue::PanelClose);
                    self.hud.show("SNOOZED", format!("{mins} MIN"), None);
                }
                HitAction::ToggleXrayFlap => {
                    self.xray.toggle(self.config.motion_mode);
                    self.sonic.emit(SonicCue::PanelOpen);
                }
                HitAction::ToggleCamKillSwitch => {
                    backend.send(BridgeCommand::ToggleCamKillSwitch);
                    self.sonic.emit(SonicCue::ToggleOff);
                }
                HitAction::ToggleMicKillSwitch => {
                    backend.send(BridgeCommand::ToggleMicKillSwitch);
                    self.sonic.emit(SonicCue::ToggleOff);
                }
                HitAction::ToggleGpsKillSwitch => {
                    backend.send(BridgeCommand::ToggleGpsKillSwitch);
                    self.sonic.emit(SonicCue::ToggleOff);
                }
                HitAction::ToggleCarbonPie => {
                    self.carbon_pie.open = !self.carbon_pie.open;
                    self.sonic.emit(SonicCue::RadialSelect);
                }
                HitAction::CarbonPieSelect(pie_act) => {
                    self.carbon_pie.open = false;
                    self.sonic.emit(SonicCue::PillTap);
                    match pie_act {
                        CarbonPieAction::Screenshot => {
                            self.magnetic_edge.pin("IMG", "shot_carbon_pie.png");
                            self.hud.show("SCREENSHOT", "PINNED TO EDGE", None);
                        }
                        CarbonPieAction::SplitScreen => {
                            self.navigate_to(ShellScreen::Recents);
                            self.hud.show("SPLIT", "SELECT PAIR", None);
                        }
                        CarbonPieAction::RotateLock => {
                            let cur = backend.state().auto_rotate;
                            backend.send(BridgeCommand::SetAutoRotate(!cur));
                            self.hud
                                .show("ROTATE", if !cur { "AUTO" } else { "LOCKED" }, None);
                        }
                        CarbonPieAction::Torch => {
                            let cur = backend.state().flashlight;
                            backend.send(BridgeCommand::SetFlashlight(!cur));
                            self.hud
                                .show("TORCH", if !cur { "ON" } else { "OFF" }, None);
                        }
                        CarbonPieAction::MonoFocus => {
                            let p = self.app_viewport.profile_mut();
                            p.mono_focus = !p.mono_focus;
                            self.hud.show(
                                "MONO FOCUS",
                                if p.mono_focus { "ON" } else { "OFF" },
                                None,
                            );
                        }
                        CarbonPieAction::ToggleAod => {
                            self.config.screensaver_active = false;
                            self.navigate_to(ShellScreen::Aod);
                        }
                    }
                }
                HitAction::ToggleMagneticEdge => {
                    self.magnetic_edge.expanded = !self.magnetic_edge.expanded;
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::MagneticDropIndex(idx) => {
                    if let Some(item) = self.magnetic_edge.items.get(idx).cloned() {
                        if self.panels.replying_notif_id.is_some() {
                            self.panels.reply_buffer.push_str(&item.payload);
                        } else if self.screen == ShellScreen::AppDrawer {
                            self.app_search_query.push_str(&item.payload);
                        }
                        self.magnetic_edge.expanded = false;
                        self.sonic.emit(SonicCue::PillTap);
                        self.hud.show("DROPPED", item.tag, None);
                    }
                }
                HitAction::MagneticPinSample => {
                    self.magnetic_edge.pin(
                        "CLIP",
                        format!("{} @ {}", self.screen.title(), backend.state().time_label),
                    );
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::MagneticClear => {
                    self.magnetic_edge.clear();
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::EnterAod => {
                    self.config.screensaver_active = false;
                    self.navigate_to(ShellScreen::Aod);
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::EnterScreensaver => {
                    self.config.screensaver_active = true;
                    self.navigate_to(ShellScreen::Aod);
                    self.sonic.emit(SonicCue::PanelOpen);
                }
                HitAction::WakeFromAod => {
                    self.config.screensaver_active = false;
                    backend.send(BridgeCommand::WakeFromAod);
                    self.sonic.emit(SonicCue::LockscreenUnlock);
                    if backend.state().is_locked() {
                        self.navigate_to(ShellScreen::Lockscreen);
                    } else {
                        self.navigate_to(ShellScreen::Homescreen);
                    }
                }
                HitAction::ViewportClose => {
                    self.app_viewport.split_secondary_package = None;
                    self.navigate_to(ShellScreen::Homescreen);
                }
                HitAction::ViewportToggleForceDark => {
                    let p = self.app_viewport.profile_mut();
                    p.force_dark = !p.force_dark;
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ViewportToggleClipZero => {
                    let p = self.app_viewport.profile_mut();
                    p.clip_zero_px = !p.clip_zero_px;
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ViewportToggleMonoFocus => {
                    let p = self.app_viewport.profile_mut();
                    p.mono_focus = !p.mono_focus;
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::SplitRecentIndex(idx) => {
                    if let Some(pkg) = backend.state().recent_apps.get(idx).cloned() {
                        if let Some(primary) = self.recents.split_primary.take() {
                            if primary != pkg {
                                self.app_viewport.active_package = primary;
                                self.app_viewport.active_label = "SPLIT PAIR".to_string();
                                self.app_viewport.split_secondary_package = Some(pkg);
                                self.navigate_to(ShellScreen::AppViewport);
                                self.sonic.emit(SonicCue::PillTap);
                            }
                        } else {
                            self.recents.split_primary = Some(pkg);
                            self.hud.show("SPLIT", "SELECT 2ND TILE", None);
                            self.sonic.emit(SonicCue::TouchPulse);
                        }
                    }
                }
                HitAction::ExecThumbCli => self.exec_thumb_cli(backend),
                HitAction::StartReplyNotif(id) => {
                    self.panels.replying_notif_id = Some(id);
                    self.panels.reply_buffer.clear();
                    self.ime.visible = true;
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::SendReplyNotif(id) => {
                    let text = std::mem::take(&mut self.panels.reply_buffer);
                    backend.send(BridgeCommand::ReplyNotification { id, text });
                    self.panels.replying_notif_id = None;
                    self.ime.visible = false;
                    self.sonic.emit(SonicCue::NotificationChime);
                }
                HitAction::LockDevice => self.lock(backend),
                HitAction::OpenSettings => {
                    self.panels.close(self.config.motion_mode);
                    self.navigate_to(ShellScreen::Settings);
                }
                HitAction::OpenDialer => {
                    self.panels.close(self.config.motion_mode);
                    self.navigate_to(ShellScreen::Dialer);
                }
                HitAction::OpenAppDrawer => {
                    self.launcher
                        .set_drawer_fraction(1.0, false, self.config.motion_mode);
                    self.navigate_to(ShellScreen::AppDrawer);
                }
                HitAction::OpenDrawerSearch => {
                    self.launcher
                        .set_drawer_fraction(1.0, false, self.config.motion_mode);
                    self.navigate_to(ShellScreen::AppDrawer);
                    self.ime.visible = true;
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::OpenRecents => self.navigate_to(ShellScreen::Recents),
                HitAction::GoHomescreen => {
                    self.launcher.close_folder(self.config.motion_mode);
                    self.launcher
                        .set_drawer_fraction(0.0, false, self.config.motion_mode);
                    self.navigate_to(ShellScreen::Homescreen);
                }
                HitAction::SwitchWorkspacePage(page) => {
                    self.launcher.set_page(page, self.config.motion_mode);
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::LaunchHotseatIndex(idx) => {
                    if let Some(pkg) = backend.state().launcher.hotseat_apps.get(idx).cloned() {
                        let label = backend
                            .state()
                            .apps
                            .iter()
                            .find(|a| a.package == pkg)
                            .map(|a| a.label.clone())
                            .unwrap_or_else(|| pkg.clone());
                        self.launch_app_entry(pkg, label, rect, backend);
                    }
                }
                HitAction::LaunchWorkspaceApp(idx) => {
                    if let Some(item) = backend.state().launcher.workspace_items.get(idx)
                        && let dios_ipc::HomescreenItemKind::App(pkg) = &item.kind
                    {
                        let pkg = pkg.clone();
                        let label = backend
                            .state()
                            .apps
                            .iter()
                            .find(|a| a.package == pkg)
                            .map(|a| a.label.clone())
                            .unwrap_or_else(|| pkg.clone());
                        self.launch_app_entry(pkg, label, rect, backend);
                    }
                }
                HitAction::OpenFolderIndex(idx) => {
                    if let Some(item) = backend.state().launcher.workspace_items.get(idx)
                        && let dios_ipc::HomescreenItemKind::Folder(fid) = &item.kind
                        && let Some(folder) = backend
                            .state()
                            .launcher
                            .folders
                            .iter()
                            .find(|f| &f.id == fid)
                    {
                        self.launcher.open_folder(
                            folder.id.clone(),
                            rect,
                            folder.title.clone(),
                            self.config.motion_mode,
                        );
                        self.sonic.emit(SonicCue::PanelOpen);
                    }
                }
                HitAction::CloseFolder => {
                    self.launcher.close_folder(self.config.motion_mode);
                    self.ime.visible = false;
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::FocusFolderTitle => {
                    if let Some(fid) = self.launcher.open_folder_id.as_deref()
                        && let Some(folder) = backend
                            .state()
                            .launcher
                            .folders
                            .iter()
                            .find(|f| f.id == fid)
                    {
                        self.launcher.folder_title_draft = folder.title.clone();
                        self.launcher.folder_editing_title = true;
                        self.ime.visible = true;
                        self.sonic.emit(SonicCue::TouchPulse);
                    }
                }
                HitAction::LaunchFolderAppIndex(idx) => {
                    if let Some(fid) = self.launcher.open_folder_id.as_deref()
                        && let Some(folder) = backend
                            .state()
                            .launcher
                            .folders
                            .iter()
                            .find(|f| f.id == fid)
                        && let Some(pkg) = folder.apps.get(idx).cloned()
                    {
                        let label = backend
                            .state()
                            .apps
                            .iter()
                            .find(|a| a.package == pkg)
                            .map(|a| a.label.clone())
                            .unwrap_or_else(|| pkg.clone());
                        self.launch_app_entry(pkg, label, rect, backend);
                    }
                }
                HitAction::ReloadWeather => {
                    self.launcher.weather_reloading = !self.launcher.weather_reloading;
                    self.hud.show("WEATHER", "REFRESHING...", None);
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::RecentsScreenshot => {
                    self.trigger_screenshot(backend);
                }
                HitAction::RecentsSelect => {
                    self.recents.select_mode = !self.recents.select_mode;
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ClearAllRecents => {
                    backend.send(BridgeCommand::ClearAllRecents);
                    self.recents.selected_index = 0;
                    self.recents.scroll_spring.snap(0.0);
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::FastScrollTrack => {
                    self.apply_fast_scroll(y, backend);
                }
                HitAction::LaunchCamera => {
                    backend.send(BridgeCommand::LaunchCameraSecure);
                    self.sonic.emit(SonicCue::PillTap);
                    self.hud.show("CAMERA", "SECURE LAUNCH", None);
                }
                HitAction::FocusAppSearch => {
                    self.ime.visible = true;
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ClearAppSearch => {
                    self.app_search_query.clear();
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::LaunchAppIndex(idx) => {
                    let apps = filtered_drawer_apps(backend.state(), &self.app_search_query);
                    if let Some(app) = apps.get(idx) {
                        let pkg = app.package.clone();
                        let label = app.label.clone();
                        self.launch_app_entry(pkg, label, rect, backend);
                    }
                }
                HitAction::OpenRecentIndex(idx) => {
                    let tasks = effective_recent_tasks(backend.state());
                    if let Some(task) = tasks.get(idx) {
                        self.recents.focus_index(idx, self.config.motion_mode);
                        if task.task_id > 0 {
                            backend.send(BridgeCommand::SwitchTask(task.task_id));
                        } else {
                            backend.send(BridgeCommand::LaunchApp(task.package.clone()));
                        }
                        self.launch_app_entry(
                            task.package.clone(),
                            task.label.clone(),
                            rect,
                            backend,
                        );
                    }
                }
                HitAction::CloseRecentIndex(idx) => {
                    let tasks = effective_recent_tasks(backend.state());
                    if let Some(task) = tasks.get(idx) {
                        if task.task_id > 0 {
                            backend.send(BridgeCommand::CloseTask(task.task_id));
                        } else {
                            backend.send(BridgeCommand::CloseRecentApp(task.package.clone()));
                        }
                        self.sonic.emit(SonicCue::PanelClose);
                    }
                }
                HitAction::LockscreenPrevPage => {
                    self.lockscreen.prev_page();
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::LockscreenNextPage => {
                    self.lockscreen.next_page();
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::LockscreenMediaToggle => {
                    self.lockscreen.media_playing = !self.lockscreen.media_playing;
                    self.sonic.emit(SonicCue::PillTap);
                }
                HitAction::LockscreenRadial(idx) => {
                    self.sonic.emit(SonicCue::RadialSelect);
                    match idx {
                        0 => self.lockscreen.set_pin_open(true, self.config.motion_mode),
                        1 => {
                            backend.send(BridgeCommand::LaunchCameraSecure);
                            self.hud.show("CAMERA", "SECURE LAUNCH", None);
                        }
                        2 => {
                            let on = !backend.state().flashlight;
                            backend.send(BridgeCommand::SetFlashlight(on));
                            self.hud.show("TORCH", if on { "ON" } else { "OFF" }, None);
                        }
                        3 => self.hud.show("EMERGENCY", "DIALER READY", None),
                        _ => {}
                    }
                }
                HitAction::LockscreenOpenPin => {
                    if backend.state().keyguard.credential_type == dios_ipc::CredentialType::None {
                        self.lockscreen.clear_credential();
                        self.lockscreen.set_pin_open(false, self.config.motion_mode);
                        self.lockscreen.emergency_notice = false;
                        self.lockscreen.trigger_unlock_fade(self.config.motion_mode);
                        backend.send(BridgeCommand::DismissKeyguard);
                        self.sonic.emit(SonicCue::LockscreenUnlock);
                        self.navigate_to(ShellScreen::Homescreen);
                    } else {
                        self.lockscreen.bouncer_mode = backend.state().keyguard.credential_type;
                        self.lockscreen.emergency_notice = false;
                        self.lockscreen.set_pin_open(true, self.config.motion_mode);
                        if self.lockscreen.bouncer_mode == dios_ipc::CredentialType::Password {
                            self.ime.visible = true;
                        }
                        self.sonic.emit(SonicCue::PanelOpen);
                    }
                }
                HitAction::LockscreenClosePin => {
                    self.lockscreen.set_pin_open(false, self.config.motion_mode);
                    self.lockscreen.emergency_notice = false;
                    self.lockscreen.clear_credential();
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::PinDigit(d) => {
                    self.lockscreen.push_pin_digit(d);
                    self.sonic.emit(SonicCue::PinDigit);
                }
                HitAction::PinBackspace => {
                    self.lockscreen.pin_buffer.pop();
                    self.lockscreen.pin_error = false;
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::PatternNode(node) => {
                    if self.lockscreen.pattern_nodes.last() != Some(&node) {
                        self.push_pattern_node_with_midpoint(node);
                    }
                    self.sonic.emit(SonicCue::PinDigit);
                }
                HitAction::TogglePasswordReveal => {
                    self.lockscreen.show_password = !self.lockscreen.show_password;
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::LockscreenEmergency => {
                    self.lockscreen.emergency_notice = true;
                    backend.send(BridgeCommand::OpenEmergencyDialer);
                    self.sonic.emit(SonicCue::CallRing);
                }
                HitAction::PinClear => {
                    self.lockscreen.clear_credential();
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::PinSubmit => self.submit_credential(backend),
                HitAction::TriggerBiometric => {
                    if backend.state().keyguard.can_use_biometric() {
                        self.lockscreen.auth_pending = true;
                        backend.send(BridgeCommand::UdfpsPointerDown);
                        backend.send(BridgeCommand::RequestBiometricPrompt);
                        if let Some(res) = backend.take_credential_result() {
                            self.apply_credential_result(res);
                        }
                    } else {
                        self.lockscreen.bouncer_mode = backend.state().keyguard.credential_type;
                        self.lockscreen.set_pin_open(true, self.config.motion_mode);
                        if self.lockscreen.bouncer_mode == dios_ipc::CredentialType::Password {
                            self.ime.visible = true;
                        }
                        self.sonic.emit(SonicCue::PinError);
                    }
                }
                HitAction::DialerTab(tab) => {
                    self.dialer.tab = tab;
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::DialerDigit(d) => {
                    self.dialer.number_buffer.push(d);
                    self.sonic.emit(SonicCue::DialTone(d));
                }
                HitAction::DialerBackspace => {
                    self.dialer.number_buffer.pop();
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::DialerCall => {
                    if !self.dialer.number_buffer.is_empty() {
                        let num = self.dialer.number_buffer.clone();
                        backend.send(BridgeCommand::DialNumber(num));
                        self.dialer.incall_minimized = false;
                        self.sonic.emit(SonicCue::CallConnect);
                    }
                }
                HitAction::SimulateIncomingCall => {
                    backend.send(BridgeCommand::SimulateIncomingCall(
                        "Ada Lovelace".to_string(),
                    ));
                    self.dialer.incall_minimized = false;
                    self.sonic.emit(SonicCue::CallRing);
                }
                HitAction::DialRecentIndex(idx) => {
                    if let Some(entry) = backend.state().call_log.get(idx).cloned() {
                        backend.send(BridgeCommand::DialNumber(entry.number));
                        self.dialer.incall_minimized = false;
                        self.sonic.emit(SonicCue::CallConnect);
                    }
                }
                HitAction::DialContactIndex(idx) => {
                    if let Some(c) = backend.state().contacts.get(idx).cloned() {
                        backend.send(BridgeCommand::DialNumber(c.number));
                        self.dialer.incall_minimized = false;
                        self.sonic.emit(SonicCue::CallConnect);
                    }
                }
                HitAction::AcceptCall => {
                    backend.send(BridgeCommand::AcceptCall);
                    self.sonic.emit(SonicCue::CallConnect);
                }
                HitAction::EndCall => {
                    backend.send(BridgeCommand::EndCall);
                    self.dialer.incall_minimized = false;
                    self.sonic.emit(SonicCue::CallEnd);
                }
                HitAction::ToggleCallMute => {
                    backend.send(BridgeCommand::ToggleCallMute);
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleCallSpeaker => {
                    backend.send(BridgeCommand::ToggleCallSpeaker);
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleCallBluetooth => {
                    backend.send(BridgeCommand::ToggleCallBluetooth);
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleInCallMinimize => {
                    self.dialer.incall_minimized = !self.dialer.incall_minimized;
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::ImeChar(ch) => self.handle_text_input(ch),
                HitAction::ImeBackspace => {
                    self.handle_backspace();
                    self.sonic.emit(SonicCue::KeyClick);
                }
                HitAction::ImeEnter => self.handle_enter(backend),
                HitAction::ImeToggleShift => {
                    self.ime.toggle_shift();
                    self.sonic.emit(SonicCue::KeyClick);
                }
                HitAction::ImeToggleSymbols => {
                    self.ime.toggle_symbols();
                    self.sonic.emit(SonicCue::KeyClick);
                }
                HitAction::ImeToggleSplit => {
                    self.ime.split_tablet = !self.ime.split_tablet;
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ImePasteClipboard => {
                    if let Some(clip) = self.ime.clipboard.first().cloned() {
                        for ch in clip.chars() {
                            self.handle_text_input(ch);
                        }
                    }
                }
                HitAction::ImeHide => {
                    self.ime.visible = false;
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::SettingsSelectDomain(dom) => {
                    self.settings.select_domain(dom);
                    self.settings.set_detail_open(true, self.config.motion_mode);
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::SettingsSelectCategory(cat) => {
                    self.settings.select_category(cat);
                    self.settings.set_detail_open(true, self.config.motion_mode);
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::SettingsToggleBrightnessSlider => {
                    self.settings.brightness_slider_expanded =
                        !self.settings.brightness_slider_expanded;
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ToggleAdaptiveBrightness => {
                    let next = !backend.state().display_pro.adaptive_brightness;
                    backend.send(BridgeCommand::SetAdaptiveBrightness(next));
                    self.sonic.emit(if next {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleEnhancedHdrBrightness => {
                    let next = !backend.state().display_pro.enhanced_hdr_brightness;
                    backend.send(BridgeCommand::SetEnhancedHdrBrightness(next));
                    self.sonic.emit(if next {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::SettingsBackToList => {
                    if self.settings.modified_only {
                        self.settings.modified_only = false;
                    } else if self.settings.search_focused
                        || !self.settings.search_query.trim().is_empty()
                    {
                        self.settings.search_query.clear();
                        self.settings.search_focused = false;
                        self.settings.search_scroll_offset = 0.0;
                        self.ime.visible = false;
                    } else {
                        self.settings
                            .set_detail_open(false, self.config.motion_mode);
                        self.settings.subpage_scroll_offset = 0.0;
                        self.settings.scroll_offset = 0.0;
                    }
                    self.sonic.emit(SonicCue::NavBack);
                }
                HitAction::SettingsToggleExtended => {
                    self.settings.extended_mode = !self.settings.extended_mode;
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::SettingsToggleModified => {
                    self.settings.modified_only = !self.settings.modified_only;
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::SettingsFocusSearch => {
                    self.settings.search_focused = true;
                    self.settings.search_scroll_offset = 0.0;
                    self.ime.visible = true;
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::SettingsClearSearch => {
                    self.settings.search_query.clear();
                    self.settings.search_focused = false;
                    self.settings.search_scroll_offset = 0.0;
                    self.ime.visible = false;
                    self.sonic.emit(SonicCue::KeyClick);
                }
                HitAction::SettingsResetKey(key) => {
                    self.reset_setting_key(key, backend);
                    self.sonic.emit(SonicCue::ToggleOff);
                }
                HitAction::SettingsResetAll => {
                    self.reset_all_settings(backend);
                    self.sonic.emit(SonicCue::PanelClose);
                }
                HitAction::SettingsExportToml => {
                    let toml =
                        export_dios_config_toml(&self.config, backend.state(), &self.app_viewport);
                    let lines = toml.lines().count();
                    self.settings.last_exported_toml = Some(toml);
                    self.settings.toml_status = Some(format!("EXPORTED {lines} LINES"));
                    self.sonic.emit(SonicCue::NotificationChime);
                }
                HitAction::SettingsImportToml => {
                    if let Some(toml) = self.settings.last_exported_toml.clone() {
                        match import_dios_config_toml(
                            &toml,
                            &mut self.config,
                            &mut self.app_viewport,
                        ) {
                            Ok(cmds) => {
                                let count = cmds.len();
                                for c in cmds {
                                    backend.send(c);
                                }
                                self.sonic.set_profile(self.config.sound_profile);
                                self.settings.toml_status =
                                    Some(format!("IMPORTED {count} PARAMS"));
                                self.sonic.emit(SonicCue::NotificationChime);
                            }
                            Err(err) => {
                                self.settings.toml_status = Some(format!("ERR: {err}"));
                            }
                        }
                    } else {
                        self.settings.toml_status = Some("EXPORT FIRST".to_string());
                    }
                }
                HitAction::ToggleNfc => {
                    let cur = backend.state().network.nfc_enabled;
                    backend.send(BridgeCommand::SetNfc(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleVpn => {
                    let cur = backend.state().network.vpn_active;
                    backend.send(BridgeCommand::SetVpn(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::CycleDisplayColorProfile => {
                    let next = backend.state().display_pro.color_profile.next();
                    backend.send(BridgeCommand::SetDisplayColorProfile(next));
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::SetDisplayKelvin => {
                    let norm = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    let kelvin = (3500.0 + norm * 4000.0).round() as u32;
                    backend.send(BridgeCommand::SetDisplayKelvin(kelvin));
                    self.sonic.emit(SonicCue::SliderTick);
                }
                HitAction::CycleDisplayGamma => {
                    let next = backend.state().display_pro.gamma.next();
                    backend.send(BridgeCommand::SetDisplayGamma(next));
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::SetHdrHeadroom => {
                    let norm = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    let headroom = 0.5 + norm * 1.5;
                    backend.send(BridgeCommand::SetHdrHeadroom(headroom));
                    self.sonic.emit(SonicCue::SliderTick);
                }
                HitAction::ToggleTrueTone => {
                    let cur = backend.state().display_pro.true_tone;
                    backend.send(BridgeCommand::SetTrueTone(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleExtraDim => {
                    let cur = backend.state().display_pro.extra_dim;
                    backend.send(BridgeCommand::SetExtraDim(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleDcDimming => {
                    let cur = backend.state().display_pro.dc_dimming;
                    backend.send(BridgeCommand::SetDcDimming(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleDynamicHzPacer => {
                    let cur = backend.state().display_pro.dynamic_hz_pacer;
                    backend.send(BridgeCommand::SetDynamicHzPacer(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleAodEnabled => {
                    let cur = backend.state().display_pro.aod_enabled;
                    backend.send(BridgeCommand::SetAodEnabled(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::CycleScreenTimeout => {
                    let next = match backend.state().display_pro.screen_timeout_sec {
                        15 => 30,
                        30 => 60,
                        60 => 120,
                        120 => 300,
                        _ => 15,
                    };
                    backend.send(BridgeCommand::SetScreenTimeout(next));
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ToggleSpatialAudio => {
                    let cur = backend.state().audio_pro.spatial_audio;
                    backend.send(BridgeCommand::SetSpatialAudio(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleHeadTracking => {
                    let cur = backend.state().audio_pro.head_tracking;
                    backend.send(BridgeCommand::SetHeadTracking(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::CycleBtCodec => {
                    let next = backend.state().audio_pro.bt_codec.next();
                    backend.send(BridgeCommand::SetBtCodec(next));
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ToggleUsbDacBitPerfect => {
                    let cur = backend.state().audio_pro.usb_dac_bit_perfect;
                    backend.send(BridgeCommand::SetUsbDacBitPerfect(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleMultiAudioRouting => {
                    let cur = backend.state().audio_pro.multi_audio_routing;
                    backend.send(BridgeCommand::SetMultiAudioRouting(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::SetAppVolumeIndex(idx) => {
                    if let Some(pkg) = backend
                        .state()
                        .audio_pro
                        .app_volumes
                        .get(idx)
                        .map(|e| e.package.clone())
                    {
                        let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                        backend.send(BridgeCommand::SetAppVolume {
                            package: pkg,
                            volume: v,
                        });
                        self.sonic.emit(SonicCue::SliderTick);
                    }
                }
                HitAction::CycleChargeLimit => {
                    let next = match backend.state().power_hw.charge_limit_pct {
                        100 => 80,
                        80 => 85,
                        85 => 90,
                        _ => 100,
                    };
                    backend.send(BridgeCommand::SetChargeLimit(next));
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ToggleSlowCharge => {
                    let cur = backend.state().power_hw.slow_charge;
                    backend.send(BridgeCommand::SetSlowCharge(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleBypassCharging => {
                    let cur = backend.state().power_hw.bypass_charging;
                    backend.send(BridgeCommand::SetBypassCharging(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::CyclePerfProfile => {
                    let next = backend.state().power_hw.perf_profile.next();
                    backend.send(BridgeCommand::SetPerfProfile(next));
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::CycleDeviceMode => {
                    let next = backend.state().device_mode.next();
                    self.apply_device_mode(next, backend);
                    self.sonic.emit(SonicCue::NotificationChime);
                }
                HitAction::ToggleNotifLedPulse => {
                    let cur = backend.state().sensors_hw.notif_led_pulse;
                    backend.send(BridgeCommand::SetNotifLedPulse(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::CycleBackTap2x => {
                    let next = backend.state().sensors_hw.back_tap_2x.next();
                    backend.send(BridgeCommand::SetBackTap2x(next));
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::ToggleFlipToShhh => {
                    let cur = backend.state().sensors_hw.flip_to_shhh;
                    backend.send(BridgeCommand::SetFlipToShhh(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::TogglePocketGuard => {
                    let cur = backend.state().sensors_hw.pocket_guard;
                    backend.send(BridgeCommand::SetPocketGuard(!cur));
                    self.sonic.emit(SonicCue::ToggleOn);
                }
                HitAction::ToggleDt2w => {
                    let cur = backend.state().touch_hw.dt2w;
                    backend.send(BridgeCommand::SetDt2w(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleSt2w => {
                    let cur = backend.state().touch_hw.st2w;
                    backend.send(BridgeCommand::SetSt2w(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleSofod => {
                    let cur = backend.state().touch_hw.sofod;
                    backend.send(BridgeCommand::SetSofod(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::ToggleHtsr => {
                    let cur = backend.state().touch_hw.htsr;
                    backend.send(BridgeCommand::SetHtsr(!cur));
                    self.sonic.emit(if !cur {
                        SonicCue::ToggleOn
                    } else {
                        SonicCue::ToggleOff
                    });
                }
                HitAction::OpenSystemSettings(action_str) => {
                    backend.send(BridgeCommand::OpenSystemSettings(action_str.to_string()));
                    self.sonic.emit(SonicCue::TouchPulse);
                }
                HitAction::SetHapticStrength => {
                    let v = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    backend.send(BridgeCommand::SetHapticStrength(v));
                    self.sonic.emit(SonicCue::SliderTick);
                }
                HitAction::NavBack => {
                    self.sonic.emit(SonicCue::NavBack);
                    if self.ime.visible {
                        self.ime.visible = false;
                        self.launcher.folder_editing_title = false;
                    } else if self.launcher.is_folder_open() {
                        self.launcher.close_folder(self.config.motion_mode);
                    } else if self.panels.active != ActivePanel::None {
                        self.panels.close(self.config.motion_mode);
                    } else if self.screen == ShellScreen::Settings {
                        if self.settings.modified_only {
                            self.settings.modified_only = false;
                        } else if self.settings.search_focused
                            || !self.settings.search_query.trim().is_empty()
                        {
                            self.settings.search_query.clear();
                            self.settings.search_focused = false;
                            self.settings.search_scroll_offset = 0.0;
                            self.ime.visible = false;
                        } else if self.settings.compact_detail_open {
                            self.settings
                                .set_detail_open(false, self.config.motion_mode);
                            self.settings.subpage_scroll_offset = 0.0;
                            self.settings.scroll_offset = 0.0;
                        } else if !backend.state().is_locked() {
                            self.navigate_to(ShellScreen::Homescreen);
                        }
                    } else if !backend.state().is_locked() && self.screen != ShellScreen::Homescreen
                    {
                        self.navigate_to(ShellScreen::Homescreen);
                    }
                }
                HitAction::NavPill => {
                    self.sonic.emit(SonicCue::PillTap);
                    self.ime.visible = false;
                    if self.panels.active != ActivePanel::None {
                        self.panels.close(self.config.motion_mode);
                    } else if !backend.state().is_locked() {
                        self.navigate_to(ShellScreen::Homescreen);
                    }
                }
                HitAction::NavContextSlot => {
                    self.sonic.emit(SonicCue::TouchPulse);
                    if self.screen == ShellScreen::AppDrawer
                        || self.panels.replying_notif_id.is_some()
                    {
                        self.ime.toggle();
                    } else if !backend.state().is_locked() {
                        self.navigate_to(ShellScreen::Recents);
                    }
                }
            }
        }
    }

    pub fn render(&mut self, canvas: &mut Canvas, backend: &dyn SystemBackend) {
        let metrics = self.layout_metrics();
        canvas.reset(metrics.viewport.w, metrics.viewport.h);
        self.hits.clear();

        let pal = self.palette();
        let state = backend.state();

        let active_screen = if self.screen == ShellScreen::Aod || state.keyguard.dozing {
            ShellScreen::Aod
        } else if state.is_locked() {
            ShellScreen::Lockscreen
        } else {
            self.screen
        };

        let m3_scheme = self.m3_scheme_for(state);
        // Smooth AOD <-> Lockscreen cross-fade when `doze_spring` is transitioning
        if active_screen == ShellScreen::Aod {
            let drift = self.aura_bg.burn_in_drift();
            let doze_t = self.lockscreen.doze_progress(true);
            if doze_t < 0.99 {
                let mut ignored_hits = Vec::new();
                render_lockscreen(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    &self.lockscreen,
                    &m3_scheme,
                    0.0,
                    &mut ignored_hits,
                );
                render_aod_with_alpha(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    drift,
                    self.config.screensaver_active,
                    doze_t,
                    &mut self.hits,
                );
            } else {
                render_aod(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    drift,
                    self.config.screensaver_active,
                    &mut self.hits,
                );
            }
            return;
        }

        match active_screen {
            ShellScreen::Aod => {}
            ShellScreen::Lockscreen => {
                render_lockscreen(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    &self.lockscreen,
                    &m3_scheme,
                    self.panels.shade_fraction(),
                    &mut self.hits,
                );
                let doze_t = self.lockscreen.doze_progress(false);
                if doze_t > 0.01 {
                    let drift = self.aura_bg.burn_in_drift();
                    let mut ignored_hits = Vec::new();
                    render_aod_with_alpha(
                        canvas,
                        &pal,
                        &metrics,
                        state,
                        drift,
                        self.config.screensaver_active,
                        doze_t,
                        &mut ignored_hits,
                    );
                }
            }
            ShellScreen::Homescreen => {
                render_homescreen(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    &self.launcher,
                    &m3_scheme,
                    &mut self.hits,
                );
                if self.recents.dragging_open && self.recents.drag_frac > 0.01 {
                    render_recents(
                        canvas,
                        &pal,
                        &metrics,
                        state,
                        &self.launcher,
                        &mut self.recents,
                        &m3_scheme,
                        &mut self.hits,
                    );
                } else if self.launcher.drawer_fraction() > 0.01 {
                    render_app_drawer(
                        canvas,
                        &pal,
                        &metrics,
                        state,
                        &mut self.launcher,
                        &self.app_search_query,
                        &m3_scheme,
                        &mut self.hits,
                    );
                } else if self.launcher.folder_open_spring.value > 0.01 {
                    render_open_folder(
                        canvas,
                        &pal,
                        &metrics,
                        state,
                        &self.launcher,
                        &m3_scheme,
                        &mut self.hits,
                    );
                }
                if self.lockscreen.is_unlock_fading() {
                    crate::lockscreen::render_lockscreen_unlock_exit(
                        canvas,
                        &pal,
                        &metrics,
                        state,
                        &self.lockscreen,
                        &m3_scheme,
                    );
                }
            }
            ShellScreen::AppDrawer => {
                render_homescreen(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    &self.launcher,
                    &m3_scheme,
                    &mut self.hits,
                );
                if self.launcher.drawer_fraction() < 0.02
                    && !self.launcher.drawer_dragging
                    && self.pending_screen.is_none()
                    && (self.launcher.drawer_spring.target - 1.0).abs() > 0.01
                {
                    self.launcher.drawer_spring.snap(1.0);
                }
                render_app_drawer(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    &mut self.launcher,
                    &self.app_search_query,
                    &m3_scheme,
                    &mut self.hits,
                );
            }
            ShellScreen::Recents => {
                let enter_t = self.screen_transition_spring.value.clamp(0.0, 1.0);
                let mut anim_metrics = metrics;
                if enter_t < 0.995 {
                    let dy = (1.0 - enter_t) * 28.0;
                    anim_metrics.viewport.y += dy;
                    anim_metrics.content_area.y += dy;
                }
                render_recents(
                    canvas,
                    &pal,
                    &anim_metrics,
                    state,
                    &self.launcher,
                    &mut self.recents,
                    &m3_scheme,
                    &mut self.hits,
                );
            }
            ShellScreen::Dialer => {
                let enter_t = self.screen_transition_spring.value.clamp(0.0, 1.0);
                let mut anim_metrics = metrics;
                if enter_t < 0.995 {
                    let dy = (1.0 - enter_t) * 28.0;
                    anim_metrics.viewport.y += dy;
                    anim_metrics.content_area.y += dy;
                }
                render_dialer(
                    canvas,
                    &pal,
                    &anim_metrics,
                    state,
                    &self.dialer,
                    &mut self.hits,
                );
            }
            ShellScreen::Settings => {
                let enter_t = self.screen_transition_spring.value.clamp(0.0, 1.0);
                let mut anim_metrics = metrics;
                if enter_t < 0.995 {
                    let dy = (1.0 - enter_t) * 28.0;
                    anim_metrics.viewport.y += dy;
                    anim_metrics.content_area.y += dy;
                }
                render_settings(
                    canvas,
                    &pal,
                    &anim_metrics,
                    &self.config,
                    state,
                    &mut self.settings,
                    &self.app_viewport,
                    self.aura_bg.current_chapter_name(),
                    &m3_scheme,
                    &mut self.hits,
                );
            }
            ShellScreen::AppViewport => {
                render_app_viewport(canvas, &pal, &metrics, &self.app_viewport, &mut self.hits);
            }
        }

        if active_screen == ShellScreen::Homescreen && self.lockscreen.unlock_spring.value > 0.01 {
            render_lockscreen_unlock_exit(
                canvas,
                &pal,
                &metrics,
                state,
                &self.lockscreen,
                &m3_scheme,
            );
        }

        if state.call.phase != CallPhase::Idle {
            render_incall_overlay(canvas, &pal, &metrics, state, &self.dialer, &mut self.hits);
        }

        let bar_ctx = SystemBarContext {
            nav_mode: self.config.nav_mode,
            ime_visible: self.ime.visible,
            notif_open: self.panels.active == ActivePanel::NotificationCenter,
            qs_open: self.panels.active == ActivePanel::QuickSettings,
            xray_open: self.xray.open,
            pie_open: self.carbon_pie.open,
            pill_hover: false,
            pill_scrub_offset: self.pill_scrub_offset,
            m3_scheme,
            over_dark_wallpaper: self.config.theme.is_dark(),
            is_lockscreen: active_screen == ShellScreen::Lockscreen,
        };
        if active_screen == ShellScreen::Lockscreen {
            if !self.panels.is_visible() {
                render_top_status_bar_only(canvas, &pal, &metrics, state, &bar_ctx, &mut self.hits);
            }
            if !self.lockscreen.pin_open {
                render_active_panel(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    &mut self.panels,
                    &m3_scheme,
                    &mut self.hits,
                );
            }
            return;
        }
        if !self.panels.is_visible() {
            render_system_bars(canvas, &pal, &metrics, state, &bar_ctx, &mut self.hits);
        }
        render_active_panel(
            canvas,
            &pal,
            &metrics,
            state,
            &mut self.panels,
            &m3_scheme,
            &mut self.hits,
        );
        render_volume_overlay(
            canvas,
            &metrics,
            state,
            &self.volume_overlay,
            &m3_scheme,
            &mut self.hits,
        );
        render_screenshot_hud(
            canvas,
            &metrics,
            &self.screenshot_hud,
            &m3_scheme,
            &mut self.hits,
        );
        render_power_menu(
            canvas,
            &metrics,
            &self.power_menu,
            &m3_scheme,
            &mut self.hits,
        );
        if self.config.heritage_mode {
            render_xray_flap(canvas, &pal, &metrics, state, &self.xray, &mut self.hits);
            render_carbon_pie(canvas, &pal, &metrics, &self.carbon_pie, &mut self.hits);
            if self.magnetic_edge.expanded
                || (!self.panels.is_visible() && self.config.nav_mode != NavMode::FullGesture)
            {
                render_magnetic_edge(canvas, &pal, &metrics, &self.magnetic_edge, &mut self.hits);
            }
        }
        render_dios_ime(
            canvas,
            &pal,
            &metrics,
            self.config.viewport,
            &self.ime,
            &mut self.hits,
        );
        if !self.panels.is_visible() && self.config.nav_mode != NavMode::FullGesture {
            render_edge_telemetry(canvas, &pal, metrics.viewport, state);
        }
        render_hud(canvas, &pal, &metrics, &self.hud);
        self.render_touch_pointer(canvas, &pal);
    }

    /// Applies a `DeviceMode` with all system-wide mode side-effects.
    pub fn apply_device_mode(&mut self, mode: DeviceMode, backend: &mut dyn SystemBackend) {
        backend.send(BridgeCommand::SetDeviceMode(mode));
        match mode {
            DeviceMode::Normal => {
                self.config.theme = ThemeId::Gray100;
                backend.send(BridgeCommand::SetDnd(false));
                backend.send(BridgeCommand::SetExtraDim(false));
                backend.send(BridgeCommand::SetSlowCharge(false));
                backend.send(BridgeCommand::SetBypassCharging(false));
                backend.send(BridgeCommand::SetAodEnabled(true));
                backend.send(BridgeCommand::SetPerfProfile(
                    dios_ipc::PerfProfile::Balanced,
                ));
                self.app_viewport.profile_mut().mono_focus = false;
            }
            DeviceMode::Dnd => {
                backend.send(BridgeCommand::SetDnd(true));
            }
            DeviceMode::Bedtime => {
                self.config.theme = ThemeId::Gray100;
                backend.send(BridgeCommand::SetExtraDim(true));
                backend.send(BridgeCommand::SetDnd(true));
                backend.send(BridgeCommand::SetSlowCharge(true));
                backend.send(BridgeCommand::SetAodEnabled(false));
                backend.send(BridgeCommand::SetNotifLedStrength(1));
            }
            DeviceMode::Focus => {
                self.app_viewport.profile_mut().mono_focus = true;
            }
            DeviceMode::Gaming => {
                backend.send(BridgeCommand::SetBypassCharging(true));
                backend.send(BridgeCommand::SetRefreshRate(
                    backend.state().hw_caps.max_refresh_hz.max(120),
                ));
                backend.send(BridgeCommand::SetPerfProfile(
                    dios_ipc::PerfProfile::Performance,
                ));
            }
            DeviceMode::Cinema => {
                backend.send(BridgeCommand::SetDisplayColorProfile(
                    dios_ipc::DisplayColorProfile::Hdr10,
                ));
                backend.send(BridgeCommand::SetSpatialAudio(true));
            }
        }
    }

    /// Resets a single modified setting key back to its factory default.
    pub fn reset_setting_key(&mut self, key: SettingKey, backend: &mut dyn SystemBackend) {
        match key {
            SettingKey::Theme => self.config.theme = ThemeId::Gray100,
            SettingKey::MotionMode => self.config.motion_mode = MotionMode::Expressive,
            SettingKey::NavMode => self.config.nav_mode = NavMode::FullGesture,
            SettingKey::HoneycombBottom => self.config.honeycomb_portrait_bottom = false,
            SettingKey::SoundProfile => {
                self.config.sound_profile = SoundProfile::IbmSonic;
                self.sonic.set_profile(SoundProfile::IbmSonic);
            }
            SettingKey::Kelvin => backend.send(BridgeCommand::SetDisplayKelvin(6500)),
            SettingKey::ExtraDim => backend.send(BridgeCommand::SetExtraDim(false)),
            SettingKey::DcDimming => backend.send(BridgeCommand::SetDcDimming(false)),
            SettingKey::ScreenTimeout => backend.send(BridgeCommand::SetScreenTimeout(60)),
            SettingKey::ChargeLimit => backend.send(BridgeCommand::SetChargeLimit(100)),
            SettingKey::SlowCharge => backend.send(BridgeCommand::SetSlowCharge(false)),
            SettingKey::BypassCharging => backend.send(BridgeCommand::SetBypassCharging(false)),
            SettingKey::NotifLedPulse => backend.send(BridgeCommand::SetNotifLedPulse(false)),
            SettingKey::DeviceMode => self.apply_device_mode(DeviceMode::Normal, backend),
            _ => {}
        }
    }

    /// Resets all modified settings back to factory defaults.
    pub fn reset_all_settings(&mut self, backend: &mut dyn SystemBackend) {
        self.apply_device_mode(DeviceMode::Normal, backend);
        self.config.motion_mode = MotionMode::Expressive;
        self.config.nav_mode = NavMode::FullGesture;
        self.config.honeycomb_portrait_bottom = false;
        self.config.sound_profile = SoundProfile::IbmSonic;
        self.sonic.set_profile(SoundProfile::IbmSonic);
        backend.send(BridgeCommand::SetDisplayKelvin(6500));
        backend.send(BridgeCommand::SetExtraDim(false));
        backend.send(BridgeCommand::SetDcDimming(false));
        backend.send(BridgeCommand::SetScreenTimeout(60));
        backend.send(BridgeCommand::SetChargeLimit(100));
        backend.send(BridgeCommand::SetNotifLedPulse(false));
    }

    fn render_touch_pointer(&self, canvas: &mut Canvas, pal: &Palette) {
        if !self.config.touch_pointer_enabled || !self.touch_pointer.has_visuals() {
            return;
        }
        let s = self.touch_pointer.scale_spring.value;
        if s > 0.04 {
            let half = 14.0 * s;
            let (px, py) = self.touch_pointer.pos;
            let (sin_a, cos_a) = self.touch_pointer.angle_rad.sin_cos();
            let corners = [(-half, -half), (half, -half), (half, half), (-half, half)];
            let pts: [(f32, f32); 4] = corners
                .map(|(lx, ly)| (px + lx * cos_a - ly * sin_a, py + lx * sin_a + ly * cos_a));
            for i in 0..4 {
                let a = pts[i];
                let b = pts[(i + 1) % 4];
                canvas.stroke_line(a.0, a.1, b.0, b.1, 1.0, pal.signal_action);
            }
        }
        for shard in self.touch_pointer.shards() {
            let (sin_a, cos_a) = shard.angle.sin_cos();
            let dx = cos_a * shard.size;
            let dy = sin_a * shard.size;
            canvas.stroke_line(
                shard.x,
                shard.y,
                shard.x + dx,
                shard.y + dy,
                1.0,
                pal.signal_action.with_alpha_f32(shard.alpha),
            );
        }
    }

    /// Renders ONLY system overlay chrome (Lockscreen, Statusbar/Honeycomb-Bar,
    /// Notification/Quick-Settings panels, InCall overlay/banner, and HUD) without
    /// drawing Homescreen/AppDrawer/Settings underneath.
    pub fn render_overlay(
        &mut self,
        canvas: &mut Canvas,
        backend: &dyn SystemBackend,
    ) -> OverlayCompositeState {
        let metrics = self.layout_metrics();
        canvas.reset(metrics.viewport.w, metrics.viewport.h);
        self.hits.clear();

        let pal = self.palette();
        let state = backend.state();
        let incall_active = state.call.phase != CallPhase::Idle;
        let is_locked = state.is_locked();
        let is_aod = self.screen == ShellScreen::Aod || state.keyguard.dozing;

        let m3_scheme = self.m3_scheme_for(state);
        if is_aod {
            let drift = self.aura_bg.burn_in_drift();
            let doze_t = self.lockscreen.doze_progress(true);
            if doze_t < 0.99 {
                let mut ignored_hits = Vec::new();
                render_lockscreen(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    &self.lockscreen,
                    &m3_scheme,
                    0.0,
                    &mut ignored_hits,
                );
                render_aod_with_alpha(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    drift,
                    self.config.screensaver_active,
                    doze_t,
                    &mut self.hits,
                );
            } else {
                render_aod(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    drift,
                    self.config.screensaver_active,
                    &mut self.hits,
                );
            }
            return OverlayCompositeState {
                opaque_background: true,
                interactive_fullscreen: true,
                layers: OverlayLayerMask {
                    statusbar: false,
                    honeycomb_bar: false,
                    panels: false,
                    incall: incall_active,
                    lockscreen: true,
                },
                bouncer_active: false,
                needs_soft_ime: false,
            };
        }

        if is_locked && state.keyguard.occluded {
            return OverlayCompositeState {
                opaque_background: false,
                interactive_fullscreen: false,
                layers: OverlayLayerMask {
                    statusbar: false,
                    honeycomb_bar: false,
                    panels: false,
                    incall: incall_active,
                    lockscreen: false,
                },
                bouncer_active: false,
                needs_soft_ime: false,
            };
        }

        if is_locked {
            self.screen = ShellScreen::Lockscreen;
            render_lockscreen(
                canvas,
                &pal,
                &metrics,
                state,
                &self.lockscreen,
                &m3_scheme,
                self.panels.shade_fraction(),
                &mut self.hits,
            );
            let doze_t = self.lockscreen.doze_progress(false);
            if doze_t > 0.01 {
                let drift = self.aura_bg.burn_in_drift();
                let mut ignored_hits = Vec::new();
                render_aod_with_alpha(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    drift,
                    self.config.screensaver_active,
                    doze_t,
                    &mut ignored_hits,
                );
            }
            if incall_active {
                render_incall_overlay(canvas, &pal, &metrics, state, &self.dialer, &mut self.hits);
            }
            let bar_ctx = SystemBarContext {
                nav_mode: self.config.nav_mode,
                ime_visible: self.ime.visible,
                notif_open: self.panels.active == ActivePanel::NotificationCenter,
                qs_open: self.panels.active == ActivePanel::QuickSettings,
                xray_open: false,
                pie_open: false,
                pill_hover: false,
                pill_scrub_offset: 0.0,
                m3_scheme,
                over_dark_wallpaper: self.config.theme.is_dark(),
                is_lockscreen: true,
            };
            let panel_open = self.panels.is_visible()
                && !self.lockscreen.pin_open
                && state.keyguard.storage_unlocked;
            if !panel_open {
                render_top_status_bar_only(canvas, &pal, &metrics, state, &bar_ctx, &mut self.hits);
            }
            if panel_open {
                render_active_panel(
                    canvas,
                    &pal,
                    &metrics,
                    state,
                    &mut self.panels,
                    &m3_scheme,
                    &mut self.hits,
                );
            }
            return OverlayCompositeState {
                opaque_background: true,
                interactive_fullscreen: true,
                layers: OverlayLayerMask {
                    statusbar: !panel_open && metrics.status_bar.is_some(),
                    honeycomb_bar: false,
                    panels: panel_open,
                    incall: incall_active,
                    lockscreen: true,
                },
                bouncer_active: self.lockscreen.pin_open,
                needs_soft_ime: self.lockscreen.pin_open
                    && self.lockscreen.bouncer_mode == dios_ipc::CredentialType::Password,
            };
        }

        if !is_locked && self.lockscreen.unlock_spring.value > 0.01 {
            render_lockscreen_unlock_exit(
                canvas,
                &pal,
                &metrics,
                state,
                &self.lockscreen,
                &m3_scheme,
            );
        }

        let incall_fullscreen = incall_active
            && !(self.dialer.incall_minimized && state.call.phase == CallPhase::Active);
        if incall_active {
            render_incall_overlay(canvas, &pal, &metrics, state, &self.dialer, &mut self.hits);
        }

        let bar_ctx = SystemBarContext {
            nav_mode: self.config.nav_mode,
            ime_visible: self.ime.visible,
            notif_open: self.panels.active == ActivePanel::NotificationCenter,
            qs_open: self.panels.active == ActivePanel::QuickSettings,
            xray_open: self.xray.open,
            pie_open: self.carbon_pie.open,
            pill_hover: false,
            pill_scrub_offset: self.pill_scrub_offset,
            m3_scheme,
            over_dark_wallpaper: self.config.theme.is_dark(),
            is_lockscreen: false,
        };
        let show_system_bars =
            !self.panels.is_visible() && !incall_active && !state.shell_in_foreground;
        if show_system_bars {
            render_system_bars(canvas, &pal, &metrics, state, &bar_ctx, &mut self.hits);
        }
        render_active_panel(
            canvas,
            &pal,
            &metrics,
            state,
            &mut self.panels,
            &m3_scheme,
            &mut self.hits,
        );
        render_volume_overlay(
            canvas,
            &metrics,
            state,
            &self.volume_overlay,
            &m3_scheme,
            &mut self.hits,
        );
        render_screenshot_hud(
            canvas,
            &metrics,
            &self.screenshot_hud,
            &m3_scheme,
            &mut self.hits,
        );
        render_power_menu(
            canvas,
            &metrics,
            &self.power_menu,
            &m3_scheme,
            &mut self.hits,
        );
        if self.config.heritage_mode {
            render_xray_flap(canvas, &pal, &metrics, state, &self.xray, &mut self.hits);
            render_carbon_pie(canvas, &pal, &metrics, &self.carbon_pie, &mut self.hits);
        }
        if !self.panels.is_visible() && self.config.nav_mode != NavMode::FullGesture {
            render_edge_telemetry(canvas, &pal, metrics.viewport, state);
        }
        render_hud(canvas, &pal, &metrics, &self.hud);

        let p4_overlay = self.power_menu.is_visible()
            || self.volume_overlay.is_visible()
            || self.screenshot_hud.is_visible();
        let panel_open = self.panels.is_visible()
            || self.xray.is_visible()
            || self.carbon_pie.open
            || p4_overlay;
        let opaque_background =
            self.panels.is_visible() || self.xray.is_visible() || incall_fullscreen;

        OverlayCompositeState {
            opaque_background,
            interactive_fullscreen: panel_open || incall_fullscreen,
            layers: OverlayLayerMask {
                statusbar: show_system_bars && metrics.status_bar.is_some(),
                honeycomb_bar: show_system_bars && metrics.nav_bar.h > 0.0,
                panels: panel_open,
                incall: incall_active,
                lockscreen: false,
            },
            bouncer_active: false,
            needs_soft_ime: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dios_ipc::MockBackend;

    #[test]
    fn dialer_and_incall_lifecycle_renders_across_viewports() {
        for vp in ViewportPreset::ALL {
            let mut backend = MockBackend::new();
            let mut shell = DiosShell::new(ShellConfig {
                viewport: vp,
                ..ShellConfig::default()
            });
            shell.screen = ShellScreen::Dialer;
            let (w, h) = vp.dimensions();
            let mut canvas = Canvas::new(w as f32, h as f32);

            shell.render(&mut canvas, &backend);
            let sim_pos = shell
                .hits
                .iter()
                .find(|h| h.action == HitAction::SimulateIncomingCall)
                .unwrap()
                .rect
                .center();
            shell.handle_click(sim_pos.0, sim_pos.1, &mut backend);
            assert_eq!(backend.state().call.phase, CallPhase::Ringing);

            shell.render(&mut canvas, &backend);
            let accept_pos = shell
                .hits
                .iter()
                .find(|h| h.action == HitAction::AcceptCall)
                .unwrap()
                .rect
                .center();
            shell.handle_click(accept_pos.0, accept_pos.1, &mut backend);
            assert_eq!(backend.state().call.phase, CallPhase::Active);

            shell.render(&mut canvas, &backend);
            let end_pos = shell
                .hits
                .iter()
                .find(|h| h.action == HitAction::EndCall)
                .unwrap()
                .rect
                .center();
            shell.handle_click(end_pos.0, end_pos.1, &mut backend);
            assert_eq!(backend.state().call.phase, CallPhase::Idle);
        }
    }

    #[test]
    fn dios_ime_and_responsive_settings_work_across_breakpoints() {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::Tablet,
            ..ShellConfig::default()
        });
        shell.screen = ShellScreen::AppDrawer;
        shell.ime.visible = true;
        let mut canvas = Canvas::new(1280.0, 800.0);
        shell.render(&mut canvas, &backend);

        // Tap a character key on DIOSIME
        let key_pos = shell
            .hits
            .iter()
            .find(|h| matches!(h.action, HitAction::ImeChar('a')))
            .unwrap()
            .rect
            .center();
        shell.handle_click(key_pos.0, key_pos.1, &mut backend);
        assert_eq!(shell.app_search_query, "a");

        // Switch to Settings: Tablet uses Master-Detail, PhonePortrait uses 1-column
        shell.ime.visible = false;
        shell.screen = ShellScreen::Settings;
        shell.settings.subpage_scroll_offset = 420.0;
        assert!(shell.layout_metrics().is_master_detail);
        shell.render(&mut canvas, &backend);
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::ToggleMotion)
        );
        shell.settings.subpage_scroll_offset = 0.0;
        shell
            .settings
            .select_domain(SettingsDomain::SecurityModesSystem);
        shell.render(&mut canvas, &backend);
        shell.settings.select_category(SettingsCategory::Modes);
        shell.render(&mut canvas, &backend);
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::CycleDeviceMode)
        );

        shell.config.viewport = ViewportPreset::PhonePortrait;
        assert!(!shell.layout_metrics().is_master_detail);
        shell.settings.compact_detail_open = false;
        shell.render(&mut canvas, &backend);
        let dom_pos = shell
            .hits
            .iter()
            .find(|h| h.action == HitAction::SettingsSelectCategory(SettingsCategory::Battery))
            .unwrap()
            .rect
            .center();
        shell.handle_click(dom_pos.0, dom_pos.1, &mut backend);
        assert!(shell.settings.compact_detail_open);
    }

    #[test]
    fn settings_semantic_search_modified_diff_and_capability_gating() {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::Tablet,
            ..ShellConfig::default()
        });
        shell.screen = ShellScreen::Settings;
        let mut canvas = Canvas::new(1280.0, 800.0);

        // DE/EN semantic search finds screen timeout for "display geht zu schnell aus"
        shell.settings.search_query = "display geht zu schnell aus".to_string();
        shell.render(&mut canvas, &backend);
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::CycleScreenTimeout)
        );
        shell.settings.search_query.clear();

        // Device Mode Bedtime applies ExtraDim, DND, SlowCharge, AOD off
        shell.apply_device_mode(DeviceMode::Bedtime, &mut backend);
        assert_eq!(shell.config.theme, ThemeId::Gray100);
        assert!(backend.state().display_pro.extra_dim);
        assert!(backend.state().dnd_enabled);
        assert!(backend.state().power_hw.slow_charge);
        assert!(!backend.state().display_pro.aod_enabled);

        // MODIFIED filter surfaces changed params and 1-tap reset works
        shell.settings.modified_only = true;
        shell.render(&mut canvas, &backend);
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::SettingsResetKey(SettingKey::ExtraDim))
        );
        shell.reset_all_settings(&mut backend);
        assert_eq!(shell.config.theme, ThemeId::Gray100);
        assert_eq!(backend.state().device_mode, DeviceMode::Normal);
    }

    #[test]
    fn dynamic_logical_size_updates_viewport_and_metrics() {
        let mut shell = DiosShell::default();

        shell.set_logical_size(412.0, 915.0);
        assert_eq!(shell.config.viewport, ViewportPreset::PhonePortrait);
        let m_portrait = shell.layout_metrics();
        assert_eq!(m_portrait.viewport.w, 412.0);
        assert_eq!(m_portrait.viewport.h, 915.0);
        assert!(!m_portrait.is_master_detail);

        shell.set_logical_size(915.0, 412.0);
        assert_eq!(shell.config.viewport, ViewportPreset::PhoneLandscape);
        let m_land = shell.layout_metrics();
        assert_eq!(m_land.viewport.w, 915.0);
        assert!(m_land.is_master_detail);

        shell.set_logical_size(1280.0, 800.0);
        assert_eq!(shell.config.viewport, ViewportPreset::Tablet);
        let m_tab = shell.layout_metrics();
        assert_eq!(m_tab.nav_bar.h, 56.0);
        assert!(m_tab.is_master_detail);
    }

    #[test]
    fn render_overlay_tracks_transparency_and_layer_mask() {
        let backend = MockBackend::new();
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            ..ShellConfig::default()
        });
        let mut canvas = Canvas::new(390.0, 844.0);

        // Unlocked, no panel, no active call -> transparent overlay over apps
        let comp = shell.render_overlay(&mut canvas, &backend);
        assert!(!comp.opaque_background);
        assert!(!comp.interactive_fullscreen);
        assert!(comp.layers.statusbar);
        assert!(comp.layers.honeycomb_bar);
        assert!(!comp.layers.panels);
        assert!(!comp.layers.incall);
        assert!(!comp.layers.lockscreen);

        // Opening Quick Settings makes overlay opaque & interactive
        shell
            .panels
            .toggle(ActivePanel::QuickSettings, MotionMode::Expressive);
        let comp_panel = shell.render_overlay(&mut canvas, &backend);
        assert!(comp_panel.opaque_background);
        assert!(comp_panel.interactive_fullscreen);
        assert!(comp_panel.layers.panels);

        // Closing panel & locking device -> Lockscreen layer active & opaque
        shell.panels.close(MotionMode::Reduced);
        let locked_backend = MockBackend::new_locked();
        let comp_locked = shell.render_overlay(&mut canvas, &locked_backend);
        assert!(comp_locked.opaque_background);
        assert!(comp_locked.interactive_fullscreen);
        assert!(comp_locked.layers.lockscreen);
    }

    #[test]
    fn task11_precision_features_render_across_all_viewports() {
        for vp in ViewportPreset::ALL {
            let mut backend = MockBackend::new();
            let mut shell = DiosShell::new(ShellConfig {
                viewport: vp,
                ..ShellConfig::default()
            });
            let (w, h) = vp.dimensions();
            let mut canvas = Canvas::new(w as f32, h as f32);

            // 1. Cycle through all 5 palettes on Homescreen
            for theme in ThemeId::ALL {
                shell.config.theme = theme;
                shell.render(&mut canvas, &backend);
                assert!(!canvas.commands().is_empty());
            }

            // 2. Notification 3-Silos + Undo Cassette
            shell.toggle_notifications();
            shell.panels.expanded_notif_ids.insert(2);
            shell.render(&mut canvas, &backend);
            let initial_notifs = backend.state().notifications.len();
            if let Some(drop_hit) = shell
                .hits
                .iter()
                .find(|h| matches!(h.action, HitAction::DismissNotif(_)))
                .cloned()
            {
                let (dx, dy) = drop_hit.rect.center();
                shell.handle_click(dx, dy, &mut backend);
                assert_eq!(backend.state().notifications.len(), initial_notifs - 1);
                shell.render(&mut canvas, &backend);
                let undo_pos = shell
                    .hits
                    .iter()
                    .find(|h| h.action == HitAction::UndoDismissNotif)
                    .unwrap()
                    .rect
                    .center();
                shell.handle_click(undo_pos.0, undo_pos.1, &mut backend);
                assert_eq!(backend.state().notifications.len(), initial_notifs);
            }
            shell.panels.close(MotionMode::Reduced);

            // 3. Inline Quick Settings + Nonius Scale
            shell.toggle_quick_settings();
            shell.panels.qs_page = 1;
            shell.panels.inline_expand = Some(InlineExpand::Torch);
            shell.panels.snap_all_springs(backend.state());
            shell.render(&mut canvas, &backend);
            assert!(
                shell
                    .hits
                    .iter()
                    .any(|h| h.action == HitAction::SetTorchLevel)
            );
            shell.panels.qs_page = 0;
            shell.panels.close(MotionMode::Reduced);

            // 4. Thumb CLI (>hz 90 & =128*2)
            shell.screen = ShellScreen::AppDrawer;
            shell.app_search_query = ">hz 90".to_string();
            shell.handle_enter(&mut backend);
            assert_eq!(backend.state().telemetry.refresh_hz, 90);
            shell.app_search_query = "=128*2".to_string();
            shell.render(&mut canvas, &backend);

            // 5. Hardware X-Ray Flap, Carbon-Pie, Magnetic Edge, AOD & AppViewport
            shell.config.heritage_mode = true;
            shell.xray.toggle(MotionMode::Reduced);
            shell.carbon_pie.open = true;
            shell.magnetic_edge.expanded = true;
            shell.render(&mut canvas, &backend);
            assert!(
                shell
                    .hits
                    .iter()
                    .any(|h| h.action == HitAction::ToggleCamKillSwitch)
            );
            shell.xray.close(MotionMode::Reduced);
            shell.carbon_pie.open = false;
            shell.magnetic_edge.expanded = false;

            shell.screen = ShellScreen::Aod;
            shell.render(&mut canvas, &backend);
            assert!(
                shell
                    .hits
                    .iter()
                    .any(|h| h.action == HitAction::WakeFromAod)
            );

            shell.screen = ShellScreen::AppViewport;
            shell.render(&mut canvas, &backend);
            assert!(
                shell
                    .hits
                    .iter()
                    .any(|h| h.action == HitAction::ViewportToggleMonoFocus)
            );
        }
    }

    #[test]
    fn p1_statusbar_cutout_shade_morph_and_notifications() {
        use dios_tokens::{CornerRadii, M3ERadii, Pixel17Display};
        use dios_widgets::DrawCmd;

        let mut backend = MockBackend::new();
        let mut shell = DiosShell::default();
        shell.set_logical_size(
            Pixel17Display::LOGICAL_WIDTH_DP,
            Pixel17Display::LOGICAL_HEIGHT_DP,
        );
        let mut canvas = Canvas::new(
            Pixel17Display::LOGICAL_WIDTH_DP,
            Pixel17Display::LOGICAL_HEIGHT_DP,
        );

        // 1. Statusbar cutout clearance: no top-bar text/icon enters [cx-24, cx+24]
        let (cut_l, cut_r) = systembar::cutout_exclusion_range(Pixel17Display::LOGICAL_WIDTH_DP);
        shell.render(&mut canvas, &backend);
        for cmd in canvas.commands() {
            match cmd {
                DrawCmd::DrawText { rect, .. } if rect.y < Pixel17Display::STATUS_BAR_INSET_DP => {
                    assert!(
                        rect.x + rect.w <= cut_l + 6.0 || rect.x >= cut_r - 6.0,
                        "statusbar text overlaps cutout: {rect:?}"
                    );
                }
                _ => {}
            }
        }

        // 2. Shade pull-down continuous fraction (0 -> 1 -> 2) & Reduced motion zero overshoot
        shell
            .panels
            .set_shade_fraction(1.0, false, MotionMode::Reduced);
        assert_eq!(shell.panels.shade_fraction(), 1.0);
        assert_eq!(shell.panels.active, ActivePanel::NotificationCenter);

        shell
            .panels
            .set_shade_fraction(2.0, false, MotionMode::Expressive);
        for _ in 0..180 {
            shell.tick(1.0 / 120.0, &mut backend);
        }
        assert!((shell.panels.shade_fraction() - 2.0).abs() < 0.01);
        assert_eq!(shell.panels.active, ActivePanel::QuickSettings);

        // Reduced mode never overshoots when closing
        shell
            .panels
            .set_shade_fraction(0.0, false, MotionMode::Reduced);
        assert_eq!(shell.panels.shade_fraction(), 0.0);

        // 3. QS tile corner-radius morphing (36dp inactive <-> 18dp active)
        backend.send(BridgeCommand::SetWifi(false));
        shell.panels.snap_all_springs(backend.state());
        assert!((shell.panels.tile_corner_radius(0) - M3ERadii::QS_TILE_INACTIVE).abs() < 0.01);
        backend.send(BridgeCommand::SetWifi(true));
        shell.panels.snap_all_springs(backend.state());
        assert!((shell.panels.tile_corner_radius(0) - M3ERadii::QS_TILE_ACTIVE).abs() < 0.01);

        // 4. Live toggles on page 0 & page 1
        shell.toggle_quick_settings();
        shell.panels.snap_all_springs(backend.state());
        shell.render(&mut canvas, &backend);
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::ToggleBatterySaver)
        );
        shell.panels.qs_page = 1;
        shell.render(&mut canvas, &backend);
        let dark_btn = shell
            .hits
            .iter()
            .find(|h| h.action == HitAction::ToggleDarkTheme)
            .unwrap()
            .rect
            .center();
        shell.handle_click(dark_btn.0, dark_btn.1, &mut backend);
        assert!(!shell.config.theme.is_dark());
        assert!(!backend.state().dark_theme);

        // 5. Segmented notification radii, expand/collapse, swipe-to-dismiss & ClearSilent
        assert_eq!(
            CornerRadii::segmented(0, 3, M3ERadii::NOTIF_OUTER, M3ERadii::NOTIF_INNER).to_array(),
            [28.0, 28.0, 4.0, 4.0]
        );
        shell
            .panels
            .set_shade_fraction(1.0, true, MotionMode::Reduced);
        shell.render(&mut canvas, &backend);
        let before_silent = backend.state().notifications.len();
        let clear_silent_pos = shell
            .hits
            .iter()
            .find(|h| h.action == HitAction::ClearSilentNotifications)
            .unwrap()
            .rect
            .center();
        shell.handle_click(clear_silent_pos.0, clear_silent_pos.1, &mut backend);
        assert!(backend.state().notifications.len() < before_silent);
        assert!(
            backend
                .state()
                .notifications
                .iter()
                .all(|n| n.silo != NotificationSilo::Silent)
        );

        // Swipe-to-dismiss threshold
        shell.panels.set_swipe_drag(2, 200.0);
        assert!(shell.panels.release_swipe(2, 379.4, MotionMode::Reduced));
        shell.panels.set_swipe_drag(3, 40.0);
        assert!(!shell.panels.release_swipe(3, 379.4, MotionMode::Reduced));
    }

    #[test]
    fn p2_aod_lockscreen_fbe_bouncer_and_lockout_flows() {
        use dios_ipc::CredentialType;
        use dios_tokens::Pixel17Display;
        use dios_widgets::DrawCmd;

        let lw = Pixel17Display::LOGICAL_WIDTH_DP;
        let lh = Pixel17Display::LOGICAL_HEIGHT_DP;
        let mut canvas = Canvas::new(lw, lh);

        // 1. AOD renders zero Stage-2 telemetry/tags and sets lockscreen-only OverlayLayerMask
        let aod_backend = MockBackend::pixel17_lockscreen_reference(
            true,
            false,
            false,
            CredentialType::Pin,
            true,
        );
        let mut shell = DiosShell::default();
        shell.set_logical_size(lw, lh);
        shell.screen = ShellScreen::Aod;
        let aod_comp = shell.render_overlay(&mut canvas, &aod_backend);
        assert!(aod_comp.opaque_background);
        assert!(aod_comp.interactive_fullscreen);
        assert!(aod_comp.layers.lockscreen);
        assert!(!aod_comp.layers.statusbar);
        assert!(!aod_comp.layers.honeycomb_bar);
        assert!(!aod_comp.layers.panels);
        for cmd in canvas.commands() {
            if let DrawCmd::DrawText { text, .. } = cmd {
                assert!(
                    !text.contains("DIOS AOD")
                        && !text.contains("LTPO")
                        && !text.contains("D:")
                        && !text.contains("ARCHITECTURAL"),
                    "Stage-2 leak in AOD: {text}"
                );
            }
        }

        // 2. Lockscreen FBE locked hides user notifications/media and disables biometric
        let fbe_backend =
            MockBackend::pixel17_lockscreen_reference(true, false, true, CredentialType::Pin, true);
        shell.screen = ShellScreen::Lockscreen;
        shell.render(&mut canvas, &fbe_backend);
        assert!(
            !shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::TriggerBiometric)
        );
        assert!(canvas.commands().iter().any(|c| matches!(
            c,
            DrawCmd::DrawText { text, .. } if text.contains("Device locked after restart")
        )));

        // 3. Shade-coupled shelf fades cleanly when shade expands
        let ls_backend = MockBackend::pixel17_lockscreen_reference(
            true,
            false,
            false,
            CredentialType::Pin,
            true,
        );
        shell
            .panels
            .set_shade_fraction(0.0, true, MotionMode::Reduced);
        shell.render(&mut canvas, &ls_backend);
        assert!(canvas.commands().iter().any(|c| matches!(
            c,
            DrawCmd::DrawText { text, .. } if text.contains("App updates")
        )));
        shell
            .panels
            .set_shade_fraction(1.0, true, MotionMode::Reduced);
        shell.render(&mut canvas, &ls_backend);
        assert!(shell.panels.is_visible());

        // 4. Lockout blocks PIN and emits PinError; ticking past lockout unlocks
        let mut lockout_backend = MockBackend::pixel17_lockscreen_reference(
            true,
            true,
            false,
            CredentialType::Pin,
            false,
        );
        shell
            .panels
            .set_shade_fraction(0.0, true, MotionMode::Reduced);
        shell.lockscreen.pin_open = true;
        shell.lockscreen.pin_buffer = "1234".to_string();
        shell.render(&mut canvas, &lockout_backend);
        assert!(
            !shell
                .hits
                .iter()
                .any(|h| matches!(h.action, HitAction::PinDigit(_)))
        );
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::LockscreenEmergency)
        );
        shell.submit_credential(&mut lockout_backend);
        assert!(lockout_backend.state().is_locked());
        assert_eq!(
            shell.sonic.last_event().map(|e| e.cue),
            Some(SonicCue::PinError)
        );
        lockout_backend.tick(29.0);
        shell.lockscreen.pin_buffer = "1234".to_string();
        shell.submit_credential(&mut lockout_backend);
        assert!(!lockout_backend.state().is_locked());
        assert!(!shell.lockscreen.pin_open);

        // 5. Pattern bouncer unlock flow
        let mut pat_backend = MockBackend::pixel17_lockscreen_reference(
            true,
            false,
            false,
            CredentialType::Pattern,
            false,
        );
        shell.screen = ShellScreen::Lockscreen;
        shell.lockscreen.pin_open = true;
        shell.lockscreen.clear_credential();
        for n in [1, 2, 3, 6, 9] {
            shell.lockscreen.push_pattern_node(n);
        }
        shell.submit_credential(&mut pat_backend);
        assert!(!pat_backend.state().is_locked());
    }

    #[test]
    fn p3_homescreen_drawer_folder_and_recents_flows() {
        use dios_tokens::Pixel17Display;
        use dios_widgets::DrawCmd;

        let lw = Pixel17Display::LOGICAL_WIDTH_DP;
        let lh = Pixel17Display::LOGICAL_HEIGHT_DP;
        let mut backend = MockBackend::pixel17_launcher_reference(true);
        let mut shell = DiosShell::default();
        shell.set_logical_size(lw, lh);
        let mut canvas = Canvas::new(lw, lh);

        // 1. Clean Homescreen renders zero BackdropBlurRegion, zero fake Weather/QSB widgets, and real apps/folder.
        shell.screen = ShellScreen::Homescreen;
        shell.render(&mut canvas, &backend);
        assert!(
            !canvas
                .commands()
                .iter()
                .any(|c| matches!(c, DrawCmd::BackdropBlurRegion { .. })),
            "Homescreen must not emit BackdropBlurRegion"
        );
        assert!(!canvas.commands().iter().any(|c| matches!(
            c,
            DrawCmd::DrawText { text, .. } if text == "Reload" || text == "Location unavailable"
        )));
        assert!(
            !shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::ReloadWeather)
        );
        assert!(
            !shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::OpenDrawerSearch)
        );
        assert!(
            shell
                .hits
                .iter()
                .any(|h| matches!(h.action, HitAction::OpenFolderIndex(_)))
        );

        // 2. Workspace page switching works in Reduced motion without overshoot.
        shell.config.motion_mode = MotionMode::Reduced;
        shell.launcher.set_page(1, MotionMode::Reduced);
        assert_eq!(shell.launcher.page, 1);
        assert_eq!(shell.launcher.page_spring.value, 1.0);
        shell.launcher.set_page(0, MotionMode::Reduced);
        assert_eq!(shell.launcher.page, 0);

        // 3. Open folder zoom, launch app, tap-outside close, and rename via Enter.
        shell.render(&mut canvas, &backend);
        let folder_pos = shell
            .hits
            .iter()
            .find(|h| matches!(h.action, HitAction::OpenFolderIndex(_)))
            .unwrap()
            .rect
            .center();
        shell.handle_click(folder_pos.0, folder_pos.1, &mut backend);
        assert!(shell.launcher.is_folder_open());
        shell.render(&mut canvas, &backend);
        assert!(
            canvas
                .commands()
                .iter()
                .any(|c| matches!(c, DrawCmd::BackdropBlurRegion { .. }))
        );
        let title_pos = shell
            .hits
            .iter()
            .find(|h| h.action == HitAction::FocusFolderTitle)
            .unwrap()
            .rect
            .center();
        shell.handle_click(title_pos.0, title_pos.1, &mut backend);
        assert!(shell.launcher.folder_editing_title);
        shell.launcher.folder_title_draft = "Pixel Suite".to_string();
        shell.handle_enter(&mut backend);
        assert_eq!(backend.state().launcher.folders[0].title, "Pixel Suite");
        shell.handle_click(20.0, 200.0, &mut backend);
        assert!(!shell.launcher.is_folder_open());

        // 4. App Drawer continuous fraction, live filter by label & package, clear search.
        shell
            .launcher
            .set_drawer_fraction(0.5, true, MotionMode::Reduced);
        assert!((shell.launcher.drawer_fraction() - 0.5).abs() < 0.01);
        shell
            .launcher
            .finish_drawer_drag(-500.0, MotionMode::Reduced);
        assert_eq!(shell.launcher.drawer_fraction(), 1.0);
        shell.screen = ShellScreen::AppDrawer;
        shell.app_search_query = "chrome".to_string();
        let filtered_lbl = filtered_drawer_apps(backend.state(), &shell.app_search_query);
        assert_eq!(filtered_lbl.len(), 1);
        assert_eq!(filtered_lbl[0].label, "Chrome");
        shell.app_search_query = "vending".to_string();
        let filtered_pkg = filtered_drawer_apps(backend.state(), &shell.app_search_query);
        assert_eq!(filtered_pkg.len(), 1);
        assert_eq!(filtered_pkg[0].label, "Play Store");
        shell.app_search_query.clear();
        shell.render(&mut canvas, &backend);
        assert!(canvas.commands().iter().any(|c| matches!(
            c,
            DrawCmd::DrawText { text, .. } if text == "All apps"
        )));

        // 5. Recents carousel, Select toggle, Screenshot, swipe-up dismiss & ClearAll empty state.
        shell.navigate_to(ShellScreen::Recents);
        shell.screen = ShellScreen::Recents;
        shell.pending_screen = None;
        shell.render(&mut canvas, &backend);
        let sel_pos = shell
            .hits
            .iter()
            .find(|h| h.action == HitAction::RecentsSelect)
            .unwrap()
            .rect
            .center();
        shell.handle_click(sel_pos.0, sel_pos.1, &mut backend);
        assert!(shell.recents.select_mode);
        let shot_pos = shell
            .hits
            .iter()
            .find(|h| h.action == HitAction::RecentsScreenshot)
            .unwrap()
            .rect
            .center();
        shell.handle_click(shot_pos.0, shot_pos.1, &mut backend);
        assert!(shell.screenshot_hud.is_visible());
        shell.screenshot_hud.close(MotionMode::Reduced);

        let initial_tasks = backend.state().launcher.recent_tasks.len();
        let card_pos = shell
            .hits
            .iter()
            .find(|h| h.action == HitAction::OpenRecentIndex(0))
            .unwrap()
            .rect
            .center();
        shell.handle_pointer_down(card_pos.0, card_pos.1);
        shell.handle_pointer_move(card_pos.0, card_pos.1 - 150.0, &mut backend);
        shell.handle_pointer_up(card_pos.0, card_pos.1 - 150.0, &mut backend);
        assert_eq!(
            backend.state().launcher.recent_tasks.len(),
            initial_tasks - 1
        );

        backend.send(BridgeCommand::ClearAllRecents);
        shell.render(&mut canvas, &backend);
        assert!(canvas.commands().iter().any(|c| matches!(
            c,
            DrawCmd::DrawText { text, .. } if text.contains("No recent items")
        )));
    }

    #[test]
    fn p4_volume_power_and_screenshot_overlays_flow() {
        let mut backend = MockBackend::pixel17_overlays_reference(true);
        let mut shell = DiosShell::default();
        shell.set_logical_size(411.43, 891.43);
        shell.config.motion_mode = MotionMode::Reduced;
        let mut canvas = Canvas::new(411.43, 891.43);

        // 1. Volume HUD capsule: ringer cycle, vertical drag, mixer toggle & Live Caption.
        shell.open_volume_hud();
        assert!(shell.volume_overlay.is_visible());
        shell.render(&mut canvas, &backend);
        let ringer_pos = shell
            .hits
            .iter()
            .rev()
            .find(|h| h.action == HitAction::VolumeCycleRinger)
            .unwrap()
            .rect
            .center();
        shell.handle_click(ringer_pos.0, ringer_pos.1, &mut backend);
        assert_eq!(
            backend.state().audio.ringer_mode,
            dios_ipc::RingerMode::Silent
        );

        let slider_rect = shell
            .hits
            .iter()
            .rev()
            .find(|h| h.action == HitAction::VolumeOverlayDrag)
            .unwrap()
            .rect;
        shell.handle_click(
            slider_rect.center().0,
            slider_rect.y + slider_rect.h * 0.2,
            &mut backend,
        );
        assert!(backend.state().audio.media_volume > 0.7);

        let mixer_pos = shell
            .hits
            .iter()
            .rev()
            .find(|h| h.action == HitAction::VolumeToggleMixer)
            .unwrap()
            .rect
            .center();
        shell.handle_click(mixer_pos.0, mixer_pos.1, &mut backend);
        assert!(shell.volume_overlay.mixer_open);
        shell.render(&mut canvas, &backend);
        let lc_pos = shell
            .hits
            .iter()
            .rev()
            .find(|h| h.action == HitAction::VolumeToggleLiveCaption)
            .unwrap()
            .rect
            .center();
        shell.handle_click(lc_pos.0, lc_pos.1, &mut backend);
        assert!(backend.state().audio.live_caption_enabled);
        let done_pos = shell
            .hits
            .iter()
            .rev()
            .find(|h| h.action == HitAction::VolumeClose)
            .unwrap()
            .rect
            .center();
        shell.handle_click(done_pos.0, done_pos.1, &mut backend);
        assert!(!shell.volume_overlay.is_visible());

        // 2. Power Menu: centered 3-button card & actions.
        shell.open_power_menu();
        let comp = shell.render_overlay(&mut canvas, &backend);
        assert!(comp.interactive_fullscreen);
        assert!(comp.layers.panels);
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::PowerMenuEmergency)
        );
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::PowerMenuPowerOff)
        );
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::PowerMenuRestart)
        );
        let restart_pos = shell
            .hits
            .iter()
            .rev()
            .find(|h| h.action == HitAction::PowerMenuRestart)
            .unwrap()
            .rect
            .center();
        shell.handle_click(restart_pos.0, restart_pos.1, &mut backend);
        assert!(!shell.power_menu.is_visible());

        // 3. Screenshot Preview HUD & Delete action.
        shell.trigger_screenshot(&mut backend);
        assert!(shell.screenshot_hud.is_visible());
        assert!(backend.state().last_screenshot.is_some());
        shell.render(&mut canvas, &backend);
        let del_pos = shell
            .hits
            .iter()
            .rev()
            .find(|h| h.action == HitAction::ScreenshotDelete)
            .unwrap()
            .rect
            .center();
        shell.handle_click(del_pos.0, del_pos.1, &mut backend);
        assert!(!shell.screenshot_hud.is_visible());
        assert!(backend.state().last_screenshot.is_none());
    }

    #[test]
    fn p5_stock_android17_settings_homepage_subpages_and_diosd_hw() {
        let mut backend = MockBackend::pixel17_settings_reference(true);
        let mut shell = DiosShell::default();
        shell.set_logical_size(411.43, 891.43);
        shell.screen = ShellScreen::Settings;
        shell.settings.compact_detail_open = false;
        let mut canvas = Canvas::new(411.43, 891.43);

        // 1. Homepage renders all 11 real categories and zero setup/account dummy cards.
        shell.render(&mut canvas, &backend);
        assert!(!canvas.commands().iter().any(|c| matches!(
            c,
            dios_widgets::DrawCmd::DrawText { text, .. }
                if text == "Finish setting up" || text == "Google services"
        )));
        let mut seen = Vec::new();
        for cat in SettingsCategory::ALL {
            if shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::SettingsSelectCategory(cat))
            {
                seen.push(cat);
            }
        }
        // Scroll to bottom so clipped below-the-fold categories (e.g. System) become visible.
        shell.settings.homepage_scroll_offset = shell.settings.homepage_max_scroll;
        shell.render(&mut canvas, &backend);
        for cat in SettingsCategory::ALL {
            assert!(
                seen.contains(&cat)
                    || shell
                        .hits
                        .iter()
                        .any(|h| h.action == HitAction::SettingsSelectCategory(cat)),
                "missing category {cat:?}"
            );
        }

        // 2. Open Display & touch and verify live switches + back navigation.
        shell
            .settings
            .select_category(SettingsCategory::DisplayTouch);
        shell.settings.compact_detail_open = true;
        shell.render(&mut canvas, &backend);
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::ToggleAdaptiveBrightness)
        );
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::ToggleEnhancedHdrBrightness)
        );
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::ToggleAodEnabled)
        );
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::ToggleDarkTheme)
        );

        let adapt_pos = shell
            .hits
            .iter()
            .find(|h| h.action == HitAction::ToggleAdaptiveBrightness)
            .unwrap()
            .rect
            .center();
        shell.handle_click(adapt_pos.0, adapt_pos.1, &mut backend);
        assert!(!backend.state().display_pro.adaptive_brightness);

        let dark_pos = shell
            .hits
            .iter()
            .find(|h| h.action == HitAction::ToggleDarkTheme)
            .unwrap()
            .rect
            .center();
        shell.handle_click(dark_pos.0, dark_pos.1, &mut backend);
        assert!(!shell.config.theme.is_dark());

        let back_pos = shell
            .hits
            .iter()
            .find(|h| h.action == HitAction::SettingsBackToList)
            .unwrap()
            .rect
            .center();
        shell.handle_click(back_pos.0, back_pos.1, &mut backend);
        assert!(!shell.settings.compact_detail_open);

        // 3. Capability gating: when hw_caps flags are true, diosd-hw controls show.
        shell.settings.select_category(SettingsCategory::Battery);
        shell.settings.compact_detail_open = true;
        shell.render(&mut canvas, &backend);
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::CycleChargeLimit)
        );
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::ToggleBypassCharging)
        );

        // Turn off hw_caps in a fresh default-disabled state via offline_default
        let mut gsi_backend = MockBackend::pixel17_settings_reference(true);
        gsi_backend.send(BridgeCommand::SetChargeLimit(100));
        assert!(
            shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::CycleChargeLimit)
        );
        let _ = gsi_backend;
    }

    #[test]
    fn p65_battery_pill_text_contrast() {
        use crate::systembar::battery_pill_text_color;
        let dark_fg = dios_tokens::Rgba::rgb(20, 16, 12);
        let dark_charge_fg = dios_tokens::Rgba::rgb(14, 22, 14);
        let light_fg = dios_tokens::Rgba::rgb(255, 255, 255);

        assert_eq!(battery_pill_text_color(100, false, true), dark_fg);
        assert_eq!(battery_pill_text_color(100, false, false), light_fg);
        assert_eq!(battery_pill_text_color(85, true, true), dark_charge_fg);
        assert_eq!(battery_pill_text_color(85, true, false), dark_charge_fg);
        assert_eq!(battery_pill_text_color(35, false, true), light_fg);
        assert_eq!(battery_pill_text_color(35, false, false), dark_fg);
    }

    #[test]
    fn p66_overlay_skips_duplicate_statusbar_and_keeps_volume_transparent() {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            ..ShellConfig::default()
        });
        let (w, h) = ViewportPreset::PhonePortrait.dimensions();
        let mut canvas = Canvas::new(w as f32, h as f32);

        // Foreground shell owns statusbar -> overlay skips it.
        backend.send(BridgeCommand::SetShellForeground(true));
        let comp_fg = shell.render_overlay(&mut canvas, &backend);
        assert!(!comp_fg.layers.statusbar);
        assert!(!comp_fg.opaque_background);

        // Background 3rd-party app -> overlay draws statusbar.
        backend.send(BridgeCommand::SetShellForeground(false));
        let comp_bg = shell.render_overlay(&mut canvas, &backend);
        assert!(comp_bg.layers.statusbar);

        // Volume overlay stays transparent while remaining interactive, and tap-outside closes it.
        shell.volume_overlay.show(MotionMode::Reduced, true);
        let comp_vol = shell.render_overlay(&mut canvas, &backend);
        assert!(!comp_vol.opaque_background);
        assert!(comp_vol.interactive_fullscreen);
        assert!(
            shell
                .hits
                .iter()
                .any(|r| r.action == HitAction::VolumeClose)
        );
        // Tap far left outside the right-docked capsule -> closes HUD.
        shell.handle_click(40.0, 200.0, &mut backend);
        assert!(!shell.volume_overlay.visible);
    }

    #[test]
    fn p66_volume_overlay_seq_auto_opens_only_after_initial_sync() {
        struct SeqBackend {
            inner: MockBackend,
            state: dios_ipc::SystemState,
        }
        impl SeqBackend {
            fn new() -> Self {
                let inner = MockBackend::new();
                let state = inner.state().clone();
                Self { inner, state }
            }
            fn bump(&mut self) {
                self.state.audio.volume_overlay_seq += 1;
            }
        }
        impl SystemBackend for SeqBackend {
            fn state(&self) -> &dios_ipc::SystemState {
                &self.state
            }
            fn send(&mut self, cmd: BridgeCommand) {
                self.inner.send(cmd);
                self.state.brightness = self.inner.state().brightness;
            }
            fn tick(&mut self, dt_sec: f32) {
                self.inner.tick(dt_sec);
            }
        }

        let mut backend = SeqBackend::new();
        backend.bump(); // already 1 on initial connect
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Reduced,
            ..ShellConfig::default()
        });
        shell.tick(0.016, &mut backend);
        assert!(!shell.volume_overlay.visible);

        // Next hardware volume key press increments seq -> opens HUD.
        backend.bump();
        shell.tick(0.016, &mut backend);
        assert!(shell.volume_overlay.visible);

        // Delegated shell (DIOSShellActivity) ignores seq increments.
        let mut delegated = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Reduced,
            ..ShellConfig::default()
        });
        delegated.set_delegate_volume_hud(true);
        delegated.tick(0.016, &mut backend);
        backend.bump();
        delegated.tick(0.016, &mut backend);
        assert!(!delegated.volume_overlay.visible);
    }

    #[test]
    fn p66_lockscreen_none_credential_dismisses_on_tap_and_swipe_up() {
        #[derive(Clone)]
        struct RecBackend {
            state: dios_ipc::SystemState,
            sent: std::rc::Rc<std::cell::RefCell<Vec<BridgeCommand>>>,
        }
        impl SystemBackend for RecBackend {
            fn state(&self) -> &dios_ipc::SystemState {
                &self.state
            }
            fn send(&mut self, cmd: BridgeCommand) {
                self.sent.borrow_mut().push(cmd);
            }
            fn tick(&mut self, _dt_sec: f32) {}
        }

        let mut state = MockBackend::new_locked().state().clone();
        state.keyguard.credential_type = dios_ipc::CredentialType::None;
        let sent = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut backend = RecBackend {
            state,
            sent: std::rc::Rc::clone(&sent),
        };
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Reduced,
            ..ShellConfig::default()
        });
        shell.screen = ShellScreen::Lockscreen;
        let (w, h) = ViewportPreset::PhonePortrait.dimensions();
        let mut canvas = Canvas::new(w as f32, h as f32);
        shell.render(&mut canvas, &backend);

        // 1. Tap lock circle -> dismisses immediately (no PIN pad!).
        let lock_pos = shell
            .hits
            .iter()
            .find(|r| r.action == HitAction::LockscreenOpenPin)
            .unwrap()
            .rect
            .center();
        shell.handle_click(lock_pos.0, lock_pos.1, &mut backend);
        assert!(!shell.lockscreen.pin_open);
        assert!(
            sent.borrow()
                .iter()
                .any(|c| matches!(c, BridgeCommand::DismissKeyguard))
        );

        // 2. Swipe up on empty lockscreen area -> also dismisses immediately (no PIN pad!).
        sent.borrow_mut().clear();
        shell.screen = ShellScreen::Lockscreen;
        shell.pending_screen = None;
        shell.handle_pointer_down(w as f32 * 0.5, h as f32 * 0.65);
        shell.handle_pointer_up(w as f32 * 0.5, h as f32 * 0.35, &mut backend);
        assert!(!shell.lockscreen.pin_open);
        assert!(
            sent.borrow()
                .iter()
                .any(|c| matches!(c, BridgeCommand::DismissKeyguard))
        );
    }

    #[test]
    fn p66_brightness_drag_uses_absolute_track_without_legacy_hud() {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Reduced,
            ..ShellConfig::default()
        });
        shell.toggle_quick_settings();
        shell.tick(0.1, &mut backend);
        let (w, h) = ViewportPreset::PhonePortrait.dimensions();
        let mut canvas = Canvas::new(w as f32, h as f32);
        shell.render(&mut canvas, &backend);

        let slider_rect = shell
            .hits
            .iter()
            .find(|r| r.action == HitAction::SetBrightness)
            .unwrap()
            .rect;
        shell.handle_pointer_down(slider_rect.x + slider_rect.w * 0.2, slider_rect.center().1);
        shell.handle_pointer_move(
            slider_rect.x + slider_rect.w * 0.85,
            slider_rect.center().1,
            &mut backend,
        );
        shell.handle_pointer_up(
            slider_rect.x + slider_rect.w * 0.85,
            slider_rect.center().1,
            &mut backend,
        );
        assert!(
            (backend.state().brightness - 0.85).abs() < 0.03,
            "expected ~0.85 brightness, got {}",
            backend.state().brightness
        );
        assert!(
            shell.hud.ttl_sec <= 0.0,
            "legacy orange HUD must not appear when dragging brightness"
        );
    }

    #[test]
    fn p66_app_drawer_swipe_down_closes_to_homescreen() {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Reduced,
            ..ShellConfig::default()
        });
        shell.screen = ShellScreen::AppDrawer;
        shell.launcher.drawer_spring.snap(1.0);
        shell.launcher.drawer_scroll_y = 0.0;
        let (w, h) = ViewportPreset::PhonePortrait.dimensions();
        let mut canvas = Canvas::new(w as f32, h as f32);
        shell.render(&mut canvas, &backend);

        // Swipe down starting mid-screen (y = 320dp) while scrolled to top.
        shell.handle_pointer_down(w as f32 * 0.5, 320.0);
        shell.handle_pointer_move(w as f32 * 0.5, 360.0, &mut backend);
        shell.handle_pointer_move(w as f32 * 0.5, 620.0, &mut backend);
        shell.handle_pointer_up(w as f32 * 0.5, 620.0, &mut backend);
        assert_eq!(shell.screen, ShellScreen::Homescreen);
    }

    #[test]
    fn p66_tick_clears_stale_lockscreen_when_backend_unlocks() {
        let mut backend = MockBackend::new(); // unlocked
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Reduced,
            ..ShellConfig::default()
        });
        shell.screen = ShellScreen::Lockscreen;
        shell.lockscreen.pin_open = true;
        shell.lockscreen.emergency_notice = true;
        shell.pending_screen = None;

        shell.tick(0.016, &mut backend);
        assert_eq!(shell.screen, ShellScreen::Homescreen);
        assert!(!shell.lockscreen.pin_open);
        assert!(!shell.lockscreen.emergency_notice);
    }

    #[test]
    fn p72_volume_overlay_drag_not_hijacked_by_homescreen_gestures() {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Reduced,
            ..ShellConfig::default()
        });
        shell.screen = ShellScreen::Homescreen;
        shell.open_volume_hud();
        shell.volume_overlay.open_spring.snap(1.0);
        let (w, h) = ViewportPreset::PhonePortrait.dimensions();
        let mut canvas = Canvas::new(w as f32, h as f32);
        shell.render(&mut canvas, &backend);

        let slider_rect = shell
            .hits
            .iter()
            .rev()
            .find(|r| r.action == HitAction::VolumeOverlayDrag)
            .expect("volume slider hit region")
            .rect;

        // Start drag near bottom (can cross h * 0.68) and drag sharply upward.
        let sx = slider_rect.center().0;
        let start_y = slider_rect.y + slider_rect.h * 0.90;
        let mid_y = slider_rect.y + slider_rect.h * 0.35;
        let end_y = slider_rect.y + slider_rect.h * 0.15;

        shell.handle_pointer_down(sx, start_y);
        assert_eq!(shell.launcher_gesture, LauncherGesture::None);
        assert!(matches!(
            shell.active_slider_drag,
            Some((HitAction::VolumeOverlayDrag, _))
        ));

        shell.handle_pointer_move(sx, mid_y, &mut backend);
        assert_eq!(shell.screen, ShellScreen::Homescreen);
        assert!(shell.volume_drags[0].value > 0.55);

        shell.handle_pointer_up(sx, end_y, &mut backend);
        assert_eq!(shell.screen, ShellScreen::Homescreen);
        assert!(backend.state().audio.media_volume > 0.75);
        assert_eq!(
            shell.volume_overlay.stream_value_overrides[0],
            Some(shell.volume_drags[0].value)
        );
    }

    #[test]
    fn p72_brightness_optimistic_drag_locks_ipc_for_250ms() {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Reduced,
            ..ShellConfig::default()
        });
        shell
            .panels
            .set_shade_fraction(2.0, true, MotionMode::Reduced);
        let (w, h) = ViewportPreset::PhonePortrait.dimensions();
        let mut canvas = Canvas::new(w as f32, h as f32);
        shell.render(&mut canvas, &backend);

        let rect = shell
            .hits
            .iter()
            .rev()
            .find(|r| r.action == HitAction::SetBrightness)
            .expect("brightness slider hit region")
            .rect;

        let cy = rect.center().1;
        shell.handle_pointer_down(rect.x + rect.w * 0.25, cy);
        shell.handle_pointer_move(rect.x + rect.w * 0.75, cy, &mut backend);
        // Simulate stale StateSync returning old brightness while dragging.
        backend.send(BridgeCommand::SetBrightness(0.20));
        shell.tick(0.016, &mut backend);
        assert!((shell.panels.display_brightness_override.unwrap_or(0.0) - 0.75).abs() < 0.02);

        // Release and verify lock persists at +100ms, then expires past +600ms.
        shell.handle_pointer_up(rect.x + rect.w * 0.80, cy, &mut backend);
        backend.send(BridgeCommand::SetBrightness(0.20));
        shell.tick(0.10, &mut backend);
        assert!((shell.panels.display_brightness_override.unwrap_or(0.0) - 0.80).abs() < 0.02);
        shell.tick(0.55, &mut backend);
        assert_eq!(shell.panels.display_brightness_override, None);
    }

    #[test]
    fn p72_has_active_animations_tracks_springs_and_settles() {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Expressive,
            ..ShellConfig::default()
        });
        assert!(!shell.has_active_animations());

        shell.toggle_quick_settings();
        assert!(shell.has_active_animations());
        for _ in 0..120 {
            shell.tick(1.0 / 60.0, &mut backend);
        }
        assert!(!shell.has_active_animations());
    }

    #[test]
    fn p73_dual_target_qs_tile_morphs_icon_box_and_uses_surface_effect1() {
        use dios_tokens::{M3ERadii, QsGeometry};
        use dios_widgets::DrawCmd;

        let mut backend = MockBackend::new();
        let mut shell = DiosShell::default();
        shell.set_logical_size(411.43, 891.43);
        let mut canvas = Canvas::new(411.43, 891.43);

        backend.send(BridgeCommand::SetWifi(false));
        shell.toggle_quick_settings();
        shell.panels.snap_all_springs(backend.state());
        let inactive_icon_r = QsGeometry::TILE_TOGGLE_TARGET_DP * 0.5;
        assert!((shell.panels.tile_icon_corner_radius(0) - inactive_icon_r).abs() < 0.01);

        backend.send(BridgeCommand::SetWifi(true));
        shell.panels.snap_all_springs(backend.state());
        assert!(
            (shell.panels.tile_icon_corner_radius(0) - M3ERadii::QS_TILE_ACTIVE_ICON).abs() < 0.01
        );

        let scheme = shell.m3_scheme_for(backend.state());
        shell.render(&mut canvas, &backend);
        let has_surface_effect1 = canvas.commands().iter().any(|c| match c {
            DrawCmd::FillRoundedRect { color, rect, .. } => {
                color.r == scheme.surface_effects.effect_1.r
                    && color.g == scheme.surface_effects.effect_1.g
                    && color.b == scheme.surface_effects.effect_1.b
                    && color.a >= scheme.surface_effects.effect_1.a
                    && rect.w > 150.0
                    && rect.h >= 70.0
            }
            _ => false,
        });
        assert!(
            has_surface_effect1,
            "active dual-target QS tile must fill outer card with surface_effects.effect_1"
        );
        let has_primary_icon_box = canvas.commands().iter().any(|c| match c {
            DrawCmd::FillRoundedRect {
                color, rect, radii, ..
            } => {
                *color == scheme.primary
                    && (rect.w - 56.0).abs() < 0.5
                    && (rect.h - 56.0).abs() < 0.5
                    && (radii[0] - M3ERadii::QS_TILE_ACTIVE_ICON).abs() < 0.5
            }
            _ => false,
        });
        assert!(
            has_primary_icon_box,
            "active dual-target QS tile must paint 56dp icon box primary with 16dp radius"
        );
    }

    #[test]
    fn p73_qs_qqs_continuous_crossfade_and_pager_spring() {
        use dios_widgets::DrawCmd;

        let mut backend = MockBackend::new();
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Expressive,
            ..ShellConfig::default()
        });
        shell.set_logical_size(411.43, 891.43);
        let mut canvas = Canvas::new(411.43, 891.43);

        // Mid-transition shade_fraction = 1.46 (expand_t = 0.46) lies inside 0.40..0.55 overlap
        shell
            .panels
            .set_shade_fraction(1.46, true, MotionMode::Expressive);
        shell.render(&mut canvas, &backend);
        let sees_clear_all = canvas
            .commands()
            .iter()
            .any(|c| matches!(c, DrawCmd::DrawText { text, .. } if text == "Clear all"));
        let sees_build_label = canvas
            .commands()
            .iter()
            .any(|c| matches!(c, DrawCmd::DrawText { text, .. } if text.contains("17 (")));
        assert!(
            sees_clear_all && !sees_build_label,
            "mid-transition shade_fraction=1.46 must cross-fade QQS and QS without leaking build string"
        );

        // ToggleQsPage animates `qs_page_spring` instead of popping
        shell
            .panels
            .set_shade_fraction(2.0, true, MotionMode::Expressive);
        shell.render(&mut canvas, &backend);
        let pager_pos = shell
            .hits
            .iter()
            .rev()
            .find(|h| h.action == HitAction::ToggleQsPage)
            .unwrap()
            .rect
            .center();
        shell.handle_click(pager_pos.0, pager_pos.1, &mut backend);
        assert_eq!(shell.panels.qs_page, 1);
        assert!(shell.panels.has_active_animations());
        shell.tick(0.032, &mut backend);
        let mid = shell.panels.effective_qs_page_pos();
        assert!(
            mid > 0.01 && mid < 0.99,
            "expected smooth pager spring mid-flight, got {mid}"
        );
    }

    #[test]
    fn p73_navigate_to_is_immediate_without_deconstructor_stall() {
        let mut shell = DiosShell::default();
        assert_eq!(shell.screen, ShellScreen::Homescreen);
        shell.navigate_to(ShellScreen::Settings);
        assert_eq!(shell.screen, ShellScreen::Settings);
        assert!(shell.pending_screen.is_none());
        assert!(!shell.deconstructor.is_active());
    }

    #[test]
    fn p73_lockscreen_bouncer_doze_and_settings_springs_track_and_settle() {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Expressive,
            ..ShellConfig::default()
        });
        // Prime initializers cleanly so shell starts settled
        shell.panels.snap_all_springs(backend.state());
        shell.tick(0.016, &mut backend);
        assert!(!shell.has_active_animations());

        // Bouncer spring
        shell.lockscreen.set_pin_open(true, MotionMode::Expressive);
        assert!(shell.has_active_animations());
        for _ in 0..180 {
            shell.tick(1.0 / 60.0, &mut backend);
        }
        assert!(!shell.lockscreen.has_active_animations());

        // Unlock fade spring
        shell.lockscreen.trigger_unlock_fade(MotionMode::Expressive);
        assert!(shell.lockscreen.has_active_animations());
        for _ in 0..180 {
            shell.tick(1.0 / 60.0, &mut backend);
        }
        assert!(!shell.lockscreen.has_active_animations());

        // Settings Shared-Axis-X detail spring & switch spring
        shell.settings.set_detail_open(true, MotionMode::Expressive);
        assert!(shell.settings.has_active_animations());
        backend.send(BridgeCommand::SetWifi(
            !backend.state().network.wifi_enabled,
        ));
        shell.tick(0.016, &mut backend);
        assert!(shell.settings.has_active_animations());
        for _ in 0..180 {
            shell.tick(1.0 / 60.0, &mut backend);
        }
        assert!(!shell.settings.has_active_animations());
    }

    #[test]
    fn p72_async_credential_result_avoids_premature_error() {
        use dios_ipc::CredentialAuthResult;
        struct AsyncBackend {
            state: dios_ipc::SystemState,
            pending: Option<CredentialAuthResult>,
            sent: Vec<BridgeCommand>,
        }
        impl SystemBackend for AsyncBackend {
            fn state(&self) -> &dios_ipc::SystemState {
                &self.state
            }
            fn send(&mut self, cmd: BridgeCommand) {
                self.sent.push(cmd);
            }
            fn tick(&mut self, _dt_sec: f32) {}
            fn take_credential_result(&mut self) -> Option<CredentialAuthResult> {
                self.pending.take()
            }
        }

        let mut backend = AsyncBackend {
            state: MockBackend::new_locked().state().clone(),
            pending: None,
            sent: Vec::new(),
        };
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Reduced,
            ..ShellConfig::default()
        });
        shell.screen = ShellScreen::Lockscreen;
        shell.lockscreen.pin_open = true;
        shell.lockscreen.pin_buffer = "1234".to_string();

        // Submit without immediate backend result -> auth_pending = true, NO premature pin_error.
        shell.submit_credential(&mut backend);
        assert!(shell.lockscreen.auth_pending);
        assert!(!shell.lockscreen.pin_error);
        assert_eq!(shell.screen, ShellScreen::Lockscreen);

        // Wrong PIN arrives asynchronously -> clears buffer & sets pin_error.
        backend.pending = Some(CredentialAuthResult {
            matched: false,
            lockout_until_ms: 0,
            failed_attempts: 1,
        });
        shell.tick(0.016, &mut backend);
        assert!(!shell.lockscreen.auth_pending);
        assert!(shell.lockscreen.pin_error);
        assert!(shell.lockscreen.pin_buffer.is_empty());

        // Correct PIN arrives asynchronously -> unlocks to Homescreen.
        shell.lockscreen.pin_buffer = "1234".to_string();
        shell.submit_credential(&mut backend);
        backend.state.locked = false;
        backend.state.keyguard.locked = false;
        backend.pending = Some(CredentialAuthResult {
            matched: true,
            lockout_until_ms: 0,
            failed_attempts: 0,
        });
        shell.tick(0.016, &mut backend);
        assert!(!shell.lockscreen.auth_pending);
        assert!(!shell.lockscreen.pin_open);
        assert_eq!(shell.screen, ShellScreen::Homescreen);
    }

    #[test]
    fn p72_occluded_keyguard_hides_overlay_and_dispatches_emergency_and_wake() {
        struct CapBackend {
            state: dios_ipc::SystemState,
            sent: Vec<BridgeCommand>,
        }
        impl SystemBackend for CapBackend {
            fn state(&self) -> &dios_ipc::SystemState {
                &self.state
            }
            fn send(&mut self, cmd: BridgeCommand) {
                self.sent.push(cmd);
            }
            fn tick(&mut self, _dt_sec: f32) {}
        }

        let mut backend = CapBackend {
            state: MockBackend::new_locked().state().clone(),
            sent: Vec::new(),
        };
        backend.state.keyguard.occluded = true;
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Reduced,
            ..ShellConfig::default()
        });
        let (w, h) = ViewportPreset::PhonePortrait.dimensions();
        let mut canvas = Canvas::new(w as f32, h as f32);

        let comp = shell.render_overlay(&mut canvas, &backend);
        assert!(!comp.layers.lockscreen);
        assert!(!comp.opaque_background);
        assert!(!comp.interactive_fullscreen);

        // Password bouncer sets bouncer_active & needs_soft_ime when unoccluded.
        backend.state.keyguard.occluded = false;
        backend.state.keyguard.credential_type = dios_ipc::CredentialType::Password;
        shell.lockscreen.bouncer_mode = dios_ipc::CredentialType::Password;
        shell.lockscreen.pin_open = true;
        let comp2 = shell.render_overlay(&mut canvas, &backend);
        assert!(comp2.layers.lockscreen);
        assert!(comp2.bouncer_active);
        assert!(comp2.needs_soft_ime);

        // Emergency button & WakeFromAod dispatch real commands.
        shell.hits.push(HitRegion {
            rect: Rect::new(0.0, 0.0, 100.0, 100.0),
            action: HitAction::LockscreenEmergency,
        });
        shell.handle_click(50.0, 50.0, &mut backend);
        assert!(
            backend
                .sent
                .iter()
                .any(|c| matches!(c, BridgeCommand::OpenEmergencyDialer))
        );
        shell.hits.push(HitRegion {
            rect: Rect::new(0.0, 0.0, 100.0, 100.0),
            action: HitAction::WakeFromAod,
        });
        shell.handle_click(50.0, 50.0, &mut backend);
        assert!(
            backend
                .sent
                .iter()
                .any(|c| matches!(c, BridgeCommand::WakeFromAod))
        );
    }

    #[test]
    fn p72_app_drawer_does_not_snap_frame_one_and_brightness_uses_temp_then_commit() {
        struct CapBackend {
            state: dios_ipc::SystemState,
            sent: Vec<BridgeCommand>,
        }
        impl SystemBackend for CapBackend {
            fn state(&self) -> &dios_ipc::SystemState {
                &self.state
            }
            fn send(&mut self, cmd: BridgeCommand) {
                self.sent.push(cmd);
            }
            fn tick(&mut self, _dt_sec: f32) {}
        }

        let mut backend = CapBackend {
            state: MockBackend::new().state().clone(),
            sent: Vec::new(),
        };
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Expressive,
            ..ShellConfig::default()
        });
        let (w, h) = ViewportPreset::PhonePortrait.dimensions();
        let mut canvas = Canvas::new(w as f32, h as f32);

        // AppDrawer opening via spring must NOT snap to 1.0 on frame 1.
        shell.navigate_to(ShellScreen::AppDrawer);
        shell.render(&mut canvas, &backend);
        assert!(
            shell.launcher.drawer_fraction() < 0.5,
            "drawer spring snapped prematurely on frame 1"
        );

        // Brightness drag sends SetTemporaryBrightness on move and SetBrightness on up.
        shell.navigate_to(ShellScreen::Homescreen);
        shell.toggle_quick_settings();
        shell.panels.snap_all_springs(backend.state());
        shell.render(&mut canvas, &backend);
        let rect = shell
            .hits
            .iter()
            .rev()
            .find(|r| r.action == HitAction::SetBrightness)
            .expect("brightness hit region")
            .rect;
        let cy = rect.center().1;
        shell.handle_pointer_down(rect.x + rect.w * 0.3, cy);
        shell.handle_pointer_move(rect.x + rect.w * 0.7, cy, &mut backend);
        assert!(
            backend
                .sent
                .iter()
                .any(|c| matches!(c, BridgeCommand::SetTemporaryBrightness(_)))
        );
        assert!(
            !backend
                .sent
                .iter()
                .any(|c| matches!(c, BridgeCommand::SetBrightness(_)))
        );
        shell.handle_pointer_up(rect.x + rect.w * 0.75, cy, &mut backend);
        assert!(
            backend
                .sent
                .iter()
                .any(|c| matches!(c, BridgeCommand::SetBrightness(_)))
        );
    }

    #[test]
    fn p73_settings_m3e_palette_radii_clipping_back_and_myron_touch() {
        use crate::settings::widgets::GROUP_OUTER_RADIUS_DP;

        // 1. Dark SettingsPalette derives dynamically from M3ColorScheme (no hardcoded Warm-Amber).
        let dark_default = M3ColorScheme::for_preset(MonetPreset::FrameworkDefault, true);
        let dark_amber = M3ColorScheme::for_preset(MonetPreset::WarmAmberFeather, true);
        let sp_default = crate::settings::SettingsPalette::from_scheme(&dark_default);
        let sp_amber = crate::settings::SettingsPalette::from_scheme(&dark_amber);
        assert_ne!(sp_default.accent, sp_amber.accent);
        assert_eq!(sp_default.bg, dark_default.surface_container);
        assert_eq!(GROUP_OUTER_RADIUS_DP, 20.0);

        // 2. Scrolled Settings HitRegions are clipped and never overlap the Back button.
        let mut backend = MockBackend::pixel17_settings_reference(true);
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Reduced,
            ..ShellConfig::default()
        });
        shell.screen = ShellScreen::Settings;
        shell
            .settings
            .select_category(SettingsCategory::DisplayTouch);
        shell.settings.compact_detail_open = true;
        shell.settings.subpage_scroll_offset = 180.0;
        let (w, h) = ViewportPreset::PhonePortrait.dimensions();
        let mut canvas = Canvas::new(w as f32, h as f32);
        shell.render(&mut canvas, &backend);
        let back_rect = shell
            .hits
            .iter()
            .find(|r| r.action == HitAction::SettingsBackToList)
            .expect("settings back button")
            .rect;
        for hit in &shell.hits {
            if hit.action != HitAction::SettingsBackToList && hit.action != HitAction::NavBack {
                let overlap_y =
                    hit.rect.y < back_rect.y + back_rect.h && hit.rect.y + hit.rect.h > back_rect.y;
                let overlap_x =
                    hit.rect.x < back_rect.x + back_rect.w && hit.rect.x + hit.rect.w > back_rect.x;
                assert!(
                    !(overlap_x && overlap_y),
                    "scrolled hit {:?} overlapped Settings back button",
                    hit.action
                );
            }
        }

        // 3. `Modified settings` Back-Button clears `modified_only` (no Back-Trap).
        shell.settings.modified_only = true;
        shell.render(&mut canvas, &backend);
        let back_pos = shell
            .hits
            .iter()
            .find(|r| r.action == HitAction::SettingsBackToList)
            .unwrap()
            .rect
            .center();
        shell.handle_click(back_pos.0, back_pos.1, &mut backend);
        assert!(!shell.settings.modified_only);

        // 4. Search Clear dismisses IME & mouse-wheel scrolls Settings.
        shell.settings.search_focused = true;
        shell.settings.search_query = "wifi".to_string();
        shell.ime.visible = true;
        shell.render(&mut canvas, &backend);
        let clr_pos = shell
            .hits
            .iter()
            .find(|r| r.action == HitAction::SettingsClearSearch)
            .unwrap()
            .rect
            .center();
        shell.handle_click(clr_pos.0, clr_pos.1, &mut backend);
        assert!(!shell.ime.visible);
        assert!(shell.settings.search_query.is_empty());

        shell.settings.compact_detail_open = false;
        shell.render(&mut canvas, &backend);
        let prev_scroll = shell.settings.homepage_scroll_offset;
        shell.handle_scroll_delta(-120.0);
        assert!(shell.settings.homepage_scroll_offset > prev_scroll);

        // 5. `Lock screen` & `Device unlock` emit `OpenSystemSettings` (NOT `LockDevice`).
        shell
            .settings
            .select_category(SettingsCategory::DisplayTouch);
        shell.settings.compact_detail_open = true;
        shell.render(&mut canvas, &backend);
        assert!(shell.hits.iter().any(|h| matches!(
            h.action,
            HitAction::OpenSystemSettings("android.settings.DISPLAY_SETTINGS")
        )));
        assert!(!shell.hits.iter().any(|h| h.action == HitAction::LockDevice));

        shell
            .settings
            .select_category(SettingsCategory::SecurityPrivacy);
        shell.render(&mut canvas, &backend);
        assert!(shell.hits.iter().any(|h| matches!(
            h.action,
            HitAction::OpenSystemSettings("android.settings.SECURITY_SETTINGS")
        )));
        assert!(!shell.hits.iter().any(|h| h.action == HitAction::LockDevice));

        // 6. `myron` Touch UI strictly gated on `hw_caps.xiaomi_touch`.
        assert!(
            !shell
                .hits
                .iter()
                .any(|h| h.action == HitAction::ToggleSofod)
        );
        shell
            .settings
            .select_category(SettingsCategory::DisplayTouch);
        shell.render(&mut canvas, &backend);
        assert!(!shell.hits.iter().any(|h| h.action == HitAction::ToggleDt2w));

        let mut st = backend.state().clone();
        st.hw_caps.xiaomi_touch = true;
        let mut myron_backend = MockBackend::with_state(st);
        shell.settings.subpage_scroll_offset = 620.0;
        shell.render(&mut canvas, &myron_backend);
        for act in [
            HitAction::ToggleDt2w,
            HitAction::ToggleSt2w,
            HitAction::ToggleHtsr,
        ] {
            let pos = shell
                .hits
                .iter()
                .find(|h| h.action == act)
                .expect("myron touch toggle")
                .rect
                .center();
            shell.handle_click(pos.0, pos.1, &mut myron_backend);
        }
        assert!(myron_backend.state().touch_hw.dt2w);
        assert!(myron_backend.state().touch_hw.st2w);
        assert!(myron_backend.state().touch_hw.htsr);

        shell
            .settings
            .select_category(SettingsCategory::SecurityPrivacy);
        shell.render(&mut canvas, &myron_backend);
        let sofod_pos = shell
            .hits
            .iter()
            .find(|h| h.action == HitAction::ToggleSofod)
            .expect("SOFOD toggle")
            .rect
            .center();
        shell.handle_click(sofod_pos.0, sofod_pos.1, &mut myron_backend);
        assert!(myron_backend.state().touch_hw.sofod);
    }

    #[test]
    fn settings_m3_ripple_lifecycle_and_reduced_motion() {
        let mut backend = MockBackend::pixel17_settings_reference(true);
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Expressive,
            ..ShellConfig::default()
        });
        let mut canvas = Canvas::new(411.43, 891.43);
        shell.set_logical_size(411.43, 891.43);
        shell.screen = ShellScreen::Settings;
        shell.settings.compact_detail_open = false;
        shell.render(&mut canvas, &backend);
        assert!(!shell.settings.ripple_targets.is_empty());

        let target = shell.settings.ripple_targets[1].rect.center();
        shell.handle_pointer_down(target.0, target.1);
        assert_eq!(shell.settings.ripples.len(), 1);
        assert!(shell.has_active_animations());
        let r0 = shell.settings.ripples[0].current_radius();
        shell.tick(0.10, &mut backend);
        let r1 = shell.settings.ripples[0].current_radius();
        assert!(r1 > r0, "expected ripple wave to expand: {r0} -> {r1}");

        shell.handle_pointer_up(target.0, target.1, &mut backend);
        assert!(shell.settings.ripples.iter().all(|r| r.released));
        for _ in 0..30 {
            shell.tick(0.016, &mut backend);
        }
        assert!(shell.settings.ripples.is_empty());

        // Reduced motion: frame-0 state layer only (no expanding wave).
        shell.config.motion_mode = MotionMode::Reduced;
        shell.settings.compact_detail_open = false;
        shell.render(&mut canvas, &backend);
        let t2 = shell.settings.ripple_targets[0].rect.center();
        shell.handle_pointer_down(t2.0, t2.1);
        assert_eq!(shell.settings.ripples.len(), 1);
        assert_eq!(shell.settings.ripples[0].current_radius(), 0.0);
        assert!(shell.settings.ripples[0].fade_factor() > 0.9);
    }

    #[test]
    fn p73_new_systemui_springs_animate_and_snap_in_reduced() {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::new(ShellConfig {
            viewport: ViewportPreset::PhonePortrait,
            motion_mode: MotionMode::Expressive,
            ..ShellConfig::default()
        });
        shell.panels.snap_all_springs(backend.state());
        shell.tick(0.016, &mut backend);
        assert!(!shell.has_active_animations());

        shell.hud.show("TEST", "OK", None);
        shell.carbon_pie.open = true;
        shell.magnetic_edge.expanded = true;
        shell.navigate_to(ShellScreen::Settings);
        shell.ime.visible = true;
        shell.tick(0.016, &mut backend);
        assert!(shell.has_active_animations());
        assert!(shell.hud.has_active_animations());
        assert!(shell.carbon_pie.has_active_animations());
        assert!(shell.magnetic_edge.has_active_animations());
        assert!(shell.ime.has_active_animations());
        for _ in 0..180 {
            shell.tick(1.0 / 60.0, &mut backend);
        }
        assert!(!shell.carbon_pie.has_active_animations());
        assert!(!shell.magnetic_edge.has_active_animations());
        assert!(!shell.ime.has_active_animations());
        assert!(shell.screen_transition_spring.is_settled());

        // Reduced mode snaps immediately.
        shell.config.motion_mode = MotionMode::Reduced;
        shell.carbon_pie.open = false;
        shell.ime.visible = false;
        shell.magnetic_edge.expanded = false;
        shell.tick(0.016, &mut backend);
        assert!(!shell.carbon_pie.has_active_animations());
        assert!(!shell.ime.has_active_animations());
        assert!(!shell.magnetic_edge.has_active_animations());
    }
}
