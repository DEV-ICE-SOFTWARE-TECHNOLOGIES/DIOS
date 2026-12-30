package org.dios.bridge;

import android.app.Application;
import android.content.Intent;
import android.util.Log;

/**
 * Persistent application entrypoint that ensures {@link DIOSHardwareService}
 * is running cleanly from early boot without touching SystemUI or Launcher.
 */
public final class DIOSHardwareApp extends Application {
    private static final String TAG = "DIOSHardwareApp";

    @Override
    public void onCreate() {
        super.onCreate();
        try {
            startService(new Intent(this, DIOSHardwareService.class));
        } catch (Throwable t) {
            Log.w(TAG, "Unable to start DIOSHardwareService onCreate: " + t.getMessage());
        }
    }
}
