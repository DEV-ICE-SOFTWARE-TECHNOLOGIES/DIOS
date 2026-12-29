package org.dios.bridge;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.FileOutputStream;
import java.io.IOException;

/**
 * Standalone JVM test suite for {@link DIOSBridgeProtocol}.
 * Zero Android runtime stubs required.
 */
public final class DIOSBridgeProtocolTest {
    public static void main(String[] args) throws Exception {
        testFrameRoundTrip();
        testRejectsOversizedFrame();
        testParseBridgeCommands();
        testEncodeBridgeEvents();
        testAuradProtocolV2EnvelopeAndParsing();
        testP72KeyguardAndSliderProtocol();

        if (args.length == 2 && "--emit-state-frame".equals(args[0])) {
            byte[] frame = DIOSBridgeProtocol.encodeFrame(
                    DIOSBridgeProtocol.encodeStateSyncEvent(sampleState()));
            try (FileOutputStream fos = new FileOutputStream(args[1])) {
                fos.write(frame);
            }
        }
        System.out.println("DIOSBridgeProtocolTest PASSED");
    }

    private static void testFrameRoundTrip() throws IOException {
        String payload = "{\"SetWifi\":true}";
        byte[] frame = DIOSBridgeProtocol.encodeFrame(payload);
        assertTrue(frame.length == 4 + payload.length(), "frame length");
        String decoded = DIOSBridgeProtocol.readFrame(new ByteArrayInputStream(frame));
        assertTrue(payload.equals(decoded), "decoded payload mismatch");
    }

    private static void testRejectsOversizedFrame() {
        byte[] badHeader = new byte[]{0x01, 0x00, 0x10, 0x00}; // MAX_FRAME_BYTES + 1
        boolean failed = false;
        try {
            DIOSBridgeProtocol.readFrame(new ByteArrayInputStream(badHeader));
        } catch (IOException expected) {
            failed = true;
        }
        assertTrue(failed, "oversized frame must be rejected");
    }

