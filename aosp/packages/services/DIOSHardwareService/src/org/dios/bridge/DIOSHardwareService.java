package org.dios.bridge;

import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.os.IBinder;
import android.util.Log;

import java.io.FileDescriptor;
import java.io.PrintWriter;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/**
 * Minimal persistent hardware service for DIOS on native AOSP 17.
 *
 * <p>Bridges {@code aurad} IPC v2 ({@code /dev/socket/aurad}) and the stock
 * Xiaomi TouchFeature AIDL HAL ({@link XiaomiTouchHalClient}), persisting
 * desired touch toggles in Device-Protected Storage so they survive reboots
 * and report consistent state even when live touch-IC readback returns {@code 0}
 * while the screen is awake.
 */
public final class DIOSHardwareService extends Service {
    private static final String TAG = "DIOSHardwareService";
    public static final String ACTION_BIND = "org.dios.hardware.ACTION_BIND";
    public static final String ACTION_SET_TOUCH_FEATURE =
            "org.dios.hardware.ACTION_SET_TOUCH_FEATURE";
    public static final String ACTION_RESTORE_FEATURES =
            "org.dios.hardware.ACTION_RESTORE_FEATURES";
    public static final String EXTRA_FEATURE = "feature";
    public static final String EXTRA_ENABLED = "enabled";

    private static final String PREFS_NAME = "dios_hardware_prefs";
    private static final String PREF_PREFIX_TOUCH = "touch_";
    private static final String PREF_LAST_THEME_SYNC_TOML = "last_theme_sync_toml";
    private static final String[] TOUCH_FEATURES = new String[]{"dt2w", "st2w", "sofod", "htsr"};

    private SharedPreferences devicePrefs;
    private ExecutorService worker;

    private final IDIOSHardwareService.Stub aidlBinder = new IDIOSHardwareService.Stub() {
        @Override
        public boolean isAuradAvailable() {
            return DIOSHardwareService.this.isAuradAvailable();
        }

        @Override
        public String probeCapabilities() {
            return DIOSHardwareService.this.probeCapabilities();
        }

        @Override
        public String getTelemetry() {
            return DIOSHardwareService.this.getTelemetry();
        }

        @Override
        public boolean isXiaomiTouchAvailable() {
            return DIOSHardwareService.this.isXiaomiTouchAvailable();
        }

        @Override
        public boolean getTouchFeatureEnabled(String feature) {
            return DIOSHardwareService.this.getTouchFeatureEnabled(feature);
        }

        @Override
        public int getTouchFeatureRaw(String feature) {
            Integer raw = DIOSHardwareService.this.getTouchFeature(feature);
            return raw != null ? raw : -1;
        }

        @Override
        public boolean setTouchFeature(String feature, boolean enabled) {
            return DIOSHardwareService.this.setTouchFeature(feature, enabled);
        }

        @Override
        public String syncThemeAccent(String accentHex, String themeId, String locale) {
            return DIOSHardwareService.this.syncThemeAccentWithResponse(accentHex, themeId, locale);
        }
    };

    @Override
    public void onCreate() {
        super.onCreate();
        Context dpsContext = createDeviceProtectedStorageContext();
        devicePrefs = dpsContext.getSharedPreferences(PREFS_NAME, MODE_PRIVATE);
        worker = Executors.newSingleThreadExecutor();
        Log.i(TAG, "DIOSHardwareService created (xiaomi_touch="
                + XiaomiTouchHalClient.isAvailable() + ")");
        worker.execute(this::restoreSavedTouchFeatures);
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        if (intent != null && worker != null) {
            String action = intent.getAction();
            if (ACTION_SET_TOUCH_FEATURE.equals(action)) {
                final String feature = intent.getStringExtra(EXTRA_FEATURE);
                final boolean enabled = intent.getBooleanExtra(EXTRA_ENABLED, false);
                if (feature != null) {
                    worker.execute(() -> {
                        boolean ok = setTouchFeature(feature, enabled);
                        Log.i(TAG, "setTouchFeature(" + feature + ", " + enabled + ") -> " + ok);
                    });
                }
            } else if (ACTION_RESTORE_FEATURES.equals(action)) {
                worker.execute(this::restoreSavedTouchFeatures);
            }
        }
        return START_STICKY;
    }

    @Override
    public IBinder onBind(Intent intent) {
        return aidlBinder;
    }

    @Override
    public void onDestroy() {
        if (worker != null) {
            worker.shutdownNow();
            worker = null;
        }
        super.onDestroy();
    }

    private SharedPreferences getPrefs() {
        if (devicePrefs == null) {
            devicePrefs = createDeviceProtectedStorageContext()
                    .getSharedPreferences(PREFS_NAME, MODE_PRIVATE);
        }
        return devicePrefs;
    }

