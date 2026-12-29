//! DIOSIME: Responsive IBM Carbon virtual keyboard (Portrait, Landscape & Split-Tablet).

use dios_motion::{M3Spring, Spring1D};
use dios_tokens::{FontFace, HAIRLINE_WIDTH, MotionMode, Palette, Rect, TypeScale, ViewportPreset};
use dios_widgets::{ButtonVariant, Canvas, CarbonButton, TextAlign};

use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImeLayer {
    #[default]
    AlphaLower,
    AlphaUpper,
    Symbols,
}

#[derive(Debug, Clone)]
pub struct ImeState {
    pub visible: bool,
    pub layer: ImeLayer,
    pub split_tablet: bool,
    pub clipboard: Vec<String>,
    pub open_spring: Spring1D,
}

impl Default for ImeState {
    fn default() -> Self {
        Self {
            visible: false,
            layer: ImeLayer::AlphaLower,
            split_tablet: true,
            clipboard: vec!["DIOS-LAB-6E".to_string(), "1234".to_string()],
            open_spring: Spring1D::settled(0.0, M3Spring::StandardSpatialFast.params()),
        }
    }
}

impl ImeState {
    pub fn tick(&mut self, dt_sec: f32, mode: MotionMode) {
        let target = if self.visible { 1.0 } else { 0.0 };
        self.open_spring.params = M3Spring::StandardSpatialFast.resolve(mode);
        self.open_spring.set_target(target);
        if mode == MotionMode::Reduced {
            self.open_spring.snap(target);
        } else {
            self.open_spring.step_with_mode(dt_sec, mode);
        }
    }