    private static void testParseBridgeCommands() throws IOException {
        DIOSBridgeProtocol.ParsedCommand sync = DIOSBridgeProtocol.parseCommand("\"RequestStateSync\"");
        assertTrue("RequestStateSync".equals(sync.name), "unit command");

        DIOSBridgeProtocol.ParsedCommand wifi = DIOSBridgeProtocol.parseCommand("{\"SetWifi\":false}");
        assertTrue("SetWifi".equals(wifi.name) && !wifi.boolArg, "SetWifi false");

        DIOSBridgeProtocol.ParsedCommand vol = DIOSBridgeProtocol.parseCommand("{\"SetMediaVolume\":0.65}");
        assertTrue("SetMediaVolume".equals(vol.name) && Math.abs(vol.numberArg - 0.65) < 1e-6, "SetMediaVolume");

        DIOSBridgeProtocol.ParsedCommand launch = DIOSBridgeProtocol.parseCommand("{\"LaunchApp\":\"org.dios.dialer\"}");
        assertTrue("LaunchApp".equals(launch.name) && "org.dios.dialer".equals(launch.strArg), "LaunchApp");

        DIOSBridgeProtocol.ParsedCommand reply = DIOSBridgeProtocol.parseCommand(
                "{\"ReplyNotification\":{\"id\":42,\"text\":\"On my way\"}}");
        assertTrue("ReplyNotification".equals(reply.name) && reply.longArg == 42 && "On my way".equals(reply.textArg),
                "ReplyNotification");

        DIOSBridgeProtocol.ParsedCommand sonic = DIOSBridgeProtocol.parseCommand(
                "{\"TriggerSonic\":{\"harmonic_hz\":[440.0,659.3,0.0],\"duration_ms\":50,\"gain\":0.48,\"haptic_kind\":2}}");
        assertTrue("TriggerSonic".equals(sonic.name) && sonic.durationMs == 50 && sonic.hapticKind == 2,
                "TriggerSonic");

        DIOSBridgeProtocol.ParsedCommand mode = DIOSBridgeProtocol.parseCommand("{\"SetDeviceMode\":\"Gaming\"}");
        assertTrue("SetDeviceMode".equals(mode.name) && "Gaming".equals(mode.strArg), "SetDeviceMode");

        DIOSBridgeProtocol.ParsedCommand prof = DIOSBridgeProtocol.parseCommand("{\"SetDisplayColorProfile\":\"Hdr10\"}");
        assertTrue("SetDisplayColorProfile".equals(prof.name) && "Hdr10".equals(prof.strArg), "SetDisplayColorProfile");

        DIOSBridgeProtocol.ParsedCommand limit = DIOSBridgeProtocol.parseCommand("{\"SetChargeLimit\":80}");
        assertTrue("SetChargeLimit".equals(limit.name) && limit.longArg == 80, "SetChargeLimit");

        DIOSBridgeProtocol.ParsedCommand spatial = DIOSBridgeProtocol.parseCommand("{\"SetSpatialAudio\":true}");
        assertTrue("SetSpatialAudio".equals(spatial.name) && spatial.boolArg, "SetSpatialAudio");

        DIOSBridgeProtocol.ParsedCommand kelvin = DIOSBridgeProtocol.parseCommand("{\"SetDisplayKelvin\":4500}");
        assertTrue("SetDisplayKelvin".equals(kelvin.name) && kelvin.longArg == 4500, "SetDisplayKelvin");

        DIOSBridgeProtocol.ParsedCommand led = DIOSBridgeProtocol.parseCommand("{\"SetNotifLedStrength\":3}");
        assertTrue("SetNotifLedStrength".equals(led.name) && led.longArg == 3, "SetNotifLedStrength");

        DIOSBridgeProtocol.ParsedCommand appVol = DIOSBridgeProtocol.parseCommand(
                "{\"SetAppVolume\":{\"package\":\"org.dios.music\",\"volume\":0.42}}");
        assertTrue("SetAppVolume".equals(appVol.name)
                && "org.dios.music".equals(appVol.strArg)
                && Math.abs(appVol.numberArg - 0.42) < 1e-6, "SetAppVolume");

        DIOSBridgeProtocol.ParsedCommand scan = DIOSBridgeProtocol.parseCommand("\"ScanWifi\"");
        assertTrue("ScanWifi".equals(scan.name), "ScanWifi");

        DIOSBridgeProtocol.ParsedCommand conn = DIOSBridgeProtocol.parseCommand(
                "{\"ConnectWifi\":{\"ssid\":\"DIOS-LAB\",\"password\":\"secret\"}}");
        assertTrue("ConnectWifi".equals(conn.name) && "DIOS-LAB".equals(conn.strArg)
                && "secret".equals(conn.textArg), "ConnectWifi");

        DIOSBridgeProtocol.ParsedCommand saver = DIOSBridgeProtocol.parseCommand("{\"SetBatterySaver\":true}");
        assertTrue("SetBatterySaver".equals(saver.name) && saver.boolArg, "SetBatterySaver");

        DIOSBridgeProtocol.ParsedCommand dark = DIOSBridgeProtocol.parseCommand("{\"SetDarkTheme\":false}");
        assertTrue("SetDarkTheme".equals(dark.name) && !dark.boolArg, "SetDarkTheme");

        DIOSBridgeProtocol.ParsedCommand clearSilent = DIOSBridgeProtocol.parseCommand("\"ClearSilentNotifications\"");
        assertTrue("ClearSilentNotifications".equals(clearSilent.name), "ClearSilentNotifications");

        DIOSBridgeProtocol.ParsedCommand play = DIOSBridgeProtocol.parseCommand("\"MediaTogglePlayPause\"");
        assertTrue("MediaTogglePlayPause".equals(play.name), "MediaTogglePlayPause");

        DIOSBridgeProtocol.ParsedCommand verifyCred = DIOSBridgeProtocol.parseCommand(
                "{\"VerifyCredential\":{\"credential_type\":\"Pattern\",\"secret\":\"12369\"}}");
        assertTrue("VerifyCredential".equals(verifyCred.name)
                && "Pattern".equals(verifyCred.strArg)
                && "12369".equals(verifyCred.textArg), "VerifyCredential");

        DIOSBridgeProtocol.ParsedCommand shown = DIOSBridgeProtocol.parseCommand("{\"NotifyKeyguardShown\":true}");
        assertTrue("NotifyKeyguardShown".equals(shown.name) && shown.boolArg, "NotifyKeyguardShown");

        DIOSBridgeProtocol.ParsedCommand fg = DIOSBridgeProtocol.parseCommand("{\"SetShellForeground\":true}");
        assertTrue("SetShellForeground".equals(fg.name) && fg.boolArg, "SetShellForeground");

        DIOSBridgeProtocol.ParsedCommand bio = DIOSBridgeProtocol.parseCommand("\"RequestBiometricPrompt\"");
        assertTrue("RequestBiometricPrompt".equals(bio.name), "RequestBiometricPrompt");

        DIOSBridgeProtocol.ParsedCommand dismiss = DIOSBridgeProtocol.parseCommand("\"DismissKeyguard\"");
        assertTrue("DismissKeyguard".equals(dismiss.name), "DismissKeyguard");

        DIOSBridgeProtocol.ParsedCommand switchTask = DIOSBridgeProtocol.parseCommand("{\"SwitchTask\":102}");
        assertTrue("SwitchTask".equals(switchTask.name) && switchTask.longArg == 102, "SwitchTask");

        DIOSBridgeProtocol.ParsedCommand closeTask = DIOSBridgeProtocol.parseCommand("{\"CloseTask\":104}");
        assertTrue("CloseTask".equals(closeTask.name) && closeTask.longArg == 104, "CloseTask");

        DIOSBridgeProtocol.ParsedCommand clearRecents = DIOSBridgeProtocol.parseCommand("\"ClearAllRecents\"");
        assertTrue("ClearAllRecents".equals(clearRecents.name), "ClearAllRecents");

        DIOSBridgeProtocol.ParsedCommand takeShot = DIOSBridgeProtocol.parseCommand("\"TakeScreenshot\"");
        assertTrue("TakeScreenshot".equals(takeShot.name), "TakeScreenshot");

        DIOSBridgeProtocol.ParsedCommand renameFolder = DIOSBridgeProtocol.parseCommand(
                "{\"RenameFolder\":{\"folder_id\":\"google\",\"title\":\"Pixel Suite\"}}");
        assertTrue("RenameFolder".equals(renameFolder.name)
                && "google".equals(renameFolder.strArg)
                && "Pixel Suite".equals(renameFolder.textArg), "RenameFolder");

        DIOSBridgeProtocol.ParsedCommand ringVol = DIOSBridgeProtocol.parseCommand("{\"SetRingVolume\":0.72}");
        assertTrue("SetRingVolume".equals(ringVol.name) && Math.abs(ringVol.numberArg - 0.72) < 1e-6, "SetRingVolume");

        DIOSBridgeProtocol.ParsedCommand notifVol = DIOSBridgeProtocol.parseCommand("{\"SetNotificationVolume\":0.55}");
        assertTrue("SetNotificationVolume".equals(notifVol.name) && Math.abs(notifVol.numberArg - 0.55) < 1e-6, "SetNotificationVolume");

        DIOSBridgeProtocol.ParsedCommand alarmVol = DIOSBridgeProtocol.parseCommand("{\"SetAlarmVolume\":0.9}");
        assertTrue("SetAlarmVolume".equals(alarmVol.name) && Math.abs(alarmVol.numberArg - 0.9) < 1e-6, "SetAlarmVolume");

        DIOSBridgeProtocol.ParsedCommand callVol = DIOSBridgeProtocol.parseCommand("{\"SetCallVolume\":0.6}");
        assertTrue("SetCallVolume".equals(callVol.name) && Math.abs(callVol.numberArg - 0.6) < 1e-6, "SetCallVolume");

        DIOSBridgeProtocol.ParsedCommand ringer = DIOSBridgeProtocol.parseCommand("{\"SetRingerMode\":\"Vibrate\"}");
        assertTrue("SetRingerMode".equals(ringer.name) && "Vibrate".equals(ringer.strArg), "SetRingerMode");

        DIOSBridgeProtocol.ParsedCommand liveCap = DIOSBridgeProtocol.parseCommand("{\"SetLiveCaption\":true}");
        assertTrue("SetLiveCaption".equals(liveCap.name) && liveCap.boolArg, "SetLiveCaption");

        DIOSBridgeProtocol.ParsedCommand powerOff = DIOSBridgeProtocol.parseCommand("\"PowerOff\"");
        assertTrue("PowerOff".equals(powerOff.name), "PowerOff");

        DIOSBridgeProtocol.ParsedCommand reboot = DIOSBridgeProtocol.parseCommand("\"Reboot\"");
        assertTrue("Reboot".equals(reboot.name), "Reboot");

        DIOSBridgeProtocol.ParsedCommand emerg = DIOSBridgeProtocol.parseCommand("\"OpenEmergencyDialer\"");
        assertTrue("OpenEmergencyDialer".equals(emerg.name), "OpenEmergencyDialer");

        DIOSBridgeProtocol.ParsedCommand shareShot = DIOSBridgeProtocol.parseCommand("{\"ShareScreenshot\":\"/tmp/s.png\"}");
        assertTrue("ShareScreenshot".equals(shareShot.name) && "/tmp/s.png".equals(shareShot.strArg), "ShareScreenshot");

        DIOSBridgeProtocol.ParsedCommand editShot = DIOSBridgeProtocol.parseCommand("{\"EditScreenshot\":\"/tmp/s.png\"}");
        assertTrue("EditScreenshot".equals(editShot.name) && "/tmp/s.png".equals(editShot.strArg), "EditScreenshot");

        DIOSBridgeProtocol.ParsedCommand delShot = DIOSBridgeProtocol.parseCommand("{\"DeleteScreenshot\":\"/tmp/s.png\"}");
        assertTrue("DeleteScreenshot".equals(delShot.name) && "/tmp/s.png".equals(delShot.strArg), "DeleteScreenshot");

        DIOSBridgeProtocol.ParsedCommand adaptBr = DIOSBridgeProtocol.parseCommand("{\"SetAdaptiveBrightness\":false}");
        assertTrue("SetAdaptiveBrightness".equals(adaptBr.name) && !adaptBr.boolArg, "SetAdaptiveBrightness");

        DIOSBridgeProtocol.ParsedCommand enhHdr = DIOSBridgeProtocol.parseCommand("{\"SetEnhancedHdrBrightness\":true}");
        assertTrue("SetEnhancedHdrBrightness".equals(enhHdr.name) && enhHdr.boolArg, "SetEnhancedHdrBrightness");

        DIOSBridgeProtocol.ParsedCommand dt2w = DIOSBridgeProtocol.parseCommand("{\"SetDt2w\":true}");
        assertTrue("SetDt2w".equals(dt2w.name) && dt2w.boolArg, "SetDt2w");
        DIOSBridgeProtocol.ParsedCommand st2w = DIOSBridgeProtocol.parseCommand("{\"SetSt2w\":false}");
        assertTrue("SetSt2w".equals(st2w.name) && !st2w.boolArg, "SetSt2w");
        DIOSBridgeProtocol.ParsedCommand sofod = DIOSBridgeProtocol.parseCommand("{\"SetSofod\":true}");
        assertTrue("SetSofod".equals(sofod.name) && sofod.boolArg, "SetSofod");
        DIOSBridgeProtocol.ParsedCommand htsr = DIOSBridgeProtocol.parseCommand("{\"SetHtsr\":true}");
        assertTrue("SetHtsr".equals(htsr.name) && htsr.boolArg, "SetHtsr");
    }

