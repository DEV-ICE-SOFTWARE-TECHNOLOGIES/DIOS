package org.dios.bridge;

import android.content.Context;
import android.media.AudioManager;
import android.telecom.Call;
import android.telecom.CallAudioState;
import android.telecom.InCallService;
import android.telecom.VideoProfile;

/**
 * Headless {@link InCallService} bridging live Telecom call state and audio routing
 * to {@link DIOSBridgeHub}.
 */
public final class DIOSInCallService extends InCallService {
    private static volatile DIOSInCallService activeService;
    private static volatile Call currentCall;

    private final Call.Callback callCallback = new Call.Callback() {
        @Override
        public void onStateChanged(Call call, int state) {
            pushUpdate(call);
        }
    };

    @Override
    public void onCreate() {
        super.onCreate();
        activeService = this;
    }

    @Override
    public void onDestroy() {
        if (activeService == this) {
            activeService = null;
        }
        super.onDestroy();
    }

    @Override
    public void onCallAdded(Call call) {
        super.onCallAdded(call);
        currentCall = call;
        call.registerCallback(callCallback);
        pushUpdate(call);
    }

    @Override
    public void onCallRemoved(Call call) {
        super.onCallRemoved(call);
        call.unregisterCallback(callCallback);
        if (currentCall == call) {
            currentCall = null;
        }
        DIOSBridgeHub hub = DIOSBridgeHub.getIfCreated();
        if (hub != null) {
            hub.updateCallSnapshot("Idle", "", 0, false, false, false);
        }
    }

    public static void acceptActiveCall() {
        Call call = currentCall;
        if (call != null) {
            call.answer(VideoProfile.STATE_AUDIO_ONLY);
        }
    }

    public static void endActiveCall() {
        Call call = currentCall;
        if (call != null) {
            call.disconnect();
        }
    }

    public static void sendDtmf(char digit) {
        Call call = currentCall;
        if (call != null) {
            call.playDtmfTone(digit);
            call.stopDtmfTone();
        }
    }

    public static void toggleMute(Context context) {
        DIOSInCallService svc = activeService;
        if (svc != null && svc.getCallAudioState() != null) {
            svc.setMuted(!svc.getCallAudioState().isMuted());
            pushUpdateStatic(svc);
            return;
        }
        AudioManager am = context.getSystemService(AudioManager.class);
        if (am != null) {
            am.setMicrophoneMute(!am.isMicrophoneMute());
        }
    }

    public static void toggleSpeaker() {
        DIOSInCallService svc = activeService;
        if (svc == null || svc.getCallAudioState() == null) {
            return;
        }
        int cur = svc.getCallAudioState().getRoute();
        int next = (cur == CallAudioState.ROUTE_SPEAKER)
                ? CallAudioState.ROUTE_EARPIECE
                : CallAudioState.ROUTE_SPEAKER;
        svc.setAudioRoute(next);
        pushUpdateStatic(svc);
    }

    public static void toggleBluetooth() {
        DIOSInCallService svc = activeService;
        if (svc == null || svc.getCallAudioState() == null) {
            return;
        }
        int cur = svc.getCallAudioState().getRoute();
        int next = (cur == CallAudioState.ROUTE_BLUETOOTH)
                ? CallAudioState.ROUTE_EARPIECE
                : CallAudioState.ROUTE_BLUETOOTH;
        svc.setAudioRoute(next);
        pushUpdateStatic(svc);
    }

    private static void pushUpdateStatic(DIOSInCallService svc) {
        if (currentCall != null) {
            svc.pushUpdate(currentCall);
        }
    }

    private void pushUpdate(Call call) {
        DIOSBridgeHub hub = DIOSBridgeHub.getIfCreated();
        if (hub == null) {
            return;
        }
        String phase = switch (call.getState()) {
            case Call.STATE_RINGING -> "Ringing";
            case Call.STATE_ACTIVE, Call.STATE_DIALING, Call.STATE_CONNECTING -> "Active";
            default -> "Idle";
        };
        String peer = "";
        if (call.getDetails() != null && call.getDetails().getHandle() != null) {
            peer = call.getDetails().getHandle().getSchemeSpecificPart();
        }
        CallAudioState audio = getCallAudioState();
        boolean muted = audio != null && audio.isMuted();
        boolean speaker = audio != null && audio.getRoute() == CallAudioState.ROUTE_SPEAKER;
        boolean bt = audio != null && audio.getRoute() == CallAudioState.ROUTE_BLUETOOTH;
        hub.updateCallSnapshot(phase, peer, 0, muted, speaker, bt);
    }
}
