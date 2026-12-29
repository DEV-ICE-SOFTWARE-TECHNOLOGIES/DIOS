//! Clean Material 24dp vector iconography emitted directly into `Canvas`.
//!
//! All shapes are optically centered inside a canonical `24×24` viewbox with
//! consistent stroke weights (`1.85dp` @ 24dp) and smooth SDF arcs/segments
//! matching AOSP 17 `SystemUI` and `Settings` VectorDrawables.

use dios_tokens::{Rect, Rgba};

use crate::canvas::Canvas;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CarbonIcon {
    // Core system & utility icons
    Dashboard,
    Modules,
    Rescue,
    Settings,
    Contrast,
    Rotate,
    Power,
    ArrowRight,
    ChevronRight,
    Checkmark,
    Warning,
    Chip,
    Storage,
    Shield,
    Orbit,
    Exit,
    Install,
    // DIOS OS system & hardware icons
    Home,
    Apps,
    Recents,
    Layers,
    Phone,
    Camera,
    Wifi,
    Bluetooth,
    Signal,
    Battery,
    Lock,
    Unlock,
    Fingerprint,
    Display,
    Audio,
    Sun,
    Volume,
    Flashlight,
    Airplane,
    Hotspot,
    Nfc,
    Moon,
    ChevronLeft,
    ChevronDown,
    Search,
    Close,
    Bell,
    Plus,
    Trash,
    Undo,
    Snooze,
    Send,
    Refresh,
    // Pixel 17 / Material 3 Expressive P1 system icons
    QuickShare,
    Wallet,
    BatterySaver,
    DoNotDisturb,
    EditGrid,
    History,
    NotifSettings,
    BrightnessAuto,
    BrightnessLow,
    BrightnessFull,
    ChargingBolt,
    ChevronUp,
    BluetoothOff,
    MobileData,
    Location,
    Gear,
    Alarm,
    Play,
    Pause,
    SkipPrev,
    SkipNext,
    Usb,
    AutoRotate,
    TorchLamp,
    // Pixel 17 / Material 3 Expressive P3 launcher & recents icons
    Mic,
    Lens,
    SparkleSearch,
    Screenshot,
    TextSelect,
    LocationOff,
    // Pixel 17 / Material 3 Expressive P4 overlay icons
    BellVibrate,
    BellOff,
    MusicNote,
    Sliders,
    EmergencyStar,
    Restart,
    Share,
    EditPen,
    CaptureMore,
    Captions,
    // Pixel 17 / Material 3 Expressive P5 settings icons
    Wrench,
    Devices,
    Palette,
    ArrowLeft,
    InfoCircle,
}

/// Draw a smooth circular arc polyline in logical coordinates using AA SDF segments.
#[allow(clippy::too_many_arguments)]
fn stroke_arc(
    canvas: &mut Canvas,
    cx: f32,
    cy: f32,
    radius: f32,
    start_deg: f32,
    end_deg: f32,
    steps: usize,
    sw: f32,
    color: Rgba,
) {
    let n = steps.max(2);
    let mut pts = Vec::with_capacity(n + 1);
    let start_rad = start_deg.to_radians();
    let span_rad = (end_deg - start_deg).to_radians();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let a = start_rad + span_rad * t;
        pts.push((cx + radius * a.cos(), cy + radius * a.sin()));
    }
    canvas.stroke_polyline(&pts, false, sw, color);
}

