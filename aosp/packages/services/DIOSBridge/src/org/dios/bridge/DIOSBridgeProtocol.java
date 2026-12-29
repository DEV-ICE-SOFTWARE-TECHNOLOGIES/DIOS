package org.dios.bridge;

import java.io.ByteArrayOutputStream;
import java.io.EOFException;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/**
 * Pure-Java wire protocol for {@code dios-ipc} length-prefixed JSON framing
 * ({@code [u32_le_len][utf8_json]}, max 1 MiB) and serde-compatible
 * {@code BridgeCommand} / {@code BridgeEvent} encoding.
 */
public final class DIOSBridgeProtocol {
    public static final int IPC_PROTOCOL_VERSION = 1;
    public static final int MAX_FRAME_BYTES = 1024 * 1024;
    public static final String SOCKET_NAME = "dios_bridge_v1";

    private DIOSBridgeProtocol() {}

    public static final class NotificationRecord {
        public long id;
        public String appName = "";
        public String title = "";
        public String body = "";
        public String timestamp = "";
        public final List<String> actions = new ArrayList<>();
        public String inlineReply;
        public String silo = "Silent";
        public String groupKey;
        public boolean ongoing;
        public String category;
        public int visibility = 1;
        public String publicTitle;
        public String publicBody;
    }

    public static final class KeyguardRecord {
        public boolean locked;
        public boolean storageUnlocked = true;
        public String credentialType = "Pin";
        public boolean biometricAvailable;
        public long lockoutUntilMs;
        public int failedAttempts;
        public boolean emergencyOnly;
        public boolean mediaOnLockscreen = true;
        public boolean dozing;
        public boolean occluded;
        public int udfpsCenterXBp;
        public int udfpsCenterYBp;
        public int udfpsRadiusX100Dp;
        public boolean udfpsUltrasonic;
    }

    public static final class MediaRecord {
        public boolean active;
        public String title = "";
        public String artist = "";
        public String appName = "";
        public String outputDevice = "";
        public boolean playing;
        public float progress;
    }

    public static final class ContactRecord {
        public String name = "";
        public String number = "";
        public boolean favorite;
    }

    public static final class CallLogRecord {
        public String name = "";
        public String number = "";
        public String timestamp = "";
        public boolean missed;
    }

    public static final class AppRecord {
        public String pkg = "";
        public String label = "";
        public boolean pinned;
        public String iconKey;
        public String iconPath;
        public Integer iconColor;
        public int badgeCount;
    }

    public static final class WorkspaceItemRecord {
        public int page;
        public int col;
        public int row;
        public String appPkg = "";
    }

    public static final class RecentTaskRecord {
        public int taskId;
        public String pkg = "";
        public String label = "";
        public String snapshotKey;
        public Integer accentColor;
    }

    public static final class LauncherRecord {
        public String atAGlanceSubtitle;
        public String weatherLabel;
        public final List<String> hotseatApps = new ArrayList<>();
        public final List<String> predictedApps = new ArrayList<>();
        public final List<WorkspaceItemRecord> workspaceItems = new ArrayList<>();
        public final List<RecentTaskRecord> recentTasks = new ArrayList<>();
        public Integer wallpaperSeedRgb;
        public String wallpaperPath;
    }

    public static final class TelemetryRecord {
        public float cpuPercent;
        public int ramUsedMb;
        public int ramTotalMb;
        public int refreshHz = 60;
        public boolean zramEnabled;
        public boolean camKillSwitch;
        public boolean micKillSwitch;
    }

    public static final class HwCapabilitiesRecord {
        public boolean wideGamutP3 = true;
        public boolean hdr10;
        public boolean hbmPeakBrightness;
        public boolean dcDimming;
        public boolean ltpoDynamicHz;
        public int minRefreshHz = 60;
        public int maxRefreshHz = 60;
        public boolean trueToneSensor;
        public boolean spatialAudio;
        public boolean headTracking;
        public boolean usbDacConnected;
        public String btConnectedDevice;
        public boolean dimmedLedPulse;
        public boolean steplessTorch;
        public boolean chargeLimit;
        public boolean slowCharge;
        public boolean bypassCharging;
        public boolean backTap;
        public boolean flipToShhh;
        public boolean pocketGuard;
        public boolean haptics = true;
        public boolean xiaomiTouch;
    }

    public static final class DisplayProRecord {
        public String colorProfile = "DisplayP3";
        public float hdrHeadroom = 1.0f;
        public int kelvin = 6500;
        public String gamma = "Gamma22";
        public float contrast = 1.0f;
        public float saturation = 1.0f;
        public boolean trueTone;
        public boolean extraDim;
        public boolean dcDimming;
        public boolean dynamicHzPacer = true;
        public boolean aodEnabled = true;
        public int screenTimeoutSec = 60;
        public boolean adaptiveBrightness = true;
        public boolean enhancedHdrBrightness = true;
    }

    public static final class AppVolumeRecord {
        public String pkg = "";
        public String label = "";
        public float volume = 1.0f;
    }

    public static final class WifiNetworkRecord {
        public String ssid = "";
        public int rssi = -60;
        public boolean secured = true;
        public boolean connected;
    }

    public static final class BtDeviceRecord {
        public String name = "";
        public String address = "";
        public boolean connected;
    }

    public static final class AudioProRecord {
        public boolean spatialAudio;
        public boolean headTracking;
        public String btCodec = "Auto";
        public boolean usbDacBitPerfect;
        public boolean multiAudioRouting;
        public final List<AppVolumeRecord> appVolumes = new ArrayList<>();
    }

    public static final class PowerHwRecord {
        public int chargeLimitPct = 100;
        public boolean slowCharge;
        public boolean bypassCharging;
        public String perfProfile = "Balanced";
    }

    public static final class TouchHwRecord {
        public boolean dt2w;
        public boolean st2w;
        public boolean sofod;
        public boolean htsr;
    }

    public static final class SensorsHwRecord {
        public boolean notifLedPulse;
        public int notifLedStrengthPct = 3;
        public String backTap2x = "Screenshot";
        public String backTap3x = "Torch";
        public boolean flipToShhh = true;
        public boolean pocketGuard = true;
        public float hapticStrength = 0.85f;
    }

