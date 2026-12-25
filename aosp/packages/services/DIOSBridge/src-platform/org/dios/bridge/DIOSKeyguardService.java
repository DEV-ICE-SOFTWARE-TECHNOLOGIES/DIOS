package org.dios.bridge;

import android.app.Service;
import android.content.Intent;
import android.os.Bundle;
import android.os.IBinder;
import android.os.RemoteException;
import android.os.UserHandle;
import android.util.Log;

import com.android.internal.policy.IKeyguardDismissCallback;
import com.android.internal.policy.IKeyguardDrawnCallback;
import com.android.internal.policy.IKeyguardExitCallback;
import com.android.internal.policy.IKeyguardService;
import com.android.internal.policy.IKeyguardStateCallback;
import com.android.internal.policy.KeyguardState;
import com.android.internal.widget.LockPatternUtils;
import com.android.internal.widget.LockscreenCredential;
import com.android.internal.widget.VerifyCredentialResponse;

import java.util.concurrent.CopyOnWriteArrayList;

/**
 * Headless {@link IKeyguardService} implementation bound by {@code system_server}
 * via {@code config_keyguardComponent} so DIOS replaces SystemUI's lockscreen
 * without weakening FBE or LockPatternUtils security.
 */
public final class DIOSKeyguardService extends Service implements DIOSBridgeHub.KeyguardController {
    private static final String TAG = "DIOSKeyguardService";

    private final CopyOnWriteArrayList<IKeyguardStateCallback> stateCallbacks =
            new CopyOnWriteArrayList<>();

    private LockPatternUtils lockPatternUtils;
    private DIOSBridgeHub hub;
    private volatile boolean showing = false;
    private volatile boolean keyguardEnabled = true;
    private volatile int currentUserId = UserHandle.USER_SYSTEM;

    private final IKeyguardService.Stub binder = new IKeyguardService.Stub() {
        @Override
        public void setOccluded(boolean isOccluded) {
            Log.d(TAG, "setOccluded(" + isOccluded + ")");
        }

        @Override
        public void addStateMonitorCallback(IKeyguardStateCallback callback) {
            if (callback == null) {
                return;
            }
            stateCallbacks.addIfAbsent(callback);
            notifyCallback(callback);
        }

        @Override
        public void verifyUnlock(IKeyguardExitCallback callback) {
            boolean unlocked = !showing || !isSecureForCurrentUser();
            if (unlocked) {
                setShowing(false);
            }
            if (callback != null) {
                try {
                    callback.onKeyguardExitResult(unlocked);
                } catch (RemoteException ignored) {
                }
            }
        }

        @Override
        public void dismiss(IKeyguardDismissCallback callback, CharSequence message) {
            if (!isSecureForCurrentUser()) {
                setShowing(false);
                if (callback != null) {
                    try {
                        callback.onDismissSucceeded();
                    } catch (RemoteException ignored) {
                    }
                }
            } else {
                // Keep lockscreen active until valid credential/biometric unlock
                setShowing(true);
                if (callback != null) {
                    try {
                        callback.onDismissCancelled();
                    } catch (RemoteException ignored) {
                    }
                }
            }
        }

        @Override
        public void onDreamingStarted(int reason) {
        }

        @Override
        public void onDreamingStopped() {
        }

        @Override
        public void onStartedGoingToSleep(int pmSleepReason) {
        }

        @Override
        public void onFinishedGoingToSleep(
                int pmSleepReason, boolean powerButtonLaunchGestureTriggered) {
            if (keyguardEnabled && !powerButtonLaunchGestureTriggered) {
                setShowing(true);
            }
        }

        @Override
        public void onStartedWakingUp(
                int pmWakeReason, boolean powerButtonLaunchGestureTriggered) {
        }

        @Override
        public void onFinishedWakingUp() {
        }

        @Override
        public void onScreenTurningOn(int reason, IKeyguardDrawnCallback callback) {
            // Always report drawn promptly so PowerManager/DisplayPowerController never hangs.
            if (callback != null) {
                try {
                    callback.onDrawn();
                } catch (RemoteException ignored) {
                }
            }
        }

        @Override
        public void onScreenTurnedOn() {
        }

        @Override
        public void onScreenTurningOff() {
        }

        @Override
        public void onScreenTurnedOff() {
        }

        @Override
        public void setKeyguardEnabled(boolean enabled) {
            keyguardEnabled = enabled;
            if (!enabled) {
                setShowing(false);
            }
        }

        @Override
        public void onSystemReady() {
            Log.i(TAG, "onSystemReady");
        }

        @Override
        public void doKeyguardTimeout(Bundle options) {
            if (keyguardEnabled) {
                setShowing(true);
            }
        }

        @Override
        public void setCurrentUser(int userId) {
            currentUserId = userId;
            broadcastState();
        }

        @Override
        public void onBootCompleted() {
            Log.i(TAG, "onBootCompleted");
        }

        @Override
        public void startKeyguardExitAnimation(long startTime, long fadeoutDuration) {
            setShowing(false);
        }

        @Override
        public void onShortPowerPressedGoHome() {
        }

        @Override
        public void dismissKeyguardToLaunch(Intent intent) {
            if (!isSecureForCurrentUser()) {
                setShowing(false);
            }
        }

        @Override
        public void onSystemKeyPressed(int keycode) {
        }

        @Override
        public void showDismissibleKeyguard() {
            setShowing(true);
        }

        @Override
        public void restoreKeyguardState(
                KeyguardState state,
                IKeyguardStateCallback stateCallback,
                IKeyguardDrawnCallback drawnCallback,
                boolean timeoutRequested,
                Bundle timeoutOptions) {
            if (state != null) {
                keyguardEnabled = state.enabled;
                currentUserId = state.userId;
            }
            if (stateCallback != null) {
                stateCallbacks.addIfAbsent(stateCallback);
                notifyCallback(stateCallback);
            }
            if (timeoutRequested && keyguardEnabled) {
                setShowing(true);
            }
            if (drawnCallback != null) {
                try {
                    drawnCallback.onDrawn();
                } catch (RemoteException ignored) {
                }
            }
        }
    };

