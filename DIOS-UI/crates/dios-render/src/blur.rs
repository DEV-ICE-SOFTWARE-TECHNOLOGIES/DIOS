//! 120-Hz Dual-Kawase backdrop blur pipeline (`30dp` / `34dp` / up to `75dp` at QHD+ 3.5x).
//! Zero per-frame GPU buffer allocations: each pyramid pass owns a dedicated uniform slot.

use bytemuck::{Pod, Zeroable};

const KAWASE_WGSL: &str = include_str!("shaders/kawase_blur.wgsl");
const MIP_LEVELS: usize = 4; // 1/2, 1/4, 1/8, 1/16

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct KawaseUniforms {
    halfpixel: [f32; 2],
    offset: f32,
    _pad: f32,
}

struct RenderTarget {
    size: (u32, u32),
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    ui_bg: wgpu::BindGroup,
}

impl RenderTarget {
    fn create(
        device: &wgpu::Device,
        label: &str,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        ui_tex_bgl: &wgpu::BindGroupLayout,
    ) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let ui_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kawase_ui_bg"),
            layout: ui_tex_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });
        Self {
            size: (w, h),
            _texture: texture,
            view,
            ui_bg,
        }
    }
}

/// Multi-pass Dual-Kawase blur engine with lazy resolution tracking & zero per-frame allocations.
pub struct DualKawaseBlur {
    format: wgpu::TextureFormat,
    kawase_bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    downsample_pipeline: wgpu::RenderPipeline,
    upsample_pipeline: wgpu::RenderPipeline,
    blit_pipeline: wgpu::RenderPipeline,

    // Pre-allocated uniform slots (one per pass) so queue.write_buffer never races
    down_u_bufs: Vec<wgpu::Buffer>,
    up_u_bufs: Vec<wgpu::Buffer>,
    blit_u_buf: wgpu::Buffer,

    size: (u32, u32),
    scene: Option<RenderTarget>,
    scene_blit_bg: Option<wgpu::BindGroup>,
    down_mips: Vec<RenderTarget>,
    up_mips: Vec<RenderTarget>,
    down_src_bgs: Vec<wgpu::BindGroup>,
    up_src_bgs: Vec<wgpu::BindGroup>,
    wallpaper_blit_bg: Option<wgpu::BindGroup>,
}

