package org.dios.bridge;

import android.app.KeyguardManager;
import android.app.NotificationManager;
import android.app.UiModeManager;
import android.app.WallpaperColors;
import android.app.WallpaperManager;
import android.bluetooth.BluetoothAdapter;
import android.bluetooth.BluetoothManager;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.LauncherActivityInfo;
import android.content.pm.LauncherApps;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
import android.content.res.Configuration;
import android.database.Cursor;
import android.graphics.Color;
import android.graphics.drawable.Drawable;
import android.hardware.Sensor;
import android.hardware.SensorManager;
import android.hardware.camera2.CameraCharacteristics;
import android.hardware.camera2.CameraManager;
import android.hardware.display.DisplayManager;
import android.location.LocationManager;
import android.media.AudioDeviceInfo;
import android.media.AudioManager;
import android.media.MediaMetadata;
import android.media.Spatializer;
import android.media.session.MediaController;
import android.media.session.MediaSessionManager;
import android.media.session.PlaybackState;
import android.net.ConnectivityManager;
import android.net.LocalSocket;
import android.net.LocalSocketAddress;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.net.wifi.WifiInfo;
import android.net.wifi.WifiManager;
import android.nfc.NfcAdapter;
import android.os.BatteryManager;
import android.os.Build;
import android.os.PowerManager;
import android.os.Process;
import android.os.UserManager;
import android.provider.CallLog;
import android.provider.ContactsContract;
import android.provider.Settings;
import android.telephony.SignalStrength;
import android.telephony.TelephonyManager;
import android.view.Display;

import java.io.BufferedReader;
import java.io.FileReader;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Date;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;

/**
 * Reads live Android system state (Clock, Battery, Wi-Fi, BT, Audio, Brightness,
 * Keyguard, Launchable Apps, Contacts/CallLog, and `/proc` telemetry) without
 * crashing if optional runtime permissions are absent.
 */
public final class DIOSStateCollector {
    private final Context context;
    private final DIOSAssetCache assetCache;
    private volatile boolean torchEnabled;
    private volatile float torchLevel = 0.65f;
    private String torchCameraId;
    private volatile boolean steplessTorchSupported;
    private volatile boolean dimmedLedSupported;
    private volatile boolean diosdCapsProbed;
    private volatile boolean diosdDcDimming;
    private volatile boolean diosdChargeLimit;
    private volatile boolean diosdSlowCharge;
    private volatile boolean diosdBypassCharging;
    private volatile boolean diosdHbmPeakBrightness;
    private volatile boolean diosdXiaomiTouch;
    private volatile boolean lastZramEnabled;

    public final DIOSBridgeProtocol.DisplayProRecord displayProState =
            new DIOSBridgeProtocol.DisplayProRecord();
    public final DIOSBridgeProtocol.AudioProRecord audioProState =
            new DIOSBridgeProtocol.AudioProRecord();
    public final DIOSBridgeProtocol.PowerHwRecord powerHwState =
            new DIOSBridgeProtocol.PowerHwRecord();
    public final DIOSBridgeProtocol.SensorsHwRecord sensorsHwState =
            new DIOSBridgeProtocol.SensorsHwRecord();
    public final DIOSBridgeProtocol.TouchHwRecord touchHwState =
            new DIOSBridgeProtocol.TouchHwRecord();
    public volatile String deviceMode = "Normal";
    public volatile boolean vpnActive;
    public volatile String privateDns = "AUTO";
    public volatile boolean quickShareEnabled;
    public volatile boolean camKillSwitch;
    public volatile boolean micKillSwitch;
    public volatile boolean liveCaptionEnabled;
    public volatile DIOSBridgeProtocol.ScreenshotRecord lastScreenshot;
    private long nextScreenshotId = 1L;
    private final java.util.concurrent.atomic.AtomicLong volumeOverlaySeq =
            new java.util.concurrent.atomic.AtomicLong(0L);
    private volatile boolean shellInForeground;

    public void bumpVolumeOverlaySeq() {
        volumeOverlaySeq.incrementAndGet();
    }

    public void setShellInForeground(boolean foreground) {
        this.shellInForeground = foreground;
    }

    public DIOSStateCollector(Context context) {
        this.context = context.getApplicationContext();
        this.assetCache = new DIOSAssetCache(this.context);
        registerTorchCallback();
    }

    public String getTorchCameraId() {
        return torchCameraId;
    }

    public boolean isTorchEnabled() {
        return torchEnabled;
    }

    private void registerTorchCallback() {
        try {
            CameraManager cm = context.getSystemService(CameraManager.class);
            if (cm == null) {
                return;
            }
            for (String id : cm.getCameraIdList()) {
                CameraCharacteristics chars = cm.getCameraCharacteristics(id);
                Boolean hasFlash = chars.get(CameraCharacteristics.FLASH_INFO_AVAILABLE);
                Integer lensFacing = chars.get(CameraCharacteristics.LENS_FACING);
                if (Boolean.TRUE.equals(hasFlash)
                        && (torchCameraId == null
                        || (lensFacing != null
                        && lensFacing == CameraCharacteristics.LENS_FACING_BACK))) {
                    torchCameraId = id;
                }
            }
            cm.registerTorchCallback(new CameraManager.TorchCallback() {
                @Override
                public void onTorchModeChanged(String cameraId, boolean enabled) {
                    if (cameraId.equals(torchCameraId)) {
                        torchEnabled = enabled;
                    }
                }
            }, null);
            if (torchCameraId != null && Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                CameraCharacteristics chars = cm.getCameraCharacteristics(torchCameraId);
                Integer maxLvl = chars.get(CameraCharacteristics.FLASH_INFO_STRENGTH_MAXIMUM_LEVEL);
                if (maxLvl != null && maxLvl > 1) {
                    steplessTorchSupported = true;
                    dimmedLedSupported = true;
                }
            }
        } catch (Exception ignored) {
        }
    }

