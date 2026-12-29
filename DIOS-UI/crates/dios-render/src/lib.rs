//! GPU `wgpu` renderer combining:
//! - Procedural AURA WGSL background or uploaded RGBA8 wallpaper texture
//! - 120-Hz Dual-Kawase backdrop blur pipeline (`30dp` / `34dp` / up to `75dp`)
//! - Per-corner SDF rounded rects, squircles, anti-aliased strokes & circles
//! - `cosmic-text` (`harfrust`/`rustybuzz` + `swash`) with dual mono + color-emoji atlases
//! - GPU scissor clipping & RGBA8 texture/icon/snapshot store

pub mod blur;
pub mod icon_atlas;
pub mod text;
pub mod textures;

use bytemuck::{Pod, Zeroable};
use dios_motion::{AURA_BG_WGSL, AuraBgUniforms, TileTransform};
use dios_tokens::Rect;
use dios_widgets::{Canvas, DrawCmd, TextureId};

use crate::blur::DualKawaseBlur;
use crate::icon_atlas::IconAtlas;
use crate::text::{CosmicTextEngine, PositionedGlyph, TextLayoutRequest};
use crate::textures::TextureStore;

pub use crate::textures::{generate_warm_amber_light_wallpaper, generate_warm_amber_wallpaper};

const UI_2D_WGSL: &str = include_str!("shaders/ui_2d.wgsl");

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct UiUniforms {
    viewport: [f32; 4], // [logical_w, logical_h, scale_factor, 0.0]
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct UiVertex {
    pos: [f32; 2],
    uv: [f32; 2],
    local: [f32; 2],
    color: [f32; 4],
    params: [f32; 4], // [mode, half_w, half_h, stroke_w_or_squircle]
    radii: [f32; 4],  // [tl, tr, br, bl]
}

impl UiVertex {
    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<UiVertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x2,
            },
            wgpu::VertexAttribute {
                offset: 8,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x2,
            },
            wgpu::VertexAttribute {
                offset: 16,
                shader_location: 2,
                format: wgpu::VertexFormat::Float32x2,
            },
            wgpu::VertexAttribute {
                offset: 24,
                shader_location: 3,
                format: wgpu::VertexFormat::Float32x4,
            },
            wgpu::VertexAttribute {
                offset: 40,
                shader_location: 4,
                format: wgpu::VertexFormat::Float32x4,
            },
            wgpu::VertexAttribute {
                offset: 56,
                shader_location: 5,
                format: wgpu::VertexFormat::Float32x4,
            },
        ],
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BatchTexture {
    Default,
    User(TextureId),
    BlurOutput,
}

#[derive(Debug, Clone, Copy)]
struct DrawBatch {
    start: u32,
    end: u32,
    scissor: Option<[u32; 4]>,
    texture: BatchTexture,
    is_backdrop_blur: bool,
}

pub struct DiosRenderer {
    bg_pipeline: wgpu::RenderPipeline,
    bg_uniform_buf: wgpu::Buffer,
    bg_bind_group: wgpu::BindGroup,

    ui_pipeline: wgpu::RenderPipeline,
    ui_uniform_buf: wgpu::Buffer,
    ui_bind_group: wgpu::BindGroup,
    ui_tex_bgl: wgpu::BindGroupLayout,
    vertex_buf: wgpu::Buffer,
    vertex_capacity: usize,
    vertices: Vec<UiVertex>,
    batches: Vec<DrawBatch>,
    glyph_scratch: Vec<PositionedGlyph>,

    text_engine: CosmicTextEngine,
    textures: TextureStore,
    icon_atlas: IconAtlas,
    blur: DualKawaseBlur,

    scale_factor: f32,
    target_size: (u32, u32),
}

impl DiosRenderer {
    pub fn new_with_queue(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target_format: wgpu::TextureFormat,
    ) -> Self {
        Self::init(device, Some(queue), target_format)
    }

