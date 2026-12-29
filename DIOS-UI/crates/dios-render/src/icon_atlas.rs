// SPDX-License-Identifier: Apache-2.0
//! Zero-Blob HiDPI AOSP-17 VectorDrawable atlas rasterized at startup via `tiny-skia`.
//!
//! Pure text `pathData` strings from `dios-widgets::aosp_icons` are rasterized into a
//! single `1024×1024` straight-alpha white-mask `Rgba8UnormSrgb` texture (`96×96px`
//! cells with `4px` padding, up to `100` icons), eliminating edge halos under linear
//! filtering and allowing dynamic Monet tinting via `ui_2d.wgsl` (`mode == 8`).

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use dios_widgets::CarbonIcon;
use dios_widgets::TextureId;
use dios_widgets::aosp_icons::{AOSP_VECTOR_ICONS, vector_icon_index};
use tiny_skia::{Color, FillRule, Paint, Path, PathBuilder, Pixmap, Transform};

use crate::text::ShelfPacker;
use crate::textures::TextureStore;

pub const ATLAS_SIZE: u32 = 1024;
pub const CELL_SIZE: u32 = 96;
pub const CELL_PAD: f32 = 4.0;
pub const ATLAS_COLS: u32 = 10;

/// GPU-resident on-demand exact target-DPI vector icon cache.
///
/// Each `(CarbonIcon, target_px)` pair is rasterized directly via `tiny-skia` into a
/// `(target_px + 2) × (target_px + 2)` straight-alpha white-mask cell with a `1px`
/// transparent-white gutter, eliminating fractional GPU scaling blur and neighbor bleed.
pub struct IconAtlas {
    texture_id: Option<TextureId>,
    packer: ShelfPacker,
    cache: HashMap<(CarbonIcon, u16), ([f32; 2], [f32; 2])>,
    uvs: Vec<[f32; 4]>,
}

impl Default for IconAtlas {
    fn default() -> Self {
        Self::new()
    }
}

impl IconAtlas {
    pub fn new() -> Self {
        Self {
            texture_id: None,
            packer: ShelfPacker::new(ATLAS_SIZE),
            cache: HashMap::with_capacity(128),
            uvs: Vec::new(),
        }
    }

    fn clear_atlas_buffer() -> Vec<u8> {
        let mut atlas = vec![0u8; (ATLAS_SIZE as usize) * (ATLAS_SIZE as usize) * 4];
        for px in atlas.as_chunks_mut::<4>().0 {
            px[0] = 255;
            px[1] = 255;
            px[2] = 255;
            px[3] = 0;
        }
        atlas
    }

    /// Lazily allocates the empty straight-alpha white atlas texture once.
    pub fn ensure_atlas_texture(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        textures: &mut TextureStore,
        tex_bgl: &wgpu::BindGroupLayout,
    ) -> TextureId {
        if let Some(id) = self.texture_id {
            return id;
        }
        let atlas = Self::clear_atlas_buffer();
        let id = textures.upload_rgba(device, queue, tex_bgl, ATLAS_SIZE, ATLAS_SIZE, &atlas);
        self.texture_id = Some(id);
        id
    }

    /// Backwards-compatible hook ensuring the backing atlas texture exists.
    pub fn ensure_uploaded(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        textures: &mut TextureStore,
        tex_bgl: &wgpu::BindGroupLayout,
    ) -> TextureId {
        self.ensure_atlas_texture(device, queue, textures, tex_bgl)
    }