    public static final class CallSnapshot {
        public String phase = "Idle"; // Idle, Ringing, Active
        public String peerLabel = "";
        public int durationSec;
        public boolean muted;
        public boolean speaker;
        public boolean bluetoothAudio;
        public String dtmfDigits = "";
        public boolean minimized;
    }

    public static final class ScreenshotRecord {
        public long id;
        public String path = "";
        public String timestamp = "";
        public int width;
        public int height;
    }

    public static final class StateSnapshot {
        public String timeLabel = "--:--";
        public String dateLabel = "DIOS";
        public boolean locked;
        public float brightness = 0.75f;
        public boolean flashlight;
        public float torchLevel = 0.65f;
        public boolean autoRotate = true;
        public boolean dndEnabled;
        public float displayScale = 1.0f;

        public int batteryPercent = 100;
        public boolean batteryCharging;
        public float batteryTempC = 25.0f;
        public float batteryWattageW;

        public boolean wifiEnabled;
        public String wifiSsid;
        public boolean bluetoothEnabled;
        public String cellularType = "";
        public int signalBars;
        public boolean airplaneMode;
        public boolean hotspotEnabled;
        public boolean mobileDataEnabled;
        public String simCarrier = "";
        public boolean nfcEnabled;
        public boolean vpnActive;
        public String privateDns = "AUTO";
        public final List<WifiNetworkRecord> wifiNetworks = new ArrayList<>();
        public final List<BtDeviceRecord> btDevices = new ArrayList<>();

        public float mediaVolume = 0.5f;
        public float callVolume = 0.5f;
        public boolean audioMuted;
        public float ringVolume = 0.70f;
        public float notificationVolume = 0.65f;
        public float alarmVolume = 0.80f;
        public String ringerMode = "Normal";
        public boolean liveCaptionEnabled;
        public long volumeOverlaySeq;
        public int mediaMaxSteps = 15;
        public int callMaxSteps = 7;
        public int ringMaxSteps = 7;
        public int alarmMaxSteps = 7;

        public final List<NotificationRecord> notifications = new ArrayList<>();
        public final CallSnapshot call = new CallSnapshot();
        public final List<AppRecord> apps = new ArrayList<>();
        public final List<String> recentApps = new ArrayList<>();
        public final List<ContactRecord> contacts = new ArrayList<>();
        public final List<CallLogRecord> callLog = new ArrayList<>();
        public final TelemetryRecord telemetry = new TelemetryRecord();
        public final HwCapabilitiesRecord hwCaps = new HwCapabilitiesRecord();
        public final DisplayProRecord displayPro = new DisplayProRecord();
        public final AudioProRecord audioPro = new AudioProRecord();
        public final PowerHwRecord powerHw = new PowerHwRecord();
        public final SensorsHwRecord sensorsHw = new SensorsHwRecord();
        public final TouchHwRecord touchHw = new TouchHwRecord();
        public String deviceMode = "Normal";
        public boolean batterySaver;
        public boolean locationEnabled;
        public boolean quickShareEnabled;
        public boolean alarmActive;
        public boolean darkTheme = true;
        public String buildLabel = "";
        public final MediaRecord media = new MediaRecord();
        public final KeyguardRecord keyguard = new KeyguardRecord();
        public final LauncherRecord launcher = new LauncherRecord();
        public ScreenshotRecord lastScreenshot;
        public boolean shellInForeground;
    }

    public static final class ParsedCommand {
        public final String name;
        public boolean boolArg;
        public double numberArg;
        public long longArg;
        public String strArg = "";
        public String textArg = "";
        public final float[] harmonicHz = new float[3];
        public int durationMs;
        public float gain;
        public int hapticKind;

        public ParsedCommand(String name) {
            this.name = name;
        }
    }

    public static byte[] encodeFrame(String json) throws IOException {
        byte[] payload = json.getBytes(StandardCharsets.UTF_8);
        if (payload.length > MAX_FRAME_BYTES) {
            throw new IOException("Frame exceeds MAX_FRAME_BYTES: " + payload.length);
        }
        byte[] out = new byte[4 + payload.length];
        int len = payload.length;
        out[0] = (byte) (len & 0xFF);
        out[1] = (byte) ((len >>> 8) & 0xFF);
        out[2] = (byte) ((len >>> 16) & 0xFF);
        out[3] = (byte) ((len >>> 24) & 0xFF);
        System.arraycopy(payload, 0, out, 4, payload.length);
        return out;
    }

    /**
     * Reads a single length-prefixed UTF-8 JSON frame from {@code in}.
     * Returns {@code null} on clean EOF before the 4-byte header.
     */
    public static String readFrame(InputStream in) throws IOException {
        byte[] hdr = new byte[4];
        int read = 0;
        while (read < 4) {
            int n = in.read(hdr, read, 4 - read);
            if (n < 0) {
                if (read == 0) {
                    return null;
                }
                throw new EOFException("Truncated IPC frame header");
            }
            read += n;
        }
        int len = (hdr[0] & 0xFF)
                | ((hdr[1] & 0xFF) << 8)
                | ((hdr[2] & 0xFF) << 16)
                | ((hdr[3] & 0xFF) << 24);
        if (len < 0 || len > MAX_FRAME_BYTES) {
            throw new IOException("Invalid IPC frame length: " + len);
        }
        byte[] payload = new byte[len];
        int off = 0;
        while (off < len) {
            int n = in.read(payload, off, len - off);
            if (n < 0) {
                throw new EOFException("Truncated IPC frame payload");
            }
            off += n;
        }
        return new String(payload, StandardCharsets.UTF_8);
    }

    public static String encodeStateSyncEvent(StateSnapshot s) {
        StringBuilder sb = new StringBuilder(2048);
        sb.append("{\"StateSync\":");
        appendStateSnapshot(sb, s);
        sb.append('}');
        return sb.toString();
    }

    public static String encodeTelemetryEvent(TelemetryRecord t) {
        StringBuilder sb = new StringBuilder(192);
        sb.append("{\"TelemetryUpdate\":");
        appendTelemetry(sb, t);
        sb.append('}');
        return sb.toString();
    }

    public static String encodeNotificationPostedEvent(NotificationRecord n) {
        StringBuilder sb = new StringBuilder(256);
        sb.append("{\"NotificationPosted\":");
        appendNotification(sb, n);
        sb.append('}');
        return sb.toString();
    }

