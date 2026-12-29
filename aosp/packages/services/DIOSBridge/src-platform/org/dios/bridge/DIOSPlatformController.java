package org.dios.bridge;

import android.bluetooth.BluetoothAdapter;
import android.bluetooth.BluetoothDevice;
import android.bluetooth.BluetoothManager;
import android.content.Context;
import android.hardware.display.DisplayManager;
import android.media.AudioManager;
import android.media.IVolumeController;
import android.net.ConnectivityManager;
import android.net.TetheringManager;
import android.nfc.NfcAdapter;
import android.provider.Settings;
import android.telephony.TelephonyManager;
import android.util.Log;
import android.view.Display;

import java.lang.reflect.Method;
import java.util.List;

/**
 * Full privileged AOSP {@code platform_apis} implementation of {@link DIOSPlatformHooks}
 * registered by {@link DIOSSystemUIService} inside {@code /system/priv-app/DIOSBridge/}.
 */
public final class DIOSPlatformController extends DIOSPlatformHooks {
    private static final String TAG = "DIOSPlatformController";

    public static void install() {
        setInstance(new DIOSPlatformController());
        Log.i(TAG, "Installed privileged DIOSPlatformController");
    }

    public static void registerVolumeController(Context ctx, DIOSBridgeHub hub) {
        try {
            AudioManager am = ctx.getSystemService(AudioManager.class);
            if (am == null || hub == null) {
                return;
            }
            am.setVolumeController(new IVolumeController.Stub() {
                @Override
                public void displaySafeVolumeWarning(int flags) {
                    hub.onVolumeButtonChanged();
                }

                @Override
                public void volumeChanged(int streamType, int flags) {
                    if ((flags & AudioManager.FLAG_SHOW_UI) != 0) {
                        hub.onVolumeButtonChanged();
                    }
                }

                @Override
                public void masterMuteChanged(int flags) {
                    if ((flags & AudioManager.FLAG_SHOW_UI) != 0) {
                        hub.onVolumeButtonChanged();
                    }
                }

                @Override
                public void setLayoutDirection(int layoutDirection) {
                }

                @Override
                public void dismiss() {
                }

                @Override
                public void setA11yMode(int mode) {
                }

                @Override
                public void displayCsdWarning(int warning, int displayDurationMs) {
                }
            });
            Log.i(TAG, "Registered IVolumeController for hardware volume keys");
        } catch (Throwable t) {
            Log.w(TAG, "registerVolumeController failed", t);
        }
    }

    public static void unregisterVolumeController(Context ctx) {
        try {
            AudioManager am = ctx.getSystemService(AudioManager.class);
            if (am != null) {
                am.setVolumeController(null);
            }
        } catch (Throwable ignored) {
        }
    }

    @Override
    public float getBrightness(Context ctx) {
        try {
            DisplayManager dm = ctx.getSystemService(DisplayManager.class);
            if (dm != null) {
                float v = dm.getBrightness(Display.DEFAULT_DISPLAY);
                if (!Float.isNaN(v) && v >= 0.0f && v <= 1.0f) {
                    return v;
                }
            }
        } catch (Throwable t) {
            Log.w(TAG, "getBrightness failed", t);
        }
        return -1.0f;
    }

    @Override
    public boolean setTemporaryBrightness(Context ctx, float value) {
        float clamped = Math.max(0.02f, Math.min(1.0f, value));
        try {
            DisplayManager dm = ctx.getSystemService(DisplayManager.class);
            if (dm != null) {
                dm.setTemporaryBrightness(Display.DEFAULT_DISPLAY, clamped);
                return true;
            }
        } catch (Throwable t) {
            Log.d(TAG, "setTemporaryBrightness failed: " + t.getMessage());
        }
        return false;
    }

    @Override
    public boolean setBrightness(Context ctx, float value) {
        float clamped = Math.max(0.02f, Math.min(1.0f, value));
        try {
            int mode = Settings.System.getInt(
                    ctx.getContentResolver(),
                    Settings.System.SCREEN_BRIGHTNESS_MODE,
                    Settings.System.SCREEN_BRIGHTNESS_MODE_MANUAL);
            if (mode == Settings.System.SCREEN_BRIGHTNESS_MODE_AUTOMATIC) {
                Settings.System.putInt(
                        ctx.getContentResolver(),
                        Settings.System.SCREEN_BRIGHTNESS_MODE,
                        Settings.System.SCREEN_BRIGHTNESS_MODE_MANUAL);
            }
        } catch (Throwable t) {
            Log.w(TAG, "setBrightness mode switch failed", t);
        }
        try {
            DisplayManager dm = ctx.getSystemService(DisplayManager.class);
            if (dm != null) {
                dm.setBrightness(Display.DEFAULT_DISPLAY, clamped);
                return true;
            }
        } catch (Throwable t) {
            Log.w(TAG, "DisplayManager.setBrightness failed", t);
        }
        try {
            Settings.System.putInt(
                    ctx.getContentResolver(),
                    Settings.System.SCREEN_BRIGHTNESS,
                    Math.max(5, Math.min(255, Math.round(clamped * 255.0f))));
            return true;
        } catch (Throwable t) {
            Log.w(TAG, "setBrightness settings fallback failed", t);
            return false;
        }
    }