    /// Returns or rasterizes `icon` at the exact physical pixel size `target_px` (clamped `12..=256`).
    pub fn get_or_rasterize(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        textures: &mut TextureStore,
        tex_bgl: &wgpu::BindGroupLayout,
        icon: CarbonIcon,
        target_px: u32,
    ) -> Option<(TextureId, [f32; 2], [f32; 2])> {
        vector_icon_index(icon)?;
        let sz = target_px.clamp(12, 256);
        let tex_id = self.ensure_atlas_texture(device, queue, textures, tex_bgl);
        let key = (icon, sz as u16);
        if let Some(&(uv_min, uv_max)) = self.cache.get(&key) {
            return Some((tex_id, uv_min, uv_max));
        }

        let cell = sz + 2;
        let rgba = rasterize_icon_exact_px(icon, sz)?;
        let (x, y, reset) = self.packer.alloc(cell, cell)?;
        if reset {
            self.cache.clear();
            let clear = Self::clear_atlas_buffer();
            textures.write_subrect(queue, tex_id, 0, 0, ATLAS_SIZE, ATLAS_SIZE, &clear);
        }
        textures.write_subrect(queue, tex_id, x, y, cell, cell, &rgba);

        // Exact pixel-aligned UV skipping the 1px transparent-white gutter on every edge.
        let inv = 1.0 / ATLAS_SIZE as f32;
        let uv_min = [(x + 1) as f32 * inv, (y + 1) as f32 * inv];
        let uv_max = [(x + 1 + sz) as f32 * inv, (y + 1 + sz) as f32 * inv];
        self.cache.insert(key, (uv_min, uv_max));
        Some((tex_id, uv_min, uv_max))
    }

    /// Returns cached UVs if already populated.
    pub fn uv_for(&self, icon: CarbonIcon) -> Option<(TextureId, [f32; 2], [f32; 2])> {
        let tex_id = self.texture_id?;
        let idx = vector_icon_index(icon)?;
        let uv = *self.uvs.get(idx)?;
        Some((tex_id, [uv[0], uv[1]], [uv[2], uv[3]]))
    }
}

/// Rasterizes a single AOSP-17 vector icon at exact physical size `target_px × target_px`
/// inside a `(target_px + 2) × (target_px + 2)` straight-alpha white RGBA8 cell (1px gutter).
pub fn rasterize_icon_exact_px(icon: CarbonIcon, target_px: u32) -> Option<Vec<u8>> {
    let idx = vector_icon_index(icon)?;
    let (_, def) = &AOSP_VECTOR_ICONS[idx];
    let sz = target_px.clamp(12, 256);
    let cell = sz + 2;
    let mut pixmap = Pixmap::new(cell, cell)?;

    let mut paint = Paint::default();
    paint.set_color(Color::WHITE);
    paint.anti_alias = true;

    let vw = def.viewport_w.max(1.0);
    let vh = def.viewport_h.max(1.0);
    let scale = sz as f32 / vw.max(vh);
    let tx = 1.0 + (sz as f32 - vw * scale) * 0.5;
    let ty = 1.0 + (sz as f32 - vh * scale) * 0.5;
    let xf = Transform::from_scale(scale, scale).post_translate(tx, ty);

    for pdef in def.paths {
        if let Some(path) = parse_svg_path(pdef.d) {
            let rule = if pdef.even_odd {
                FillRule::EvenOdd
            } else {
                FillRule::Winding
            };
            pixmap.fill_path(&path, &paint, rule, xf, None);
        }
    }

    let mut out = vec![0u8; (cell as usize) * (cell as usize) * 4];
    for (dst, src) in out.as_chunks_mut::<4>().0.iter_mut().zip(pixmap.pixels()) {
        dst[0] = 255;
        dst[1] = 255;
        dst[2] = 255;
        dst[3] = src.alpha();
    }
    Some(out)
}