    private static void testEncodeBridgeEvents() throws IOException {
        String stateJson = DIOSBridgeProtocol.encodeStateSyncEvent(sampleState());
        assertTrue(stateJson.startsWith("{\"StateSync\":"), "StateSync prefix");
        assertTrue(stateJson.contains("\"wifi_ssid\":\"DIOS-LAB\""), "wifi_ssid field");
        assertTrue(stateJson.contains("\"wifi_networks\":"), "wifi_networks field");
        assertTrue(stateJson.contains("\"bt_devices\":"), "bt_devices field");
        assertTrue(stateJson.contains("\"zram_enabled\":true"), "zram_enabled field");
        assertTrue(stateJson.contains("\"hw_caps\":"), "hw_caps field");
        assertTrue(stateJson.contains("\"display_pro\":"), "display_pro field");
        assertTrue(stateJson.contains("\"audio_pro\":"), "audio_pro field");
        assertTrue(stateJson.contains("\"power_hw\":"), "power_hw field");
        assertTrue(stateJson.contains("\"sensors_hw\":"), "sensors_hw field");
        assertTrue(stateJson.contains("\"xiaomi_touch\":false"), "xiaomi_touch field");
        assertTrue(stateJson.contains("\"touch_hw\":{\"dt2w\":false,\"st2w\":false,\"sofod\":false,\"htsr\":false}"), "touch_hw field");
        assertTrue(stateJson.contains("\"device_mode\":\"Normal\""), "device_mode field");
        assertTrue(stateJson.contains("\"build_label\":\"17 (CP4A.261205.010)\""), "build_label field");
        assertTrue(stateJson.contains("\"media\":{\"active\":true"), "media field");
        assertTrue(stateJson.contains("\"keyguard\":{\"locked\":true"), "keyguard locked field");
        assertTrue(stateJson.contains("\"storage_unlocked\":false"), "keyguard storage_unlocked field");
        assertTrue(stateJson.contains("\"credential_type\":\"Pin\""), "keyguard credential_type field");
        assertTrue(stateJson.contains("\"lockout_until_ms\":28000"), "keyguard lockout_until_ms field");
        assertTrue(stateJson.contains("\"silo\":\"Direct\""), "notif silo field");
        assertTrue(stateJson.contains("\"ongoing\":false"), "notif ongoing field");
        assertTrue(stateJson.contains("\"icon_key\":\"org.dios.dialer\""), "app icon_key field");
        assertTrue(stateJson.contains("\"icon_path\":\"/cache/dios_assets/icons/org.dios.dialer.rgba\""), "app icon_path field");
        assertTrue(stateJson.contains("\"badge_count\":1"), "app badge_count field");
        assertTrue(stateJson.contains("\"launcher\":{"), "launcher field");
        assertTrue(stateJson.contains("\"workspace_items\":[{\"page\":0,\"col\":0,\"row\":0,\"kind\":{\"App\":\"org.dios.dialer\"}}]"), "launcher workspace_items field");
        assertTrue(stateJson.contains("\"wallpaper_path\":\"/cache/dios_assets/wallpaper_1.rgba\""), "launcher wallpaper_path field");
        assertTrue(stateJson.contains("\"recent_tasks\":[{\"task_id\":101"), "launcher recent_tasks field");
        assertTrue(stateJson.contains("\"ringer_mode\":\"Vibrate\""), "audio ringer_mode field");
        assertTrue(stateJson.contains("\"ring_volume\":0.700"), "audio ring_volume field");
        assertTrue(stateJson.contains("\"live_caption_enabled\":true"), "audio live_caption_enabled field");
        assertTrue(stateJson.contains("\"volume_overlay_seq\":3"), "audio volume_overlay_seq field");
        assertTrue(stateJson.contains("\"shell_in_foreground\":true"), "shell_in_foreground field");
        assertTrue(stateJson.contains("\"last_screenshot\":{\"id\":9"), "last_screenshot field");
        assertTrue(stateJson.contains("\"adaptive_brightness\":true"), "adaptive_brightness field");
        assertTrue(stateJson.contains("\"enhanced_hdr_brightness\":true"), "enhanced_hdr_brightness field");

        String imeJson = DIOSBridgeProtocol.encodeImeVisibilityEvent(true);
        assertTrue("{\"ImeVisibilityChanged\":true}".equals(imeJson), "ImeVisibilityChanged");

        ByteArrayOutputStream baos = new ByteArrayOutputStream();
        baos.write(DIOSBridgeProtocol.encodeFrame(stateJson));
        baos.write(DIOSBridgeProtocol.encodeFrame(imeJson));
        ByteArrayInputStream bais = new ByteArrayInputStream(baos.toByteArray());
        assertTrue(stateJson.equals(DIOSBridgeProtocol.readFrame(bais)), "stream frame 1");
        assertTrue(imeJson.equals(DIOSBridgeProtocol.readFrame(bais)), "stream frame 2");
        assertTrue(DIOSBridgeProtocol.readFrame(bais) == null, "stream EOF");
    }

