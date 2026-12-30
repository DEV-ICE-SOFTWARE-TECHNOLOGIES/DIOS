package org.dios.bridge;

import android.app.Service;
import android.content.Intent;
import android.os.Binder;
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
 * Xiaomi TouchFeature AIDL HAL ({@link XiaomiTouchHalClient}) without owning
 * any SystemUI, Keyguard, Launcher, or Notification responsibilities.
 */
public final class DIOSHardwareService extends Service {
    private static final String TAG = "DIOSHardwareService";
    public static final String ACTION_BIND = "org.dios.hardware.ACTION_BIND";
    public static final String ACTION_SET_TOUCH_FEATURE =
            "org.dios.hardware.ACTION_SET_TOUCH_FEATURE";
    public static final String EXTRA_FEATURE = "feature";
    public static final String EXTRA_ENABLED = "enabled";

    private final IBinder localBinder = new LocalBinder();
    private ExecutorService worker;

    public final class LocalBinder extends Binder {
        public DIOSHardwareService getService() {
            return DIOSHardwareService.this;
        }
    }

    @Override
    public void onCreate() {
        super.onCreate();
        worker = Executors.newSingleThreadExecutor();
        Log.i(TAG, "DIOSHardwareService created (xiaomi_touch="
                + XiaomiTouchHalClient.isAvailable() + ")");
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        if (intent != null && ACTION_SET_TOUCH_FEATURE.equals(intent.getAction())) {
            final String feature = intent.getStringExtra(EXTRA_FEATURE);
            final boolean enabled = intent.getBooleanExtra(EXTRA_ENABLED, false);
            if (feature != null && worker != null) {
                worker.execute(() -> {
                    boolean ok = setTouchFeature(feature, enabled);
                    Log.i(TAG, "setTouchFeature(" + feature + ", " + enabled + ") -> " + ok);
                });
            }
        }
        return START_STICKY;
    }

    @Override
    public IBinder onBind(Intent intent) {
        return localBinder;
    }

    @Override
    public void onDestroy() {
        if (worker != null) {
            worker.shutdownNow();
            worker = null;
        }
        super.onDestroy();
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

    public boolean setTouchFeature(String feature, boolean enabled) {
        if (XiaomiTouchHalClient.isAvailable()) {
            if (XiaomiTouchHalClient.setFeature(feature, enabled)) {
                return true;
            }
        }
        return AuradClient.setTouchFeature(feature, enabled);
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

    public boolean syncThemeAccent(String accentHex, String themeId, String locale) {
        return AuradClient.syncThemeAccent(accentHex, themeId, locale);
    }

    @Override
    protected void dump(FileDescriptor fd, PrintWriter pw, String[] args) {
        boolean auradPing = AuradClient.ping();
        String caps = AuradClient.probeCapabilities();
        boolean touchAvail = XiaomiTouchHalClient.isAvailable();
        pw.println("aurad_ping=" + auradPing);
        if (caps != null) {
            String summary = caps.length() > 160 ? caps.substring(0, 160) + "..." : caps;
            pw.println("aurad_caps=" + summary);
        } else {
            pw.println("aurad_caps=unavailable");
        }
        pw.println("xiaomi_touch_available=" + touchAvail);
        if (touchAvail) {
            pw.println("xiaomi_touch_dt2w=" + XiaomiTouchHalClient.getFeature("dt2w"));
        }
    }
}
