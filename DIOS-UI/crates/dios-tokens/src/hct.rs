// SPDX-License-Identifier: Apache-2.0
//! Pure-Rust HCT / CAM16 color appearance model & solver ported from AOSP 17 `external/libmonet`.
//!
//! Provides bit-accurate Material 3 / Monet color synthesis matching Android 17 `ColorSpec2025`
//! (`Cam16`, `ViewingConditions::DEFAULT`, `HctSolver`, `Contrast`, `TonalPalette`), plus CIE76
//! `cielab_delta_e` for automated color-accuracy tests.

#![forbid(unsafe_code)]

use std::f64::consts::PI;

use crate::Rgba;

const WHITE_POINT_D65: [f64; 3] = [95.047, 100.0, 108.883];

const SRGB_TO_XYZ: [[f64; 3]; 3] = [
    [0.412_338_95, 0.357_620_64, 0.180_510_42],
    [0.212_6, 0.715_2, 0.072_2],
    [0.019_321_41, 0.119_163_82, 0.950_344_78],
];

const XYZ_TO_CAM16RGB: [[f64; 3]; 3] = [
    [0.401_288, 0.650_173, -0.051_461],
    [-0.250_268, 1.204_414, 0.045_854],
    [-0.002_079, 0.048_952, 0.953_127],
];

const SCALED_DISCOUNT_FROM_LINRGB: [[f64; 3]; 3] = [
    [
        0.001_200_833_568_784_504,
        0.002_389_694_492_170_889,
        0.000_279_574_288_586_112_4,
    ],
    [
        0.000_589_108_665_137_599_9,
        0.002_978_550_257_343_875_8,
        0.000_327_066_610_400_839_8,
    ],
    [
        0.000_101_466_924_916_405_72,
        0.000_536_421_435_918_669_4,
        0.003_297_940_177_071_207_6,
    ],
];

const LINRGB_FROM_SCALED_DISCOUNT: [[f64; 3]; 3] = [
    [
        1_373.219_870_959_423_1,
        -1_100.425_119_075_482_1,
        -7.278_681_089_101_213,
    ],
    [
        -271.815_969_077_903,
        559.658_046_594_073_3,
        -32.460_474_827_911_94,
    ],
    [
        1.962_289_959_966_566_6,
        -57.173_814_538_844_006,
        308.723_319_781_238_5,
    ],
];

const Y_FROM_LINRGB: [f64; 3] = [0.212_6, 0.715_2, 0.072_2];

#[inline]
fn matrix_multiply(row: [f64; 3], m: [[f64; 3]; 3]) -> [f64; 3] {
    [
        row[0] * m[0][0] + row[1] * m[0][1] + row[2] * m[0][2],
        row[0] * m[1][0] + row[1] * m[1][1] + row[2] * m[1][2],
        row[0] * m[2][0] + row[1] * m[2][1] + row[2] * m[2][2],
    ]
}

#[inline]
pub fn sanitize_degrees(degrees: f64) -> f64 {
    let mut d = degrees % 360.0;
    if d < 0.0 {
        d += 360.0;
    }
    d
}

#[inline]
fn sanitize_radians(angle: f64) -> f64 {
    (angle + PI * 8.0) % (PI * 2.0)
}

#[inline]
pub fn linearized(rgb_component: u8) -> f64 {
    let normalized = f64::from(rgb_component) / 255.0;
    if normalized <= 0.040_449_936 {
        normalized / 12.92 * 100.0
    } else {
        ((normalized + 0.055) / 1.055).powf(2.4) * 100.0
    }
}

#[inline]
pub fn delinearized(rgb_component: f64) -> u8 {
    let normalized = rgb_component / 100.0;
    let d = if normalized <= 0.003_130_8 {
        normalized * 12.92
    } else {
        1.055 * normalized.powf(1.0 / 2.4) - 0.055
    };
    (d * 255.0).round().clamp(0.0, 255.0) as u8
}

