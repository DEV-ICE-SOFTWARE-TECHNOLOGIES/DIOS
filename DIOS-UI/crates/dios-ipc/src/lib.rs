//! Typed Unix-domain-socket IPC protocol (`dios-shell` <-> `DIOSBridge` / `diosd`)
//! and layout-agnostic system state models + mock backend.

pub mod backend;
#[cfg(unix)]
pub mod client;
pub mod protocol;
pub mod state;

pub use backend::{MockBackend, SystemBackend};
#[cfg(unix)]
pub use client::{DEFAULT_ABSTRACT_SOCKET, SocketBackend, SocketEndpoint};
pub use protocol::{IPC_PROTOCOL_VERSION, IpcError, MAX_FRAME_BYTES, decode_frame, encode_frame};
pub use state::{
    AppEntry, AppVolumeEntry, AudioProState, AudioState, BackTapAction, BatteryState,
    BridgeCommand, BridgeEvent, BtAudioCodec, BtDeviceEntry, CallLogEntry, CallPhase, CallState,
    ContactEntry, CredentialAuthResult, CredentialType, DeviceMode, DisplayColorProfile,
    DisplayProState, FolderEntry, GammaCurve, HomescreenItem, HomescreenItemKind, HwCapabilities,
    KeyguardState, LauncherSnapshot, MediaSessionState, NetworkState, NotificationItem,
    NotificationSilo, PerfProfile, PowerHardwareState, RecentTaskInfo, RingerMode,
    ScreenshotRecord, SensorHardwareState, SystemState, TelemetrySnapshot, TouchHardwareState,
    WifiNetworkEntry,
};
