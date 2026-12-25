//! Length-prefixed JSON framing over Unix domain sockets (zero `.unwrap()`).

use serde::{Serialize, de::DeserializeOwned};
use thiserror::Error;

pub const IPC_PROTOCOL_VERSION: u32 = 1;
pub const MAX_FRAME_BYTES: usize = 1024 * 1024;

#[derive(Debug, Error)]
pub enum IpcError {
    #[error("frame exceeds maximum size of {MAX_FRAME_BYTES} bytes (got {0})")]
    FrameTooLarge(usize),
    #[error("incomplete frame: expected {expected} bytes, got {actual}")]
    IncompleteFrame { expected: usize, actual: usize },
    #[error("json serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Encode a serializable message into `[u32_le_len][json_payload]`.
pub fn encode_frame<T: Serialize>(msg: &T) -> Result<Vec<u8>, IpcError> {
    let payload = serde_json::to_vec(msg)?;
    if payload.len() > MAX_FRAME_BYTES {
        return Err(IpcError::FrameTooLarge(payload.len()));
    }
    let len = payload.len() as u32;
    let mut out = Vec::with_capacity(4 + payload.len());
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&payload);
    Ok(out)
}

/// Decode one length-prefixed frame from `buf`, returning `(message, bytes_consumed)`.
pub fn decode_frame<T: DeserializeOwned>(buf: &[u8]) -> Result<(T, usize), IpcError> {
    if buf.len() < 4 {
        return Err(IpcError::IncompleteFrame {
            expected: 4,
            actual: buf.len(),
        });
    }
    let len = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if len > MAX_FRAME_BYTES {
        return Err(IpcError::FrameTooLarge(len));
    }
    let total = 4 + len;
    if buf.len() < total {
        return Err(IpcError::IncompleteFrame {
            expected: total,
            actual: buf.len(),
        });
    }
    let msg = serde_json::from_slice(&buf[4..total])?;
    Ok((msg, total))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{BridgeCommand, BridgeEvent};

    #[test]
    fn round_trip_frame_encode_decode() {
        let cmd = BridgeCommand::SetWifi(false);
        let bytes = encode_frame(&cmd).expect("encode");
        let (decoded, consumed): (BridgeCommand, usize) = decode_frame(&bytes).expect("decode");
        assert_eq!(consumed, bytes.len());
        assert_eq!(decoded, cmd);
    }

    #[test]
    fn rejects_oversized_frame() {
        let mut bad = Vec::new();
        bad.extend_from_slice(&((MAX_FRAME_BYTES as u32) + 1).to_le_bytes());
        bad.extend_from_slice(b"{}");
        let err = decode_frame::<BridgeCommand>(&bad).unwrap_err();
        assert!(matches!(err, IpcError::FrameTooLarge(_)));
    }

    #[test]
    fn decodes_java_bridge_state_sync_json() {
        let java_json = br#"{"StateSync":{"time_label":"22:30","date_label":"SUN 13 DEC","locked":false,"brightness":0.750,"flashlight":false,"auto_rotate":true,"dnd_enabled":false,"display_scale":1.000,"battery":{"percent":88,"charging":true,"temp_c":25.000},"network":{"wifi_enabled":true,"wifi_ssid":"DIOS-LAB","bluetooth_enabled":false,"cellular_type":"","signal_bars":0,"airplane_mode":false,"hotspot_enabled":false,"mobile_data_enabled":false,"sim_carrier":""},"audio":{"media_volume":0.500,"call_volume":0.500,"muted":false},"notifications":[{"id":7,"app_name":"Messages","title":"DEV-ICE","body":"Bridge online","timestamp":"22:29","actions":["REPLY"],"inline_reply":null}],"call":{"phase":"Idle","peer_label":"","duration_sec":0,"muted":false,"speaker":false,"bluetooth_audio":false,"dtmf_digits":"","minimized":false},"apps":[{"package":"org.dios.dialer","label":"Dialer","pinned":true}],"recent_apps":[],"contacts":[],"call_log":[],"telemetry":{"cpu_percent":12.500,"ram_used_mb":2048,"ram_total_mb":8192,"refresh_hz":120,"zram_enabled":true}}}"#;
        let len = java_json.len() as u32;
        let mut frame = Vec::with_capacity(4 + java_json.len());
        frame.extend_from_slice(&len.to_le_bytes());
        frame.extend_from_slice(java_json);

        let (event, consumed): (BridgeEvent, usize) =
            decode_frame(&frame).expect("decode Java StateSync frame");
        assert_eq!(consumed, frame.len());
        match event {
            BridgeEvent::StateSync(state) => {
                assert_eq!(state.network.wifi_ssid.as_deref(), Some("DIOS-LAB"));
                assert_eq!(state.apps[0].package, "org.dios.dialer");
                assert_eq!(state.notifications[0].id, 7);
                assert_eq!(state.telemetry.refresh_hz, 120);
            }
            other => panic!("unexpected event variant: {other:?}"),
        }
    }
}
