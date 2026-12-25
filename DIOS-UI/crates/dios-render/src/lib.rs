//! GPU `wgpu` renderer combining the procedural AURA WGSL background and 2D Carbon UI
//! with HiDPI glyph rasterization and GPU scissor clipping.

use std::collections::HashMap;

use bytemuck::{Pod, Zeroable};
use dios_motion::{AURA_BG_WGSL, AuraBgUniforms, TileTransform};
use dios_tokens::{FontFace, Rect, embedded_font_bytes, line_height};
use dios_widgets::{Canvas, DrawCmd, TextAlign};
use fontdue::{Font, FontSettings, Metrics};

const UI_2D_WGSL: &str = include_str!("shaders/ui_2d.wgsl");
const ATLAS_SIZE: u32 = 2048;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct UiUniforms {
    viewport: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct UiVertex {
    pos: [f32; 2],
    uv: [f32; 2],
    local: [f32; 2],
    color: [f32; 4],
    params: [f32; 4],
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
        ],
    };
}

#[derive(Debug, Clone, Copy)]
struct GlyphEntry {
    metrics: Metrics,
    uv_min: [f32; 2],
    uv_max: [f32; 2],
}

struct GlyphAtlas {
    fonts: [Font; 4],
    cache: HashMap<(u8, u16, char), GlyphEntry>,
    cursor_x: u32,
    cursor_y: u32,
    row_h: u32,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
}

impl GlyphAtlas {
    fn new(device: &wgpu::Device) -> Self {
        let cfg = FontSettings {
            scale: 48.0,
            ..FontSettings::default()
        };
        let fonts = [
            Font::from_bytes(embedded_font_bytes(FontFace::PlexSansLight), cfg)
                .expect("IBMPlexSans-Light"),
            Font::from_bytes(embedded_font_bytes(FontFace::PlexSansRegular), cfg)
                .expect("IBMPlexSans-Regular"),
            Font::from_bytes(embedded_font_bytes(FontFace::PlexSansMedium), cfg)
                .expect("IBMPlexSans-Medium"),
            Font::from_bytes(embedded_font_bytes(FontFace::PlexMonoRegular), cfg)
                .expect("IBMPlexMono-Regular"),
        ];

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dios_glyph_atlas"),
            size: wgpu::Extent3d {
                width: ATLAS_SIZE,
                height: ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            fonts,
            cache: HashMap::with_capacity(1024),
            cursor_x: 1,
            cursor_y: 1,
            row_h: 0,
            texture,
            view,
        }
    }

    fn font(&self, face: FontFace) -> &Font {
        &self.fonts[face.id() as usize]
    }

    fn get_or_insert(
        &mut self,
        queue: &wgpu::Queue,
        face: FontFace,
        px: f32,
        ch: char,
    ) -> GlyphEntry {
        let px_key = (px * 2.0).round().clamp(12.0, 1024.0) as u16;
        let key = (face.id(), px_key, ch);
        if let Some(entry) = self.cache.get(&key) {
            return *entry;
        }

        let (metrics, bitmap) = self.fonts[face.id() as usize].rasterize(ch, px);
        let w = metrics.width as u32;
        let h = metrics.height as u32;

        if w == 0 || h == 0 {
            let entry = GlyphEntry {
                metrics,
                uv_min: [0.0, 0.0],
                uv_max: [0.0, 0.0],
            };
            self.cache.insert(key, entry);
            return entry;
        }

        if self.cursor_x + w + 2 >= ATLAS_SIZE {
            self.cursor_x = 1;
            self.cursor_y += self.row_h + 2;
            self.row_h = 0;
        }
        if self.cursor_y + h + 2 >= ATLAS_SIZE {
            self.cache.clear();
            self.cursor_x = 1;
            self.cursor_y = 1;
            self.row_h = 0;
        }

        let x = self.cursor_x;
        let y = self.cursor_y;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            &bitmap,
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

        self.cursor_x += w + 2;
        self.row_h = self.row_h.max(h);

        let inv = 1.0 / ATLAS_SIZE as f32;
        let entry = GlyphEntry {
            metrics,
            uv_min: [x as f32 * inv, y as f32 * inv],
            uv_max: [(x + w) as f32 * inv, (y + h) as f32 * inv],
        };
        self.cache.insert(key, entry);
        entry
    }
}

#[derive(Debug, Clone, Copy)]
struct DrawBatch {
    start: u32,
    end: u32,
    scissor: Option<[u32; 4]>,
}

pub struct DiosRenderer {
    bg_pipeline: wgpu::RenderPipeline,
    bg_uniform_buf: wgpu::Buffer,
    bg_bind_group: wgpu::BindGroup,

    ui_pipeline: wgpu::RenderPipeline,
    ui_uniform_buf: wgpu::Buffer,
    ui_bind_group: wgpu::BindGroup,
    vertex_buf: wgpu::Buffer,
    vertex_capacity: usize,
    vertices: Vec<UiVertex>,
    batches: Vec<DrawBatch>,

