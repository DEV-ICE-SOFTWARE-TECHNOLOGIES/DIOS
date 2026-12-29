package org.dios.bridge;

import android.app.NotificationManager;
import android.app.UiModeManager;
import android.bluetooth.BluetoothAdapter;
import android.bluetooth.BluetoothManager;
import android.content.Context;
import android.content.Intent;
import android.hardware.camera2.CameraCharacteristics;
import android.hardware.camera2.CameraManager;
import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioTrack;
import android.net.LocalSocket;
import android.net.LocalSocketAddress;
import android.net.Uri;
import android.net.wifi.WifiManager;
import android.os.Build;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.os.VibratorManager;
import android.provider.MediaStore;
import android.provider.Settings;
import android.telecom.TelecomManager;
import android.util.Log;
import android.view.KeyEvent;

import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicReference;

/**
 * Executes inbound {@code BridgeCommand}s against real Android system APIs
 * (Wi-Fi, Bluetooth, Audio, Brightness, Torch, App Launcher, Notifications,
 * Telecom, IME, and IBM Sonic audio-haptic synthesis).
 */
public final class DIOSCommandExecutor {
    private static final String TAG = "DIOSCommandExecutor";
    private final Context context;
    private final DIOSStateCollector collector;
    private final ExecutorService sonicExecutor = Executors.newSingleThreadExecutor();
    private final ExecutorService sliderExecutor = Executors.newSingleThreadExecutor();
    private final AtomicBoolean sliderFlushScheduled = new AtomicBoolean(false);
    private final AtomicReference<Float> pendingTempBrightness = new AtomicReference<>(null);
    private final AtomicReference<Float> pendingCommitBrightness = new AtomicReference<>(null);
    private final AtomicReference<Float> pendingMediaVol = new AtomicReference<>(null);
    private final AtomicReference<Float> pendingRingVol = new AtomicReference<>(null);
    private final AtomicReference<Float> pendingNotifVol = new AtomicReference<>(null);
    private final AtomicReference<Float> pendingAlarmVol = new AtomicReference<>(null);
    private final AtomicReference<Float> pendingCallVol = new AtomicReference<>(null);

    public DIOSCommandExecutor(Context context, DIOSStateCollector collector) {
        this.context = context.getApplicationContext();
        this.collector = collector;
    }

    private void enqueueSliderFlush(DIOSBridgeHub hub) {
        if (!sliderFlushScheduled.compareAndSet(false, true)) {
            return;
        }
        sliderExecutor.execute(() -> {
            try {
                while (true) {
                    Float tempBr = pendingTempBrightness.getAndSet(null);
                    Float commitBr = pendingCommitBrightness.getAndSet(null);
                    Float mVol = pendingMediaVol.getAndSet(null);
                    Float rVol = pendingRingVol.getAndSet(null);
                    Float nVol = pendingNotifVol.getAndSet(null);
                    Float aVol = pendingAlarmVol.getAndSet(null);
                    Float cVol = pendingCallVol.getAndSet(null);
                    if (tempBr == null && commitBr == null && mVol == null && rVol == null
                            && nVol == null && aVol == null && cVol == null) {
                        break;
                    }
                    if (tempBr != null && commitBr == null) {
                        DIOSPlatformHooks.get().setTemporaryBrightness(context, tempBr);
                    }
                    if (commitBr != null) {
                        setBrightness(commitBr);
                    }
                    if (mVol != null) {
                        hub.suppressVolumeBroadcastForSlider(800L);
                        setStreamVolume(AudioManager.STREAM_MUSIC, mVol);
                    }
                    if (rVol != null) {
                        hub.suppressVolumeBroadcastForSlider(800L);
                        setStreamVolume(AudioManager.STREAM_RING, rVol);
                    }
                    if (nVol != null) {
                        hub.suppressVolumeBroadcastForSlider(800L);
                        setStreamVolume(AudioManager.STREAM_NOTIFICATION, nVol);
                    }
                    if (aVol != null) {
                        hub.suppressVolumeBroadcastForSlider(800L);
                        setStreamVolume(AudioManager.STREAM_ALARM, aVol);
                    }
                    if (cVol != null) {
                        hub.suppressVolumeBroadcastForSlider(800L);
                        setStreamVolume(AudioManager.STREAM_VOICE_CALL, cVol);
                    }
                }
            } finally {
                sliderFlushScheduled.set(false);
                if (pendingTempBrightness.get() != null || pendingCommitBrightness.get() != null
                        || pendingMediaVol.get() != null || pendingRingVol.get() != null
                        || pendingNotifVol.get() != null || pendingAlarmVol.get() != null
                        || pendingCallVol.get() != null) {
                    enqueueSliderFlush(hub);
                }
            }
        });
    }