#[inline]
fn true_delinearized(rgb_component: f64) -> f64 {
    let normalized = rgb_component / 100.0;
    let d = if normalized <= 0.003_130_8 {
        normalized * 12.92
    } else {
        1.055 * normalized.powf(1.0 / 2.4) - 0.055
    };
    d * 255.0
}

#[inline]
fn lab_f(t: f64) -> f64 {
    const E: f64 = 216.0 / 24389.0;
    const KAPPA: f64 = 24389.0 / 27.0;
    if t > E {
        t.cbrt()
    } else {
        (KAPPA * t + 16.0) / 116.0
    }
}

#[inline]
fn lab_invf(ft: f64) -> f64 {
    const E: f64 = 216.0 / 24389.0;
    const KAPPA: f64 = 24389.0 / 27.0;
    let ft3 = ft * ft * ft;
    if ft3 > E {
        ft3
    } else {
        (116.0 * ft - 16.0) / KAPPA
    }
}

#[inline]
pub fn y_from_lstar(lstar: f64) -> f64 {
    100.0 * lab_invf((lstar + 16.0) / 116.0)
}

#[inline]
pub fn lstar_from_y(y: f64) -> f64 {
    lab_f(y / 100.0) * 116.0 - 16.0
}

#[inline]
pub fn lstar_from_rgb(c: Rgba) -> f64 {
    let lin = [linearized(c.r), linearized(c.g), linearized(c.b)];
    let y = matrix_multiply(lin, SRGB_TO_XYZ)[1];
    lstar_from_y(y)
}

#[inline]
fn rgb_from_lstar(lstar: f64) -> Rgba {
    let v = delinearized(y_from_lstar(lstar));
    Rgba::rgb(v, v, v)
}

#[inline]
fn rgb_from_linrgb(lin: [f64; 3]) -> Rgba {
    Rgba::rgb(
        delinearized(lin[0]),
        delinearized(lin[1]),
        delinearized(lin[2]),
    )
}

