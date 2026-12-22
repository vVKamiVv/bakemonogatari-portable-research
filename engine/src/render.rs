//! wgpu renderer: world-space triangle lists with a texture and material flags (docs/model-format.md), drawn
//! into an offscreen RGBA8 target (read back to PNG) or a window surface. Colours stay linear like the PSP's.
use crate::formats::Vertex;
use glam::Mat4;
use std::collections::HashMap;
use wgpu::util::DeviceExt;

/// What to draw this frame: vertices already in world space.
pub struct Item<'a> {
    pub verts: &'a [Vertex],
    /// key into the textures given to `add_textures`; None = untextured
    pub texture: Option<(usize, i32)>,
    pub flags: u32,
    /// blended additively (GE blend function 0xA2: src x src alpha + dst) instead of alpha blending
    pub additive: bool,
    /// the characters' second pass (FUN_00026f3c): the texture is a shade map looked up at
    /// u = v = (1 + normal . light) / 2 (GE texture-map mode 2) and blended as dst * (1 + texture)
    pub shade_map: bool,
    /// a sprite: vertices in clip space, drawn at this priority (FUN_00006d2c) before the 3D items (below 4,
    /// the stage models' priority) or after them
    pub layer: Option<i32>,
    /// GE fog colour and factor (sprites' "flash"): the colour becomes lerp(colour, rgb, a)
    pub flash: [f32; 4],
}

pub struct Frame<'a> {
    pub view_proj: Mat4,
    pub clear: [u8; 3],
    /// fog start/end in view depth; None = off
    pub fog: Option<(f32, f32, [u8; 3])>,
    /// GE light 0's vector for the shade map: towards the viewer (minus the camera's forward direction)
    pub light: glam::Vec3,
    pub items: Vec<Item<'a>>,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    view_proj: [[f32; 4]; 4],
    fog: [f32; 4],
    fog_color: [f32; 4],
    light: [f32; 4],
}

const DRAW_STRIDE: u64 = 256; // uniform offset alignment

pub struct Renderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub format: wgpu::TextureFormat,
    /// drawing every face, then culling: opaque, blended, blended w/o depth write, shade map, additive (2)
    pipelines: [[wgpu::RenderPipeline; 6]; 2],
    tex_layout: wgpu::BindGroupLayout,
    draw_layout: wgpu::BindGroupLayout,
    globals: wgpu::Buffer,
    globals_bg: wgpu::BindGroup,
    sampler: wgpu::Sampler,
    /// sprites' textures (GE wrap 0x101: clamp)
    clamp: wgpu::Sampler,
    textures: HashMap<(usize, i32), wgpu::BindGroup>,
    white: wgpu::BindGroup,
}