    public float getTorchLevel() {
        return torchLevel;
    }

    public void setTorchLevel(float level) {
        this.torchLevel = Math.max(0.01f, Math.min(1.0f, level));
    }

    public DIOSBridgeProtocol.StateSnapshot collect(
            List<DIOSBridgeProtocol.NotificationRecord> notifications,
            DIOSBridgeProtocol.CallSnapshot callSnapshot,
            List<String> recentApps
    ) {
        DIOSBridgeProtocol.StateSnapshot s = new DIOSBridgeProtocol.StateSnapshot();

        Date now = new Date();
        boolean is24h = android.text.format.DateFormat.is24HourFormat(context);
        s.timeLabel = new SimpleDateFormat(is24h ? "HH:mm" : "h:mm", Locale.getDefault()).format(now);
        s.dateLabel = new SimpleDateFormat("EEE, MMM d", Locale.getDefault()).format(now);

        collectKeyguardAndDisplay(s);
        collectBattery(s);
        collectNetwork(s);
        collectAudio(s);
        collectApps(s);

        // FBE guard + Lockscreen notification redaction (VISIBILITY_SECRET / VISIBILITY_PRIVATE).
        if (s.keyguard.storageUnlocked) {
            collectContactsAndCalls(s);
            if (s.keyguard.locked && !"None".equals(s.keyguard.credentialType)) {
                boolean showOnLock = android.provider.Settings.Secure.getInt(
                        context.getContentResolver(),
                        "lock_screen_show_notifications",
                        1) != 0;
                boolean allowPrivate = android.provider.Settings.Secure.getInt(
                        context.getContentResolver(),
                        "lock_screen_allow_private_notifications",
                        1) != 0;
                if (showOnLock) {
                    for (DIOSBridgeProtocol.NotificationRecord raw : notifications) {
                        if (raw.visibility == android.app.Notification.VISIBILITY_SECRET) {
                            continue;
                        }
                        if (!allowPrivate && raw.visibility == android.app.Notification.VISIBILITY_PRIVATE) {
                            DIOSBridgeProtocol.NotificationRecord redacted = new DIOSBridgeProtocol.NotificationRecord();
                            redacted.id = raw.id;
                            redacted.appName = raw.appName;
                            redacted.title = raw.publicTitle != null ? raw.publicTitle : raw.appName;
                            redacted.body = raw.publicBody != null ? raw.publicBody : "Sensitive notification content hidden";
                            redacted.timestamp = raw.timestamp;
                            redacted.silo = raw.silo;
                            redacted.groupKey = raw.groupKey;
                            redacted.ongoing = raw.ongoing;
                            redacted.category = raw.category;
                            redacted.visibility = raw.visibility;
                            s.notifications.add(redacted);
                        } else {
                            s.notifications.add(raw);
                        }
                    }
                }
            } else {
                s.notifications.addAll(notifications);
            }
        }
        s.recentApps.addAll(recentApps);
        collectLauncherMetadata(s, recentApps);

        s.call.phase = callSnapshot.phase;
        s.call.peerLabel = callSnapshot.peerLabel;
        s.call.durationSec = callSnapshot.durationSec;
        s.call.muted = callSnapshot.muted;
        s.call.speaker = callSnapshot.speaker;
        s.call.bluetoothAudio = callSnapshot.bluetoothAudio;
        s.call.dtmfDigits = callSnapshot.dtmfDigits;
        s.call.minimized = callSnapshot.minimized;

        s.telemetry.cpuPercent = readCpuPercent();
        int[] memMb = readMemMb();
        s.telemetry.ramUsedMb = memMb[0];
        s.telemetry.ramTotalMb = memMb[1];
        s.telemetry.refreshHz = readRefreshHz();
        s.telemetry.zramEnabled = readZramEnabled();
        s.telemetry.camKillSwitch = camKillSwitch;
        s.telemetry.micKillSwitch = micKillSwitch;

        collectHwCapabilitiesAndProState(s);
        collectPixel17P1State(s);
        s.lastScreenshot = lastScreenshot;
        s.shellInForeground = shellInForeground;
        s.volumeOverlaySeq = volumeOverlaySeq.get();
        return s;
    }

