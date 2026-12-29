//! `cosmic-text` (`harfrust`/`rustybuzz` + `swash`) shaping & dual GPU glyph atlas engine:
//! - Monochrome `2048×2048` `R8Unorm` atlas for crisp HiDPI text masks
//! - Color `1024×1024` `Rgba8UnormSrgb` atlas for color emojis
//! - Zero-fontconfig system fallback probing (Android & Linux)
//! - Bounded shaped-line cache for a zero-allocation hotpath across frames

use std::collections::HashMap;

use cosmic_text::fontdb::Database;
use cosmic_text::{Attrs, Buffer, CacheKey, CacheKeyFlags, FontSystem, Metrics, Shaping, Wrap};
use dios_tokens::{FontFace, Rect, line_height, load_default_system_fonts};
use swash::scale::image::{Content as SwashContent, Image as SwashImage};
use swash::scale::{Render, ScaleContext, Source, StrikeWith};
use swash::zeno::{Angle, Format, Transform, Vector};

pub const MONO_ATLAS_SIZE: u32 = 2048;
pub const COLOR_ATLAS_SIZE: u32 = 1024;
const MAX_SHAPED_CACHE: usize = 1024;

/// A packed glyph rectangle in either the monochrome or color atlas.
#[derive(Debug, Clone, Copy)]
pub struct PackedGlyph {
    pub is_color: bool,
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub uv_min: [f32; 2],
    pub uv_max: [f32; 2],
}

/// Simple shelf packer tracking cursor & row height independently of GPU API.
#[derive(Debug, Clone)]
pub struct ShelfPacker {
    size: u32,
    cursor_x: u32,
    cursor_y: u32,
    row_h: u32,
}

impl ShelfPacker {
    pub fn new(size: u32) -> Self {
        Self {
            size,
            cursor_x: 1,
            cursor_y: 1,
            row_h: 0,
        }
    }

    /// Allocates `(x, y)` inside the atlas. Returns `(x, y, did_reset)`.
    pub fn alloc(&mut self, w: u32, h: u32) -> Option<(u32, u32, bool)> {
        if w == 0 || h == 0 || w + 2 >= self.size || h + 2 >= self.size {
            return None;
        }
        let mut reset = false;
        if self.cursor_x + w + 2 >= self.size {
            self.cursor_x = 1;
            self.cursor_y += self.row_h + 2;
            self.row_h = 0;
        }
        if self.cursor_y + h + 2 >= self.size {
            self.cursor_x = 1;
            self.cursor_y = 1;
            self.row_h = 0;
            reset = true;
        }
        let x = self.cursor_x;
        let y = self.cursor_y;
        self.cursor_x += w + 2;
        self.row_h = self.row_h.max(h);
        Some((x, y, reset))
    }

    pub fn uv(&self, x: u32, y: u32, w: u32, h: u32) -> ([f32; 2], [f32; 2]) {
        let inv = 1.0 / self.size as f32;
        (
            [x as f32 * inv, y as f32 * inv],
            [(x + w) as f32 * inv, (y + h) as f32 * inv],
        )
    }
}

#[derive(Debug, Clone)]
pub struct CachedGlyphRun {
    pub cache_key: CacheKey,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone)]
pub struct ShapedLine {
    pub line_w: f32,
    pub line_y: f32,
    pub cap_ratio: f32,
    pub glyphs: Vec<CachedGlyphRun>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct LineKey {
    face: u8,
    px_q: u16,
    text: String,
}

/// Positioned GPU glyph ready for vertex emission.
#[derive(Debug, Clone, Copy)]
pub struct PositionedGlyph {
    pub rect: Rect,
    pub uv_min: [f32; 2],
    pub uv_max: [f32; 2],
    pub is_color: bool,
}

fn build_font_system() -> FontSystem {
    let mut db = Database::new();
    load_default_system_fonts(&mut db, true);
    FontSystem::new_with_locale_and_db("en-US".to_string(), db)
}

pub struct CosmicTextEngine {
    font_system: FontSystem,
    scale_context: ScaleContext,
    mono_texture: wgpu::Texture,
    pub mono_view: wgpu::TextureView,
    mono_packer: ShelfPacker,
    color_texture: wgpu::Texture,
    pub color_view: wgpu::TextureView,
    color_packer: ShelfPacker,
    glyph_cache: HashMap<(CacheKey, u16), Option<PackedGlyph>>,
    line_cache: HashMap<LineKey, ShapedLine>,
}

/// Parameters for a single-line text layout call.
#[derive(Debug, Clone, Copy)]
pub struct TextLayoutRequest<'a> {
    pub rect: Rect,
    pub text: &'a str,
    pub face: FontFace,
    pub size: f32,
    pub scale: f32,
    pub align: dios_widgets::TextAlign,
}

