package org.dios.bridge;

import android.annotation.SuppressLint;
import android.content.Context;
import android.graphics.PixelFormat;
import android.os.Handler;
import android.os.Looper;
import android.util.DisplayMetrics;
import android.util.Log;
import android.view.Choreographer;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.WindowManager;

/**
 * Hosts a translucent {@link SurfaceView} attached to {@link WindowManager}
 * and driven by native Rust {@code ASurfaceControl} + {@code wgpu} rendering
 * for Honeycomb-Bar, Statusbar, Lockscreen, Panels, and InCall overlays.
 */
public final class DIOSOverlaySurfaceHost implements SurfaceHolder.Callback, Choreographer.FrameCallback {
    private static final String TAG = "DIOSOverlaySurfaceHost";
    private static final int FLAG_INTERACTIVE_FULLSCREEN = 1 << 1;
    private static final int FLAG_LOCKSCREEN = 1 << 2;
    private static final int FLAG_NEEDS_ANIMATION_FRAME = 1 << 3;
    private static final long IDLE_POLL_MS = 250L;

    private static final boolean NATIVE_LOADED;

    static {
        boolean loaded = false;
        try {
            System.loadLibrary("dios_android");
            loaded = true;
        } catch (UnsatisfiedLinkError e) {
            Log.w(TAG, "libdios_android not loaded; overlay host running in no-op mode", e);
        }
        NATIVE_LOADED = loaded;
    }

    private final Context context;
    private final WindowManager windowManager;
    private final Handler mainHandler = new Handler(Looper.getMainLooper());
    private SurfaceView surfaceView;
    private WindowManager.LayoutParams layoutParams;
    private long nativeHandle;
    private boolean attached;
    private boolean frameScheduled;
    private long lastFrameNanos;
    private int lastCompositeFlags = -1;
    private final Runnable idlePollRunnable = this::requestFrameInternal;

    public DIOSOverlaySurfaceHost(Context context) {
        this.context = context.getApplicationContext();
        this.windowManager = this.context.getSystemService(WindowManager.class);
    }

    public void attach() {
        if (attached || windowManager == null) {
            return;
        }
        surfaceView = new SurfaceView(context);
        surfaceView.setZOrderMediaOverlay(true);
        surfaceView.getHolder().setFormat(PixelFormat.TRANSLUCENT);
        surfaceView.getHolder().addCallback(this);
        surfaceView.setOnTouchListener((v, ev) -> {
            if (nativeHandle != 0 && NATIVE_LOADED) {
                try {
                    nativeDispatchTouch(nativeHandle, ev.getActionMasked(), ev.getX(), ev.getY());
                    requestFrame();
                } catch (Throwable t) {
                    Log.e(TAG, "nativeDispatchTouch failed", t);
                }
            }
            return (lastCompositeFlags & FLAG_INTERACTIVE_FULLSCREEN) != 0
                    || ev.getActionMasked() == MotionEvent.ACTION_DOWN;
        });

        int[] windowTypes = new int[] {
                WindowManager.LayoutParams.TYPE_NOTIFICATION_SHADE,
                WindowManager.LayoutParams.TYPE_STATUS_BAR,
                WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY
        };

        for (int type : windowTypes) {
            layoutParams = new WindowManager.LayoutParams(
                    WindowManager.LayoutParams.MATCH_PARENT,
                    WindowManager.LayoutParams.MATCH_PARENT,
                    type,
                    WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN
                            | WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS
                            | WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE
                            | WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE
                            | WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED,
                    PixelFormat.TRANSLUCENT);
            layoutParams.layoutInDisplayCutoutMode =
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS;
            layoutParams.setFitInsetsTypes(0);
            layoutParams.setTitle("DIOSOverlayHost");
            try {
                windowManager.addView(surfaceView, layoutParams);
                attached = true;
                Log.i(TAG, "Attached DIOSOverlaySurfaceHost with window type " + type);
                return;
            } catch (Throwable t) {
                Log.w(TAG, "Failed to attach overlay with window type " + type, t);
            }
        }
        surfaceView = null;
        layoutParams = null;
    }

    public void requestFrame() {
        if (Looper.myLooper() == Looper.getMainLooper()) {
            requestFrameInternal();
        } else {
            mainHandler.post(this::requestFrameInternal);
        }
    }

    private void requestFrameInternal() {
        if (!attached || nativeHandle == 0 || !NATIVE_LOADED || frameScheduled) {
            return;
        }
        mainHandler.removeCallbacks(idlePollRunnable);
        frameScheduled = true;
        Choreographer.getInstance().postFrameCallback(this);
    }

