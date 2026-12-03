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

/// 一个 sprite 顶点：屏幕像素位置 + 归一化 UV + 乘算颜色。
///
/// # 为什么必须有颜色通道
///
/// `.rat` 场景动画**几乎全部是 alpha 在跑**：38393 对相邻关键帧里 RGB 从未
/// 变化，其中 21794 对**只有 A 在变**（见 `docs/28-rat格式.md` §5.4）。
/// 顶点只有 `pos + uv` 时，透明度只能来自贴图自身的 alpha，
/// 于是「同一张贴图在不同时刻半透明」根本无法表达 —— 标题菜单的五个按钮
/// 只能同时出现，错峰淡入做不出来。
///
/// 颜色是**乘算**的（片元着色器里 `texture * vertex_color`），所以
/// `[1, 1, 1, 1]`（[`NO_TINT`]）就是「原样显示」，与改造前逐位相同。
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex {
    /// 位置（屏幕像素）
    pub pos: [f32; 2],
    /// 纹理坐标（0..1）
    pub uv: [f32; 2],
    /// 乘算颜色 `[r, g, b, a]`，0..=1。默认 `[1, 1, 1, 1]`（原样显示）。
    ///
    /// alpha 走 `0..=1` 而不是 `0..=255`：它要和贴图采样值直接相乘，
    /// 定点转浮点只在 [`alpha_to_factor`] 里做一次。
    pub color: [f32; 4],
}

/// 「不着色、不透明」：乘算颜色白，等于改造前的行为。
///
/// 单独立一个常量而不是各处写 `[1.0; 4]`，是为了让「原样显示」这个意图
/// 在调用点一眼可见，也免得将来改约定时漏掉某处。
pub const NO_TINT: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

/// 0..=255 的 alpha 字节 → 0.0..=1.0 的乘算系数。
///
/// 除以 [`u8::MAX`] 而不是 256：这样 `255` 精确得到 `1.0`，
/// 乘上去是 IEEE 精确恒等 —— 「不透明」这条路径才不会引入哪怕 1 LSB 的偏差
/// （这是「不破坏现有行为」的硬要求）。
pub fn alpha_to_factor(alpha: u8) -> f32 {
    f32::from(alpha) / f32::from(u8::MAX)
}

/// 屏幕上要画的目标矩形，单位是屏幕像素（左上角原点、Y 向下）。
///
/// 单独成结构体而不是散成 4 个 `f32` 参数：`x/y/w/h` 挨在一起时
/// 调用点写错顺序（`w, h` 写成 `h, w`）编译器完全看不出来，
/// 而这是 sprite 绘制里最常见的低级错误。
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Rect {
    /// 左上角 X
    pub x: f32,
    /// 左上角 Y
    pub y: f32,
    /// 宽
    pub w: f32,
    /// 高
    pub h: f32,
}

impl Rect {
    /// 按左上角 + 尺寸构造。
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// 右下角坐标（不含）。
    pub fn max(&self) -> (f32, f32) {
        (self.x + self.w, self.y + self.h)
    }
}