    public void execute(DIOSBridgeProtocol.ParsedCommand cmd, DIOSBridgeHub hub) {
        switch (cmd.name) {
            case "TriggerSonic",
                    "SetBrightness",
                    "SetTemporaryBrightness",
                    "SetMediaVolume",
                    "SetRingVolume",
                    "SetNotificationVolume",
                    "SetAlarmVolume",
                    "SetCallVolume" -> Log.d(TAG, "Executing command: " + cmd.name);
            default -> Log.i(TAG, "Executing command: " + cmd.name);
        }
        switch (cmd.name) {
            case "RequestStateSync" -> hub.pushStateSync();
            case "SetWifi" -> setWifi(cmd.boolArg);
            case "ScanWifi" -> DIOSPlatformHooks.get().scanWifi(context);
            case "ConnectWifi" -> DIOSPlatformHooks.get().connectWifi(context, cmd.strArg, cmd.textArg);
            case "SetBluetooth" -> setBluetooth(cmd.boolArg);
            case "SetAirplaneMode" -> {
                if (!DIOSPlatformHooks.get().setAirplaneMode(context, cmd.boolArg)) {
                    openSettingsPanel(Settings.ACTION_AIRPLANE_MODE_SETTINGS);
                }
            }
            case "SetHotspot" -> {
                if (!DIOSPlatformHooks.get().setHotspotEnabled(context, cmd.boolArg)) {
                    openSettingsPanel(Settings.ACTION_WIRELESS_SETTINGS);
                }
            }
            case "SetMobileData" -> {
                if (!DIOSPlatformHooks.get().setMobileDataEnabled(context, cmd.boolArg)) {
                    openSettingsPanel(Settings.ACTION_DATA_ROAMING_SETTINGS);
                }
            }
            case "SetFlashlight" -> setFlashlight(cmd.boolArg);
            case "SetTorchLevel" -> setTorchLevel((float) cmd.numberArg);
            case "SetAutoRotate" -> setAutoRotate(cmd.boolArg);
            case "SetDnd" -> setDnd(cmd.boolArg);
            case "SetTemporaryBrightness" -> {
                pendingTempBrightness.set((float) cmd.numberArg);
                enqueueSliderFlush(hub);
            }
            case "SetBrightness" -> {
                pendingTempBrightness.set(null);
                pendingCommitBrightness.set((float) cmd.numberArg);
                enqueueSliderFlush(hub);
            }
            case "SetMediaVolume" -> {
                pendingMediaVol.set((float) cmd.numberArg);
                enqueueSliderFlush(hub);
            }
            case "SetRingVolume" -> {
                pendingRingVol.set((float) cmd.numberArg);
                enqueueSliderFlush(hub);
            }
            case "SetNotificationVolume" -> {
                pendingNotifVol.set((float) cmd.numberArg);
                enqueueSliderFlush(hub);
            }
            case "SetAlarmVolume" -> {
                pendingAlarmVol.set((float) cmd.numberArg);
                enqueueSliderFlush(hub);
            }
            case "SetCallVolume" -> {
                pendingCallVol.set((float) cmd.numberArg);
                enqueueSliderFlush(hub);
            }
            case "SetRingerMode" -> setRingerMode(cmd.strArg);
            case "SetLiveCaption" -> collector.liveCaptionEnabled = cmd.boolArg;
            case "PowerOff" -> {
                if (!DIOSPlatformHooks.get().shutdownDevice(context)) {
                    forwardToDiosd("{\"cmd\":\"PowerOff\"}");
                }
            }
            case "Reboot" -> {
                if (!DIOSPlatformHooks.get().rebootDevice(context, "userrequested")) {
                    forwardToDiosd("{\"cmd\":\"Reboot\"}");
                }
            }
            case "OpenEmergencyDialer" -> openEmergencyDialer();
            case "OpenSystemSettings" -> {
                if (cmd.strArg != null && cmd.strArg.startsWith("android.settings.")) {
                    openSettingsPanel(cmd.strArg);
                }
            }
            case "ToggleCamKillSwitch" -> {
                boolean next = !collector.camKillSwitch;
                collector.camKillSwitch = next;
                sonicExecutor.execute(() -> DIOSPlatformHooks.get().setSensorPrivacy(context, true, next));
            }
            case "ToggleMicKillSwitch" -> {
                boolean next = !collector.micKillSwitch;
                collector.micKillSwitch = next;
                sonicExecutor.execute(() -> DIOSPlatformHooks.get().setSensorPrivacy(context, false, next));
            }
            case "SetNfc" -> {
                if (!DIOSPlatformHooks.get().setNfcEnabled(context, cmd.boolArg)) {
                    openSettingsPanel(Settings.ACTION_NFC_SETTINGS);
                }
            }
            case "SetVpn" -> collector.vpnActive = cmd.boolArg;
            case "SetPrivateDns" -> collector.privateDns = cmd.strArg;
            case "SetDisplayColorProfile" -> {
                synchronized (collector.displayProState) {
                    collector.displayProState.colorProfile = cmd.strArg;
                }
                sonicExecutor.execute(() -> {
                    if (!AuradClient.setDisplayPolicy(null, null, null, null, cmd.strArg, null, null)) {
                        forwardToDiosd("{\"cmd\":\"SetDisplayProfile\",\"profile\":\"" + cmd.strArg + "\"}");
                    }
                });
            }
            case "SetHdrHeadroom" -> {
                synchronized (collector.displayProState) {
                    collector.displayProState.hdrHeadroom = (float) cmd.numberArg;
                }
            }
            case "SetDisplayKelvin" -> {
                int k = (int) cmd.longArg;
                synchronized (collector.displayProState) {
                    collector.displayProState.kelvin = k;
                }
                sonicExecutor.execute(() -> {
                    if (!AuradClient.setDisplayPolicy(null, null, null, null, null, k, null)) {
                        forwardToDiosd("{\"cmd\":\"SetColorCalibration\",\"kelvin\":" + k + "}");
                    }
                });
            }
            case "SetDisplayGamma" -> {
                synchronized (collector.displayProState) {
                    collector.displayProState.gamma = cmd.strArg;
                }
            }
            case "SetDisplayContrast" -> {
                synchronized (collector.displayProState) {
                    collector.displayProState.contrast = (float) cmd.numberArg;
                }
            }
            case "SetDisplaySaturation" -> {
                synchronized (collector.displayProState) {
                    collector.displayProState.saturation = (float) cmd.numberArg;
                }
            }
            case "SetTrueTone" -> {
                synchronized (collector.displayProState) {
                    collector.displayProState.trueTone = cmd.boolArg;
                }
            }
            case "SetExtraDim" -> {
                synchronized (collector.displayProState) {
                    collector.displayProState.extraDim = cmd.boolArg;
                }
                sonicExecutor.execute(() -> {
                    if (!AuradClient.setDisplayPolicy(null, null, null, null, null, null, cmd.boolArg)) {
                        forwardToDiosd("{\"cmd\":\"SetColorCalibration\",\"extra_dim\":" + cmd.boolArg + "}");
                    }
                });
            }
            case "SetDcDimming" -> {
                synchronized (collector.displayProState) {
                    collector.displayProState.dcDimming = cmd.boolArg;
                }
                sonicExecutor.execute(() -> {
                    if (!AuradClient.setDisplayPolicy(null, null, cmd.boolArg, null, null, null, null)) {
                        forwardToDiosd("{\"cmd\":\"SetDcDimming\",\"enabled\":" + cmd.boolArg + "}");
                    }
                });
            }
            case "SetDynamicHzPacer" -> {
                synchronized (collector.displayProState) {
                    collector.displayProState.dynamicHzPacer = cmd.boolArg;
                }
            }
            case "SetAodEnabled" -> {
                synchronized (collector.displayProState) {
                    collector.displayProState.aodEnabled = cmd.boolArg;
                }
            }
            case "SetScreenTimeout" -> setScreenTimeout((int) cmd.longArg);
            case "SetAdaptiveBrightness" -> {
                synchronized (collector.displayProState) {
                    collector.displayProState.adaptiveBrightness = cmd.boolArg;
                }
                try {
                    Settings.System.putInt(
                            context.getContentResolver(),
                            Settings.System.SCREEN_BRIGHTNESS_MODE,
                            cmd.boolArg
                                    ? Settings.System.SCREEN_BRIGHTNESS_MODE_AUTOMATIC
                                    : Settings.System.SCREEN_BRIGHTNESS_MODE_MANUAL);
                } catch (Exception ignored) {
                }
            }
            case "SetEnhancedHdrBrightness" -> {
                synchronized (collector.displayProState) {
                    collector.displayProState.enhancedHdrBrightness = cmd.boolArg;
                }
            }
            case "SetRefreshRate" -> {
                int hz = (int) cmd.longArg;
                DIOSPlatformHooks.get().setRefreshRate(context, hz);
                sonicExecutor.execute(() -> {
                    if (!AuradClient.setDisplayPolicy(null, hz, null, null, null, null, null)) {
                        forwardToDiosd("{\"cmd\":\"SetRefreshHz\",\"hz\":" + hz + "}");
                    }
                });
            }
            case "SetSpatialAudio" -> {
                synchronized (collector.audioProState) {
                    collector.audioProState.spatialAudio = cmd.boolArg;
                }
            }
            case "SetHeadTracking" -> {
                synchronized (collector.audioProState) {
                    collector.audioProState.headTracking = cmd.boolArg;
                }
            }
            case "SetBtCodec" -> {
                synchronized (collector.audioProState) {
                    collector.audioProState.btCodec = cmd.strArg;
                }
            }
            case "SetUsbDacBitPerfect" -> {
                synchronized (collector.audioProState) {
                    collector.audioProState.usbDacBitPerfect = cmd.boolArg;
                }
            }
            case "SetMultiAudioRouting" -> {
                synchronized (collector.audioProState) {
                    collector.audioProState.multiAudioRouting = cmd.boolArg;
                }
            }
            case "SetAppVolume" -> {
                synchronized (collector.audioProState) {
                    for (DIOSBridgeProtocol.AppVolumeRecord av : collector.audioProState.appVolumes) {
                        if (av.pkg.equals(cmd.strArg)) {
                            av.volume = (float) cmd.numberArg;
                        }
                    }
                }
            }
            case "SetChargeLimit" -> {
                int pct = (int) cmd.longArg;
                synchronized (collector.powerHwState) {
                    collector.powerHwState.chargeLimitPct = pct;
                }
                sonicExecutor.execute(() -> {
                    if (!AuradClient.setPowerPolicy(null, pct, null, null)) {
                        forwardToDiosd("{\"cmd\":\"SetChargeLimit\",\"percent\":" + pct + "}");
                    }
                });
            }
            case "SetSlowCharge" -> {
                synchronized (collector.powerHwState) {
                    collector.powerHwState.slowCharge = cmd.boolArg;
                }
                sonicExecutor.execute(() -> {
                    if (!AuradClient.setPowerPolicy(null, null, cmd.boolArg, null)) {
                        forwardToDiosd("{\"cmd\":\"SetSlowCharge\",\"enabled\":" + cmd.boolArg + "}");
                    }
                });
            }
            case "SetBypassCharging" -> {
                synchronized (collector.powerHwState) {
                    collector.powerHwState.bypassCharging = cmd.boolArg;
                }
                sonicExecutor.execute(() -> {
                    if (!AuradClient.setPowerPolicy(cmd.boolArg, null, null, null)) {
                        forwardToDiosd("{\"cmd\":\"SetBypassCharging\",\"enabled\":" + cmd.boolArg + "}");
                    }
                });
            }
            case "SetPerfProfile" -> {
                synchronized (collector.powerHwState) {
                    collector.powerHwState.perfProfile = cmd.strArg;
                }
                sonicExecutor.execute(() -> {
                    if (!AuradClient.setPowerPolicy(null, null, null, cmd.strArg)) {
                        forwardToDiosd("{\"cmd\":\"SetPerfProfile\",\"profile\":\"" + cmd.strArg + "\"}");
                    }
                });
            }
            case "SetNotifLedPulse" -> {
                int strength;
                synchronized (collector.sensorsHwState) {
                    collector.sensorsHwState.notifLedPulse = cmd.boolArg;
                    strength = collector.sensorsHwState.notifLedStrengthPct;
                }
                sonicExecutor.execute(() -> {
                    if (!AuradClient.setLedPulse(cmd.boolArg, strength)) {
                        forwardToDiosd("{\"cmd\":\"SetNotifLedPulse\",\"enabled\":" + cmd.boolArg
                                + ",\"strength\":" + strength + "}");
                    }
                });
            }
            case "SetNotifLedStrength" -> {
                int pct = Math.max(1, Math.min(5, (int) cmd.longArg));
                boolean enabled;
                synchronized (collector.sensorsHwState) {
                    collector.sensorsHwState.notifLedStrengthPct = pct;
                    enabled = collector.sensorsHwState.notifLedPulse;
                }
                sonicExecutor.execute(() -> {
                    if (!AuradClient.setLedPulse(enabled, pct)) {
                        forwardToDiosd("{\"cmd\":\"SetNotifLedPulse\",\"enabled\":" + enabled
                                + ",\"strength\":" + pct + "}");
                    }
                });
            }
            case "SetBackTap2x" -> {
                synchronized (collector.sensorsHwState) {
                    collector.sensorsHwState.backTap2x = cmd.strArg;
                }
            }
            case "SetBackTap3x" -> {
                synchronized (collector.sensorsHwState) {
                    collector.sensorsHwState.backTap3x = cmd.strArg;
                }
            }
            case "SetFlipToShhh" -> {
                synchronized (collector.sensorsHwState) {
                    collector.sensorsHwState.flipToShhh = cmd.boolArg;
                }
            }
            case "SetPocketGuard" -> {
                synchronized (collector.sensorsHwState) {
                    collector.sensorsHwState.pocketGuard = cmd.boolArg;
                }
            }
            case "SetHapticStrength" -> {
                synchronized (collector.sensorsHwState) {
                    collector.sensorsHwState.hapticStrength = (float) cmd.numberArg;
                }
            }
            case "SetDt2w" -> {
                synchronized (collector.touchHwState) {
                    collector.touchHwState.dt2w = cmd.boolArg;
                }
                sonicExecutor.execute(() -> {
                    if (!XiaomiTouchHalClient.setFeature("dt2w", cmd.boolArg)
                            && !AuradClient.setTouchFeature("dt2w", cmd.boolArg)) {
                        forwardToDiosd("{\"cmd\":\"SetDt2w\",\"enabled\":" + cmd.boolArg + "}");
                    }
                });
            }
            case "SetSt2w" -> {
                synchronized (collector.touchHwState) {
                    collector.touchHwState.st2w = cmd.boolArg;
                }
                sonicExecutor.execute(() -> {
                    if (!XiaomiTouchHalClient.setFeature("st2w", cmd.boolArg)
                            && !AuradClient.setTouchFeature("st2w", cmd.boolArg)) {
                        forwardToDiosd("{\"cmd\":\"SetSt2w\",\"enabled\":" + cmd.boolArg + "}");
                    }
                });
            }
            case "SetSofod" -> {
                synchronized (collector.touchHwState) {
                    collector.touchHwState.sofod = cmd.boolArg;
                }
                sonicExecutor.execute(() -> {
                    if (!XiaomiTouchHalClient.setFeature("sofod", cmd.boolArg)
                            && !AuradClient.setTouchFeature("sofod", cmd.boolArg)) {
                        forwardToDiosd("{\"cmd\":\"SetSofod\",\"enabled\":" + cmd.boolArg + "}");
                    }
                });
            }
            case "SetHtsr" -> {
                synchronized (collector.touchHwState) {
                    collector.touchHwState.htsr = cmd.boolArg;
                }
                sonicExecutor.execute(() -> {
                    if (!XiaomiTouchHalClient.setFeature("htsr", cmd.boolArg)
                            && !AuradClient.setTouchFeature("htsr", cmd.boolArg)) {
                        forwardToDiosd("{\"cmd\":\"SetHtsr\",\"enabled\":" + cmd.boolArg + "}");
                    }
                });
            }
            case "SetDeviceMode" -> {
                collector.deviceMode = cmd.strArg;
                boolean dnd = "Dnd".equals(cmd.strArg) || "Bedtime".equals(cmd.strArg);
                setDnd(dnd);
                sonicExecutor.execute(() -> {
                    if (!AuradClient.setDeviceMode(cmd.strArg)) {
                        forwardToDiosd("{\"cmd\":\"SetDeviceMode\",\"mode\":\"" + cmd.strArg + "\"}");
                    }
                });
            }
            case "SetBatterySaver" -> openSettingsPanel(Settings.ACTION_BATTERY_SAVER_SETTINGS);
            case "SetLocationEnabled" -> openSettingsPanel(Settings.ACTION_LOCATION_SOURCE_SETTINGS);
            case "SetQuickShare" -> collector.quickShareEnabled = cmd.boolArg;
            case "SetDarkTheme" -> setDarkTheme(cmd.boolArg);
            case "ClearSilentNotifications" -> DIOSNotificationService.clearSilent();
            case "MediaTogglePlayPause" -> dispatchMediaKey(KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE);
            case "MediaNext" -> dispatchMediaKey(KeyEvent.KEYCODE_MEDIA_NEXT);
            case "MediaPrev" -> dispatchMediaKey(KeyEvent.KEYCODE_MEDIA_PREVIOUS);
            case "OpenPowerMenu" -> hub.onStatusBarCommand("showPowerMenu");
            case "LaunchApp" -> launchApp(cmd.strArg, hub);
            case "CloseRecentApp" -> hub.removeRecentApp(cmd.strArg);
            case "SwitchTask" -> {
                String pkg = hub.getRecentPackageByTaskIndex((int) cmd.longArg);
                if (pkg != null) {
                    launchApp(pkg, hub);
                }
            }
            case "CloseTask" -> hub.removeRecentTaskById((int) cmd.longArg);
            case "ClearAllRecents" -> hub.clearRecentApps();
            case "TakeScreenshot" -> {
                if (!DIOSPlatformHooks.get().requestSystemScreenshot(context)) {
                    hub.onStatusBarCommand("takeScreenshot");
                }
                collector.recordScreenshot(
                        "/sdcard/Pictures/Screenshots/DIOS_" + System.currentTimeMillis() + ".png",
                        1080,
                        2340);
            }
            case "ShareScreenshot" -> shareScreenshot(cmd.strArg);
            case "EditScreenshot" -> editScreenshot(cmd.strArg);
            case "DeleteScreenshot" -> deleteScreenshot(cmd.strArg);
            case "RenameFolder" -> Log.i(TAG, "RenameFolder: " + cmd.strArg + " -> " + cmd.textArg);
            case "LaunchCameraSecure" -> launchCameraSecure();
            case "DismissNotification" -> DIOSNotificationService.dismissById(cmd.longArg);
            case "ReplyNotification" -> DIOSNotificationService.sendInlineReply(cmd.longArg, cmd.textArg);
            case "ClearAllNotifications" -> DIOSNotificationService.clearAll();
            case "DialNumber" -> dialNumber(cmd.strArg);
            case "AcceptCall" -> DIOSInCallService.acceptActiveCall();
            case "EndCall" -> DIOSInCallService.endActiveCall();
            case "ToggleCallMute" -> DIOSInCallService.toggleMute(context);
            case "ToggleCallSpeaker" -> DIOSInCallService.toggleSpeaker();
            case "ToggleCallBluetooth" -> DIOSInCallService.toggleBluetooth();
            case "SendDtmf" -> {
                if (!cmd.strArg.isEmpty()) {
                    DIOSInCallService.sendDtmf(cmd.strArg.charAt(0));
                }
            }
            case "ImeCommitText" -> DIOSInputMethodService.commitText(cmd.strArg);
            case "ImeBackspace" -> DIOSInputMethodService.sendBackspace();
            case "ImeEnter" -> DIOSInputMethodService.sendEnter();
            case "ImeHide" -> DIOSInputMethodService.hideIme();
            case "VerifyCredential" -> hub.verifyCredential(cmd.strArg, cmd.textArg);
            case "VerifyPin", "UnlockWithPin" -> hub.requestPinUnlock(cmd.strArg);
            case "RequestBiometricPrompt", "TriggerBiometric", "UnlockWithBiometric" ->
                    hub.requestBiometricUnlock();
            case "DismissKeyguard", "Unlock" -> hub.dismissKeyguard();
            case "WakeFromAod" -> hub.wakeFromAod();
            case "UdfpsPointerDown" -> hub.onUdfpsPointerDown();
            case "UdfpsPointerUp" -> hub.onUdfpsPointerUp();
            case "NotifyKeyguardShown" -> hub.notifyKeyguardShown(cmd.boolArg);
            case "SetShellForeground" -> hub.setShellForeground(cmd.boolArg);
            case "Lock", "LockDevice" -> hub.requestLock();
            case "TriggerSonic" -> triggerSonic(cmd.harmonicHz, cmd.durationMs, cmd.gain, cmd.hapticKind);
            default -> Log.d(TAG, "Unhandled or no-op command: " + cmd.name);
        }
        switch (cmd.name) {
            case "TriggerSonic",
                    "SetBrightness",
                    "SetTemporaryBrightness",
                    "SetMediaVolume",
                    "SetRingVolume",
                    "SetNotificationVolume",
                    "SetAlarmVolume",
                    "SetCallVolume",
                    "SetTorchLevel",
                    "SetAppVolume",
                    "UdfpsPointerDown",
                    "UdfpsPointerUp",
                    "VerifyCredential",
                    "VerifyPin",
                    "UnlockWithPin",
                    "RequestBiometricPrompt",
                    "TriggerBiometric",
                    "UnlockWithBiometric" -> {
                // High-frequency live controls and async auth commands emit targeted events;
                // skip synchronous full StateCollector.collect() ping-pong.
            }
            default -> hub.pushStateSync();
        }
    }

