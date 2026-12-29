//! RGBA8 GPU texture store for wallpapers, adaptive app icons, and Recents task snapshots.

use std::collections::HashMap;

use dios_widgets::TextureId;

pub struct StoredTexture {
    pub width: u32,
    pub height: u32,
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub ui_bind_group: wgpu::BindGroup,
}

pub struct TextureStore {
    next_id: u32,
    textures: HashMap<TextureId, StoredTexture>,
    default_white_tex: wgpu::Texture,
    default_initialized: bool,
    pub default_white_bg: wgpu::BindGroup,
    wallpaper_id: Option<TextureId>,
}

impl TextureStore {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        tex_bgl: &wgpu::BindGroupLayout,
    ) -> Self {
        let mut store = Self::new_uninitialized(device, tex_bgl);
        store.ensure_default_initialized(queue);
        store
    }

    pub fn new_uninitialized(device: &wgpu::Device, tex_bgl: &wgpu::BindGroupLayout) -> Self {
        let white_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dios_default_white_1x1"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let white_view = white_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let default_white_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("dios_default_white_bg"),
            layout: tex_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&white_view),
            }],
        });

        Self {
            next_id: 1,
            textures: HashMap::new(),
            default_white_tex: white_tex,
            default_initialized: false,
            default_white_bg,
            wallpaper_id: None,
        }
    }

    pub fn ensure_default_initialized(&mut self, queue: &wgpu::Queue) {
        if self.default_initialized {
            return;
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.default_white_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255u8, 255, 255, 255],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        self.default_initialized = true;
    }

    pub fn upload_rgba(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        tex_bgl: &wgpu::BindGroupLayout,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> TextureId {
        let w = width.max(1);
        let h = height.max(1);
        assert_eq!(
            rgba.len(),
            (w as usize) * (h as usize) * 4,
            "RGBA buffer length mismatch"
        );
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dios_user_rgba_tex"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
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
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let ui_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("dios_user_tex_bg"),
            layout: tex_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });

        let id = TextureId(self.next_id);
        self.next_id = self.next_id.wrapping_add(1).max(1);
        self.textures.insert(
            id,
            StoredTexture {
                width: w,
                height: h,
                texture,
                view,
                ui_bind_group,
            },
        );
        id
    }

    pub fn update_rgba(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        tex_bgl: &wgpu::BindGroupLayout,
        id: TextureId,
        size: (u32, u32),
        rgba: &[u8],
    ) {
        let w = size.0.max(1);
        let h = size.1.max(1);
        if rgba.len() != (w as usize) * (h as usize) * 4 {
            return;
        }
        if let Some(existing) = self.textures.get(&id)
            && existing.width == w
            && existing.height == h
        {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &existing.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                rgba,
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
            return;
        }
        let replacement = self.upload_rgba(device, queue, tex_bgl, w, h, rgba);
        if let Some(stored) = self.textures.remove(&replacement) {
            self.textures.insert(id, stored);
        }
    }

    /// Write a straight-alpha RGBA8 sub-rectangle into an existing GPU texture.
    #[allow(clippy::too_many_arguments)]
    pub fn write_subrect(
        &self,
        queue: &wgpu::Queue,
        id: TextureId,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) {
        let Some(existing) = self.textures.get(&id) else {
            return;
        };
        if width == 0 || height == 0 || rgba.len() != (width as usize) * (height as usize) * 4 {
            return;
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &existing.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }

    pub fn remove(&mut self, id: TextureId) {
        if self.wallpaper_id == Some(id) {
            self.wallpaper_id = None;
        }
        self.textures.remove(&id);
    }

    pub fn get(&self, id: TextureId) -> Option<&StoredTexture> {
        self.textures.get(&id)
    }

    pub fn set_wallpaper(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        tex_bgl: &wgpu::BindGroupLayout,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> TextureId {
        if let Some(old_id) = self.wallpaper_id.take() {
            self.textures.remove(&old_id);
        }
        let id = self.upload_rgba(device, queue, tex_bgl, width, height, rgba);
        self.wallpaper_id = Some(id);
        id
    }

    pub fn clear_wallpaper(&mut self) {
        if let Some(old_id) = self.wallpaper_id.take() {
            self.textures.remove(&old_id);
        }
    }

    pub fn wallpaper(&self) -> Option<&StoredTexture> {
        self.wallpaper_id.and_then(|id| self.textures.get(&id))
    }
}

/// Generate a calm, organic mineral-amber & deep-obsidian silk fallback wallpaper
/// for desktop renders and Android boots where no system wallpaper is available.
pub fn generate_warm_amber_wallpaper(width: u32, height: u32) -> Vec<u8> {
    let w = width.max(1) as usize;
    let h = height.max(1) as usize;
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let ny = y as f32 / (h.max(2) - 1) as f32;
        for x in 0..w {
            let nx = x as f32 / (w.max(2) - 1) as f32;
            // Broad, serene silk folds with warm mineral-amber lighting
            let fold1 = (nx * 2.1 + ny * 1.45 + (ny * 2.4).sin() * 0.28).sin() * 0.5 + 0.5;
            let fold2 = (nx * 1.35 - ny * 2.25 + (nx * 2.0).cos() * 0.24).cos() * 0.5 + 0.5;
            let sweep = (1.0 - ((nx - 0.68) * 1.15).powi(2) - ((ny - 0.28) * 0.92).powi(2))
                .clamp(0.0, 1.0)
                .powf(2.1);
            let low_glow = (1.0 - ((nx - 0.22) * 1.1).powi(2) - ((ny - 0.78) * 1.0).powi(2))
                .clamp(0.0, 1.0)
                .powf(2.4);
            let vignette =
                (1.0 - ((nx - 0.5).powi(2) * 0.55 + (ny - 0.45).powi(2) * 0.45)).clamp(0.55, 1.0);

            let base_r =
                (22.0 + 96.0 * sweep + 44.0 * low_glow + 26.0 * fold1 + 12.0 * fold2) * vignette;
            let base_g =
                (19.0 + 68.0 * sweep + 28.0 * low_glow + 18.0 * fold1 + 10.0 * fold2) * vignette;
            let base_b =
                (20.0 + 44.0 * sweep + 20.0 * low_glow + 14.0 * fold2 + 8.0 * fold1) * vignette;

            out.extend_from_slice(&[
                base_r.clamp(0.0, 255.0) as u8,
                base_g.clamp(0.0, 255.0) as u8,
                base_b.clamp(0.0, 255.0) as u8,
                255,
            ]);
        }
    }
    out
}