    pub fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
        Self::init(device, None, target_format)
    }

    fn init(
        device: &wgpu::Device,
        queue_opt: Option<&wgpu::Queue>,
        target_format: wgpu::TextureFormat,
    ) -> Self {
        let bg_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("aura_bg_shader"),
            source: wgpu::ShaderSource::Wgsl(AURA_BG_WGSL.into()),
        });
        let bg_uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("aura_bg_uniforms"),
            size: std::mem::size_of::<AuraBgUniforms>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bg_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("aura_bg_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bg_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("aura_bg_bg"),
            layout: &bg_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: bg_uniform_buf.as_entire_binding(),
            }],
        });
        let bg_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("aura_bg_layout"),
            bind_group_layouts: &[&bg_bgl],
            push_constant_ranges: &[],
        });
        let bg_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("aura_bg_pipeline"),
            layout: Some(&bg_layout),
            vertex: wgpu::VertexState {
                module: &bg_shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &bg_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let text_engine = CosmicTextEngine::new(device);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("dios_linear_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let blur_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("dios_blur_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });

        let ui_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ui_2d_shader"),
            source: wgpu::ShaderSource::Wgsl(UI_2D_WGSL.into()),
        });
        let ui_uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui_2d_uniforms"),
            size: std::mem::size_of::<UiUniforms>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ui_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ui_2d_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let ui_tex_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ui_2d_tex_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let ui_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ui_2d_bg"),
            layout: &ui_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: ui_uniform_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&text_engine.mono_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&text_engine.color_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let ui_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ui_2d_layout"),
            bind_group_layouts: &[&ui_bgl, &ui_tex_bgl],
            push_constant_ranges: &[],
        });
        let ui_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ui_2d_pipeline"),
            layout: Some(&ui_layout),
            vertex: wgpu::VertexState {
                module: &ui_shader,
                entry_point: Some("vs_main"),
                buffers: &[UiVertex::LAYOUT],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &ui_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let textures = if let Some(q) = queue_opt {
            TextureStore::new(device, q, &ui_tex_bgl)
        } else {
            TextureStore::new_uninitialized(device, &ui_tex_bgl)
        };

        let blur = DualKawaseBlur::new(device, target_format, blur_sampler);

        let vertex_capacity = 4096;
        let vertex_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui_2d_vertices"),
            size: (vertex_capacity * std::mem::size_of::<UiVertex>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            bg_pipeline,
            bg_uniform_buf,
            bg_bind_group,
            ui_pipeline,
            ui_uniform_buf,
            ui_bind_group,
            ui_tex_bgl,
            vertex_buf,
            vertex_capacity,
            vertices: Vec::with_capacity(2048),
            batches: Vec::with_capacity(32),
            glyph_scratch: Vec::with_capacity(128),
            text_engine,
            textures,
            icon_atlas: IconAtlas::new(),
            blur,
            scale_factor: 1.0,
            target_size: (0, 0),
        }
    }

    /// Set the HiDPI rasterization scale (`physical_px / logical_dp`) for sharp glyph & SDF AA.
    pub fn set_scale_factor(&mut self, scale_factor: f32) {
        self.scale_factor = scale_factor.clamp(0.75, 4.5);
    }

    /// Set the physical render target dimensions in pixels for GPU scissor clipping & blur sizing.
    pub fn set_target_size(&mut self, width_px: u32, height_px: u32) {
        self.target_size = (width_px, height_px);
    }

    /// Upload an RGBA8 texture (app icon, task snapshot, overlay image) and return its handle.
    pub fn upload_texture_rgba(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> TextureId {
        self.textures
            .upload_rgba(device, queue, &self.ui_tex_bgl, width, height, rgba)
    }

    /// Update an existing RGBA8 texture in place (re-creating only if dimensions changed).
    pub fn update_texture_rgba(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        id: TextureId,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) {
        self.textures
            .update_rgba(device, queue, &self.ui_tex_bgl, id, (width, height), rgba);
    }

    pub fn remove_texture(&mut self, id: TextureId) {
        self.textures.remove(id);
    }

    /// Upload & activate an RGBA8 wallpaper used as the base layer and Dual-Kawase blur source.
    pub fn set_wallpaper_rgba(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> TextureId {
        let id = self
            .textures
            .set_wallpaper(device, queue, &self.ui_tex_bgl, width, height, rgba);
        if let Some(wp) = self.textures.wallpaper() {
            self.blur.set_wallpaper_blit_view(device, &wp.view);
        }
        id
    }

    pub fn clear_wallpaper(&mut self) {
        self.textures.clear_wallpaper();
        self.blur.clear_wallpaper_blit();
    }

    pub fn render_frame(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target_view: &wgpu::TextureView,
        bg_uniforms: &AuraBgUniforms,
        canvas: &Canvas,
    ) {
        self.render_overlay_frame(device, queue, target_view, bg_uniforms, canvas, true);
    }

    /// Renders a frame with optional background (`wallpaper` or `aura_bg`) and Dual-Kawase blur.
    pub fn render_overlay_frame(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target_view: &wgpu::TextureView,
        bg_uniforms: &AuraBgUniforms,
        canvas: &Canvas,
        draw_background: bool,
    ) {
        self.textures.ensure_default_initialized(queue);
        self.icon_atlas
            .ensure_uploaded(device, queue, &mut self.textures, &self.ui_tex_bgl);

        let full_w = if self.target_size.0 > 0 {
            self.target_size.0
        } else {
            (canvas.width * self.scale_factor).round().max(1.0) as u32
        };
        let full_h = if self.target_size.1 > 0 {
            self.target_size.1
        } else {
            (canvas.height * self.scale_factor).round().max(1.0) as u32
        };

        let use_wallpaper = draw_background && self.blur.wallpaper_blit_bg().is_some();
        if draw_background && !use_wallpaper {
            queue.write_buffer(&self.bg_uniform_buf, 0, bytemuck::bytes_of(bg_uniforms));
        }

        let ui_uniforms = UiUniforms {
            viewport: [
                canvas.width.max(1.0),
                canvas.height.max(1.0),
                self.scale_factor.max(0.75),
                0.0,
            ],
        };
        queue.write_buffer(&self.ui_uniform_buf, 0, bytemuck::bytes_of(&ui_uniforms));

        let max_blur_dp = self.build_vertices(device, queue, canvas);
        if self.vertices.len() > self.vertex_capacity {
            self.vertex_capacity = self.vertices.len().next_power_of_two();
            self.vertex_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ui_2d_vertices"),
                size: (self.vertex_capacity * std::mem::size_of::<UiVertex>())
                    as wgpu::BufferAddress,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !self.vertices.is_empty() {
            queue.write_buffer(&self.vertex_buf, 0, bytemuck::cast_slice(&self.vertices));
        }

        let clear_color = if draw_background {
            wgpu::Color::BLACK
        } else {
            wgpu::Color::TRANSPARENT
        };

        let first_blur_batch = self.batches.iter().position(|b| b.is_backdrop_blur);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("dios_frame_encoder"),
        });

        if let Some(split_idx) = first_blur_batch {
            self.blur
                .ensure_size(device, full_w, full_h, &self.ui_tex_bgl);

            // Pass 1: Render background + pre-blur batches into offscreen scene texture.
            if let Some(scene_view) = self.blur.scene_view() {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("dios_scene_pre_blur_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: scene_view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(clear_color),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                self.draw_background(&mut pass, draw_background, use_wallpaper);
                self.draw_batches(&mut pass, &self.batches[..split_idx], full_w, full_h);
            }

            // Pass 2: Execute 120-Hz Dual-Kawase blur pyramid.
            let blur_px = (max_blur_dp * self.scale_factor).max(4.0);
            self.blur.execute(queue, device, &mut encoder, blur_px);

            // Pass 3: Blit sharp scene to target_view and composite blurred glass + foreground UI.
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("dios_final_composite_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: target_view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(clear_color),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                if let Some(scene_bg) = self.blur.scene_blit_bg() {
                    self.blur.blit_to_pass(&mut pass, scene_bg);
                }
                self.draw_batches(&mut pass, &self.batches[split_idx..], full_w, full_h);
            }
        } else {
            // Fast single-pass render when no BackdropBlurRegion is active.
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("dios_render_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            self.draw_background(&mut pass, draw_background, use_wallpaper);
            self.draw_batches(&mut pass, &self.batches, full_w, full_h);
        }

        queue.submit(std::iter::once(encoder.finish()));
    }

    fn draw_background<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        draw_background: bool,
        use_wallpaper: bool,
    ) {
        if !draw_background {
            return;
        }
        if use_wallpaper && let Some(wp_bg) = self.blur.wallpaper_blit_bg() {
            self.blur.blit_to_pass(pass, wp_bg);
        } else {
            pass.set_pipeline(&self.bg_pipeline);
            pass.set_bind_group(0, &self.bg_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
    }

    fn draw_batches<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        batches: &[DrawBatch],
        full_w: u32,
        full_h: u32,
    ) {
        if batches.is_empty() || self.vertices.is_empty() {
            return;
        }
        pass.set_pipeline(&self.ui_pipeline);
        pass.set_bind_group(0, &self.ui_bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertex_buf.slice(..));
        for batch in batches {
            if batch.end <= batch.start {
                continue;
            }
            let tex_bg = match batch.texture {
                BatchTexture::Default => &self.textures.default_white_bg,
                BatchTexture::User(id) => self
                    .textures
                    .get(id)
                    .map(|t| &t.ui_bind_group)
                    .unwrap_or(&self.textures.default_white_bg),
                BatchTexture::BlurOutput => self
                    .blur
                    .output_ui_bg()
                    .unwrap_or(&self.textures.default_white_bg),
            };
            pass.set_bind_group(1, tex_bg, &[]);
            if let Some([sx, sy, sw, sh]) = batch.scissor {
                if sw == 0 || sh == 0 {
                    continue;
                }
                pass.set_scissor_rect(sx, sy, sw, sh);
            } else {
                pass.set_scissor_rect(0, 0, full_w, full_h);
            }
            pass.draw(batch.start..batch.end, 0..1);
        }
    }

    fn transform_point(
        x: f32,
        y: f32,
        scope: Option<dios_widgets::canvas::TransformScope>,
    ) -> [f32; 2] {
        let Some(sc) = scope else {
            return [x, y];
        };
        let xf: TileTransform = sc.transform;
        let (px, py) = sc.pivot;
        let dx = (x - px) * xf.scale;
        let dy = (y - py) * xf.scale;
        let (s, c) = xf.rotation_rad.sin_cos();
        [
            px + dx * c - dy * s + xf.offset_x,
            py + dx * s + dy * c + xf.offset_y,
        ]
    }

    #[allow(clippy::too_many_arguments)]
    fn push_quad(
        &mut self,
        rect: Rect,
        uv_min: [f32; 2],
        uv_max: [f32; 2],
        color: [f32; 4],
        params: [f32; 4],
        radii: [f32; 4],
        scope: Option<dios_widgets::canvas::TransformScope>,
    ) {
        let hw = rect.w * 0.5;
        let hh = rect.h * 0.5;
        let p0 = Self::transform_point(rect.x, rect.y, scope);
        let p1 = Self::transform_point(rect.x + rect.w, rect.y, scope);
        let p2 = Self::transform_point(rect.x + rect.w, rect.y + rect.h, scope);
        let p3 = Self::transform_point(rect.x, rect.y + rect.h, scope);

        let v0 = UiVertex {
            pos: p0,
            uv: [uv_min[0], uv_min[1]],
            local: [-hw, -hh],
            color,
            params,
            radii,
        };
        let v1 = UiVertex {
            pos: p1,
            uv: [uv_max[0], uv_min[1]],
            local: [hw, -hh],
            color,
            params,
            radii,
        };
        let v2 = UiVertex {
            pos: p2,
            uv: [uv_max[0], uv_max[1]],
            local: [hw, hh],
            color,
            params,
            radii,
        };
        let v3 = UiVertex {
            pos: p3,
            uv: [uv_min[0], uv_max[1]],
            local: [-hw, hh],
            color,
            params,
            radii,
        };

        self.vertices.extend_from_slice(&[v0, v1, v2, v0, v2, v3]);
    }

    fn compute_scissor(&self, rect: Rect, canvas: &Canvas) -> [u32; 4] {
        let full_w = if self.target_size.0 > 0 {
            self.target_size.0
        } else {
            (canvas.width * self.scale_factor).round().max(1.0) as u32
        };
        let full_h = if self.target_size.1 > 0 {
            self.target_size.1
        } else {
            (canvas.height * self.scale_factor).round().max(1.0) as u32
        };
        let sx_f = full_w as f32 / canvas.width.max(1.0);
        let sy_f = full_h as f32 / canvas.height.max(1.0);

        let x0 = ((rect.x * sx_f).floor() as i64).clamp(0, full_w as i64) as u32;
        let y0 = ((rect.y * sy_f).floor() as i64).clamp(0, full_h as i64) as u32;
        let x1 = (((rect.x + rect.w) * sx_f).ceil() as i64).clamp(0, full_w as i64) as u32;
        let y1 = (((rect.y + rect.h) * sy_f).ceil() as i64).clamp(0, full_h as i64) as u32;
        [x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0)]
    }

    fn flush_batch(
        vertices_len: usize,
        batch_start: &mut u32,
        batches: &mut Vec<DrawBatch>,
        scissor: Option<[u32; 4]>,
        texture: BatchTexture,
        is_backdrop_blur: bool,
    ) {
        let cur = vertices_len as u32;
        if cur > *batch_start {
            batches.push(DrawBatch {
                start: *batch_start,
                end: cur,
                scissor,
                texture,
                is_backdrop_blur,
            });
            *batch_start = cur;
        }
    }

    fn build_vertices(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        canvas: &Canvas,
    ) -> f32 {
        self.vertices.clear();
        self.batches.clear();

        let mut clip_stack: Vec<[u32; 4]> = Vec::new();
        let mut batch_start = 0u32;
        let mut cur_tex = BatchTexture::Default;
        let mut cur_is_blur = false;
        let mut max_blur_dp = 0.0f32;
        let scale = self.scale_factor.max(0.75);
        let cw = canvas.width.max(1.0);
        let ch = canvas.height.max(1.0);

        for cmd in canvas.commands() {
            match cmd {
                DrawCmd::PushClip(rect) => {
                    Self::flush_batch(
                        self.vertices.len(),
                        &mut batch_start,
                        &mut self.batches,
                        clip_stack.last().copied(),
                        cur_tex,
                        cur_is_blur,
                    );
                    let mut sc = self.compute_scissor(*rect, canvas);
                    if let Some(&prev) = clip_stack.last() {
                        let nx0 = sc[0].max(prev[0]);
                        let ny0 = sc[1].max(prev[1]);
                        let nx1 = (sc[0] + sc[2]).min(prev[0] + prev[2]);
                        let ny1 = (sc[1] + sc[3]).min(prev[1] + prev[3]);
                        sc = [nx0, ny0, nx1.saturating_sub(nx0), ny1.saturating_sub(ny0)];
                    }
                    clip_stack.push(sc);
                }
                DrawCmd::PopClip => {
                    Self::flush_batch(
                        self.vertices.len(),
                        &mut batch_start,
                        &mut self.batches,
                        clip_stack.last().copied(),
                        cur_tex,
                        cur_is_blur,
                    );
                    clip_stack.pop();
                }
                DrawCmd::FillRect { rect, color, scope } => {
                    if cur_tex != BatchTexture::Default || cur_is_blur {
                        Self::flush_batch(
                            self.vertices.len(),
                            &mut batch_start,
                            &mut self.batches,
                            clip_stack.last().copied(),
                            cur_tex,
                            cur_is_blur,
                        );
                        cur_tex = BatchTexture::Default;
                        cur_is_blur = false;
                    }
                    self.push_quad(
                        *rect,
                        [0.0, 0.0],
                        [0.0, 0.0],
                        color.to_linear_f32_array(),
                        [0.0, rect.w * 0.5, rect.h * 0.5, 0.0],
                        [0.0; 4],
                        *scope,
                    );
                }
                DrawCmd::StrokeRect {
                    rect,
                    stroke_w,
                    color,
                    scope,
                } => {
                    if cur_tex != BatchTexture::Default || cur_is_blur {
                        Self::flush_batch(
                            self.vertices.len(),
                            &mut batch_start,
                            &mut self.batches,
                            clip_stack.last().copied(),
                            cur_tex,
                            cur_is_blur,
                        );
                        cur_tex = BatchTexture::Default;
                        cur_is_blur = false;
                    }
                    self.push_quad(
                        *rect,
                        [0.0, 0.0],
                        [0.0, 0.0],
                        color.to_linear_f32_array(),
                        [1.0, rect.w * 0.5, rect.h * 0.5, *stroke_w],
                        [0.0; 4],
                        *scope,
                    );
                }
                DrawCmd::FillCircle {
                    cx,
                    cy,
                    radius,
                    color,
                    scope,
                } => {
                    if cur_tex != BatchTexture::Default || cur_is_blur {
                        Self::flush_batch(
                            self.vertices.len(),
                            &mut batch_start,
                            &mut self.batches,
                            clip_stack.last().copied(),
                            cur_tex,
                            cur_is_blur,
                        );
                        cur_tex = BatchTexture::Default;
                        cur_is_blur = false;
                    }
                    let pad = 1.5 / scale;
                    let r = *radius + pad;
                    let rect = Rect::new(cx - r, cy - r, r * 2.0, r * 2.0);
                    self.push_quad(
                        rect,
                        [0.0, 0.0],
                        [0.0, 0.0],
                        color.to_linear_f32_array(),
                        [2.0, *radius, *radius, 0.0],
                        [0.0; 4],
                        *scope,
                    );
                }
                DrawCmd::StrokeCircle {
                    cx,
                    cy,
                    radius,
                    stroke_w,
                    color,
                    scope,
                } => {
                    if cur_tex != BatchTexture::Default || cur_is_blur {
                        Self::flush_batch(
                            self.vertices.len(),
                            &mut batch_start,
                            &mut self.batches,
                            clip_stack.last().copied(),
                            cur_tex,
                            cur_is_blur,
                        );
                        cur_tex = BatchTexture::Default;
                        cur_is_blur = false;
                    }
                    let pad = 1.5 / scale;
                    let r = *radius + *stroke_w + pad;
                    let rect = Rect::new(cx - r, cy - r, r * 2.0, r * 2.0);
                    self.push_quad(
                        rect,
                        [0.0, 0.0],
                        [0.0, 0.0],
                        color.to_linear_f32_array(),
                        [3.0, *radius, *radius, *stroke_w],
                        [0.0; 4],
                        *scope,
                    );
                }
                DrawCmd::StrokeLine {
                    x0,
                    y0,
                    x1,
                    y1,
                    stroke_w,
                    color,
                    scope,
                } => {
                    if cur_tex != BatchTexture::Default || cur_is_blur {
                        Self::flush_batch(
                            self.vertices.len(),
                            &mut batch_start,
                            &mut self.batches,
                            clip_stack.last().copied(),
                            cur_tex,
                            cur_is_blur,
                        );
                        cur_tex = BatchTexture::Default;
                        cur_is_blur = false;
                    }
                    let dx = x1 - x0;
                    let dy = y1 - y0;
                    let len = (dx * dx + dy * dy).sqrt();
                    let (ux, uy) = if len > 0.001 {
                        (dx / len, dy / len)
                    } else {
                        (1.0, 0.0)
                    };
                    let nx = -uy;
                    let ny = ux;
                    let mx = (x0 + x1) * 0.5;
                    let my = (y0 + y1) * 0.5;
                    let half_len = len * 0.5;
                    let radius = (stroke_w * 0.5).max(0.4);
                    let pad = 1.5 / scale;
                    let ext_x = half_len + radius + pad;
                    let ext_y = radius + pad;

                    let p0 = Self::transform_point(
                        mx - ux * ext_x - nx * ext_y,
                        my - uy * ext_x - ny * ext_y,
                        *scope,
                    );
                    let p1 = Self::transform_point(
                        mx + ux * ext_x - nx * ext_y,
                        my + uy * ext_x - ny * ext_y,
                        *scope,
                    );
                    let p2 = Self::transform_point(
                        mx + ux * ext_x + nx * ext_y,
                        my + uy * ext_x + ny * ext_y,
                        *scope,
                    );
                    let p3 = Self::transform_point(
                        mx - ux * ext_x + nx * ext_y,
                        my - uy * ext_x + ny * ext_y,
                        *scope,
                    );
                    let col = color.to_linear_f32_array();
                    let params = [11.0, half_len, radius, 0.0];
                    let radii = [0.0; 4];

                    let v0 = UiVertex {
                        pos: p0,
                        uv: [0.0, 0.0],
                        local: [-ext_x, -ext_y],
                        color: col,
                        params,
                        radii,
                    };
                    let v1 = UiVertex {
                        pos: p1,
                        uv: [0.0, 0.0],
                        local: [ext_x, -ext_y],
                        color: col,
                        params,
                        radii,
                    };
                    let v2 = UiVertex {
                        pos: p2,
                        uv: [0.0, 0.0],
                        local: [ext_x, ext_y],
                        color: col,
                        params,
                        radii,
                    };
                    let v3 = UiVertex {
                        pos: p3,
                        uv: [0.0, 0.0],
                        local: [-ext_x, ext_y],
                        color: col,
                        params,
                        radii,
                    };
                    self.vertices.extend_from_slice(&[v0, v1, v2, v0, v2, v3]);
                }
                DrawCmd::FillRoundedRect {
                    rect,
                    radii,
                    squircle,
                    color,
                    scope,
                } => {
                    if cur_tex != BatchTexture::Default || cur_is_blur {
                        Self::flush_batch(
                            self.vertices.len(),
                            &mut batch_start,
                            &mut self.batches,
                            clip_stack.last().copied(),
                            cur_tex,
                            cur_is_blur,
                        );
                        cur_tex = BatchTexture::Default;
                        cur_is_blur = false;
                    }
                    self.push_quad(
                        *rect,
                        [0.0, 0.0],
                        [0.0, 0.0],
                        color.to_linear_f32_array(),
                        [6.0, rect.w * 0.5, rect.h * 0.5, *squircle],
                        *radii,
                        *scope,
                    );
                }
                DrawCmd::StrokeRoundedRect {
                    rect,
                    radii,
                    squircle,
                    stroke_w,
                    color,
                    scope,
                } => {
                    if cur_tex != BatchTexture::Default || cur_is_blur {
                        Self::flush_batch(
                            self.vertices.len(),
                            &mut batch_start,
                            &mut self.batches,
                            clip_stack.last().copied(),
                            cur_tex,
                            cur_is_blur,
                        );
                        cur_tex = BatchTexture::Default;
                        cur_is_blur = false;
                    }
                    let mode = if *squircle > 0.001 { 10.0 } else { 7.0 };
                    self.push_quad(
                        *rect,
                        [0.0, 0.0],
                        [0.0, 0.0],
                        color.to_linear_f32_array(),
                        [mode, rect.w * 0.5, rect.h * 0.5, *stroke_w],
                        *radii,
                        *scope,
                    );
                }
                DrawCmd::DrawImage {
                    rect,
                    texture,
                    uv_min,
                    uv_max,
                    radii,
                    tint,
                    scope,
                } => {
                    let target_tex = BatchTexture::User(*texture);
                    if cur_tex != target_tex || cur_is_blur {
                        Self::flush_batch(
                            self.vertices.len(),
                            &mut batch_start,
                            &mut self.batches,
                            clip_stack.last().copied(),
                            cur_tex,
                            cur_is_blur,
                        );
                        cur_tex = target_tex;
                        cur_is_blur = false;
                    }
                    self.push_quad(
                        *rect,
                        *uv_min,
                        *uv_max,
                        tint.to_linear_f32_array(),
                        [8.0, rect.w * 0.5, rect.h * 0.5, 0.0],
                        *radii,
                        *scope,
                    );
                }
                DrawCmd::DrawVectorIcon {
                    rect,
                    icon,
                    color,
                    scope,
                } => {
                    let target_px = (rect.w.max(rect.h) * scale).round().clamp(12.0, 256.0) as u32;
                    if let Some((atlas_id, uv_min, uv_max)) = self.icon_atlas.get_or_rasterize(
                        device,
                        queue,
                        &mut self.textures,
                        &self.ui_tex_bgl,
                        *icon,
                        target_px,
                    ) {
                        let target_tex = BatchTexture::User(atlas_id);
                        if cur_tex != target_tex || cur_is_blur {
                            Self::flush_batch(
                                self.vertices.len(),
                                &mut batch_start,
                                &mut self.batches,
                                clip_stack.last().copied(),
                                cur_tex,
                                cur_is_blur,
                            );
                            cur_tex = target_tex;
                            cur_is_blur = false;
                        }
                        let snap_x = (rect.x * scale).round() / scale;
                        let snap_y = (rect.y * scale).round() / scale;
                        let snap_sz = target_px as f32 / scale;
                        let snapped = Rect::new(snap_x, snap_y, snap_sz, snap_sz);
                        self.push_quad(
                            snapped,
                            uv_min,
                            uv_max,
                            color.to_linear_f32_array(),
                            [8.0, snapped.w * 0.5, snapped.h * 0.5, 0.0],
                            [0.0; 4],
                            *scope,
                        );
                    }
                }
                DrawCmd::BackdropBlurRegion {
                    rect,
                    radii,
                    blur_radius_dp,
                    tint,
                    secondary_tint,
                    scope,
                } => {
                    Self::flush_batch(
                        self.vertices.len(),
                        &mut batch_start,
                        &mut self.batches,
                        clip_stack.last().copied(),
                        cur_tex,
                        cur_is_blur,
                    );
                    max_blur_dp = max_blur_dp.max(*blur_radius_dp);
                    cur_tex = BatchTexture::BlurOutput;
                    cur_is_blur = true;

                    let uv_min = [rect.x / cw, rect.y / ch];
                    let uv_max = [(rect.x + rect.w) / cw, (rect.y + rect.h) / ch];
                    self.push_quad(
                        *rect,
                        uv_min,
                        uv_max,
                        tint.to_linear_f32_array(),
                        [9.0, rect.w * 0.5, rect.h * 0.5, 0.0],
                        *radii,
                        *scope,
                    );
                    Self::flush_batch(
                        self.vertices.len(),
                        &mut batch_start,
                        &mut self.batches,
                        clip_stack.last().copied(),
                        cur_tex,
                        cur_is_blur,
                    );
                    cur_tex = BatchTexture::Default;
                    cur_is_blur = false;

                    if secondary_tint.a > 0 {
                        self.push_quad(
                            *rect,
                            [0.0, 0.0],
                            [0.0, 0.0],
                            secondary_tint.to_linear_f32_array(),
                            [6.0, rect.w * 0.5, rect.h * 0.5, 0.0],
                            *radii,
                            *scope,
                        );
                    }
                }
                DrawCmd::DrawText {
                    rect,
                    text,
                    face,
                    size,
                    color,
                    align,
                    scope,
                } => {
                    if cur_tex != BatchTexture::Default || cur_is_blur {
                        Self::flush_batch(
                            self.vertices.len(),
                            &mut batch_start,
                            &mut self.batches,
                            clip_stack.last().copied(),
                            cur_tex,
                            cur_is_blur,
                        );
                        cur_tex = BatchTexture::Default;
                        cur_is_blur = false;
                    }
                    let col = color.to_linear_f32_array();
                    self.text_engine.layout_text(
                        queue,
                        TextLayoutRequest {
                            rect: *rect,
                            text,
                            face: *face,
                            size: *size,
                            scale,
                            align: *align,
                        },
                        &mut self.glyph_scratch,
                    );
                    for i in 0..self.glyph_scratch.len() {
                        let g = self.glyph_scratch[i];
                        let mode = if g.is_color { 5.0 } else { 4.0 };
                        self.push_quad(
                            g.rect,
                            g.uv_min,
                            g.uv_max,
                            col,
                            [mode, 0.0, 0.0, 0.0],
                            [0.0; 4],
                            *scope,
                        );
                    }
                }
                DrawCmd::FillRipple {
                    rect,
                    radii,
                    origin_local,
                    ripple_radius,
                    state_alpha,
                    color,
                    scope,
                } => {
                    if cur_tex != BatchTexture::Default || cur_is_blur {
                        Self::flush_batch(
                            self.vertices.len(),
                            &mut batch_start,
                            &mut self.batches,
                            clip_stack.last().copied(),
                            cur_tex,
                            cur_is_blur,
                        );
                        cur_tex = BatchTexture::Default;
                        cur_is_blur = false;
                    }
                    if *state_alpha > 0.001 {
                        self.push_quad(
                            *rect,
                            [0.0, 0.0],
                            [0.0, 0.0],
                            color.with_alpha_f32(*state_alpha).to_linear_f32_array(),
                            [6.0, rect.w * 0.5, rect.h * 0.5, 0.0],
                            *radii,
                            *scope,
                        );
                    }
                    if *ripple_radius > 0.5 && color.a > 0 {
                        self.push_quad(
                            *rect,
                            *origin_local,
                            *origin_local,
                            color.to_linear_f32_array(),
                            [12.0, rect.w * 0.5, rect.h * 0.5, *ripple_radius],
                            *radii,
                            *scope,
                        );
                    }
                }
            }
        }

        Self::flush_batch(
            self.vertices.len(),
            &mut batch_start,
            &mut self.batches,
            clip_stack.last().copied(),
            cur_tex,
            cur_is_blur,
        );

        max_blur_dp
    }
}