    public static String encodeImeVisibilityEvent(boolean visible) {
        return "{\"ImeVisibilityChanged\":" + visible + "}";
    }

    public static String encodeCredentialResultEvent(
            boolean matched, long lockoutUntilMs, int failedAttempts) {
        return "{\"CredentialResult\":{\"matched\":" + matched
                + ",\"lockout_until_ms\":" + Math.max(0L, lockoutUntilMs)
                + ",\"failed_attempts\":" + Math.max(0, failedAttempts)
                + "}}";
    }

    public static ParsedCommand parseCommand(String json) throws IOException {
        Object parsed = new JsonParser(json).parseValue();
        if (parsed instanceof String unitName) {
            return new ParsedCommand(unitName);
        }
        if (!(parsed instanceof Map<?, ?> map) || map.size() != 1) {
            throw new IOException("Expected serde-tagged BridgeCommand");
        }
        Map.Entry<?, ?> entry = map.entrySet().iterator().next();
        String variant = String.valueOf(entry.getKey());
        Object val = entry.getValue();
        ParsedCommand cmd = new ParsedCommand(variant);
        switch (variant) {
            case "SetWifi":
            case "SetBluetooth":
            case "SetAirplaneMode":
            case "SetHotspot":
            case "SetMobileData":
            case "SetFlashlight":
            case "SetAutoRotate":
            case "SetDnd":
            case "SetNfc":
            case "SetVpn":
            case "SetTrueTone":
            case "SetExtraDim":
            case "SetDcDimming":
            case "SetDynamicHzPacer":
            case "SetAodEnabled":
            case "SetAdaptiveBrightness":
            case "SetEnhancedHdrBrightness":
            case "SetSpatialAudio":
            case "SetHeadTracking":
            case "SetUsbDacBitPerfect":
            case "SetMultiAudioRouting":
            case "SetSlowCharge":
            case "SetBypassCharging":
            case "SetNotifLedPulse":
            case "SetFlipToShhh":
            case "SetPocketGuard":
            case "SetDt2w":
            case "SetSt2w":
            case "SetSofod":
            case "SetHtsr":
            case "SetBatterySaver":
            case "SetLocationEnabled":
            case "SetQuickShare":
            case "SetDarkTheme":
            case "NotifyKeyguardShown":
            case "SetShellForeground":
            case "SetLiveCaption":
                if (!(val instanceof Boolean b)) {
                    throw new IOException("Expected boolean for " + variant);
                }
                cmd.boolArg = b;
                break;
            case "SetBrightness":
            case "SetTemporaryBrightness":
            case "SetMediaVolume":
            case "SetRingVolume":
            case "SetNotificationVolume":
            case "SetAlarmVolume":
            case "SetCallVolume":
            case "SetDisplayScale":
            case "SetTorchLevel":
            case "SetHdrHeadroom":
            case "SetDisplayContrast":
            case "SetDisplaySaturation":
            case "SetHapticStrength":
                if (!(val instanceof Number num)) {
                    throw new IOException("Expected number for " + variant);
                }
                cmd.numberArg = num.doubleValue();
                break;
            case "SetRefreshRate":
            case "DismissNotification":
            case "SetDisplayKelvin":
            case "SetScreenTimeout":
            case "SetChargeLimit":
            case "SetNotifLedStrength":
            case "SwitchTask":
            case "CloseTask":
                if (!(val instanceof Number num)) {
                    throw new IOException("Expected integer for " + variant);
                }
                cmd.longArg = num.longValue();
                break;
            case "LaunchApp":
            case "CloseRecentApp":
            case "VerifyPin":
            case "DialNumber":
            case "OpenSystemSettings":
            case "SimulateIncomingCall":
            case "SendDtmf":
            case "ImeCommitText":
            case "SetPrivateDns":
            case "SetDisplayColorProfile":
            case "SetDisplayGamma":
            case "SetBtCodec":
            case "SetPerfProfile":
            case "SetBackTap2x":
            case "SetBackTap3x":
            case "SetDeviceMode":
            case "SetRingerMode":
            case "ShareScreenshot":
            case "EditScreenshot":
            case "DeleteScreenshot":
                if (!(val instanceof String str)) {
                    throw new IOException("Expected string for " + variant);
                }
                cmd.strArg = str;
                break;
            case "SetAppVolume":
                if (!(val instanceof Map<?, ?> obj)) {
                    throw new IOException("Expected object for SetAppVolume");
                }
                Object pkgObj = obj.get("package");
                Object volObj = obj.get("volume");
                if (!(pkgObj instanceof String pkgStr) || !(volObj instanceof Number volNum)) {
                    throw new IOException("Invalid SetAppVolume fields");
                }
                cmd.strArg = pkgStr;
                cmd.numberArg = volNum.doubleValue();
                break;
            case "ConnectWifi":
                if (!(val instanceof Map<?, ?> obj)) {
                    throw new IOException("Expected object for ConnectWifi");
                }
                Object ssidObj = obj.get("ssid");
                Object passObj = obj.get("password");
                if (!(ssidObj instanceof String ssidStr)) {
                    throw new IOException("Invalid ConnectWifi ssid");
                }
                cmd.strArg = ssidStr;
                cmd.textArg = passObj instanceof String p ? p : "";
                break;
            case "ReplyNotification":
                if (!(val instanceof Map<?, ?> obj)) {
                    throw new IOException("Expected object for ReplyNotification");
                }
                Object idObj = obj.get("id");
                Object textObj = obj.get("text");
                if (!(idObj instanceof Number idNum) || !(textObj instanceof String txt)) {
                    throw new IOException("Invalid ReplyNotification fields");
                }
                cmd.longArg = idNum.longValue();
                cmd.textArg = txt;
                break;
            case "VerifyCredential":
                if (!(val instanceof Map<?, ?> obj)) {
                    throw new IOException("Expected object for VerifyCredential");
                }
                Object credTypeObj = obj.get("credential_type");
                Object secretObj = obj.get("secret");
                if (!(credTypeObj instanceof String credTypeStr)) {
                    throw new IOException("Invalid VerifyCredential credential_type");
                }
                cmd.strArg = credTypeStr;
                cmd.textArg = secretObj instanceof String sec ? sec : "";
                break;
            case "RenameFolder":
                if (!(val instanceof Map<?, ?> obj)) {
                    throw new IOException("Expected object for RenameFolder");
                }
                Object folderIdObj = obj.get("folder_id");
                Object titleObj = obj.get("title");
                if (!(folderIdObj instanceof String fidStr)) {
                    throw new IOException("Invalid RenameFolder folder_id");
                }
                cmd.strArg = fidStr;
                cmd.textArg = titleObj instanceof String t ? t : "";
                break;
            case "TriggerSonic":
                if (!(val instanceof Map<?, ?> obj)) {
                    throw new IOException("Expected object for TriggerSonic");
                }
                Object freqsObj = obj.get("harmonic_hz");
                if (freqsObj instanceof List<?> freqs) {
                    for (int i = 0; i < Math.min(3, freqs.size()); i++) {
                        Object f = freqs.get(i);
                        if (f instanceof Number fn) {
                            cmd.harmonicHz[i] = fn.floatValue();
                        }
                    }
                }
                if (obj.get("duration_ms") instanceof Number d) {
                    cmd.durationMs = d.intValue();
                }
                if (obj.get("gain") instanceof Number g) {
                    cmd.gain = g.floatValue();
                }
                if (obj.get("haptic_kind") instanceof Number h) {
                    cmd.hapticKind = h.intValue();
                }
                break;
            default:
                break;
        }
        return cmd;
    }

