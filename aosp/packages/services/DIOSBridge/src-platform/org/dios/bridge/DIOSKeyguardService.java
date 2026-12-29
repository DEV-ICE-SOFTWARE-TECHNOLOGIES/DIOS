package org.dios.bridge;

import android.app.ActivityTaskManager;
import android.app.Service;
import android.app.admin.DevicePolicyManager;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.hardware.biometrics.SensorLocationInternal;
import android.hardware.fingerprint.FingerprintManager;
import android.hardware.fingerprint.FingerprintSensorPropertiesInternal;
import android.hardware.fingerprint.IUdfpsOverlayController;
import android.hardware.fingerprint.IUdfpsOverlayControllerCallback;
import android.os.Binder;
import android.os.Bundle;
import android.os.CancellationSignal;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.PowerManager;
import android.os.RemoteException;
import android.os.ServiceManager;
import android.os.SystemClock;
import android.os.UserHandle;
import android.os.UserManager;
import android.provider.Settings;
import android.util.DisplayMetrics;
import android.util.Log;

import com.android.internal.policy.IKeyguardDismissCallback;
import com.android.internal.policy.IKeyguardDrawnCallback;
import com.android.internal.policy.IKeyguardExitCallback;
import com.android.internal.policy.IKeyguardService;
import com.android.internal.policy.IKeyguardStateCallback;
import com.android.internal.policy.KeyguardState;
import com.android.internal.statusbar.IStatusBarService;
import com.android.internal.widget.LockPatternUtils;
import com.android.internal.widget.LockPatternView;
import com.android.internal.widget.LockscreenCredential;
import com.android.internal.widget.VerifyCredentialResponse;

import java.time.Duration;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/**
 * Headless {@link IKeyguardService} implementation bound by {@code system_server}
 * via {@code config_keyguardComponent} so DIOS replaces SystemUI's lockscreen
 * without weakening FBE, WindowManager keyguard state, or LockPatternUtils security.
 */
public final class DIOSKeyguardService extends Service implements DIOSBridgeHub.KeyguardController {
    private static final String TAG = "DIOSKeyguardService";
    private static final int DISABLE_HOME = 0x00200000;
    private static final int DISABLE_RECENT = 0x01000000;

    private final CopyOnWriteArrayList<IKeyguardStateCallback> stateCallbacks =
            new CopyOnWriteArrayList<>();
    private final IBinder statusBarToken = new Binder();
    private final ExecutorService hwExecutor = Executors.newSingleThreadExecutor();
    private final Handler mainHandler = new Handler(Looper.getMainLooper());

    private LockPatternUtils lockPatternUtils;
    private DIOSBridgeHub hub;
    private volatile boolean showing = false;
    private volatile boolean occluded = false;
    private volatile boolean authenticatedForExit = false;
    private volatile boolean keyguardEnabled = true;
    private volatile int currentUserId = UserHandle.USER_SYSTEM;
    private volatile boolean dozing = false;
    private volatile int failedAttempts = 0;
    private volatile long localLockoutDeadlineElapsedMs = 0L;

    private volatile IKeyguardDismissCallback pendingDismissCallback;
    private volatile IKeyguardExitCallback pendingExitCallback;

    // Fail-soft UDFPS sensor metadata & active controller state
    private volatile int udfpsCenterXBp = 0;
    private volatile int udfpsCenterYBp = 0;
    private volatile int udfpsRadiusX100Dp = 0;
    private volatile boolean udfpsUltrasonic = false;
    private volatile int udfpsSensorId = -1;
    private volatile long udfpsRequestId = 0L;
    private CancellationSignal fpCancelSignal;

    private final IKeyguardService.Stub binder = new IKeyguardService.Stub() {
        @Override
        public void setOccluded(boolean isOccluded) {
            if (occluded == isOccluded) {
                return;
            }
            occluded = isOccluded;
            Log.d(TAG, "setOccluded(" + isOccluded + ")");
            applyStatusBarDisableFlags(showing && !occluded);
            syncWindowManagerVisibility();
            if (hub != null) {
                hub.pushStateSync();
            }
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
                authenticatedForExit = true;
                setShowing(false);
                if (callback != null) {
                    try {
                        callback.onKeyguardExitResult(true);
                    } catch (RemoteException ignored) {
                    }
                }
            } else {
                pendingExitCallback = callback;
                setShowing(true);
            }
        }