/// Rasterizes all curated AOSP-17 vector icons into a white straight-alpha RGBA8 atlas.
pub fn rasterize_atlas_rgba() -> (u32, u32, Vec<u8>, Vec<[f32; 4]>) {
    let w = ATLAS_SIZE;
    let h = ATLAS_SIZE;
    let mut atlas = vec![0u8; (w as usize) * (h as usize) * 4];
    // Pre-fill RGB=255, A=0 everywhere so linear sampling against transparent borders never darkens.
    for px in atlas.as_chunks_mut::<4>().0 {
        px[0] = 255;
        px[1] = 255;
        px[2] = 255;
        px[3] = 0;
    }

    let mut uvs = Vec::with_capacity(AOSP_VECTOR_ICONS.len());
    let mut paint = Paint::default();
    paint.set_color(Color::WHITE);
    paint.anti_alias = true;

    let inner = (CELL_SIZE as f32 - 2.0 * CELL_PAD).max(1.0);
    let inv_w = 1.0 / w as f32;
    let inv_h = 1.0 / h as f32;

    for (idx, (_icon, def)) in AOSP_VECTOR_ICONS.iter().enumerate() {
        let idx_u = idx as u32;
        let col = idx_u % ATLAS_COLS;
        let row = idx_u / ATLAS_COLS;
        let dst_x = col * CELL_SIZE;
        let dst_y = row * CELL_SIZE;

        if dst_y + CELL_SIZE <= h
            && let Some(mut pixmap) = Pixmap::new(CELL_SIZE, CELL_SIZE)
        {
            let vw = def.viewport_w.max(1.0);
            let vh = def.viewport_h.max(1.0);
            let scale = inner / vw.max(vh);
            let tx = (CELL_SIZE as f32 - vw * scale) * 0.5;
            let ty = (CELL_SIZE as f32 - vh * scale) * 0.5;
            let xf = Transform::from_scale(scale, scale).post_translate(tx, ty);

            for pdef in def.paths {
                if let Some(path) = parse_svg_path(pdef.d) {
                    let rule = if pdef.even_odd {
                        FillRule::EvenOdd
                    } else {
                        FillRule::Winding
                    };
                    pixmap.fill_path(&path, &paint, rule, xf, None);
                }
            }

            let src = pixmap.pixels();
            let cs = CELL_SIZE as usize;
            let aw = w as usize;
            for py in 0..cs {
                let row_dst = ((dst_y as usize) + py) * aw + (dst_x as usize);
                let row_src = py * cs;
                for px in 0..cs {
                    let a = src[row_src + px].alpha();
                    let off = (row_dst + px) * 4;
                    atlas[off + 3] = a;
                }
            }
        }

        // Half-texel inset avoids neighbor bleed under bilinear filtering.
        let u0 = (dst_x as f32 + 0.5) * inv_w;
        let v0 = (dst_y as f32 + 0.5) * inv_h;
        let u1 = ((dst_x + CELL_SIZE) as f32 - 0.5) * inv_w;
        let v1 = ((dst_y + CELL_SIZE) as f32 - 0.5) * inv_h;
        uvs.push([u0, v0, u1, v1]);
    }

    (w, h, atlas, uvs)
}