impl DualKawaseBlur {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, sampler: wgpu::Sampler) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kawase_blur_shader"),
            source: wgpu::ShaderSource::Wgsl(KAWASE_WGSL.into()),
        });
        let kawase_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kawase_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kawase_layout"),
            bind_group_layouts: &[&kawase_bgl],
            push_constant_ranges: &[],
        });

        let make_pipe = |label: &str, fs_entry: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_fullscreen"),
                    buffers: &[],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fs_entry),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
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
            })
        };

        let make_ubuf = |label: &str| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: std::mem::size_of::<KawaseUniforms>() as wgpu::BufferAddress,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };

        let down_u_bufs = (0..MIP_LEVELS)
            .map(|i| make_ubuf(&format!("kawase_down_u_{i}")))
            .collect();
        let up_u_bufs = (0..MIP_LEVELS)
            .map(|i| make_ubuf(&format!("kawase_up_u_{i}")))
            .collect();
        let blit_u_buf = make_ubuf("kawase_blit_u");

        Self {
            format,
            kawase_bgl,
            sampler,
            downsample_pipeline: make_pipe("kawase_downsample", "fs_downsample"),
            upsample_pipeline: make_pipe("kawase_upsample", "fs_upsample"),
            blit_pipeline: make_pipe("kawase_blit", "fs_blit"),
            down_u_bufs,
            up_u_bufs,
            blit_u_buf,
            size: (0, 0),
            scene: None,
            scene_blit_bg: None,
            down_mips: Vec::with_capacity(MIP_LEVELS),
            up_mips: Vec::with_capacity(MIP_LEVELS),
            down_src_bgs: Vec::with_capacity(MIP_LEVELS),
            up_src_bgs: Vec::with_capacity(MIP_LEVELS),
            wallpaper_blit_bg: None,
        }
    }

    fn make_kawase_bg(
        &self,
        device: &wgpu::Device,
        label: &str,
        view: &wgpu::TextureView,
        u_buf: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &self.kawase_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: u_buf.as_entire_binding(),
                },
            ],
        })
    }

    pub fn ensure_size(
        &mut self,
        device: &wgpu::Device,
        width: u32,
        height: u32,
        ui_tex_bgl: &wgpu::BindGroupLayout,
    ) {
        let w = width.max(1);
        let h = height.max(1);
        if self.size == (w, h) && self.scene.is_some() {
            return;
        }
        self.size = (w, h);
        let scene = RenderTarget::create(device, "dios_blur_scene", w, h, self.format, ui_tex_bgl);
        self.scene_blit_bg = Some(self.make_kawase_bg(
            device,
            "kawase_scene_blit_bg",
            &scene.view,
            &self.blit_u_buf,
        ));
        self.scene = Some(scene);
        self.down_mips.clear();
        self.up_mips.clear();
        self.down_src_bgs.clear();
        self.up_src_bgs.clear();

        let mut mw = w;
        let mut mh = h;
        for i in 0..MIP_LEVELS {
            mw = (mw / 2).max(1);
            mh = (mh / 2).max(1);
            self.down_mips.push(RenderTarget::create(
                device,
                &format!("dios_blur_down_{i}"),
                mw,
                mh,
                self.format,
                ui_tex_bgl,
            ));
            self.up_mips.push(RenderTarget::create(
                device,
                &format!("dios_blur_up_{i}"),
                mw,
                mh,
                self.format,
                ui_tex_bgl,
            ));
        }

        // Downsample source bind groups: pass i reads scene (i==0) or down_mips[i-1] with down_u_bufs[i]
        for i in 0..MIP_LEVELS {
            let src_view = if i == 0 {
                &self.scene.as_ref().expect("scene created").view
            } else {
                &self.down_mips[i - 1].view
            };
            self.down_src_bgs.push(self.make_kawase_bg(
                device,
                &format!("kawase_down_src_{i}"),
                src_view,
                &self.down_u_bufs[i],
            ));
        }

        // Upsample source bind groups: created lazily per level count via two static variants?
        // For levels L, pass i reads down_mips[L-1] when i == L-2, else up_mips[i+1].
        // Since we always read up_mips[i+1] except at the bottom, store down_mips[i+1] for each i
        // as needed, OR just bind directly with a cached Vec. Keeping both is tiny: 4 BGs.
        for i in 0..MIP_LEVELS {
            let src_view = if i + 1 < MIP_LEVELS {
                &self.up_mips[i + 1].view
            } else {
                &self.down_mips[i].view
            };
            self.up_src_bgs.push(self.make_kawase_bg(
                device,
                &format!("kawase_up_src_{i}"),
                src_view,
                &self.up_u_bufs[i],
            ));
        }
    }

    pub fn scene_view(&self) -> Option<&wgpu::TextureView> {
        self.scene.as_ref().map(|t| &t.view)
    }

    pub fn scene_blit_bg(&self) -> Option<&wgpu::BindGroup> {
        self.scene_blit_bg.as_ref()
    }

    pub fn set_wallpaper_blit_view(&mut self, device: &wgpu::Device, view: &wgpu::TextureView) {
        self.wallpaper_blit_bg =
            Some(self.make_kawase_bg(device, "kawase_wallpaper_blit_bg", view, &self.blit_u_buf));
    }

    pub fn clear_wallpaper_blit(&mut self) {
        self.wallpaper_blit_bg = None;
    }

    pub fn wallpaper_blit_bg(&self) -> Option<&wgpu::BindGroup> {
        self.wallpaper_blit_bg.as_ref()
    }

    pub fn blit_to_pass<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        src_bg: &'a wgpu::BindGroup,
    ) {
        pass.set_pipeline(&self.blit_pipeline);
        pass.set_bind_group(0, src_bg, &[]);
        pass.draw(0..3, 0..1);
    }

    /// Map a pixel blur radius (`0..=270px`) to Dual-Kawase pyramid depth & kernel offset.
    pub fn levels_and_offset(blur_radius_px: f32) -> (usize, f32) {
        let r = blur_radius_px.clamp(0.0, 270.0);
        if r <= 2.0 {
            return (1, 0.5);
        }
        let levels = if r < 14.0 {
            1
        } else if r < 38.0 {
            2
        } else if r < 80.0 {
            3
        } else {
            4
        };
        let norm = (r / (1u32 << levels) as f32).clamp(1.0, 6.0);
        let offset = 1.0 + (norm - 1.0) * 0.45;
        (levels, offset)
    }

    /// Execute the Dual-Kawase downsample + upsample pyramid from `scene` into `up_mips[0]`.
    pub fn execute(
        &self,
        queue: &wgpu::Queue,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        blur_radius_px: f32,
    ) {
        let Some(scene) = self.scene.as_ref() else {
            return;
        };
        let (levels, offset) = Self::levels_and_offset(blur_radius_px);
        let levels = levels.clamp(1, MIP_LEVELS);

        // Downsample pyramid: scene -> down_mips[0] -> ... -> down_mips[levels - 1]
        for i in 0..levels {
            let src_size = if i == 0 {
                scene.size
            } else {
                self.down_mips[i - 1].size
            };
            let uniforms = KawaseUniforms {
                halfpixel: [0.5 / src_size.0 as f32, 0.5 / src_size.1 as f32],
                offset,
                _pad: 0.0,
            };
            queue.write_buffer(&self.down_u_bufs[i], 0, bytemuck::bytes_of(&uniforms));

            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kawase_down_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.down_mips[i].view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.downsample_pipeline);
            pass.set_bind_group(0, &self.down_src_bgs[i], &[]);
            pass.draw(0..3, 0..1);
        }

        // Upsample pyramid: down_mips[levels - 1] -> up_mips[levels - 2] -> ... -> up_mips[0]
        if levels == 1 {
            let src = &self.down_mips[0];
            let uniforms = KawaseUniforms {
                halfpixel: [0.5 / src.size.0 as f32, 0.5 / src.size.1 as f32],
                offset: offset * 0.5,
                _pad: 0.0,
            };
            queue.write_buffer(&self.up_u_bufs[0], 0, bytemuck::bytes_of(&uniforms));
            let bottom_bg =
                self.make_kawase_bg(device, "kawase_single_up_bg", &src.view, &self.up_u_bufs[0]);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kawase_up_single"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.up_mips[0].view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.upsample_pipeline);
            pass.set_bind_group(0, &bottom_bg, &[]);
            pass.draw(0..3, 0..1);
            return;
        }

        let bottom_idx = levels - 2;
        let bottom_bg = self.make_kawase_bg(
            device,
            "kawase_bottom_up_bg",
            &self.down_mips[levels - 1].view,
            &self.up_u_bufs[bottom_idx],
        );

        for i in (0..levels - 1).rev() {
            let src_size = if i == bottom_idx {
                self.down_mips[levels - 1].size
            } else {
                self.up_mips[i + 1].size
            };
            let uniforms = KawaseUniforms {
                halfpixel: [0.5 / src_size.0 as f32, 0.5 / src_size.1 as f32],
                offset,
                _pad: 0.0,
            };
            queue.write_buffer(&self.up_u_bufs[i], 0, bytemuck::bytes_of(&uniforms));

            let src_bg = if i == bottom_idx {
                &bottom_bg
            } else {
                &self.up_src_bgs[i]
            };

            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kawase_up_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.up_mips[i].view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.upsample_pipeline);
            pass.set_bind_group(0, src_bg, &[]);
            pass.draw(0..3, 0..1);
        }
    }

    /// Bind group matching `@group(1)` of `ui_2d_pipeline` containing the blurred backdrop.
    pub fn output_ui_bg(&self) -> Option<&wgpu::BindGroup> {
        self.up_mips.first().map(|t| &t.ui_bg)
    }
}
