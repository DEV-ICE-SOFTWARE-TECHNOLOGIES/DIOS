package org.dios.bridge;

import android.content.Context;
import android.util.Log;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;

/**
 * Central coordinator wiring {@link DIOSStateCollector}, {@link DIOSCommandExecutor},
 * {@link DIOSBridgeServer}, and bound Android system services.
 */
public final class DIOSBridgeHub implements DIOSBridgeServer.Listener {
    private static final String TAG = "DIOSBridgeHub";
    private static volatile DIOSBridgeHub instance;

    public interface KeyguardController {
        boolean verifyCredential(String credentialType, String secret);

        boolean requestPinUnlock(String pin);

        boolean requestBiometricUnlock();

        void requestLock();

        boolean dismissKeyguard();

        void notifyKeyguardShown(boolean shown);

        void populateKeyguardRecord(DIOSBridgeProtocol.KeyguardRecord out);

        default void onUdfpsPointerDown() {}

        default void onUdfpsPointerUp() {}

        default void wakeFromAod() {}
    }

    private final DIOSStateCollector collector;
    private final DIOSCommandExecutor executor;
    private final DIOSBridgeServer server;
    private volatile KeyguardController keyguardController;
    private volatile Boolean keyguardLockedOverride;
    private volatile Runnable stateChangedWakeup;
    private volatile long suppressVolumeBroadcastUntilMs;

    private final List<DIOSBridgeProtocol.NotificationRecord> notifications =
            new CopyOnWriteArrayList<>();
    private final List<String> recentApps = new CopyOnWriteArrayList<>();
    private final DIOSBridgeProtocol.CallSnapshot callSnapshot =
            new DIOSBridgeProtocol.CallSnapshot();

    private DIOSBridgeHub(Context context) {
        this.collector = new DIOSStateCollector(context);
        this.executor = new DIOSCommandExecutor(context, collector);
        this.server = new DIOSBridgeServer(this);
    }

    public static DIOSBridgeHub getOrCreate(Context context) {
        if (instance == null) {
            synchronized (DIOSBridgeHub.class) {
                if (instance == null) {
                    instance = new DIOSBridgeHub(context);
                }
            }
        }
        return instance;
    }

    public static DIOSBridgeHub getIfCreated() {
        return instance;
    }

    public void startServer() {
        server.start();
    }

    public void stopServer() {
        server.stop();
    }

    @Override
    public void onClientConnected(DIOSBridgeServer.ClientSession session) {
        try {
            String json = DIOSBridgeProtocol.encodeStateSyncEvent(buildSnapshot());
            session.sendFrame(DIOSBridgeProtocol.encodeFrame(json));
        } catch (IOException e) {
            Log.w(TAG, "Failed to send initial StateSync", e);
        }
    }

    @Override
    public void onCommandReceived(
            DIOSBridgeProtocol.ParsedCommand command,
            DIOSBridgeServer.ClientSession session
    ) {
        executor.execute(command, this);
    }

    public void setStateChangedWakeup(Runnable wakeup) {
        this.stateChangedWakeup = wakeup;
    }

    private void notifyWakeup() {
        Runnable cb = stateChangedWakeup;
        if (cb != null) {
            cb.run();
        }
    }

    public void pushStateSync() {
        server.broadcastJson(DIOSBridgeProtocol.encodeStateSyncEvent(buildSnapshot()));
        notifyWakeup();
    }

    public void pushTelemetry() {
        server.broadcastJson(DIOSBridgeProtocol.encodeTelemetryEvent(collector.collectTelemetryOnly()));
    }

    public void pushImeVisibility(boolean visible) {
        server.broadcastJson(DIOSBridgeProtocol.encodeImeVisibilityEvent(visible));
    }

    public void pushCredentialResult(boolean matched, long lockoutUntilMs, int failedAttempts) {
        server.broadcastJson(DIOSBridgeProtocol.encodeCredentialResultEvent(
                matched, lockoutUntilMs, failedAttempts));
        notifyWakeup();
    }

    public void suppressVolumeBroadcastForSlider(long durationMs) {
        suppressVolumeBroadcastUntilMs = System.currentTimeMillis() + Math.max(0L, durationMs);
    }

    public boolean isVolumeBroadcastSuppressed() {
        return System.currentTimeMillis() < suppressVolumeBroadcastUntilMs;
    }

    public void notifyFrameWakeup() {
        notifyWakeup();
    }

    public void replaceNotifications(List<DIOSBridgeProtocol.NotificationRecord> fresh) {
        notifications.clear();
        notifications.addAll(fresh);
        pushStateSync();
    }

    public void onNotificationPosted(DIOSBridgeProtocol.NotificationRecord rec) {
        notifications.removeIf(n -> n.id == rec.id);
        notifications.add(0, rec);
        server.broadcastJson(DIOSBridgeProtocol.encodeNotificationPostedEvent(rec));
    }

