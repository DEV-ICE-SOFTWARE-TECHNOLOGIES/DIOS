//! Live Unix-domain-socket IPC client connecting `dios-shell` to `DIOSBridge`.
//!
//! Uses length-prefixed JSON framing (`encode_frame` / `decode_frame`) with
//! automatic reconnect and zero `.unwrap()` / `.expect()` in production paths.

use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::backend::SystemBackend;
use crate::protocol::{IpcError, MAX_FRAME_BYTES, decode_frame, encode_frame};
use crate::state::{BridgeCommand, BridgeEvent, CredentialAuthResult, SystemState};

/// Default Linux/Android abstract Unix socket name hosted by `DIOSBridgeServer`.
pub const DEFAULT_ABSTRACT_SOCKET: &str = "dios_bridge_v1";

const MAX_READ_BUF: usize = MAX_FRAME_BYTES + 4;
const INITIAL_BACKOFF_MS: u64 = 250;
const MAX_BACKOFF_MS: u64 = 2000;

/// Target Unix-domain-socket address for [`SocketBackend`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocketEndpoint {
    /// Linux / Android abstract namespace socket (no leading `\0` needed).
    Abstract(String),
    /// Filesystem Unix-domain-socket path.
    Path(PathBuf),
}

fn connect_endpoint(endpoint: &SocketEndpoint) -> std::io::Result<UnixStream> {
    match endpoint {
        SocketEndpoint::Abstract(name) => {
            #[cfg(target_os = "linux")]
            {
                use std::os::linux::net::SocketAddrExt;
                use std::os::unix::net::SocketAddr;

                let addr = SocketAddr::from_abstract_name(name.as_bytes())?;
                UnixStream::connect_addr(&addr)
            }
            #[cfg(target_os = "android")]
            {
                use std::os::android::net::SocketAddrExt;
                use std::os::unix::net::SocketAddr;

                let addr = SocketAddr::from_abstract_name(name.as_bytes())?;
                UnixStream::connect_addr(&addr)
            }
            #[cfg(not(any(target_os = "linux", target_os = "android")))]
            {
                let _ = name;
                Err(std::io::Error::new(
                    ErrorKind::Unsupported,
                    "abstract Unix sockets are only supported on Linux and Android",
                ))
            }
        }
        SocketEndpoint::Path(path) => UnixStream::connect(path),
    }
}

/// Live [`SystemBackend`] implementation backed by a Unix-domain-socket connection
/// to `DIOSBridge`.
pub struct SocketBackend {
    state: SystemState,
    connected: Arc<AtomicBool>,
    pending_ime_visibility: Option<bool>,
    pending_credential_result: Option<CredentialAuthResult>,
    had_events_last_tick: bool,
    cmd_tx: mpsc::Sender<BridgeCommand>,
    event_rx: mpsc::Receiver<BridgeEvent>,
    shutdown: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl SocketBackend {
    /// Connects to the default `DIOSBridge` abstract socket (`dios_bridge_v1`).
    pub fn connect_default() -> Self {
        Self::new(SocketEndpoint::Abstract(
            DEFAULT_ABSTRACT_SOCKET.to_string(),
        ))
    }

    /// Connects to a specific [`SocketEndpoint`] on a background worker thread.
    pub fn new(endpoint: SocketEndpoint) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<BridgeCommand>();
        let (event_tx, event_rx) = mpsc::channel::<BridgeEvent>();
        let connected = Arc::new(AtomicBool::new(false));
        let shutdown = Arc::new(AtomicBool::new(false));

        let worker_connected = Arc::clone(&connected);
        let worker_shutdown = Arc::clone(&shutdown);

        let worker = thread::Builder::new()
            .name("dios-ipc-client".to_string())
            .spawn(move || {
                run_worker(
                    endpoint,
                    cmd_rx,
                    event_tx,
                    worker_connected,
                    worker_shutdown,
                );
            })
            .ok();

        Self {
            state: SystemState::offline_default(),
            connected,
            pending_ime_visibility: None,
            pending_credential_result: None,
            had_events_last_tick: false,
            cmd_tx,
            event_rx,
            shutdown,
            worker,
        }
    }