    private void setWifi(boolean enabled) {
        if (DIOSPlatformHooks.get().setWifiEnabled(context, enabled)) {
            return;
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            openSettingsPanel(Settings.Panel.ACTION_WIFI);
        } else {
            openSettingsPanel(Settings.ACTION_WIFI_SETTINGS);
        }
    }

    private void setBluetooth(boolean enabled) {
        if (DIOSPlatformHooks.get().setBluetoothEnabled(context, enabled)) {
            return;
        }
        openSettingsPanel(Settings.ACTION_BLUETOOTH_SETTINGS);
    }

    private void setFlashlight(boolean enabled) {
        try {
            String camId = collector.getTorchCameraId();
            CameraManager cm = context.getSystemService(CameraManager.class);
            if (cm != null && camId != null) {
                if (enabled && Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                    CameraCharacteristics chars = cm.getCameraCharacteristics(camId);
                    Integer maxLvl = chars.get(CameraCharacteristics.FLASH_INFO_STRENGTH_MAXIMUM_LEVEL);
                    if (maxLvl != null && maxLvl > 1) {
                        int lvl = Math.max(1, Math.min(maxLvl, Math.round(collector.getTorchLevel() * maxLvl)));
                        cm.turnOnTorchWithStrengthLevel(camId, lvl);
                        return;
                    }
                }
                cm.setTorchMode(camId, enabled);
            }
        } catch (Exception e) {
            Log.w(TAG, "Failed to toggle torch", e);
        }
    }

