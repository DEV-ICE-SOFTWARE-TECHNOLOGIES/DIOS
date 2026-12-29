package org.dios.shell;

import android.app.NativeActivity;
import android.content.ComponentName;
import android.content.Intent;
import android.graphics.Color;
import android.graphics.drawable.ColorDrawable;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;

/**
 * Minimal {@link NativeActivity} shell host for {@code libdios_android.so}.
 * Ensures {@code DIOSBridgeService} is started and configures edge-to-edge
 * IBM Carbon Gray 100 ({@code #161616}) surface presentation.
 */
public final class DIOSShellActivity extends NativeActivity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().setBackgroundDrawable(new ColorDrawable(Color.parseColor("#161616")));
        android.view.WindowManager.LayoutParams lp = getWindow().getAttributes();
        lp.preferredRefreshRate = 120.0f;
        getWindow().setAttributes(lp);
        applyImmersiveSystemBars();
        startBridgeService();
    }

    @Override
    protected void onResume() {
        super.onResume();
        applyImmersiveSystemBars();
    }

    @SuppressWarnings("deprecation")
    private void applyImmersiveSystemBars() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            getWindow().getAttributes().layoutInDisplayCutoutMode =
                    android.view.WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS;
            WindowInsetsController ctrl = getWindow().getInsetsController();
            if (ctrl != null) {
                ctrl.hide(WindowInsets.Type.statusBars() | WindowInsets.Type.navigationBars());
                ctrl.setSystemBarsBehavior(
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            }
        } else {
            getWindow().getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                            | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
        }
    }

    private void startBridgeService() {
        try {
            Intent svc = new Intent();
            svc.setComponent(new ComponentName(
                    "org.dios.bridge",
                    "org.dios.bridge.DIOSBridgeService"));
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                startForegroundService(svc);
            } else {
                startService(svc);
            }
        } catch (Exception ignored) {
        }
    }
}