    pub fn has_active_animations(&self) -> bool {
        !self.open_spring.is_settled()
    }
    pub fn height_for_viewport(&self, vp: ViewportPreset) -> f32 {
        if !self.visible {
            return 0.0;
        }
        match vp {
            ViewportPreset::PhonePortrait => 228.0,
            ViewportPreset::PhoneLandscape => 156.0,
            ViewportPreset::Tablet => 220.0,
        }
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    pub fn toggle_shift(&mut self) {
        self.layer = match self.layer {
            ImeLayer::AlphaLower => ImeLayer::AlphaUpper,
            ImeLayer::AlphaUpper => ImeLayer::AlphaLower,
            ImeLayer::Symbols => ImeLayer::AlphaUpper,
        };
    }

    pub fn toggle_symbols(&mut self) {
        self.layer = match self.layer {
            ImeLayer::Symbols => ImeLayer::AlphaLower,
            _ => ImeLayer::Symbols,
        };
    }
}

pub fn render_dios_ime(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    vp: ViewportPreset,
    ime: &ImeState,
    hits: &mut Vec<HitRegion>,
) {
    let t = if ime.visible && ime.open_spring.value <= 0.001 && ime.open_spring.target <= 0.001 {
        1.0
    } else {
        ime.open_spring.value.clamp(0.0, 1.0)
    };
    if !ime.visible && t <= 0.02 {
        return;
    }
    let ime_h = match vp {
        ViewportPreset::PhonePortrait => 228.0,
        ViewportPreset::PhoneLandscape => 156.0,
        ViewportPreset::Tablet => 220.0,
    };
    let area = metrics.content_area;
    let ime_rect = Rect::new(area.x, area.y + area.h - ime_h * t, area.w, ime_h);

    canvas.fill_rect(ime_rect, pal.shell_header);
    canvas.stroke_line(
        ime_rect.x,
        ime_rect.y,
        ime_rect.x + ime_rect.w,
        ime_rect.y,
        HAIRLINE_WIDTH,
        pal.interactive,
    );
    hits.push(HitRegion {
        rect: ime_rect,
        action: HitAction::NoOp,
    });

    // Top utility & clipboard strip
    let strip_h = 30.0;
    let clip_label = ime
        .clipboard
        .first()
        .map(|s| format!("PASTE: {s}"))
        .unwrap_or_else(|| "CLIPBOARD".to_string());
    let clip_rect = Rect::new(ime_rect.x + 8.0, ime_rect.y + 4.0, 150.0, strip_h - 6.0);
    CarbonButton::new(clip_rect, &clip_label, ButtonVariant::Ghost).render(canvas, pal);
    hits.push(HitRegion {
        rect: clip_rect,
        action: HitAction::ImePasteClipboard,
    });

    if vp == ViewportPreset::Tablet {
        let split_rect = Rect::new(
            ime_rect.x + ime_rect.w - 168.0,
            ime_rect.y + 4.0,
            82.0,
            strip_h - 6.0,
        );
        CarbonButton::new(
            split_rect,
            if ime.split_tablet { "SPLIT" } else { "WIDE" },
            ButtonVariant::Secondary,
        )
        .render(canvas, pal);
        hits.push(HitRegion {
            rect: split_rect,
            action: HitAction::ImeToggleSplit,
        });
    }

    let hide_rect = Rect::new(
        ime_rect.x + ime_rect.w - 78.0,
        ime_rect.y + 4.0,
        70.0,
        strip_h - 6.0,
    );
    CarbonButton::new(hide_rect, "HIDE", ButtonVariant::Secondary).render(canvas, pal);
    hits.push(HitRegion {
        rect: hide_rect,
        action: HitAction::ImeHide,
    });

    let rows: [&[&str]; 3] = match ime.layer {
        ImeLayer::AlphaLower => [
            &["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"],
            &["a", "s", "d", "f", "g", "h", "j", "k", "l"],
            &["z", "x", "c", "v", "b", "n", "m"],
        ],
        ImeLayer::AlphaUpper => [
            &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
            &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
            &["Z", "X", "C", "V", "B", "N", "M"],
        ],
        ImeLayer::Symbols => [
            &["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
            &["-", "/", ":", ";", "(", ")", "$", "&", "@"],
            &[".", ",", "?", "!", "'", "+", "="],
        ],
    };

    let keys_y = ime_rect.y + strip_h + 4.0;
    let avail_h = (ime_h - strip_h - 10.0).max(96.0);
    let row_h = ((avail_h - 12.0) / 4.0).clamp(22.0, 44.0);
    let is_split = vp == ViewportPreset::Tablet && ime.split_tablet;

    for (r_idx, row) in rows.iter().enumerate() {
        let y = keys_y + r_idx as f32 * (row_h + 4.0);
        if is_split {
            let split_gap = 180.0;
            let half_w = (ime_rect.w - 24.0 - split_gap) * 0.5;
            let mid = row.len().div_ceil(2);
            let (left_keys, right_keys) = row.split_at(mid);
            render_key_slice(
                canvas,
                pal,
                Rect::new(ime_rect.x + 8.0, y, half_w, row_h),
                left_keys,
                hits,
            );
            render_key_slice(
                canvas,
                pal,
                Rect::new(ime_rect.x + ime_rect.w - half_w - 8.0, y, half_w, row_h),
                right_keys,
                hits,
            );
        } else {
            let inset = if r_idx == 1 { 14.0 } else { 8.0 };
            render_key_slice(
                canvas,
                pal,
                Rect::new(ime_rect.x + inset, y, ime_rect.w - inset * 2.0, row_h),
                row,
                hits,
            );
        }
    }

    // Bottom action row: Shift | ?123 | SPACE | BKSP | ENTER
    let bot_y = keys_y + 3.0 * (row_h + 4.0);
    let w = ime_rect.w - 16.0;
    let x0 = ime_rect.x + 8.0;
    let shift_w = (w * 0.14).clamp(44.0, 78.0);
    let sym_w = (w * 0.14).clamp(44.0, 78.0);
    let bksp_w = (w * 0.15).clamp(48.0, 84.0);
    let enter_w = (w * 0.16).clamp(52.0, 92.0);
    let space_w = (w - shift_w - sym_w - bksp_w - enter_w - 16.0).max(80.0);

    let btns = [
        (
            shift_w,
            "SHIFT",
            HitAction::ImeToggleShift,
            ButtonVariant::Secondary,
        ),
        (
            sym_w,
            "?123",
            HitAction::ImeToggleSymbols,
            ButtonVariant::Secondary,
        ),
        (
            space_w,
            "DIOSIME SPACE",
            HitAction::ImeChar(' '),
            ButtonVariant::Ghost,
        ),
        (
            bksp_w,
            "BKSP",
            HitAction::ImeBackspace,
            ButtonVariant::Secondary,
        ),
        (
            enter_w,
            "ENTER",
            HitAction::ImeEnter,
            ButtonVariant::Primary,
        ),
    ];
    let mut bx = x0;
    for (bw, label, action, variant) in btns {
        let r = Rect::new(bx, bot_y, bw, row_h);
        CarbonButton::new(r, label, variant).render(canvas, pal);
        hits.push(HitRegion { rect: r, action });
        bx += bw + 4.0;
    }
}

fn render_key_slice(
    canvas: &mut Canvas,
    pal: &Palette,
    bounds: Rect,
    keys: &[&str],
    hits: &mut Vec<HitRegion>,
) {
    if keys.is_empty() {
        return;
    }
    let gap = 4.0;
    let kw = (bounds.w - gap * (keys.len() as f32 - 1.0)) / keys.len() as f32;
    for (i, label) in keys.iter().enumerate() {
        let kr = Rect::new(bounds.x + i as f32 * (kw + gap), bounds.y, kw, bounds.h);
        canvas.fill_rect(kr, pal.layer_01);
        canvas.stroke_rect(kr, HAIRLINE_WIDTH, pal.border_strong);
        canvas.draw_text(
            kr,
            *label,
            FontFace::PlexMonoRegular,
            TypeScale::BODY,
            pal.text_primary,
            TextAlign::Center,
        );
        if let Some(ch) = label.chars().next() {
            hits.push(HitRegion {
                rect: kr,
                action: HitAction::ImeChar(ch),
            });
        }
    }
}