impl Vertex {
    const ATTRS: [wgpu::VertexAttribute; 3] =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];

    /// 把一个屏幕矩形拆成两个三角形（6 个顶点），6 个顶点同色。
    ///
    /// 单拎出来是为了能单测：`draw_quad` 需要真的 GPU 设备才能跑，
    /// 而「顶点颜色对不对」是纯算术，不该被设备挡住。
    pub(crate) fn quad(dest: Rect, uv: [f32; 4], color: [f32; 4]) -> [Vertex; 6] {
        let [u0, v0, u1, v1] = uv;
        let (x, y) = (dest.x, dest.y);
        let (x1, y1) = dest.max();
        // 两个三角形成一个矩形
        [
            Vertex {
                pos: [x, y],
                uv: [u0, v0],
                color,
            },
            Vertex {
                pos: [x1, y],
                uv: [u1, v0],
                color,
            },
            Vertex {
                pos: [x1, y1],
                uv: [u1, v1],
                color,
            },
            Vertex {
                pos: [x, y],
                uv: [u0, v0],
                color,
            },
            Vertex {
                pos: [x1, y1],
                uv: [u1, v1],
                color,
            },
            Vertex {
                pos: [x, y1],
                uv: [u0, v1],
                color,
            },
        ]
    }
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

    /// 用新的像素内容覆盖一张**已存在**的贴图，尺寸必须完全相同。
    ///
    /// # 为什么需要这个（而不是「再 `upload` 一次」）
    ///
    /// [`upload`](Self::upload) 每次都新建 `wgpu::Texture` + `Sampler` + `BindGroup`，
    /// 旧的**没有任何回收路径**（`textures` 只增不减）。对「一次上传、长期使用」的
    /// UI 贴图这没问题；但对**每帧内容都在变**的图层（打字机正文、滚动列表）
    /// 就是灾难：640×480 RGBA 是 1.2 MB，60 fps 下每秒 72 MB，
    /// 几秒内就堆到几百张纹理。
    ///
    /// 而且它的失败方式是**静默**的：GPU 资源耗尽后 `create_bind_group` 返回的
    /// 绑定组会让绘制直接不出现，没有任何错误码 —— 表现是「文字层消失」，
    /// 但 CPU 侧一切正常（画布有像素、sprite 在列表里）。
    /// 这个坑真的踩到了：见 `apps/desktop/src/modes/adv.rs` 的注释。
    ///
    /// # 返回
    ///
    /// `true` 表示更新成功；`false` 表示句柄无效或**尺寸变了**
    /// （调用方应当改用 `upload` 新建一张）。尺寸不一致时**不做任何写入**，
    /// 避免越界或局部更新的半张图。
    pub fn update_texture(&mut self, id: TextureId, surf: &fmt_image::Surface) -> bool {
        let idx = id.0 as usize;
        if idx >= self.textures.len() {
            return false;
        }
        let t = &self.textures[idx];
        if t.width != surf.width || t.height != surf.height {
            return false;
        }
        if surf.pixels.is_empty() {
            return false;
        }
        let size = wgpu::Extent3d {
            width: surf.width.max(1),
            height: surf.height.max(1),
            depth_or_array_layers: 1,
        };
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &t._texture,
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
        true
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
    ///
    /// 这是**原样显示**：不透明、不着色。要透明度用 [`Self::draw_uv_alpha`]，
    /// 要乘算颜色用 [`Self::draw_uv_tinted`]。
    pub fn draw_uv(&mut self, id: TextureId, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4]) {
        self.draw_uv_tinted(id, Rect::new(x, y, w, h), uv, NO_TINT);
    }

    /// 画贴图的一部分，并乘一个 0..=255 的透明度。
    ///
    /// `alpha == 255` 与 [`Self::draw_uv`] 逐位等价（[`alpha_to_factor`] 精确保 1.0），
    /// `alpha == 0` 完全不可见。这是 `.rat` 的 `diffuse` A 通道落到屏幕上的入口。
    pub fn draw_uv_alpha(&mut self, id: TextureId, dest: Rect, uv: [f32; 4], alpha: u8) {
        self.draw_uv_tinted(id, dest, uv, [1.0, 1.0, 1.0, alpha_to_factor(alpha)]);
    }

    /// 画贴图的一部分，并乘一个 RGBA 颜色（各项 0..=1）。
    ///
    /// 颜色是**乘算**而非覆盖：`255` 白的贴图乘 `[1,0,0,1]` 得到红，
    /// 贴图自身的 alpha 仍然保留。未来的选中态高亮、整体淡出都走这里。
    pub fn draw_uv_tinted(&mut self, id: TextureId, dest: Rect, uv: [f32; 4], tint: [f32; 4]) {
        if self.frame.is_none() || id.0 as usize >= self.textures.len() {
            return;
        }

        let base = self.vertices.len() as u32;
        let quad = Vertex::quad(dest, uv, tint);
        self.vertices.extend_from_slice(&quad);

        // 与上一个批次同纹理就合并，减少 draw call。
        // 注意**不能**因为 tint 不同就断批次：tint 在顶点里，不是批次状态。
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

/// 建 sprite 管线：顶点三属性、alpha 混合、无 depth。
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
                // 标准非预乘 alpha 混合：src_alpha / one_minus_src_alpha。
                //
                // 改造前这里手写的就是这两个 `BlendComponent`，逐字段等于
                // `wgpu::BlendState::ALPHA_BLENDING`（见 vendor/wgpu-types
                // `lib.rs:2157`）：color 是 SrcAlpha/OneMinusSrcAlpha/Add，
                // alpha 是 `BlendComponent::OVER` = One/OneMinusSrcAlpha/Add。
                // 换成具名常量纯粹是让「我们本来就在混合」这件事显式化，
                // **没有改变任何混合行为** —— 老画面不会因为这次改动变样。
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview: None,
        cache: None,
    })
}