    private static void appendStateSnapshot(StringBuilder sb, StateSnapshot s) {
        sb.append('{');
        sb.append("\"time_label\":");
        appendJsonString(sb, s.timeLabel);
        sb.append(",\"date_label\":");
        appendJsonString(sb, s.dateLabel);
        sb.append(",\"locked\":").append(s.locked);
        sb.append(",\"brightness\":").append(fmtFloat(s.brightness));
        sb.append(",\"flashlight\":").append(s.flashlight);
        sb.append(",\"torch_level\":").append(fmtFloat(s.torchLevel));
        sb.append(",\"auto_rotate\":").append(s.autoRotate);
        sb.append(",\"dnd_enabled\":").append(s.dndEnabled);
        sb.append(",\"display_scale\":").append(fmtFloat(s.displayScale));

        sb.append(",\"battery\":{")
                .append("\"percent\":").append(clampInt(s.batteryPercent, 0, 100))
                .append(",\"charging\":").append(s.batteryCharging)
                .append(",\"temp_c\":").append(fmtFloat(s.batteryTempC))
                .append(",\"wattage_w\":").append(fmtFloat(s.batteryWattageW))
                .append('}');

        sb.append(",\"network\":{")
                .append("\"wifi_enabled\":").append(s.wifiEnabled)
                .append(",\"wifi_ssid\":");
        if (s.wifiSsid == null) {
            sb.append("null");
        } else {
            appendJsonString(sb, s.wifiSsid);
        }
        sb.append(",\"bluetooth_enabled\":").append(s.bluetoothEnabled)
                .append(",\"cellular_type\":");
        appendJsonString(sb, s.cellularType);
        sb.append(",\"signal_bars\":").append(clampInt(s.signalBars, 0, 5))
                .append(",\"airplane_mode\":").append(s.airplaneMode)
                .append(",\"hotspot_enabled\":").append(s.hotspotEnabled)
                .append(",\"mobile_data_enabled\":").append(s.mobileDataEnabled)
                .append(",\"sim_carrier\":");
        appendJsonString(sb, s.simCarrier);
        sb.append(",\"nfc_enabled\":").append(s.nfcEnabled)
                .append(",\"vpn_active\":").append(s.vpnActive)
                .append(",\"private_dns\":");
        appendJsonString(sb, s.privateDns);
        sb.append(",\"wifi_networks\":[");
        for (int i = 0; i < s.wifiNetworks.size(); i++) {
            if (i > 0) sb.append(',');
            WifiNetworkRecord w = s.wifiNetworks.get(i);
            sb.append("{\"ssid\":");
            appendJsonString(sb, w.ssid);
            sb.append(",\"rssi\":").append(w.rssi)
                    .append(",\"secured\":").append(w.secured)
                    .append(",\"connected\":").append(w.connected).append('}');
        }
        sb.append("],\"bt_devices\":[");
        for (int i = 0; i < s.btDevices.size(); i++) {
            if (i > 0) sb.append(',');
            BtDeviceRecord b = s.btDevices.get(i);
            sb.append("{\"name\":");
            appendJsonString(sb, b.name);
            sb.append(",\"address\":");
            appendJsonString(sb, b.address);
            sb.append(",\"connected\":").append(b.connected).append('}');
        }
        sb.append(']');
        sb.append('}');

        sb.append(",\"audio\":{")
                .append("\"media_volume\":").append(fmtFloat(s.mediaVolume))
                .append(",\"call_volume\":").append(fmtFloat(s.callVolume))
                .append(",\"muted\":").append(s.audioMuted)
                .append(",\"ring_volume\":").append(fmtFloat(s.ringVolume))
                .append(",\"notification_volume\":").append(fmtFloat(s.notificationVolume))
                .append(",\"alarm_volume\":").append(fmtFloat(s.alarmVolume))
                .append(",\"ringer_mode\":");
        appendJsonString(sb, s.ringerMode != null ? s.ringerMode : "Normal");
        sb.append(",\"live_caption_enabled\":").append(s.liveCaptionEnabled)
                .append(",\"volume_overlay_seq\":").append(Math.max(0L, s.volumeOverlaySeq))
                .append(",\"media_max_steps\":").append(Math.max(1, s.mediaMaxSteps))
                .append(",\"call_max_steps\":").append(Math.max(1, s.callMaxSteps))
                .append(",\"ring_max_steps\":").append(Math.max(1, s.ringMaxSteps))
                .append(",\"alarm_max_steps\":").append(Math.max(1, s.alarmMaxSteps))
                .append('}');

        sb.append(",\"notifications\":[");
        for (int i = 0; i < s.notifications.size(); i++) {
            if (i > 0) sb.append(',');
            appendNotification(sb, s.notifications.get(i));
        }
        sb.append(']');

        sb.append(",\"call\":{")
                .append("\"phase\":");
        appendJsonString(sb, s.call.phase);
        sb.append(",\"peer_label\":");
        appendJsonString(sb, s.call.peerLabel);
        sb.append(",\"duration_sec\":").append(Math.max(0, s.call.durationSec))
                .append(",\"muted\":").append(s.call.muted)
                .append(",\"speaker\":").append(s.call.speaker)
                .append(",\"bluetooth_audio\":").append(s.call.bluetoothAudio)
                .append(",\"dtmf_digits\":");
        appendJsonString(sb, s.call.dtmfDigits);
        sb.append(",\"minimized\":").append(s.call.minimized)
                .append('}');

        sb.append(",\"apps\":[");
        for (int i = 0; i < s.apps.size(); i++) {
            if (i > 0) sb.append(',');
            AppRecord app = s.apps.get(i);
            sb.append("{\"package\":");
            appendJsonString(sb, app.pkg);
            sb.append(",\"label\":");
            appendJsonString(sb, app.label);
            sb.append(",\"pinned\":").append(app.pinned);
            sb.append(",\"icon_key\":");
            if (app.iconKey == null) {
                sb.append("null");
            } else {
                appendJsonString(sb, app.iconKey);
            }
            sb.append(",\"icon_path\":");
            if (app.iconPath == null) {
                sb.append("null");
            } else {
                appendJsonString(sb, app.iconPath);
            }
            sb.append(",\"icon_color\":");
            sb.append(app.iconColor == null ? "null" : app.iconColor);
            sb.append(",\"badge_count\":").append(Math.max(0, app.badgeCount)).append('}');
        }
        sb.append(']');

        sb.append(",\"recent_apps\":[");
        for (int i = 0; i < s.recentApps.size(); i++) {
            if (i > 0) sb.append(',');
            appendJsonString(sb, s.recentApps.get(i));
        }
        sb.append(']');

        sb.append(",\"contacts\":[");
        for (int i = 0; i < s.contacts.size(); i++) {
            if (i > 0) sb.append(',');
            ContactRecord c = s.contacts.get(i);
            sb.append("{\"name\":");
            appendJsonString(sb, c.name);
            sb.append(",\"number\":");
            appendJsonString(sb, c.number);
            sb.append(",\"favorite\":").append(c.favorite).append('}');
        }
        sb.append(']');

        sb.append(",\"call_log\":[");
        for (int i = 0; i < s.callLog.size(); i++) {
            if (i > 0) sb.append(',');
            CallLogRecord cl = s.callLog.get(i);
            sb.append("{\"name\":");
            appendJsonString(sb, cl.name);
            sb.append(",\"number\":");
            appendJsonString(sb, cl.number);
            sb.append(",\"timestamp\":");
            appendJsonString(sb, cl.timestamp);
            sb.append(",\"missed\":").append(cl.missed).append('}');
        }
        sb.append(']');

        sb.append(",\"telemetry\":");
        appendTelemetry(sb, s.telemetry);

        sb.append(",\"hw_caps\":{")
                .append("\"wide_gamut_p3\":").append(s.hwCaps.wideGamutP3)
                .append(",\"hdr10\":").append(s.hwCaps.hdr10)
                .append(",\"hbm_peak_brightness\":").append(s.hwCaps.hbmPeakBrightness)
                .append(",\"dc_dimming\":").append(s.hwCaps.dcDimming)
                .append(",\"ltpo_dynamic_hz\":").append(s.hwCaps.ltpoDynamicHz)
                .append(",\"min_refresh_hz\":").append(s.hwCaps.minRefreshHz)
                .append(",\"max_refresh_hz\":").append(s.hwCaps.maxRefreshHz)
                .append(",\"true_tone_sensor\":").append(s.hwCaps.trueToneSensor)
                .append(",\"spatial_audio\":").append(s.hwCaps.spatialAudio)
                .append(",\"head_tracking\":").append(s.hwCaps.headTracking)
                .append(",\"usb_dac_connected\":").append(s.hwCaps.usbDacConnected)
                .append(",\"bt_connected_device\":");
        if (s.hwCaps.btConnectedDevice == null) {
            sb.append("null");
        } else {
            appendJsonString(sb, s.hwCaps.btConnectedDevice);
        }
        sb.append(",\"dimmed_led_pulse\":").append(s.hwCaps.dimmedLedPulse)
                .append(",\"stepless_torch\":").append(s.hwCaps.steplessTorch)
                .append(",\"charge_limit\":").append(s.hwCaps.chargeLimit)
                .append(",\"slow_charge\":").append(s.hwCaps.slowCharge)
                .append(",\"bypass_charging\":").append(s.hwCaps.bypassCharging)
                .append(",\"back_tap\":").append(s.hwCaps.backTap)
                .append(",\"flip_to_shhh\":").append(s.hwCaps.flipToShhh)
                .append(",\"pocket_guard\":").append(s.hwCaps.pocketGuard)
                .append(",\"haptics\":").append(s.hwCaps.haptics)
                .append(",\"xiaomi_touch\":").append(s.hwCaps.xiaomiTouch)
                .append('}');

        sb.append(",\"display_pro\":{")
                .append("\"color_profile\":");
        appendJsonString(sb, s.displayPro.colorProfile);
        sb.append(",\"hdr_headroom\":").append(fmtFloat(s.displayPro.hdrHeadroom))
                .append(",\"kelvin\":").append(s.displayPro.kelvin)
                .append(",\"gamma\":");
        appendJsonString(sb, s.displayPro.gamma);
        sb.append(",\"contrast\":").append(fmtFloat(s.displayPro.contrast))
                .append(",\"saturation\":").append(fmtFloat(s.displayPro.saturation))
                .append(",\"true_tone\":").append(s.displayPro.trueTone)
                .append(",\"extra_dim\":").append(s.displayPro.extraDim)
                .append(",\"dc_dimming\":").append(s.displayPro.dcDimming)
                .append(",\"dynamic_hz_pacer\":").append(s.displayPro.dynamicHzPacer)
                .append(",\"aod_enabled\":").append(s.displayPro.aodEnabled)
                .append(",\"screen_timeout_sec\":").append(s.displayPro.screenTimeoutSec)
                .append(",\"adaptive_brightness\":").append(s.displayPro.adaptiveBrightness)
                .append(",\"enhanced_hdr_brightness\":").append(s.displayPro.enhancedHdrBrightness)
                .append('}');

        sb.append(",\"audio_pro\":{")
                .append("\"spatial_audio\":").append(s.audioPro.spatialAudio)
                .append(",\"head_tracking\":").append(s.audioPro.headTracking)
                .append(",\"bt_codec\":");
        appendJsonString(sb, s.audioPro.btCodec);
        sb.append(",\"usb_dac_bit_perfect\":").append(s.audioPro.usbDacBitPerfect)
                .append(",\"multi_audio_routing\":").append(s.audioPro.multiAudioRouting)
                .append(",\"app_volumes\":[");
        for (int i = 0; i < s.audioPro.appVolumes.size(); i++) {
            if (i > 0) sb.append(',');
            AppVolumeRecord av = s.audioPro.appVolumes.get(i);
            sb.append("{\"package\":");
            appendJsonString(sb, av.pkg);
            sb.append(",\"label\":");
            appendJsonString(sb, av.label);
            sb.append(",\"volume\":").append(fmtFloat(av.volume)).append('}');
        }
        sb.append("]}");

        sb.append(",\"power_hw\":{")
                .append("\"charge_limit_pct\":").append(s.powerHw.chargeLimitPct)
                .append(",\"slow_charge\":").append(s.powerHw.slowCharge)
                .append(",\"bypass_charging\":").append(s.powerHw.bypassCharging)
                .append(",\"perf_profile\":");
        appendJsonString(sb, s.powerHw.perfProfile);
        sb.append('}');

        sb.append(",\"sensors_hw\":{")
                .append("\"notif_led_pulse\":").append(s.sensorsHw.notifLedPulse)
                .append(",\"notif_led_strength_pct\":").append(s.sensorsHw.notifLedStrengthPct)
                .append(",\"back_tap_2x\":");
        appendJsonString(sb, s.sensorsHw.backTap2x);
        sb.append(",\"back_tap_3x\":");
        appendJsonString(sb, s.sensorsHw.backTap3x);
        sb.append(",\"flip_to_shhh\":").append(s.sensorsHw.flipToShhh)
                .append(",\"pocket_guard\":").append(s.sensorsHw.pocketGuard)
                .append(",\"haptic_strength\":").append(fmtFloat(s.sensorsHw.hapticStrength))
                .append('}');

        sb.append(",\"touch_hw\":{")
                .append("\"dt2w\":").append(s.touchHw.dt2w)
                .append(",\"st2w\":").append(s.touchHw.st2w)
                .append(",\"sofod\":").append(s.touchHw.sofod)
                .append(",\"htsr\":").append(s.touchHw.htsr)
                .append('}');

        sb.append(",\"device_mode\":");
        appendJsonString(sb, s.deviceMode);
        sb.append(",\"battery_saver\":").append(s.batterySaver)
                .append(",\"location_enabled\":").append(s.locationEnabled)
                .append(",\"quick_share_enabled\":").append(s.quickShareEnabled)
                .append(",\"alarm_active\":").append(s.alarmActive)
                .append(",\"dark_theme\":").append(s.darkTheme)
                .append(",\"build_label\":");
        appendJsonString(sb, s.buildLabel);
        sb.append(",\"media\":{")
                .append("\"active\":").append(s.media.active)
                .append(",\"title\":");
        appendJsonString(sb, s.media.title);
        sb.append(",\"artist\":");
        appendJsonString(sb, s.media.artist);
        sb.append(",\"app_name\":");
        appendJsonString(sb, s.media.appName);
        sb.append(",\"output_device\":");
        appendJsonString(sb, s.media.outputDevice);
        sb.append(",\"playing\":").append(s.media.playing)
                .append(",\"progress\":").append(fmtFloat(s.media.progress))
                .append('}');
        sb.append(",\"keyguard\":{")
                .append("\"locked\":").append(s.keyguard.locked)
                .append(",\"storage_unlocked\":").append(s.keyguard.storageUnlocked)
                .append(",\"credential_type\":");
        appendJsonString(sb, s.keyguard.credentialType != null ? s.keyguard.credentialType : "Pin");
        sb.append(",\"biometric_available\":").append(s.keyguard.biometricAvailable)
                .append(",\"lockout_until_ms\":").append(Math.max(0L, s.keyguard.lockoutUntilMs))
                .append(",\"failed_attempts\":").append(Math.max(0, s.keyguard.failedAttempts))
                .append(",\"emergency_only\":").append(s.keyguard.emergencyOnly)
                .append(",\"media_on_lockscreen\":").append(s.keyguard.mediaOnLockscreen)
                .append(",\"dozing\":").append(s.keyguard.dozing)
                .append(",\"occluded\":").append(s.keyguard.occluded)
                .append(",\"udfps_center_x_bp\":").append(Math.max(0, s.keyguard.udfpsCenterXBp))
                .append(",\"udfps_center_y_bp\":").append(Math.max(0, s.keyguard.udfpsCenterYBp))
                .append(",\"udfps_radius_x100_dp\":").append(Math.max(0, s.keyguard.udfpsRadiusX100Dp))
                .append(",\"udfps_ultrasonic\":").append(s.keyguard.udfpsUltrasonic)
                .append('}');
        sb.append(",\"launcher\":{");
        sb.append("\"at_a_glance_subtitle\":");
        if (s.launcher.atAGlanceSubtitle == null) {
            sb.append("null");
        } else {
            appendJsonString(sb, s.launcher.atAGlanceSubtitle);
        }
        sb.append(",\"weather_label\":");
        if (s.launcher.weatherLabel == null) {
            sb.append("null");
        } else {
            appendJsonString(sb, s.launcher.weatherLabel);
        }
        sb.append(",\"hotseat_apps\":[");
        for (int i = 0; i < s.launcher.hotseatApps.size(); i++) {
            if (i > 0) sb.append(',');
            appendJsonString(sb, s.launcher.hotseatApps.get(i));
        }
        sb.append("],\"predicted_apps\":[");
        for (int i = 0; i < s.launcher.predictedApps.size(); i++) {
            if (i > 0) sb.append(',');
            appendJsonString(sb, s.launcher.predictedApps.get(i));
        }
        sb.append("],\"workspace_items\":[");
        for (int i = 0; i < s.launcher.workspaceItems.size(); i++) {
            if (i > 0) sb.append(',');
            WorkspaceItemRecord wi = s.launcher.workspaceItems.get(i);
            sb.append("{\"page\":").append(wi.page)
                    .append(",\"col\":").append(wi.col)
                    .append(",\"row\":").append(wi.row)
                    .append(",\"kind\":{\"App\":");
            appendJsonString(sb, wi.appPkg);
            sb.append("}}");
        }
        sb.append("],\"folders\":[],\"recent_tasks\":[");
        for (int i = 0; i < s.launcher.recentTasks.size(); i++) {
            if (i > 0) sb.append(',');
            RecentTaskRecord rt = s.launcher.recentTasks.get(i);
            sb.append("{\"task_id\":").append(rt.taskId)
                    .append(",\"package\":");
            appendJsonString(sb, rt.pkg);
            sb.append(",\"label\":");
            appendJsonString(sb, rt.label);
            sb.append(",\"snapshot_key\":");
            if (rt.snapshotKey == null) {
                sb.append("null");
            } else {
                appendJsonString(sb, rt.snapshotKey);
            }
            sb.append(",\"accent_color\":")
                    .append(rt.accentColor == null ? "null" : rt.accentColor)
                    .append('}');
        }
        sb.append("],\"wallpaper_seed_rgb\":")
                .append(s.launcher.wallpaperSeedRgb == null ? "null" : s.launcher.wallpaperSeedRgb)
                .append(",\"wallpaper_path\":");
        if (s.launcher.wallpaperPath == null) {
            sb.append("null");
        } else {
            appendJsonString(sb, s.launcher.wallpaperPath);
        }
        sb.append('}');
        sb.append(",\"last_screenshot\":");
        if (s.lastScreenshot == null) {
            sb.append("null");
        } else {
            sb.append("{\"id\":").append(Math.max(0L, s.lastScreenshot.id))
                    .append(",\"path\":");
            appendJsonString(sb, s.lastScreenshot.path);
            sb.append(",\"timestamp\":");
            appendJsonString(sb, s.lastScreenshot.timestamp);
            sb.append(",\"width\":").append(Math.max(0, s.lastScreenshot.width))
                    .append(",\"height\":").append(Math.max(0, s.lastScreenshot.height))
                    .append('}');
        }
        sb.append(",\"shell_in_foreground\":").append(s.shellInForeground);
        sb.append('}');
    }

