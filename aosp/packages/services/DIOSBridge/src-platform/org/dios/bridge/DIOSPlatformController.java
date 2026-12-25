package org.dios.bridge;

import android.bluetooth.BluetoothAdapter;
import android.bluetooth.BluetoothDevice;
import android.bluetooth.BluetoothManager;
import android.content.Context;
import android.net.ConnectivityManager;
import android.net.TetheringManager;
import android.nfc.NfcAdapter;
import android.telephony.TelephonyManager;
import android.util.Log;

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
}