    private void setTorchLevel(float level) {
        collector.setTorchLevel(level);
        if (collector.isTorchEnabled()) {
            setFlashlight(true);
        }
    }

    private void setScreenTimeout(int sec) {
        int clamped = Math.max(15, Math.min(600, sec));
        synchronized (collector.displayProState) {
            collector.displayProState.screenTimeoutSec = clamped;
        }
        DIOSPlatformHooks.get().setScreenTimeout(context, clamped);
    }

    private void forwardToDiosd(String jsonPayload) {
        sonicExecutor.execute(() -> {
            try (LocalSocket sock = new LocalSocket()) {
                sock.connect(new LocalSocketAddress(
                        "/dev/socket/diosd", LocalSocketAddress.Namespace.FILESYSTEM));
                byte[] body = jsonPayload.getBytes(StandardCharsets.UTF_8);
                byte[] frame = new byte[4 + body.length];
                int len = body.length;
                frame[0] = (byte) ((len >>> 24) & 0xFF);
                frame[1] = (byte) ((len >>> 16) & 0xFF);
                frame[2] = (byte) ((len >>> 8) & 0xFF);
                frame[3] = (byte) (len & 0xFF);
                System.arraycopy(body, 0, frame, 4, body.length);
                OutputStream os = sock.getOutputStream();
                os.write(frame);
                os.flush();
            } catch (Exception e) {
                Log.d(TAG, "diosd socket forward skipped: " + e.getMessage());
            }
        });
    }

