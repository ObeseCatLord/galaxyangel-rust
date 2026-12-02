//! wgpu sprite 渲染器：一帧一个 `RenderPass`，顶点缓冲动态批处理。
//!
//! # 坐标系
//!
//! **屏幕像素坐标**，原点在左上角、Y 向下：
//!
//! ```text
//! (0,0) ──────────▶ x = screen_width
//!   │
//!   ▼
//!  y = screen_height
//! ```
//!
//! 顶点着色器里一次性转成 NDC，CPU 侧只处理像素，不碰 -1..1。
//!
//! # 为什么不是「每个 sprite 一个 draw call」
//!
//! [`Renderer::draw`] 只往 CPU 的 `Vec<Vertex>` 追加 6 个顶点并记一条批次区间；
//! [`Renderer::end_frame`] 才统一 `write_buffer` + 按纹理合并批次。
//! 同一张纹理连续绘制时只产生一个 draw call。
//!
//! # sRGB
//!
//! 交换链格式若是 sRGB，贴图也必须是 sRGB 格式：
//! 字节 → sRGB 解码 → 着色器 → sRGB 编码 → 屏幕，往返后与原字节一致。
//! 若交换链是普通 Unorm，贴图也用 Unorm，字节原样透传。

use std::ops::Range;
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use winit::window::Window;

/// 渲染初始化中的错误。
#[derive(Debug)]
pub enum RenderError {
    /// 创建 surface 失败（窗口句柄无效 / 平台不支持）
    Surface(String),
    /// 找不到可用的 GPU 适配器
    NoAdapter,
    /// 请求设备失败
    Device(String),
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Surface(m) => write!(f, "创建渲染表面失败: {m}"),
            Self::NoAdapter => write!(f, "没有可用的 GPU 适配器（试试更新显卡驱动）"),
            Self::Device(m) => write!(f, "请求 GPU 设备失败: {m}"),
        }
    }
}

impl std::error::Error for RenderError {}

/// 贴图句柄。由 [`Renderer::upload`] 返回，只在本渲染器内有效。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureId(pub u32);

/// 一张已上传到 GPU 的贴图。
struct GpuTexture {
    /// 采样用的绑定组（贴图 + 采样器）
    bind_group: wgpu::BindGroup,
    /// 宽（像素）
    width: u32,
    /// 高（像素）
    height: u32,
    // 持有底层资源，保证绑定组不会悬空
    _texture: wgpu::Texture,
    _view: wgpu::TextureView,
    _sampler: wgpu::Sampler,
}

/// 一个 sprite 顶点：屏幕像素位置 + 归一化 UV。
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex {
    /// 位置（屏幕像素）
    pub pos: [f32; 2],
    /// 纹理坐标（0..1）
    pub uv: [f32; 2],
}

impl Vertex {
    const ATTRS: [wgpu::VertexAttribute; 2] =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2];
}

/// 每帧共享的全局 uniform（目前只有屏幕尺寸）。
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct Globals {
    /// 屏幕宽高（像素）
    screen: [f32; 2],
    /// 对齐填充，uniform 缓冲要求 16 字节
    _pad: [f32; 2],
}

/// 顶点缓冲的初始容量（顶点数），不够会自动扩容。
const INITIAL_VERTEX_CAP: usize = 4096;

/// 一次 draw call 的内容：用哪张纹理、顶点区间。
struct Batch {
    texture: TextureId,
    range: Range<u32>,
}

/// 一帧里必须先拿到的资源，`end_frame` 里一次性用掉。
struct FrameTarget {
    encoder: wgpu::CommandEncoder,
    view: wgpu::TextureView,
    /// 必须在 `present()` 时还活着
    surface: wgpu::SurfaceTexture,
}