        @Override
        public void dismiss(IKeyguardDismissCallback callback, CharSequence message) {
            if (!isSecureForCurrentUser()) {
                authenticatedForExit = true;
                setShowing(false);
                if (callback != null) {
                    try {
                        callback.onDismissSucceeded();
                    } catch (RemoteException ignored) {
                    }
                }
            } else {
                pendingDismissCallback = callback;
                setShowing(true);
            }
        }

        @Override
        public void onDreamingStarted(int reason) {
            dozing = true;
            syncWindowManagerVisibility();
            syncSofod(showing && isScreenOffUdfpsEnabled());
            if (hub != null) {
                hub.pushStateSync();
            }
        }

        @Override
        public void onDreamingStopped() {
            dozing = false;
            syncWindowManagerVisibility();
            if (hub != null) {
                hub.pushStateSync();
            }
        }

        @Override
        public void onStartedGoingToSleep(int pmSleepReason) {
            cancelPendingCallbacks();
        }

        @Override
        public void onFinishedGoingToSleep(
                int pmSleepReason, boolean powerButtonLaunchGestureTriggered) {
            boolean instantLock = safePowerButtonInstantlyLocks()
                    || pmSleepReason == PowerManager.GO_TO_SLEEP_REASON_POWER_BUTTON;
            if (keyguardEnabled && !powerButtonLaunchGestureTriggered && instantLock) {
                setShowing(true);
            }
            if (showing) {
                syncSofod(isScreenOffUdfpsEnabled());
            }
        }

        @Override
        public void onStartedWakingUp(
                int pmWakeReason, boolean powerButtonLaunchGestureTriggered) {
            dozing = false;
            syncWindowManagerVisibility();
            if (showing) {
                startFingerprintListening();
                syncSofod(false);
            }
            if (hub != null) {
                hub.pushStateSync();
            }
        }

        @Override
        public void onFinishedWakingUp() {
            dozing = false;
            if (showing) {
                startFingerprintListening();
            }
        }