    /// Returns `true` when the background socket is currently connected to `DIOSBridge`.
    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }

    /// Returns the latest pending IME visibility change requested by `DIOSBridge`, if any.
    pub fn take_ime_visibility_change(&mut self) -> Option<bool> {
        self.pending_ime_visibility.take()
    }

    /// Returns `true` if the most recent `tick()` processed at least one inbound IPC event.
    pub fn had_events_last_tick(&self) -> bool {
        self.had_events_last_tick
    }

    fn apply_optimistic_update(&mut self, cmd: &BridgeCommand) {
        match cmd {
            BridgeCommand::SetWifi(on) => {
                self.state.network.wifi_enabled = *on;
                if !*on {
                    self.state.network.wifi_ssid = None;
                }
            }
            BridgeCommand::SetBluetooth(on) => {
                self.state.network.bluetooth_enabled = *on;
            }
            BridgeCommand::SetFlashlight(on) => {
                self.state.flashlight = *on;
            }
            BridgeCommand::SetAutoRotate(on) => {
                self.state.auto_rotate = *on;
            }
            BridgeCommand::SetDnd(on) => {
                self.state.dnd_enabled = *on;
            }
            BridgeCommand::SetBrightness(v) | BridgeCommand::SetTemporaryBrightness(v) => {
                self.state.brightness = v.clamp(0.02, 1.0);
            }
            BridgeCommand::SetMediaVolume(v) => {
                self.state.audio.media_volume = v.clamp(0.0, 1.0);
                self.state.audio.muted = self.state.audio.media_volume <= 0.001;
            }
            BridgeCommand::SetCallVolume(v) => {
                self.state.audio.call_volume = v.clamp(0.0, 1.0);
            }
            BridgeCommand::SetRingVolume(v) => {
                self.state.audio.ring_volume = v.clamp(0.0, 1.0);
            }
            BridgeCommand::SetAlarmVolume(v) => {
                self.state.audio.alarm_volume = v.clamp(0.0, 1.0);
            }
            BridgeCommand::SetTorchLevel(v) => {
                self.state.torch_level = v.clamp(0.01, 1.0);
            }
            BridgeCommand::WakeFromAod => {
                self.state.keyguard.dozing = false;
            }
            BridgeCommand::DismissNotification(id) => {
                self.state.notifications.retain(|n| n.id != *id);
            }
            BridgeCommand::ClearAllNotifications => {
                self.state.notifications.clear();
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
            _ => {}
        }
    }
}

impl SystemBackend for SocketBackend {
    fn state(&self) -> &SystemState {
        &self.state
    }

    fn send(&mut self, cmd: BridgeCommand) {
        self.apply_optimistic_update(&cmd);
        let _ = self.cmd_tx.send(cmd);
    }

    fn take_credential_result(&mut self) -> Option<CredentialAuthResult> {
        self.pending_credential_result.take()
    }

    fn tick(&mut self, dt_sec: f32) {
        if self.state.keyguard.lockout_until_ms > 0 {
            let dec_ms = (dt_sec.max(0.0) * 1000.0).round() as u64;
            self.state.keyguard.lockout_until_ms =
                self.state.keyguard.lockout_until_ms.saturating_sub(dec_ms);
        }
        let mut received = false;
        while let Ok(event) = self.event_rx.try_recv() {
            received = true;
            match event {
                BridgeEvent::StateSync(mut new_state) => {
                    if new_state.locked && !new_state.keyguard.locked {
                        new_state.keyguard.locked = true;
                    }
                    self.state = *new_state;
                }
                BridgeEvent::TelemetryUpdate(tel) => {
                    self.state.telemetry = tel;
                }
                BridgeEvent::NotificationPosted(item) => {
                    self.state.notifications.retain(|n| n.id != item.id);
                    self.state.notifications.insert(0, item);
                }
                BridgeEvent::ImeVisibilityChanged(visible) => {
                    self.pending_ime_visibility = Some(visible);
                }
                BridgeEvent::CredentialResult(res) => {
                    self.state.keyguard.lockout_until_ms = res.lockout_until_ms;
                    self.state.keyguard.failed_attempts = res.failed_attempts;
                    if res.matched {
                        self.state.locked = false;
                        self.state.keyguard.locked = false;
                    }
                    self.pending_credential_result = Some(res);
                }
            }
        }
        self.had_events_last_tick = received;
    }
}