    @Override
    public void onCreate() {
        super.onCreate();
        lockPatternUtils = new LockPatternUtils(this);
        hub = DIOSBridgeHub.getOrCreate(this);
        hub.setKeyguardController(this);
        showing = isSecureForCurrentUser();
        hub.setKeyguardLockedOverride(showing);
        Log.i(TAG, "DIOSKeyguardService created (secure=" + showing + ")");
    }

    @Override
    public void onDestroy() {
        if (hub != null) {
            hub.setKeyguardController(null);
            hub.setKeyguardLockedOverride(null);
        }
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return binder;
    }

    @Override
    public boolean requestPinUnlock(String pin) {
        if (!isSecureForCurrentUser()) {
            setShowing(false);
            return true;
        }
        if (pin == null || pin.isEmpty()) {
            return false;
        }
        try (LockscreenCredential cred = LockscreenCredential.createPin(pin)) {
            VerifyCredentialResponse resp =
                    lockPatternUtils.checkCredential(cred, currentUserId, null);
            if (resp != null && resp.isMatched()) {
                setShowing(false);
                return true;
            }
        } catch (Exception e) {
            Log.w(TAG, "PIN verification failed", e);
        }
        return false;
    }

    @Override
    public boolean requestBiometricUnlock() {
        if (!isSecureForCurrentUser()) {
            setShowing(false);
            return true;
        }
        return false;
    }

    @Override
    public void requestLock() {
        if (keyguardEnabled) {
            setShowing(true);
        }
    }

    private boolean isSecureForCurrentUser() {
        try {
            return lockPatternUtils != null && lockPatternUtils.isSecure(currentUserId);
        } catch (Exception e) {
            return false;
        }
    }

    private void setShowing(boolean nextShowing) {
        if (showing == nextShowing) {
            return;
        }
        showing = nextShowing;
        if (hub != null) {
            hub.setKeyguardLockedOverride(showing);
        }
        broadcastState();
    }

    private void broadcastState() {
        for (IKeyguardStateCallback cb : stateCallbacks) {
            notifyCallback(cb);
        }
    }

    private void notifyCallback(IKeyguardStateCallback cb) {
        try {
            boolean secure = isSecureForCurrentUser();
            cb.onShowingStateChanged(showing, currentUserId);
            cb.onInputRestrictedStateChanged(showing && secure);
            cb.onTrustedChanged(!secure);
            cb.onSimSecureStateChanged(false);
        } catch (RemoteException e) {
            stateCallbacks.remove(cb);
        }
    }
}