/// sprite 着色器：像素坐标 → NDC，纹理直接采样，再乘顶点颜色。
///
/// 顶点颜色是 `.rat` 的 `diffuse` 落到屏幕上的唯一通道（见 [`Vertex::color`]）。
/// 输出用**非预乘** alpha，与管线上的 `BlendState::ALPHA_BLENDING` 配对：
/// 那边按 `SrcAlpha / OneMinusSrcAlpha` 混，这里就不能预乘，否则会暗一圈。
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
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
) -> VsOut {
    var out: VsOut;
    // 左上原点、Y 向下 → NDC
    let ndc = vec2<f32>(
        pos.x / globals.screen.x * 2.0 - 1.0,
        1.0 - pos.y / globals.screen.y * 2.0,
    );
    out.clip = vec4<f32>(ndc, 0.0, 1.0);
    out.uv = uv;
    out.color = color;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    // 乘算：白 (=1,1,1,1) 时结果与改造前逐位相同
    return textureSample(sprite, samp, in.uv) * in.color;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    /// 顶点布局必须是紧凑的 32 字节（2+2+4 个 f32 = 8 个 f32），与 WGSL 对齐。
    ///
    /// 这个数字**同时**是 `array_stride` 的来源（`build_pipeline` 用
    /// `size_of::<Vertex>()`）。改布局忘了改这里，GPU 会按错的步长取顶点，
    /// 表现为画面撕裂/错位而不是 panic —— 所以必须由测试钉死。
    #[test]
    fn vertex_is_packed_32_bytes() {
        assert_eq!(std::mem::size_of::<Vertex>(), 32);
        assert_eq!(std::mem::align_of::<Vertex>(), 4);
        // 8 个 f32，不多不少
        assert_eq!(std::mem::size_of::<Vertex>(), 8 * std::mem::size_of::<f32>());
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
        assert_eq!(attrs.len(), 3, "颜色通道加上了，属性必须是 3 个");
        assert_eq!(attrs[0].offset, 0); // pos
        assert_eq!(attrs[1].offset, 8); // uv
        assert_eq!(attrs[2].offset, 16); // color
        assert_eq!(attrs[0].shader_location, 0);
        assert_eq!(attrs[1].shader_location, 1);
        assert_eq!(attrs[2].shader_location, 2);
    }

    /// 属性格式必须与本地字段宽度一致：`Float32x2`(8) + `Float32x2`(8) + `Float32x4`(16)。
    #[test]
    fn vertex_attr_formats_match_fields() {
        let attrs = Vertex::ATTRS;
        assert_eq!(attrs[0].format, wgpu::VertexFormat::Float32x2);
        assert_eq!(attrs[1].format, wgpu::VertexFormat::Float32x2);
        assert_eq!(attrs[2].format, wgpu::VertexFormat::Float32x4);
        // 最后一个属性的末尾正好是 struct 的末尾，没有空洞
        assert_eq!(attrs[2].offset + 16, std::mem::size_of::<Vertex>() as u64);
    }

    /// `alpha_to_factor(255)` 必须精确是 `1.0`，否则「不透明」会掉 1 LSB。
    #[test]
    fn alpha_full_is_exactly_one() {
        assert_eq!(alpha_to_factor(255), 1.0);
        assert_eq!(alpha_to_factor(0), 0.0);
    }

    /// 逐顶点 alpha → 顶点颜色的 a 分量（纯算术，不需要 GPU）。
    #[test]
    fn quad_alpha_zero_is_fully_transparent() {
        let color = [1.0, 1.0, 1.0, alpha_to_factor(0)];
        let q = Vertex::quad(
            Rect::new(10.0, 20.0, 30.0, 40.0),
            [0.0, 0.0, 1.0, 1.0],
            color,
        );
        assert_eq!(q.len(), 6, "一个矩形 = 两个三角 = 6 个顶点");
        for v in q {
            assert_eq!(v.color[3], 0.0, "alpha=0 时每个顶点的 a 都必须是 0");
            // RGB 不动，只有 A 参与淡出 —— 这正是 .rat 的形态
            assert_eq!(&v.color[..3], &[1.0, 1.0, 1.0]);
        }
    }

    /// `with_alpha(128)` 的 a 约等于 0.502（128/255）。
    #[test]
    fn quad_alpha_128_is_about_half() {
        let a = alpha_to_factor(128);
        assert!((a - 0.502).abs() < 0.001, "实际是 {a}");
        let q = Vertex::quad(
            Rect::new(0.0, 0.0, 1.0, 1.0),
            [0.0, 0.0, 1.0, 1.0],
            [1.0, 1.0, 1.0, a],
        );
        for v in q {
            assert!((v.color[3] - a).abs() < f32::EPSILON);
        }
    }

    /// 不透明度 255 产出的顶点颜色必须是纯白 —— 老 API 的回归保护。
    #[test]
    fn quad_tint_is_white_by_default() {
        assert_eq!(NO_TINT, [1.0, 1.0, 1.0, 1.0]);
        let q = Vertex::quad(
            Rect::new(0.0, 0.0, 4.0, 5.0),
            [0.0, 0.0, 1.0, 1.0],
            NO_TINT,
        );
        for v in q {
            assert_eq!(v.color, NO_TINT);
        }
    }

    /// 顶点几何必须还是两个三角形、且位置/UV 与改造前一致。
    ///
    /// 颜色通道是**新增**的，不该挪动任何一个 pos/uv。
    #[test]
    fn quad_geometry_unchanged() {
        let q = Vertex::quad(
            Rect::new(10.0, 20.0, 30.0, 40.0),
            [0.25, 0.5, 1.0, 0.75],
            NO_TINT,
        );
        assert_eq!(q[0].pos, [10.0, 20.0]);
        assert_eq!(q[0].uv, [0.25, 0.5]);
        assert_eq!(q[1].pos, [40.0, 20.0]);
        assert_eq!(q[1].uv, [1.0, 0.5]);
        assert_eq!(q[2].pos, [40.0, 60.0]);
        assert_eq!(q[2].uv, [1.0, 0.75]);
        // 第二个三角与第一个共享对角
        assert_eq!(q[3].pos, [10.0, 20.0]);
        assert_eq!(q[4].pos, [40.0, 60.0]);
        assert_eq!(q[5].pos, [10.0, 60.0]);
        assert_eq!(q[5].uv, [0.25, 0.75]);
    }

    /// 释放 `Vertex` 时它必须是 `Pod` —— 直接 `bytemuck::cast_slice` 上去，
    /// 中间夹了 padding 就会被 bytemuck 拒编或读错。
    #[test]
    fn vertex_casts_to_bytes_without_padding() {
        let q = Vertex::quad(
            Rect::new(1.0, 2.0, 3.0, 4.0),
            [0.0, 0.0, 1.0, 1.0],
            NO_TINT,
        );
        let bytes: &[u8] = bytemuck::cast_slice(&q);
        assert_eq!(bytes.len(), 6 * 32);
    }

    /// `Rect` 的右下角必须是左上角 + 尺寸（`quad` 全靠它算第二个角）。
    #[test]
    fn rect_max_is_origin_plus_size() {
        let r = Rect::new(10.0, 20.0, 30.0, 40.0);
        assert_eq!(r.max(), (40.0, 60.0));
        // 负尺寸（镜像/翻转）也要算对，不做 clamp
        let r = Rect::new(40.0, 60.0, -30.0, -40.0);
        assert_eq!(r.max(), (10.0, 20.0));
    }

    /// WGSL 必须能过 naga 的解析 + 校验。
    ///
    /// 没有 GPU 时 `Renderer::new` 根本跑不起来，着色器写错了要到开窗口
    /// 那一刻才炸（而且 naga 的报错在 wgpu 里被包一层，很难读）。
    /// naga 是纯 CPU 的，这里直接把真源码过一遍，把错误挡在单元测试里。
    #[test]
    fn shader_compiles_and_validates() {
        let module = wgpu::naga::front::wgsl::parse_str(SHADER)
            .unwrap_or_else(|e| panic!("WGSL 解析失败:\n{}", e.emit_to_string(SHADER)));
        wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("WGSL 校验失败: {e:?}"));
    }

    /// 着色器的顶点输入必须与 `Vertex::ATTRS` 一一对应。
    ///
    /// 这是「三处同步」里最容易漏的一处：`ATTRS` 改了、WGSL 的
    /// `@location` 没改，就会变成管线校验报错（或者更糟：读错通道）。
    #[test]
    fn shader_vertex_inputs_match_attrs() {
        let module = wgpu::naga::front::wgsl::parse_str(SHADER).expect("WGSL 解析失败");
        let vs = module
            .entry_points
            .iter()
            .find(|e| e.name == "vs_main")
            .expect("缺少 vs_main");

        let mut found: Vec<(u32, wgpu::naga::VectorSize, wgpu::naga::Scalar)> = Vec::new();
        for arg in &vs.function.arguments {
            let Some(wgpu::naga::Binding::Location { location, .. }) = arg.binding else {
                panic!("顶点入参必须有 @location");
            };
            let wgpu::naga::TypeInner::Vector { size, scalar } =
                module.types[arg.ty].inner
            else {
                panic!("顶点入参必须是向量");
            };
            found.push((location, size, scalar));
        }
        found.sort_by_key(|(l, _, _)| *l);

        assert_eq!(found.len(), Vertex::ATTRS.len(), "着色器入参个数必须等于属性个数");
        for (i, (loc, size, scalar)) in found.iter().enumerate() {
            assert_eq!(*loc, Vertex::ATTRS[i].shader_location, "第 {i} 个 location");
            let want = Vertex::ATTRS[i].format;
            let ok = match want {
                wgpu::VertexFormat::Float32x2 => {
                    *size == wgpu::naga::VectorSize::Bi && *scalar == wgpu::naga::Scalar::F32
                }
                wgpu::VertexFormat::Float32x4 => {
                    *size == wgpu::naga::VectorSize::Quad && *scalar == wgpu::naga::Scalar::F32
                }
                other => panic!("没见过的顶点格式 {other:?}"),
            };
            assert!(ok, "location {loc} 的 WGSL 类型与 {want:?} 不符");
        }
    }

    /// 片元输出必须是 4 分量：透明度要靠第 4 个分量参与混合。
    #[test]
    fn shader_fragment_outputs_rgba() {
        let module = wgpu::naga::front::wgsl::parse_str(SHADER).expect("WGSL 解析失败");
        let fs = module
            .entry_points
            .iter()
            .find(|e| e.name == "fs_main")
            .expect("缺少 fs_main");
        let result = fs.function.result.as_ref().expect("片元必须有返回值");
        let wgpu::naga::TypeInner::Vector { size, .. } = module.types[result.ty].inner else {
            panic!("片元返回值必须是向量");
        };
        assert_eq!(size, wgpu::naga::VectorSize::Quad, "必须是 vec4<f32>");
    }

    /// 管线上的混合状态必须**逐字段等于**改造前手写的那一份。
    ///
    /// 任务书担心「原来不是 alpha blending，改成 ALPHA_BLENDING 会让老画面变样」。
    /// 实测：改造前手写的 `color`/`alpha` 两个 `BlendComponent` 与
    /// `BlendState::ALPHA_BLENDING` **完全一致**（`alpha` 用的 `BlendComponent::OVER`
    /// 就是 One/OneMinusSrcAlpha/Add）。这里把「改造前的写法」原样抄下来做对照，
    /// 将来谁再动 blend 都会在这里被拦下 —— 这比再看一遍 vendor 源码可靠。
    #[test]
    fn blend_state_is_bit_identical_to_pre_change() {
        // 改造前的手写定义，逐字段照抄（不要"整理"它，它就是要保持原样）
        let before = wgpu::BlendState {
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
        };
        // 现在的定义
        let after = wgpu::BlendState::ALPHA_BLENDING;

        assert_eq!(before, after, "混合状态变了 —— 老画面的颜色会跟着变");
        // 再钉一次关键因子，免得将来 wgpu 改了 ALPHA_BLENDING 的默认值
        assert_eq!(after.color.src_factor, wgpu::BlendFactor::SrcAlpha);
        assert_eq!(after.color.dst_factor, wgpu::BlendFactor::OneMinusSrcAlpha);
        assert_eq!(after.alpha.src_factor, wgpu::BlendFactor::One);
        assert_eq!(after.alpha.dst_factor, wgpu::BlendFactor::OneMinusSrcAlpha);
    }

    /// 着色器最后一步必须真的是「纹理 × 顶点颜色」。
    ///
    /// 顶点色传进去了却没乘上去，是这次改动最容易犯又最难察觉的错
    /// （画面看起来"正常"，只是 alpha 永远不生效）。这里直接在 WGSL 源码上断言，
    /// 因为 naga 的 IR 里做这个判断要写很多样板，而表达式只有一行。
    #[test]
    fn shader_multiplies_texture_by_vertex_color() {
        // 去掉所有空白，避开换行缩进带来的匹配麻烦
        let compact: String = SHADER.split_whitespace().collect();
        assert!(
            compact.contains("textureSample(sprite,samp,in.uv)*in.color"),
            "片元着色器必须把顶点颜色乘进纹理采样结果里，实际源码：\n{SHADER}"
        );
        // 且顶点着色器要把 color 透传出去
        assert!(compact.contains("out.color=color;"));
    }

    /// 端到端 GPU 验证：真的建管线、真的画、真的把像素读回来。
    ///
    /// 上面那些测试都是「离线正确性」（布局、着色器源码、混合参数），
    /// 但没有任何一条能证明 **alpha 真的作用到了屏幕上**：
    /// 顶点色可能被着色器忽略、混合可能没生效、stride 可能算错 ——
    /// 这些全都只在真 GPU 上才暴露。而这里跑完 `--ui` 只能看「有没有画面」，
    /// 看不出半透明对不对。
    ///
    /// 所以这个测试用离屏纹理（不需要窗口）走完整条管线：
    /// 画一个白色方块，alpha 分别取 255 / 128 / 0，把结果读回来比数值。
    /// 判据用「混合公式的解析解」，不是拍脑袋的容差。
    ///
    /// 没有 GPU 的环境（CI 容器）会优雅跳过，不让测试红。
    #[test]
    fn gpu_blend_actually_applies_vertex_alpha() {
        // ---- 设备（离屏，不要窗口）----
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let Some(adapter) = pollster::block_on(instance.request_adapter(
            &wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                force_fallback_adapter: false,
                compatible_surface: None,
            },
        )) else {
            eprintln!("跳过：这台机器没有可用 GPU 适配器");
            return;
        };
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("rt-gfx alpha test"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
            },
            None,
        ))
        .expect("请求设备失败");

        const W: u32 = 16;
        const H: u32 = 16;
        // 用非 sRGB 保证读出的是线性值，省掉反解 sRGB 的麻烦
        let format = wgpu::TextureFormat::Rgba8Unorm;

        // ---- 1x1 纯白贴图 ----
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("1x1 white"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255, 255, 255, 255],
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
        let tex_view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());
        let tex_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("test texture layout"),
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
        let tex_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("test texture bind"),
            layout: &tex_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&tex_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        // ---- globals（屏幕尺寸 640x480，与真实渲染一致）----
        let globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("test globals"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(
            &globals_buf,
            0,
            bytemuck::bytes_of(&Globals {
                screen: [640.0, 480.0],
                _pad: [0.0; 2],
            }),
        );
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("test globals layout"),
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
        let globals_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("test globals bind"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buf.as_entire_binding(),
            }],
        });

        // 复用**生产管线**：如果它写错了，这个测试一样会红
        let pipeline = build_pipeline(&device, &globals_layout, &tex_layout, format);

        // ---- 一次性测三个 alpha ----
        // 每一档都渲染到一个独立纹理，然后读回中心像素
        let mut results = Vec::new();
        for alpha in [255u8, 128u8, 0u8] {
            let target = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("test target"),
                size: wgpu::Extent3d {
                    width: W,
                    height: H,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let view = target.create_view(&wgpu::TextureViewDescriptor::default());

            // 顶点：整屏大小的白方块（贴图也是白的），alpha 由参数决定。
            // 用 640x480 里的 (0,0)-(640,480)，正好铺满整个目标纹理。
            let quad = Vertex::quad(
                Rect::new(0.0, 0.0, 640.0, 480.0),
                [0.0, 0.0, 1.0, 1.0],
                [1.0, 1.0, 1.0, alpha_to_factor(alpha)],
            );
            let vbuf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("test vertices"),
                size: std::mem::size_of_val(&quad) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&vbuf, 0, bytemuck::cast_slice(&quad));

            let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("test encoder"),
            });
            {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("test pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            // 底色纯黑：这样「混合结果 = src * a + dst * (1-a)」
                            // 直接退化成 src*a，一眼能算出期望值
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                pass.set_pipeline(&pipeline);
                pass.set_bind_group(0, &globals_bind, &[]);
                pass.set_bind_group(1, &tex_bind, &[]);
                pass.set_vertex_buffer(0, vbuf.slice(..));
                pass.draw(0..6, 0..1);
            }

            // 读出：每行必须按 256 字节对齐（COPY_BYTES_PER_ROW_ALIGNMENT）
            let unpadded = W * 4;
            let padded = unpadded.div_ceil(256) * 256;
            let readback = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("test readback"),
                size: (padded * H) as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            enc.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &target,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: &readback,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(padded),
                        rows_per_image: Some(H),
                    },
                },
                wgpu::Extent3d {
                    width: W,
                    height: H,
                    depth_or_array_layers: 1,
                },
            );
            queue.submit(Some(enc.finish()));

            let slice = readback.slice(..);
            slice.map_async(wgpu::MapMode::Read, |_| {});
            device.poll(wgpu::Maintain::Wait);

            let data = slice.get_mapped_range();
            // 取中心像素的 R 通道（RGB 都一样，白底黑背景）
            let idx = ((H / 2) * padded + (W / 2) * 4) as usize;
            let r = data[idx];
            drop(data);
            readback.unmap();
            results.push((alpha, r));
        }

        // ---- 断言：混合公式的解析解 ----
        // 白(src=255) 盖黑底，标准 non-premultiplied alpha：
        //   out = round(src * a + dst * (1 - a))，dst = 0
        // 不透明：255；半透明 128/255 → 约 128；全透明：0
        let (a255, r255) = results[0];
        let (a128, r128) = results[1];
        let (a0, r0) = results[2];
        assert_eq!(a255, 255);
        assert_eq!(a128, 128);
        assert_eq!(a0, 0);

        assert!(r255 >= 250, "alpha=255 应当几乎全白，实际 R={r255}");
        // 128/255 ≈ 0.502 → 期望 128，允许字形/采样带来的 ±3 误差
        assert!(
            (i32::from(r128) - 128).abs() <= 3,
            "alpha=128 应当约为中灰 (128)，实际 R={r128} —— 说明顶点 alpha 没生效"
        );
        assert!(r0 <= 2, "alpha=0 应当完全看不见底色，实际 R={r0}");
        // 单调性：数字证明「alpha 越大越不透明」
        assert!(
            r255 > r128 && r128 > r0,
            "alpha 与亮度必须单调：{r255} > {r128} > {r0}"
        );
    }
}
