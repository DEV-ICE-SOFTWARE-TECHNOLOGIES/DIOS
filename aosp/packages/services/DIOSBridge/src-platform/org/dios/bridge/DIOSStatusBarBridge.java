package org.dios.bridge;

import android.agenticon.AgentTaskUpdate;
import android.app.ITransientNotificationCallback;
import android.app.motioncues.MotionCuesSettings;
import android.content.ComponentName;
import android.content.Context;
import android.graphics.drawable.Icon;
import android.hardware.biometrics.IBiometricContextListener;
import android.hardware.fingerprint.IUdfpsRefreshRateRequestCallback;
import android.media.INearbyMediaDevicesProvider;
import android.media.MediaRoute2Info;
import android.media.session.MediaSession;
import android.os.Bundle;
import android.os.IBinder;
import android.os.ParcelFileDescriptor;
import android.os.ServiceManager;
import android.os.UserHandle;
import android.util.Log;
import android.view.KeyEvent;

import com.android.internal.statusbar.IAddTileResultCallback;
import com.android.internal.statusbar.IAgentStateScreenLocationCallback;
import com.android.internal.statusbar.IAgentTaskCallback;
import com.android.internal.statusbar.DisableStates;
import com.android.internal.statusbar.IStatusBar;
import com.android.internal.statusbar.IStatusBarService;
import com.android.internal.statusbar.IUndoMediaTransferCallback;
import com.android.internal.statusbar.LetterboxDetails;
import com.android.internal.statusbar.StatusBarIcon;
import com.android.internal.view.AppearanceRegion;

/**
 * {@link IStatusBar} binder endpoint registered with {@link IStatusBarService}
 * so {@code system_server} dispatches status bar, panel, IME, and recents
 * callbacks directly to {@link DIOSBridgeHub}.
 */
public final class DIOSStatusBarBridge extends IStatusBar.Stub {
    private static final String TAG = "DIOSStatusBarBridge";

    private final DIOSBridgeHub hub;

    public DIOSStatusBarBridge(DIOSBridgeHub hub) {
        this.hub = hub;
    }

    public void register() {
        try {
            IBinder binder = ServiceManager.getService(Context.STATUS_BAR_SERVICE);
            if (binder == null) {
                Log.w(TAG, "STATUS_BAR_SERVICE binder unavailable yet");
                return;
            }
            IStatusBarService svc = IStatusBarService.Stub.asInterface(binder);
            if (svc != null) {
                svc.registerStatusBar(this);
                Log.i(TAG, "Registered DIOSStatusBarBridge with IStatusBarService");
            }
        } catch (Throwable t) {
            Log.w(TAG, "registerStatusBar failed (non-fatal)", t);
        }
    }

    @Override
    public void setIcon(String slot, StatusBarIcon icon) {
    }

    @Override
    public void removeIcon(String slot) {
    }

    @Override
    public void disable(int displayId, int state1, int state2) {
        hub.onStatusBarCommand("disable:" + displayId + ":" + state1 + ":" + state2);
    }

    @Override
    public void disableForAllDisplays(DisableStates disableStates) {
        hub.onStatusBarCommand("disableForAllDisplays");
    }

    @Override
    public void animateExpandNotificationsPanel() {
        hub.onStatusBarCommand("expandNotifications");
    }

    @Override
    public void animateExpandSettingsPanel(String subPanel) {
        hub.onStatusBarCommand("expandSettings:" + subPanel);
    }

    @Override
    public void animateCollapsePanels() {
        hub.onStatusBarCommand("collapsePanels");
    }

    @Override
    public void toggleNotificationsPanel() {
        hub.onStatusBarCommand("toggleNotifications");
    }

    @Override
    public void showWirelessChargingAnimation(int batteryLevel) {
    }

    @Override
    public void setImeWindowStatus(
            int displayId, int vis, int backDisposition, boolean showImeSwitcherButton) {
        hub.pushImeVisibility((vis & 0x2) != 0);
    }

    @Override
    public void setWindowState(int display, int window, int state) {
    }

    @Override
    public void showRecentApps(boolean triggeredFromAltTab) {
        hub.onStatusBarCommand("showRecentApps");
    }

    @Override
    public void hideRecentApps(boolean triggeredFromAltTab, boolean triggeredFromHomeKey) {
        hub.onStatusBarCommand("hideRecentApps");
    }

    @Override
    public void toggleRecentApps() {
        hub.onStatusBarCommand("toggleRecentApps");
    }

    @Override
    public void toggleTaskbar() {
        hub.onStatusBarCommand("toggleTaskbar");
    }

    @Override
    public void toggleSplitScreen() {
        hub.onStatusBarCommand("toggleSplitScreen");
    }

    @Override
    public void preloadRecentApps() {
    }

    @Override
    public void cancelPreloadRecentApps() {
    }

    @Override
    public void showScreenPinningRequest(int taskId) {
    }

    @Override
    public void confirmImmersivePrompt() {
    }

    @Override
    public void immersiveModeChanged(int rootDisplayAreaId, boolean isImmersiveMode, int windowType) {
    }

    @Override
    public void dismissKeyboardShortcutsMenu() {
    }

    @Override
    public void toggleKeyboardShortcutsMenu(int deviceId) {
    }

    @Override
    public void appTransitionPending(int displayId) {
    }

    @Override
    public void appTransitionCancelled(int displayId) {
    }

    @Override
    public void appTransitionStarting(
            int displayId, long statusBarAnimationsStartTime, long statusBarAnimationsDuration) {
    }

    @Override
    public void appTransitionFinished(int displayId) {
    }

    @Override
    public void showAssistDisclosure() {
    }

    @Override
    public void startAssist(Bundle args) {
    }