    private static DIOSBridgeProtocol.StateSnapshot sampleState() {
        DIOSBridgeProtocol.StateSnapshot s = new DIOSBridgeProtocol.StateSnapshot();
        s.timeLabel = "22:30";
        s.dateLabel = "SUN 13 DEC";
        s.wifiEnabled = true;
        s.wifiSsid = "DIOS-LAB";
        s.batteryPercent = 88;
        s.batteryCharging = true;
        s.telemetry.cpuPercent = 12.5f;
        s.telemetry.ramUsedMb = 2048;
        s.telemetry.ramTotalMb = 8192;
        s.telemetry.refreshHz = 120;
        s.telemetry.zramEnabled = true;
        s.deviceMode = "Normal";
        s.buildLabel = "17 (CP4A.261205.010)";
        s.media.active = true;
        s.media.title = "Midnight Signals";
        s.media.artist = "DEV-ICE";
        s.media.playing = true;
        s.media.progress = 0.4f;
        s.keyguard.locked = true;
        s.keyguard.storageUnlocked = false;
        s.keyguard.credentialType = "Pin";
        s.keyguard.biometricAvailable = false;
        s.keyguard.lockoutUntilMs = 28000L;
        s.keyguard.failedAttempts = 5;
        s.keyguard.emergencyOnly = true;
        s.keyguard.mediaOnLockscreen = false;
        s.keyguard.dozing = false;

        DIOSBridgeProtocol.AppRecord app = new DIOSBridgeProtocol.AppRecord();
        app.pkg = "org.dios.dialer";
        app.label = "Dialer";
        app.pinned = true;
        app.iconKey = "org.dios.dialer";
        app.iconPath = "/cache/dios_assets/icons/org.dios.dialer.rgba";
        app.iconColor = 0x1A73E8;
        app.badgeCount = 1;
        s.apps.add(app);

        s.launcher.hotseatApps.add("org.dios.dialer");
        s.launcher.predictedApps.add("org.dios.dialer");
        DIOSBridgeProtocol.WorkspaceItemRecord wi = new DIOSBridgeProtocol.WorkspaceItemRecord();
        wi.page = 0;
        wi.col = 0;
        wi.row = 0;
        wi.appPkg = "org.dios.dialer";
        s.launcher.workspaceItems.add(wi);
        s.launcher.wallpaperSeedRgb = 0xA67542;
        s.launcher.wallpaperPath = "/cache/dios_assets/wallpaper_1.rgba";
        DIOSBridgeProtocol.RecentTaskRecord rt = new DIOSBridgeProtocol.RecentTaskRecord();
        rt.taskId = 101;
        rt.pkg = "org.dios.dialer";
        rt.label = "Dialer";
        rt.snapshotKey = "org.dios.dialer";
        rt.accentColor = 0x1A73E8;
        s.launcher.recentTasks.add(rt);

        DIOSBridgeProtocol.NotificationRecord notif = new DIOSBridgeProtocol.NotificationRecord();
        notif.id = 7;
        notif.appName = "Messages";
        notif.title = "DEV-ICE";
        notif.body = "Bridge online";
        notif.timestamp = "22:29";
        notif.actions.add("REPLY");
        notif.silo = "Direct";
        notif.ongoing = false;
        s.notifications.add(notif);
        s.ringVolume = 0.70f;
        s.notificationVolume = 0.60f;
        s.alarmVolume = 0.85f;
        s.ringerMode = "Vibrate";
        s.liveCaptionEnabled = true;
        s.volumeOverlaySeq = 3L;
        s.shellInForeground = true;
        s.lastScreenshot = new DIOSBridgeProtocol.ScreenshotRecord();
        s.lastScreenshot.id = 9L;
        s.lastScreenshot.path = "/sdcard/Pictures/Screenshots/DIOS_0009.png";
        s.lastScreenshot.timestamp = "22:30";
        s.lastScreenshot.width = 1080;
        s.lastScreenshot.height = 2340;
        return s;
    }