    public void detach() {
        mainHandler.removeCallbacks(idlePollRunnable);
        Choreographer.getInstance().removeFrameCallback(this);
        frameScheduled = false;
        if (nativeHandle != 0 && NATIVE_LOADED) {
            try {
                nativeDestroyOverlay(nativeHandle);
            } catch (Throwable t) {
                Log.e(TAG, "nativeDestroyOverlay failed in detach", t);
            }
            nativeHandle = 0;
        }
        if (attached && windowManager != null && surfaceView != null) {
            try {
                windowManager.removeViewImmediate(surfaceView);
            } catch (Throwable ignored) {
            }
        }
        attached = false;
        surfaceView = null;
        layoutParams = null;
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        if (!NATIVE_LOADED) {
            return;
        }
        DisplayMetrics dm = context.getResources().getDisplayMetrics();
        int width = Math.max(1, holder.getSurfaceFrame().width());
        int height = Math.max(1, holder.getSurfaceFrame().height());
        try {
            nativeHandle = nativeCreateOverlay(holder.getSurface(), width, height, dm.densityDpi);
        } catch (Throwable t) {
            Log.e(TAG, "nativeCreateOverlay failed", t);
            nativeHandle = 0;
        }
        if (nativeHandle != 0) {
            lastFrameNanos = System.nanoTime();
            requestFrame();
        }
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
        if (nativeHandle != 0 && NATIVE_LOADED) {
            DisplayMetrics dm = context.getResources().getDisplayMetrics();
            try {
                nativeResizeOverlay(
                        nativeHandle, Math.max(1, width), Math.max(1, height), dm.densityDpi);
                requestFrame();
            } catch (Throwable t) {
                Log.e(TAG, "nativeResizeOverlay failed", t);
            }
        }
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        mainHandler.removeCallbacks(idlePollRunnable);
        Choreographer.getInstance().removeFrameCallback(this);
        frameScheduled = false;
        if (nativeHandle != 0 && NATIVE_LOADED) {
            try {
                nativeDestroyOverlay(nativeHandle);
            } catch (Throwable t) {
                Log.e(TAG, "nativeDestroyOverlay failed in surfaceDestroyed", t);
            }
            nativeHandle = 0;
        }
    }

    @Override
    public void doFrame(long frameTimeNanos) {
        frameScheduled = false;
        if (!attached || nativeHandle == 0 || !NATIVE_LOADED) {
            return;
        }
        float dt = lastFrameNanos == 0
                ? 0.016f
                : Math.max(0.001f, Math.min(0.05f, (frameTimeNanos - lastFrameNanos) / 1e9f));
        lastFrameNanos = frameTimeNanos;

        int flags;
        try {
            flags = nativeRenderFrame(nativeHandle, dt);
        } catch (Throwable t) {
            Log.e(TAG, "nativeRenderFrame failed", t);
            return;
        }
        updateWindowFlags(flags);

        if ((flags & FLAG_NEEDS_ANIMATION_FRAME) != 0) {
            requestFrameInternal();
        } else {
            mainHandler.removeCallbacks(idlePollRunnable);
            mainHandler.postDelayed(idlePollRunnable, IDLE_POLL_MS);
        }
    }

    @SuppressLint("RtlHardcoded")
    @SuppressWarnings("deprecation")
    private void updateWindowFlags(int flags) {
        if (flags == lastCompositeFlags || !attached || windowManager == null
                || surfaceView == null || layoutParams == null) {
            return;
        }
        lastCompositeFlags = flags;
        boolean interactiveFullscreen = (flags & FLAG_INTERACTIVE_FULLSCREEN) != 0;
        boolean lockscreenActive = (flags & FLAG_LOCKSCREEN) != 0;
        int nextFlags = WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN
                | WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS
                | WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED;
        if (lockscreenActive) {
            nextFlags |= WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED;
        }
        if (!interactiveFullscreen) {
            nextFlags |= WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE
                    | WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE;
        }
        if (layoutParams.flags != nextFlags) {
            layoutParams.flags = nextFlags;
            try {
                windowManager.updateViewLayout(surfaceView, layoutParams);
            } catch (Throwable ignored) {
            }
        }
    }

    private static native long nativeCreateOverlay(
            Surface surface, int width, int height, int densityDpi);

    private static native void nativeResizeOverlay(
            long handle, int width, int height, int densityDpi);

    private static native int nativeRenderFrame(long handle, float dtSec);

    private static native void nativeDispatchTouch(long handle, int action, float x, float y);

    private static native void nativeDestroyOverlay(long handle);
}
