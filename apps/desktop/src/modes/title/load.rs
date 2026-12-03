//! 场景加载：把一张 `.rat` 读进来、解析贴图清单、上传到 GPU。
//!
//! 职责：`LoadedScene` / `TextureInfo` / `SceneError` 三个数据类型，
//! 以及 `load_one`（单张贴图）与 `load_scene`（整张场景）两个加载入口。
//! 不含任何动画、绘制或路由逻辑。

use rt_gfx::{Renderer, TextureId};
use rt_rat_scene::{collect_textures, TextureTable};

use crate::assets_source::Assets;

/// 不是贴图的扩展名：它们是**特效参数**，`fmt-image` 解不出来。
///
/// `fmt_rat::Object::extension` 与 `TextureTable::unknown_size_count` 的文档都记着
/// 这件事（`.prm` 30 个名字、`.tan` 2 个）。这里只是把「预期会失败」的名单列出来，
/// 让诊断输出能写「本来就不是贴图」而不是一句解码错误 —— **不试图去修它**：
/// 给它们填 0 面积，`plan_frame` 会把对应四边形标成 `visible == false`。
pub(super) const NON_TEXTURE_EXTENSIONS: [&str; 2] = ["prm", "tan"];

/// 一个已装好的 `.rat` 场景：描述表 + 名称→尺寸表 + 名称→GPU 句柄。
pub(super) struct LoadedScene {
    /// 场景名（用于日志）
    pub(super) name: String,
    /// 解析后的描述表
    pub(super) rat: fmt_rat::Rat,
    /// 贴图名 → (宽, 高)。解不出的（`.prm` / `.tan`）填 `(0, 0)`
    pub(super) table: TextureTable,
    /// 与 [`collect_textures`] 同下标：GPU 句柄。没上传的是 `None`
    pub(super) ids: Vec<Option<TextureId>>,
    /// 每张贴图的诊断状态（给终端输出用）
    pub(super) textures: Vec<TextureInfo>,
}

/// 一张贴图的加载结果，纯粹为了打印得清楚。
pub(super) struct TextureInfo {
    /// 贴图名（原始拼写）
    pub(super) name: String,
    /// 头里的宽高；`(0, 0)` = 不是贴图或解码失败
    pub(super) size: (u32, u32),
    /// 是否真的上传到了 GPU
    pub(super) uploaded: bool,
    /// 失败原因（成功时为 `None`）
    pub(super) problem: Option<String>,
}

/// 场景加载失败的原因。照 `assets::LoadError` 的写法：手写 enum + Display，不引依赖。
#[derive(Debug)]
pub(super) enum SceneError {
    /// 资源层报错（`Assets` 统一入口给的字符串）
    Assets(String),
    /// `.rat` 解析失败
    Rat(fmt_rat::RatError),
    /// 一个对象都没有 —— 没有意义的场景
    Empty,
}

impl std::fmt::Display for SceneError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Assets(m) => write!(f, "{m}"),
            Self::Rat(e) => write!(f, ".rat 解析失败：{e}"),
            Self::Empty => write!(f, "场景里一个对象都没有"),
        }
    }
}

impl std::error::Error for SceneError {}

/// 按名字取一张贴图的尺寸与像素，填进表并上传。
///
/// 返回 `Ok(None)` = **本来就不是贴图**（`.prm` / `.tan`），不是错误；
/// 返回 `Err` = 名字在容器里找不到，或是贴图却解不开（真错误，要说出来）。
///
/// # 为什么 `.prm` 单独判一次
///
/// 不判也能工作（`Header::parse` 会失败、走同一条「填 0 尺寸」的路），
/// 但那样终端里会显示一条「解码失败」，读的人会以为资源坏了。
/// 先按扩展名分开，诊断输出才能诚实地说「这是特效参数，正常」。
fn load_one(
    assets: &Assets,
    renderer: &mut Renderer,
    name: &str,
) -> Result<Option<(u32, u32, TextureId)>, String> {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    if NON_TEXTURE_EXTENSIONS.contains(&ext.as_str()) {
        return Ok(None);
    }

    let bytes = assets
        .read_path(name)
        .map_err(|e| format!("容器里找不到它（{e}）"))?;

    let header = fmt_image::Header::parse(&bytes).map_err(|e| format!("头解析失败：{e}"))?;
    let surface = fmt_image::Surface::decode(&bytes).map_err(|e| format!("像素解码失败：{e}"))?;

    // 尺寸以**贴图自己的头**为准：`plan_frame` 的 dest.w/h 是
    // 「贴图宽高 × stretch%」，填错了位置就全错（而且错得很像「图片没对齐」）
    let id = renderer.upload(&surface);
    Ok(Some((header.width, header.height, id)))
}

/// 加载一张 `.rat` 场景并把它的全部贴图上传。
///
/// 走 [`Assets`] 而不是直接开容器：`assets_source` 的模块文档解释了原因
/// （将来 mod 覆盖层必须插在这一层；硬编码 `HubArchive::open` 会把那扇门关死）。
pub(super) fn load_scene(name: &str, renderer: &mut Renderer) -> Result<LoadedScene, SceneError> {
    let assets = Assets::open_default().map_err(SceneError::Assets)?;

    let raw = assets
        .read_path(name)
        .map_err(|e| SceneError::Assets(format!("读不到 {name}：{e}")))?;
    let rat = fmt_rat::Rat::parse(&raw).map_err(SceneError::Rat)?;
    if rat.num_objects() == 0 {
        return Err(SceneError::Empty);
    }

    let names = collect_textures(&rat);
    let mut table = TextureTable::with_capacity(names.len());
    let mut ids = Vec::with_capacity(names.len());
    let mut textures = Vec::with_capacity(names.len());

    for tex_name in &names {
        match load_one(&assets, renderer, tex_name) {
            Ok(Some((w, h, id))) => {
                table.insert(tex_name, w, h);
                ids.push(Some(id));
                textures.push(TextureInfo {
                    name: tex_name.clone(),
                    size: (w, h),
                    uploaded: true,
                    problem: None,
                });
            }
            // 本来就不是贴图：占位成 0 面积，让 plan_frame 标成不可见
            Ok(None) => {
                table.insert(tex_name, 0, 0);
                ids.push(None);
                textures.push(TextureInfo {
                    name: tex_name.clone(),
                    size: (0, 0),
                    uploaded: false,
                    problem: None,
                });
            }
            // 名字查不到 / 贴图坏了：同样占位，但把原因记下来打印
            Err(why) => {
                table.insert(tex_name, 0, 0);
                ids.push(None);
                textures.push(TextureInfo {
                    name: tex_name.clone(),
                    size: (0, 0),
                    uploaded: false,
                    problem: Some(why),
                });
            }
        }
    }

    Ok(LoadedScene {
        name: name.to_owned(),
        rat,
        table,
        ids,
        textures,
    })
}
