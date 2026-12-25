package org.dios.bridge;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.os.Build;

/**
 * Starts {@link DIOSBridgeService} automatically when the device boots.
 */
public final class DIOSBootReceiver extends BroadcastReceiver {
    @Override
    public void onReceive(Context context, Intent intent) {
        if (intent == null) {
            return;
        }
        String action = intent.getAction();
        if (Intent.ACTION_BOOT_COMPLETED.equals(action)
                || Intent.ACTION_LOCKED_BOOT_COMPLETED.equals(action)
                || Intent.ACTION_USER_UNLOCKED.equals(action)) {
            if (Intent.ACTION_USER_UNLOCKED.equals(action)) {
                DIOSBridgeHub hub = DIOSBridgeHub.getIfCreated();
                if (hub != null) {
                    hub.onUserUnlocked();
                }
            }
            Intent svc = new Intent(context, DIOSBridgeService.class);
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                context.startForegroundService(svc);
            } else {
                context.startService(svc);
            }
        }
    }
}