    private void collectPixel17P1State(DIOSBridgeProtocol.StateSnapshot s) {
        s.buildLabel = Build.VERSION.RELEASE + " (" + Build.ID + ")";
        s.quickShareEnabled = quickShareEnabled;
        try {
            PowerManager pm = context.getSystemService(PowerManager.class);
            if (pm != null) {
                s.batterySaver = pm.isPowerSaveMode();
            }
        } catch (Exception ignored) {
        }
        try {
            LocationManager lm = context.getSystemService(LocationManager.class);
            if (lm != null && Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                s.locationEnabled = lm.isLocationEnabled();
            }
        } catch (Exception ignored) {
        }
        try {
            int nightMask = context.getResources().getConfiguration().uiMode
                    & Configuration.UI_MODE_NIGHT_MASK;
            if (nightMask == Configuration.UI_MODE_NIGHT_YES) {
                s.darkTheme = true;
            } else if (nightMask == Configuration.UI_MODE_NIGHT_NO) {
                s.darkTheme = false;
            } else {
                UiModeManager ui = context.getSystemService(UiModeManager.class);
                if (ui != null) {
                    s.darkTheme = ui.getNightMode() == UiModeManager.MODE_NIGHT_YES;
                }
            }
        } catch (Exception ignored) {
        }
        if (s.keyguard.storageUnlocked) {
            try {
                MediaSessionManager msm = context.getSystemService(MediaSessionManager.class);
                if (msm != null) {
                    ComponentName nls = new ComponentName(context, DIOSNotificationService.class);
                    List<MediaController> controllers = msm.getActiveSessions(nls);
                    if (controllers != null && !controllers.isEmpty()) {
                        MediaController mc = controllers.get(0);
                        MediaMetadata meta = mc.getMetadata();
                        PlaybackState pb = mc.getPlaybackState();
                        s.media.active = true;
                        if (meta != null) {
                            CharSequence title = meta.getText(MediaMetadata.METADATA_KEY_TITLE);
                            CharSequence artist = meta.getText(MediaMetadata.METADATA_KEY_ARTIST);
                            s.media.title = title != null ? title.toString() : "";
                            s.media.artist = artist != null ? artist.toString() : "";
                            long dur = meta.getLong(MediaMetadata.METADATA_KEY_DURATION);
                            if (dur > 0 && pb != null) {
                                s.media.progress = Math.max(0.0f, Math.min(1.0f, pb.getPosition() / (float) dur));
                            }
                        }
                        s.media.appName = mc.getPackageName() != null ? mc.getPackageName() : "";
                        s.media.playing = pb != null && pb.getState() == PlaybackState.STATE_PLAYING;
                        s.media.outputDevice = s.hwCaps.btConnectedDevice != null
                                ? s.hwCaps.btConnectedDevice
                                : "Phone speaker";
                    }
                }
            } catch (Exception ignored) {
            }
        } else {
            s.media.active = false;
        }
    }

    public DIOSBridgeProtocol.TelemetryRecord collectTelemetryOnly() {
        DIOSBridgeProtocol.TelemetryRecord t = new DIOSBridgeProtocol.TelemetryRecord();
        t.cpuPercent = readCpuPercent();
        int[] memMb = readMemMb();
        t.ramUsedMb = memMb[0];
        t.ramTotalMb = memMb[1];
        t.refreshHz = readRefreshHz();
        t.zramEnabled = readZramEnabled();
        return t;
    }

    private void collectKeyguardAndDisplay(DIOSBridgeProtocol.StateSnapshot s) {
        DIOSBridgeHub hub = DIOSBridgeHub.getIfCreated();
        boolean storageUnlocked = true;
        try {
            UserManager um = context.getSystemService(UserManager.class);
            storageUnlocked = um == null || um.isUserUnlocked();
        } catch (Exception ignored) {
        }
        if (hub != null && hub.hasKeyguardController()) {
            hub.populateKeyguardRecord(s.keyguard);
            s.locked = s.keyguard.locked;
        } else {
            Boolean keyguardOverride = hub != null ? hub.getKeyguardLockedOverride() : null;
            if (keyguardOverride != null) {
                s.locked = keyguardOverride;
            } else {
                try {
                    KeyguardManager km = context.getSystemService(KeyguardManager.class);
                    s.locked = km != null && km.isKeyguardLocked();
                } catch (Exception ignored) {
                }
            }
            s.keyguard.locked = s.locked;
            s.keyguard.storageUnlocked = storageUnlocked;
            s.keyguard.emergencyOnly = !storageUnlocked;
            s.keyguard.biometricAvailable = false;
        }
        s.locked = s.locked || s.keyguard.locked;
        s.keyguard.locked = s.locked;
        if (!s.keyguard.storageUnlocked) {
            s.keyguard.emergencyOnly = true;
            s.keyguard.mediaOnLockscreen = false;
        } else {
            try {
                s.keyguard.mediaOnLockscreen = Settings.Secure.getInt(
                        context.getContentResolver(),
                        "lock_screen_show_notifications",
                        1) == 1;
            } catch (Exception ignored) {
                s.keyguard.mediaOnLockscreen = true;
            }
        }
        float liveBrightness = DIOSPlatformHooks.get().getBrightness(context);
        if (liveBrightness >= 0.0f && liveBrightness <= 1.0f && !Float.isNaN(liveBrightness)) {
            s.brightness = Math.max(0.02f, Math.min(1.0f, liveBrightness));
        } else {
            try {
                int rawBrightness = Settings.System.getInt(
                        context.getContentResolver(), Settings.System.SCREEN_BRIGHTNESS, 192);
                s.brightness = Math.max(0.02f, Math.min(1.0f, rawBrightness / 255.0f));
            } catch (Exception ignored) {
            }
        }
        try {
            s.autoRotate = Settings.System.getInt(
                    context.getContentResolver(), Settings.System.ACCELEROMETER_ROTATION, 1) == 1;
        } catch (Exception ignored) {
        }
        try {
            NotificationManager nm = context.getSystemService(NotificationManager.class);
            if (nm != null) {
                int filter = nm.getCurrentInterruptionFilter();
                s.dndEnabled = filter != NotificationManager.INTERRUPTION_FILTER_ALL;
            }
        } catch (Exception ignored) {
        }
        s.flashlight = torchEnabled;
        s.torchLevel = torchLevel;
        s.vpnActive = vpnActive;
        s.privateDns = privateDns;
        s.deviceMode = deviceMode;
        try {
            int timeoutMs = Settings.System.getInt(
                    context.getContentResolver(), Settings.System.SCREEN_OFF_TIMEOUT, 60000);
            int brMode = Settings.System.getInt(
                    context.getContentResolver(),
                    Settings.System.SCREEN_BRIGHTNESS_MODE,
                    Settings.System.SCREEN_BRIGHTNESS_MODE_AUTOMATIC);
            synchronized (displayProState) {
                displayProState.screenTimeoutSec = Math.max(15, timeoutMs / 1000);
                displayProState.adaptiveBrightness =
                        brMode == Settings.System.SCREEN_BRIGHTNESS_MODE_AUTOMATIC;
            }
        } catch (Exception ignored) {
        }
    }