impl Renderer {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat) -> Renderer {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let uniform = |binding, dynamic| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: dynamic,
                min_binding_size: None,
            },
            count: None,
        };
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[uniform(0, false)],
        });
        let draw_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[uniform(0, true)],
        });
        let tex_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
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
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&globals_layout), Some(&tex_layout), Some(&draw_layout)],
            ..Default::default()
        });
        let pipeline = |cull_mode: Option<wgpu::Face>, blend: Option<wgpu::BlendState>, depth_write: bool| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None,
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x4],
                    })],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                // the front is counter-clockwise on screen, wgpu's default
                primitive: wgpu::PrimitiveState {
                    cull_mode,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let alpha = Some(wgpu::BlendState::ALPHA_BLENDING);
        // GE blend 0xA0 with FIX B = white: src * dst + dst * 1; destination alpha kept
        let shade = Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Dst,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        });
        let additive = Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        });
        let pipelines = [None, Some(wgpu::Face::Back)].map(|cull| {
            [
                pipeline(cull, None, true),
                pipeline(cull, alpha, true),
                pipeline(cull, alpha, false),
                pipeline(cull, shade, false),
                pipeline(cull, additive, true),
                pipeline(cull, additive, false),
            ]
        });
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let clamp = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let white = texture(&device, &queue, &tex_layout, &[&sampler], 1, 1, &[255; 4]).remove(0);
        Renderer {
            device,
            queue,
            format,
            pipelines,
            tex_layout,
            draw_layout,
            globals,
            globals_bg,
            sampler,
            clamp,
            textures: HashMap::new(),
            white,
        }
    }

    /// Upload one `.amt`'s textures under `set` (one set per model / stage).
    pub fn add_textures(&mut self, set: usize, texs: &HashMap<i32, (u32, u32, Vec<u8>)>) {
        self.upload(set, texs, false);
    }

    /// Upload a sprite file's textures: clamped at the edges under their id, repeating under `id | REPEAT` (a key's
    /// clamp word 0, FUN_000f74a0).
    pub fn add_sprite_textures(&mut self, set: usize, texs: &HashMap<i32, (u32, u32, Vec<u8>)>) {
        self.upload(set, texs, true);
    }

    fn upload(&mut self, set: usize, texs: &HashMap<i32, (u32, u32, Vec<u8>)>, sprite: bool) {
        for (&id, (w, h, rgba)) in texs {
            let samplers: &[&wgpu::Sampler] = if sprite { &[&self.clamp, &self.sampler] } else { &[&self.sampler] };
            let mut bgs = texture(&self.device, &self.queue, &self.tex_layout, samplers, *w, *h, rgba).into_iter();
            self.textures.insert((set, id), bgs.next().unwrap());
            // an id that already has the REPEAT bit (none in the game's files) gets no repeating copy
            if let Some(repeat) = bgs.next().filter(|_| id & REPEAT == 0) {
                self.textures.insert((set, id | REPEAT), repeat);
            }
        }
    }

    /// Draw a frame into `target` (a view of a `format` texture of size w x h).
    pub fn draw(&self, frame: &Frame, target: &wgpu::TextureView, w: u32, h: u32) {
        let fog = frame
            .fog
            .map_or([0.0, 1.0, 0.0, 0.0], |(s, e, _)| [s, e, 1.0, 0.0]);
        let fog_color = frame.fog.map_or([0u8; 3], |(_, _, c)| c);
        let g = Globals {
            view_proj: frame.view_proj.to_cols_array_2d(),
            fog,
            fog_color: [
                fog_color[0] as f32 / 255.0,
                fog_color[1] as f32 / 255.0,
                fog_color[2] as f32 / 255.0,
                0.0,
            ],
            light: frame.light.extend(0.0).into(),
        };
        self.queue
            .write_buffer(&self.globals, 0, bytemuck::bytes_of(&g));

        // one vertex buffer and one draw-parameter slot per item: sprites under the 3D by priority; opaque, then the
        // shade-map pass over them, then the transparent pass; then the sprites over the 3D (a stable sort keeps
        // the given order within each)
        let mut order: Vec<usize> = (0..frame.items.len())
            .filter(|&i| !frame.items[i].verts.is_empty())
            .collect();
        let key = |it: &Item| match (it.layer, it.flags >> 31, it.shade_map) {
            (Some(p), ..) if p < 4 => (0, p),
            (None, 0, false) => (1, 0),
            (None, 0, true) => (1, 1),
            (None, ..) => (1, 2),
            (Some(p), ..) => (2, p),
        };
        order.sort_by_key(|&i| key(&frame.items[i]));
        let mut verts: Vec<Vertex> = Vec::new();
        let mut params: Vec<u8> = Vec::new();
        let mut ranges = Vec::new();
        for &i in &order {
            let it = &frame.items[i];
            let start = verts.len() as u32;
            verts.extend_from_slice(it.verts);
            ranges.push((i, start..verts.len() as u32));
            let mut p = [0u32; 64];
            p[0] = (it.flags >> 6) & 1; // alpha test
            p[1] = it.texture.is_some() as u32;
            p[2] = (it.flags >> 4) & 1; // fog
            p[3] = (it.flags >> 5) & 1; // blended
            p[4] = it.shade_map as u32;
            p[5] = it.layer.is_some() as u32;
            for (k, v) in it.flash.iter().enumerate() {
                p[8 + k] = v.to_bits();
            }
            params.extend_from_slice(bytemuck::cast_slice(&p));
        }
        if verts.is_empty() {
            verts.push(Vertex::default());
            params.resize(DRAW_STRIDE as usize, 0);
        }
        let vbuf = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&verts),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let pbuf = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: &params,
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let draw_bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.draw_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &pbuf,
                    offset: 0,
                    size: wgpu::BufferSize::new(DRAW_STRIDE),
                }),
            }],
        });
        let depth = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let depth_view = depth.create_view(&Default::default());
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let c = frame.clear;
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: c[0] as f64 / 255.0,
                            g: c[1] as f64 / 255.0,
                            b: c[2] as f64 / 255.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_vertex_buffer(0, vbuf.slice(..));
            pass.set_bind_group(0, &self.globals_bg, &[]);
            for (slot, (i, range)) in ranges.into_iter().enumerate() {
                let it = &frame.items[i];
                let blended = it.flags >> 5 & 1 != 0;
                let p = match (it.shade_map, blended, it.flags >> 31 != 0, it.additive) {
                    (true, ..) => 3,
                    (false, false, ..) => 0,
                    (false, true, false, false) => 1,
                    (false, true, true, false) => 2,
                    (false, true, false, true) => 4,
                    (false, true, true, true) => 5,
                };
                // flag bit 1 culls the faces that wind clockwise on screen (FUN_000d8c70, FUN_000d7628; test 90). The
                // shade-map pass writes no material (FUN_000d86dc), so the bit of the character's last material
                // holds for it; it is set in every character file
                let cull = it.shade_map || it.flags >> 1 & 1 != 0;
                pass.set_pipeline(&self.pipelines[cull as usize][p]);
                let tex = it
                    .texture
                    .and_then(|k| self.textures.get(&k))
                    .unwrap_or(&self.white);
                pass.set_bind_group(1, tex, &[]);
                pass.set_bind_group(2, &draw_bg, &[(slot as u64 * DRAW_STRIDE) as u32]);
                pass.draw(range, 0..1);
            }
        }
        self.queue.submit([enc.finish()]);
    }

    /// Draw offscreen and read the frame back as RGBA8 (w must make w*4 a multiple of 256).
    pub fn draw_to_image(&self, frame: &Frame, w: u32, h: u32) -> Vec<u8> {
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        self.draw(frame, &tex.create_view(&Default::default()), w, h);
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (w * h * 4) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([enc.finish()]);
        buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
        buf.slice(..).get_mapped_range().expect("map").to_vec()
    }
}

fn texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    samplers: &[&wgpu::Sampler],
    w: u32,
    h: u32,
    rgba: &[u8],
) -> Vec<wgpu::BindGroup> {
    let tex = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        Default::default(),
        rgba,
    );
    let view = tex.create_view(&Default::default());
    samplers
        .iter()
        .map(|sampler| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            })
        })
        .collect()
}

/// A sprite texture id's bit for its repeating copy (`add_sprite_textures`).
pub const REPEAT: i32 = 1 << 24;