/// Convert sRGB color to CIE L*a*b* under D65 illuminant.
pub fn lab_from_rgb(c: Rgba) -> [f64; 3] {
    let lin = [linearized(c.r), linearized(c.g), linearized(c.b)];
    let xyz = matrix_multiply(lin, SRGB_TO_XYZ);
    let fx = lab_f(xyz[0] / WHITE_POINT_D65[0]);
    let fy = lab_f(xyz[1] / WHITE_POINT_D65[1]);
    let fz = lab_f(xyz[2] / WHITE_POINT_D65[2]);
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// Perceptual CIE76 `Delta-E` distance between two sRGB colors in D65 CIELAB space.
pub fn cielab_delta_e(a: Rgba, b: Rgba) -> f64 {
    let l1 = lab_from_rgb(a);
    let l2 = lab_from_rgb(b);
    let dl = l1[0] - l2[0];
    let da = l1[1] - l2[1];
    let db = l1[2] - l2[2];
    (dl * dl + da * da + db * db).sqrt()
}

/// CAM16 viewing conditions (matching `ViewingConditions.DEFAULT` in `libmonet`).
#[derive(Debug, Clone, Copy)]
struct ViewingConditions {
    aw: f64,
    nbb: f64,
    ncb: f64,
    c: f64,
    nc: f64,
    n: f64,
    rgb_d: [f64; 3],
    fl: f64,
    fl_root: f64,
    z: f64,
}

impl ViewingConditions {
    fn default_srgb() -> Self {
        let adapting_lum = 200.0 / PI * y_from_lstar(50.0) / 100.0;
        let bg_lstar = 50.0;
        let surround = 2.0;
        let wp = WHITE_POINT_D65;
        let m = XYZ_TO_CAM16RGB;
        let r_w = wp[0] * m[0][0] + wp[1] * m[0][1] + wp[2] * m[0][2];
        let g_w = wp[0] * m[1][0] + wp[1] * m[1][1] + wp[2] * m[1][2];
        let b_w = wp[0] * m[2][0] + wp[1] * m[2][1] + wp[2] * m[2][2];
        let f = 0.8 + surround / 10.0;
        let c = 0.59 + (0.69 - 0.59) * ((f - 0.9) * 10.0);
        let d = (f * (1.0 - (1.0 / 3.6) * ((-adapting_lum - 42.0) / 92.0).exp())).clamp(0.0, 1.0);
        let nc = f;
        let rgb_d = [
            d * (100.0 / r_w) + 1.0 - d,
            d * (100.0 / g_w) + 1.0 - d,
            d * (100.0 / b_w) + 1.0 - d,
        ];
        let k = 1.0 / (5.0 * adapting_lum + 1.0);
        let k4 = k * k * k * k;
        let k4_f = 1.0 - k4;
        let fl = k4 * adapting_lum + 0.1 * k4_f * k4_f * (5.0 * adapting_lum).cbrt();
        let n = y_from_lstar(bg_lstar) / wp[1];
        let z = 1.48 + n.sqrt();
        let nbb = 0.725 / n.powf(0.2);
        let ncb = nbb;
        let adapt = |v: f64| -> f64 {
            let af = v.powf(0.42);
            (400.0 * af) / (af + 27.13)
        };
        let ra = adapt(fl * rgb_d[0] * r_w / 100.0);
        let ga = adapt(fl * rgb_d[1] * g_w / 100.0);
        let ba = adapt(fl * rgb_d[2] * b_w / 100.0);
        let aw = (2.0 * ra + ga + 0.05 * ba) * nbb;
        Self {
            aw,
            nbb,
            ncb,
            c,
            nc,
            n,
            rgb_d,
            fl,
            fl_root: fl.powf(0.25),
            z,
        }
    }
}

/// CAM16 hue/chroma/lightness extracted from an sRGB color.
#[derive(Debug, Clone, Copy)]
pub struct Cam16 {
    pub hue: f64,
    pub chroma: f64,
    pub j: f64,
}

impl Cam16 {
    pub fn from_rgb(c: Rgba) -> Self {
        let vc = ViewingConditions::default_srgb();
        let lin = [linearized(c.r), linearized(c.g), linearized(c.b)];
        let xyz = matrix_multiply(lin, SRGB_TO_XYZ);
        let m = XYZ_TO_CAM16RGB;
        let rt = xyz[0] * m[0][0] + xyz[1] * m[0][1] + xyz[2] * m[0][2];
        let gt = xyz[0] * m[1][0] + xyz[1] * m[1][1] + xyz[2] * m[1][2];
        let bt = xyz[0] * m[2][0] + xyz[1] * m[2][1] + xyz[2] * m[2][2];

        let rd = vc.rgb_d[0] * rt;
        let gd = vc.rgb_d[1] * gt;
        let bd = vc.rgb_d[2] * bt;

        let adapt = |v: f64| -> f64 {
            let af = (vc.fl * v.abs() / 100.0).powf(0.42);
            v.signum() * 400.0 * af / (af + 27.13)
        };
        let ra = adapt(rd);
        let ga = adapt(gd);
        let ba = adapt(bd);

        let a = (11.0 * ra - 12.0 * ga + ba) / 11.0;
        let b = (ra + ga - 2.0 * ba) / 9.0;
        let u = (20.0 * ra + 20.0 * ga + 21.0 * ba) / 20.0;
        let p2 = (40.0 * ra + 20.0 * ga + ba) / 20.0;

        let hue = sanitize_degrees(b.atan2(a).to_degrees());
        let ac = p2 * vc.nbb;
        let j = 100.0 * (ac / vc.aw).powf(vc.c * vc.z);

        let hue_prime = if hue < 20.14 { hue + 360.0 } else { hue };
        let e_hue = 0.25 * ((hue_prime.to_radians() + 2.0).cos() + 3.8);
        let p1 = 50_000.0 / 13.0 * e_hue * vc.nc * vc.ncb;
        let t = p1 * a.hypot(b) / (u + 0.305);
        let alpha = (1.64 - 0.29_f64.powf(vc.n)).powf(0.73) * t.powf(0.9);
        let chroma = alpha * (j / 100.0).sqrt();
        let _ = vc.fl_root;
        Self { hue, chroma, j }
    }
}

/// Exact HCT color (CAM16 hue & chroma + CIE L* tone).
#[derive(Debug, Clone, Copy)]
pub struct Hct {
    pub hue: f64,
    pub chroma: f64,
    pub tone: f64,
    argb: Rgba,
}

impl Hct {
    pub fn from_rgb(c: Rgba) -> Self {
        let cam = Cam16::from_rgb(c);
        Self {
            hue: cam.hue,
            chroma: cam.chroma,
            tone: lstar_from_rgb(c),
            argb: c,
        }
    }

    pub fn from_hct(hue: f64, chroma: f64, tone: f64) -> Self {
        let rgb = solve_to_rgb(hue, chroma, tone);
        Self::from_rgb(rgb)
    }

    #[inline]
    pub const fn to_rgb(self) -> Rgba {
        self.argb
    }

    #[inline]
    pub fn is_blue(hue: f64) -> bool {
        (250.0..270.0).contains(&hue)
    }

    #[inline]
    pub fn is_yellow(hue: f64) -> bool {
        (105.0..125.0).contains(&hue)
    }

    #[inline]
    pub fn is_cyan(hue: f64) -> bool {
        (170.0..207.0).contains(&hue)
    }
}

/// Piecewise hue lookup matching `DynamicScheme.getPiecewiseValue`.
pub fn piecewise_hue(source_hue: f64, breakpoints: &[f64], values: &[f64]) -> f64 {
    let size = (breakpoints.len().saturating_sub(1)).min(values.len());
    for i in 0..size {
        if source_hue >= breakpoints[i] && source_hue < breakpoints[i + 1] {
            return sanitize_degrees(values[i]);
        }
    }
    source_hue
}

/// Piecewise hue rotation matching `DynamicScheme.getRotatedHue`.
pub fn rotated_hue(source_hue: f64, breakpoints: &[f64], rotations: &[f64]) -> f64 {
    let size = (breakpoints.len().saturating_sub(1)).min(rotations.len());
    let rot = if size == 0 {
        0.0
    } else {
        piecewise_hue(source_hue, breakpoints, rotations)
    };
    sanitize_degrees(source_hue + rot)
}

#[derive(Debug, Clone, Copy)]
pub struct TonalPalette {
    pub hue: f64,
    pub chroma: f64,
}

impl TonalPalette {
    pub const fn from_hue_and_chroma(hue: f64, chroma: f64) -> Self {
        Self { hue, chroma }
    }

    pub fn tone_rgb(self, tone: f64) -> Rgba {
        if (tone - 99.0).abs() < 1e-6 && Hct::is_yellow(self.hue) {
            let a = solve_to_rgb(self.hue, self.chroma, 98.0);
            let b = solve_to_rgb(self.hue, self.chroma, 100.0);
            return Rgba::rgb(
                ((u16::from(a.r) + u16::from(b.r)) / 2) as u8,
                ((u16::from(a.g) + u16::from(b.g)) / 2) as u8,
                ((u16::from(a.b) + u16::from(b.b)) / 2) as u8,
            );
        }
        solve_to_rgb(self.hue, self.chroma, tone)
    }

    pub fn with_chroma_mult(self, tone: f64, mult: f64) -> Rgba {
        if (mult - 1.0).abs() < 1e-9 {
            return self.tone_rgb(tone);
        }
        let chroma = self.chroma * mult;
        if (tone - 99.0).abs() < 1e-6 && Hct::is_yellow(self.hue) {
            return TonalPalette::from_hue_and_chroma(self.hue, chroma).tone_rgb(tone);
        }
        solve_to_rgb(self.hue, chroma, tone)
    }
}

#[inline]
pub fn ratio_of_ys(y1: f64, y2: f64) -> f64 {
    let lighter = y1.max(y2);
    let darker = y1.min(y2);
    (lighter + 5.0) / (darker + 5.0)
}

#[inline]
pub fn ratio_of_tones(t1: f64, t2: f64) -> f64 {
    ratio_of_ys(y_from_lstar(t1), y_from_lstar(t2))
}

pub fn contrast_lighter(tone: f64, ratio: f64) -> f64 {
    if !(0.0..=100.0).contains(&tone) {
        return -1.0;
    }
    let dark_y = y_from_lstar(tone);
    let light_y = ratio * (dark_y + 5.0) - 5.0;
    if !(0.0..=100.0).contains(&light_y) {
        return -1.0;
    }
    let real = ratio_of_ys(light_y, dark_y);
    if real < ratio && (real - ratio).abs() > 0.04 {
        return -1.0;
    }
    let ret = lstar_from_y(light_y) + 0.4;
    if !(0.0..=100.0).contains(&ret) {
        return -1.0;
    }
    ret
}

pub fn contrast_darker(tone: f64, ratio: f64) -> f64 {
    if !(0.0..=100.0).contains(&tone) {
        return -1.0;
    }
    let light_y = y_from_lstar(tone);
    let dark_y = ((light_y + 5.0) / ratio) - 5.0;
    if !(0.0..=100.0).contains(&dark_y) {
        return -1.0;
    }
    let real = ratio_of_ys(light_y, dark_y);
    if real < ratio && (real - ratio).abs() > 0.04 {
        return -1.0;
    }
    let ret = lstar_from_y(dark_y) - 0.4;
    if !(0.0..=100.0).contains(&ret) {
        return -1.0;
    }
    ret
}

pub fn foreground_tone(bg_tone: f64, ratio: f64) -> f64 {
    let lighter = {
        let s = contrast_lighter(bg_tone, ratio);
        if s < 0.0 { 100.0 } else { s }
    };
    let darker = contrast_darker(bg_tone, ratio).max(0.0);
    let lr = ratio_of_tones(lighter, bg_tone);
    let dr = ratio_of_tones(darker, bg_tone);
    let prefer_light = bg_tone.round() < 60.0;
    if prefer_light {
        let negligible = (lr - dr).abs() < 0.1 && lr < ratio && dr < ratio;
        if lr >= ratio || lr >= dr || negligible {
            lighter
        } else {
            darker
        }
    } else if dr >= ratio || dr >= lr {
        darker
    } else {
        lighter
    }
}

// =========================================================================
// HctSolver (ported directly from `external/libmonet/hct/HctSolver.java`)
// =========================================================================

#[inline]
fn chromatic_adaptation(component: f64) -> f64 {
    let af = component.abs().powf(0.42);
    component.signum() * 400.0 * af / (af + 27.13)
}

#[inline]
fn inverse_chromatic_adaptation(adapted: f64) -> f64 {
    let aa = adapted.abs();
    let base = (27.13 * aa / (400.0 - aa)).max(0.0);
    adapted.signum() * base.powf(1.0 / 0.42)
}

#[inline]
fn hue_of(linrgb: [f64; 3]) -> f64 {
    let sd = matrix_multiply(linrgb, SCALED_DISCOUNT_FROM_LINRGB);
    let ra = chromatic_adaptation(sd[0]);
    let ga = chromatic_adaptation(sd[1]);
    let ba = chromatic_adaptation(sd[2]);
    let a = (11.0 * ra - 12.0 * ga + ba) / 11.0;
    let b = (ra + ga - 2.0 * ba) / 9.0;
    b.atan2(a)
}

#[inline]
fn are_in_cyclic_order(a: f64, b: f64, c: f64) -> bool {
    sanitize_radians(b - a) < sanitize_radians(c - a)
}

#[inline]
fn lerp_point(source: [f64; 3], t: f64, target: [f64; 3]) -> [f64; 3] {
    [
        source[0] + (target[0] - source[0]) * t,
        source[1] + (target[1] - source[1]) * t,
        source[2] + (target[2] - source[2]) * t,
    ]
}

#[inline]
fn set_coordinate(source: [f64; 3], coord: f64, target: [f64; 3], axis: usize) -> [f64; 3] {
    let t = (coord - source[axis]) / (target[axis] - source[axis]);
    lerp_point(source, t, target)
}

#[inline]
fn is_bounded(x: f64) -> bool {
    (0.0..=100.0).contains(&x)
}

fn nth_vertex(y: f64, n: usize) -> [f64; 3] {
    let [kr, kg, kb] = Y_FROM_LINRGB;
    let coord_a = if n % 4 <= 1 { 0.0 } else { 100.0 };
    let coord_b = if n.is_multiple_of(2) { 0.0 } else { 100.0 };
    if n < 4 {
        let (g, b) = (coord_a, coord_b);
        let r = (y - g * kg - b * kb) / kr;
        if is_bounded(r) { [r, g, b] } else { [-1.0; 3] }
    } else if n < 8 {
        let (b, r) = (coord_a, coord_b);
        let g = (y - r * kr - b * kb) / kg;
        if is_bounded(g) { [r, g, b] } else { [-1.0; 3] }
    } else {
        let (r, g) = (coord_a, coord_b);
        let b = (y - r * kr - g * kg) / kb;
        if is_bounded(b) { [r, g, b] } else { [-1.0; 3] }
    }
}

fn bisect_to_segment(y: f64, target_hue: f64) -> ([f64; 3], [f64; 3]) {
    let mut left = [-1.0; 3];
    let mut right = left;
    let mut left_hue = 0.0;
    let mut right_hue = 0.0;
    let mut initialized = false;
    let mut uncut = true;
    for n in 0..12 {
        let mid = nth_vertex(y, n);
        if mid[0] < 0.0 {
            continue;
        }
        let mid_hue = hue_of(mid);
        if !initialized {
            left = mid;
            right = mid;
            left_hue = mid_hue;
            right_hue = mid_hue;
            initialized = true;
            continue;
        }
        if uncut || are_in_cyclic_order(left_hue, mid_hue, right_hue) {
            uncut = false;
            if are_in_cyclic_order(left_hue, target_hue, mid_hue) {
                right = mid;
                right_hue = mid_hue;
            } else {
                left = mid;
                left_hue = mid_hue;
            }
        }
    }
    (left, right)
}

#[inline]
fn critical_plane_linrgb(idx: i32) -> f64 {
    let s = (idx as f64 + 0.5) / 255.0;
    if s <= 0.040_449_936 {
        s / 12.92 * 100.0
    } else {
        ((s + 0.055) / 1.055).powf(2.4) * 100.0
    }
}

fn bisect_to_limit(y: f64, target_hue: f64) -> [f64; 3] {
    let (mut left, mut right) = bisect_to_segment(y, target_hue);
    let mut left_hue = hue_of(left);
    for axis in 0..3 {
        if (left[axis] - right[axis]).abs() > 0.0 {
            let (mut l_plane, mut r_plane) = if left[axis] < right[axis] {
                (
                    (true_delinearized(left[axis]) - 0.5).floor() as i32,
                    (true_delinearized(right[axis]) - 0.5).ceil() as i32,
                )
            } else {
                (
                    (true_delinearized(left[axis]) - 0.5).ceil() as i32,
                    (true_delinearized(right[axis]) - 0.5).floor() as i32,
                )
            };
            for _ in 0..8 {
                if (r_plane - l_plane).abs() <= 1 {
                    break;
                }
                let m_plane = ((l_plane + r_plane) as f64 * 0.5).floor() as i32;
                let mid_coord = critical_plane_linrgb(m_plane.clamp(0, 254));
                let mid = set_coordinate(left, mid_coord, right, axis);
                let mid_hue = hue_of(mid);
                if are_in_cyclic_order(left_hue, target_hue, mid_hue) {
                    right = mid;
                    r_plane = m_plane;
                } else {
                    left = mid;
                    left_hue = mid_hue;
                    l_plane = m_plane;
                }
            }
        }
    }
    [
        (left[0] + right[0]) * 0.5,
        (left[1] + right[1]) * 0.5,
        (left[2] + right[2]) * 0.5,
    ]
}

fn find_result_by_j(hue_radians: f64, chroma: f64, y: f64) -> Option<Rgba> {
    let vc = ViewingConditions::default_srgb();
    let mut j = y.sqrt() * 11.0;
    let t_inner_coeff = 1.0 / (1.64 - 0.29_f64.powf(vc.n)).powf(0.73);
    let e_hue = 0.25 * ((hue_radians + 2.0).cos() + 3.8);
    let p1 = e_hue * (50_000.0 / 13.0) * vc.nc * vc.ncb;
    let (h_sin, h_cos) = hue_radians.sin_cos();

    for iter in 0..5 {
        let j_norm = j / 100.0;
        let alpha = if chroma == 0.0 || j == 0.0 {
            0.0
        } else {
            chroma / j_norm.sqrt()
        };
        let t = (alpha * t_inner_coeff).powf(1.0 / 0.9);
        let ac = vc.aw * j_norm.powf(1.0 / vc.c / vc.z);
        let p2 = ac / vc.nbb;
        let gamma = 23.0 * (p2 + 0.305) * t / (23.0 * p1 + 11.0 * t * h_cos + 108.0 * t * h_sin);
        let a = gamma * h_cos;
        let b = gamma * h_sin;
        let ra = (460.0 * p2 + 451.0 * a + 288.0 * b) / 1403.0;
        let ga = (460.0 * p2 - 891.0 * a - 261.0 * b) / 1403.0;
        let ba = (460.0 * p2 - 220.0 * a - 6300.0 * b) / 1403.0;
        let rc = inverse_chromatic_adaptation(ra);
        let gc = inverse_chromatic_adaptation(ga);
        let bc = inverse_chromatic_adaptation(ba);
        let linrgb = matrix_multiply([rc, gc, bc], LINRGB_FROM_SCALED_DISCOUNT);
        if linrgb[0] < 0.0 || linrgb[1] < 0.0 || linrgb[2] < 0.0 {
            return None;
        }
        let fnj = Y_FROM_LINRGB[0] * linrgb[0]
            + Y_FROM_LINRGB[1] * linrgb[1]
            + Y_FROM_LINRGB[2] * linrgb[2];
        if fnj <= 0.0 {
            return None;
        }
        if iter == 4 || (fnj - y).abs() < 0.002 {
            if linrgb[0] > 100.01 || linrgb[1] > 100.01 || linrgb[2] > 100.01 {
                return None;
            }
            return Some(rgb_from_linrgb(linrgb));
        }
        j -= (fnj - y) * j / (2.0 * fnj);
    }
    None
}

/// Exact sRGB gamut-mapped solution for CAM16 `(hue_deg, chroma)` at CIE `L*` `lstar`.
pub fn solve_to_rgb(hue_deg: f64, chroma: f64, lstar: f64) -> Rgba {
    if chroma < 0.0001 || lstar < 0.0001 || lstar > 99.9999 {
        return rgb_from_lstar(lstar);
    }
    let hue_rad = sanitize_degrees(hue_deg) / 180.0 * PI;
    let y = y_from_lstar(lstar);
    if let Some(exact) = find_result_by_j(hue_rad, chroma, y) {
        return exact;
    }
    rgb_from_linrgb(bisect_to_limit(y, hue_rad))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hct_roundtrip_and_delta_e_zero_for_identical() {
        let src = Rgba::from_rgb_hex(0x1B6EF3);
        let hct = Hct::from_rgb(src);
        let back = solve_to_rgb(hct.hue, hct.chroma, hct.tone);
        assert!(
            cielab_delta_e(src, back) < 1.0,
            "HCT roundtrip drifted: src={src:?} back={back:?} hct={hct:?}"
        );
        assert_eq!(cielab_delta_e(src, src), 0.0);
    }
}
