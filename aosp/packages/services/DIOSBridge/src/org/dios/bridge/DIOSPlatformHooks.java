package org.dios.bridge;

import android.bluetooth.BluetoothAdapter;
import android.bluetooth.BluetoothDevice;
import android.bluetooth.BluetoothManager;
import android.content.Context;
import android.hardware.display.DisplayManager;
import android.net.wifi.ScanResult;
import android.net.wifi.WifiConfiguration;
import android.net.wifi.WifiInfo;
import android.net.wifi.WifiManager;
import android.provider.Settings;
import android.util.Log;
import android.view.Display;

import java.util.ArrayList;
import java.util.List;
import java.util.Set;

/**
 * Platform control hooks with SDK-safe defaults in {@code src/} and full
 * privileged AOSP {@code platform_apis} overrides in {@code src-platform/}.
 */
public class DIOSPlatformHooks {
    private static final String TAG = "DIOSPlatformHooks";
    private static volatile DIOSPlatformHooks instance = new DIOSPlatformHooks();

    public static void setInstance(DIOSPlatformHooks hooks) {
        if (hooks != null) {
            instance = hooks;
        }
    }

    public static DIOSPlatformHooks get() {
        return instance;
    }

    @SuppressWarnings("deprecation")
    public boolean setWifiEnabled(Context ctx, boolean enabled) {
        try {
            WifiManager wm = ctx.getSystemService(WifiManager.class);
            return wm != null && wm.setWifiEnabled(enabled);
        } catch (Throwable t) {
            Log.w(TAG, "setWifiEnabled failed", t);
            return false;
        }
    }

    @SuppressWarnings("deprecation")
    public boolean scanWifi(Context ctx) {
        try {
            WifiManager wm = ctx.getSystemService(WifiManager.class);
            return wm != null && wm.startScan();
        } catch (Throwable t) {
            Log.w(TAG, "scanWifi failed", t);
            return false;
        }
    }

    @SuppressWarnings("deprecation")
    public List<DIOSBridgeProtocol.WifiNetworkRecord> getWifiNetworks(Context ctx) {
        List<DIOSBridgeProtocol.WifiNetworkRecord> out = new ArrayList<>();
        try {
            WifiManager wm = ctx.getSystemService(WifiManager.class);
            if (wm == null) {
                return out;
            }
            String activeSsid = null;
            WifiInfo info = wm.getConnectionInfo();
            if (info != null && info.getSSID() != null) {
                activeSsid = info.getSSID().replace("\"", "");
            }
            List<ScanResult> results = wm.getScanResults();
            if (results != null) {
                for (ScanResult sr : results) {
                    String ssid = sr.SSID;
                    if (ssid == null || ssid.isEmpty()) {
                        continue;
                    }
                    boolean dup = false;
                    for (DIOSBridgeProtocol.WifiNetworkRecord existing : out) {
                        if (existing.ssid.equals(ssid)) {
                            dup = true;
                            break;
                        }
                    }
                    if (dup) {
                        continue;
                    }
                    DIOSBridgeProtocol.WifiNetworkRecord rec = new DIOSBridgeProtocol.WifiNetworkRecord();
                    rec.ssid = ssid;
                    rec.rssi = sr.level;
                    rec.secured = sr.capabilities != null
                            && (sr.capabilities.contains("WPA") || sr.capabilities.contains("WEP")
                                    || sr.capabilities.contains("SAE"));
                    rec.connected = ssid.equals(activeSsid);
                    out.add(rec);
                    if (out.size() >= 12) {
                        break;
                    }
                }
            }
        } catch (Throwable ignored) {
        }
        return out;
    }

    @SuppressWarnings("deprecation")
    public boolean connectWifi(Context ctx, String ssid, String password) {
        try {
            WifiManager wm = ctx.getSystemService(WifiManager.class);
            if (wm == null || ssid == null || ssid.isEmpty()) {
                return false;
            }
            if (!wm.isWifiEnabled()) {
                wm.setWifiEnabled(true);
            }
            List<WifiConfiguration> configured = wm.getConfiguredNetworks();
            if (configured != null) {
                String quoted = "\"" + ssid + "\"";
                for (WifiConfiguration cfg : configured) {
                    if (quoted.equals(cfg.SSID) || ssid.equals(cfg.SSID)) {
                        wm.disconnect();
                        wm.enableNetwork(cfg.networkId, true);
                        return wm.reconnect();
                    }
                }
            }
            WifiConfiguration cfg = new WifiConfiguration();
            cfg.SSID = "\"" + ssid + "\"";
            if (password == null || password.isEmpty()) {
                cfg.allowedKeyManagement.set(WifiConfiguration.KeyMgmt.NONE);
            } else {
                cfg.preSharedKey = "\"" + password + "\"";
            }
            int netId = wm.addNetwork(cfg);
            if (netId >= 0) {
                wm.disconnect();
                wm.enableNetwork(netId, true);
                return wm.reconnect();
            }
        } catch (Throwable t) {
            Log.w(TAG, "connectWifi failed", t);
        }
        return false;
    }

    @SuppressWarnings("deprecation")
    public boolean setBluetoothEnabled(Context ctx, boolean enabled) {
        try {
            BluetoothManager bm = ctx.getSystemService(BluetoothManager.class);
            BluetoothAdapter adapter = bm != null ? bm.getAdapter() : BluetoothAdapter.getDefaultAdapter();
            if (adapter != null) {
                return enabled ? adapter.enable() : adapter.disable();
            }
        } catch (Throwable t) {
            Log.w(TAG, "setBluetoothEnabled failed", t);
        }
        return false;
    }

