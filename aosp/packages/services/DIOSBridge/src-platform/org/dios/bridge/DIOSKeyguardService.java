package org.dios.bridge;

import android.app.Service;
import android.app.admin.DevicePolicyManager;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.hardware.fingerprint.FingerprintManager;
import android.os.Bundle;
import android.os.IBinder;
import android.os.RemoteException;
import android.os.SystemClock;
import android.os.UserHandle;
import android.os.UserManager;
import android.util.Log;

import com.android.internal.policy.IKeyguardDismissCallback;
import com.android.internal.policy.IKeyguardDrawnCallback;
import com.android.internal.policy.IKeyguardExitCallback;
import com.android.internal.policy.IKeyguardService;
import com.android.internal.policy.IKeyguardStateCallback;
import com.android.internal.policy.KeyguardState;
import com.android.internal.widget.LockPatternUtils;
import com.android.internal.widget.LockPatternView;
import com.android.internal.widget.LockscreenCredential;
import com.android.internal.widget.VerifyCredentialResponse;

import java.time.Duration;
import java.util.ArrayList;
import java.util.List;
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
    private volatile boolean dozing = false;
    private volatile int failedAttempts = 0;
    private volatile long localLockoutDeadlineElapsedMs = 0L;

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
            dozing = true;
            if (hub != null) {
                hub.pushStateSync();
            }
        }

        @Override
        public void onDreamingStopped() {
            dozing = false;
            if (hub != null) {
                hub.pushStateSync();
            }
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
    public boolean verifyCredential(String credentialType, String secret) {
        if (!isSecureForCurrentUser()) {
            failedAttempts = 0;
            localLockoutDeadlineElapsedMs = 0L;
            setShowing(false);
            return true;
        }
        if (getRemainingLockoutMs() > 0L) {
            Log.w(TAG, "Credential verification refused: lockout active");
            if (hub != null) {
                hub.pushStateSync();
            }
            return false;
        }
        String safeType = credentialType != null ? credentialType : "Pin";
        String safeSecret = secret != null ? secret : "";
        if (!"None".equals(safeType) && safeSecret.isEmpty()) {
            return false;
        }
        try (LockscreenCredential cred = createCredential(safeType, safeSecret)) {
            if (cred == null) {
                return false;
            }
            VerifyCredentialResponse resp =
                    lockPatternUtils.checkCredential(cred, currentUserId, null);
            if (resp != null && resp.isMatched()) {
                failedAttempts = 0;
                localLockoutDeadlineElapsedMs = 0L;
                setShowing(false);
                return true;
            }
            failedAttempts++;
            if (resp != null) {
                Duration timeout = resp.getTimeout();
                if (timeout != null && !timeout.isZero() && !timeout.isNegative()) {
                    localLockoutDeadlineElapsedMs =
                            SystemClock.elapsedRealtime() + timeout.toMillis();
                }
            }
        } catch (Exception e) {
            Log.w(TAG, "Credential verification failed for type=" + safeType, e);
        }
        if (hub != null) {
            hub.pushStateSync();
        }
        return false;
    }

    @Override
    public boolean requestPinUnlock(String pin) {
        return verifyCredential("Pin", pin);
    }

    @Override
    public boolean requestBiometricUnlock() {
        if (!isStorageUnlocked() || getRemainingLockoutMs() > 0L) {
            return false;
        }
        if (!isSecureForCurrentUser()) {
            setShowing(false);
            return true;
        }
        // Real biometric callbacks (BiometricPrompt/FingerprintManager) must authenticate.
        return false;
    }

    @Override
    public void requestLock() {
        if (keyguardEnabled) {
            setShowing(true);
        }
    }

    @Override
    public boolean dismissKeyguard() {
        if (!isSecureForCurrentUser()) {
            setShowing(false);
            return true;
        }
        return false;
    }

    @Override
    public void notifyKeyguardShown(boolean shown) {
        if (shown) {
            if (keyguardEnabled) {
                setShowing(true);
            }
        } else if (!isSecureForCurrentUser()) {
            setShowing(false);
        }
    }

    @Override
    public void populateKeyguardRecord(DIOSBridgeProtocol.KeyguardRecord out) {
        out.locked = showing;
        out.storageUnlocked = isStorageUnlocked();
        out.credentialType = detectCredentialType();
        out.lockoutUntilMs = getRemainingLockoutMs();
        out.failedAttempts = Math.max(failedAttempts, safeGetFailedAttempts());
        out.biometricAvailable =
                out.storageUnlocked && out.lockoutUntilMs == 0L && hasEnrolledBiometric();
        out.emergencyOnly = !out.storageUnlocked;
        out.dozing = dozing;
    }

    private LockscreenCredential createCredential(String credentialType, String secret) {
        return switch (credentialType) {
            case "Password" -> LockscreenCredential.createPassword(secret);
            case "Pattern" -> {
                List<LockPatternView.Cell> cells = new ArrayList<>(secret.length());
                for (int i = 0; i < secret.length(); i++) {
                    char c = secret.charAt(i);
                    if (c < '1' || c > '9') {
                        yield null;
                    }
                    int idx = c - '1';
                    cells.add(LockPatternView.Cell.of(idx / 3, idx % 3));
                }
                yield cells.size() >= 4 ? LockscreenCredential.createPattern(cells) : null;
            }
            default -> LockscreenCredential.createPin(secret);
        };
    }

    private String detectCredentialType() {
        if (!isSecureForCurrentUser()) {
            return "None";
        }
        try {
            int quality = lockPatternUtils.getKeyguardStoredPasswordQuality(currentUserId);
            if (quality == DevicePolicyManager.PASSWORD_QUALITY_SOMETHING) {
                return "Pattern";
            }
            if (quality == DevicePolicyManager.PASSWORD_QUALITY_NUMERIC
                    || quality == DevicePolicyManager.PASSWORD_QUALITY_NUMERIC_COMPLEX) {
                return "Pin";
            }
            if (quality >= DevicePolicyManager.PASSWORD_QUALITY_ALPHABETIC) {
                return "Password";
            }
        } catch (Exception ignored) {
        }
        return "Pin";
    }

    private long getRemainingLockoutMs() {
        long now = SystemClock.elapsedRealtime();
        long localRemaining = Math.max(0L, localLockoutDeadlineElapsedMs - now);
        long platformRemaining = 0L;
        try {
            if (lockPatternUtils != null) {
                Duration endTime = lockPatternUtils.getLockoutEndTime(currentUserId);
                if (endTime != null && !endTime.isZero() && !endTime.isNegative()) {
                    platformRemaining = Math.max(0L, endTime.toMillis() - now);
                }
            }
        } catch (Exception ignored) {
        }
        return Math.max(localRemaining, platformRemaining);
    }

    private int safeGetFailedAttempts() {
        try {
            return lockPatternUtils != null
                    ? Math.max(0, lockPatternUtils.getCurrentFailedPasswordAttempts(currentUserId))
                    : 0;
        } catch (Exception ignored) {
            return 0;
        }
    }

    private boolean isStorageUnlocked() {
        try {
            UserManager um = getSystemService(UserManager.class);
            return um == null || um.isUserUnlocked(UserHandle.of(currentUserId));
        } catch (Exception ignored) {
            return true;
        }
    }

    @SuppressWarnings("deprecation")
    private boolean hasEnrolledBiometric() {
        try {
            if (!getPackageManager().hasSystemFeature(PackageManager.FEATURE_FINGERPRINT)) {
                return false;
            }
            FingerprintManager fm = getSystemService(FingerprintManager.class);
            return fm != null && fm.isHardwareDetected() && fm.hasEnrolledFingerprints();
        } catch (Exception ignored) {
            return false;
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
