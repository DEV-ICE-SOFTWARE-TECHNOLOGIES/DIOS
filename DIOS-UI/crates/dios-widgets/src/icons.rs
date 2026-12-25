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
    }
}
