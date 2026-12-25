//! Embedded IBM Plex Sans & IBM Plex Mono typography tokens (OFL 1.1) and text measurement.

use std::sync::OnceLock;

use fontdue::{Font, FontSettings};
use serde::{Deserialize, Serialize};

static PLEX_LIGHT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexSans-Light.ttf");
static PLEX_REGULAR_BYTES: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexSans-Regular.ttf");
static PLEX_MEDIUM_BYTES: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexSans-Medium.ttf");
static PLEX_MONO_BYTES: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexMono-Regular.ttf");

/// Available embedded IBM Plex font faces.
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
}

/// Raw embedded TrueType font bytes for `fontdue` and Android bridges.
pub const fn embedded_font_bytes(face: FontFace) -> &'static [u8] {
    match face {
        FontFace::PlexSansLight => PLEX_LIGHT_BYTES,
        FontFace::PlexSansRegular => PLEX_REGULAR_BYTES,
        FontFace::PlexSansMedium => PLEX_MEDIUM_BYTES,
        FontFace::PlexMonoRegular => PLEX_MONO_BYTES,
    }
}

struct FontBank {
    light: Font,
    regular: Font,
    medium: Font,
    mono: Font,
}

fn bank() -> &'static FontBank {
    static BANK: OnceLock<FontBank> = OnceLock::new();
    BANK.get_or_init(|| {
        let cfg = FontSettings {
            scale: 48.0,
            ..FontSettings::default()
        };
        FontBank {
            light: Font::from_bytes(PLEX_LIGHT_BYTES, cfg).expect("valid IBMPlexSans-Light.ttf"),
            regular: Font::from_bytes(PLEX_REGULAR_BYTES, cfg)
                .expect("valid IBMPlexSans-Regular.ttf"),
            medium: Font::from_bytes(PLEX_MEDIUM_BYTES, cfg).expect("valid IBMPlexSans-Medium.ttf"),
            mono: Font::from_bytes(PLEX_MONO_BYTES, cfg).expect("valid IBMPlexMono-Regular.ttf"),
        }
    })
}

fn get_font(face: FontFace) -> &'static Font {
    let b = bank();
    match face {
        FontFace::PlexSansLight => &b.light,
        FontFace::PlexSansRegular => &b.regular,
        FontFace::PlexSansMedium => &b.medium,
        FontFace::PlexMonoRegular => &b.mono,
    }
}

/// IBM Carbon typographic scale in logical dp.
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

/// Recommended IBM Carbon line height (~1.36x leading).
pub fn line_height(px_size: f32) -> f32 {
    (px_size * 1.36).round()
}

/// Measure single-line UTF-8 advance width in logical pixels using kerning.
pub fn measure_text(text: &str, face: FontFace, px_size: f32) -> f32 {
    let font = get_font(face);
    let px = px_size.max(6.0);
    let mut width = 0.0f32;
    let mut prev: Option<char> = None;
    for ch in text.chars() {
        if let Some(p) = prev
            && let Some(kern) = font.horizontal_kern(p, ch, px)
        {
            width += kern;
        }
        width += font.metrics(ch, px).advance_width;
        prev = Some(ch);
    }
    width
}

/// Truncate text with `...` so it fits strictly within `max_width` logical pixels.
pub fn truncate_to_width(text: &str, face: FontFace, px_size: f32, max_width: f32) -> String {
    if max_width <= 0.0 {
        return String::new();
    }
    if measure_text(text, face, px_size) <= max_width {
        return text.to_string();
    }
    let dots = "...";
    let dots_w = measure_text(dots, face, px_size);
    let budget = (max_width - dots_w).max(0.0);
    let font = get_font(face);
    let px = px_size.max(6.0);
    let mut out = String::new();
    let mut cur = 0.0f32;
    let mut prev: Option<char> = None;
    for ch in text.chars() {
        let kern = prev
            .and_then(|p| font.horizontal_kern(p, ch, px))
            .unwrap_or(0.0);
        let adv = font.metrics(ch, px).advance_width;
        if cur + kern + adv > budget {
            break;
        }
        cur += kern + adv;
        out.push(ch);
        prev = Some(ch);
    }
    out.push_str(dots);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_embedded_ibm_plex_fonts_parse_and_measure() {
        for face in FontFace::ALL {
            let bytes = embedded_font_bytes(face);
            assert!(
                !bytes.is_empty(),
                "font bytes for {:?} must not be empty",
                face
            );
            let font = Font::from_bytes(bytes, FontSettings::default())
                .expect("embedded IBM Plex TTF must parse");
            let (metrics, _) = font.rasterize('D', 16.0);
            assert!(metrics.advance_width > 0.0);
            assert!(measure_text("DIOS", face, 14.0) > 0.0);
        }
        let trunc = truncate_to_width(
            "Very long settings label",
            FontFace::PlexSansRegular,
            14.0,
            50.0,
        );
        assert!(trunc.ends_with("..."));
        assert!(measure_text(&trunc, FontFace::PlexSansRegular, 14.0) <= 50.5);
    }
}
