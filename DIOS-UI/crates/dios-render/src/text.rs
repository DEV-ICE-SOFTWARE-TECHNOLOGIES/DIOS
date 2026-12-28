//! `cosmic-text` (`harfrust`/`rustybuzz` + `swash`) shaping & dual GPU glyph atlas engine:
//! - Monochrome `2048×2048` `R8Unorm` atlas for crisp HiDPI text masks
//! - Color `1024×1024` `Rgba8UnormSrgb` atlas for color emojis
//! - Zero-fontconfig system fallback probing (Android & Linux)
//! - Bounded shaped-line cache for a zero-allocation hotpath across frames

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use cosmic_text::fontdb::{Database, Source};
use cosmic_text::{
    Attrs, Buffer, CacheKey, FontSystem, Metrics, Shaping, SwashCache, SwashContent, Wrap,
};
use dios_tokens::{FontFace, Rect, embedded_font_bytes, line_height};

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

fn load_fallback_fonts(db: &mut Database) {
    let candidates: &[&str] = if cfg!(target_os = "android") {
        &[
            "/system/fonts/Roboto-Regular.ttf",
            "/system/fonts/Roboto-Medium.ttf",
            "/system/fonts/Roboto-Light.ttf",
            "/system/fonts/Roboto-Bold.ttf",
            "/system/fonts/NotoColorEmoji.ttf",
            "/system/fonts/DroidSansFallback.ttf",
        ]
    } else {
        &[
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/noto/NotoColorEmoji.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]
    };

    for path_str in candidates {
        let path = Path::new(path_str);
        if path.is_file() {
            let _ = db.load_font_file(path);
        }
    }
}

fn build_font_system() -> FontSystem {
    let mut db = Database::new();
    for face in FontFace::ALL {
        db.load_font_source(Source::Binary(Arc::new(embedded_font_bytes(face))));
    }
    load_fallback_fonts(&mut db);
    db.set_sans_serif_family("IBM Plex Sans");
    db.set_monospace_family("IBM Plex Mono");
    FontSystem::new_with_locale_and_db("en-US".to_string(), db)
}

pub struct CosmicTextEngine {
    font_system: FontSystem,
    swash_cache: SwashCache,
    mono_texture: wgpu::Texture,
    pub mono_view: wgpu::TextureView,
    mono_packer: ShelfPacker,
    color_texture: wgpu::Texture,
    pub color_view: wgpu::TextureView,
    color_packer: ShelfPacker,
    glyph_cache: HashMap<CacheKey, Option<PackedGlyph>>,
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
            swash_cache: SwashCache::new(),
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

    fn get_or_shape(&mut self, face: FontFace, px_raster: f32, text: &str) -> ShapedLine {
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
        if let Some(run) = buffer.layout_runs().next() {
            line_w = run.line_w;
            line_y = run.line_y;
            glyphs.reserve(run.glyphs.len());
            for g in run.glyphs {
                let phys = g.physical((0.0, 0.0), 1.0);
                glyphs.push(CachedGlyphRun {
                    cache_key: phys.cache_key,
                    x: phys.x as f32,
                    y: phys.y as f32,
                });
            }
        }

        let shaped = ShapedLine {
            line_w,
            line_y,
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
    ) -> Option<PackedGlyph> {
        if let Some(&cached) = self.glyph_cache.get(&cache_key) {
            return cached;
        }

        let Some(image) = self
            .swash_cache
            .get_image(&mut self.font_system, cache_key)
            .clone()
        else {
            self.glyph_cache.insert(cache_key, None);
            return None;
        };

        let w = image.placement.width;
        let h = image.placement.height;
        if w == 0 || h == 0 {
            self.glyph_cache.insert(cache_key, None);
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

        self.glyph_cache.insert(cache_key, Some(packed));
        Some(packed)
    }

    /// Shape and pack a single-line string, appending positioned GPU glyphs into `out`.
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

        let shaped = self.get_or_shape(req.face, px_raster, req.text);
        let text_w = shaped.line_w * inv_scale;
        let start_x = match req.align {
            dios_widgets::TextAlign::Left => req.rect.x,
            dios_widgets::TextAlign::Center => req.rect.x + (req.rect.w - text_w) * 0.5,
            dios_widgets::TextAlign::Right => req.rect.x + req.rect.w - text_w,
        };
        let lh = line_height(px_logical);
        let baseline_y = req.rect.y + (req.rect.h - lh) * 0.5 + px_logical * 0.88;

        for g in shaped.glyphs {
            if let Some(pg) = self.get_or_rasterize(queue, g.cache_key) {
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
        let mut swash = SwashCache::new();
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
            if let Some(img) = swash.get_image(&mut fs, phys.cache_key) {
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
    fn hidpi_display_text_clamp_preserves_logical_size() {
        let px_logical = 196.0_f32;
        let scale = 3.5_f32;
        let px_raster = (px_logical * scale).clamp(8.0, 384.0);
        let inv_scale = px_logical / px_raster;
        assert_eq!(px_raster, 384.0);
        assert!((px_raster * inv_scale - px_logical).abs() < 0.001);

        // Verify a 196dp glyph rasterized at the clamp renders at true logical height (> 100dp, not ~74dp).
        let mut fs = build_font_system();
        let mut swash = SwashCache::new();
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
                swash
                    .get_image(&mut fs, phys.cache_key)
                    .as_ref()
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