    atlas: GlyphAtlas,
    scale_factor: f32,
    target_size: (u32, u32),
}

impl DiosRenderer {
    pub fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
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

        let atlas = GlyphAtlas::new(device);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("dios_atlas_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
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
                    visibility: wgpu::ShaderStages::VERTEX,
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
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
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
                    resource: wgpu::BindingResource::TextureView(&atlas.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let ui_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ui_2d_layout"),
            bind_group_layouts: &[&ui_bgl],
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
            vertex_buf,
            vertex_capacity,
            vertices: Vec::with_capacity(2048),
            batches: Vec::with_capacity(16),
            atlas,
            scale_factor: 1.0,
            target_size: (0, 0),
        }
    }

    /// Set the HiDPI rasterization scale (`physical_px / logical_dp`) for sharp glyph rendering.
    pub fn set_scale_factor(&mut self, scale_factor: f32) {
        self.scale_factor = scale_factor.clamp(0.75, 4.5);
    }

    /// Set the physical render target dimensions in pixels for accurate GPU scissor clipping.
    pub fn set_target_size(&mut self, width_px: u32, height_px: u32) {
        self.target_size = (width_px, height_px);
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

    /// Renders a frame with optional procedural AURA background.
    pub fn render_overlay_frame(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target_view: &wgpu::TextureView,
        bg_uniforms: &AuraBgUniforms,
        canvas: &Canvas,
        draw_background: bool,
    ) {
        if draw_background {
            queue.write_buffer(&self.bg_uniform_buf, 0, bytemuck::bytes_of(bg_uniforms));
        }
        let ui_uniforms = UiUniforms {
            viewport: [canvas.width.max(1.0), canvas.height.max(1.0), 0.0, 0.0],
        };
        queue.write_buffer(&self.ui_uniform_buf, 0, bytemuck::bytes_of(&ui_uniforms));

        self.build_vertices(queue, canvas);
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

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("dios_frame_encoder"),
        });

        let clear_color = if draw_background {
            wgpu::Color::BLACK
        } else {
            wgpu::Color::TRANSPARENT
        };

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