    public void updateCallSnapshot(
            String phase,
            String peerLabel,
            int durationSec,
            boolean muted,
            boolean speaker,
            boolean bluetoothAudio
    ) {
        synchronized (callSnapshot) {
            callSnapshot.phase = phase;
            callSnapshot.peerLabel = peerLabel == null ? "" : peerLabel;
            callSnapshot.durationSec = Math.max(0, durationSec);
            callSnapshot.muted = muted;
            callSnapshot.speaker = speaker;
            callSnapshot.bluetoothAudio = bluetoothAudio;
        }
        pushStateSync();
    }

    public void recordRecentApp(String pkg) {
        if (pkg == null || pkg.isEmpty()) {
            return;
        }
        recentApps.remove(pkg);
        recentApps.add(0, pkg);
        while (recentApps.size() > 16) {
            recentApps.remove(recentApps.size() - 1);
        }
    }

    public void removeRecentApp(String pkg) {
        if (pkg != null) {
            recentApps.remove(pkg);
        }
    }

    public void clearRecentApps() {
        recentApps.clear();
    }

    public String getRecentPackageByTaskIndex(int taskId) {
        int idx = taskId - 1;
        if (idx >= 0 && idx < recentApps.size()) {
            return recentApps.get(idx);
        }
        return null;
    }

    public void removeRecentTaskById(int taskId) {
        String pkg = getRecentPackageByTaskIndex(taskId);
        if (pkg != null) {
            recentApps.remove(pkg);
        }
    }

    public void setKeyguardController(KeyguardController controller) {
        this.keyguardController = controller;
    }

    public void setKeyguardLockedOverride(Boolean locked) {
        this.keyguardLockedOverride = locked;
        pushStateSync();
    }

    public Boolean getKeyguardLockedOverride() {
        return keyguardLockedOverride;
    }

    public boolean hasKeyguardController() {
        return keyguardController != null;
    }

    public boolean verifyCredential(String credentialType, String secret) {
        KeyguardController ctrl = keyguardController;
        if (ctrl != null) {
            return ctrl.verifyCredential(credentialType, secret);
        }
        return false;
    }

    public boolean requestPinUnlock(String pin) {
        KeyguardController ctrl = keyguardController;
        if (ctrl != null) {
            return ctrl.requestPinUnlock(pin);
        }
        return false;
    }

    public boolean requestBiometricUnlock() {
        KeyguardController ctrl = keyguardController;
        if (ctrl != null) {
            return ctrl.requestBiometricUnlock();
        }
        return false;
    }

    public void requestLock() {
        KeyguardController ctrl = keyguardController;
        if (ctrl != null) {
            ctrl.requestLock();
        }
    }

    public boolean dismissKeyguard() {
        KeyguardController ctrl = keyguardController;
        if (ctrl != null) {
            return ctrl.dismissKeyguard();
        }
        return false;
    }

    public void notifyKeyguardShown(boolean shown) {
        KeyguardController ctrl = keyguardController;
        if (ctrl != null) {
            ctrl.notifyKeyguardShown(shown);
        }
    }

    public void populateKeyguardRecord(DIOSBridgeProtocol.KeyguardRecord out) {
        KeyguardController ctrl = keyguardController;
        if (ctrl != null) {
            ctrl.populateKeyguardRecord(out);
        }
    }

    public void onUdfpsPointerDown() {
        KeyguardController ctrl = keyguardController;
        if (ctrl != null) {
            ctrl.onUdfpsPointerDown();
        }
    }

    public void onUdfpsPointerUp() {
        KeyguardController ctrl = keyguardController;
        if (ctrl != null) {
            ctrl.onUdfpsPointerUp();
        }
    }

    public void wakeFromAod() {
        KeyguardController ctrl = keyguardController;
        if (ctrl != null) {
            ctrl.wakeFromAod();
        }
    }

    public void onUserUnlocked() {
        Log.i(TAG, "ACTION_USER_UNLOCKED received; pushing CE StateSync");
        pushStateSync();
    }

    public void onStatusBarCommand(String action) {
        Log.d(TAG, "StatusBar event: " + action);
        pushStateSync();
    }

    public void setShellForeground(boolean foreground) {
        collector.setShellInForeground(foreground);
        pushStateSync();
    }

    public void onVolumeButtonChanged() {
        collector.bumpVolumeOverlaySeq();
        pushStateSync();
        notifyWakeup();
    }

    private DIOSBridgeProtocol.StateSnapshot buildSnapshot() {
        DIOSBridgeProtocol.CallSnapshot callCopy = new DIOSBridgeProtocol.CallSnapshot();
        synchronized (callSnapshot) {
            callCopy.phase = callSnapshot.phase;
            callCopy.peerLabel = callSnapshot.peerLabel;
            callCopy.durationSec = callSnapshot.durationSec;
            callCopy.muted = callSnapshot.muted;
            callCopy.speaker = callSnapshot.speaker;
            callCopy.bluetoothAudio = callSnapshot.bluetoothAudio;
            callCopy.dtmfDigits = callSnapshot.dtmfDigits;
            callCopy.minimized = callSnapshot.minimized;
        }
        return collector.collect(
                new ArrayList<>(notifications),
                callCopy,
                new ArrayList<>(recentApps));
    }
}
