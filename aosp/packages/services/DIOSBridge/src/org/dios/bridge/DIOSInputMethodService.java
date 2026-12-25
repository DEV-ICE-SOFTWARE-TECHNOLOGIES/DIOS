package org.dios.bridge;

import android.inputmethodservice.InputMethodService;
import android.view.KeyEvent;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;

/**
 * Headless {@link InputMethodService} bridge forwarding {@code DIOSIME} text/key
 * commands from {@code DIOSShell} to the focused Android {@link InputConnection}.
 */
public final class DIOSInputMethodService extends InputMethodService {
    private static volatile DIOSInputMethodService activeIme;

    @Override
    public void onCreate() {
        super.onCreate();
        activeIme = this;
    }

    @Override
    public void onDestroy() {
        if (activeIme == this) {
            activeIme = null;
        }
        super.onDestroy();
    }

    @Override
    public View onCreateInputView() {
        // Headless: DIOSIME renders inside Rust DIOSShell, not an Android XML keyboard view.
        return new View(this);
    }

    @Override
    public void onWindowShown() {
        super.onWindowShown();
        DIOSBridgeHub hub = DIOSBridgeHub.getIfCreated();
        if (hub != null) {
            hub.pushImeVisibility(true);
        }
    }

    @Override
    public void onWindowHidden() {
        super.onWindowHidden();
        DIOSBridgeHub hub = DIOSBridgeHub.getIfCreated();
        if (hub != null) {
            hub.pushImeVisibility(false);
        }
    }

    public static void commitText(String text) {
        DIOSInputMethodService ime = activeIme;
        if (ime == null || text == null) {
            return;
        }
        InputConnection ic = ime.getCurrentInputConnection();
        if (ic != null) {
            ic.commitText(text, 1);
        }
    }

    public static void sendBackspace() {
        DIOSInputMethodService ime = activeIme;
        if (ime == null) {
            return;
        }
        InputConnection ic = ime.getCurrentInputConnection();
        if (ic != null) {
            ic.deleteSurroundingText(1, 0);
        }
    }

    public static void sendEnter() {
        DIOSInputMethodService ime = activeIme;
        if (ime == null) {
            return;
        }
        InputConnection ic = ime.getCurrentInputConnection();
        if (ic != null) {
            ic.performEditorAction(EditorInfo.IME_ACTION_DONE);
            ic.sendKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_ENTER));
            ic.sendKeyEvent(new KeyEvent(KeyEvent.ACTION_UP, KeyEvent.KEYCODE_ENTER));
        }
    }

    public static void hideIme() {
        DIOSInputMethodService ime = activeIme;
        if (ime != null) {
            ime.requestHideSelf(0);
        }
    }
}