/// Parses an SVG / Android VectorDrawable `pathData` string into a `tiny_skia::Path`.
///
/// Supports `M/m`, `L/l`, `H/h`, `V/v`, `C/c`, `S/s`, `Q/q`, `T/t`, `A/a`, and `Z/z`,
/// including implicit repeated commands, compressed arc flags, and adjacent signed numbers.
pub fn parse_svg_path(d: &str) -> Option<Path> {
    let mut pb = PathBuilder::new();
    let mut cursor = PathCursor::new(d);

    let mut cmd: u8 = 0;
    let mut cx = 0.0f32;
    let mut cy = 0.0f32;
    let mut sx = 0.0f32;
    let mut sy = 0.0f32;
    let mut last_ctrl: Option<(f32, f32)> = None;
    let mut prev_cmd: u8 = 0;

    while {
        cursor.skip_ws_comma();
        !cursor.is_eof()
    } {
        if let Some(ch) = cursor.peek_command() {
            cmd = ch;
            cursor.bump();
        } else if cmd == 0 {
            return None;
        }

        match cmd {
            b'M' | b'm' => {
                let rel = cmd == b'm';
                let x = cursor.next_f32()?;
                let y = cursor.next_f32()?;
                if rel {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                pb.move_to(cx, cy);
                sx = cx;
                sy = cy;
                last_ctrl = None;
                prev_cmd = cmd;
                // Subsequent implicit pairs behave as LineTo.
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                let rel = cmd == b'l';
                let x = cursor.next_f32()?;
                let y = cursor.next_f32()?;
                if rel {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                pb.line_to(cx, cy);
                last_ctrl = None;
                prev_cmd = cmd;
            }
            b'H' | b'h' => {
                let x = cursor.next_f32()?;
                cx = if cmd == b'h' { cx + x } else { x };
                pb.line_to(cx, cy);
                last_ctrl = None;
                prev_cmd = cmd;
            }
            b'V' | b'v' => {
                let y = cursor.next_f32()?;
                cy = if cmd == b'v' { cy + y } else { y };
                pb.line_to(cx, cy);
                last_ctrl = None;
                prev_cmd = cmd;
            }
            b'C' | b'c' => {
                let rel = cmd == b'c';
                let x1 = cursor.next_f32()?;
                let y1 = cursor.next_f32()?;
                let x2 = cursor.next_f32()?;
                let y2 = cursor.next_f32()?;
                let x = cursor.next_f32()?;
                let y = cursor.next_f32()?;
                let (ax1, ay1, ax2, ay2, ax, ay) = if rel {
                    (cx + x1, cy + y1, cx + x2, cy + y2, cx + x, cy + y)
                } else {
                    (x1, y1, x2, y2, x, y)
                };
                pb.cubic_to(ax1, ay1, ax2, ay2, ax, ay);
                last_ctrl = Some((ax2, ay2));
                cx = ax;
                cy = ay;
                prev_cmd = cmd;
            }
            b'S' | b's' => {
                let rel = cmd == b's';
                let (ax1, ay1) = if matches!(prev_cmd, b'C' | b'c' | b'S' | b's')
                    && let Some((lx, ly)) = last_ctrl
                {
                    (2.0 * cx - lx, 2.0 * cy - ly)
                } else {
                    (cx, cy)
                };
                let x2 = cursor.next_f32()?;
                let y2 = cursor.next_f32()?;
                let x = cursor.next_f32()?;
                let y = cursor.next_f32()?;
                let (ax2, ay2, ax, ay) = if rel {
                    (cx + x2, cy + y2, cx + x, cy + y)
                } else {
                    (x2, y2, x, y)
                };
                pb.cubic_to(ax1, ay1, ax2, ay2, ax, ay);
                last_ctrl = Some((ax2, ay2));
                cx = ax;
                cy = ay;
                prev_cmd = cmd;
            }
            b'Q' | b'q' => {
                let rel = cmd == b'q';
                let x1 = cursor.next_f32()?;
                let y1 = cursor.next_f32()?;
                let x = cursor.next_f32()?;
                let y = cursor.next_f32()?;
                let (ax1, ay1, ax, ay) = if rel {
                    (cx + x1, cy + y1, cx + x, cy + y)
                } else {
                    (x1, y1, x, y)
                };
                pb.quad_to(ax1, ay1, ax, ay);
                last_ctrl = Some((ax1, ay1));
                cx = ax;
                cy = ay;
                prev_cmd = cmd;
            }
            b'T' | b't' => {
                let rel = cmd == b't';
                let (ax1, ay1) = if matches!(prev_cmd, b'Q' | b'q' | b'T' | b't')
                    && let Some((lx, ly)) = last_ctrl
                {
                    (2.0 * cx - lx, 2.0 * cy - ly)
                } else {
                    (cx, cy)
                };
                let x = cursor.next_f32()?;
                let y = cursor.next_f32()?;
                let (ax, ay) = if rel { (cx + x, cy + y) } else { (x, y) };
                pb.quad_to(ax1, ay1, ax, ay);
                last_ctrl = Some((ax1, ay1));
                cx = ax;
                cy = ay;
                prev_cmd = cmd;
            }
            b'A' | b'a' => {
                let rel = cmd == b'a';
                let rx = cursor.next_f32()?;
                let ry = cursor.next_f32()?;
                let x_rot = cursor.next_f32()?;
                let large_arc = cursor.next_flag()?;
                let sweep = cursor.next_flag()?;
                let x = cursor.next_f32()?;
                let y = cursor.next_f32()?;
                let (ax, ay) = if rel { (cx + x, cy + y) } else { (x, y) };
                arc_to_cubics(&mut pb, cx, cy, rx, ry, x_rot, large_arc, sweep, ax, ay);
                cx = ax;
                cy = ay;
                last_ctrl = None;
                prev_cmd = cmd;
            }
            b'Z' | b'z' => {
                pb.close();
                cx = sx;
                cy = sy;
                last_ctrl = None;
                prev_cmd = cmd;
                cmd = 0;
            }
            _ => return None,
        }
    }

    pb.finish()
}

/// Converts an SVG elliptical arc (W3C SVG 1.1 F.6.5/F.6.6) into cubic Bézier segments.
#[allow(clippy::too_many_arguments)]
fn arc_to_cubics(
    pb: &mut PathBuilder,
    x1: f32,
    y1: f32,
    mut rx: f32,
    mut ry: f32,
    x_axis_rot_deg: f32,
    large_arc: bool,
    sweep: bool,
    x2: f32,
    y2: f32,
) {
    if (x1 - x2).abs() < 1e-6 && (y1 - y2).abs() < 1e-6 {
        return;
    }
    rx = rx.abs();
    ry = ry.abs();
    if rx < 1e-6 || ry < 1e-6 {
        pb.line_to(x2, y2);
        return;
    }

    let phi = x_axis_rot_deg.to_radians();
    let (sin_phi, cos_phi) = phi.sin_cos();

    let dx2 = (x1 - x2) * 0.5;
    let dy2 = (y1 - y2) * 0.5;
    let x1p = cos_phi * dx2 + sin_phi * dy2;
    let y1p = -sin_phi * dx2 + cos_phi * dy2;

    let x1p2 = x1p * x1p;
    let y1p2 = y1p * y1p;
    let mut rx2 = rx * rx;
    let mut ry2 = ry * ry;

    let lambda = x1p2 / rx2 + y1p2 / ry2;
    if lambda > 1.0 {
        let s = lambda.sqrt();
        rx *= s;
        ry *= s;
        rx2 = rx * rx;
        ry2 = ry * ry;
    }

    let num = (rx2 * ry2 - rx2 * y1p2 - ry2 * x1p2).max(0.0);
    let den = (rx2 * y1p2 + ry2 * x1p2).max(1e-12);
    let sign = if large_arc == sweep { -1.0 } else { 1.0 };
    let coef = sign * (num / den).sqrt();
    let cxp = coef * (rx * y1p / ry);
    let cyp = coef * (-ry * x1p / rx);

    let cx = cos_phi * cxp - sin_phi * cyp + (x1 + x2) * 0.5;
    let cy = sin_phi * cxp + cos_phi * cyp + (y1 + y2) * 0.5;

    let ux = (x1p - cxp) / rx;
    let uy = (y1p - cyp) / ry;
    let vx = (-x1p - cxp) / rx;
    let vy = (-y1p - cyp) / ry;

    let theta1 = uy.atan2(ux);
    let mut dtheta = (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    if !sweep && dtheta > 0.0 {
        dtheta -= TAU;
    } else if sweep && dtheta < 0.0 {
        dtheta += TAU;
    }

    let segs = ((dtheta.abs() / (PI * 0.5)).ceil() as usize).max(1);
    let step = dtheta / segs as f32;
    let alpha = (4.0 / 3.0) * (step * 0.25).tan();

    for i in 0..segs {
        let t0 = theta1 + i as f32 * step;
        let t1 = t0 + step;
        let (s0, c0) = t0.sin_cos();
        let (s1, c1) = t1.sin_cos();

        let p0x = c0;
        let p0y = s0;
        let p1x = c0 - alpha * s0;
        let p1y = s0 + alpha * c0;
        let p2x = c1 + alpha * s1;
        let p2y = s1 - alpha * c1;
        let p3x = c1;
        let p3y = s1;
        let _ = (p0x, p0y);

        let map = |px: f32, py: f32| -> (f32, f32) {
            let ex = px * rx;
            let ey = py * ry;
            (
                cos_phi * ex - sin_phi * ey + cx,
                sin_phi * ex + cos_phi * ey + cy,
            )
        };
        let (c1x, c1y) = map(p1x, p1y);
        let (c2x, c2y) = map(p2x, p2y);
        let (ex, ey) = map(p3x, p3y);
        pb.cubic_to(c1x, c1y, c2x, c2y, ex, ey);
    }
}

struct PathCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> PathCursor<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            bytes: s.as_bytes(),
            pos: 0,
        }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn skip_ws_comma(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n' | b',') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek_command(&self) -> Option<u8> {
        let &b = self.bytes.get(self.pos)?;
        if matches!(
            b,
            b'M' | b'm'
                | b'L'
                | b'l'
                | b'H'
                | b'h'
                | b'V'
                | b'v'
                | b'C'
                | b'c'
                | b'S'
                | b's'
                | b'Q'
                | b'q'
                | b'T'
                | b't'
                | b'A'
                | b'a'
                | b'Z'
                | b'z'
        ) {
            Some(b)
        } else {
            None
        }
    }

    fn bump(&mut self) {
        if self.pos < self.bytes.len() {
            self.pos += 1;
        }
    }

    fn next_flag(&mut self) -> Option<bool> {
        self.skip_ws_comma();
        match self.bytes.get(self.pos)? {
            b'0' => {
                self.pos += 1;
                Some(false)
            }
            b'1' => {
                self.pos += 1;
                Some(true)
            }
            _ => None,
        }
    }

    fn next_f32(&mut self) -> Option<f32> {
        self.skip_ws_comma();
        let start = self.pos;
        if let Some(&b) = self.bytes.get(self.pos)
            && matches!(b, b'+' | b'-')
        {
            self.pos += 1;
        }
        let mut has_digits = false;
        while let Some(&b) = self.bytes.get(self.pos) {
            if b.is_ascii_digit() {
                has_digits = true;
                self.pos += 1;
            } else {
                break;
            }
        }
        if let Some(&b'.') = self.bytes.get(self.pos) {
            self.pos += 1;
            while let Some(&b) = self.bytes.get(self.pos) {
                if b.is_ascii_digit() {
                    has_digits = true;
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        if !has_digits {
            return None;
        }
        if let Some(&b) = self.bytes.get(self.pos)
            && matches!(b, b'e' | b'E')
        {
            let exp_start = self.pos;
            self.pos += 1;
            if let Some(&sb) = self.bytes.get(self.pos)
                && matches!(sb, b'+' | b'-')
            {
                self.pos += 1;
            }
            let mut exp_digits = false;
            while let Some(&db) = self.bytes.get(self.pos) {
                if db.is_ascii_digit() {
                    exp_digits = true;
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if !exp_digits {
                self.pos = exp_start;
            }
        }
        let slice = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
        slice.parse::<f32>().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_aosp_icons_rasterize_cleanly_without_empty_or_solid_boxes() {
        assert!(!AOSP_VECTOR_ICONS.is_empty());
        assert!(AOSP_VECTOR_ICONS.len() <= (ATLAS_COLS * (ATLAS_SIZE / CELL_SIZE)) as usize);

        let (w, h, rgba, uvs) = rasterize_atlas_rgba();
        assert_eq!((w, h), (ATLAS_SIZE, ATLAS_SIZE));
        assert_eq!(uvs.len(), AOSP_VECTOR_ICONS.len());
        assert_eq!(rgba.len(), (w as usize) * (h as usize) * 4);

        let cell_pixels = (CELL_SIZE * CELL_SIZE) as usize;
        for (idx, (icon, def)) in AOSP_VECTOR_ICONS.iter().enumerate() {
            for p in def.paths {
                assert!(
                    parse_svg_path(p.d).is_some(),
                    "failed to parse SVG path for {icon:?}: {}",
                    p.d
                );
            }
            let col = (idx as u32) % ATLAS_COLS;
            let row = (idx as u32) / ATLAS_COLS;
            let mut filled = 0usize;
            for py in 0..CELL_SIZE {
                for px in 0..CELL_SIZE {
                    let off = (((row * CELL_SIZE + py) * w + (col * CELL_SIZE + px)) * 4) as usize;
                    assert_eq!(&rgba[off..off + 3], &[255, 255, 255]);
                    if rgba[off + 3] > 128 {
                        filled += 1;
                    }
                }
            }
            assert!(
                filled > 40,
                "icon {icon:?} rasterized nearly empty ({filled} filled px)"
            );
            assert!(
                filled < (cell_pixels * 85) / 100,
                "icon {icon:?} filled >85% of cell ({filled}/{cell_pixels}) — stray bbox?"
            );
        }
    }

    #[test]
    fn exact_target_dpi_rasterization_560_and_480_dpi() {
        for target_px in [72u32, 84u32] {
            let cell = target_px + 2;
            let rgba = rasterize_icon_exact_px(CarbonIcon::Wifi, target_px).expect("wifi icon");
            assert_eq!(rgba.len(), (cell as usize) * (cell as usize) * 4);
            let mut filled = 0usize;
            for px in rgba.as_chunks::<4>().0 {
                assert_eq!(&px[..3], &[255, 255, 255]);
                if px[3] > 128 {
                    filled += 1;
                }
            }
            assert!(
                filled > 100,
                "expected crisp filled pixels at {target_px}px"
            );
            // 1px gutter must remain transparent
            for i in 0..cell as usize {
                assert_eq!(rgba[i * 4 + 3], 0, "top gutter must be transparent");
            }
        }
        let mut packer = ShelfPacker::new(ATLAS_SIZE);
        let a = packer.alloc(74, 74).expect("480dpi alloc");
        let b = packer.alloc(86, 86).expect("560dpi alloc");
        assert_ne!((a.0, a.1), (b.0, b.1));
    }

    #[test]
    fn svg_arc_and_shorthand_beziers_rasterize() {
        let p = parse_svg_path("M12,14m-1.5,0a1.5,1.5 0,1 1,3 0a1.5,1.5 0,1 1,-3 0Z");
        assert!(p.is_some());
        let p2 = parse_svg_path("M2,12C5,2 10,2 12,12S19,22 22,12Q18,4 12,12T2,12Z");
        assert!(p2.is_some());
        let p3 = parse_svg_path("M4,12a8,8 0 1116,0 8,8 0 11-16,0Z");
        assert!(p3.is_some());
    }

    #[test]
    fn shield_differs_from_lock_and_all_p72_icons_indexed() {
        let lock_idx = vector_icon_index(CarbonIcon::Lock).expect("Lock indexed");
        let shield_idx = vector_icon_index(CarbonIcon::Shield).expect("Shield indexed");
        assert_ne!(
            AOSP_VECTOR_ICONS[lock_idx].1.paths[0].d, AOSP_VECTOR_ICONS[shield_idx].1.paths[0].d,
            "Shield must not duplicate Lock padlock pathData"
        );
        for icon in [
            CarbonIcon::Fingerprint,
            CarbonIcon::Camera,
            CarbonIcon::ChargingBolt,
            CarbonIcon::BrightnessLow,
            CarbonIcon::BrightnessFull,
            CarbonIcon::BluetoothOff,
            CarbonIcon::MobileData,
            CarbonIcon::Nfc,
            CarbonIcon::Usb,
            CarbonIcon::Play,
            CarbonIcon::Pause,
            CarbonIcon::SkipNext,
            CarbonIcon::SkipPrev,
            CarbonIcon::QuickShare,
            CarbonIcon::Moon,
            CarbonIcon::Trash,
            CarbonIcon::Share,
            CarbonIcon::History,
            CarbonIcon::NotifSettings,
            CarbonIcon::EditGrid,
            CarbonIcon::Display,
            CarbonIcon::ChevronUp,
            CarbonIcon::Checkmark,
            CarbonIcon::CaptureMore,
            CarbonIcon::Mic,
            CarbonIcon::LocationOff,
            CarbonIcon::Recents,
            CarbonIcon::TextSelect,
        ] {
            assert!(
                vector_icon_index(icon).is_some(),
                "expected {icon:?} in AOSP vector atlas"
            );
        }
    }
}
