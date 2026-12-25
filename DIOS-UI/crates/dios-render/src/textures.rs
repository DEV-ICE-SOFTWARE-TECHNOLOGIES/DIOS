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

/// Generate a smooth procedural Warm-Amber Feather-inspired RGBA8 wallpaper for
/// desktop simulator & P0 Dual-Kawase blur verification.
pub fn generate_warm_amber_wallpaper(width: u32, height: u32) -> Vec<u8> {
    let w = width.max(1) as usize;
    let h = height.max(1) as usize;
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let ny = y as f32 / (h.max(2) - 1) as f32;
        for x in 0..w {
            let nx = x as f32 / (w.max(2) - 1) as f32;
            // Flowing layered amber/bronze/espresso feather ribbons
            let wave1 = (nx * 4.5 + ny * 3.1 + (ny * 6.0).sin() * 0.45).sin() * 0.5 + 0.5;
            let wave2 = (nx * 7.2 - ny * 4.8 + (nx * 5.0).cos() * 0.35).cos() * 0.5 + 0.5;
            let glow_d = ((nx - 0.62).powi(2) * 1.4 + (ny - 0.34).powi(2) * 0.9).sqrt();
            let glow = (1.0 - glow_d * 1.35).clamp(0.0, 1.0).powi(2);

            let base_r = 32.0 + 185.0 * glow + 58.0 * wave1 * (1.0 - ny * 0.45);
            let base_g = 22.0 + 118.0 * glow + 34.0 * wave1 + 18.0 * wave2;
            let base_b = 16.0 + 52.0 * glow + 16.0 * wave2;

            // Fine subtle diagonal stripe highlights so Dual-Kawase blur smoothing is obvious
            let ridge = ((nx * 24.0 + ny * 18.0 + wave1 * 2.5).sin().abs()).powf(8.0);
            let r = (base_r + ridge * 64.0).clamp(0.0, 255.0) as u8;
            let g = (base_g + ridge * 46.0).clamp(0.0, 255.0) as u8;
            let b = (base_b + ridge * 28.0).clamp(0.0, 255.0) as u8;
            out.extend_from_slice(&[r, g, b, 255]);
        }
    }
    out
}

/// Generate a soft light-mode warm sand/ivory/amber feather wallpaper for
/// Light-Mode Pixel 17 contrast verification.
pub fn generate_warm_amber_light_wallpaper(width: u32, height: u32) -> Vec<u8> {
    let w = width.max(1) as usize;
    let h = height.max(1) as usize;
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let ny = y as f32 / (h.max(2) - 1) as f32;
        for x in 0..w {
            let nx = x as f32 / (w.max(2) - 1) as f32;
            let wave1 = (nx * 4.2 + ny * 3.0 + (ny * 5.6).sin() * 0.42).sin() * 0.5 + 0.5;
            let wave2 = (nx * 6.8 - ny * 4.4 + (nx * 4.6).cos() * 0.30).cos() * 0.5 + 0.5;
            let glow_d = ((nx - 0.58).powi(2) * 1.3 + (ny - 0.32).powi(2) * 0.9).sqrt();
            let glow = (1.0 - glow_d * 1.25).clamp(0.0, 1.0).powi(2);

            let base_r = 224.0 + 26.0 * glow + 8.0 * wave1 - ny * 10.0;
            let base_g = 212.0 + 22.0 * glow + 10.0 * wave2 - ny * 14.0;
            let base_b = 198.0 + 18.0 * glow + 8.0 * wave1 - ny * 18.0;

            let ridge = ((nx * 22.0 + ny * 16.0 + wave1 * 2.2).sin().abs()).powf(7.0);
            let r = (base_r - ridge * 26.0).clamp(168.0, 252.0) as u8;
            let g = (base_g - ridge * 32.0).clamp(152.0, 246.0) as u8;
            let b = (base_b - ridge * 38.0).clamp(134.0, 236.0) as u8;
            out.extend_from_slice(&[r, g, b, 255]);
        }
    }
    out
}