    private void collectBattery(DIOSBridgeProtocol.StateSnapshot s) {
        try {
            Intent intent = context.registerReceiver(
                    null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
            if (intent != null) {
                int level = intent.getIntExtra(BatteryManager.EXTRA_LEVEL, 100);
                int scale = intent.getIntExtra(BatteryManager.EXTRA_SCALE, 100);
                s.batteryPercent = scale > 0 ? Math.max(0, Math.min(100, (level * 100) / scale)) : 100;
                int status = intent.getIntExtra(BatteryManager.EXTRA_STATUS, -1);
                s.batteryCharging = status == BatteryManager.BATTERY_STATUS_CHARGING
                        || status == BatteryManager.BATTERY_STATUS_FULL;
                int tempTenths = intent.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 250);
                s.batteryTempC = tempTenths / 10.0f;
                int voltageMv = intent.getIntExtra(BatteryManager.EXTRA_VOLTAGE, 0);
                BatteryManager bm = context.getSystemService(BatteryManager.class);
                if (bm != null && voltageMv > 0) {
                    int currentUa = bm.getIntProperty(BatteryManager.BATTERY_PROPERTY_CURRENT_NOW);
                    float watts = Math.abs((currentUa / 1_000_000.0f) * (voltageMv / 1000.0f));
                    s.batteryWattageW = watts;
                }
            }
        } catch (Exception ignored) {
        }
    }