/// wgpu sprite 渲染器。
///
/// 生命周期：`new` →（可选 `resize`）→ 每帧 `begin_frame` / `draw`* / `end_frame`。
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,

    pipeline: wgpu::RenderPipeline,
    globals_buffer: wgpu::Buffer,
    globals_bind_group: wgpu::BindGroup,
    texture_layout: wgpu::BindGroupLayout,

    vertex_buffer: wgpu::Buffer,
    /// 顶点缓冲当前容量（顶点数，不是字节）
    vertex_capacity: usize,
    /// 本帧累积的顶点
    vertices: Vec<Vertex>,
    /// 本帧的批次
    batches: Vec<Batch>,

    textures: Vec<GpuTexture>,

    /// `begin_frame` 里拿到的帧资源，`end_frame` 消费掉
    frame: Option<FrameTarget>,
}

impl Renderer {
    /// 建立渲染器：surface + adapter + device + 管线。
    ///
    /// 与任务书里的 `-> Self` 不同，这里返回 `Result`：没有 GPU、没有
    /// 显示器、驱动不支持时应当能优雅报错，而不是 panic 掉整个程序。
    pub fn new(window: Arc<Window>) -> Result<Self, RenderError> {
        // 注意：本仓库 vendor 的 wgpu 24.0.5 里 `Instance::new` 收的是**引用**
        // （`&InstanceDescriptor`），传值会报 E0308。按 vendor 源码为准。
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());

        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| RenderError::Surface(e.to_string()))?;

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
        }))
        .ok_or(RenderError::NoAdapter)?;

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("rt-gfx device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
            },
            None,
        ))
        .map_err(|e| RenderError::Device(e.to_string()))?;

        let size = window.inner_size();
        let (width, height) = (size.width.max(1), size.height.max(1));

        let caps = surface.get_capabilities(&adapter);
        // 优先取非 sRGB 格式：贴图字节可以原样透传，颜色最接近原始资源
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
        };
        surface.configure(&device, &config);

        // ---- 全局 uniform（屏幕尺寸）----
        let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rt-gfx globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rt-gfx globals layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let globals_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rt-gfx globals bind group"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buffer.as_entire_binding(),
            }],
        });

        // ---- 贴图绑定组布局（group 1）----
        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rt-gfx texture layout"),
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

        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rt-gfx vertices"),
            size: (INITIAL_VERTEX_CAP * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let pipeline = build_pipeline(&device, &globals_layout, &texture_layout, format);

        let renderer = Self {
            device,
            queue,
            surface,
            config,
            pipeline,
            globals_buffer,
            globals_bind_group,
            texture_layout,
            vertex_buffer,
            vertex_capacity: INITIAL_VERTEX_CAP,
            vertices: Vec::new(),
            batches: Vec::new(),
            textures: Vec::new(),
            frame: None,
        };
        renderer.write_globals();
        Ok(renderer)
    }

    /// 上传一张 RGBA8 贴图，返回句柄。
    pub fn upload(&mut self, surf: &fmt_image::Surface) -> TextureId {
        // 与交换链保持一致的 sRGB 性（见模块文档）
        let format = if self.config.format.is_srgb() {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        };

        let width = surf.width.max(1);
        let height = surf.height.max(1);
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };

        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rt-gfx sprite"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        if !surf.pixels.is_empty() {
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &surf.pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(surf.width * 4),
                    rows_per_image: Some(surf.height),
                },
                size,
            );
        }

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("rt-gfx sprite sampler"),
            // 像素画：放大用最近邻，避免糊边
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });

        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rt-gfx sprite bind group"),
            layout: &self.texture_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        let id = TextureId(self.textures.len() as u32);
        self.textures.push(GpuTexture {
            bind_group,
            width: surf.width,
            height: surf.height,
            _texture: texture,
            _view: view,
            _sampler: sampler,
        });
        id
    }

    /// 该贴图的像素尺寸；句柄无效返回 `None`。
    pub fn texture_size(&self, id: TextureId) -> Option<(u32, u32)> {
        self.textures
            .get(id.0 as usize)
            .map(|t| (t.width, t.height))
    }

    /// 已上传的贴图数量。
    pub fn texture_count(&self) -> usize {
        self.textures.len()
    }

    /// 开始一帧：拿交换链图像、建编码器、清空上帧的顶点。
    ///
    /// 返回 `false` 表示本帧没拿到图像（窗口最小化 / 交换链过期），
    /// 调用方直接跳过绘制即可。
    pub fn begin_frame(&mut self) -> bool {
        // 上一帧没有 end_frame 就直接丢弃，避免状态泄漏
        self.vertices.clear();
        self.batches.clear();
        self.frame = None;

        let surface_texture = match self.surface.get_current_texture() {
            Ok(tex) => tex,
            Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                // 窗口尺寸变了 / 交换链失效：重配一次，下一帧再来
                self.surface.configure(&self.device, &self.config);
                return false;
            }
            Err(_) => return false,
        };

        let view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("rt-gfx frame"),
            });

        self.frame = Some(FrameTarget {
            encoder,
            view,
            surface: surface_texture,
        });
        true
    }

    /// 画一个 sprite：把贴图整张贴到屏幕 `(x, y)`，尺寸取贴图自身大小。
    pub fn draw(&mut self, id: TextureId, x: f32, y: f32) {
        let Some((w, h)) = self.texture_size(id) else {
            return;
        };
        self.draw_sized(id, x, y, w as f32, h as f32);
    }

    /// 画一个 sprite，并显式指定绘制尺寸（像素）。
    pub fn draw_sized(&mut self, id: TextureId, x: f32, y: f32, w: f32, h: f32) {
        self.draw_uv(id, x, y, w, h, [0.0, 0.0, 1.0, 1.0]);
    }

    /// 画贴图的一部分：`uv` 是 `(u0, v0, u1, v1)`，归一化 0..1。
    ///
    /// 用 [`SpriteDraw::clipped`](crate::SpriteDraw::clipped) 生成 UV。
    /// 这让"一张 T32 里有多个逻辑部件"时能只显示其中一块
    /// （见 `docs/22-UI分层细化.md`）。
    pub fn draw_uv(&mut self, id: TextureId, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4]) {
        if self.frame.is_none() || id.0 as usize >= self.textures.len() {
            return;
        }

        let [u0, v0, u1, v1] = uv;
        let base = self.vertices.len() as u32;
        let (x1, y1) = (x + w, y + h);
        // 两个三角形成一个矩形
        self.vertices.extend_from_slice(&[
            Vertex {
                pos: [x, y],
                uv: [u0, v0],
            },
            Vertex {
                pos: [x1, y],
                uv: [u1, v0],
            },
            Vertex {
                pos: [x1, y1],
                uv: [u1, v1],
            },
            Vertex {
                pos: [x, y],
                uv: [u0, v0],
            },
            Vertex {
                pos: [x1, y1],
                uv: [u1, v1],
            },
            Vertex {
                pos: [x, y1],
                uv: [u0, v1],
            },
        ]);

        // 与上一个批次同纹理就合并，减少 draw call
        match self.batches.last_mut() {
            Some(last) if last.texture == id => last.range.end = base + 6,
            _ => self.batches.push(Batch {
                texture: id,
                range: base..base + 6,
            }),
        }
    }

    /// 结束一帧：写顶点、按批次绘制、提交并 present。
    pub fn end_frame(&mut self) {
        let Some(FrameTarget {
            mut encoder,
            view,
            surface,
        }) = self.frame.take()
        else {
            return;
        };

        if !self.vertices.is_empty() {
            self.ensure_vertex_capacity(self.vertices.len());
            self.queue
                .write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&self.vertices));
        }

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("rt-gfx pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        // 背景：深灰蓝，方便看出透明区域的边缘
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.05,
                            g: 0.05,
                            b: 0.07,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            if !self.batches.is_empty() {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.globals_bind_group, &[]);
                pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));

                for batch in &self.batches {
                    if let Some(tex) = self.textures.get(batch.texture.0 as usize) {
                        pass.set_bind_group(1, &tex.bind_group, &[]);
                        pass.draw(batch.range.clone(), 0..1);
                    }
                }
            }
        }

        self.queue.submit(Some(encoder.finish()));
        surface.present();

        self.vertices.clear();
        self.batches.clear();
    }

    /// 窗口尺寸变化后调用：重配交换链并刷新 uniform。
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.write_globals();
    }

    /// 当前交换链尺寸。
    pub fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    /// 把屏幕尺寸写进 uniform。
    fn write_globals(&self) {
        let globals = Globals {
            screen: [self.config.width as f32, self.config.height as f32],
            _pad: [0.0; 2],
        };
        self.queue
            .write_buffer(&self.globals_buffer, 0, bytemuck::bytes_of(&globals));
    }

    /// 顶点缓冲不够大时按 2 倍扩容。
    fn ensure_vertex_capacity(&mut self, needed: usize) {
        if needed <= self.vertex_capacity {
            return;
        }
        let mut cap = self.vertex_capacity;
        while cap < needed {
            cap *= 2;
        }
        self.vertex_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rt-gfx vertices"),
            size: (cap * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.vertex_capacity = cap;
    }
}

