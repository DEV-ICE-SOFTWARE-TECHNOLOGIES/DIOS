package org.dios.bridge;

import android.app.WallpaperManager;
import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.drawable.AdaptiveIconDrawable;
import android.graphics.drawable.BitmapDrawable;
import android.graphics.drawable.Drawable;
import android.os.Build;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Caches real installed app icons (96×96 RGBA8) and the active system wallpaper
 * in device-protected cache storage using the compact zero-dependency {@code DRGB}
 * binary format: {@code [b'D', b'R', b'G', b'B', width_u32_le, height_u32_le, rgba...]}.
 */
public final class DIOSAssetCache {
    private static final int ICON_SIZE_PX = 96;
    private static final int MAX_WALLPAPER_SHORT_PX = 540;
    private static final int MAX_WALLPAPER_LONG_PX = 1170;
    private static final int LEGACY_ICON_BG = Color.rgb(244, 241, 236);
    private static final byte[] MAGIC = new byte[]{'D', 'R', 'G', 'B'};

    private final File baseDir;
    private final File iconsDir;
    private final Map<String, String> cachedIcons = new ConcurrentHashMap<>();
    private volatile int lastWallpaperId = Integer.MIN_VALUE;
    private volatile String lastWallpaperPath;

    public DIOSAssetCache(Context context) {
        Context storageCtx = context.createDeviceProtectedStorageContext();
        File cacheRoot = storageCtx != null ? storageCtx.getCacheDir() : context.getCacheDir();
        this.baseDir = new File(cacheRoot, "dios_assets");
        this.iconsDir = new File(this.baseDir, "icons");
        ensureDir(this.baseDir);
        ensureDir(this.iconsDir);
    }

    /**
     * Rasterizes and atomically caches an app icon as a 96×96 {@code DRGB} file.
     * Memoized per package for the lifetime of the bridge process.
     */
    public String cacheAppIcon(String pkg, Drawable drawable) {
        if (pkg == null || pkg.isEmpty() || drawable == null) {
            return null;
        }
        String existing = cachedIcons.get(pkg);
        if (existing != null && new File(existing).exists()) {
            return existing;
        }

        ensureDir(iconsDir);
        String safeName = sanitizeFilename(pkg) + ".rgba";
        File outFile = new File(iconsDir, safeName);

        try {
            Bitmap bmp = Bitmap.createBitmap(ICON_SIZE_PX, ICON_SIZE_PX, Bitmap.Config.ARGB_8888);
            Canvas canvas = new Canvas(bmp);
            boolean isAdaptive = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
                    && drawable instanceof AdaptiveIconDrawable;
            if (!isAdaptive) {
                canvas.drawColor(LEGACY_ICON_BG);
                int pad = Math.round(ICON_SIZE_PX * 0.14f);
                drawable.setBounds(pad, pad, ICON_SIZE_PX - pad, ICON_SIZE_PX - pad);
            } else {
                drawable.setBounds(0, 0, ICON_SIZE_PX, ICON_SIZE_PX);
            }
            drawable.draw(canvas);
            writeDrgbAtomic(outFile, bmp);
            bmp.recycle();

            String path = outFile.getAbsolutePath();
            cachedIcons.put(pkg, path);
            return path;
        } catch (Throwable ignored) {
            return null;
        }
    }

    /**
     * Extracts and atomically caches the system wallpaper when changed.
     * Returns {@code null} cleanly if the wallpaper is inaccessible or unset.
     */
    public String cacheSystemWallpaper(Context context) {
        if (context == null) {
            return null;
        }
        try {
            WallpaperManager wm = WallpaperManager.getInstance(context);
            if (wm == null) {
                return null;
            }
            int wpId = wm.getWallpaperId(WallpaperManager.FLAG_SYSTEM);
            if (wpId == lastWallpaperId
                    && lastWallpaperPath != null
                    && new File(lastWallpaperPath).exists()) {
                return lastWallpaperPath;
            }

            Drawable drawable = null;
            try {
                drawable = wm.getDrawable();
            } catch (RuntimeException ignored) {
            }
            if (drawable == null) {
                try {
                    drawable = wm.peekDrawable();
                } catch (RuntimeException ignored) {
                }
            }
            if (drawable == null) {
                return null;
            }

            Bitmap scaled = renderScaledWallpaperBitmap(drawable);
            if (scaled == null) {
                return null;
            }

            ensureDir(baseDir);
            File outFile = new File(baseDir, "wallpaper_" + wpId + ".rgba");
            writeDrgbAtomic(outFile, scaled);
            scaled.recycle();

            // Clean up stale wallpaper files from previous IDs
            File[] entries = baseDir.listFiles();
            if (entries != null) {
                for (File f : entries) {
                    String name = f.getName();
                    if (name.startsWith("wallpaper_")
                            && name.endsWith(".rgba")
                            && !f.equals(outFile)) {
                        //noinspection ResultOfMethodCallIgnored
                        f.delete();
                    }
                }
            }

            lastWallpaperId = wpId;
            lastWallpaperPath = outFile.getAbsolutePath();
            return lastWallpaperPath;
        } catch (Throwable ignored) {
            return null;
        }
    }