    private static void appendNotification(StringBuilder sb, NotificationRecord n) {
        sb.append("{\"id\":").append(Math.max(0L, n.id))
                .append(",\"app_name\":");
        appendJsonString(sb, n.appName);
        sb.append(",\"title\":");
        appendJsonString(sb, n.title);
        sb.append(",\"body\":");
        appendJsonString(sb, n.body);
        sb.append(",\"timestamp\":");
        appendJsonString(sb, n.timestamp);
        sb.append(",\"actions\":[");
        for (int i = 0; i < n.actions.size(); i++) {
            if (i > 0) sb.append(',');
            appendJsonString(sb, n.actions.get(i));
        }
        sb.append("],\"inline_reply\":");
        if (n.inlineReply == null) {
            sb.append("null");
        } else {
            appendJsonString(sb, n.inlineReply);
        }
        sb.append(",\"silo\":");
        appendJsonString(sb, n.silo != null ? n.silo : "Silent");
        sb.append(",\"group_key\":");
        if (n.groupKey == null) {
            sb.append("null");
        } else {
            appendJsonString(sb, n.groupKey);
        }
        sb.append(",\"ongoing\":").append(n.ongoing);
        sb.append(",\"category\":");
        if (n.category == null) {
            sb.append("null");
        } else {
            appendJsonString(sb, n.category);
        }
        sb.append('}');
    }