    public List<DIOSBridgeProtocol.BtDeviceRecord> getBondedBluetoothDevices(Context ctx) {
        List<DIOSBridgeProtocol.BtDeviceRecord> out = new ArrayList<>();
        try {
            BluetoothManager bm = ctx.getSystemService(BluetoothManager.class);
            BluetoothAdapter adapter = bm != null ? bm.getAdapter() : BluetoothAdapter.getDefaultAdapter();
            if (adapter == null) {
                return out;
            }
            Set<BluetoothDevice> bonded = adapter.getBondedDevices();
            if (bonded != null) {
                for (BluetoothDevice dev : bonded) {
                    DIOSBridgeProtocol.BtDeviceRecord rec = new DIOSBridgeProtocol.BtDeviceRecord();
                    String name = dev.getName();
                    rec.name = (name != null && !name.isEmpty()) ? name : dev.getAddress();
                    rec.address = dev.getAddress() != null ? dev.getAddress() : "";
                    rec.connected = false;
                    out.add(rec);
                    if (out.size() >= 10) {
                        break;
                    }
                }
            }
        } catch (Throwable ignored) {
        }
        return out;
    }

    public boolean setMobileDataEnabled(Context ctx, boolean enabled) {
        return false;
    }

    public boolean setAirplaneMode(Context ctx, boolean enabled) {
        return false;
    }

    public boolean setHotspotEnabled(Context ctx, boolean enabled) {
        return false;
    }

    public boolean setNfcEnabled(Context ctx, boolean enabled) {
        return false;
    }

    public boolean setSensorPrivacy(Context ctx, boolean isCamera, boolean blocked) {
        return false;
    }

    public float getBrightness(Context ctx) {
        try {
            DisplayManager dm = ctx.getSystemService(DisplayManager.class);
            if (dm != null) {
                Object res = DisplayManager.class
                        .getMethod("getBrightness", int.class)
                        .invoke(dm, Display.DEFAULT_DISPLAY);
                if (res instanceof Float f && !Float.isNaN(f) && f >= 0.0f && f <= 1.0f) {
                    return f;
                }
            }
        } catch (Throwable ignored) {
        }
        return -1.0f;
    }

    public boolean setTemporaryBrightness(Context ctx, float value) {
        try {
            DisplayManager dm = ctx.getSystemService(DisplayManager.class);
            if (dm != null) {
                DisplayManager.class
                        .getMethod("setTemporaryBrightness", int.class, float.class)
                        .invoke(dm, Display.DEFAULT_DISPLAY, Math.max(0.02f, Math.min(1.0f, value)));
                return true;
            }
        } catch (Throwable ignored) {
        }
        return false;
    }

    public boolean setBrightness(Context ctx, float value) {
        try {
            int raw = Math.max(8, Math.min(255, Math.round(value * 255.0f)));
            Settings.System.putInt(
                    ctx.getContentResolver(),
                    Settings.System.SCREEN_BRIGHTNESS_MODE,
                    Settings.System.SCREEN_BRIGHTNESS_MODE_MANUAL);
            Settings.System.putInt(
                    ctx.getContentResolver(),
                    Settings.System.SCREEN_BRIGHTNESS,
                    raw);
            DisplayManager dm = ctx.getSystemService(DisplayManager.class);
            if (dm != null) {
                try {
                    DisplayManager.class
                            .getMethod("setBrightness", int.class, float.class)
                            .invoke(dm, Display.DEFAULT_DISPLAY, Math.max(0.02f, Math.min(1.0f, value)));
                } catch (Throwable ignored) {
                }
            }
            return true;
        } catch (Throwable t) {
            Log.w(TAG, "setBrightness failed", t);
            return false;
        }
    }

    public boolean setAutoRotate(Context ctx, boolean enabled) {
        try {
            return Settings.System.putInt(
                    ctx.getContentResolver(),
                    Settings.System.ACCELEROMETER_ROTATION,
                    enabled ? 1 : 0);
        } catch (Throwable t) {
            Log.w(TAG, "setAutoRotate failed", t);
            return false;
        }
    }

    public boolean setScreenTimeout(Context ctx, int seconds) {
        try {
            int ms = Math.max(15, Math.min(600, seconds)) * 1000;
            return Settings.System.putInt(
                    ctx.getContentResolver(),
                    Settings.System.SCREEN_OFF_TIMEOUT,
                    ms);
        } catch (Throwable t) {
            Log.w(TAG, "setScreenTimeout failed", t);
            return false;
        }
    }

    public boolean setRefreshRate(Context ctx, int hz) {
        try {
            float f = Math.max(60.0f, Math.min(240.0f, (float) hz));
            Settings.System.putFloat(ctx.getContentResolver(), "peak_refresh_rate", f);
            Settings.System.putFloat(ctx.getContentResolver(), "min_refresh_rate", 60.0f);
            return true;
        } catch (Throwable t) {
            Log.w(TAG, "setRefreshRate failed", t);
            return false;
        }
    }

    public boolean shutdownDevice(Context ctx) {
        return false;
    }

    public boolean rebootDevice(Context ctx, String reason) {
        return false;
    }

    public boolean requestSystemScreenshot(Context ctx) {
        return false;
    }
}
