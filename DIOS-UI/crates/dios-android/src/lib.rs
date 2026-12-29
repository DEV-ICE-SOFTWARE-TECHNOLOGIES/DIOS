//! Android NDK runtime & `NativeActivity` entry point for `DIOSShell`.
//!
//! `AndroidShellRuntime` is platform-independent so DPI scaling, touch dispatch,
//! back navigation, and `SonicEvent -> BridgeCommand::TriggerSonic` forwarding are
//! unit-tested on the host alongside the `aarch64-linux-android` NDK build.

pub mod asurface_control;
pub mod texture_loader;

#[cfg(target_os = "android")]
mod android_entry;

#[cfg(target_os = "android")]
mod overlay_jni;

#[cfg(unix)]
use dios_ipc::SocketBackend;
use dios_ipc::{BridgeCommand, SystemBackend};
use dios_shell::sonic::HapticPattern;
use dios_shell::{DiosShell, ShellConfig, ShellScreen};
use dios_widgets::Canvas;

/// Platform-independent runtime bridging Android surface/input events to `DiosShell`.
pub struct AndroidShellRuntime<B: SystemBackend> {
    pub shell: DiosShell,
    pub backend: B,
    pub canvas: Canvas,
    pub density_scale: f32,
}

impl<B: SystemBackend> AndroidShellRuntime<B> {
    pub fn new(backend: B) -> Self {
        let mut shell = DiosShell::new(ShellConfig::default());
        shell.set_logical_size(390.0, 844.0);
        Self {
            shell,
            backend,
            canvas: Canvas::new(390.0, 844.0),
            density_scale: 1.0,
        }
    }

    /// Converts physical Android surface dimensions + DPI into logical dp and updates `DiosShell`.
    pub fn update_surface_metrics(&mut self, phys_width: u32, phys_height: u32, density_dpi: u32) {
        let scale = (density_dpi as f32 / 160.0).clamp(1.0, 4.0);
        self.density_scale = scale;
        let logical_w = (phys_width.max(1) as f32) / scale;
        let logical_h = (phys_height.max(1) as f32) / scale;
        self.shell.set_logical_size(logical_w, logical_h);
    }

    #[inline]
    fn to_logical(&self, phys_x: f32, phys_y: f32) -> (f32, f32) {
        let inv = 1.0 / self.density_scale.max(1.0);
        (phys_x * inv, phys_y * inv)
    }

    pub fn on_touch_down(&mut self, phys_x: f32, phys_y: f32) {
        let (x, y) = self.to_logical(phys_x, phys_y);
        self.shell.handle_pointer_down(x, y);
    }

    pub fn on_touch_move(&mut self, phys_x: f32, phys_y: f32) {
        let (x, y) = self.to_logical(phys_x, phys_y);
        self.shell.handle_pointer_move(x, y, &mut self.backend);
    }

    pub fn on_touch_up(&mut self, phys_x: f32, phys_y: f32) {
        let (x, y) = self.to_logical(phys_x, phys_y);
        self.shell.handle_pointer_up(x, y, &mut self.backend);
    }

    pub fn on_key_char(&mut self, ch: char) {
        self.shell.handle_text_input(ch);
    }

    pub fn on_backspace(&mut self) {
        self.shell.handle_backspace();
    }

    pub fn on_enter(&mut self) {
        self.shell.handle_enter(&mut self.backend);
    }

    /// Handles Android hardware/system Back navigation without panicking.
    pub fn on_back_pressed(&mut self) {
        self.shell.sonic.emit(dios_shell::sonic::SonicCue::NavBack);
        if self.shell.ime.visible {
            self.shell.ime.visible = false;
            self.shell.launcher.folder_editing_title = false;
        } else if self.shell.power_menu.is_visible() {
            self.shell.power_menu.close(self.shell.config.motion_mode);
        } else if self.shell.volume_overlay.is_visible() {
            self.shell
                .volume_overlay
                .close(self.shell.config.motion_mode);
        } else if self.shell.launcher.is_folder_open() {
            self.shell
                .launcher
                .close_folder(self.shell.config.motion_mode);
        } else if self.shell.screen == ShellScreen::AppDrawer {
            self.shell
                .launcher
                .set_drawer_fraction(0.0, false, self.shell.config.motion_mode);
            self.shell.navigate_to(ShellScreen::Homescreen);
        } else if self.shell.lockscreen.pin_open {
            self.shell
                .lockscreen
                .set_pin_open(false, self.shell.config.motion_mode);
            self.shell.lockscreen.emergency_notice = false;
            self.shell.lockscreen.clear_credential();
        } else if self.shell.panels.active != dios_shell::panels::ActivePanel::None {
            self.shell.panels.close(self.shell.config.motion_mode);
        } else if self.shell.screen == ShellScreen::Settings {
            if self.shell.settings.modified_only {
                self.shell.settings.modified_only = false;
            } else if self.shell.settings.search_focused
                || !self.shell.settings.search_query.trim().is_empty()
            {
                self.shell.settings.search_query.clear();
                self.shell.settings.search_focused = false;
                self.shell.settings.search_scroll_offset = 0.0;
                self.shell.ime.visible = false;
            } else if self.shell.settings.compact_detail_open {
                self.shell
                    .settings
                    .set_detail_open(false, self.shell.config.motion_mode);
                self.shell.settings.subpage_scroll_offset = 0.0;
                self.shell.settings.scroll_offset = 0.0;
            } else if !self.backend.state().is_locked() {
                self.shell.navigate_to(ShellScreen::Homescreen);
            }
        } else if !self.backend.state().is_locked()
            && self.shell.pending_screen.unwrap_or(self.shell.screen) != ShellScreen::Homescreen
        {
            self.shell.navigate_to(ShellScreen::Homescreen);
        }
    }