    private static void appendTelemetry(StringBuilder sb, TelemetryRecord t) {
        sb.append("{\"cpu_percent\":").append(fmtFloat(t.cpuPercent))
                .append(",\"ram_used_mb\":").append(Math.max(0, t.ramUsedMb))
                .append(",\"ram_total_mb\":").append(Math.max(0, t.ramTotalMb))
                .append(",\"refresh_hz\":").append(Math.max(1, t.refreshHz))
                .append(",\"zram_enabled\":").append(t.zramEnabled)
                .append(",\"cam_kill_switch\":").append(t.camKillSwitch)
                .append(",\"mic_kill_switch\":").append(t.micKillSwitch)
                .append('}');
    }

    private static String fmtFloat(float v) {
        if (Float.isNaN(v) || Float.isInfinite(v)) {
            return "0.0";
        }
        return String.format(Locale.US, "%.3f", v);
    }

    private static int clampInt(int v, int min, int max) {
        return Math.max(min, Math.min(max, v));
    }

    private static void appendJsonString(StringBuilder sb, String s) {
        sb.append('"');
        if (s != null) {
            for (int i = 0; i < s.length(); i++) {
                char c = s.charAt(i);
                switch (c) {
                    case '"' -> sb.append("\\\"");
                    case '\\' -> sb.append("\\\\");
                    case '\b' -> sb.append("\\b");
                    case '\f' -> sb.append("\\f");
                    case '\n' -> sb.append("\\n");
                    case '\r' -> sb.append("\\r");
                    case '\t' -> sb.append("\\t");
                    default -> {
                        if (c < 0x20) {
                            sb.append(String.format(Locale.US, "\\u%04x", (int) c));
                        } else {
                            sb.append(c);
                        }
                    }
                }
            }
        }
        sb.append('"');
    }

