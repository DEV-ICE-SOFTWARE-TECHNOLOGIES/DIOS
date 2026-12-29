//! Embedded typography tokens, `cosmic-text` measurement, and Pixel 17 / M3E type scales.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use cosmic_text::fontdb::{Database, Source};
use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight, Wrap};
use serde::{Deserialize, Serialize};

static PLEX_LIGHT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexSans-Light.ttf");
static PLEX_REGULAR_BYTES: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexSans-Regular.ttf");
static PLEX_MEDIUM_BYTES: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexSans-Medium.ttf");
static PLEX_MONO_BYTES: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexMono-Regular.ttf");

/// Available embedded font faces (with `cosmic-text` shaping & fallback support).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FontFace {
    PlexSansLight,
    PlexSansRegular,
    PlexSansMedium,
    PlexMonoRegular,
}

impl FontFace {
    pub const ALL: [FontFace; 4] = [
        FontFace::PlexSansLight,
        FontFace::PlexSansRegular,
        FontFace::PlexSansMedium,
        FontFace::PlexMonoRegular,
    ];

    pub const fn id(self) -> u8 {
        match self {
            FontFace::PlexSansLight => 0,
            FontFace::PlexSansRegular => 1,
            FontFace::PlexSansMedium => 2,
            FontFace::PlexMonoRegular => 3,
        }
    }

    pub const fn weight(self) -> Weight {
        match self {
            FontFace::PlexSansLight => Weight::LIGHT,
            FontFace::PlexSansRegular | FontFace::PlexMonoRegular => Weight::NORMAL,
            FontFace::PlexSansMedium => Weight::MEDIUM,
        }
    }

    pub const fn family(self) -> Family<'static> {
        match self {
            FontFace::PlexMonoRegular => Family::Monospace,
            _ => Family::SansSerif,
        }
    }
}

/// Raw embedded TrueType font bytes (fallback only when system AOSP/OS fonts are unavailable).
pub const fn embedded_font_bytes(face: FontFace) -> &'static [u8] {
    match face {
        FontFace::PlexSansLight => PLEX_LIGHT_BYTES,
        FontFace::PlexSansRegular => PLEX_REGULAR_BYTES,
        FontFace::PlexSansMedium => PLEX_MEDIUM_BYTES,
        FontFace::PlexMonoRegular => PLEX_MONO_BYTES,
    }
}

/// Selects and loads system fonts cleanly:
/// - Android: `/product/fonts/GoogleSansFlex*` / `GoogleSans*` (if present via AURA-GApps),
///   then Clean AOSP 17 `/system/fonts/RobotoFlex-Regular.ttf` / `Roboto-*` / `DroidSansMono.ttf`.
/// - Desktop: Clean AOSP 17 `RobotoFlex-Regular.ttf` (via `DIOS_AOSP_ROOT` or `aosp-src/`),
///   then system Roboto/Noto/DejaVu, embedded fallback only in bare containers.
pub fn load_default_system_fonts(db: &mut Database, include_emoji: bool) {
    let mut loaded_any = false;

    let mut try_load = |path: &std::path::Path| {
        if path.is_file() && db.load_font_file(path).is_ok() {
            loaded_any = true;
        }
    };

    if cfg!(target_os = "android") {
        let android_candidates = [
            "/product/fonts/GoogleSansFlex-Regular.ttf",
            "/product/fonts/GoogleSans-Regular.ttf",
            "/product/fonts/GoogleSans-Italic.ttf",
            "/system/fonts/RobotoFlex-Regular.ttf",
            "/system/fonts/Roboto-Regular.ttf",
            "/system/fonts/Roboto-Medium.ttf",
            "/system/fonts/Roboto-Light.ttf",
            "/system/fonts/Roboto-Bold.ttf",
            "/system/fonts/RobotoStatic-Regular.ttf",
            "/system/fonts/DroidSansMono.ttf",
            "/system/fonts/DroidSansFallback.ttf",
        ];
        for path_str in android_candidates {
            try_load(std::path::Path::new(path_str));
        }
    } else {
        // Host desktop: prefer Clean AOSP 17 RobotoFlex-Regular.ttf so heatmap renders match Android 1:1.
        if let Ok(aosp_root) = std::env::var("DIOS_AOSP_ROOT") {
            let p = std::path::PathBuf::from(aosp_root)
                .join("external/roboto-flex-fonts/RobotoFlex-Regular.ttf");
            try_load(&p);
        }
        let manifest_aosp = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../aosp-src/external/roboto-flex-fonts/RobotoFlex-Regular.ttf");
        try_load(&manifest_aosp);
        if let Ok(home) = std::env::var("HOME") {
            let p = std::path::PathBuf::from(home)
                .join("DIOS/aosp-src/external/roboto-flex-fonts/RobotoFlex-Regular.ttf");
            try_load(&p);
        }
        let desktop_candidates = [
            "/usr/share/fonts/truetype/roboto/Roboto-Regular.ttf",
            "/usr/share/fonts/truetype/roboto/Roboto-Medium.ttf",
            "/usr/share/fonts/truetype/roboto/Roboto-Light.ttf",
            "/usr/share/fonts/truetype/roboto/Roboto-Bold.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Medium.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ];
        for path_str in desktop_candidates {
            try_load(std::path::Path::new(path_str));
        }
    }

    if include_emoji {
        let emoji_candidates: &[&str] = if cfg!(target_os = "android") {
            &["/system/fonts/NotoColorEmoji.ttf"]
        } else {
            &[
                "/usr/share/fonts/noto/NotoColorEmoji.ttf",
                "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
            ]
        };
        for path_str in emoji_candidates {
            let p = std::path::Path::new(path_str);
            if p.is_file() {
                let _ = db.load_font_file(p);
            }
        }
    }

    if !loaded_any {
        for face in FontFace::ALL {
            db.load_font_source(Source::Binary(std::sync::Arc::new(embedded_font_bytes(
                face,
            ))));
        }
    }

    let has_family = |name: &str| {
        db.faces()
            .any(|f| f.families.iter().any(|(fam, _)| fam == name))
    };

    // Prefer Pixel Google Sans Flex -> Google Sans -> Clean AOSP 17 Roboto Flex -> Roboto.
    let sans = if has_family("Google Sans Flex") {
        "Google Sans Flex"
    } else if has_family("Google Sans") {
        "Google Sans"
    } else if has_family("Roboto Flex") {
        "Roboto Flex"
    } else if has_family("Roboto") {
        "Roboto"
    } else if has_family("RobotoStatic") {
        "RobotoStatic"
    } else if has_family("Noto Sans") {
        "Noto Sans"
    } else if has_family("DejaVu Sans") {
        "DejaVu Sans"
    } else {
        "IBM Plex Sans"
    };
    let mono = if has_family("Droid Sans Mono") {
        "Droid Sans Mono"
    } else if has_family("DejaVu Sans Mono") {
        "DejaVu Sans Mono"
    } else if has_family("Noto Sans Mono") {
        "Noto Sans Mono"
    } else {
        "IBM Plex Mono"
    };
    db.set_sans_serif_family(sans);
    db.set_monospace_family(mono);
}

fn measure_font_system() -> &'static Mutex<FontSystem> {
    static FS: OnceLock<Mutex<FontSystem>> = OnceLock::new();
    FS.get_or_init(|| {
        let mut db = Database::new();
        load_default_system_fonts(&mut db, false);
        Mutex::new(FontSystem::new_with_locale_and_db("en-US".to_string(), db))
    })
}