impl Drop for SocketBackend {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

fn run_worker(
    endpoint: SocketEndpoint,
    cmd_rx: mpsc::Receiver<BridgeCommand>,
    event_tx: mpsc::Sender<BridgeEvent>,
    connected: Arc<AtomicBool>,
    shutdown: Arc<AtomicBool>,
) {
    let mut backoff_ms = INITIAL_BACKOFF_MS;

    while !shutdown.load(Ordering::Relaxed) {
        match connect_endpoint(&endpoint) {
            Ok(mut stream) => {
                let _ = stream.set_nonblocking(true);
                let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
                connected.store(true, Ordering::Relaxed);
                backoff_ms = INITIAL_BACKOFF_MS;

                if let Ok(sync_frame) = encode_frame(&BridgeCommand::RequestStateSync) {
                    let _ = stream.write_all(&sync_frame);
                }

                pump_connection(&mut stream, &cmd_rx, &event_tx, &shutdown);
                connected.store(false, Ordering::Relaxed);
            }
            Err(_) => {
                connected.store(false, Ordering::Relaxed);
                // Drain stale queued commands while disconnected so they don't pile up.
                while cmd_rx.try_recv().is_ok() {}
            }
        }

        if shutdown.load(Ordering::Relaxed) {
            break;
        }
        sleep_interruptible(Duration::from_millis(backoff_ms), &shutdown);
        backoff_ms = (backoff_ms * 2).min(MAX_BACKOFF_MS);
    }
}

fn sleep_interruptible(total: Duration, shutdown: &AtomicBool) {
    let step = Duration::from_millis(50);
    let mut elapsed = Duration::ZERO;
    while elapsed < total && !shutdown.load(Ordering::Relaxed) {
        let chunk = (total - elapsed).min(step);
        thread::sleep(chunk);
        elapsed += chunk;
    }
}

fn pump_connection(
    stream: &mut UnixStream,
    cmd_rx: &mpsc::Receiver<BridgeCommand>,
    event_tx: &mpsc::Sender<BridgeEvent>,
    shutdown: &AtomicBool,
) {
    let mut rx_buf: Vec<u8> = Vec::with_capacity(8192);
    let mut scratch = [0u8; 4096];
    let mut idle_loops: u32 = 0;

    while !shutdown.load(Ordering::Relaxed) {
        let mut did_work = false;

        // 1. Flush all outbound commands immediately without blocking on reads.
        while let Ok(cmd) = cmd_rx.try_recv() {
            did_work = true;
            let Ok(frame) = encode_frame(&cmd) else {
                continue;
            };
            if stream.write_all(&frame).is_err() {
                return;
            }
        }

        // 2. Drain inbound frames non-blockingly until WouldBlock.
        loop {
            match stream.read(&mut scratch) {
                Ok(0) => return,
                Ok(n) => {
                    did_work = true;
                    if rx_buf.len().saturating_add(n) > MAX_READ_BUF {
                        return;
                    }
                    rx_buf.extend_from_slice(&scratch[..n]);
                    loop {
                        match decode_frame::<BridgeEvent>(&rx_buf) {
                            Ok((ev, consumed)) => {
                                rx_buf.drain(..consumed);
                                if event_tx.send(ev).is_err() {
                                    return;
                                }
                            }
                            Err(IpcError::IncompleteFrame { .. }) => break,
                            Err(IpcError::FrameTooLarge(_)) | Err(IpcError::Json(_)) => return,
                        }
                    }
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock => break,
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(err) if err.kind() == ErrorKind::TimedOut => break,
                Err(_) => return,
            }
        }

        if did_work {
            idle_loops = 0;
        } else {
            idle_loops = idle_loops.saturating_add(1);
            let sleep_ms = if idle_loops <= 20 { 1 } else { 4 };
            thread::sleep(Duration::from_millis(sleep_ms));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{NotificationItem, TelemetrySnapshot};
    use std::os::unix::net::UnixListener;
    use std::time::Instant;

    fn wait_until(timeout: Duration, mut pred: impl FnMut() -> bool) -> bool {
        let start = Instant::now();
        while start.elapsed() < timeout {
            if pred() {
                return true;
            }
            thread::sleep(Duration::from_millis(15));
        }
        pred()
    }

    fn read_command_frame(stream: &mut UnixStream) -> BridgeCommand {
        let mut buf = Vec::new();
        let mut tmp = [0u8; 1024];
        loop {
            let n = stream.read(&mut tmp).expect("read cmd");
            assert!(n > 0, "unexpected EOF waiting for command");
            buf.extend_from_slice(&tmp[..n]);
            match decode_frame::<BridgeCommand>(&buf) {
                Ok((cmd, _)) => return cmd,
                Err(IpcError::IncompleteFrame { .. }) => continue,
                Err(e) => panic!("decode error: {e}"),
            }
        }
    }

    #[test]
    fn socket_backend_syncs_state_receives_events_and_reconnects() {
        let sock_path = std::env::temp_dir().join(format!(
            "dios_ipc_test_{}_{:?}.sock",
            std::process::id(),
            thread::current().id()
        ));
        let _ = std::fs::remove_file(&sock_path);

        let listener = UnixListener::bind(&sock_path).expect("bind unix listener");
        let server_handle = thread::spawn(move || {
            // Session 1: accept, read RequestStateSync, send StateSync + events, read SetWifi, drop.
            let (mut s1, _) = listener.accept().expect("accept 1");
            s1.set_read_timeout(Some(Duration::from_secs(3)))
                .expect("timeout");
            assert_eq!(read_command_frame(&mut s1), BridgeCommand::RequestStateSync);

            let mut state = SystemState::offline_default();
            state.time_label = "14:22".to_string();
            state.network.wifi_enabled = true;
            state.network.wifi_ssid = Some("TEST-NET".to_string());
            s1.write_all(&encode_frame(&BridgeEvent::StateSync(Box::new(state))).expect("encode"))
                .expect("write sync");
            s1.write_all(
                &encode_frame(&BridgeEvent::NotificationPosted(NotificationItem {
                    id: 99,
                    app_name: "TestApp".to_string(),
                    title: "Ping".to_string(),
                    body: "Hello DIOS".to_string(),
                    timestamp: "14:22".to_string(),
                    actions: vec![],
                    inline_reply: None,
                    silo: crate::state::NotificationSilo::Silent,
                    group_key: None,
                    ongoing: false,
                    category: None,
                }))
                .expect("encode notif"),
            )
            .expect("write notif");
            s1.write_all(
                &encode_frame(&BridgeEvent::TelemetryUpdate(TelemetrySnapshot {
                    cpu_percent: 33.5,
                    ram_used_mb: 3000,
                    ram_total_mb: 8192,
                    refresh_hz: 120,
                    zram_enabled: true,
                    bt_codec: String::new(),
                    display_gamut: String::new(),
                    cam_active: false,
                    mic_active: false,
                    gps_active: false,
                    cam_kill_switch: false,
                    mic_kill_switch: false,
                    gps_kill_switch: false,
                }))
                .expect("encode tel"),
            )
            .expect("write tel");
            s1.write_all(&encode_frame(&BridgeEvent::ImeVisibilityChanged(true)).expect("ime"))
                .expect("write ime");

            assert_eq!(read_command_frame(&mut s1), BridgeCommand::SetWifi(false));
            drop(s1);

            // Session 2: verify automatic reconnect after server drop.
            let (mut s2, _) = listener.accept().expect("accept 2");
            s2.set_read_timeout(Some(Duration::from_secs(3)))
                .expect("timeout 2");
            assert_eq!(read_command_frame(&mut s2), BridgeCommand::RequestStateSync);
            let mut state2 = SystemState::offline_default();
            state2.time_label = "14:23".to_string();
            s2.write_all(&encode_frame(&BridgeEvent::StateSync(Box::new(state2))).expect("encode"))
                .expect("write sync 2");
            assert_eq!(
                read_command_frame(&mut s2),
                BridgeCommand::LaunchApp("org.dios.dialer".to_string())
            );
        });

        let mut backend = SocketBackend::new(SocketEndpoint::Path(sock_path.clone()));
        assert!(wait_until(Duration::from_secs(3), || {
            backend.tick(0.016);
            backend.is_connected() && backend.state().time_label == "14:22"
        }));
        assert_eq!(backend.state().notifications.len(), 1);
        assert_eq!(backend.state().notifications[0].id, 99);
        assert_eq!(backend.state().telemetry.refresh_hz, 120);
        assert_eq!(backend.take_ime_visibility_change(), Some(true));
        assert_eq!(backend.take_ime_visibility_change(), None);

        backend.send(BridgeCommand::SetWifi(false));
        assert!(!backend.state().network.wifi_enabled);

        // Wait for reconnect + second StateSync
        assert!(wait_until(Duration::from_secs(4), || {
            backend.tick(0.016);
            backend.state().time_label == "14:23"
        }));
        backend.send(BridgeCommand::LaunchApp("org.dios.dialer".to_string()));

        server_handle.join().expect("server thread");
        drop(backend);
        let _ = std::fs::remove_file(&sock_path);
    }

    #[cfg(any(target_os = "linux", target_os = "android"))]
    #[test]
    fn socket_backend_supports_linux_abstract_socket() {
        use std::os::linux::net::SocketAddrExt;
        use std::os::unix::net::SocketAddr;

        let name = format!("dios_bridge_test_{}", std::process::id());
        let addr = SocketAddr::from_abstract_name(name.as_bytes()).expect("abstract addr");
        let listener = UnixListener::bind_addr(&addr).expect("bind abstract listener");

        let server_handle = thread::spawn(move || {
            let (mut s, _) = listener.accept().expect("accept abstract");
            s.set_read_timeout(Some(Duration::from_secs(2)))
                .expect("timeout");
            assert_eq!(read_command_frame(&mut s), BridgeCommand::RequestStateSync);
            let mut st = SystemState::offline_default();
            st.date_label = "ABSTRACT OK".to_string();
            s.write_all(&encode_frame(&BridgeEvent::StateSync(Box::new(st))).expect("encode"))
                .expect("write");
        });

        let mut backend = SocketBackend::new(SocketEndpoint::Abstract(name));
        assert!(wait_until(Duration::from_secs(3), || {
            backend.tick(0.016);
            backend.state().date_label == "ABSTRACT OK"
        }));
        server_handle.join().expect("abstract server");
    }
}