/// 建 sprite 管线：顶点两属性、alpha 混合、无 depth。
fn build_pipeline(
    device: &wgpu::Device,
    globals_layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("rt-gfx sprite shader"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });

    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("rt-gfx pipeline layout"),
        bind_group_layouts: &[globals_layout, texture_layout],
        push_constant_ranges: &[],
    });

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("rt-gfx sprite pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &Vertex::ATTRS,
            }],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            // 屏幕 Y 向下会让三角形绕序翻转，直接关掉剔除最省事
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                // 标准非预乘 alpha 混合：src_alpha / one_minus_src_alpha
                blend: Some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::SrcAlpha,
                        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::One,
                        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                        operation: wgpu::BlendOperation::Add,
                    },
                }),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview: None,
        cache: None,
    })
}

/// sprite 着色器：像素坐标 → NDC，纹理直接采样。
const SHADER: &str = r#"
struct Globals {
    screen: vec2<f32>,
    _pad: vec2<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;
@group(1) @binding(0) var sprite: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@location(0) pos: vec2<f32>, @location(1) uv: vec2<f32>) -> VsOut {
    var out: VsOut;
    // 左上原点、Y 向下 → NDC
    let ndc = vec2<f32>(
        pos.x / globals.screen.x * 2.0 - 1.0,
        1.0 - pos.y / globals.screen.y * 2.0,
    );
    out.clip = vec4<f32>(ndc, 0.0, 1.0);
    out.uv = uv;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    return textureSample(sprite, samp, in.uv);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    /// 顶点布局必须是紧凑的 16 字节（2 个 f32 × 2），与 WGSL 对齐。
    #[test]
    fn vertex_is_packed() {
        assert_eq!(std::mem::size_of::<Vertex>(), 16);
        assert_eq!(std::mem::align_of::<Vertex>(), 4);
    }

    /// uniform 必须是 16 字节，满足 uniform 缓冲最小对齐。
    #[test]
    fn globals_is_16_bytes() {
        assert_eq!(std::mem::size_of::<Globals>(), 16);
    }

    /// `TextureId` 只是 newtype，不应当有额外开销。
    #[test]
    fn texture_id_is_transparent() {
        assert_eq!(std::mem::size_of::<TextureId>(), 4);
        assert_eq!(TextureId(7), TextureId(7));
    }

    /// 顶点属性偏移必须连续，否则会读到错位的数据。
    #[test]
    fn vertex_attr_offsets() {
        let attrs = Vertex::ATTRS;
        assert_eq!(attrs[0].offset, 0);
        assert_eq!(attrs[1].offset, 8);
        assert_eq!(attrs[0].shader_location, 0);
        assert_eq!(attrs[1].shader_location, 1);
    }
}