    /** Minimal zero-dependency recursive-descent JSON parser. */
    private static final class JsonParser {
        private final String src;
        private int pos;

        JsonParser(String src) {
            this.src = src == null ? "" : src;
        }

        Object parseValue() throws IOException {
            skipWs();
            if (pos >= src.length()) {
                throw new IOException("Unexpected end of JSON");
            }
            char c = src.charAt(pos);
            return switch (c) {
                case '{' -> parseObject();
                case '[' -> parseArray();
                case '"' -> parseString();
                case 't', 'f' -> parseBoolean();
                case 'n' -> parseNull();
                default -> parseNumber();
            };
        }

        private Map<String, Object> parseObject() throws IOException {
            pos++; // '{'
            Map<String, Object> map = new LinkedHashMap<>();
            skipWs();
            if (peek('}')) {
                pos++;
                return map;
            }
            while (true) {
                skipWs();
                if (!peek('"')) {
                    throw new IOException("Expected string key at " + pos);
                }
                String key = parseString();
                skipWs();
                expect(':');
                Object val = parseValue();
                map.put(key, val);
                skipWs();
                if (peek('}')) {
                    pos++;
                    return map;
                }
                expect(',');
            }
        }

        private List<Object> parseArray() throws IOException {
            pos++; // '['
            List<Object> list = new ArrayList<>();
            skipWs();
            if (peek(']')) {
                pos++;
                return list;
            }
            while (true) {
                list.add(parseValue());
                skipWs();
                if (peek(']')) {
                    pos++;
                    return list;
                }
                expect(',');
            }
        }