        @Override
        public void onScreenTurningOn(int reason, IKeyguardDrawnCallback callback) {
            if (hub != null) {
                hub.notifyFrameWakeup();
            }
            // Report drawn promptly on next handler tick so DisplayPowerController never hangs.
            if (callback != null) {
                mainHandler.post(() -> {
                    try {
                        callback.onDrawn();
                    } catch (RemoteException ignored) {
                    }
                });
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
            if (showing) {
                syncSofod(isScreenOffUdfpsEnabled());
            }
        }

        @Override
        public void setKeyguardEnabled(boolean enabled) {
            keyguardEnabled = enabled;
            // AOSP contract: disabling keyguard has no effect if user has a secure credential.
            if (!enabled && !isSecureForCurrentUser()) {
                authenticatedForExit = true;
                setShowing(false);
            }
        }

        @Override
        public void onSystemReady() {
            Log.i(TAG, "onSystemReady");
            probeUdfpsSensor();
            registerUdfpsController();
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
            probeUdfpsSensor();
        }

        @Override
        public void startKeyguardExitAnimation(long startTime, long fadeoutDuration) {
            if (!isSecureForCurrentUser() || authenticatedForExit) {
                setShowing(false);
            } else {
                Log.w(TAG, "Refused startKeyguardExitAnimation while secure and unauthenticated");
            }
        }

        @Override
        public void onShortPowerPressedGoHome() {
        }

        @Override
        public void dismissKeyguardToLaunch(Intent intent) {
            if (!isSecureForCurrentUser()) {
                authenticatedForExit = true;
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
                occluded = state.occluded;
                dozing = state.dreaming;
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
        authenticatedForExit = !showing;
        hub.setKeyguardLockedOverride(showing);
        probeUdfpsSensor();
        registerUdfpsController();
        applyStatusBarDisableFlags(showing && !occluded);
        syncWindowManagerVisibility();
        if (showing) {
            startFingerprintListening();
        }
        Log.i(TAG, "DIOSKeyguardService created (secure=" + showing + ")");
    }

    @Override
    public void onDestroy() {
        stopFingerprintListening();
        cancelPendingCallbacks();
        applyStatusBarDisableFlags(false);
        syncSofod(false);
        hwExecutor.shutdownNow();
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
            authenticatedForExit = true;
            setShowing(false);
            if (hub != null) {
                hub.pushCredentialResult(true, 0L, 0);
            }
            return true;
        }
        long remaining = getRemainingLockoutMs();
        if (remaining > 0L) {
            Log.w(TAG, "Credential verification refused: lockout active");
            if (hub != null) {
                hub.pushCredentialResult(false, remaining, Math.max(failedAttempts, safeGetFailedAttempts()));
                hub.pushStateSync();
            }
            return false;
        }
        String safeType = credentialType != null ? credentialType : "Pin";
        String safeSecret = secret != null ? secret : "";
        if (!"None".equals(safeType) && safeSecret.isEmpty()) {
            if (hub != null) {
                hub.pushCredentialResult(false, 0L, Math.max(failedAttempts, safeGetFailedAttempts()));
            }
            return false;
        }
        try (LockscreenCredential cred = createCredential(safeType, safeSecret)) {
            if (cred == null) {
                if (hub != null) {
                    hub.pushCredentialResult(false, 0L, Math.max(failedAttempts, safeGetFailedAttempts()));
                }
                return false;
            }
            VerifyCredentialResponse resp =
                    lockPatternUtils.checkCredential(cred, currentUserId, null);
            if (resp != null && resp.isMatched()) {
                failedAttempts = 0;
                localLockoutDeadlineElapsedMs = 0L;
                authenticatedForExit = true;
                try {
                    lockPatternUtils.reportSuccessfulPasswordAttempt(currentUserId);
                } catch (Throwable ignored) {
                }
                setShowing(false);
                if (hub != null) {
                    hub.pushCredentialResult(true, 0L, 0);
                }
                return true;
            }
            failedAttempts++;
            try {
                lockPatternUtils.reportFailedPasswordAttempt(currentUserId);
            } catch (Throwable ignored) {
            }
            if (resp != null) {
                Duration timeout = resp.getTimeout();
                if (timeout != null && !timeout.isZero() && !timeout.isNegative()) {
                    localLockoutDeadlineElapsedMs =
                            SystemClock.elapsedRealtime() + timeout.toMillis();
                    try {
                        lockPatternUtils.reportPasswordLockout(timeout, currentUserId);
                    } catch (Throwable ignored) {
                    }
                }
            }
        } catch (Exception e) {
            Log.w(TAG, "Credential verification failed for type=" + safeType, e);
        }
        int totalAttempts = Math.max(failedAttempts, safeGetFailedAttempts());
        long lockoutLeft = getRemainingLockoutMs();
        if (hub != null) {
            hub.pushCredentialResult(false, lockoutLeft, totalAttempts);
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
            if (hub != null) {
                hub.pushCredentialResult(
                        false, getRemainingLockoutMs(), Math.max(failedAttempts, safeGetFailedAttempts()));
            }
            return false;
        }
        if (!isSecureForCurrentUser()) {
            authenticatedForExit = true;
            setShowing(false);
            if (hub != null) {
                hub.pushCredentialResult(true, 0L, 0);
            }
            return true;
        }
        startFingerprintListening();
        return false;
    }

    @Override
    public void requestLock() {
        if (keyguardEnabled) {
            authenticatedForExit = false;
            setShowing(true);
        }
    }

    @Override
    public boolean dismissKeyguard() {
        if (!isSecureForCurrentUser()) {
            authenticatedForExit = true;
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
            authenticatedForExit = true;
            setShowing(false);
        }
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onUdfpsPointerDown() {
        if (udfpsSensorId < 0 || udfpsRequestId == 0L) {
            return;
        }
        try {
            FingerprintManager fm = getSystemService(FingerprintManager.class);
            if (fm != null) {
                DisplayMetrics dm = getResources().getDisplayMetrics();
                int x = Math.round((udfpsCenterXBp / 10000f) * dm.widthPixels);
                int y = Math.round((udfpsCenterYBp / 10000f) * dm.heightPixels);
                fm.onPointerDown(udfpsRequestId, udfpsSensorId, x, y, 10f, 10f);
                if (!udfpsUltrasonic) {
                    fm.onUdfpsUiEvent(FingerprintManager.UDFPS_UI_READY, udfpsRequestId, udfpsSensorId);
                }
            }
        } catch (Throwable t) {
            Log.d(TAG, "onUdfpsPointerDown skipped: " + t.getMessage());
        }
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onUdfpsPointerUp() {
        if (udfpsSensorId < 0 || udfpsRequestId == 0L) {
            return;
        }
        try {
            FingerprintManager fm = getSystemService(FingerprintManager.class);
            if (fm != null) {
                fm.onPointerUp(udfpsRequestId, udfpsSensorId);
            }
        } catch (Throwable t) {
            Log.d(TAG, "onUdfpsPointerUp skipped: " + t.getMessage());
        }
    }

    @Override
    @SuppressWarnings("deprecation")
    public void wakeFromAod() {
        dozing = false;
        syncWindowManagerVisibility();
        try {
            PowerManager pm = getSystemService(PowerManager.class);
            if (pm != null) {
                pm.wakeUp(SystemClock.uptimeMillis(), PowerManager.WAKE_REASON_TAP, "dios:aod_wake");
            }
        } catch (Throwable t) {
            Log.d(TAG, "wakeFromAod PowerManager.wakeUp skipped: " + t.getMessage());
        }
        if (hub != null) {
            hub.pushStateSync();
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
        out.occluded = occluded;
        out.udfpsCenterXBp = udfpsCenterXBp;
        out.udfpsCenterYBp = udfpsCenterYBp;
        out.udfpsRadiusX100Dp = udfpsRadiusX100Dp;
        out.udfpsUltrasonic = udfpsUltrasonic;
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
            int type = lockPatternUtils.getCredentialTypeForUser(currentUserId);
            return switch (type) {
                case LockPatternUtils.CREDENTIAL_TYPE_NONE -> "None";
                case LockPatternUtils.CREDENTIAL_TYPE_PATTERN -> "Pattern";
                case LockPatternUtils.CREDENTIAL_TYPE_PASSWORD -> "Password";
                case LockPatternUtils.CREDENTIAL_TYPE_PIN -> "Pin";
                default -> "Pin";
            };
        } catch (Exception ignored) {
        }
        return "Pin";
    }

    private boolean safePowerButtonInstantlyLocks() {
        try {
            return lockPatternUtils == null
                    || lockPatternUtils.getPowerButtonInstantlyLocks(currentUserId);
        } catch (Throwable ignored) {
            return true;
        }
    }

    private boolean isScreenOffUdfpsEnabled() {
        try {
            return hasEnrolledBiometric()
                    && Settings.Secure.getIntForUser(
                            getContentResolver(),
                            "screen_off_udfps_enabled",
                            1,
                            currentUserId) != 0;
        } catch (Throwable ignored) {
            return false;
        }
    }

    private void syncSofod(boolean enable) {
        if (!hasEnrolledBiometric() && enable) {
            return;
        }
        hwExecutor.execute(() -> {
            try {
                if (!XiaomiTouchHalClient.setFeature("sofod", enable)) {
                    AuradClient.setTouchFeature("sofod", enable);
                }
            } catch (Throwable ignored) {
            }
        });
    }

    @SuppressWarnings("deprecation")
    private void probeUdfpsSensor() {
        try {
            if (!getPackageManager().hasSystemFeature(PackageManager.FEATURE_FINGERPRINT)) {
                return;
            }
            FingerprintManager fm = getSystemService(FingerprintManager.class);
            if (fm == null) {
                return;
            }
            List<FingerprintSensorPropertiesInternal> sensors = fm.getSensorPropertiesInternal();
            if (sensors == null) {
                return;
            }
            DisplayMetrics dm = getResources().getDisplayMetrics();
            int w = Math.max(1, dm.widthPixels);
            int h = Math.max(1, dm.heightPixels);
            float density = Math.max(1f, dm.density);
            for (FingerprintSensorPropertiesInternal s : sensors) {
                if (s != null && s.isAnyUdfpsType()) {
                    SensorLocationInternal loc = s.getLocation();
                    if (loc != null && loc.sensorRadius > 0) {
                        udfpsSensorId = s.sensorId;
                        udfpsUltrasonic = s.isUltrasonicUdfps();
                        udfpsCenterXBp = Math.max(1, Math.min(10000, Math.round(loc.sensorLocationX * 10000f / w)));
                        udfpsCenterYBp = Math.max(1, Math.min(10000, Math.round(loc.sensorLocationY * 10000f / h)));
                        udfpsRadiusX100Dp = Math.max(1, Math.round((loc.sensorRadius / density) * 100f));
                        Log.i(TAG, "UDFPS sensor detected: id=" + udfpsSensorId
                                + " ultrasonic=" + udfpsUltrasonic
                                + " xBp=" + udfpsCenterXBp + " yBp=" + udfpsCenterYBp);
                        return;
                    }
                }
            }
        } catch (Throwable t) {
            Log.d(TAG, "probeUdfpsSensor skipped (fail-soft): " + t.getMessage());
        }
    }

    @SuppressWarnings("deprecation")
    private void registerUdfpsController() {
        try {
            if (!getPackageManager().hasSystemFeature(PackageManager.FEATURE_FINGERPRINT)) {
                return;
            }
            FingerprintManager fm = getSystemService(FingerprintManager.class);
            if (fm == null) {
                return;
            }
            fm.setUdfpsOverlayController(new IUdfpsOverlayController.Stub() {
                @Override
                public void showUdfpsOverlay(
                        long requestId, int sensorId, int reason, IUdfpsOverlayControllerCallback callback) {
                    udfpsRequestId = requestId;
                    udfpsSensorId = sensorId;
                    if (hub != null) {
                        hub.notifyFrameWakeup();
                    }
                }

                @Override
                public void hideUdfpsOverlay(int sensorId) {
                    if (udfpsSensorId == sensorId) {
                        udfpsRequestId = 0L;
                    }
                }

                @Override
                public void onAcquired(int sensorId, int acquiredInfo) {
                }

                @Override
                public void onEnrollmentProgress(int sensorId, int remaining) {
                }

                @Override
                public void onEnrollmentHelp(int sensorId) {
                }

                @Override
                public void setDebugMessage(int sensorId, String message) {
                }
            });
        } catch (Throwable t) {
            Log.d(TAG, "registerUdfpsController skipped (fail-soft): " + t.getMessage());
        }
    }

    @SuppressWarnings("deprecation")
    private synchronized void startFingerprintListening() {
        if (fpCancelSignal != null || !showing || !isStorageUnlocked()
                || getRemainingLockoutMs() > 0L || !hasEnrolledBiometric()) {
            return;
        }
        try {
            FingerprintManager fm = getSystemService(FingerprintManager.class);
            if (fm == null) {
                return;
            }
            CancellationSignal sig = new CancellationSignal();
            fpCancelSignal = sig;
            fm.authenticate(null, sig, 0, new FingerprintManager.AuthenticationCallback() {
                @Override
                public void onAuthenticationSucceeded(FingerprintManager.AuthenticationResult result) {
                    synchronized (DIOSKeyguardService.this) {
                        fpCancelSignal = null;
                    }
                    failedAttempts = 0;
                    localLockoutDeadlineElapsedMs = 0L;
                    authenticatedForExit = true;
                    setShowing(false);
                    if (hub != null) {
                        hub.pushCredentialResult(true, 0L, 0);
                    }
                }

                @Override
                public void onAuthenticationFailed() {
                    if (hub != null) {
                        hub.pushCredentialResult(
                                false, getRemainingLockoutMs(), Math.max(failedAttempts, safeGetFailedAttempts()));
                    }
                }

                @Override
                public void onAuthenticationError(int errorCode, CharSequence errString) {
                    synchronized (DIOSKeyguardService.this) {
                        fpCancelSignal = null;
                    }
                    if (errorCode != FingerprintManager.FINGERPRINT_ERROR_CANCELED && hub != null) {
                        hub.pushCredentialResult(
                                false, getRemainingLockoutMs(), Math.max(failedAttempts, safeGetFailedAttempts()));
                    }
                }
            }, mainHandler);
        } catch (Throwable t) {
            fpCancelSignal = null;
            Log.d(TAG, "startFingerprintListening skipped (fail-soft): " + t.getMessage());
        }
    }

    private synchronized void stopFingerprintListening() {
        if (fpCancelSignal != null) {
            try {
                fpCancelSignal.cancel();
            } catch (Throwable ignored) {
            }
            fpCancelSignal = null;
        }
    }

    private void syncWindowManagerVisibility() {
        try {
            ActivityTaskManager.getService().setLockScreenShown(showing, dozing);
        } catch (Throwable t) {
            Log.d(TAG, "setLockScreenShown skipped: " + t.getMessage());
        }
    }

    private void applyStatusBarDisableFlags(boolean disableHomeRecents) {
        try {
            IBinder sb = ServiceManager.getService("statusbar");
            if (sb == null) {
                return;
            }
            IStatusBarService svc = IStatusBarService.Stub.asInterface(sb);
            int flags = disableHomeRecents ? (DISABLE_HOME | DISABLE_RECENT) : 0;
            svc.disableForUser(flags, statusBarToken, getPackageName(), currentUserId);
        } catch (Throwable t) {
            Log.d(TAG, "disableForUser skipped: " + t.getMessage());
        }
    }

    private void resolvePendingCallbacks(boolean unlocked) {
        IKeyguardDismissCallback dismissCb = pendingDismissCallback;
        pendingDismissCallback = null;
        if (dismissCb != null) {
            try {
                if (unlocked) {
                    dismissCb.onDismissSucceeded();
                } else {
                    dismissCb.onDismissCancelled();
                }
            } catch (RemoteException ignored) {
            }
        }
        IKeyguardExitCallback exitCb = pendingExitCallback;
        pendingExitCallback = null;
        if (exitCb != null) {
            try {
                exitCb.onKeyguardExitResult(unlocked);
            } catch (RemoteException ignored) {
            }
        }
    }

    private void cancelPendingCallbacks() {
        resolvePendingCallbacks(false);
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
        applyStatusBarDisableFlags(showing && !occluded);
        syncWindowManagerVisibility();
        if (showing) {
            try {
                DevicePolicyManager dpm = lockPatternUtils.getDevicePolicyManager();
                if (dpm != null) {
                    dpm.reportKeyguardSecured(currentUserId);
                }
            } catch (Throwable ignored) {
            }
            startFingerprintListening();
        } else {
            stopFingerprintListening();
            syncSofod(false);
            try {
                ActivityTaskManager.getService().keyguardGoingAway(0);
            } catch (Throwable ignored) {
            }
            try {
                lockPatternUtils.userPresent(currentUserId);
            } catch (Throwable ignored) {
            }
            try {
                Intent userPresent = new Intent(Intent.ACTION_USER_PRESENT);
                userPresent.addFlags(Intent.FLAG_RECEIVER_REPLACE_PENDING
                        | Intent.FLAG_RECEIVER_REGISTERED_ONLY_BEFORE_BOOT);
                sendBroadcastAsUser(userPresent, UserHandle.of(currentUserId));
            } catch (Throwable ignored) {
            }
            resolvePendingCallbacks(true);
        }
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
            cb.onTrustedChanged(false);
            cb.onSimSecureStateChanged(false);
        } catch (RemoteException e) {
            stateCallbacks.remove(cb);
        }
    }
}
