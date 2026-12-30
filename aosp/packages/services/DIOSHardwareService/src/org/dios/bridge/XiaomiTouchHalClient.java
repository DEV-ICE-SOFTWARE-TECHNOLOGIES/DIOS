package org.dios.bridge;

import android.os.IBinder;
import android.os.Parcel;
import android.util.Log;

import java.lang.reflect.Method;

/**
 * Pure-Android Binder client for Xiaomi's stock {@code vendor.xiaomi.hw.touchfeature.ITouchFeature}
 * AIDL HAL (zero vendor JARs, fail-soft on non-Xiaomi devices).
 *
 * <p>Transaction codes verified directly from {@code myron}
 * {@code /vendor/lib64/vendor.xiaomi.hw.touchfeature-V1-ndk.so} disassembly:
 * <ul>
 *   <li>{@code getModeCurValue(int touchId, int mode) -> int}: transaction {@code 1}</li>
 *   <li>{@code setModeValue(int touchId, int mode, int value) -> int}: transaction {@code 9}</li>
 * </ul>
 */
public final class XiaomiTouchHalClient {
    private static final String TAG = "XiaomiTouchHalClient";
    static final String SERVICE_NAME = "vendor.xiaomi.hw.touchfeature.ITouchFeature/default";
    static final String DESCRIPTOR = "vendor.xiaomi.hw.touchfeature.ITouchFeature";

    static final int TRANSACTION_GET_MODE_CUR_VALUE = IBinder.FIRST_CALL_TRANSACTION;
    static final int TRANSACTION_SET_MODE_VALUE = IBinder.FIRST_CALL_TRANSACTION + 8;

    static final int MODE_HTSR = 9;
    static final int MODE_SOFOD = 10;
    static final int MODE_ST2W = 11;
    static final int MODE_DT2W = 14;

    private XiaomiTouchHalClient() {
    }

    /** Maps a DIOS touch feature name to its Xiaomi TouchFeature mode ID, or {@code -1}. */
    public static int modeForFeature(String feature) {
        if (feature == null) {
            return -1;
        }
        return switch (feature) {
            case "dt2w" -> MODE_DT2W;
            case "st2w" -> MODE_ST2W;
            case "sofod" -> MODE_SOFOD;
            case "htsr" -> MODE_HTSR;
            default -> -1;
        };
    }

    private static IBinder getServiceBinder() {
        try {
            Class<?> sm = Class.forName("android.os.ServiceManager");
            Method checkService = sm.getMethod("checkService", String.class);
            Object res = checkService.invoke(null, SERVICE_NAME);
            return (res instanceof IBinder) ? (IBinder) res : null;
        } catch (Throwable t) {
            return null;
        }
    }

    public static boolean isAvailable() {
        return getServiceBinder() != null;
    }

    public static boolean setFeature(String feature, boolean enabled) {
        int mode = modeForFeature(feature);
        if (mode < 0) {
            return false;
        }
        return setModeValue(0, mode, enabled ? 1 : 0);
    }

    public static Integer getFeature(String feature) {
        int mode = modeForFeature(feature);
        if (mode < 0) {
            return null;
        }
        return getModeCurValue(0, mode);
    }

    public static boolean setModeValue(int touchId, int mode, int value) {
        IBinder binder = getServiceBinder();
        if (binder == null) {
            return false;
        }
        Parcel data = Parcel.obtain();
        Parcel reply = Parcel.obtain();
        try {
            data.writeInterfaceToken(DESCRIPTOR);
            data.writeInt(touchId);
            data.writeInt(mode);
            data.writeInt(value);
            boolean ok = binder.transact(TRANSACTION_SET_MODE_VALUE, data, reply, 0);
            if (!ok) {
                return false;
            }
            reply.readException();
            int rc = reply.readInt();
            if (rc != 0) {
                Log.w(TAG, "setModeValue(" + touchId + ", " + mode + ", " + value + ") returned " + rc);
            }
            return rc == 0;
        } catch (Throwable t) {
            Log.w(TAG, "setModeValue failed: " + t.getMessage());
            return false;
        } finally {
            reply.recycle();
            data.recycle();
        }
    }

    public static Integer getModeCurValue(int touchId, int mode) {
        IBinder binder = getServiceBinder();
        if (binder == null) {
            return null;
        }
        Parcel data = Parcel.obtain();
        Parcel reply = Parcel.obtain();
        try {
            data.writeInterfaceToken(DESCRIPTOR);
            data.writeInt(touchId);
            data.writeInt(mode);
            boolean ok = binder.transact(TRANSACTION_GET_MODE_CUR_VALUE, data, reply, 0);
            if (!ok) {
                return null;
            }
            reply.readException();
            return reply.readInt();
        } catch (Throwable t) {
            Log.d(TAG, "getModeCurValue failed: " + t.getMessage());
            return null;
        } finally {
            reply.recycle();
            data.recycle();
        }
    }
}