    @Override
    public List<DIOSBridgeProtocol.BtDeviceRecord> getBondedBluetoothDevices(Context ctx) {
        List<DIOSBridgeProtocol.BtDeviceRecord> list = super.getBondedBluetoothDevices(ctx);
        try {
            BluetoothManager bm = ctx.getSystemService(BluetoothManager.class);
            BluetoothAdapter adapter = bm != null ? bm.getAdapter() : BluetoothAdapter.getDefaultAdapter();
            if (adapter != null) {
                for (BluetoothDevice dev : adapter.getBondedDevices()) {
                    try {
                        Method isConnected = BluetoothDevice.class.getMethod("isConnected");
                        Object res = isConnected.invoke(dev);
                        if (res instanceof Boolean b && b) {
                            String addr = dev.getAddress();
                            for (DIOSBridgeProtocol.BtDeviceRecord rec : list) {
                                if (rec.address.equals(addr)) {
                                    rec.connected = true;
                                }
                            }
                        }
                    } catch (Throwable ignored) {
                    }
                }
            }
        } catch (Throwable ignored) {
        }
        return list;
    }

    @Override
    public boolean setMobileDataEnabled(Context ctx, boolean enabled) {
        try {
            TelephonyManager tm = ctx.getSystemService(TelephonyManager.class);
            if (tm != null) {
                tm.setDataEnabledForReason(TelephonyManager.DATA_ENABLED_REASON_USER, enabled);
                return true;
            }
        } catch (Throwable t) {
            Log.w(TAG, "setMobileDataEnabled failed", t);
        }
        return false;
    }

    @Override
    public boolean setAirplaneMode(Context ctx, boolean enabled) {
        try {
            ConnectivityManager cm = ctx.getSystemService(ConnectivityManager.class);
            if (cm != null) {
                cm.setAirplaneMode(enabled);
                return true;
            }
        } catch (Throwable t) {
            Log.w(TAG, "setAirplaneMode failed", t);
        }
        return false;
    }

    @Override
    public boolean setHotspotEnabled(Context ctx, boolean enabled) {
        try {
            TetheringManager tm = ctx.getSystemService(TetheringManager.class);
            if (tm != null) {
                if (enabled) {
                    TetheringManager.TetheringRequest req =
                            new TetheringManager.TetheringRequest.Builder(TetheringManager.TETHERING_WIFI)
                                    .build();
                    tm.startTethering(req, ctx.getMainExecutor(), new TetheringManager.StartTetheringCallback() {
                        @Override
                        public void onTetheringStarted() {
                            Log.i(TAG, "Wi-Fi hotspot started");
                        }

                        @Override
                        public void onTetheringFailed(int error) {
                            Log.w(TAG, "Wi-Fi hotspot failed: " + error);
                        }
                    });
                } else {
                    tm.stopTethering(TetheringManager.TETHERING_WIFI);
                }
                return true;
            }
        } catch (Throwable t) {
            Log.w(TAG, "setHotspotEnabled failed", t);
        }
        return false;
    }

    @Override
    public boolean setNfcEnabled(Context ctx, boolean enabled) {
        try {
            NfcAdapter nfc = NfcAdapter.getDefaultAdapter(ctx);
            if (nfc != null) {
                return enabled ? nfc.enable() : nfc.disable();
            }
        } catch (Throwable t) {
            Log.w(TAG, "setNfcEnabled failed", t);
        }
        return false;
    }

    @Override
    public boolean setSensorPrivacy(Context ctx, boolean isCamera, boolean blocked) {
        try {
            android.hardware.SensorPrivacyManager spm =
                    ctx.getSystemService(android.hardware.SensorPrivacyManager.class);
            if (spm != null) {
                int sensor = isCamera
                        ? android.hardware.SensorPrivacyManager.Sensors.CAMERA
                        : android.hardware.SensorPrivacyManager.Sensors.MICROPHONE;
                spm.setSensorPrivacy(
                        android.hardware.SensorPrivacyManager.Sources.QS_TILE,
                        sensor,
                        blocked);
                return true;
            }
        } catch (Throwable t) {
            Log.w(TAG, "setSensorPrivacy failed (isCamera=" + isCamera + ", blocked=" + blocked + ")", t);
        }
        return false;
    }

    @Override
    public boolean shutdownDevice(Context ctx) {
        try {
            android.os.PowerManager pm = ctx.getSystemService(android.os.PowerManager.class);
            if (pm != null) {
                Method shutdown = pm.getClass().getMethod("shutdown", boolean.class, String.class, boolean.class);
                shutdown.invoke(pm, false, "userrequested", false);
                return true;
            }
        } catch (Throwable t) {
            Log.w(TAG, "shutdownDevice failed", t);
        }
        return false;
    }

    @Override
    public boolean rebootDevice(Context ctx, String reason) {
        try {
            android.os.PowerManager pm = ctx.getSystemService(android.os.PowerManager.class);
            if (pm != null) {
                pm.reboot(reason != null ? reason : "userrequested");
                return true;
            }
        } catch (Throwable t) {
            Log.w(TAG, "rebootDevice failed", t);
        }
        return false;
    }

    @Override
    public boolean requestSystemScreenshot(Context ctx) {
        try {
            Class<?> helperCls = Class.forName("com.android.internal.util.ScreenshotHelper");
            Object helper = helperCls.getConstructor(Context.class).newInstance(ctx);
            android.os.Handler handler = new android.os.Handler(android.os.Looper.getMainLooper());
            Method take = helperCls.getMethod("takeScreenshot", int.class, android.os.Handler.class, java.util.function.Consumer.class);
            take.invoke(helper, 0, handler, null);
            return true;
        } catch (Throwable t) {
            Log.w(TAG, "requestSystemScreenshot failed", t);
        }
        return false;
    }
}