/// Legacy IBM Carbon typographic scale in logical dp (kept for Stufe-1 compatibility).
pub struct TypeScale;

impl TypeScale {
    pub const CLOCK_LOCKSCREEN: f32 = 60.0;
    pub const DISPLAY: f32 = 32.0;
    pub const HEADING_LG: f32 = 22.0;
    pub const HEADING_MD: f32 = 16.0;
    pub const BODY: f32 = 14.0;
    pub const LABEL: f32 = 12.0;
    pub const EYEBROW: f32 = 10.5;
    pub const BADGE: f32 = 10.5;
    pub const MONO_CLOCK: f32 = 28.0;
    pub const MONO_TELEMETRY: f32 = 11.5;
}

/// Stock Pixel Android 17 / Material 3 Expressive typography tokens (`01-design-tokens-spec.toml`).
pub struct M3TypeScale;

impl M3TypeScale {
    pub const BODY_FONT_FAMILY: &'static str = "sans-serif";
    pub const BODY_FONT_FAMILY_MEDIUM: &'static str = "sans-serif-medium";
    pub const FONT_SCALE_DEFAULT: f32 = 1.0;

    // Verified from SystemUIGoogle.apk
    pub const STATUS_BAR_CLOCK_SP: f32 = 14.0;
    pub const QS_TILE_LABEL_SP: f32 = 14.0;
    pub const LOCKSCREEN_SMALL_CLOCK_DP: f32 = 86.0;
    pub const LOCKSCREEN_LARGE_CLOCK_DP: f32 = 200.0;

    // Measured UI-XML text bounding-box heights
    pub const NOTIF_TITLE_BOX_HEIGHT_DP: f32 = 19.0;
    pub const NOTIF_BODY_BOX_HEIGHT_DP: f32 = 20.2;
    pub const SETTINGS_TITLE_BOX_HEIGHT_DP: f32 = 21.3;
    pub const SETTINGS_SUMMARY_BOX_MIN_DP: f32 = 16.4;
    pub const SETTINGS_SUMMARY_BOX_MAX_DP: f32 = 19.0;