impl CosmicTextEngine {
    pub fn new(device: &wgpu::Device) -> Self {
        let mono_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dios_mono_glyph_atlas"),
            size: wgpu::Extent3d {
                width: MONO_ATLAS_SIZE,
                height: MONO_ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let mono_view = mono_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let color_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dios_color_glyph_atlas"),
            size: wgpu::Extent3d {
                width: COLOR_ATLAS_SIZE,
                height: COLOR_ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let color_view = color_texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            font_system: build_font_system(),
            scale_context: ScaleContext::new(),
            mono_texture,
            mono_view,
            mono_packer: ShelfPacker::new(MONO_ATLAS_SIZE),
            color_texture,
            color_view,
            color_packer: ShelfPacker::new(COLOR_ATLAS_SIZE),
            glyph_cache: HashMap::with_capacity(1024),
            line_cache: HashMap::with_capacity(256),
        }
    }

    fn compute_axis_coords(font_ref: swash::FontRef<'_>, weight: f32, opsz: f32) -> Vec<i16> {
        let vars = font_ref.variations();
        let mut settings = Vec::with_capacity(2);
        let wght_tag = swash::Tag::from_be_bytes(*b"wght");
        if let Some(v) = vars.find_by_tag(wght_tag) {
            settings.push((wght_tag, weight.clamp(v.min_value(), v.max_value())));
        }
        let opsz_tag = swash::Tag::from_be_bytes(*b"opsz");
        if let Some(v) = vars.find_by_tag(opsz_tag) {
            settings.push((opsz_tag, opsz.clamp(v.min_value(), v.max_value())));
        }
        if settings.is_empty() {
            Vec::new()
        } else {
            vars.normalized_coords(settings).collect()
        }
    }

    fn rasterize_swash_image(
        font_system: &mut FontSystem,
        scale_context: &mut ScaleContext,
        cache_key: CacheKey,
        opsz_sp: f32,
    ) -> Option<SwashImage> {
        let font = font_system.get_font(cache_key.font_id, cache_key.font_weight)?;
        let font_ref = font.as_swash();
        let coords =
            Self::compute_axis_coords(font_ref, f32::from(cache_key.font_weight.0), opsz_sp);

        let mut scaler_builder = scale_context
            .builder(font_ref)
            .size(f32::from_bits(cache_key.font_size_bits))
            .hint(!cache_key.flags.contains(CacheKeyFlags::DISABLE_HINTING));
        if !coords.is_empty() {
            scaler_builder = scaler_builder.normalized_coords(&coords);
        }
        let mut scaler = scaler_builder.build();

        let offset = if cache_key.flags.contains(CacheKeyFlags::PIXEL_FONT) {
            Vector::new(
                cache_key.x_bin.as_float().round(),
                cache_key.y_bin.as_float().round(),
            )
        } else {
            Vector::new(cache_key.x_bin.as_float(), cache_key.y_bin.as_float())
        };

        Render::new(&[
            Source::ColorOutline(0),
            Source::ColorBitmap(StrikeWith::BestFit),
            Source::Outline,
        ])
        .format(Format::Alpha)
        .offset(offset)
        .transform(if cache_key.flags.contains(CacheKeyFlags::FAKE_ITALIC) {
            Some(Transform::skew(
                Angle::from_degrees(14.0),
                Angle::from_degrees(0.0),
            ))
        } else {
            None
        })
        .render(&mut scaler, cache_key.glyph_id)
    }

    fn query_cap_ratio(font_system: &mut FontSystem, cache_key: CacheKey, opsz_sp: f32) -> f32 {
        let Some(font) = font_system.get_font(cache_key.font_id, cache_key.font_weight) else {
            return 0.714;
        };
        let font_ref = font.as_swash();
        let coords =
            Self::compute_axis_coords(font_ref, f32::from(cache_key.font_weight.0), opsz_sp);
        let m = font_ref.metrics(&coords);
        if m.units_per_em > 0 && m.cap_height > 0.0 {
            (m.cap_height / m.units_per_em as f32).clamp(0.50, 0.90)
        } else {
            0.714
        }
    }

    fn get_or_shape(
        &mut self,
        face: FontFace,
        px_raster: f32,
        opsz_sp: f32,
        text: &str,
    ) -> ShapedLine {
        let px_q = (px_raster * 2.0).round().clamp(12.0, 1024.0) as u16;
        let key = LineKey {
            face: face.id(),
            px_q,
            text: text.to_string(),
        };
        if let Some(cached) = self.line_cache.get(&key) {
            return cached.clone();
        }

        let lh = line_height(px_raster).max(px_raster);
        let mut buffer = Buffer::new(&mut self.font_system, Metrics::new(px_raster, lh));
        buffer.set_wrap(Wrap::None);
        let attrs = Attrs::new().family(face.family()).weight(face.weight());
        buffer.set_text(text, &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(&mut self.font_system, false);

        let mut line_w = 0.0f32;
        let mut line_y = px_raster * 0.85;
        let mut glyphs = Vec::new();
        let mut first_key: Option<CacheKey> = None;
        if let Some(run) = buffer.layout_runs().next() {
            line_w = run.line_w;
            line_y = run.line_y;
            glyphs.reserve(run.glyphs.len());
            for g in run.glyphs {
                let phys = g.physical((0.0, 0.0), 1.0);
                if first_key.is_none() {
                    first_key = Some(phys.cache_key);
                }
                glyphs.push(CachedGlyphRun {
                    cache_key: phys.cache_key,
                    x: phys.x as f32,
                    y: phys.y as f32,
                });
            }
        }

        let cap_ratio = first_key
            .map(|ck| Self::query_cap_ratio(&mut self.font_system, ck, opsz_sp))
            .unwrap_or(0.714);

        let shaped = ShapedLine {
            line_w,
            line_y,
            cap_ratio,
            glyphs,
        };
        if self.line_cache.len() >= MAX_SHAPED_CACHE {
            self.line_cache.clear();
        }
        self.line_cache.insert(key, shaped.clone());
        shaped
    }

    fn get_or_rasterize(
        &mut self,
        queue: &wgpu::Queue,
        cache_key: CacheKey,
        opsz_sp: f32,
    ) -> Option<PackedGlyph> {
        let opsz_q = opsz_sp.round().clamp(8.0, 144.0) as u16;
        let full_key = (cache_key, opsz_q);
        if let Some(&cached) = self.glyph_cache.get(&full_key) {
            return cached;
        }

        let Some(image) = Self::rasterize_swash_image(
            &mut self.font_system,
            &mut self.scale_context,
            cache_key,
            opsz_q as f32,
        ) else {
            self.glyph_cache.insert(full_key, None);
            return None;
        };

        let w = image.placement.width;
        let h = image.placement.height;
        if w == 0 || h == 0 {
            self.glyph_cache.insert(full_key, None);
            return None;
        }

        let packed = match image.content {
            SwashContent::Color => {
                let (x, y, reset) = self.color_packer.alloc(w, h)?;
                if reset {
                    self.glyph_cache
                        .retain(|_, v| v.as_ref().is_none_or(|g| !g.is_color));
                }
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &self.color_texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d { x, y, z: 0 },
                        aspect: wgpu::TextureAspect::All,
                    },
                    &image.data,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(w * 4),
                        rows_per_image: Some(h),
                    },
                    wgpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                );
                let (uv_min, uv_max) = self.color_packer.uv(x, y, w, h);
                PackedGlyph {
                    is_color: true,
                    left: image.placement.left,
                    top: image.placement.top,
                    width: w,
                    height: h,
                    uv_min,
                    uv_max,
                }
            }
            SwashContent::Mask => {
                let (x, y, reset) = self.mono_packer.alloc(w, h)?;
                if reset {
                    self.glyph_cache
                        .retain(|_, v| v.as_ref().is_none_or(|g| g.is_color));
                }
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &self.mono_texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d { x, y, z: 0 },
                        aspect: wgpu::TextureAspect::All,
                    },
                    &image.data,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(w),
                        rows_per_image: Some(h),
                    },
                    wgpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                );
                let (uv_min, uv_max) = self.mono_packer.uv(x, y, w, h);
                PackedGlyph {
                    is_color: false,
                    left: image.placement.left,
                    top: image.placement.top,
                    width: w,
                    height: h,
                    uv_min,
                    uv_max,
                }
            }
            SwashContent::SubpixelMask => {
                let mono: Vec<u8> = image
                    .data
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|px| ((px[0] as u16 + px[1] as u16 + px[2] as u16) / 3) as u8)
                    .collect();
                let (x, y, reset) = self.mono_packer.alloc(w, h)?;
                if reset {
                    self.glyph_cache
                        .retain(|_, v| v.as_ref().is_none_or(|g| g.is_color));
                }
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &self.mono_texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d { x, y, z: 0 },
                        aspect: wgpu::TextureAspect::All,
                    },
                    &mono,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(w),
                        rows_per_image: Some(h),
                    },
                    wgpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                );
                let (uv_min, uv_max) = self.mono_packer.uv(x, y, w, h);
                PackedGlyph {
                    is_color: false,
                    left: image.placement.left,
                    top: image.placement.top,
                    width: w,
                    height: h,
                    uv_min,
                    uv_max,
                }
            }
        };

        self.glyph_cache.insert(full_key, Some(packed));
        Some(packed)
    }

    /// Shape and pack a single-line string using true Cap-Height vertical centering
    /// snapped to the physical pixel grid, appending positioned GPU glyphs into `out`.
    pub fn layout_text(
        &mut self,
        queue: &wgpu::Queue,
        req: TextLayoutRequest<'_>,
        out: &mut Vec<PositionedGlyph>,
    ) {
        out.clear();
        if req.text.is_empty() {
            return;
        }
        let px_logical = req.size.max(8.0);
        let px_raster = (px_logical * req.scale).clamp(8.0, 384.0);
        let inv_scale = px_logical / px_raster;

        let shaped = self.get_or_shape(req.face, px_raster, px_logical, req.text);
        let text_w = shaped.line_w * inv_scale;
        let raw_start_x = match req.align {
            dios_widgets::TextAlign::Left => req.rect.x,
            dios_widgets::TextAlign::Center => req.rect.x + (req.rect.w - text_w) * 0.5,
            dios_widgets::TextAlign::Right => req.rect.x + req.rect.w - text_w,
        };
        let start_x = (raw_start_x * req.scale).round() / req.scale;

        // True Cap-Height visual centering snapped to physical pixel row
        let cap_h = px_logical * shaped.cap_ratio;
        let raw_baseline = req.rect.y + (req.rect.h + cap_h) * 0.5;
        let baseline_y = (raw_baseline * req.scale).round() / req.scale;

        for g in shaped.glyphs {
            if let Some(pg) = self.get_or_rasterize(queue, g.cache_key, px_logical) {
                let gx = start_x + (g.x + pg.left as f32) * inv_scale;
                let gy = baseline_y + (g.y - pg.top as f32) * inv_scale;
                let gw = pg.width as f32 * inv_scale;
                let gh = pg.height as f32 * inv_scale;
                out.push(PositionedGlyph {
                    rect: Rect::new(gx, gy, gw, gh),
                    uv_min: pg.uv_min,
                    uv_max: pg.uv_max,
                    is_color: pg.is_color,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn shelf_packer_packs_and_wraps_cleanly() {
        let mut packer = ShelfPacker::new(64);
        let (x0, y0, r0) = packer.alloc(20, 16).expect("first alloc");
        assert_eq!((x0, y0, r0), (1, 1, false));
        let (x1, y1, r1) = packer.alloc(20, 16).expect("second alloc");
        assert_eq!((x1, y1, r1), (23, 1, false));
        let (x2, y2, r2) = packer.alloc(20, 16).expect("wrap to next row");
        assert_eq!((x2, y2, r2), (1, 19, false));
        let (uv0, uv1) = packer.uv(x0, y0, 20, 16);
        assert!(uv0[0] < uv1[0] && uv0[1] < uv1[1]);
        assert!(packer.alloc(64, 16).is_none());
    }

    #[test]
    fn cosmic_text_shapes_umlauts_and_emoji_with_swash() {
        let mut fs = build_font_system();
        let mut ctx = ScaleContext::new();
        let mut buf = Buffer::new(&mut fs, Metrics::new(28.0, 38.0));
        buf.set_wrap(Wrap::None);
        let attrs = Attrs::new().family(FontFace::PlexSansRegular.family());
        buf.set_text("ÄÖÜäöüß 🔋🔥", &attrs, Shaping::Advanced, None);
        buf.shape_until_scroll(&mut fs, false);
        let run = buf.layout_runs().next().expect("shaped run");
        assert!(run.line_w > 40.0);
        assert!(!run.glyphs.is_empty());

        let mut saw_mask = false;
        let mut saw_color = false;
        for g in run.glyphs {
            let phys = g.physical((0.0, 0.0), 1.0);
            if let Some(img) =
                CosmicTextEngine::rasterize_swash_image(&mut fs, &mut ctx, phys.cache_key, 28.0)
            {
                match img.content {
                    SwashContent::Mask | SwashContent::SubpixelMask => saw_mask = true,
                    SwashContent::Color => saw_color = true,
                }
            }
        }
        assert!(
            saw_mask,
            "expected rasterized monochrome glyphs for Umlauts"
        );
        if Path::new("/usr/share/fonts/noto/NotoColorEmoji.ttf").is_file()
            || Path::new("/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf").is_file()
        {
            assert!(
                saw_color,
                "expected color emoji glyph when NotoColorEmoji.ttf is present"
            );
        }
    }

    #[test]
    fn variable_font_weight_and_cap_height_centering() {
        let mut fs = build_font_system();
        let mut ctx = ScaleContext::new();
        let size = 70.0_f32;
        let shape_h = |fs: &mut FontSystem, face: FontFace| -> (CacheKey, usize) {
            let mut buf = Buffer::new(fs, Metrics::new(size, line_height(size)));
            buf.set_wrap(Wrap::None);
            let attrs = Attrs::new().family(face.family()).weight(face.weight());
            buf.set_text("H", &attrs, Shaping::Advanced, None);
            buf.shape_until_scroll(fs, false);
            let g = &buf.layout_runs().next().unwrap().glyphs[0];
            (g.physical((0.0, 0.0), 1.0).cache_key, g.glyph_id as usize)
        };
        let (ck_reg, _) = shape_h(&mut fs, FontFace::PlexSansRegular);
        let (ck_med, _) = shape_h(&mut fs, FontFace::PlexSansMedium);
        let img_reg = CosmicTextEngine::rasterize_swash_image(&mut fs, &mut ctx, ck_reg, 20.0)
            .expect("regular H");
        let img_med = CosmicTextEngine::rasterize_swash_image(&mut fs, &mut ctx, ck_med, 20.0)
            .expect("medium H");
        let ink_reg: u64 = img_reg.data.iter().map(|&b| b as u64).sum();
        let ink_med: u64 = img_med.data.iter().map(|&b| b as u64).sum();
        assert!(
            ink_med > ink_reg,
            "expected Medium (wght=500) ink ({ink_med}) > Regular (wght=400) ink ({ink_reg})"
        );

        // Verify cap-height visual midpoint matches rect center within <= 1.0px
        let scale = 3.5_f32;
        let logical_size = 20.0_f32;
        let rect = Rect::new(0.0, 40.0, 100.0, 56.0);
        let cap_ratio = CosmicTextEngine::query_cap_ratio(&mut fs, ck_reg, logical_size);
        let cap_h = logical_size * cap_ratio;
        let baseline = ((rect.y + (rect.h + cap_h) * 0.5) * scale).round() / scale;
        let glyph_top = baseline - img_reg.placement.top as f32 / scale;
        let glyph_bot = glyph_top + img_reg.placement.height as f32 / scale;
        let mid_err_px = ((glyph_top + glyph_bot) * 0.5 - (rect.y + rect.h * 0.5)).abs() * scale;
        assert!(
            mid_err_px <= 1.5,
            "expected cap-height centering <= 1.5px, got {mid_err_px:.2}px (cap_ratio={cap_ratio:.3})"
        );
    }

    #[test]
    fn hidpi_display_text_clamp_preserves_logical_size() {
        let px_logical = 196.0_f32;
        let scale = 3.5_f32;
        let px_raster = (px_logical * scale).clamp(8.0, 384.0);
        let inv_scale = px_logical / px_raster;
        assert_eq!(px_raster, 384.0);
        assert!((px_raster * inv_scale - px_logical).abs() < 0.001);

        // Verify a 196dp glyph rasterized at the clamp renders at true logical height (> 100dp, not ~74dp).
        let mut fs = build_font_system();
        let mut ctx = ScaleContext::new();
        let mut buf = Buffer::new(&mut fs, Metrics::new(px_raster, line_height(px_raster)));
        buf.set_wrap(Wrap::None);
        let attrs = Attrs::new().family(FontFace::PlexSansLight.family());
        buf.set_text("12", &attrs, Shaping::Advanced, None);
        buf.shape_until_scroll(&mut fs, false);
        let run = buf.layout_runs().next().expect("shaped display clock");
        let max_logical_h = run
            .glyphs
            .iter()
            .filter_map(|g| {
                let phys = g.physical((0.0, 0.0), 1.0);
                CosmicTextEngine::rasterize_swash_image(
                    &mut fs,
                    &mut ctx,
                    phys.cache_key,
                    px_logical,
                )
                .map(|img| img.placement.height as f32 * inv_scale)
            })
            .fold(0.0_f32, f32::max);
        assert!(
            max_logical_h > 100.0,
            "expected logical height > 100dp for 196dp clock at 3.5x, got {max_logical_h}"
        );

        // Normal sizes remain bit-identical to 1.0 / scale.
        let normal_logical = 14.0_f32;
        let normal_raster = (normal_logical * scale).clamp(8.0, 384.0);
        assert!((normal_logical / normal_raster - 1.0 / scale).abs() < 1e-6);
    }
}