        {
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

            if draw_background {
                pass.set_pipeline(&self.bg_pipeline);
                pass.set_bind_group(0, &self.bg_bind_group, &[]);
                pass.draw(0..3, 0..1);
            }

            if !self.vertices.is_empty() {
                pass.set_pipeline(&self.ui_pipeline);
                pass.set_bind_group(0, &self.ui_bind_group, &[]);
                pass.set_vertex_buffer(0, self.vertex_buf.slice(..));
                for batch in &self.batches {
                    if batch.end <= batch.start {
                        continue;
                    }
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
        }

        queue.submit(std::iter::once(encoder.finish()));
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
        };
        let v1 = UiVertex {
            pos: p1,
            uv: [uv_max[0], uv_min[1]],
            local: [hw, -hh],
            color,
            params,
        };
        let v2 = UiVertex {
            pos: p2,
            uv: [uv_max[0], uv_max[1]],
            local: [hw, hh],
            color,
            params,
        };
        let v3 = UiVertex {
            pos: p3,
            uv: [uv_min[0], uv_max[1]],
            local: [-hw, hh],
            color,
            params,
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

    fn build_vertices(&mut self, queue: &wgpu::Queue, canvas: &Canvas) {
        self.vertices.clear();
        self.batches.clear();

        let mut clip_stack: Vec<[u32; 4]> = Vec::new();
        let mut batch_start = 0u32;
        let scale = self.scale_factor.max(1.0);
        let inv_scale = 1.0 / scale;

        for cmd in canvas.commands() {
            match cmd {
                DrawCmd::PushClip(rect) => {
                    let cur = self.vertices.len() as u32;
                    if cur > batch_start {
                        self.batches.push(DrawBatch {
                            start: batch_start,
                            end: cur,
                            scissor: clip_stack.last().copied(),
                        });
                        batch_start = cur;
                    }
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
                    let cur = self.vertices.len() as u32;
                    if cur > batch_start {
                        self.batches.push(DrawBatch {
                            start: batch_start,
                            end: cur,
                            scissor: clip_stack.last().copied(),
                        });
                        batch_start = cur;
                    }
                    clip_stack.pop();
                }
                DrawCmd::FillRect { rect, color, scope } => {
                    self.push_quad(
                        *rect,
                        [0.0, 0.0],
                        [0.0, 0.0],
                        color.to_linear_f32_array(),
                        [0.0, rect.w * 0.5, rect.h * 0.5, 0.0],
                        *scope,
                    );
                }
                DrawCmd::StrokeRect {
                    rect,
                    stroke_w,
                    color,
                    scope,
                } => {
                    self.push_quad(
                        *rect,
                        [0.0, 0.0],
                        [0.0, 0.0],
                        color.to_linear_f32_array(),
                        [1.0, rect.w * 0.5, rect.h * 0.5, *stroke_w],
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
                    let r = *radius + 1.0;
                    let rect = Rect::new(cx - r, cy - r, r * 2.0, r * 2.0);
                    self.push_quad(
                        rect,
                        [0.0, 0.0],
                        [0.0, 0.0],
                        color.to_linear_f32_array(),
                        [2.0, *radius, *radius, 0.0],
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
                    let r = *radius + *stroke_w + 1.0;
                    let rect = Rect::new(cx - r, cy - r, r * 2.0, r * 2.0);
                    self.push_quad(
                        rect,
                        [0.0, 0.0],
                        [0.0, 0.0],
                        color.to_linear_f32_array(),
                        [3.0, *radius, *radius, *stroke_w],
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
                    let dx = x1 - x0;
                    let dy = y1 - y0;
                    let len = (dx * dx + dy * dy).sqrt().max(0.001);
                    let nx = (-dy / len) * (stroke_w * 0.5);
                    let ny = (dx / len) * (stroke_w * 0.5);

                    let p0 = Self::transform_point(x0 + nx, y0 + ny, *scope);
                    let p1 = Self::transform_point(x1 + nx, y1 + ny, *scope);
                    let p2 = Self::transform_point(x1 - nx, y1 - ny, *scope);
                    let p3 = Self::transform_point(x0 - nx, y0 - ny, *scope);
                    let col = color.to_linear_f32_array();
                    let params = [0.0, 0.0, 0.0, 0.0];

                    let v0 = UiVertex {
                        pos: p0,
                        uv: [0.0, 0.0],
                        local: [0.0, 0.0],
                        color: col,
                        params,
                    };
                    let v1 = UiVertex {
                        pos: p1,
                        uv: [0.0, 0.0],
                        local: [0.0, 0.0],
                        color: col,
                        params,
                    };
                    let v2 = UiVertex {
                        pos: p2,
                        uv: [0.0, 0.0],
                        local: [0.0, 0.0],
                        color: col,
                        params,
                    };
                    let v3 = UiVertex {
                        pos: p3,
                        uv: [0.0, 0.0],
                        local: [0.0, 0.0],
                        color: col,
                        params,
                    };
                    self.vertices.extend_from_slice(&[v0, v1, v2, v0, v2, v3]);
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
                    let px_logical = size.max(8.0);
                    let px_raster = (px_logical * scale).clamp(8.0, 220.0);
                    let text_w = {
                        let font = self.atlas.font(*face);
                        let mut w = 0.0f32;
                        let mut prev: Option<char> = None;
                        for ch in text.chars() {
                            if let Some(p) = prev
                                && let Some(kern) = font.horizontal_kern(p, ch, px_raster)
                            {
                                w += kern * inv_scale;
                            }
                            w += font.metrics(ch, px_raster).advance_width * inv_scale;
                            prev = Some(ch);
                        }
                        w
                    };
                    let start_x = match align {
                        TextAlign::Left => rect.x,
                        TextAlign::Center => rect.x + (rect.w - text_w) * 0.5,
                        TextAlign::Right => rect.x + rect.w - text_w,
                    };
                    let lh = line_height(px_logical);
                    let baseline_y = rect.y + (rect.h - lh) * 0.5 + px_logical * 0.88;
                    let col = color.to_linear_f32_array();

                    let mut pen_x = start_x;
                    let mut prev: Option<char> = None;
                    for ch in text.chars() {
                        if let Some(p) = prev {
                            let kern = self
                                .atlas
                                .font(*face)
                                .horizontal_kern(p, ch, px_raster)
                                .unwrap_or(0.0);
                            pen_x += kern * inv_scale;
                        }
                        let entry = self.atlas.get_or_insert(queue, *face, px_raster, ch);
                        let m = entry.metrics;
                        if m.width > 0 && m.height > 0 {
                            let gx = pen_x + m.xmin as f32 * inv_scale;
                            let gy = baseline_y - (m.height as f32 + m.ymin as f32) * inv_scale;
                            let grect = Rect::new(
                                gx,
                                gy,
                                m.width as f32 * inv_scale,
                                m.height as f32 * inv_scale,
                            );
                            self.push_quad(
                                grect,
                                entry.uv_min,
                                entry.uv_max,
                                col,
                                [4.0, 0.0, 0.0, 0.0],
                                *scope,
                            );
                        }
                        pen_x += m.advance_width * inv_scale;
                        prev = Some(ch);
                    }
                }
            }
        }

        let end = self.vertices.len() as u32;
        if end > batch_start {
            self.batches.push(DrawBatch {
                start: batch_start,
                end,
                scissor: clip_stack.last().copied(),
            });
        }
    }
}
