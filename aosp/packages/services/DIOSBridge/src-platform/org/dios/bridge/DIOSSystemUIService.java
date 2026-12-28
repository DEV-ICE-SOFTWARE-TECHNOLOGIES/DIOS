package org.dios.bridge;

import android.app.Service;
import android.content.Intent;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.util.Log;

/**
 * Primary Null-SystemUI service started by {@code SystemServer.startSystemUi()}
 * via {@code config_systemUIServiceComponent}. Brings up {@link DIOSBridgeHub},
 * registers {@link DIOSStatusBarBridge}, attaches {@link DIOSOverlaySurfaceHost},
 * and ensures {@link DIOSBridgeService} stays active.
 */
public final class DIOSSystemUIService extends Service {
    private static final String TAG = "DIOSSystemUIService";

    private DIOSOverlaySurfaceHost overlayHost;
    private DIOSStatusBarBridge statusBarBridge;

    @Override
    public void onCreate() {
        super.onCreate();
        Log.i(TAG, "DIOSSystemUIService starting (Null-SystemUI)");

        try {
            DIOSPlatformController.install();
            DIOSBridgeHub hub = DIOSBridgeHub.getOrCreate(this);
            hub.startServer();
            DIOSPlatformController.registerVolumeController(this, hub);

            statusBarBridge = new DIOSStatusBarBridge(hub);
            statusBarBridge.register();

            Intent bridgeIntent = new Intent(this, DIOSBridgeService.class);
            startForegroundService(bridgeIntent);

            overlayHost = new DIOSOverlaySurfaceHost(this);
            hub.setStateChangedWakeup(overlayHost::requestFrame);
            new Handler(Looper.getMainLooper()).post(() -> {
                if (overlayHost != null) {
                    overlayHost.attach();
                }
            });
        } catch (Throwable t) {
            // Never allow SystemUI startup exceptions to trigger a system_server bootloop.
            Log.e(TAG, "Non-fatal error during DIOSSystemUIService startup", t);
        }
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        return START_STICKY;
    }

    @Override
    public void onDestroy() {
        DIOSPlatformController.unregisterVolumeController(this);
        DIOSBridgeHub hub = DIOSBridgeHub.getIfCreated();
        if (hub != null) {
            hub.setStateChangedWakeup(null);
        }
        if (overlayHost != null) {
            overlayHost.detach();
            overlayHost = null;
        }
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