    @Override
    public void onCameraLaunchGestureDetected(int source) {
        hub.onStatusBarCommand("cameraLaunch:" + source);
    }

    @Override
    public void onWalletLaunchGestureDetected() {
    }

    @Override
    public void onEmergencyActionLaunchGestureDetected() {
        hub.onStatusBarCommand("emergencyLaunch");
    }

    @Override
    public void showPictureInPictureMenu() {
    }

    @Override
    public void showGlobalActionsMenu() {
        hub.onStatusBarCommand("showPowerMenu");
    }

    @Override
    public void showOrHideGlobalActionsMenu() {
        hub.onStatusBarCommand("showPowerMenu");
    }

    @Override
    public void onProposedRotationChanged(int rotation, boolean isValid) {
    }

    @Override
    public void setTopAppHidesStatusBar(boolean hidesStatusBar) {
    }

    @Override
    public void addQsTile(ComponentName tile) {
    }

    @Override
    public void addQsTileToFrontOrEnd(ComponentName tile, boolean end) {
    }

    @Override
    public void remQsTile(ComponentName tile) {
    }

    @Override
    public void setQsTiles(String[] tiles) {
    }

    @Override
    public void clickQsTile(ComponentName tile) {
    }

    @Override
    public void handleSystemKey(KeyEvent key) {
    }

    @Override
    public void showPinningEnterExitToast(boolean entering) {
    }

    @Override
    public void showPinningEscapeToast() {
    }

    @Override
    public void showShutdownUi(boolean isReboot, String reason) {
        hub.onStatusBarCommand((isReboot ? "rebootUi:" : "shutdownUi:") + reason);
    }

    @Override
    public void setBiometicContextListener(IBiometricContextListener listener) {
    }

    @Override
    public void setUdfpsRefreshRateCallback(IUdfpsRefreshRateRequestCallback callback) {
    }

    @Override
    public void onDisplayAddSystemDecorations(int displayId) {
    }

    @Override
    public void onDisplayRemoveSystemDecorations(int displayId) {
    }

    @Override
    public void onSystemBarAttributesChanged(
            int displayId,
            int appearance,
            AppearanceRegion[] appearanceRegions,
            boolean navbarColorManagedByIme,
            int behavior,
            int requestedVisibleTypes,
            String packageName,
            LetterboxDetails[] letterboxDetails) {
    }

    @Override
    public void showTransient(int displayId, int types, boolean isGestureOnSystemBar) {
    }

    @Override
    public void abortTransient(int displayId, int types) {
    }

    @Override
    public void showInattentiveSleepWarning() {
    }

    @Override
    public void dismissInattentiveSleepWarning(boolean animated) {
    }

    @Override
    public void showToast(
            int uid,
            String packageName,
            IBinder token,
            CharSequence text,
            IBinder windowToken,
            int duration,
            ITransientNotificationCallback callback,
            int displayId) {
    }

    @Override
    public void hideToast(String packageName, IBinder token) {
    }

    @Override
    public void startTracing() {
    }

    @Override
    public void stopTracing() {
    }

    @Override
    public void suppressAmbientDisplay(boolean suppress) {
    }

    @Override
    public void requestMagnificationConnection(boolean connect) {
    }

    @Override
    public void passThroughShellCommand(String[] args, ParcelFileDescriptor pfd) {
    }

    @Override
    public void setNavigationBarLumaSamplingEnabled(int displayId, boolean enable) {
    }

    @Override
    public void runGcForTest() {
    }

    @Override
    public void requestTileServiceListeningState(ComponentName componentName) {
    }

    @Override
    public void requestAddTile(
            int callingUid,
            ComponentName componentName,
            CharSequence appName,
            CharSequence label,
            Icon icon,
            IAddTileResultCallback callback) {
    }

    @Override
    public void cancelRequestAddTile(String packageName) {
    }

    @Override
    public void updateMediaTapToTransferSenderDisplay(
            int displayState, MediaRoute2Info routeInfo, IUndoMediaTransferCallback undoCallback) {
    }

    @Override
    public void updateMediaTapToTransferReceiverDisplay(
            int displayState, MediaRoute2Info routeInfo, Icon appIcon, CharSequence appName) {
    }

    @Override
    public void registerNearbyMediaDevicesProvider(INearbyMediaDevicesProvider provider) {
    }

    @Override
    public void unregisterNearbyMediaDevicesProvider(INearbyMediaDevicesProvider provider) {
    }

    @Override
    public void dumpProto(String[] args, ParcelFileDescriptor pfd) {
    }

    @Override
    public void showRearDisplayDialog(int currentBaseState) {
    }

    @Override
    public void moveFocusedTaskToFullscreen(int displayId) {
    }

    @Override
    public void moveFocusedTaskToStageSplit(int displayId, boolean leftOrTop) {
    }

    @Override
    public void setSplitscreenFocus(boolean leftOrTop) {
    }

    @Override
    public void showMediaOutputSwitcher(
            String targetPackageName,
            UserHandle targetUserHandle,
            MediaSession.Token sessionToken) {
    }

    @Override
    public void moveFocusedTaskToDesktop(int displayId) {
    }

    @Override
    public void startMotionCuesSession(
            ComponentName componentName, int userId, MotionCuesSettings motionCuesSettings) {
    }

    @Override
    public void endMotionCuesSession() {
    }

    @Override
    public void onDisplayInfoChanged() {
    }

    @Override
    public void onConfigurationChanged() {
    }

    @Override
    public void setAgentTask(
            AgentTaskUpdate request,
            IAgentTaskCallback callback,
            String packageName,
            int userId) {
    }

    @Override
    public void getAgentStateScreenLocation(
            int displayId, IAgentStateScreenLocationCallback callback) {
    }

    @Override
    public void notePccEgressFromApp(String packageName, int userId) {
    }
}