    private void setAutoRotate(boolean enabled) {
        DIOSPlatformHooks.get().setAutoRotate(context, enabled);
    }

    private void setDnd(boolean enabled) {
        try {
            NotificationManager nm = context.getSystemService(NotificationManager.class);
            if (nm != null) {
                nm.setInterruptionFilter(enabled
                        ? NotificationManager.INTERRUPTION_FILTER_PRIORITY
                        : NotificationManager.INTERRUPTION_FILTER_ALL);
            }
        } catch (Exception ignored) {
        }
    }

    private void setDarkTheme(boolean enabled) {
        try {
            UiModeManager ui = context.getSystemService(UiModeManager.class);
            if (ui != null) {
                ui.setNightMode(enabled
                        ? UiModeManager.MODE_NIGHT_YES
                        : UiModeManager.MODE_NIGHT_NO);
            }
        } catch (Exception ignored) {
        }
        String themeId = enabled ? "g100" : "white";
        String locale = java.util.Locale.getDefault().getLanguage();
        if (locale == null || (!locale.startsWith("de") && !locale.startsWith("en"))) {
            locale = "en";
        }
        String finalLocale = locale;
        sonicExecutor.execute(() -> AuradClient.syncThemeAccent("#0F62FE", themeId, finalLocale));
    }