    @SuppressWarnings("deprecation")
    private void collectNetwork(DIOSBridgeProtocol.StateSnapshot s) {
        try {
            s.airplaneMode = Settings.Global.getInt(
                    context.getContentResolver(), Settings.Global.AIRPLANE_MODE_ON, 0) == 1;
        } catch (Exception ignored) {
        }
        try {
            WifiManager wm = context.getSystemService(WifiManager.class);
            if (wm != null) {
                s.wifiEnabled = wm.isWifiEnabled();
                if (s.wifiEnabled) {
                    WifiInfo info = wm.getConnectionInfo();
                    if (info != null && info.getSSID() != null) {
                        String ssid = info.getSSID().replace("\"", "");
                        if (!ssid.isEmpty() && !"<unknown ssid>".equalsIgnoreCase(ssid)) {
                            s.wifiSsid = ssid;
                        }
                    }
                    if (s.wifiSsid == null) {
                        ConnectivityManager cm = context.getSystemService(ConnectivityManager.class);
                        if (cm != null) {
                            Network net = cm.getActiveNetwork();
                            NetworkCapabilities caps = net != null ? cm.getNetworkCapabilities(net) : null;
                            if (caps != null && caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI)) {
                                s.wifiSsid = "WI-FI CONNECTED";
                            }
                        }
                    }
                }
            }
        } catch (Exception ignored) {
        }
        try {
            BluetoothManager bm = context.getSystemService(BluetoothManager.class);
            BluetoothAdapter adapter = bm != null ? bm.getAdapter() : BluetoothAdapter.getDefaultAdapter();
            s.bluetoothEnabled = adapter != null && adapter.isEnabled();
        } catch (Exception ignored) {
        }
        try {
            TelephonyManager tm = context.getSystemService(TelephonyManager.class);
            if (tm != null) {
                String op = tm.getNetworkOperatorName();
                s.simCarrier = op != null && !op.isEmpty() ? op : "NO SIM";
                s.mobileDataEnabled = tm.isDataEnabled();
                SignalStrength ss = Build.VERSION.SDK_INT >= Build.VERSION_CODES.P
                        ? tm.getSignalStrength()
                        : null;
                if (ss != null) {
                    s.signalBars = Math.max(0, Math.min(4, ss.getLevel()));
                }
                s.cellularType = s.mobileDataEnabled ? "LTE/5G" : "";
            }
        } catch (Exception ignored) {
            if (s.simCarrier.isEmpty()) {
                s.simCarrier = "NO SIM";
            }
        }
        s.wifiNetworks.addAll(DIOSPlatformHooks.get().getWifiNetworks(context));
        s.btDevices.addAll(DIOSPlatformHooks.get().getBondedBluetoothDevices(context));
    }

    public DIOSBridgeProtocol.ScreenshotRecord recordScreenshot(String path, int width, int height) {
        DIOSBridgeProtocol.ScreenshotRecord rec = new DIOSBridgeProtocol.ScreenshotRecord();
        rec.id = nextScreenshotId++;
        rec.path = path != null ? path : "";
        rec.timestamp = new SimpleDateFormat("HH:mm", Locale.US).format(new Date());
        rec.width = Math.max(0, width);
        rec.height = Math.max(0, height);
        lastScreenshot = rec;
        return rec;
    }

    private void collectAudio(DIOSBridgeProtocol.StateSnapshot s) {
        try {
            AudioManager am = context.getSystemService(AudioManager.class);
            if (am != null) {
                int maxMusic = Math.max(1, am.getStreamMaxVolume(AudioManager.STREAM_MUSIC));
                int curMusic = am.getStreamVolume(AudioManager.STREAM_MUSIC);
                s.mediaVolume = curMusic / (float) maxMusic;
                s.mediaMaxSteps = maxMusic;
                int maxCall = Math.max(1, am.getStreamMaxVolume(AudioManager.STREAM_VOICE_CALL));
                int curCall = am.getStreamVolume(AudioManager.STREAM_VOICE_CALL);
                s.callVolume = curCall / (float) maxCall;
                s.callMaxSteps = maxCall;
                int maxRing = Math.max(1, am.getStreamMaxVolume(AudioManager.STREAM_RING));
                int curRing = am.getStreamVolume(AudioManager.STREAM_RING);
                s.ringVolume = curRing / (float) maxRing;
                s.ringMaxSteps = maxRing;
                int maxNotif = Math.max(1, am.getStreamMaxVolume(AudioManager.STREAM_NOTIFICATION));
                int curNotif = am.getStreamVolume(AudioManager.STREAM_NOTIFICATION);
                s.notificationVolume = curNotif / (float) maxNotif;
                int maxAlarm = Math.max(1, am.getStreamMaxVolume(AudioManager.STREAM_ALARM));
                int curAlarm = am.getStreamVolume(AudioManager.STREAM_ALARM);
                s.alarmVolume = curAlarm / (float) maxAlarm;
                s.alarmMaxSteps = maxAlarm;
                s.ringerMode = switch (am.getRingerMode()) {
                    case AudioManager.RINGER_MODE_VIBRATE -> "Vibrate";
                    case AudioManager.RINGER_MODE_SILENT -> "Silent";
                    default -> "Normal";
                };
                s.audioMuted = curMusic == 0 || am.isStreamMute(AudioManager.STREAM_MUSIC);
            }
        } catch (Exception ignored) {
        }
        s.liveCaptionEnabled = liveCaptionEnabled;
    }

    private void collectApps(DIOSBridgeProtocol.StateSnapshot s) {
        try {
            Set<String> seen = new HashSet<>();
            List<DIOSBridgeProtocol.AppRecord> list = new ArrayList<>();
            LauncherApps launcherApps = context.getSystemService(LauncherApps.class);
            if (launcherApps != null) {
                List<LauncherActivityInfo> infos =
                        launcherApps.getActivityList(null, Process.myUserHandle());
                for (LauncherActivityInfo info : infos) {
                    if (info.getComponentName() == null) {
                        continue;
                    }
                    String pkg = info.getComponentName().getPackageName();
                    if (pkg == null
                            || pkg.equals(context.getPackageName())
                            || "org.dios.shell".equals(pkg)
                            || !seen.add(pkg)) {
                        continue;
                    }
                    String label = pkg;
                    try {
                        CharSequence labelCs = info.getLabel();
                        if (labelCs != null) {
                            label = labelCs.toString();
                        }
                    } catch (Exception ignored) {
                    }
                    String iconPath = null;
                    try {
                        Drawable iconDrawable = info.getBadgedIcon(0);
                        iconPath = assetCache.cacheAppIcon(pkg, iconDrawable);
                    } catch (Throwable ignored) {
                    }
                    list.add(buildAppRecord(pkg, label, iconPath));
                }
            }
            if (list.isEmpty()) {
                PackageManager pm = context.getPackageManager();
                Intent intent = new Intent(Intent.ACTION_MAIN, null);
                intent.addCategory(Intent.CATEGORY_LAUNCHER);
                List<ResolveInfo> resolved = pm.queryIntentActivities(intent, 0);
                for (ResolveInfo ri : resolved) {
                    if (ri.activityInfo == null) {
                        continue;
                    }
                    String pkg = ri.activityInfo.packageName;
                    if (pkg == null
                            || pkg.equals(context.getPackageName())
                            || "org.dios.shell".equals(pkg)
                            || !seen.add(pkg)) {
                        continue;
                    }
                    String label = pkg;
                    try {
                        CharSequence labelCs = ri.loadLabel(pm);
                        if (labelCs != null) {
                            label = labelCs.toString();
                        }
                    } catch (Exception ignored) {
                    }
                    String iconPath = null;
                    try {
                        Drawable iconDrawable = ri.loadIcon(pm);
                        iconPath = assetCache.cacheAppIcon(pkg, iconDrawable);
                    } catch (Throwable ignored) {
                    }
                    list.add(buildAppRecord(pkg, label, iconPath));
                }
            }
            if (seen.add("org.dios.settings")) {
                DIOSBridgeProtocol.AppRecord settingsApp = new DIOSBridgeProtocol.AppRecord();
                settingsApp.pkg = "org.dios.settings";
                settingsApp.label = "Settings";
                settingsApp.iconKey = "org.dios.settings";
                settingsApp.iconPath = null;
                settingsApp.iconColor = 0x5E7CE2;
                settingsApp.pinned = true;
                list.add(settingsApp);
            }
            if (seen.add("org.dios.dialer")) {
                DIOSBridgeProtocol.AppRecord phoneApp = new DIOSBridgeProtocol.AppRecord();
                phoneApp.pkg = "org.dios.dialer";
                phoneApp.label = "Phone";
                phoneApp.iconKey = "org.dios.dialer";
                phoneApp.iconPath = null;
                phoneApp.iconColor = 0x1A73E8;
                phoneApp.pinned = true;
                list.add(phoneApp);
            }
            list.sort((a, b) -> a.label.compareToIgnoreCase(b.label));
            s.apps.addAll(list);
        } catch (Exception ignored) {
        }
    }

    private static DIOSBridgeProtocol.AppRecord buildAppRecord(
            String pkg,
            String label,
            String iconPath
    ) {
        DIOSBridgeProtocol.AppRecord app = new DIOSBridgeProtocol.AppRecord();
        app.pkg = pkg;
        app.label = label;
        app.iconKey = pkg;
        app.iconPath = iconPath;
        app.iconColor = deterministicAppColor(pkg);
        String lower = label.toLowerCase(Locale.US);
        app.pinned = lower.contains("phone")
                || lower.contains("dialer")
                || lower.contains("settings")
                || lower.contains("camera")
                || lower.contains("chrome")
                || lower.contains("browser")
                || lower.contains("messages");
        return app;
    }

    private static int deterministicAppColor(String pkg) {
        int[] palette = {0x4285F4, 0x34A853, 0xEA4335, 0xFBBC04, 0x5E7CE2, 0x1A73E8, 0x3C4043};
        int h = pkg.hashCode() & 0x7FFF_FFFF;
        return palette[h % palette.length];
    }

    private void collectLauncherMetadata(
            DIOSBridgeProtocol.StateSnapshot s,
            List<String> recentApps
    ) {
        Set<String> hotseatSet = new HashSet<>();
        for (DIOSBridgeProtocol.AppRecord app : s.apps) {
            if (app.pinned && s.launcher.hotseatApps.size() < 4 && hotseatSet.add(app.pkg)) {
                s.launcher.hotseatApps.add(app.pkg);
            }
        }
        // Fill remaining dock slots from installed apps so the Hotseat is never empty.
        for (DIOSBridgeProtocol.AppRecord app : s.apps) {
            if (s.launcher.hotseatApps.size() >= 4) {
                break;
            }
            if (hotseatSet.add(app.pkg)) {
                s.launcher.hotseatApps.add(app.pkg);
            }
        }
        for (DIOSBridgeProtocol.AppRecord app : s.apps) {
            if (s.launcher.predictedApps.size() >= 4) {
                break;
            }
            if (!hotseatSet.contains(app.pkg)) {
                s.launcher.predictedApps.add(app.pkg);
            }
        }
        // Lay out up to 32 real non-hotseat installed apps across Page 0 (4x4) and Page 1 (4x4).
        int wsIdx = 0;
        for (DIOSBridgeProtocol.AppRecord app : s.apps) {
            if (hotseatSet.contains(app.pkg)) {
                continue;
            }
            if (wsIdx >= 32) {
                break;
            }
            DIOSBridgeProtocol.WorkspaceItemRecord wi = new DIOSBridgeProtocol.WorkspaceItemRecord();
            wi.page = wsIdx / 16;
            int slot = wsIdx % 16;
            wi.row = slot / 4;
            wi.col = slot % 4;
            wi.appPkg = app.pkg;
            s.launcher.workspaceItems.add(wi);
            wsIdx++;
        }
        int tid = 1;
        for (String pkg : recentApps) {
            DIOSBridgeProtocol.RecentTaskRecord rt = new DIOSBridgeProtocol.RecentTaskRecord();
            rt.taskId = tid++;
            rt.pkg = pkg;
            rt.label = pkg;
            rt.snapshotKey = pkg;
            for (DIOSBridgeProtocol.AppRecord app : s.apps) {
                if (app.pkg.equals(pkg)) {
                    rt.label = app.label;
                    rt.accentColor = app.iconColor;
                    break;
                }
            }
            s.launcher.recentTasks.add(rt);
        }
        if (s.keyguard.storageUnlocked) {
            s.launcher.wallpaperPath = assetCache.cacheSystemWallpaper(context);
            try {
                WallpaperManager wm = WallpaperManager.getInstance(context);
                if (wm != null && Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
                    WallpaperColors colors = wm.getWallpaperColors(WallpaperManager.FLAG_SYSTEM);
                    if (colors != null) {
                        Color primary = colors.getPrimaryColor();
                        if (primary != null) {
                            s.launcher.wallpaperSeedRgb = primary.toArgb() & 0x00FF_FFFF;
                        }
                    }
                }
            } catch (Throwable ignored) {
            }
        }
    }

    private void collectContactsAndCalls(DIOSBridgeProtocol.StateSnapshot s) {
        try (Cursor c = context.getContentResolver().query(
                ContactsContract.CommonDataKinds.Phone.CONTENT_URI,
                new String[]{
                        ContactsContract.CommonDataKinds.Phone.DISPLAY_NAME,
                        ContactsContract.CommonDataKinds.Phone.NUMBER,
                        ContactsContract.CommonDataKinds.Phone.STARRED
                },
                null, null,
                ContactsContract.CommonDataKinds.Phone.DISPLAY_NAME + " ASC")) {
            if (c != null) {
                int count = 0;
                while (c.moveToNext() && count < 40) {
                    DIOSBridgeProtocol.ContactRecord rec = new DIOSBridgeProtocol.ContactRecord();
                    rec.name = nonNull(c.getString(0));
                    rec.number = nonNull(c.getString(1));
                    rec.favorite = c.getInt(2) != 0;
                    if (!rec.number.isEmpty()) {
                        s.contacts.add(rec);
                        count++;
                    }
                }
            }
        } catch (Exception ignored) {
        }

        try (Cursor c = context.getContentResolver().query(
                CallLog.Calls.CONTENT_URI,
                new String[]{
                        CallLog.Calls.CACHED_NAME,
                        CallLog.Calls.NUMBER,
                        CallLog.Calls.DATE,
                        CallLog.Calls.TYPE
                },
                null, null,
                CallLog.Calls.DATE + " DESC")) {
            if (c != null) {
                SimpleDateFormat fmt = new SimpleDateFormat("HH:mm", Locale.US);
                int count = 0;
                while (c.moveToNext() && count < 20) {
                    DIOSBridgeProtocol.CallLogRecord rec = new DIOSBridgeProtocol.CallLogRecord();
                    String number = nonNull(c.getString(1));
                    String name = nonNull(c.getString(0));
                    rec.name = name.isEmpty() ? number : name;
                    rec.number = number;
                    long ts = c.getLong(2);
                    rec.timestamp = ts > 0 ? fmt.format(new Date(ts)) : "--:--";
                    rec.missed = c.getInt(3) == CallLog.Calls.MISSED_TYPE;
                    s.callLog.add(rec);
                    count++;
                }
            }
        } catch (Exception ignored) {
        }
    }

    private String queryDiosd(String jsonRequest) {
        // Route strictly through aurad IPC v2 (with legacy /dev/socket/diosd fallback).
        if (jsonRequest.contains("GetHwCapabilities")) {
            return AuradClient.probeCapabilities();
        }
        if (jsonRequest.contains("GetTelemetry")) {
            return AuradClient.getTelemetry();
        }
        return AuradClient.sendLegacyDiosd(jsonRequest);
    }

    private static float parseJsonFloat(String json, String field, float fallback) {
        String key = "\"" + field + "\":";
        int idx = json.indexOf(key);
        if (idx < 0) {
            return fallback;
        }
        int start = idx + key.length();
        int end = start;
        while (end < json.length()) {
            char c = json.charAt(end);
            if ((c >= '0' && c <= '9') || c == '.') {
                end++;
            } else {
                break;
            }
        }
        if (end > start) {
            try {
                return Float.parseFloat(json.substring(start, end));
            } catch (NumberFormatException ignored) {
            }
        }
        return fallback;
    }

    private static boolean parseJsonBool(String json, String field, boolean fallback) {
        String key = "\"" + field + "\":";
        int idx = json.indexOf(key);
        if (idx < 0) {
            return fallback;
        }
        int start = idx + key.length();
        if (json.startsWith("true", start)) {
            return true;
        }
        if (json.startsWith("false", start)) {
            return false;
        }
        return fallback;
    }

    private float readCpuPercent() {
        String json = queryDiosd("{\"cmd\":\"GetTelemetry\"}");
        if (json != null) {
            lastZramEnabled = parseJsonBool(json, "zram_enabled", lastZramEnabled);
            return parseJsonFloat(json, "cpu_percent", 0.0f);
        }
        return 0.0f;
    }

    private int[] readMemMb() {
        int totalKb = 0;
        int availKb = 0;
        try (BufferedReader br = new BufferedReader(new FileReader("/proc/meminfo"))) {
            String line;
            while ((line = br.readLine()) != null) {
                if (line.startsWith("MemTotal:")) {
                    totalKb = parseMeminfoKb(line);
                } else if (line.startsWith("MemAvailable:")) {
                    availKb = parseMeminfoKb(line);
                }
                if (totalKb > 0 && availKb > 0) {
                    break;
                }
            }
        } catch (IOException ignored) {
        }
        int totalMb = totalKb / 1024;
        int usedMb = Math.max(0, (totalKb - availKb) / 1024);
        return new int[]{usedMb, totalMb};
    }

    private static int parseMeminfoKb(String line) {
        String[] parts = line.trim().split("\\s+");
        if (parts.length >= 2) {
            try {
                return Integer.parseInt(parts[1]);
            } catch (NumberFormatException ignored) {
            }
        }
        return 0;
    }

    private int readRefreshHz() {
        try {
            DisplayManager dm = context.getSystemService(DisplayManager.class);
            if (dm != null) {
                Display d = dm.getDisplay(Display.DEFAULT_DISPLAY);
                if (d != null) {
                    return Math.max(60, Math.round(d.getRefreshRate()));
                }
            }
        } catch (Exception ignored) {
        }
        return 60;
    }

    private boolean readZramEnabled() {
        return lastZramEnabled;
    }

    private void collectHwCapabilitiesAndProState(DIOSBridgeProtocol.StateSnapshot s) {
        DIOSBridgeProtocol.HwCapabilitiesRecord caps = s.hwCaps;
        caps.dimmedLedPulse = dimmedLedSupported;
        caps.steplessTorch = steplessTorchSupported;

        try {
            NfcAdapter nfc = NfcAdapter.getDefaultAdapter(context);
            s.nfcEnabled = nfc != null && nfc.isEnabled();
        } catch (Exception ignored) {
        }

        try {
            DisplayManager dm = context.getSystemService(DisplayManager.class);
            Display d = dm != null ? dm.getDisplay(Display.DEFAULT_DISPLAY) : null;
            if (d != null) {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    caps.wideGamutP3 = d.isWideColorGamut();
                }
                Display.HdrCapabilities hdr = d.getHdrCapabilities();
                caps.hdr10 = hdr != null && hdr.getSupportedHdrTypes().length > 0;
                int maxHz = 60;
                int minHz = 60;
                for (Display.Mode m : d.getSupportedModes()) {
                    int hz = Math.round(m.getRefreshRate());
                    if (hz > maxHz) maxHz = hz;
                    if (hz > 0 && hz < minHz) minHz = hz;
                }
                caps.maxRefreshHz = maxHz;
                caps.minRefreshHz = minHz;
                caps.ltpoDynamicHz = maxHz >= 90 && minHz < maxHz;
            }
        } catch (Exception ignored) {
        }

        try {
            AudioManager am = context.getSystemService(AudioManager.class);
            if (am != null) {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S_V2) {
                    Spatializer sp = am.getSpatializer();
                    caps.spatialAudio = sp != null && sp.isAvailable();
                    caps.headTracking = sp != null && sp.isHeadTrackerAvailable();
                }
                for (AudioDeviceInfo dev : am.getDevices(AudioManager.GET_DEVICES_OUTPUTS)) {
                    int t = dev.getType();
                    if (t == AudioDeviceInfo.TYPE_USB_DEVICE || t == AudioDeviceInfo.TYPE_USB_HEADSET) {
                        caps.usbDacConnected = true;
                    } else if (t == AudioDeviceInfo.TYPE_BLUETOOTH_A2DP
                            || t == AudioDeviceInfo.TYPE_BLE_HEADSET) {
                        CharSequence name = dev.getProductName();
                        if (name != null && name.length() > 0) {
                            caps.btConnectedDevice = name.toString();
                        }
                    }
                }
            }
        } catch (Exception ignored) {
        }

        try {
            SensorManager sm = context.getSystemService(SensorManager.class);
            if (sm != null) {
                boolean hasAccel = sm.getDefaultSensor(Sensor.TYPE_ACCELEROMETER) != null;
                boolean hasProx = sm.getDefaultSensor(Sensor.TYPE_PROXIMITY) != null;
                boolean hasLight = sm.getDefaultSensor(Sensor.TYPE_LIGHT) != null;
                caps.trueToneSensor = hasLight;
                caps.backTap = hasAccel;
                caps.flipToShhh = hasAccel && hasProx;
                caps.pocketGuard = hasProx;
            }
        } catch (Exception ignored) {
        }

        if (!diosdCapsProbed) {
            String json = queryDiosd("{\"cmd\":\"GetHwCapabilities\"}");
            if (json != null && (json.contains("\"HwCapabilities\"") || json.contains("\"max_refresh_hz\""))) {
                diosdDcDimming = parseJsonBool(json, "dc_dimming", false);
                diosdChargeLimit = parseJsonBool(json, "charge_limit", false);
                diosdSlowCharge = parseJsonBool(json, "slow_charge", false);
                diosdBypassCharging = parseJsonBool(json, "bypass_charging", false);
                diosdHbmPeakBrightness = parseJsonBool(json, "hbm_peak_brightness", false);
                diosdXiaomiTouch = parseJsonBool(json, "xiaomi_touch", false);
                diosdCapsProbed = true;
            }
        }
        caps.dcDimming = diosdDcDimming;
        caps.chargeLimit = diosdChargeLimit;
        caps.slowCharge = diosdSlowCharge;
        caps.bypassCharging = diosdBypassCharging;
        caps.hbmPeakBrightness = diosdHbmPeakBrightness;
        caps.xiaomiTouch = diosdXiaomiTouch || XiaomiTouchHalClient.isAvailable();

        synchronized (displayProState) {
            s.displayPro.colorProfile = displayProState.colorProfile;
            s.displayPro.hdrHeadroom = displayProState.hdrHeadroom;
            s.displayPro.kelvin = displayProState.kelvin;
            s.displayPro.gamma = displayProState.gamma;
            s.displayPro.contrast = displayProState.contrast;
            s.displayPro.saturation = displayProState.saturation;
            s.displayPro.trueTone = displayProState.trueTone;
            s.displayPro.extraDim = displayProState.extraDim;
            s.displayPro.dcDimming = displayProState.dcDimming;
            s.displayPro.dynamicHzPacer = displayProState.dynamicHzPacer;
            s.displayPro.aodEnabled = displayProState.aodEnabled;
            s.displayPro.screenTimeoutSec = displayProState.screenTimeoutSec;
            s.displayPro.adaptiveBrightness = displayProState.adaptiveBrightness;
            s.displayPro.enhancedHdrBrightness = displayProState.enhancedHdrBrightness;
        }
        synchronized (audioProState) {
            s.audioPro.spatialAudio = audioProState.spatialAudio;
            s.audioPro.headTracking = audioProState.headTracking;
            s.audioPro.btCodec = audioProState.btCodec;
            s.audioPro.usbDacBitPerfect = audioProState.usbDacBitPerfect;
            s.audioPro.multiAudioRouting = audioProState.multiAudioRouting;
            s.audioPro.appVolumes.addAll(audioProState.appVolumes);
        }
        synchronized (powerHwState) {
            s.powerHw.chargeLimitPct = powerHwState.chargeLimitPct;
            s.powerHw.slowCharge = powerHwState.slowCharge;
            s.powerHw.bypassCharging = powerHwState.bypassCharging;
            s.powerHw.perfProfile = powerHwState.perfProfile;
        }
        synchronized (sensorsHwState) {
            s.sensorsHw.notifLedPulse = sensorsHwState.notifLedPulse;
            s.sensorsHw.notifLedStrengthPct = sensorsHwState.notifLedStrengthPct;
            s.sensorsHw.backTap2x = sensorsHwState.backTap2x;
            s.sensorsHw.backTap3x = sensorsHwState.backTap3x;
            s.sensorsHw.flipToShhh = sensorsHwState.flipToShhh;
            s.sensorsHw.pocketGuard = sensorsHwState.pocketGuard;
            s.sensorsHw.hapticStrength = sensorsHwState.hapticStrength;
        }
        synchronized (touchHwState) {
            s.touchHw.dt2w = touchHwState.dt2w;
            s.touchHw.st2w = touchHwState.st2w;
            s.touchHw.sofod = touchHwState.sofod;
            s.touchHw.htsr = touchHwState.htsr;
        }
    }

    private static String nonNull(String s) {
        return s == null ? "" : s;
    }
}