        private String parseString() throws IOException {
            expect('"');
            StringBuilder sb = new StringBuilder();
            while (pos < src.length()) {
                char c = src.charAt(pos++);
                if (c == '"') {
                    return sb.toString();
                }
                if (c == '\\') {
                    if (pos >= src.length()) {
                        throw new IOException("Unterminated escape");
                    }
                    char esc = src.charAt(pos++);
                    switch (esc) {
                        case '"', '\\', '/' -> sb.append(esc);
                        case 'b' -> sb.append('\b');
                        case 'f' -> sb.append('\f');
                        case 'n' -> sb.append('\n');
                        case 'r' -> sb.append('\r');
                        case 't' -> sb.append('\t');
                        case 'u' -> {
                            if (pos + 4 > src.length()) {
                                throw new IOException("Invalid unicode escape");
                            }
                            int code = Integer.parseInt(src.substring(pos, pos + 4), 16);
                            sb.append((char) code);
                            pos += 4;
                        }
                        default -> throw new IOException("Invalid escape: \\" + esc);
                    }
                } else {
                    sb.append(c);
                }
            }
            throw new IOException("Unterminated string");
        }

        private Boolean parseBoolean() throws IOException {
            if (src.startsWith("true", pos)) {
                pos += 4;
                return Boolean.TRUE;
            }
            if (src.startsWith("false", pos)) {
                pos += 5;
                return Boolean.FALSE;
            }
            throw new IOException("Invalid boolean at " + pos);
        }

        private Object parseNull() throws IOException {
            if (src.startsWith("null", pos)) {
                pos += 4;
                return null;
            }
            throw new IOException("Invalid null at " + pos);
        }

        private Number parseNumber() throws IOException {
            int start = pos;
            if (peek('-')) pos++;
            boolean isFloat = false;
            while (pos < src.length()) {
                char c = src.charAt(pos);
                if (c >= '0' && c <= '9') {
                    pos++;
                } else if (c == '.' || c == 'e' || c == 'E' || c == '+' || c == '-') {
                    isFloat = true;
                    pos++;
                } else {
                    break;
                }
            }
            String num = src.substring(start, pos);
            if (num.isEmpty()) {
                throw new IOException("Expected number at " + start);
            }
            try {
                return isFloat ? Double.parseDouble(num) : Long.parseLong(num);
            } catch (NumberFormatException e) {
                throw new IOException("Invalid number: " + num, e);
            }
        }

        private void skipWs() {
            while (pos < src.length()) {
                char c = src.charAt(pos);
                if (c == ' ' || c == '\t' || c == '\n' || c == '\r') {
                    pos++;
                } else {
                    break;
                }
            }
        }

        private boolean peek(char expected) {
            return pos < src.length() && src.charAt(pos) == expected;
        }

        private void expect(char expected) throws IOException {
            if (pos >= src.length() || src.charAt(pos) != expected) {
                throw new IOException("Expected '" + expected + "' at " + pos);
            }
            pos++;
        }
    }

    public static final int AURAD_PROTOCOL_VERSION = 2;

    /** Builds a protocol_version=2 envelope JSON string for {@code aurad}. */
    public static String buildAuradEnvelopeV2(long requestId, String payloadJson) {
        return "{\"protocol_version\":" + AURAD_PROTOCOL_VERSION
                + ",\"request_id\":" + requestId
                + ",\"payload\":" + payloadJson + "}";
    }

    /**
     * Validates an {@code aurad} response envelope and returns the raw JSON of
     * {@code payload.data} when {@code status == "ok"}, or {@code null} on error.
     */
    public static String extractAuradOkData(String envelopeJson) {
        if (envelopeJson == null || envelopeJson.isEmpty()) {
            return null;
        }
        if (!envelopeJson.contains("\"status\":\"ok\"")
                && !envelopeJson.contains("\"status\": \"ok\"")) {
            return null;
        }
        int idx = envelopeJson.indexOf("\"data\":");
        if (idx < 0) {
            return "{}";
        }
        int start = idx + 7;
        while (start < envelopeJson.length() && Character.isWhitespace(envelopeJson.charAt(start))) {
            start++;
        }
        if (start >= envelopeJson.length()) {
            return null;
        }
        char open = envelopeJson.charAt(start);
        if (open != '{' && open != '[') {
            int end = start;
            while (end < envelopeJson.length()
                    && envelopeJson.charAt(end) != ','
                    && envelopeJson.charAt(end) != '}') {
                end++;
            }
            return envelopeJson.substring(start, end).trim();
        }
        char close = open == '{' ? '}' : ']';
        int depth = 0;
        boolean inStr = false;
        boolean esc = false;
        for (int i = start; i < envelopeJson.length(); i++) {
            char c = envelopeJson.charAt(i);
            if (inStr) {
                if (esc) {
                    esc = false;
                } else if (c == '\\') {
                    esc = true;
                } else if (c == '"') {
                    inStr = false;
                }
                continue;
            }
            if (c == '"') {
                inStr = true;
            } else if (c == open) {
                depth++;
            } else if (c == close) {
                depth--;
                if (depth == 0) {
                    return envelopeJson.substring(start, i + 1);
                }
            }
        }
        return null;
    }

    public static String escapeJsonString(String s) {
        StringBuilder sb = new StringBuilder();
        appendJsonString(sb, s);
        return sb.toString();
    }
}