/// Generate a calm, soft light-mode warm sand/ivory mineral silk fallback wallpaper
/// for Light-Mode Pixel 17 contrast verification.
pub fn generate_warm_amber_light_wallpaper(width: u32, height: u32) -> Vec<u8> {
    let w = width.max(1) as usize;
    let h = height.max(1) as usize;
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let ny = y as f32 / (h.max(2) - 1) as f32;
        for x in 0..w {
            let nx = x as f32 / (w.max(2) - 1) as f32;
            let fold1 = (nx * 2.0 + ny * 1.4 + (ny * 2.2).sin() * 0.25).sin() * 0.5 + 0.5;
            let fold2 = (nx * 1.5 - ny * 2.1 + (nx * 1.9).cos() * 0.22).cos() * 0.5 + 0.5;
            let glow = (1.0 - ((nx - 0.62) * 1.1).powi(2) - ((ny - 0.28) * 0.95).powi(2))
                .clamp(0.0, 1.0)
                .powf(2.0);
            let low_warm = (1.0 - ((nx - 0.24) * 1.05).powi(2) - ((ny - 0.78) * 1.05).powi(2))
                .clamp(0.0, 1.0)
                .powf(2.2);

            let base_r = 224.0 + 22.0 * glow + 10.0 * fold1 - 8.0 * ny - 10.0 * low_warm;
            let base_g = 216.0 + 20.0 * glow + 9.0 * fold2 - 12.0 * ny - 14.0 * low_warm;
            let base_b = 207.0 + 18.0 * glow + 8.0 * fold1 - 15.0 * ny - 18.0 * low_warm;

            out.extend_from_slice(&[
                base_r.clamp(178.0, 252.0) as u8,
                base_g.clamp(168.0, 246.0) as u8,
                base_b.clamp(158.0, 240.0) as u8,
                255,
            ]);
        }
    }
    out
}
