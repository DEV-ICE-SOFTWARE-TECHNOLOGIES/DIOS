package org.dios.bridge;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.util.Log;

/**
 * Starts {@link DIOSHardwareService} at locked and full boot completion.
 */
public final class DIOSHardwareBootReceiver extends BroadcastReceiver {
    private static final String TAG = "DIOSHardwareBoot";

    @Override
    public void onReceive(Context context, Intent intent) {
        if (intent == null) {
            return;
        }
        String action = intent.getAction();
        if (Intent.ACTION_LOCKED_BOOT_COMPLETED.equals(action)
                || Intent.ACTION_BOOT_COMPLETED.equals(action)) {
            try {
                context.startService(new Intent(context, DIOSHardwareService.class));
            } catch (Throwable t) {
                Log.w(TAG, "Failed to start DIOSHardwareService: " + t.getMessage());
            }
        }
    }
}
