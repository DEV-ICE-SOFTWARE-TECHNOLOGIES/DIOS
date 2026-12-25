//! Authentic IBM Carbon 32x32 geometric vector iconography emitted directly into `Canvas`.

use dios_tokens::{Rect, Rgba};

use crate::canvas::Canvas;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarbonIcon {
    // AURA-core canonical 32x32 icons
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

/// Emit an IBM Carbon vector icon mapped from the canonical 32x32 IBM grid into `(x, y, size)`.
pub fn draw_icon(canvas: &mut Canvas, icon: CarbonIcon, x: f32, y: f32, size: f32, color: Rgba) {
    let s = size / 32.0;
    let sw = (2.0 * s).max(1.2);
    let tx = |vx: f32| x + vx * s;
    let ty = |vy: f32| y + vy * s;
    let rect = |c: &mut Canvas, rx: f32, ry: f32, rw: f32, rh: f32| {
        c.stroke_rect(Rect::new(tx(rx), ty(ry), rw * s, rh * s), sw, color);
    };
    let line = |c: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32| {
        c.stroke_line(tx(x0), ty(y0), tx(x1), ty(y1), sw, color);
    };
    let poly = |c: &mut Canvas, raw: &[(f32, f32)], closed: bool| {
        let pts: Vec<(f32, f32)> = raw.iter().map(|&(px, py)| (tx(px), ty(py))).collect();
        c.stroke_polyline(&pts, closed, sw, color);
    };

    match icon {
        CarbonIcon::Dashboard | CarbonIcon::Apps => {
            rect(canvas, 4.0, 4.0, 10.0, 10.0);
            rect(canvas, 18.0, 4.0, 10.0, 10.0);
            rect(canvas, 4.0, 18.0, 10.0, 10.0);
            rect(canvas, 18.0, 18.0, 10.0, 10.0);
        }
        CarbonIcon::Modules => {
            poly(
                canvas,
                &[
                    (16.0, 4.0),
                    (27.0, 10.0),
                    (27.0, 22.0),
                    (16.0, 28.0),
                    (5.0, 22.0),
                    (5.0, 10.0),
                ],
                true,
            );
            poly(canvas, &[(5.0, 10.0), (16.0, 16.0), (27.0, 10.0)], false);
            line(canvas, 16.0, 16.0, 16.0, 28.0);
        }
        CarbonIcon::Rescue => {
            poly(
                canvas,
                &[
                    (4.0, 8.0),
                    (13.0, 8.0),
                    (16.0, 11.0),
                    (28.0, 11.0),
                    (28.0, 25.0),
                    (4.0, 25.0),
                ],
                true,
            );
            line(canvas, 16.0, 15.0, 16.0, 21.0);
            line(canvas, 13.0, 18.0, 19.0, 18.0);
        }
        CarbonIcon::Settings => {
            line(canvas, 4.0, 9.0, 11.0, 9.0);
            line(canvas, 17.0, 9.0, 28.0, 9.0);
            rect(canvas, 11.0, 6.0, 6.0, 6.0);

            line(canvas, 4.0, 16.0, 19.0, 16.0);
            line(canvas, 25.0, 16.0, 28.0, 16.0);
            rect(canvas, 19.0, 13.0, 6.0, 6.0);

            line(canvas, 4.0, 23.0, 9.0, 23.0);
            line(canvas, 15.0, 23.0, 28.0, 23.0);
            rect(canvas, 9.0, 20.0, 6.0, 6.0);
        }
        CarbonIcon::Contrast => {
            rect(canvas, 5.0, 5.0, 22.0, 22.0);
            line(canvas, 16.0, 5.0, 16.0, 27.0);
            line(canvas, 16.0, 10.0, 27.0, 10.0);
            line(canvas, 16.0, 16.0, 27.0, 16.0);
            line(canvas, 16.0, 22.0, 27.0, 22.0);
        }
        CarbonIcon::Rotate | CarbonIcon::Refresh => {
            poly(canvas, &[(25.0, 11.0), (25.0, 6.0), (20.0, 6.0)], false);
            line(canvas, 25.0, 6.0, 18.0, 13.0);
            poly(
                canvas,
                &[
                    (26.0, 16.0),
                    (26.0, 25.0),
                    (7.0, 25.0),
                    (7.0, 9.0),
                    (14.0, 9.0),
                ],
                false,
            );
        }
        CarbonIcon::Power => {
            line(canvas, 16.0, 4.0, 16.0, 16.0);
            poly(
                canvas,
                &[
                    (10.0, 8.5),
                    (6.0, 14.0),
                    (6.0, 21.0),
                    (11.0, 26.0),
                    (21.0, 26.0),
                    (26.0, 21.0),
                    (26.0, 14.0),
                    (22.0, 8.5),
                ],
                false,
            );
        }
        CarbonIcon::ArrowRight => {
            line(canvas, 6.0, 16.0, 25.0, 16.0);
            poly(canvas, &[(18.0, 9.0), (25.0, 16.0), (18.0, 23.0)], false);
        }
        CarbonIcon::ChevronRight => {
            poly(canvas, &[(12.0, 8.0), (20.0, 16.0), (12.0, 24.0)], false);
        }
        CarbonIcon::ChevronLeft => {
            poly(canvas, &[(20.0, 8.0), (12.0, 16.0), (20.0, 24.0)], false);
        }
        CarbonIcon::ChevronDown => {
            poly(canvas, &[(8.0, 12.0), (16.0, 20.0), (24.0, 12.0)], false);
        }
        CarbonIcon::Checkmark => {
            poly(canvas, &[(6.0, 16.5), (13.0, 23.5), (26.0, 9.5)], false);
        }
        CarbonIcon::Warning => {
            poly(canvas, &[(16.0, 5.0), (28.0, 26.0), (4.0, 26.0)], true);
            line(canvas, 16.0, 12.0, 16.0, 19.0);
            line(canvas, 16.0, 22.0, 16.0, 23.5);
        }
        CarbonIcon::Chip => {
            rect(canvas, 9.0, 9.0, 14.0, 14.0);
            rect(canvas, 13.0, 13.0, 6.0, 6.0);
            for p in [12.0, 16.0, 20.0] {
                line(canvas, p, 4.0, p, 9.0);
                line(canvas, p, 23.0, p, 28.0);
                line(canvas, 4.0, p, 9.0, p);
                line(canvas, 23.0, p, 28.0, p);
            }
        }
        CarbonIcon::Storage => {
            rect(canvas, 5.0, 6.0, 22.0, 8.0);
            rect(canvas, 5.0, 18.0, 22.0, 8.0);
            line(canvas, 9.0, 10.0, 11.0, 10.0);
            line(canvas, 9.0, 22.0, 11.0, 22.0);
        }
        CarbonIcon::Shield => {
            poly(
                canvas,
                &[
                    (16.0, 4.0),
                    (26.0, 8.0),
                    (26.0, 16.0),
                    (16.0, 28.0),
                    (6.0, 16.0),
                    (6.0, 8.0),
                ],
                true,
            );
            poly(canvas, &[(11.5, 16.0), (14.8, 19.5), (21.0, 12.5)], false);
        }
        CarbonIcon::Orbit => {
            canvas.stroke_circle(tx(16.0), ty(16.0), 10.5 * s, sw, color);
            canvas.stroke_circle(tx(16.0), ty(16.0), 4.5 * s, sw * 0.85, color);
            canvas.fill_circle(tx(23.5), ty(8.5), 2.5 * s, color);
        }
        CarbonIcon::Exit => {
            poly(
                canvas,
                &[(16.0, 5.0), (6.0, 5.0), (6.0, 27.0), (16.0, 27.0)],
                false,
            );
            line(canvas, 13.0, 16.0, 26.0, 16.0);
            poly(canvas, &[(21.0, 11.0), (26.0, 16.0), (21.0, 21.0)], false);
        }
        CarbonIcon::Install => {
            line(canvas, 16.0, 4.0, 16.0, 20.0);
            poly(canvas, &[(10.0, 14.0), (16.0, 20.0), (22.0, 14.0)], false);
            poly(
                canvas,
                &[(5.0, 21.0), (5.0, 27.0), (27.0, 27.0), (27.0, 21.0)],
                false,
            );
        }
        CarbonIcon::Home => {
            poly(canvas, &[(5.0, 14.0), (16.0, 5.0), (27.0, 14.0)], false);
            poly(
                canvas,
                &[(8.0, 12.0), (8.0, 26.0), (24.0, 26.0), (24.0, 12.0)],
                false,
            );
            rect(canvas, 13.0, 18.0, 6.0, 8.0);
        }
        CarbonIcon::Recents | CarbonIcon::Layers => {
            rect(canvas, 8.0, 6.0, 18.0, 14.0);
            poly(canvas, &[(5.0, 12.0), (5.0, 24.0), (22.0, 24.0)], false);
        }
        CarbonIcon::Phone => {
            poly(
                canvas,
                &[
                    (7.0, 6.0),
                    (12.0, 6.0),
                    (14.0, 12.0),
                    (11.0, 15.0),
                    (17.0, 21.0),
                    (20.0, 18.0),
                    (26.0, 20.0),
                    (26.0, 25.0),
                    (20.0, 26.0),
                    (12.0, 20.0),
                    (6.0, 12.0),
                ],
                true,
            );
        }
        CarbonIcon::Camera => {
            rect(canvas, 4.0, 9.0, 24.0, 17.0);
            poly(
                canvas,
                &[(10.0, 9.0), (12.0, 5.0), (20.0, 5.0), (22.0, 9.0)],
                false,
            );
            canvas.stroke_circle(tx(16.0), ty(17.5), 4.2 * s, sw, color);
        }
        CarbonIcon::Wifi => {
            poly(canvas, &[(4.0, 12.0), (16.0, 7.0), (28.0, 12.0)], false);
            poly(canvas, &[(8.0, 17.0), (16.0, 13.0), (24.0, 17.0)], false);
            poly(canvas, &[(12.0, 22.0), (16.0, 19.0), (20.0, 22.0)], false);
            canvas.fill_circle(tx(16.0), ty(25.5), 1.8 * s, color);
        }
        CarbonIcon::Bluetooth => {
            line(canvas, 15.0, 4.0, 15.0, 28.0);
            poly(
                canvas,
                &[
                    (9.0, 10.0),
                    (22.0, 21.0),
                    (15.0, 27.0),
                    (15.0, 5.0),
                    (22.0, 11.0),
                    (9.0, 22.0),
                ],
                false,
            );
        }
        CarbonIcon::Signal => {
            line(canvas, 6.0, 25.0, 6.0, 21.0);
            line(canvas, 12.0, 25.0, 12.0, 17.0);
            line(canvas, 18.0, 25.0, 18.0, 12.0);
            line(canvas, 24.0, 25.0, 24.0, 7.0);
        }
        CarbonIcon::Battery => {
            rect(canvas, 5.0, 9.0, 20.0, 14.0);
            rect(canvas, 25.0, 13.0, 3.0, 6.0);
            canvas.fill_rect(Rect::new(tx(8.0), ty(12.0), 11.0 * s, 8.0 * s), color);
        }
        CarbonIcon::Lock => {
            rect(canvas, 7.0, 14.0, 18.0, 13.0);
            poly(
                canvas,
                &[(11.0, 14.0), (11.0, 8.0), (21.0, 8.0), (21.0, 14.0)],
                false,
            );
            line(canvas, 16.0, 19.0, 16.0, 23.0);
        }
        CarbonIcon::Unlock => {
            rect(canvas, 7.0, 14.0, 18.0, 13.0);
            poly(
                canvas,
                &[(11.0, 14.0), (11.0, 8.0), (21.0, 8.0), (21.0, 10.5)],
                false,
            );
            line(canvas, 16.0, 19.0, 16.0, 23.0);
        }
        CarbonIcon::Fingerprint => {
            canvas.stroke_circle(tx(16.0), ty(16.0), 11.0 * s, sw, color);
            canvas.stroke_circle(tx(16.0), ty(16.0), 7.0 * s, sw, color);
            canvas.stroke_circle(tx(16.0), ty(16.0), 3.0 * s, sw, color);
            line(canvas, 16.0, 16.0, 16.0, 26.0);
        }
        CarbonIcon::Display => {
            rect(canvas, 4.0, 6.0, 24.0, 16.0);
            line(canvas, 12.0, 22.0, 12.0, 26.0);
            line(canvas, 20.0, 22.0, 20.0, 26.0);
            line(canvas, 9.0, 26.0, 23.0, 26.0);
        }
        CarbonIcon::Audio | CarbonIcon::Volume => {
            poly(
                canvas,
                &[
                    (5.0, 12.0),
                    (11.0, 12.0),
                    (18.0, 6.0),
                    (18.0, 26.0),
                    (11.0, 20.0),
                    (5.0, 20.0),
                ],
                true,
            );
            poly(canvas, &[(22.0, 11.0), (25.0, 16.0), (22.0, 21.0)], false);
        }
        CarbonIcon::Sun => {
            canvas.stroke_circle(tx(16.0), ty(16.0), 5.0 * s, sw, color);
            line(canvas, 16.0, 4.0, 16.0, 8.0);
            line(canvas, 16.0, 24.0, 16.0, 28.0);
            line(canvas, 4.0, 16.0, 8.0, 16.0);
            line(canvas, 24.0, 16.0, 28.0, 16.0);
        }
        CarbonIcon::Flashlight => {
            poly(
                canvas,
                &[
                    (18.0, 4.0),
                    (9.0, 17.0),
                    (16.0, 17.0),
                    (14.0, 28.0),
                    (23.0, 15.0),
                    (16.0, 15.0),
                ],
                true,
            );
        }
        CarbonIcon::Airplane => {
            line(canvas, 16.0, 4.0, 16.0, 27.0);
            poly(canvas, &[(5.0, 16.0), (16.0, 11.0), (27.0, 16.0)], false);
            line(canvas, 11.0, 25.0, 21.0, 25.0);
        }
        CarbonIcon::Hotspot => {
            rect(canvas, 13.0, 13.0, 6.0, 6.0);
            poly(canvas, &[(7.0, 10.0), (16.0, 6.0), (25.0, 10.0)], false);
            poly(canvas, &[(7.0, 22.0), (16.0, 26.0), (25.0, 22.0)], false);
        }
        CarbonIcon::Nfc => {
            rect(canvas, 6.0, 6.0, 20.0, 20.0);
            poly(
                canvas,
                &[(11.0, 21.0), (11.0, 11.0), (21.0, 21.0), (21.0, 11.0)],
                false,
            );
        }
        CarbonIcon::Moon => {
            poly(
                canvas,
                &[
                    (20.0, 5.0),
                    (11.0, 8.0),
                    (7.0, 16.0),
                    (11.0, 24.0),
                    (21.0, 26.0),
                    (25.0, 21.0),
                    (17.0, 20.0),
                    (14.0, 14.0),
                    (18.0, 8.0),
                ],
                true,
            );
        }
        CarbonIcon::Search => {
            canvas.stroke_circle(tx(13.5), ty(13.5), 7.5 * s, sw, color);
            line(canvas, 19.0, 19.0, 27.0, 27.0);
        }
        CarbonIcon::Close => {
            line(canvas, 8.0, 8.0, 24.0, 24.0);
            line(canvas, 24.0, 8.0, 8.0, 24.0);
        }
        CarbonIcon::Bell => {
            poly(
                canvas,
                &[
                    (8.0, 22.0),
                    (8.0, 13.0),
                    (12.0, 7.0),
                    (20.0, 7.0),
                    (24.0, 13.0),
                    (24.0, 22.0),
                ],
                true,
            );
            line(canvas, 5.0, 22.0, 27.0, 22.0);
            line(canvas, 13.0, 26.0, 19.0, 26.0);
        }
        CarbonIcon::Plus => {
            line(canvas, 16.0, 6.0, 16.0, 26.0);
            line(canvas, 6.0, 16.0, 26.0, 16.0);
        }
        CarbonIcon::Trash => {
            line(canvas, 6.0, 8.0, 26.0, 8.0);
            line(canvas, 12.0, 5.0, 20.0, 5.0);
            rect(canvas, 8.0, 8.0, 16.0, 19.0);
            line(canvas, 13.0, 13.0, 13.0, 22.0);
            line(canvas, 19.0, 13.0, 19.0, 22.0);
        }
        CarbonIcon::Undo => {
            poly(canvas, &[(10.0, 7.0), (5.0, 12.0), (10.0, 17.0)], false);
            poly(
                canvas,
                &[
                    (5.0, 12.0),
                    (21.0, 12.0),
                    (26.0, 17.0),
                    (21.0, 24.0),
                    (10.0, 24.0),
                ],
                false,
            );
        }
        CarbonIcon::Snooze => {
            canvas.stroke_circle(tx(16.0), ty(16.0), 10.5 * s, sw, color);
            line(canvas, 16.0, 10.0, 16.0, 16.0);
            line(canvas, 16.0, 16.0, 21.0, 19.0);
        }
        CarbonIcon::Send => {
            poly(
                canvas,
                &[(5.0, 6.0), (27.0, 16.0), (5.0, 26.0), (9.0, 16.0)],
                true,
            );
            line(canvas, 9.0, 16.0, 27.0, 16.0);
        }
        CarbonIcon::QuickShare => {
            canvas.stroke_circle(tx(16.0), ty(16.0), 11.0 * s, sw, color);
            line(canvas, 10.0, 13.0, 22.0, 13.0);
            poly(canvas, &[(18.5, 9.5), (22.0, 13.0), (18.5, 16.5)], false);
            line(canvas, 22.0, 19.0, 10.0, 19.0);
            poly(canvas, &[(13.5, 15.5), (10.0, 19.0), (13.5, 22.5)], false);
        }
        CarbonIcon::Wallet => {
            rect(canvas, 5.0, 8.0, 22.0, 16.0);
            line(canvas, 5.0, 12.5, 27.0, 12.5);
            poly(
                canvas,
                &[(6.5, 8.0), (8.5, 5.5), (23.5, 5.5), (25.5, 8.0)],
                false,
            );
            rect(canvas, 19.0, 16.5, 8.0, 5.0);
        }
        CarbonIcon::BatterySaver => {
            rect(canvas, 5.0, 9.0, 20.0, 14.0);
            rect(canvas, 25.0, 13.0, 3.0, 6.0);
            line(canvas, 15.0, 12.0, 15.0, 20.0);
            line(canvas, 11.0, 16.0, 19.0, 16.0);
        }
        CarbonIcon::DoNotDisturb => {
            canvas.fill_circle(tx(16.0), ty(16.0), 11.5 * s, color);
            // Cut bar is drawn by caller when needed; outline ring fallback uses stroke below.
        }
        CarbonIcon::EditGrid => {
            canvas.fill_rect(Rect::new(tx(4.0), ty(4.0), 10.0 * s, 10.0 * s), color);
            canvas.fill_rect(Rect::new(tx(18.0), ty(4.0), 10.0 * s, 10.0 * s), color);
            canvas.fill_rect(Rect::new(tx(4.0), ty(18.0), 10.0 * s, 10.0 * s), color);
            poly(
                canvas,
                &[(18.0, 27.0), (26.0, 19.0), (28.0, 21.0), (20.0, 29.0)],
                true,
            );
        }
        CarbonIcon::History => {
            poly(
                canvas,
                &[
                    (8.0, 10.0),
                    (12.0, 6.0),
                    (20.0, 6.0),
                    (26.0, 11.0),
                    (26.0, 21.0),
                    (20.0, 26.0),
                    (12.0, 26.0),
                    (7.0, 21.0),
                ],
                false,
            );
            poly(canvas, &[(6.0, 6.0), (6.5, 11.5), (12.0, 11.0)], false);
            line(canvas, 16.0, 10.5, 16.0, 16.5);
            line(canvas, 16.0, 16.5, 21.0, 19.5);
        }
        CarbonIcon::NotifSettings => {
            poly(
                canvas,
                &[
                    (7.0, 22.0),
                    (7.0, 13.0),
                    (11.0, 7.5),
                    (18.0, 7.5),
                    (22.0, 13.0),
                    (22.0, 22.0),
                ],
                true,
            );
            line(canvas, 4.5, 22.0, 24.5, 22.0);
            line(canvas, 11.5, 25.5, 17.5, 25.5);
            canvas.stroke_circle(tx(24.5), ty(9.5), 3.8 * s, sw, color);
        }
        CarbonIcon::BrightnessAuto => {
            canvas.stroke_circle(tx(16.0), ty(16.0), 7.5 * s, sw, color);
            for (vx, vy) in [
                (16.0, 4.5),
                (16.0, 27.5),
                (4.5, 16.0),
                (27.5, 16.0),
                (7.8, 7.8),
                (24.2, 24.2),
                (24.2, 7.8),
                (7.8, 24.2),
            ] {
                canvas.fill_circle(tx(vx), ty(vy), 1.8 * s, color);
            }
            // Right half fill representing auto-contrast sun
            canvas.fill_rect(Rect::new(tx(16.0), ty(10.5), 5.5 * s, 11.0 * s), color);
        }
        CarbonIcon::ChevronUp => {
            poly(canvas, &[(8.0, 20.0), (16.0, 12.0), (24.0, 20.0)], false);
        }
        CarbonIcon::BluetoothOff => {
            line(canvas, 15.0, 5.0, 15.0, 13.0);
            line(canvas, 15.0, 19.0, 15.0, 27.0);
            poly(canvas, &[(15.0, 5.0), (22.0, 11.0), (17.5, 14.5)], false);
            poly(canvas, &[(15.0, 27.0), (21.0, 21.5)], false);
            line(canvas, 5.0, 5.0, 27.0, 27.0);
        }
        CarbonIcon::MobileData => {
            line(canvas, 11.0, 24.0, 11.0, 8.0);
            poly(canvas, &[(7.0, 12.0), (11.0, 8.0), (15.0, 12.0)], false);
            line(canvas, 21.0, 8.0, 21.0, 24.0);
            poly(canvas, &[(17.0, 20.0), (21.0, 24.0), (25.0, 20.0)], false);
        }
        CarbonIcon::Location => {
            canvas.stroke_circle(tx(16.0), ty(12.5), 6.5 * s, sw, color);
            canvas.fill_circle(tx(16.0), ty(12.5), 2.2 * s, color);
            poly(canvas, &[(10.2, 16.2), (16.0, 27.5), (21.8, 16.2)], false);
        }
        CarbonIcon::Gear => {
            canvas.stroke_circle(tx(16.0), ty(16.0), 8.5 * s, sw * 1.4, color);
            canvas.stroke_circle(tx(16.0), ty(16.0), 3.2 * s, sw, color);
            for (vx, vy) in [
                (16.0, 4.5),
                (16.0, 27.5),
                (4.5, 16.0),
                (27.5, 16.0),
                (8.0, 8.0),
                (24.0, 24.0),
                (24.0, 8.0),
                (8.0, 24.0),
            ] {
                canvas.fill_circle(tx(vx), ty(vy), 2.1 * s, color);
            }
        }
        CarbonIcon::Alarm => {
            canvas.stroke_circle(tx(16.0), ty(17.0), 9.0 * s, sw, color);
            line(canvas, 6.0, 7.0, 10.0, 4.5);
            line(canvas, 26.0, 7.0, 22.0, 4.5);
            line(canvas, 16.0, 12.0, 16.0, 17.5);
            line(canvas, 16.0, 17.5, 20.0, 20.0);
        }
        CarbonIcon::Play => {
            poly(canvas, &[(10.0, 6.0), (25.0, 16.0), (10.0, 26.0)], true);
        }
        CarbonIcon::Pause => {
            canvas.fill_rect(Rect::new(tx(9.0), ty(6.0), 5.0 * s, 20.0 * s), color);
            canvas.fill_rect(Rect::new(tx(18.0), ty(6.0), 5.0 * s, 20.0 * s), color);
        }
        CarbonIcon::SkipPrev => {
            canvas.fill_rect(Rect::new(tx(7.0), ty(8.0), 3.5 * s, 16.0 * s), color);
            poly(canvas, &[(24.0, 8.0), (12.5, 16.0), (24.0, 24.0)], true);
        }
        CarbonIcon::SkipNext => {
            poly(canvas, &[(8.0, 8.0), (19.5, 16.0), (8.0, 24.0)], true);
            canvas.fill_rect(Rect::new(tx(21.5), ty(8.0), 3.5 * s, 16.0 * s), color);
        }
        CarbonIcon::Usb => {
            canvas.stroke_circle(tx(16.0), ty(16.0), 10.0 * s, sw, color);
            canvas.stroke_circle(tx(16.0), ty(16.0), 6.0 * s, sw, color);
            canvas.fill_circle(tx(16.0), ty(16.0), 2.5 * s, color);
        }
        CarbonIcon::AutoRotate => {
            // Two opposing vertical-horizontal curved arrows matching Pixel 17 Auto-rotate tile
            poly(
                canvas,
                &[(9.0, 9.0), (14.5, 9.0), (14.5, 22.0), (8.0, 22.0)],
                false,
            );
            poly(canvas, &[(11.5, 6.0), (8.0, 9.0), (11.5, 12.0)], false);
            poly(
                canvas,
                &[(23.0, 23.0), (17.5, 23.0), (17.5, 10.0), (24.0, 10.0)],
                false,
            );
            poly(canvas, &[(20.5, 26.0), (24.0, 23.0), (20.5, 20.0)], false);
        }
        CarbonIcon::TorchLamp => {
            // Flashlight silhouette: flared reflector head + beam line + handle + switch dot
            canvas.fill_rect(Rect::new(tx(10.0), ty(5.0), 12.0 * s, 3.0 * s), color);
            poly(
                canvas,
                &[
                    (10.0, 9.5),
                    (22.0, 9.5),
                    (19.5, 14.5),
                    (19.5, 26.5),
                    (12.5, 26.5),
                    (12.5, 14.5),
                ],
                true,
            );
            canvas.fill_rect(Rect::new(tx(12.8), ty(14.5), 6.4 * s, 11.5 * s), color);
        }
        CarbonIcon::Mic => {
            // Capsule mic body + U-cradle + stem + base
            canvas.stroke_rounded_rect(
                Rect::new(tx(11.5), ty(4.5), 9.0 * s, 14.0 * s),
                [4.5 * s; 4],
                sw,
                color,
            );
            poly(
                canvas,
                &[
                    (8.0, 14.0),
                    (8.0, 18.0),
                    (11.5, 22.0),
                    (20.5, 22.0),
                    (24.0, 18.0),
                    (24.0, 14.0),
                ],
                false,
            );
            line(canvas, 16.0, 22.0, 16.0, 27.5);
            line(canvas, 11.5, 27.5, 20.5, 27.5);
        }
        CarbonIcon::Lens => {
            // Google Lens rounded viewfinder + center ring + corner dot
            poly(canvas, &[(6.0, 12.5), (6.0, 8.0), (12.0, 8.0)], false);
            poly(canvas, &[(20.0, 8.0), (26.0, 8.0), (26.0, 12.5)], false);
            poly(canvas, &[(6.0, 19.5), (6.0, 24.0), (12.5, 24.0)], false);
            line(canvas, 12.0, 8.0, 14.0, 5.5);
            line(canvas, 14.0, 5.5, 18.0, 5.5);
            line(canvas, 18.0, 5.5, 20.0, 8.0);
            canvas.stroke_circle(tx(16.0), ty(16.5), 4.5 * s, sw, color);
            canvas.fill_circle(tx(23.2), ty(22.8), 2.3 * s, color);
        }
        CarbonIcon::SparkleSearch => {
            // Magnifying glass + 4-point sparkle top-right
            canvas.stroke_circle(tx(13.5), ty(14.5), 7.5 * s, sw, color);
            line(canvas, 19.0, 20.0, 25.5, 26.5);
            line(canvas, 24.5, 5.0, 24.5, 12.0);
            line(canvas, 21.0, 8.5, 28.0, 8.5);
        }
        CarbonIcon::Screenshot => {
            // Four corner viewfinder brackets
            poly(canvas, &[(5.5, 12.0), (5.5, 6.0), (12.0, 6.0)], false);
            poly(canvas, &[(20.0, 6.0), (26.5, 6.0), (26.5, 12.0)], false);
            poly(canvas, &[(5.5, 20.0), (5.5, 26.0), (12.0, 26.0)], false);
            poly(canvas, &[(20.0, 26.0), (26.5, 26.0), (26.5, 20.0)], false);
        }
        CarbonIcon::TextSelect => {
            // Dashed selection frame + bottom-right pointer arrow
            for x_seg in [5.5, 11.5, 17.5] {
                line(canvas, x_seg, 6.0, x_seg + 3.2, 6.0);
            }
            for y_seg in [10.0, 15.5, 21.0] {
                line(canvas, 5.5, y_seg, 5.5, y_seg + 3.0);
            }
            line(canvas, 5.5, 25.5, 11.5, 25.5);
            line(canvas, 23.5, 6.0, 23.5, 13.0);
            poly(
                canvas,
                &[(15.5, 15.5), (15.5, 27.0), (19.5, 22.8), (25.5, 22.8)],
                true,
            );
        }
        CarbonIcon::LocationOff => {
            // Location pin with diagonal slash
            canvas.stroke_circle(tx(16.0), ty(12.5), 6.2 * s, sw, color);
            poly(canvas, &[(10.4, 16.0), (16.0, 27.0), (21.6, 16.0)], false);
            line(canvas, 6.0, 5.5, 26.0, 26.5);
        }
        CarbonIcon::BellVibrate => {
            // Bell body + clapper + side vibration arcs (matches Pixel 17 08_volume_hud.png)
            poly(
                canvas,
                &[
                    (9.0, 21.0),
                    (10.5, 13.5),
                    (13.0, 8.5),
                    (19.0, 8.5),
                    (21.5, 13.5),
                    (23.0, 21.0),
                ],
                true,
            );
            line(canvas, 7.5, 21.0, 24.5, 21.0);
            line(canvas, 14.0, 24.5, 18.0, 24.5);
            line(canvas, 16.0, 5.5, 16.0, 8.5);
            poly(canvas, &[(6.0, 11.5), (4.0, 15.0), (6.0, 18.5)], false);
            poly(canvas, &[(26.0, 11.5), (28.0, 15.0), (26.0, 18.5)], false);
        }
        CarbonIcon::BellOff => {
            poly(
                canvas,
                &[
                    (9.0, 21.0),
                    (10.5, 13.5),
                    (13.0, 8.5),
                    (19.0, 8.5),
                    (21.5, 13.5),
                    (23.0, 21.0),
                ],
                true,
            );
            line(canvas, 7.5, 21.0, 24.5, 21.0);
            line(canvas, 14.0, 24.5, 18.0, 24.5);
            line(canvas, 5.5, 5.5, 26.5, 26.5);
        }
        CarbonIcon::MusicNote => {
            // Clean eighth-note glyph (matches 08_volume_hud.png filled bar)
            canvas.fill_circle(tx(12.2), ty(22.2), 3.6 * s, color);
            line(canvas, 15.2, 22.0, 15.2, 7.5);
            line(canvas, 15.2, 7.5, 22.2, 9.8);
            line(canvas, 15.2, 11.2, 22.2, 13.5);
        }
        CarbonIcon::Sliders => {
            // Three horizontal mixer tracks with vertical thumbs (matches 08_volume_hud.png bottom button)
            line(canvas, 5.0, 8.5, 12.0, 8.5);
            line(canvas, 16.5, 8.5, 27.0, 8.5);
            line(canvas, 14.2, 5.5, 14.2, 11.5);
            line(canvas, 5.0, 16.0, 19.0, 16.0);
            line(canvas, 23.5, 16.0, 27.0, 16.0);
            line(canvas, 21.2, 13.0, 21.2, 19.0);
            line(canvas, 5.0, 23.5, 9.5, 23.5);
            line(canvas, 14.0, 23.5, 27.0, 23.5);
            line(canvas, 11.8, 20.5, 11.8, 26.5);
        }
        CarbonIcon::EmergencyStar => {
            // Bold 6-point medical/emergency asterisk (matches 09_power_menu.png)
            let sw_bold = (2.8 * s).max(1.8);
            canvas.stroke_line(tx(16.0), ty(6.0), tx(16.0), ty(26.0), sw_bold, color);
            canvas.stroke_line(tx(7.3), ty(11.0), tx(24.7), ty(21.0), sw_bold, color);
            canvas.stroke_line(tx(24.7), ty(11.0), tx(7.3), ty(21.0), sw_bold, color);
        }
        CarbonIcon::Restart => {
            // Circular restart arrow (matches 09_power_menu.png)
            poly(
                canvas,
                &[
                    (16.0, 6.5),
                    (22.6, 9.2),
                    (25.5, 16.0),
                    (22.6, 22.8),
                    (16.0, 25.5),
                    (9.4, 22.8),
                    (6.5, 16.0),
                    (9.4, 10.2),
                ],
                false,
            );
            poly(canvas, &[(16.0, 3.0), (16.0, 10.0), (11.5, 6.5)], true);
        }
        CarbonIcon::Share => {
            canvas.stroke_circle(tx(22.5), ty(8.0), 3.0 * s, sw, color);
            canvas.stroke_circle(tx(9.5), ty(16.0), 3.0 * s, sw, color);
            canvas.stroke_circle(tx(22.5), ty(24.0), 3.0 * s, sw, color);
            line(canvas, 12.2, 14.3, 19.8, 9.7);
            line(canvas, 12.2, 17.7, 19.8, 22.3);
        }
        CarbonIcon::EditPen => {
            poly(
                canvas,
                &[
                    (6.5, 25.5),
                    (8.5, 19.5),
                    (21.0, 7.0),
                    (25.0, 11.0),
                    (12.5, 23.5),
                ],
                true,
            );
            line(canvas, 18.2, 9.8, 22.2, 13.8);
        }
        CarbonIcon::CaptureMore => {
            rect(canvas, 7.5, 5.5, 17.0, 15.0);
            line(canvas, 16.0, 20.5, 16.0, 27.0);
            poly(canvas, &[(12.0, 23.5), (16.0, 27.5), (20.0, 23.5)], false);
        }
        CarbonIcon::Captions => {
            canvas.stroke_rounded_rect(
                Rect::new(tx(4.0), ty(7.5), 24.0 * s, 17.0 * s),
                [3.5 * s; 4],
                sw,
                color,
            );
            poly(
                canvas,
                &[(14.2, 13.0), (10.2, 13.0), (10.2, 19.0), (14.2, 19.0)],
                false,
            );
            poly(
                canvas,
                &[(22.0, 13.0), (18.0, 13.0), (18.0, 19.0), (22.0, 19.0)],
                false,
            );
        }
        CarbonIcon::Wrench => {
            line(canvas, 8.0, 24.0, 19.0, 13.0);
            poly(
                canvas,
                &[
                    (19.0, 13.0),
                    (19.0, 8.5),
                    (23.5, 6.0),
                    (22.0, 10.5),
                    (25.5, 11.5),
                    (22.0, 15.0),
                    (19.0, 13.0),
                ],
                false,
            );
            canvas.fill_circle(tx(8.2), ty(23.8), 2.3 * s, color);
        }
        CarbonIcon::Devices => {
            // Laptop/tablet frame + phone on right (matches 10_settings_main Connected devices)
            canvas.stroke_rounded_rect(
                Rect::new(tx(4.5), ty(9.0), 13.0 * s, 11.5 * s),
                [2.0 * s; 4],
                sw,
                color,
            );
            line(canvas, 3.0, 23.0, 16.5, 23.0);
            canvas.stroke_rounded_rect(
                Rect::new(tx(19.5), ty(11.0), 8.0 * s, 13.5 * s),
                [1.8 * s; 4],
                sw,
                color,
            );
        }
        CarbonIcon::Palette => {
            canvas.stroke_circle(tx(16.0), ty(16.0), 10.5 * s, sw, color);
            canvas.fill_circle(tx(12.0), ty(12.0), 1.9 * s, color);
            canvas.fill_circle(tx(19.5), ty(11.5), 1.9 * s, color);
            canvas.fill_circle(tx(10.5), ty(18.5), 1.9 * s, color);
            canvas.fill_circle(tx(17.5), ty(21.0), 2.1 * s, color);
        }
        CarbonIcon::ArrowLeft => {
            line(canvas, 25.0, 16.0, 7.5, 16.0);
            poly(canvas, &[(14.5, 9.0), (7.5, 16.0), (14.5, 23.0)], false);
        }
        CarbonIcon::InfoCircle => {
            canvas.stroke_circle(tx(16.0), ty(16.0), 11.0 * s, sw, color);
            canvas.fill_circle(tx(16.0), ty(10.8), 1.5 * s, color);
            line(canvas, 16.0, 15.0, 16.0, 22.0);
        }
    }
}