    private void dispatchMediaKey(int keyCode) {
        try {
            AudioManager am = context.getSystemService(AudioManager.class);
            if (am != null) {
                am.dispatchMediaKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN, keyCode));
                am.dispatchMediaKeyEvent(new KeyEvent(KeyEvent.ACTION_UP, keyCode));
            }
        } catch (Exception ignored) {
        }
    }

    private void setBrightness(float value) {
        DIOSPlatformHooks.get().setBrightness(context, value);
    }

    private void setStreamVolume(int streamType, float value) {
        try {
            AudioManager am = context.getSystemService(AudioManager.class);
            if (am != null) {
                int max = Math.max(1, am.getStreamMaxVolume(streamType));
                int target = Math.max(0, Math.min(max, Math.round(value * max)));
                am.setStreamVolume(streamType, target, 0);
            }
        } catch (Exception ignored) {
        }
    }

    private void setRingerMode(String mode) {
        try {
            AudioManager am = context.getSystemService(AudioManager.class);
            if (am != null) {
                int m = switch (mode) {
                    case "Vibrate" -> AudioManager.RINGER_MODE_VIBRATE;
                    case "Silent" -> AudioManager.RINGER_MODE_SILENT;
                    default -> AudioManager.RINGER_MODE_NORMAL;
                };
                am.setRingerMode(m);
            }
        } catch (Exception ignored) {
        }
    }

    private void openEmergencyDialer() {
        try {
            Intent emergency = new Intent("com.android.phone.EmergencyDialer.DIAL");
            emergency.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            context.startActivity(emergency);
        } catch (Exception e) {
            dialNumber("112");
        }
    }

    private void shareScreenshot(String path) {
        if (path == null || path.isEmpty()) {
            return;
        }
        try {
            Intent share = new Intent(Intent.ACTION_SEND);
            share.setType("image/png");
            share.putExtra(Intent.EXTRA_STREAM, Uri.parse("file://" + path));
            share.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_GRANT_READ_URI_PERMISSION);
            Intent chooser = Intent.createChooser(share, "Share screenshot");
            chooser.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            context.startActivity(chooser);
        } catch (Exception ignored) {
        }
    }

    private void editScreenshot(String path) {
        if (path == null || path.isEmpty()) {
            return;
        }
        try {
            Intent edit = new Intent(Intent.ACTION_EDIT);
            edit.setDataAndType(Uri.parse("file://" + path), "image/png");
            edit.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_GRANT_READ_URI_PERMISSION);
            context.startActivity(edit);
        } catch (Exception ignored) {
        }
    }

    private void deleteScreenshot(String path) {
        if (collector.lastScreenshot != null
                && (path == null || path.isEmpty() || path.equals(collector.lastScreenshot.path))) {
            collector.lastScreenshot = null;
        }
        if (path != null && !path.isEmpty()) {
            try {
                java.io.File f = new java.io.File(path);
                if (f.exists()) {
                    f.delete();
                }
            } catch (Exception ignored) {
            }
        }
    }

    private void launchApp(String pkg, DIOSBridgeHub hub) {
        if (pkg == null || pkg.isEmpty()) {
            return;
        }
        try {
            Intent launch = context.getPackageManager().getLaunchIntentForPackage(pkg);
            if (launch != null) {
                launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                context.startActivity(launch);
                hub.recordRecentApp(pkg);
            }
        } catch (Exception e) {
            Log.w(TAG, "Unable to launch package " + pkg, e);
        }
    }

    private void launchCameraSecure() {
        try {
            Intent intent = new Intent(MediaStore.INTENT_ACTION_STILL_IMAGE_CAMERA_SECURE);
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            context.startActivity(intent);
        } catch (Exception e) {
            try {
                Intent fallback = new Intent(MediaStore.INTENT_ACTION_STILL_IMAGE_CAMERA);
                fallback.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                context.startActivity(fallback);
            } catch (Exception ignored) {
            }
        }
    }

    private void dialNumber(String number) {
        if (number == null || number.trim().isEmpty()) {
            return;
        }
        try {
            TelecomManager tm = context.getSystemService(TelecomManager.class);
            Uri uri = Uri.fromParts("tel", number.trim(), null);
            if (tm != null && context.checkSelfPermission(android.Manifest.permission.CALL_PHONE)
                    == android.content.pm.PackageManager.PERMISSION_GRANTED) {
                tm.placeCall(uri, null);
                return;
            }
            Intent intent = new Intent(Intent.ACTION_DIAL, uri);
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            context.startActivity(intent);
        } catch (Exception e) {
            Log.w(TAG, "Unable to dial number", e);
        }
    }

    private void openSettingsPanel(String action) {
        try {
            Intent intent = new Intent(action);
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            context.startActivity(intent);
        } catch (Exception ignored) {
        }
    }

    private void triggerSonic(float[] harmonicHz, int durationMs, float gain, int hapticKind) {
        triggerHaptic(hapticKind);
        if (gain <= 0.01f || durationMs <= 0) {
            return;
        }
        final float[] freqs = harmonicHz.clone();
        sonicExecutor.execute(() -> playHarmonicTone(freqs, Math.min(durationMs, 450), gain));
    }

    @SuppressWarnings("deprecation")
    private void triggerHaptic(int hapticKind) {
        if (hapticKind == 0) {
            return;
        }
        try {
            Vibrator vib;
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                VibratorManager vm = context.getSystemService(VibratorManager.class);
                vib = vm != null ? vm.getDefaultVibrator() : null;
            } else {
                vib = context.getSystemService(Vibrator.class);
            }
            if (vib == null || !vib.hasVibrator()) {
                return;
            }
            long ms = switch (hapticKind) {
                case 1 -> 10L;
                case 2 -> 18L;
                case 3 -> 32L;
                default -> 40L;
            };
            int amp = switch (hapticKind) {
                case 1 -> 80;
                case 2 -> 150;
                case 3 -> 220;
                default -> 200;
            };
            vib.vibrate(VibrationEffect.createOneShot(ms, amp));
        } catch (Exception ignored) {
        }
    }

    private static void playHarmonicTone(float[] freqs, int durationMs, float gain) {
        final int sampleRate = 24000;
        final int samples = Math.max(120, (sampleRate * durationMs) / 1000);
        short[] pcm = new short[samples];
        int activeHarmonics = 0;
        for (float f : freqs) {
            if (f > 20.0f) {
                activeHarmonics++;
            }
        }
        if (activeHarmonics == 0) {
            return;
        }
        float norm = (Math.min(1.0f, gain) * 0.35f) / activeHarmonics;
        for (int i = 0; i < samples; i++) {
            float t = i / (float) sampleRate;
            float env = (float) Math.sin(Math.PI * (i / (double) samples));
            double sum = 0.0;
            for (float f : freqs) {
                if (f > 20.0f) {
                    sum += Math.sin(2.0 * Math.PI * f * t);
                }
            }
            pcm[i] = (short) Math.max(-32767, Math.min(32767, sum * norm * env * 32767.0));
        }

        AudioTrack track = null;
        try {
            track = new AudioTrack.Builder()
                    .setAudioAttributes(new AudioAttributes.Builder()
                            .setUsage(AudioAttributes.USAGE_ASSISTANCE_SONIFICATION)
                            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                            .build())
                    .setAudioFormat(new AudioFormat.Builder()
                            .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                            .setSampleRate(sampleRate)
                            .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                            .build())
                    .setBufferSizeInBytes(pcm.length * 2)
                    .setTransferMode(AudioTrack.MODE_STATIC)
                    .build();
            track.write(pcm, 0, pcm.length);
            track.play();
            Thread.sleep(durationMs + 20L);
        } catch (Exception ignored) {
        } finally {
            if (track != null) {
                try {
                    track.release();
                } catch (Exception ignored) {
                }
            }
        }
    }
}