    // Verified AOSP-17 M3E typescale (`SettingsLib/SettingsTheme/res/values-v36/styles_expressive.xml:19-248`)
    pub const DISPLAY_LARGE_SP: f32 = 57.0;
    pub const DISPLAY_MEDIUM_SP: f32 = 45.0;
    pub const DISPLAY_SMALL_SP: f32 = 36.0;
    pub const HEADLINE_LARGE_SP: f32 = 32.0;
    pub const HEADLINE_MEDIUM_SP: f32 = 28.0;
    pub const HEADLINE_SMALL_SP: f32 = 24.0;
    pub const TITLE_LARGE_SP: f32 = 22.0;
    pub const TITLE_MEDIUM_SP: f32 = 16.0;
    pub const TITLE_SMALL_SP: f32 = 14.0;
    pub const BODY_LARGE_SP: f32 = 16.0;
    pub const BODY_MEDIUM_SP: f32 = 14.0;
    pub const BODY_SMALL_SP: f32 = 12.0;
    pub const LABEL_LARGE_SP: f32 = 14.0;
    pub const LABEL_MEDIUM_SP: f32 = 12.0;
    pub const LABEL_SMALL_SP: f32 = 11.0;
    // Verified from `packages/apps/Settings/res/values/dimens.xml:72-102`
    pub const SETTINGS_SEARCH_BAR_SP: f32 = 20.0;

    pub const HEADLINE_SP: f32 = Self::HEADLINE_SMALL_SP;
    pub const TITLE_SP: f32 = 18.0;
    pub const BODY_SP: f32 = Self::BODY_MEDIUM_SP;
    pub const LABEL_SP: f32 = Self::LABEL_MEDIUM_SP;
}

/// Recommended line height (~1.36x leading).
pub fn line_height(px_size: f32) -> f32 {
    (px_size * 1.36).round()
}

type MeasureCacheMap = HashMap<(String, u8, u32), f32>;

fn measure_cache() -> &'static Mutex<MeasureCacheMap> {
    static CACHE: OnceLock<Mutex<MeasureCacheMap>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::with_capacity(512)))
}

/// Measure single-line UTF-8 advance width in logical pixels using `cosmic-text` shaping.
pub fn measure_text(text: &str, face: FontFace, px_size: f32) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let px = px_size.max(6.0);
    let key = (text.to_string(), face.id(), (px * 10.0).round() as u32);
    if let Ok(cache) = measure_cache().lock()
        && let Some(&cached) = cache.get(&key)
    {
        return cached;
    }
    let lh = line_height(px).max(px);
    let Ok(mut fs) = measure_font_system().lock() else {
        return text.chars().count() as f32 * px * 0.55;
    };
    let mut buffer = Buffer::new(&mut fs, Metrics::new(px, lh));
    buffer.set_wrap(Wrap::None);
    let attrs = Attrs::new().family(face.family()).weight(face.weight());
    buffer.set_text(text, &attrs, Shaping::Advanced, None);
    buffer.shape_until_scroll(&mut fs, false);
    let width = buffer
        .layout_runs()
        .next()
        .map(|run| run.line_w)
        .unwrap_or(0.0);
    if let Ok(mut cache) = measure_cache().lock() {
        if cache.len() >= 4096 {
            cache.clear();
        }
        cache.insert(key, width);
    }
    width
}

/// Truncate text with `...` so it fits strictly within `max_width` logical pixels.
pub fn truncate_to_width(text: &str, face: FontFace, px_size: f32, max_width: f32) -> String {
    if max_width <= 0.0 || text.is_empty() {
        return String::new();
    }
    if measure_text(text, face, px_size) <= max_width {
        return text.to_string();
    }
    let dots = "...";
    let dots_w = measure_text(dots, face, px_size);
    if dots_w >= max_width {
        return dots.to_string();
    }
    let budget = max_width - dots_w;
    let indices: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    let mut lo = 0usize;
    let mut hi = indices.len();
    let mut best = 0usize;
    while lo <= hi {
        let mid = (lo + hi) / 2;
        let end = indices.get(mid).copied().unwrap_or(text.len());
        if measure_text(&text[..end], face, px_size) <= budget {
            best = end;
            if mid == indices.len() {
                break;
            }
            lo = mid + 1;
        } else if mid == 0 {
            break;
        } else {
            hi = mid - 1;
        }
    }
    let mut out = String::with_capacity(best + dots.len());
    out.push_str(&text[..best]);
    out.push_str(dots);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_embedded_fonts_shape_and_measure_with_cosmic_text() {
        for face in FontFace::ALL {
            assert!(
                !embedded_font_bytes(face).is_empty(),
                "font bytes for {:?} must not be empty",
                face
            );
            assert!(measure_text("DIOS", face, 14.0) > 0.0);
        }
        let umlaut_w = measure_text("ÄÖÜäöüß · Einstellungen", FontFace::PlexSansRegular, 14.0);
        assert!(umlaut_w > 50.0);
        let unicode_w = measure_text("🔋 100% · 120 Hz", FontFace::PlexSansMedium, 14.0);
        assert!(unicode_w > 20.0);

        let trunc = truncate_to_width(
            "Very long settings label with Umlauts ÄÖÜ",
            FontFace::PlexSansRegular,
            14.0,
            60.0,
        );
        assert!(trunc.ends_with("..."));
        assert!(measure_text(&trunc, FontFace::PlexSansRegular, 14.0) <= 60.5);
        assert_eq!(M3TypeScale::STATUS_BAR_CLOCK_SP, 14.0);
        assert_eq!(M3TypeScale::LOCKSCREEN_LARGE_CLOCK_DP, 200.0);
    }
}