    private void restoreSavedTouchFeatures() {
        SharedPreferences prefs = getPrefs();
        for (String feature : TOUCH_FEATURES) {
            String key = PREF_PREFIX_TOUCH + feature;
            if (!prefs.contains(key)) {
                continue;
            }
            boolean desired = prefs.getBoolean(key, false);
            boolean applied = applyTouchFeatureHardware(feature, desired);
            Log.i(TAG, "restoreSavedTouchFeature(" + feature + ", " + desired + ") -> " + applied);
        }
    }

    private boolean applyTouchFeatureHardware(String feature, boolean enabled) {
        if (XiaomiTouchHalClient.isAvailable()) {
            if (XiaomiTouchHalClient.setFeature(feature, enabled)) {
                return true;
            }
        }
        return AuradClient.setTouchFeature(feature, enabled);
    }

    public boolean isAuradAvailable() {
        return AuradClient.ping();
    }

    public String probeCapabilities() {
        return AuradClient.probeCapabilities();
    }

    public String getTelemetry() {
        return AuradClient.getTelemetry();
    }

    public boolean isXiaomiTouchAvailable() {
        return XiaomiTouchHalClient.isAvailable();
    }

    public Integer getTouchFeature(String feature) {
        return XiaomiTouchHalClient.getFeature(feature);
    }

    public boolean getTouchFeatureEnabled(String feature) {
        if (feature == null || XiaomiTouchHalClient.modeForFeature(feature) < 0) {
            return false;
        }
        SharedPreferences prefs = getPrefs();
        String key = PREF_PREFIX_TOUCH + feature;
        if (prefs.contains(key)) {
            return prefs.getBoolean(key, false);
        }
        return Integer.valueOf(1).equals(XiaomiTouchHalClient.getFeature(feature));
    }

    public boolean setTouchFeature(String feature, boolean enabled) {
        if (feature == null || XiaomiTouchHalClient.modeForFeature(feature) < 0) {
            return false;
        }
        boolean ok = applyTouchFeatureHardware(feature, enabled);
        if (ok) {
            getPrefs().edit().putBoolean(PREF_PREFIX_TOUCH + feature, enabled).apply();
        }
        return ok;
    }

    public boolean setPowerPolicy(
            Boolean bypassCharging,
            Integer chargeLimitPct,
            Boolean slowCharge,
            String thermalProfile) {
        return AuradClient.setPowerPolicy(
                bypassCharging, chargeLimitPct, slowCharge, thermalProfile);
    }

    public boolean setDisplayPolicy(
            Integer minHz,
            Integer maxHz,
            Boolean dcDimming,
            String hdrMode,
            String colorProfile,
            Integer kelvin,
            Boolean extraDim) {
        return AuradClient.setDisplayPolicy(
                minHz, maxHz, dcDimming, hdrMode, colorProfile, kelvin, extraDim);
    }

    public String syncThemeAccentWithResponse(String accentHex, String themeId, String locale) {
        String resp = AuradClient.syncThemeAccentWithResponse(accentHex, themeId, locale);
        if (resp != null) {
            getPrefs().edit().putString(PREF_LAST_THEME_SYNC_TOML, resp).apply();
        }
        return resp;
    }

    public boolean syncThemeAccent(String accentHex, String themeId, String locale) {
        return syncThemeAccentWithResponse(accentHex, themeId, locale) != null;
    }

    @Override
    protected void dump(FileDescriptor fd, PrintWriter pw, String[] args) {
        boolean auradPing = AuradClient.ping();
        String caps = AuradClient.probeCapabilities();
        boolean touchAvail = XiaomiTouchHalClient.isAvailable();
        SharedPreferences prefs = getPrefs();

        pw.println("aurad_ping=" + auradPing);
        if (caps != null) {
            String summary = caps.length() > 160 ? caps.substring(0, 160) + "..." : caps;
            pw.println("aurad_caps=" + summary);
        } else {
            pw.println("aurad_caps=unavailable");
        }
        pw.println("xiaomi_touch_available=" + touchAvail);
        for (String feature : TOUCH_FEATURES) {
            String key = PREF_PREFIX_TOUCH + feature;
            String saved = prefs.contains(key) ? String.valueOf(prefs.getBoolean(key, false)) : "unset";
            Integer raw = touchAvail ? XiaomiTouchHalClient.getFeature(feature) : null;
            pw.println("xiaomi_touch_" + feature + "_saved=" + saved);
            pw.println("xiaomi_touch_" + feature + "_hal_cur=" + raw);
        }
        String lastToml = prefs.getString(PREF_LAST_THEME_SYNC_TOML, null);
        pw.println("last_theme_sync_ok=" + (lastToml != null));
        if (lastToml != null) {
            pw.println("last_theme_sync_toml=" + lastToml);
        }
    }
}