    /// Advances simulation/IPC, forwards `SonicEvent`s to the backend, and renders into `self.canvas`.
    pub fn tick_and_render(&mut self, dt_sec: f32) {
        self.shell.tick(dt_sec, &mut self.backend);
        self.forward_sonic_events();
        self.shell.render(&mut self.canvas, &self.backend);
    }

    /// Drains queued IBM Sonic events and forwards them to the `SystemBackend`.
    pub fn forward_sonic_events(&mut self) {
        for ev in self.shell.sonic.drain_events() {
            let haptic_kind = match ev.haptic {
                HapticPattern::None => 0,
                HapticPattern::MicroTick => 1,
                HapticPattern::Confirm => 2,
                HapticPattern::HeavyPulse => 3,
                HapticPattern::ErrorDouble => 4,
            };
            self.backend.send(BridgeCommand::TriggerSonic {
                harmonic_hz: ev.harmonic_hz,
                duration_ms: ev.duration_ms,
                gain: ev.gain,
                haptic_kind,
            });
        }
    }
}

#[cfg(unix)]
impl AndroidShellRuntime<SocketBackend> {
    /// Creates an Android runtime connected to the default `DIOSBridge` abstract Unix socket.
    pub fn connect_default() -> Self {
        Self::new(SocketBackend::connect_default())
    }

    /// Ticks socket events, synchronizes IME visibility requests from `DIOSBridge`, and renders.
    pub fn tick_socket_and_render(&mut self, dt_sec: f32) {
        self.tick_and_render(dt_sec);
        if let Some(vis) = self.backend.take_ime_visibility_change() {
            self.shell.ime.visible = vis;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dios_ipc::MockBackend;
    use dios_tokens::ViewportPreset;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Clone)]
    struct RecordingBackend {
        inner: MockBackend,
        sent: Rc<RefCell<Vec<BridgeCommand>>>,
    }

    impl RecordingBackend {
        fn new() -> Self {
            Self {
                inner: MockBackend::new(),
                sent: Rc::new(RefCell::new(Vec::new())),
            }
        }
    }

    impl SystemBackend for RecordingBackend {
        fn state(&self) -> &dios_ipc::SystemState {
            self.inner.state()
        }

        fn send(&mut self, cmd: BridgeCommand) {
            self.sent.borrow_mut().push(cmd.clone());
            self.inner.send(cmd);
        }

        fn tick(&mut self, dt_sec: f32) {
            self.inner.tick(dt_sec);
        }
    }

    #[test]
    fn android_runtime_scales_dpi_and_updates_breakpoints() {
        let mut rt = AndroidShellRuntime::new(MockBackend::new());

        // Typical phone portrait: 1080x2400 @ 420dpi (2.625x) -> ~411x914 dp
        rt.update_surface_metrics(1080, 2400, 420);
        assert!((rt.density_scale - 2.625).abs() < 1e-4);
        assert_eq!(rt.shell.config.viewport, ViewportPreset::PhonePortrait);
        let m = rt.shell.layout_metrics();
        assert!((m.viewport.w - 411.42856).abs() < 0.1);
        assert!(!m.is_master_detail);

        // Tablet: 2560x1600 @ 320dpi (2.0x) -> 1280x800 dp
        rt.update_surface_metrics(2560, 1600, 320);
        assert_eq!(rt.density_scale, 2.0);
        assert_eq!(rt.shell.config.viewport, ViewportPreset::Tablet);
        assert!(rt.shell.layout_metrics().is_master_detail);
    }

    #[test]
    fn android_runtime_dispatches_touch_back_and_sonic_commands() {
        let rec = RecordingBackend::new();
        let sent = Rc::clone(&rec.sent);
        let mut rt = AndroidShellRuntime::new(rec);
        rt.update_surface_metrics(780, 1688, 320); // 2.0x -> 390x844 dp
        rt.tick_and_render(0.016);

        // Open QuickSettings via status bar or navigate to Settings and back
        rt.shell.navigate_to(ShellScreen::Settings);
        rt.tick_and_render(0.016);
        assert!(
            sent.borrow()
                .iter()
                .any(|c| matches!(c, BridgeCommand::TriggerSonic { .. }))
        );

        rt.shell.ime.visible = true;
        rt.on_back_pressed();
        assert!(!rt.shell.ime.visible);
        assert_eq!(
            rt.shell.pending_screen.unwrap_or(rt.shell.screen),
            ShellScreen::Settings
        );

        rt.on_back_pressed();
        assert_eq!(
            rt.shell.pending_screen.unwrap_or(rt.shell.screen),
            ShellScreen::Homescreen
        );

        // Touch down/up at physical coords maps cleanly to logical coords
        rt.on_touch_down(200.0, 200.0);
        rt.on_touch_up(200.0, 200.0);
        rt.tick_and_render(0.016);

        // Back from AppDrawer closes drawer back to Homescreen
        rt.shell.screen = ShellScreen::AppDrawer;
        rt.shell.pending_screen = None;
        rt.shell.launcher.drawer_spring.snap(1.0);
        rt.on_back_pressed();
        assert_eq!(
            rt.shell.pending_screen.unwrap_or(rt.shell.screen),
            ShellScreen::Homescreen
        );
    }
}