    private static Bitmap renderScaledWallpaperBitmap(Drawable drawable) {
        int srcW = drawable.getIntrinsicWidth();
        int srcH = drawable.getIntrinsicHeight();
        if (drawable instanceof BitmapDrawable bd && bd.getBitmap() != null) {
            Bitmap src = bd.getBitmap();
            if (!src.isRecycled()) {
                srcW = src.getWidth();
                srcH = src.getHeight();
            }
        }
        if (srcW <= 0 || srcH <= 0) {
            srcW = MAX_WALLPAPER_SHORT_PX;
            srcH = MAX_WALLPAPER_LONG_PX;
        }

        float scale;
        if (srcW <= srcH) {
            scale = Math.min(
                    MAX_WALLPAPER_SHORT_PX / (float) srcW,
                    MAX_WALLPAPER_LONG_PX / (float) srcH);
        } else {
            scale = Math.min(
                    MAX_WALLPAPER_LONG_PX / (float) srcW,
                    MAX_WALLPAPER_SHORT_PX / (float) srcH);
        }
        scale = Math.min(scale, 1.0f);
        int dstW = Math.max(1, Math.round(srcW * scale));
        int dstH = Math.max(1, Math.round(srcH * scale));

        Bitmap out = Bitmap.createBitmap(dstW, dstH, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(out);
        drawable.setBounds(0, 0, dstW, dstH);
        drawable.draw(canvas);
        return out;
    }

    private static void writeDrgbAtomic(File target, Bitmap bitmap) throws IOException {
        int w = bitmap.getWidth();
        int h = bitmap.getHeight();
        int pixelCount = w * h;
        int[] argb = new int[pixelCount];
        bitmap.getPixels(argb, 0, w, 0, 0, w, h);

        byte[] rgba = new byte[12 + pixelCount * 4];
        System.arraycopy(MAGIC, 0, rgba, 0, 4);
        writeU32Le(rgba, 4, w);
        writeU32Le(rgba, 8, h);

        int out = 12;
        for (int i = 0; i < pixelCount; i++) {
            int p = argb[i];
            rgba[out++] = (byte) ((p >>> 16) & 0xFF); // R
            rgba[out++] = (byte) ((p >>> 8) & 0xFF);  // G
            rgba[out++] = (byte) (p & 0xFF);          // B
            rgba[out++] = (byte) ((p >>> 24) & 0xFF); // A
        }

        File tmp = new File(target.getParentFile(), target.getName() + ".tmp");
        try (FileOutputStream fos = new FileOutputStream(tmp)) {
            fos.write(rgba);
            fos.flush();
        }
        //noinspection ResultOfMethodCallIgnored
        tmp.setReadable(true, false);
        if (!tmp.renameTo(target)) {
            //noinspection ResultOfMethodCallIgnored
            target.delete();
            if (!tmp.renameTo(target)) {
                //noinspection ResultOfMethodCallIgnored
                tmp.delete();
                throw new IOException("Failed to rename temp asset to " + target);
            }
        }
        //noinspection ResultOfMethodCallIgnored
        target.setReadable(true, false);
    }

    private static void writeU32Le(byte[] dst, int offset, int value) {
        dst[offset] = (byte) (value & 0xFF);
        dst[offset + 1] = (byte) ((value >>> 8) & 0xFF);
        dst[offset + 2] = (byte) ((value >>> 16) & 0xFF);
        dst[offset + 3] = (byte) ((value >>> 24) & 0xFF);
    }

    private static void ensureDir(File dir) {
        if (!dir.exists()) {
            //noinspection ResultOfMethodCallIgnored
            dir.mkdirs();
        }
        //noinspection ResultOfMethodCallIgnored
        dir.setReadable(true, false);
        //noinspection ResultOfMethodCallIgnored
        dir.setExecutable(true, false);
    }

    private static String sanitizeFilename(String pkg) {
        StringBuilder sb = new StringBuilder(pkg.length());
        for (int i = 0; i < pkg.length(); i++) {
            char c = pkg.charAt(i);
            if ((c >= 'a' && c <= 'z')
                    || (c >= 'A' && c <= 'Z')
                    || (c >= '0' && c <= '9')
                    || c == '.'
                    || c == '_'
                    || c == '-') {
                sb.append(c);
            } else {
                sb.append('_');
            }
        }
        return sb.toString();
    }
}
