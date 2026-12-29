package org.dios.bridge;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.Service;
import android.bluetooth.BluetoothAdapter;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.ServiceInfo;
import android.net.wifi.WifiManager;
import android.os.Build;
import android.os.IBinder;
import android.util.Log;

import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;

/**
 * Persistent headless foreground service hosting {@link DIOSBridgeHub}
 * and listening to system broadcasts for live state synchronization.
 */
public final class DIOSBridgeService extends Service {
    private static final String TAG = "DIOSBridgeService";
    private static final String CHANNEL_ID = "dios_bridge_channel";
    private static final int FOREGROUND_ID = 1001;

    private DIOSBridgeHub hub;
    private ScheduledExecutorService telemetryScheduler;
    private ExecutorService broadcastExecutor;
    private final AtomicBoolean pendingBroadcastSync = new AtomicBoolean(false);

    private final BroadcastReceiver stateReceiver = new BroadcastReceiver() {
        @Override
        public void onReceive(Context context, Intent intent) {
            if (hub == null || broadcastExecutor == null) {
                return;
            }
            final String action = intent != null ? intent.getAction() : null;
            if (Intent.ACTION_USER_UNLOCKED.equals(action)) {
                broadcastExecutor.execute(() -> hub.onUserUnlocked());
            } else if ("android.media.VOLUME_CHANGED_ACTION".equals(action)) {
                if (hub.isVolumeBroadcastSuppressed()) {
                    return;
                }
                int cur = intent.getIntExtra("android.media.EXTRA_VOLUME_STREAM_VALUE", -1);
                int prev = intent.getIntExtra("android.media.EXTRA_PREV_VOLUME_STREAM_VALUE", -1);
                if (cur >= 0 && prev >= 0 && cur != prev) {
                    broadcastExecutor.execute(() -> hub.onVolumeButtonChanged());
                } else {
                    scheduleCoalescedSync();
                }
            } else {
                scheduleCoalescedSync();
            }
        }
    };

    private void scheduleCoalescedSync() {
        if (broadcastExecutor == null || !pendingBroadcastSync.compareAndSet(false, true)) {
            return;
        }
        broadcastExecutor.execute(() -> {
            try {
                if (hub != null) {
                    hub.pushStateSync();
                }
            } finally {
                pendingBroadcastSync.set(false);
            }
        });
    }

    @Override
    public void onCreate() {
        super.onCreate();
        startForegroundNotice();
        hub = DIOSBridgeHub.getOrCreate(this);
        ensureInitialDisplayAndThemeDefaults();
        hub.startServer();
        broadcastExecutor = Executors.newSingleThreadExecutor();

        IntentFilter filter = new IntentFilter();
        filter.addAction(Intent.ACTION_BATTERY_CHANGED);
        filter.addAction(Intent.ACTION_TIME_TICK);
        filter.addAction(Intent.ACTION_TIME_CHANGED);
        filter.addAction(Intent.ACTION_TIMEZONE_CHANGED);
        filter.addAction(Intent.ACTION_SCREEN_ON);
        filter.addAction(Intent.ACTION_SCREEN_OFF);
        filter.addAction(Intent.ACTION_USER_PRESENT);
        filter.addAction(Intent.ACTION_USER_UNLOCKED);
        filter.addAction(WifiManager.WIFI_STATE_CHANGED_ACTION);
        filter.addAction(WifiManager.NETWORK_STATE_CHANGED_ACTION);
        filter.addAction(BluetoothAdapter.ACTION_STATE_CHANGED);
        filter.addAction("android.media.VOLUME_CHANGED_ACTION");
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            registerReceiver(stateReceiver, filter, Context.RECEIVER_EXPORTED);
        } else {
            registerReceiver(stateReceiver, filter);
        }

        telemetryScheduler = Executors.newSingleThreadScheduledExecutor();
        telemetryScheduler.scheduleAtFixedRate(
                () -> {
                    if (hub != null) {
                        hub.pushTelemetry();
                    }
                },
                2,
                2,
                TimeUnit.SECONDS);
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        if (hub != null) {
            hub.pushStateSync();
        }
        return START_STICKY;
    }

    @Override
    public void onDestroy() {
        try {
            unregisterReceiver(stateReceiver);
        } catch (IllegalArgumentException ignored) {
        }
        if (telemetryScheduler != null) {
            telemetryScheduler.shutdownNow();
        }
        if (broadcastExecutor != null) {
            broadcastExecutor.shutdownNow();
        }
        if (hub != null) {
            hub.stopServer();
        }
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }

    private void ensureInitialDisplayAndThemeDefaults() {
        try {
            if (android.provider.Settings.Secure.getString(
                    getContentResolver(), "ui_night_mode") == null) {
                android.app.UiModeManager ui = getSystemService(android.app.UiModeManager.class);
                if (ui != null) {
                    ui.setNightMode(android.app.UiModeManager.MODE_NIGHT_YES);
                }
            }
        } catch (Exception ignored) {
        }
        try {
            android.view.WindowManager wm = getSystemService(android.view.WindowManager.class);
            float maxHz = 60f;
            if (wm != null && wm.getDefaultDisplay() != null) {
                for (android.view.Display.Mode m : wm.getDefaultDisplay().getSupportedModes()) {
                    if (m.getRefreshRate() > maxHz) {
                        maxHz = m.getRefreshRate();
                    }
                }
            }
            if (maxHz >= 119f) {
                float peak = android.provider.Settings.System.getFloat(
                        getContentResolver(), "peak_refresh_rate", 0f);
                if (peak <= 0f) {
                    android.provider.Settings.System.putFloat(
                            getContentResolver(), "peak_refresh_rate", Math.round(maxHz));
                }
            }
        } catch (Exception ignored) {
        }
    }

    private void startForegroundNotice() {
        NotificationManager nm = getSystemService(NotificationManager.class);
        if (nm != null && Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            NotificationChannel ch = new NotificationChannel(
                    CHANNEL_ID,
                    "DIOSBridge IPC",
                    NotificationManager.IMPORTANCE_MIN);
            ch.setShowBadge(false);
            nm.createNotificationChannel(ch);
        }
        Notification.Builder builder = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
                ? new Notification.Builder(this, CHANNEL_ID)
                : new Notification.Builder(this);
        Notification notice = builder
                .setContentTitle("DIOSBridge")
                .setContentText("Headless system IPC active")
                .setSmallIcon(android.R.drawable.stat_notify_sync_noanim)
                .setOngoing(true)
                .build();
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
                startForeground(
                        FOREGROUND_ID,
                        notice,
                        ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE);
            } else {
                startForeground(FOREGROUND_ID, notice);
            }
        } catch (Throwable t) {
            Log.w(TAG, "startForegroundNotice failed (non-fatal)", t);
        }
    }
}