    private static void testAuradProtocolV2EnvelopeAndParsing() {
        String env = DIOSBridgeProtocol.buildAuradEnvelopeV2(
                42L, "{\"op\":\"dios_hw_probe_capabilities\"}");
        assertTrue(env.contains("\"protocol_version\":2"), "aurad v2 version");
        assertTrue(env.contains("\"request_id\":42"), "aurad request_id");
        assertTrue(env.contains("\"op\":\"dios_hw_probe_capabilities\""), "aurad op");

        String okResp = "{\"protocol_version\":2,\"request_id\":42,\"payload\":{\"status\":\"ok\",\"data\":{\"max_refresh_hz\":120,\"bypass_charging\":true}}}";
        String data = DIOSBridgeProtocol.extractAuradOkData(okResp);
        assertTrue(data != null && data.contains("\"max_refresh_hz\":120"), "aurad ok data");

        String errResp = "{\"protocol_version\":2,\"request_id\":42,\"payload\":{\"status\":\"err\",\"code\":\"EACCES\",\"message\":\"denied\",\"recoverable\":false}}";
        assertTrue(DIOSBridgeProtocol.extractAuradOkData(errResp) == null, "aurad err must return null");
    }

    private static void testP72KeyguardAndSliderProtocol() throws IOException {
        DIOSBridgeProtocol.ParsedCommand tempBr =
                DIOSBridgeProtocol.parseCommand("{\"SetTemporaryBrightness\":0.55}");
        assertTrue("SetTemporaryBrightness".equals(tempBr.name)
                && Math.abs(tempBr.numberArg - 0.55) < 1e-6, "SetTemporaryBrightness");
        assertTrue("WakeFromAod".equals(DIOSBridgeProtocol.parseCommand("\"WakeFromAod\"").name), "WakeFromAod");
        assertTrue("UdfpsPointerDown".equals(DIOSBridgeProtocol.parseCommand("\"UdfpsPointerDown\"").name), "UdfpsPointerDown");
        assertTrue("UdfpsPointerUp".equals(DIOSBridgeProtocol.parseCommand("\"UdfpsPointerUp\"").name), "UdfpsPointerUp");

        String credEvt = DIOSBridgeProtocol.encodeCredentialResultEvent(false, 15000L, 5);
        assertTrue(credEvt.contains("\"CredentialResult\""), "CredentialResult tag");
        assertTrue(credEvt.contains("\"matched\":false"), "CredentialResult matched");
        assertTrue(credEvt.contains("\"lockout_until_ms\":15000"), "CredentialResult lockout");
        assertTrue(credEvt.contains("\"failed_attempts\":5"), "CredentialResult failed");

        DIOSBridgeProtocol.StateSnapshot s = sampleState();
        s.mediaMaxSteps = 25;
        s.callMaxSteps = 7;
        s.ringMaxSteps = 7;
        s.alarmMaxSteps = 7;
        s.keyguard.occluded = true;
        s.keyguard.udfpsCenterXBp = 5000;
        s.keyguard.udfpsCenterYBp = 7500;
        s.keyguard.udfpsRadiusX100Dp = 3400;
        s.keyguard.udfpsUltrasonic = true;
        String sync = DIOSBridgeProtocol.encodeStateSyncEvent(s);
        assertTrue(sync.contains("\"media_max_steps\":25"), "media_max_steps");
        assertTrue(sync.contains("\"occluded\":true"), "keyguard occluded");
        assertTrue(sync.contains("\"udfps_center_y_bp\":7500"), "udfps_center_y_bp");
        assertTrue(sync.contains("\"udfps_ultrasonic\":true"), "udfps_ultrasonic");

        DIOSBridgeProtocol.ParsedCommand openSettings =
                DIOSBridgeProtocol.parseCommand("{\"OpenSystemSettings\":\"android.settings.DISPLAY_SETTINGS\"}");
        assertTrue("OpenSystemSettings".equals(openSettings.name)
                && "android.settings.DISPLAY_SETTINGS".equals(openSettings.strArg), "OpenSystemSettings");
        assertTrue("ToggleCamKillSwitch".equals(DIOSBridgeProtocol.parseCommand("\"ToggleCamKillSwitch\"").name),
                "ToggleCamKillSwitch");
        assertTrue("ToggleMicKillSwitch".equals(DIOSBridgeProtocol.parseCommand("\"ToggleMicKillSwitch\"").name),
                "ToggleMicKillSwitch");
        assertTrue(sync.contains("\"cam_kill_switch\":false"), "cam_kill_switch");
        assertTrue(sync.contains("\"mic_kill_switch\":false"), "mic_kill_switch");
    }

    private static void assertTrue(boolean cond, String msg) {
        if (!cond) {
            throw new AssertionError("Assertion failed: " + msg);
        }
    }
}