/// Emit a crisp Material 24dp vector icon mapped into `(x, y, size)`.
pub fn draw_icon(canvas: &mut Canvas, icon: CarbonIcon, x: f32, y: f32, size: f32, color: Rgba) {
    if crate::aosp_icons::vector_icon_index(icon).is_some() {
        canvas.draw_vector_icon(Rect::new(x, y, size, size), icon, color);
        return;
    }
    let s = size / 24.0;
    let sw = (1.85 * s).max(1.2);
    let tx = |vx: f32| x + vx * s;
    let ty = |vy: f32| y + vy * s;
    let rrect = |c: &mut Canvas, rx: f32, ry: f32, rw: f32, rh: f32, rad: f32| {
        c.stroke_rounded_rect(
            Rect::new(tx(rx), ty(ry), rw * s, rh * s),
            [rad * s; 4],
            sw,
            color,
        );
    };
    let line = |c: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32| {
        c.stroke_line(tx(x0), ty(y0), tx(x1), ty(y1), sw, color);
    };
    let poly = |c: &mut Canvas, raw: &[(f32, f32)], closed: bool| {
        let pts: Vec<(f32, f32)> = raw.iter().map(|&(px, py)| (tx(px), ty(py))).collect();
        c.stroke_polyline(&pts, closed, sw, color);
    };
    let arc = |c: &mut Canvas, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, steps: usize| {
        stroke_arc(c, tx(cx), ty(cy), r * s, a0, a1, steps, sw, color);
    };

    match icon {
        CarbonIcon::Dashboard => {
            rrect(canvas, 3.5, 3.5, 7.2, 7.2, 1.8);
            rrect(canvas, 13.3, 3.5, 7.2, 7.2, 1.8);
            rrect(canvas, 3.5, 13.3, 7.2, 7.2, 1.8);
            rrect(canvas, 13.3, 13.3, 7.2, 7.2, 1.8);
        }
        // Authentic AOSP 17 `ic_apps.xml` 3×3 dot grid
        CarbonIcon::Apps => {
            for ry in [6.0, 12.0, 18.0] {
                for rx in [6.0, 12.0, 18.0] {
                    canvas.fill_circle(tx(rx), ty(ry), 1.85 * s, color);
                }
            }
        }
        CarbonIcon::Modules => {
            poly(
                canvas,
                &[
                    (12.0, 3.0),
                    (20.0, 7.5),
                    (20.0, 16.5),
                    (12.0, 21.0),
                    (4.0, 16.5),
                    (4.0, 7.5),
                ],
                true,
            );
            poly(canvas, &[(4.0, 7.5), (12.0, 12.0), (20.0, 7.5)], false);
            line(canvas, 12.0, 12.0, 12.0, 21.0);
        }
        CarbonIcon::Rescue => {
            poly(
                canvas,
                &[
                    (3.0, 6.5),
                    (9.5, 6.5),
                    (11.5, 8.8),
                    (21.0, 8.8),
                    (21.0, 19.0),
                    (3.0, 19.0),
                ],
                true,
            );
            line(canvas, 12.0, 11.6, 12.0, 16.2);
            line(canvas, 9.7, 13.9, 14.3, 13.9);
        }
        CarbonIcon::Settings | CarbonIcon::Sliders => {
            line(canvas, 3.5, 6.5, 8.0, 6.5);
            line(canvas, 12.0, 6.5, 20.5, 6.5);
            line(canvas, 10.0, 4.0, 10.0, 9.0);

            line(canvas, 3.5, 12.0, 13.5, 12.0);
            line(canvas, 17.5, 12.0, 20.5, 12.0);
            line(canvas, 15.5, 9.5, 15.5, 14.5);

            line(canvas, 3.5, 17.5, 6.5, 17.5);
            line(canvas, 10.5, 17.5, 20.5, 17.5);
            line(canvas, 8.5, 15.0, 8.5, 20.0);
        }
        CarbonIcon::Contrast => {
            canvas.stroke_circle(tx(12.0), ty(12.0), 8.6 * s, sw, color);
            // Filled right semicircle built cleanly with stacked horizontal spans clipped inside circle
            let r = 8.4;
            let steps = 16;
            for i in 0..steps {
                let fy = -r + (i as f32 + 0.5) * (2.0 * r / steps as f32);
                let dx = (r * r - fy * fy).max(0.0).sqrt();
                canvas.fill_rect(
                    Rect::new(tx(12.0), ty(12.0 + fy - 0.55), dx * s, 1.15 * s),
                    color,
                );
            }
        }
        CarbonIcon::Rotate | CarbonIcon::Refresh | CarbonIcon::Restart => {
            arc(canvas, 12.0, 12.2, 7.6, -48.0, 255.0, 20);
            // Crisp arrowhead tightly seated on upper-right arc end
            poly(canvas, &[(16.8, 4.6), (17.5, 7.8), (14.2, 7.6)], false);
        }
        // Authentic AOSP 17 `ic_settings_power.xml`
        CarbonIcon::Power => {
            line(canvas, 12.0, 3.2, 12.0, 11.8);
            arc(canvas, 12.0, 13.0, 7.2, -45.0, 225.0, 20);
        }
        CarbonIcon::ArrowRight => {
            line(canvas, 4.5, 12.0, 19.5, 12.0);
            poly(canvas, &[(12.5, 5.0), (19.5, 12.0), (12.5, 19.0)], false);
        }
        // Authentic AOSP 17 `ic_arrow_back.xml`
        CarbonIcon::ArrowLeft => {
            line(canvas, 19.5, 12.0, 4.5, 12.0);
            poly(canvas, &[(11.5, 5.0), (4.5, 12.0), (11.5, 19.0)], false);
        }
        CarbonIcon::ChevronRight => {
            poly(canvas, &[(9.0, 5.8), (15.2, 12.0), (9.0, 18.2)], false);
        }
        CarbonIcon::ChevronLeft => {
            poly(canvas, &[(15.0, 5.8), (8.8, 12.0), (15.0, 18.2)], false);
        }
        CarbonIcon::ChevronDown => {
            poly(canvas, &[(6.0, 9.2), (12.0, 15.2), (18.0, 9.2)], false);
        }
        CarbonIcon::ChevronUp => {
            poly(canvas, &[(6.0, 14.8), (12.0, 8.8), (18.0, 14.8)], false);
        }
        CarbonIcon::Checkmark => {
            poly(canvas, &[(4.8, 12.6), (9.6, 17.4), (19.4, 7.4)], false);
        }
        CarbonIcon::Warning => {
            poly(canvas, &[(12.0, 3.6), (20.8, 19.6), (3.2, 19.6)], true);
            line(canvas, 12.0, 9.5, 12.0, 14.2);
            canvas.fill_circle(tx(12.0), ty(17.0), 1.05 * s, color);
        }
        CarbonIcon::Chip => {
            rrect(canvas, 6.8, 6.8, 10.4, 10.4, 1.8);
            rrect(canvas, 10.0, 10.0, 4.0, 4.0, 0.8);
            for p in [9.2, 12.0, 14.8] {
                line(canvas, p, 3.2, p, 6.8);
                line(canvas, p, 17.2, p, 20.8);
                line(canvas, 3.2, p, 6.8, p);
                line(canvas, 17.2, p, 20.8, p);
            }
        }
        CarbonIcon::Storage => {
            rrect(canvas, 3.5, 4.5, 17.0, 6.2, 1.8);
            rrect(canvas, 3.5, 13.3, 17.0, 6.2, 1.8);
            canvas.fill_circle(tx(7.0), ty(7.6), 1.05 * s, color);
            canvas.fill_circle(tx(7.0), ty(16.4), 1.05 * s, color);
        }
        CarbonIcon::Shield => {
            poly(
                canvas,
                &[
                    (12.0, 2.8),
                    (19.5, 6.0),
                    (19.5, 11.8),
                    (17.5, 16.5),
                    (12.0, 21.0),
                    (6.5, 16.5),
                    (4.5, 11.8),
                    (4.5, 6.0),
                ],
                true,
            );
            poly(canvas, &[(8.8, 12.2), (11.1, 14.6), (15.5, 9.6)], false);
        }
        CarbonIcon::Orbit => {
            canvas.stroke_circle(tx(12.0), ty(12.0), 8.2 * s, sw, color);
            canvas.stroke_circle(tx(12.0), ty(12.0), 3.4 * s, sw * 0.88, color);
            canvas.fill_circle(tx(17.8), ty(6.2), 1.9 * s, color);
        }
        CarbonIcon::Exit => {
            poly(
                canvas,
                &[(11.5, 4.0), (4.5, 4.0), (4.5, 20.0), (11.5, 20.0)],
                false,
            );
            line(canvas, 9.5, 12.0, 19.5, 12.0);
            poly(canvas, &[(15.5, 8.0), (19.5, 12.0), (15.5, 16.0)], false);
        }
        CarbonIcon::Install => {
            line(canvas, 12.0, 3.8, 12.0, 15.2);
            poly(canvas, &[(7.5, 11.0), (12.0, 15.5), (16.5, 11.0)], false);
            poly(
                canvas,
                &[(4.0, 16.0), (4.0, 20.0), (20.0, 20.0), (20.0, 16.0)],
                false,
            );
        }
        CarbonIcon::Home => {
            poly(canvas, &[(3.5, 11.2), (12.0, 4.0), (20.5, 11.2)], false);
            poly(
                canvas,
                &[(6.0, 9.8), (6.0, 20.0), (18.0, 20.0), (18.0, 9.8)],
                false,
            );
            rrect(canvas, 10.0, 13.8, 4.0, 6.2, 0.8);
        }
        CarbonIcon::Recents | CarbonIcon::Layers => {
            rrect(canvas, 6.5, 4.5, 13.5, 11.5, 2.2);
            poly(canvas, &[(4.0, 9.2), (4.0, 18.8), (15.8, 18.8)], false);
        }
        CarbonIcon::Phone => {
            poly(
                canvas,
                &[
                    (5.2, 4.4),
                    (8.8, 4.4),
                    (10.5, 8.8),
                    (8.4, 10.8),
                    (13.2, 15.6),
                    (15.2, 13.5),
                    (19.6, 15.2),
                    (19.6, 18.8),
                    (15.8, 19.6),
                    (9.6, 14.4),
                    (4.4, 8.2),
                ],
                true,
            );
        }
        CarbonIcon::Camera => {
            rrect(canvas, 3.0, 6.8, 18.0, 12.8, 2.8);
            poly(
                canvas,
                &[(7.8, 6.8), (9.3, 4.2), (14.7, 4.2), (16.2, 6.8)],
                false,
            );
            canvas.stroke_circle(tx(12.0), ty(13.2), 3.4 * s, sw, color);
        }
        // Smooth concentric Material Wi-Fi arcs
        CarbonIcon::Wifi => {
            arc(canvas, 12.0, 18.8, 13.2, -135.0, -45.0, 14);
            arc(canvas, 12.0, 18.8, 9.0, -135.0, -45.0, 12);
            arc(canvas, 12.0, 18.8, 4.8, -135.0, -45.0, 10);
            canvas.fill_circle(tx(12.0), ty(18.8), 1.55 * s, color);
        }
        // Clean Material 24dp Bluetooth rune
        CarbonIcon::Bluetooth => {
            line(canvas, 12.0, 3.2, 12.0, 20.8);
            poly(canvas, &[(12.0, 3.2), (17.5, 8.0), (6.5, 16.5)], false);
            poly(canvas, &[(6.5, 7.5), (17.5, 16.0), (12.0, 20.8)], false);
        }
        CarbonIcon::BluetoothOff => {
            line(canvas, 12.0, 3.2, 12.0, 10.2);
            line(canvas, 12.0, 14.2, 12.0, 20.8);
            poly(canvas, &[(12.0, 3.2), (17.5, 8.0), (13.9, 11.0)], false);
            poly(canvas, &[(12.0, 20.8), (16.6, 16.8)], false);
            line(canvas, 4.0, 4.0, 20.0, 20.0);
        }
        // 4 clean rounded signal bars
        CarbonIcon::Signal => {
            let bars = [(3.6, 4.8), (8.6, 8.4), (13.6, 12.2), (18.6, 16.0)];
            for (bx, bh) in bars {
                canvas.fill_rounded_rect(
                    Rect::new(tx(bx), ty(20.0 - bh), 2.6 * s, bh * s),
                    [1.0 * s; 4],
                    color,
                );
            }
        }
        // Horizontal Material Battery & BatterySaver
        CarbonIcon::Battery => {
            rrect(canvas, 3.2, 6.8, 15.8, 10.4, 2.2);
            canvas.fill_rounded_rect(
                Rect::new(tx(19.8), ty(9.8), 1.8 * s, 4.4 * s),
                [0.8 * s; 4],
                color,
            );
            canvas.fill_rounded_rect(
                Rect::new(tx(5.6), ty(9.2), 10.2 * s, 5.6 * s),
                [1.0 * s; 4],
                color,
            );
        }
        CarbonIcon::BatterySaver => {
            rrect(canvas, 3.2, 6.8, 15.8, 10.4, 2.2);
            canvas.fill_rounded_rect(
                Rect::new(tx(19.8), ty(9.8), 1.8 * s, 4.4 * s),
                [0.8 * s; 4],
                color,
            );
            line(canvas, 11.1, 9.5, 11.1, 14.5);
            line(canvas, 8.6, 12.0, 13.6, 12.0);
        }
        CarbonIcon::Lock => {
            rrect(canvas, 5.0, 10.5, 14.0, 10.2, 2.4);
            arc(canvas, 12.0, 9.2, 4.1, 180.0, 360.0, 12);
            line(canvas, 7.9, 9.2, 7.9, 10.5);
            line(canvas, 16.1, 9.2, 16.1, 10.5);
            canvas.fill_circle(tx(12.0), ty(15.2), 1.45 * s, color);
        }
        CarbonIcon::Unlock => {
            rrect(canvas, 5.0, 10.5, 14.0, 10.2, 2.4);
            arc(canvas, 12.0, 8.6, 4.1, 180.0, 325.0, 10);
            line(canvas, 7.9, 8.6, 7.9, 10.5);
            canvas.fill_circle(tx(12.0), ty(15.2), 1.45 * s, color);
        }
        CarbonIcon::Fingerprint => {
            arc(canvas, 12.0, 11.2, 7.8, 192.0, 348.0, 14);
            line(canvas, 4.4, 11.2, 4.4, 15.0);
            line(canvas, 19.6, 11.2, 19.6, 15.0);
            arc(canvas, 12.0, 11.4, 4.9, 185.0, 355.0, 12);
            line(canvas, 7.1, 11.4, 7.1, 17.5);
            line(canvas, 16.9, 11.4, 16.9, 16.8);
            arc(canvas, 12.0, 11.8, 2.2, 180.0, 360.0, 8);
            line(canvas, 9.8, 11.8, 9.8, 19.2);
            line(canvas, 14.2, 11.8, 14.2, 18.8);
            line(canvas, 12.0, 12.2, 12.0, 19.8);
        }
        CarbonIcon::Display => {
            rrect(canvas, 3.0, 4.5, 18.0, 12.2, 2.2);
            line(canvas, 9.2, 16.7, 9.2, 19.8);
            line(canvas, 14.8, 16.7, 14.8, 19.8);
            line(canvas, 7.2, 19.8, 16.8, 19.8);
        }
        CarbonIcon::Audio | CarbonIcon::Volume => {
            poly(
                canvas,
                &[
                    (4.0, 9.2),
                    (8.4, 9.2),
                    (13.2, 4.8),
                    (13.2, 19.2),
                    (8.4, 14.8),
                    (4.0, 14.8),
                ],
                true,
            );
            arc(canvas, 13.0, 12.0, 4.0, -45.0, 45.0, 8);
            arc(canvas, 13.0, 12.0, 7.2, -52.0, 52.0, 10);
        }
        CarbonIcon::Sun => {
            canvas.stroke_circle(tx(12.0), ty(12.0), 4.0 * s, sw, color);
            for deg in [0.0_f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
                let a = deg.to_radians();
                line(
                    canvas,
                    12.0 + 6.9 * a.cos(),
                    12.0 + 6.9 * a.sin(),
                    12.0 + 9.2 * a.cos(),
                    12.0 + 9.2 * a.sin(),
                );
            }
        }
        // Authentic Material flashlight silhouette
        CarbonIcon::TorchLamp | CarbonIcon::Flashlight => {
            canvas.fill_rounded_rect(
                Rect::new(tx(7.5), ty(3.0), 9.0 * s, 2.2 * s),
                [0.9 * s; 4],
                color,
            );
            poly(
                canvas,
                &[
                    (7.5, 6.8),
                    (16.5, 6.8),
                    (14.5, 10.5),
                    (14.5, 20.4),
                    (9.5, 20.4),
                    (9.5, 10.5),
                ],
                true,
            );
            canvas.fill_circle(tx(12.0), ty(14.2), 1.15 * s, color);
        }
        // Clean Material airplane silhouette
        CarbonIcon::Airplane => {
            line(canvas, 12.0, 3.0, 12.0, 21.0);
            poly(
                canvas,
                &[
                    (12.0, 8.2),
                    (3.5, 13.4),
                    (3.5, 15.0),
                    (12.0, 12.4),
                    (20.5, 15.0),
                    (20.5, 13.4),
                ],
                true,
            );
            poly(canvas, &[(9.0, 19.6), (12.0, 17.8), (15.0, 19.6)], false);
        }
        CarbonIcon::Hotspot => {
            canvas.fill_circle(tx(12.0), ty(12.0), 2.1 * s, color);
            arc(canvas, 12.0, 12.0, 5.2, -55.0, 55.0, 8);
            arc(canvas, 12.0, 12.0, 5.2, 125.0, 235.0, 8);
            arc(canvas, 12.0, 12.0, 8.6, -50.0, 50.0, 10);
            arc(canvas, 12.0, 12.0, 8.6, 130.0, 230.0, 10);
        }
        CarbonIcon::Nfc => {
            rrect(canvas, 4.0, 4.0, 16.0, 16.0, 3.2);
            arc(canvas, 9.0, 12.0, 4.2, -45.0, 45.0, 8);
            arc(canvas, 9.0, 12.0, 7.6, -42.0, 42.0, 10);
            canvas.fill_circle(tx(9.2), ty(12.0), 1.1 * s, color);
        }
        CarbonIcon::Moon => {
            arc(canvas, 12.6, 12.2, 7.6, -65.0, 200.0, 16);
            arc(canvas, 15.2, 9.4, 6.2, 102.0, 240.0, 12);
        }
        CarbonIcon::Search => {
            canvas.stroke_circle(tx(10.5), ty(10.5), 6.2 * s, sw, color);
            line(canvas, 15.1, 15.1, 20.2, 20.2);
        }
        CarbonIcon::Close => {
            line(canvas, 6.0, 6.0, 18.0, 18.0);
            line(canvas, 18.0, 6.0, 6.0, 18.0);
        }
        CarbonIcon::Bell => {
            arc(canvas, 12.0, 10.2, 5.2, 180.0, 360.0, 12);
            line(canvas, 6.8, 10.2, 5.8, 16.5);
            line(canvas, 17.2, 10.2, 18.2, 16.5);
            line(canvas, 4.4, 16.8, 19.6, 16.8);
            arc(canvas, 12.0, 18.0, 2.2, 0.0, 180.0, 8);
            line(canvas, 12.0, 3.2, 12.0, 5.0);
        }
        CarbonIcon::BellVibrate => {
            arc(canvas, 12.0, 10.4, 4.6, 180.0, 360.0, 12);
            line(canvas, 7.4, 10.4, 6.6, 16.4);
            line(canvas, 16.6, 10.4, 17.4, 16.4);
            line(canvas, 5.6, 16.6, 18.4, 16.6);
            arc(canvas, 12.0, 17.8, 2.0, 0.0, 180.0, 8);
            arc(canvas, 7.6, 11.4, 4.5, 145.0, 215.0, 8);
            arc(canvas, 16.4, 11.4, 4.5, -35.0, 35.0, 8);
        }
        CarbonIcon::BellOff => {
            arc(canvas, 12.0, 10.2, 5.2, 180.0, 360.0, 12);
            line(canvas, 6.8, 10.2, 5.8, 16.5);
            line(canvas, 17.2, 10.2, 18.2, 16.5);
            line(canvas, 4.4, 16.8, 19.6, 16.8);
            arc(canvas, 12.0, 18.0, 2.2, 0.0, 180.0, 8);
            line(canvas, 4.0, 4.0, 20.0, 20.0);
        }
        CarbonIcon::Plus => {
            line(canvas, 12.0, 5.0, 12.0, 19.0);
            line(canvas, 5.0, 12.0, 19.0, 12.0);
        }
        CarbonIcon::Trash => {
            line(canvas, 4.5, 6.8, 19.5, 6.8);
            line(canvas, 9.2, 4.2, 14.8, 4.2);
            rrect(canvas, 6.2, 6.8, 11.6, 13.4, 1.8);
            line(canvas, 10.2, 10.2, 10.2, 16.8);
            line(canvas, 13.8, 10.2, 13.8, 16.8);
        }
        CarbonIcon::Undo => {
            poly(canvas, &[(8.5, 5.8), (4.2, 10.0), (8.5, 14.2)], false);
            line(canvas, 4.5, 10.0, 14.5, 10.0);
            arc(canvas, 14.5, 14.5, 4.5, -90.0, 90.0, 10);
            line(canvas, 8.5, 19.0, 14.5, 19.0);
        }
        CarbonIcon::Snooze | CarbonIcon::History => {
            arc(canvas, 12.0, 12.0, 8.2, -135.0, 180.0, 18);
            poly(canvas, &[(3.8, 5.0), (4.2, 9.4), (8.6, 9.0)], false);
            line(canvas, 12.0, 7.6, 12.0, 12.2);
            line(canvas, 12.0, 12.2, 15.6, 14.4);
        }
        CarbonIcon::Send => {
            poly(
                canvas,
                &[(3.6, 4.6), (20.4, 12.0), (3.6, 19.4), (6.8, 12.0)],
                true,
            );
            line(canvas, 6.8, 12.0, 20.0, 12.0);
        }
        CarbonIcon::QuickShare => {
            canvas.stroke_circle(tx(12.0), ty(12.0), 8.6 * s, sw, color);
            line(canvas, 7.4, 9.8, 16.6, 9.8);
            poly(canvas, &[(13.8, 7.2), (16.6, 9.8), (13.8, 12.4)], false);
            line(canvas, 16.6, 14.4, 7.4, 14.4);
            poly(canvas, &[(10.2, 11.8), (7.4, 14.4), (10.2, 17.0)], false);
        }
        CarbonIcon::Wallet => {
            rrect(canvas, 3.5, 6.0, 17.0, 12.5, 2.5);
            line(canvas, 3.5, 9.8, 20.5, 9.8);
            rrect(canvas, 14.8, 12.5, 5.7, 3.6, 1.0);
        }
        // Self-contained Material `do_not_disturb_on` outline circle + horizontal minus bar
        CarbonIcon::DoNotDisturb => {
            canvas.stroke_circle(tx(12.0), ty(12.0), 8.6 * s, sw, color);
            canvas.fill_rounded_rect(
                Rect::new(tx(7.2), ty(11.0), 9.6 * s, 2.0 * s),
                [1.0 * s; 4],
                color,
            );
        }
        CarbonIcon::EditGrid => {
            canvas.fill_rounded_rect(
                Rect::new(tx(3.8), ty(3.8), 6.8 * s, 6.8 * s),
                [1.6 * s; 4],
                color,
            );
            canvas.fill_rounded_rect(
                Rect::new(tx(13.4), ty(3.8), 6.8 * s, 6.8 * s),
                [1.6 * s; 4],
                color,
            );
            canvas.fill_rounded_rect(
                Rect::new(tx(3.8), ty(13.4), 6.8 * s, 6.8 * s),
                [1.6 * s; 4],
                color,
            );
            poly(
                canvas,
                &[(13.2, 20.2), (19.0, 14.4), (20.8, 16.2), (15.0, 22.0)],
                true,
            );
        }
        CarbonIcon::NotifSettings => {
            arc(canvas, 10.6, 10.2, 4.6, 180.0, 360.0, 10);
            line(canvas, 6.0, 10.2, 5.2, 16.2);
            line(canvas, 15.2, 10.2, 16.0, 16.2);
            line(canvas, 3.8, 16.5, 17.4, 16.5);
            arc(canvas, 10.6, 17.6, 1.9, 0.0, 180.0, 8);
            canvas.stroke_circle(tx(18.0), ty(7.2), 2.8 * s, sw * 0.9, color);
        }
        CarbonIcon::BrightnessAuto => {
            canvas.stroke_circle(tx(12.0), ty(12.0), 5.6 * s, sw, color);
            for deg in [0.0_f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
                let a = deg.to_radians();
                canvas.fill_circle(
                    tx(12.0 + 8.6 * a.cos()),
                    ty(12.0 + 8.6 * a.sin()),
                    1.25 * s,
                    color,
                );
            }
            // Subtle centered auto letterform stroke (clean 'A')
            poly(canvas, &[(10.2, 14.2), (12.0, 9.6), (13.8, 14.2)], false);
            line(canvas, 10.8, 12.8, 13.2, 12.8);
        }
        CarbonIcon::MobileData => {
            line(canvas, 8.6, 18.8, 8.6, 5.4);
            poly(canvas, &[(5.4, 8.8), (8.6, 5.4), (11.8, 8.8)], false);
            line(canvas, 15.4, 5.2, 15.4, 18.6);
            poly(canvas, &[(12.2, 15.2), (15.4, 18.6), (18.6, 15.2)], false);
        }
        // Smooth Material teardrop Location pin
        CarbonIcon::Location => {
            arc(canvas, 12.0, 9.4, 6.2, -165.0, -15.0, 14);
            arc(canvas, 12.0, 9.4, 6.2, -15.0, 32.0, 6);
            arc(canvas, 12.0, 9.4, 6.2, 148.0, 195.0, 6);
            line(canvas, 6.75, 12.7, 12.0, 20.6);
            line(canvas, 17.25, 12.7, 12.0, 20.6);
            canvas.stroke_circle(tx(12.0), ty(9.4), 2.3 * s, sw, color);
        }
        CarbonIcon::LocationOff => {
            arc(canvas, 12.0, 9.4, 6.2, -165.0, -15.0, 14);
            line(canvas, 6.75, 12.7, 12.0, 20.6);
            line(canvas, 17.25, 12.7, 12.0, 20.6);
            canvas.stroke_circle(tx(12.0), ty(9.4), 2.3 * s, sw, color);
            line(canvas, 4.0, 4.0, 20.0, 20.0);
        }
        // Crisp Material 8-tooth settings gear (`ic_qs_footer_settings.xml` proportions)
        CarbonIcon::Gear => {
            canvas.stroke_circle(tx(12.0), ty(12.0), 6.2 * s, 2.45 * s, color);
            canvas.stroke_circle(tx(12.0), ty(12.0), 2.6 * s, sw * 0.85, color);
            for deg in [0.0_f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
                let a = deg.to_radians();
                canvas.stroke_line(
                    tx(12.0 + 6.8 * a.cos()),
                    ty(12.0 + 6.8 * a.sin()),
                    tx(12.0 + 9.1 * a.cos()),
                    ty(12.0 + 9.1 * a.sin()),
                    3.0 * s,
                    color,
                );
            }
        }
        CarbonIcon::Alarm => {
            canvas.stroke_circle(tx(12.0), ty(12.8), 6.8 * s, sw, color);
            line(canvas, 4.4, 5.8, 7.6, 3.6);
            line(canvas, 19.6, 5.8, 16.4, 3.6);
            line(canvas, 12.0, 9.0, 12.0, 13.0);
            line(canvas, 12.0, 13.0, 15.0, 14.8);
        }
        CarbonIcon::Play => {
            poly(canvas, &[(7.5, 4.8), (19.0, 12.0), (7.5, 19.2)], true);
        }
        CarbonIcon::Pause => {
            canvas.fill_rounded_rect(
                Rect::new(tx(6.6), ty(4.8), 3.8 * s, 14.4 * s),
                [1.1 * s; 4],
                color,
            );
            canvas.fill_rounded_rect(
                Rect::new(tx(13.6), ty(4.8), 3.8 * s, 14.4 * s),
                [1.1 * s; 4],
                color,
            );
        }
        CarbonIcon::SkipPrev => {
            canvas.fill_rounded_rect(
                Rect::new(tx(5.2), ty(5.8), 2.5 * s, 12.4 * s),
                [1.0 * s; 4],
                color,
            );
            poly(canvas, &[(18.4, 6.2), (9.6, 12.0), (18.4, 17.8)], true);
        }
        CarbonIcon::SkipNext => {
            poly(canvas, &[(5.6, 6.2), (14.4, 12.0), (5.6, 17.8)], true);
            canvas.fill_rounded_rect(
                Rect::new(tx(16.3), ty(5.8), 2.5 * s, 12.4 * s),
                [1.0 * s; 4],
                color,
            );
        }
        CarbonIcon::Usb => {
            canvas.stroke_circle(tx(12.0), ty(12.0), 7.6 * s, sw, color);
            canvas.stroke_circle(tx(12.0), ty(12.0), 4.2 * s, sw * 0.9, color);
            canvas.fill_circle(tx(12.0), ty(12.0), 1.65 * s, color);
        }
        // Smooth opposing curved arrows around a tilted phone outline
        CarbonIcon::AutoRotate => {
            arc(canvas, 12.0, 12.0, 8.2, -95.0, -5.0, 12);
            poly(canvas, &[(17.8, 8.8), (20.2, 11.4), (22.0, 8.2)], false);
            arc(canvas, 12.0, 12.0, 8.2, 85.0, 175.0, 12);
            poly(canvas, &[(6.2, 15.2), (3.8, 12.6), (2.0, 15.8)], false);
            rrect(canvas, 9.0, 7.6, 6.0, 8.8, 1.3);
        }
        CarbonIcon::Mic => {
            rrect(canvas, 8.8, 3.2, 6.4, 10.6, 3.2);
            arc(canvas, 12.0, 11.2, 5.4, 0.0, 180.0, 12);
            line(canvas, 12.0, 16.6, 12.0, 20.6);
            line(canvas, 8.6, 20.6, 15.4, 20.6);
        }
        CarbonIcon::Lens => {
            poly(canvas, &[(4.5, 9.4), (4.5, 6.0), (9.0, 6.0)], false);
            poly(canvas, &[(15.0, 6.0), (19.5, 6.0), (19.5, 9.4)], false);
            poly(canvas, &[(4.5, 14.6), (4.5, 18.0), (9.4, 18.0)], false);
            line(canvas, 9.0, 6.0, 10.4, 4.2);
            line(canvas, 10.4, 4.2, 13.6, 4.2);
            line(canvas, 13.6, 4.2, 15.0, 6.0);
            canvas.stroke_circle(tx(12.0), ty(12.2), 3.2 * s, sw, color);
            canvas.fill_circle(tx(17.5), ty(17.2), 1.65 * s, color);
        }
        CarbonIcon::SparkleSearch => {
            canvas.stroke_circle(tx(10.0), ty(11.0), 5.6 * s, sw, color);
            line(canvas, 14.2, 15.2, 19.2, 20.2);
            line(canvas, 18.4, 3.8, 18.4, 9.0);
            line(canvas, 15.8, 6.4, 21.0, 6.4);
        }
        CarbonIcon::Screenshot => {
            poly(canvas, &[(4.2, 9.0), (4.2, 4.5), (9.0, 4.5)], false);
            poly(canvas, &[(15.0, 4.5), (19.8, 4.5), (19.8, 9.0)], false);
            poly(canvas, &[(4.2, 15.0), (4.2, 19.5), (9.0, 19.5)], false);
            poly(canvas, &[(15.0, 19.5), (19.8, 19.5), (19.8, 15.0)], false);
        }
        CarbonIcon::TextSelect => {
            for x_seg in [4.2, 8.8, 13.4] {
                line(canvas, x_seg, 4.6, x_seg + 2.4, 4.6);
            }
            for y_seg in [7.6, 11.8, 16.0] {
                line(canvas, 4.2, y_seg, 4.2, y_seg + 2.2);
            }
            line(canvas, 4.2, 19.4, 8.8, 19.4);
            line(canvas, 17.8, 4.6, 17.8, 9.8);
            poly(
                canvas,
                &[(11.8, 11.8), (11.8, 20.2), (14.8, 17.2), (19.2, 17.2)],
                true,
            );
        }
        CarbonIcon::MusicNote => {
            canvas.fill_circle(tx(9.2), ty(17.0), 2.9 * s, color);
            line(canvas, 11.8, 16.8, 11.8, 5.2);
            line(canvas, 11.8, 5.2, 17.8, 6.8);
            line(canvas, 11.8, 8.0, 17.8, 9.6);
        }
        CarbonIcon::EmergencyStar => {
            let sw_bold = (2.4 * s).max(1.6);
            canvas.stroke_line(tx(12.0), ty(4.4), tx(12.0), ty(19.6), sw_bold, color);
            canvas.stroke_line(tx(5.4), ty(8.2), tx(18.6), ty(15.8), sw_bold, color);
            canvas.stroke_line(tx(18.6), ty(8.2), tx(5.4), ty(15.8), sw_bold, color);
        }
        CarbonIcon::Share => {
            canvas.stroke_circle(tx(17.2), ty(6.0), 2.2 * s, sw, color);
            canvas.stroke_circle(tx(6.8), ty(12.0), 2.2 * s, sw, color);
            canvas.stroke_circle(tx(17.2), ty(18.0), 2.2 * s, sw, color);
            line(canvas, 8.9, 10.8, 15.1, 7.2);
            line(canvas, 8.9, 13.2, 15.1, 16.8);
        }
        CarbonIcon::EditPen => {
            poly(
                canvas,
                &[
                    (4.8, 19.2),
                    (6.2, 14.6),
                    (15.8, 5.0),
                    (19.0, 8.2),
                    (9.4, 17.8),
                ],
                true,
            );
            line(canvas, 13.6, 7.2, 16.8, 10.4);
        }
        CarbonIcon::CaptureMore => {
            rrect(canvas, 5.6, 4.0, 12.8, 11.4, 2.0);
            line(canvas, 12.0, 15.4, 12.0, 20.4);
            poly(canvas, &[(8.8, 17.6), (12.0, 20.6), (15.2, 17.6)], false);
        }
        CarbonIcon::Captions => {
            rrect(canvas, 3.0, 5.5, 18.0, 13.0, 2.6);
            poly(
                canvas,
                &[(10.6, 9.8), (7.6, 9.8), (7.6, 14.2), (10.6, 14.2)],
                false,
            );
            poly(
                canvas,
                &[(16.4, 9.8), (13.4, 9.8), (13.4, 14.2), (16.4, 14.2)],
                false,
            );
        }
        CarbonIcon::Wrench => {
            line(canvas, 6.0, 18.0, 14.2, 9.8);
            poly(
                canvas,
                &[
                    (14.2, 9.8),
                    (14.2, 6.4),
                    (17.6, 4.5),
                    (16.5, 7.9),
                    (19.2, 8.6),
                    (16.5, 11.2),
                    (14.2, 9.8),
                ],
                false,
            );
            canvas.fill_circle(tx(6.2), ty(17.8), 1.65 * s, color);
        }
        CarbonIcon::Devices => {
            rrect(canvas, 3.2, 6.4, 10.4, 8.8, 1.6);
            line(canvas, 2.4, 17.4, 12.6, 17.4);
            rrect(canvas, 14.8, 8.2, 6.0, 10.4, 1.4);
        }
        CarbonIcon::Palette => {
            canvas.stroke_circle(tx(12.0), ty(12.0), 8.2 * s, sw, color);
            canvas.fill_circle(tx(9.0), ty(9.0), 1.45 * s, color);
            canvas.fill_circle(tx(14.6), ty(8.6), 1.45 * s, color);
            canvas.fill_circle(tx(8.0), ty(14.0), 1.45 * s, color);
            canvas.fill_circle(tx(13.4), ty(16.0), 1.6 * s, color);
        }
        CarbonIcon::InfoCircle => {
            canvas.stroke_circle(tx(12.0), ty(12.0), 8.6 * s, sw, color);
            canvas.fill_circle(tx(12.0), ty(7.8), 1.2 * s, color);
            line(canvas, 12.0, 11.2, 12.0, 16.6);
        }
        CarbonIcon::ChargingBolt => {
            poly(
                canvas,
                &[
                    (13.0, 3.0),
                    (6.5, 13.0),
                    (11.8, 13.0),
                    (10.5, 21.0),
                    (17.5, 11.0),
                    (12.2, 11.0),
                ],
                true,
            );
        }
        CarbonIcon::BrightnessLow | CarbonIcon::BrightnessFull => {
            canvas.stroke_circle(tx(12.0), ty(12.0), 5.0 * s, sw, color);
        }
    }
}
