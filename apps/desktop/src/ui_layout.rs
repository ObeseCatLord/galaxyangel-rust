//! ADV 界面布局：把 `docs/11` §6 的**三层链路**一次装进 10 个窗口。
//!
//! ```text
//! ga_base.tbl  (TEX32 段)  ──ADV──▶ "dat\gadat000.pak+Adv.tbl"
//!                                         │
//! Adv.tbl / map.tbl (ADV 段) ──键──▶ 资源名（pawwin.t32 / Patwin.t32 …）
//!                                         │
//! PATH 前缀 + 资源名 ──▶ 容器里的 T32 ──▶ 头里的 posX/posY/W/H
//! ```
//!
//! # 为什么不自己读字节
//!
//! | 信息 | 谁解析 | 本模块怎么用 |
//! |---|---|---|
//! | 容器索引 / 分卷 / Z0 | `fmt-hub` | 只调 [`HubArchive`] |
//! | 文件名 → hash | `nametable` | 只调 [`nametable::filehash`] |
//! | IIDX 表（键 → 资源名） | `fmt-tbl` | 只调 [`Iidx::parse`] / [`Iidx::get_str`] |
//! | T32 头（矩形）与像素 | `fmt-image` | 只读 [`fmt_image::Header`] / [`Surface`] |
//!
//! 所以本文件里**没有一处** `data[0x0C..]`，也没有 deflate 代码。
//!
//! # 键的出处（`docs/11` §4.2 / §5）
//!
//! `Adv.tbl` 只有 12 个 named 键，**`TIME_WIN` 与 `SEMICOLON` 不在里面**，
//! 它们在 `map.tbl` 的 `ADV` 段。所以第二层要同时查两张表：
//! 先 `Adv.tbl`，没有再退到 `map.tbl`。
//!
//! [`Surface`]: fmt_image::Surface

use std::path::{Path, PathBuf};

use fmt_hub::HubArchive;
use fmt_tbl::Iidx;
use rt_gfx::{Renderer, TextureId};

use crate::assets::{self, LoadError, LoadedTexture};

// ---------------------------------------------------------------------------
// 常量：窗口清单、期望矩形、绘制层次
// ---------------------------------------------------------------------------

/// 表容器：`ga_base.tbl` / `Adv.tbl` / `map.tbl` 都在 `gadat000`（`docs/11` §3）。
const TABLE_PAK: u32 = 0;

/// 找表时允许扫的容器（换语言版/换盘时表可能挪窝）。
const TABLE_PAKS: [u32; 3] = [0, 1, 2];

/// 表文件名（小写；容器 hash 大小写不敏感）。
const BASE_TABLE: &str = "ga_base.tbl";
/// `TIME_WIN` / `SEMICOLON` 的第二来源。
const MAP_TABLE: &str = "map.tbl";

/// 要加载的 10 个窗口键。顺序即 headless 报告的顺序。
pub const WINDOW_KEYS: [&str; 10] = [
    "TALK_WIN",
    "FACE_WIN",
    "TIME_WIN",
    "PLACE_WIN",
    "ITEM_WIN",
    "BS_WIN",
    "SEL_WIN1",
    "SEL_WIN2",
    "TELOP_WIN",
    "SEMICOLON",
];

/// `docs/11` §6.2 的**实测矩形**（`pos_x, pos_y, width, height`），用作断言。
///
/// 这 10 行不是猜的：`docs/11` §6.3 用 IDA 里硬编码的文字锚点
/// （正文 `x=144,y=384`）与 T32 头里的矩形互相验证过。
pub const EXPECTED_RECTS: [(&str, i32, i32, u32, u32); 10] = [
    ("TALK_WIN", 122, 341, 504, 134),
    ("FACE_WIN", 15, 341, 108, 124),
    ("TIME_WIN", 3, 31, 134, 52),
    ("PLACE_WIN", 12, 5, 236, 43),
    ("ITEM_WIN", 211, 91, 217, 216),
    ("BS_WIN", 61, 7, 523, 454),
    ("SEL_WIN1", 117, 144, 406, 116),
    ("SEL_WIN2", 117, 119, 406, 166),
    ("TELOP_WIN", 61, 79, 519, 329),
    ("SEMICOLON", 84, 63, 3, 11),
];

/// 从后往前的绘制层次（`docs/16` §2 给定的兜底顺序）。
///
/// # 为什么最终用它、而不是 `Header.priority`
///
/// 实测的 `priority` 只有 5 档，且**把它们叠在一起时会互相完全遮挡**：
///
/// | priority | 窗口 | 尺寸 |
/// |---|---|---|
/// | 4352 | `ITEM_WIN` / `FACE_WIN` | 217×216 / 108×124 |
/// | 4368 | `TALK_WIN` / `PLACE_WIN` / `SEL_WIN1` / `SEL_WIN2` | 最大 504×134 |
/// | 4384 | `TIME_WIN` | 134×52 |
/// | 4385 | `SEMICOLON` | 3×11 |
/// | **6400** | **`BS_WIN` / `TELOP_WIN`** | **523×454 / 519×329** |
///
/// 按 priority 升序画（数值大 = 后画 = 在上），6400 的两个**模态大窗**会压在最前面，
/// 把另外 8 个窗口全盖住 —— 那正是任务书说的「遮挡严重」。
/// 而且从语义上讲 `BS_WIN`（回想）/ `TELOP_WIN`（字幕）在原作里是**独占的模态层**，
/// 本来就不会和 `TALK_WIN` 同屏，priority 高是为了盖住**别的**模态，不是为了盖住正文框。
///
/// 所以这里采用任务书给的兜底顺序：`BS_WIN` 垫底、`SEMICOLON` 压顶，
/// 目的是「10 个窗口一屏之内都能看到」这个**验证**需求。
/// 真实的模态切换留给后续状态机（那时一次只显示 1 组窗口，顺序问题自然消失）。
/// [`priority_order`] 保留了按 priority 算出来的顺序，供对照。
pub const DRAW_ORDER: [&str; 10] = [
    "BS_WIN",
    "TELOP_WIN",
    "ITEM_WIN",
    "FACE_WIN",
    "TALK_WIN",
    "TIME_WIN",
    "PLACE_WIN",
    "SEL_WIN2",
    "SEL_WIN1",
    "SEMICOLON",
];

/// 查某个键在 [`EXPECTED_RECTS`] 里的期望矩形。
pub fn expected_rect(key: &str) -> Option<(i32, i32, u32, u32)> {
    EXPECTED_RECTS
        .iter()
        .find(|(k, ..)| *k == key)
        .map(|&(_, x, y, w, h)| (x, y, w, h))
}

/// 该键在 [`DRAW_ORDER`] 里的层次下标（越小越靠后）。
fn layer_rank(key: &str) -> usize {
    DRAW_ORDER
        .iter()
        .position(|k| *k == key)
        .unwrap_or(usize::MAX)
}

/// 按 `Header.priority` 升序算出的绘制顺序（后 → 前），**仅供参考**。
///
/// 实测结果是 `BS_WIN` / `TELOP_WIN`（priority 6400）压在最后，
/// 会盖住其余 8 个窗口，见 [`DRAW_ORDER`] 的说明。
pub fn priority_order<'a, I>(keys: I) -> Vec<&'a str>
where
    I: IntoIterator<Item = (&'a str, u32)> + Clone,
{
    let mut v: Vec<(&str, u32, usize)> = keys
        .into_iter()
        .map(|(k, p)| (k, p, layer_rank(k)))
        .collect();
    // 同 priority 时用 DRAW_ORDER 兜底，保证结果稳定可复现
    v.sort_by_key(|&(_, p, r)| (p, r));
    v.into_iter().map(|(k, _, _)| k).collect()
}

// ---------------------------------------------------------------------------
// 错误
// ---------------------------------------------------------------------------

/// 布局加载错误。**只有第一层断了才算致命**；单个窗口缺资源会记进
/// [`UiLoadReport::missing`] 并跳过，不 panic。
#[derive(Debug)]
pub enum UiError {
    /// 连表容器 / `ga_base.tbl` 都读不到
    NoTable(String),
    /// IIDX 解析失败
    BadTable(String),
    /// 三层链路在某一层断了
    BrokenChain(String),
}

impl std::fmt::Display for UiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoTable(m) => write!(f, "读不到 UI 配置表：{m}"),
            Self::BadTable(m) => write!(f, "UI 配置表不是合法 IIDX：{m}"),
            Self::BrokenChain(m) => write!(f, "UI 链路中断：{m}"),
        }
    }
}

impl std::error::Error for UiError {}

// ---------------------------------------------------------------------------
// 第一、二层：IIDX 表 → 资源名
// ---------------------------------------------------------------------------

/// 一个窗口键解析出的资源位置（第三层之前的结果）。
#[derive(Debug, Clone)]
pub struct ResolvedWindow {
    /// 窗口键（`TALK_WIN` …）
    pub key: String,
    /// 这个键来自哪张表（`Adv.tbl` / `map.tbl`），仅用于报告
    pub table: &'static str,
    /// 容器号；`PATH` 缺失时为 `None`（届时退回扫描全部贴图容器）
    pub pak: Option<u32>,
    /// 资源名（`pawwin.t32`）
    pub file: String,
}

/// 一个窗口资源没读到。
#[derive(Debug, Clone)]
pub struct MissingWindow {
    /// 窗口键
    pub key: String,
    /// 人话原因
    pub reason: String,
}

/// 一个**已解码**的窗口：键 + 解码好的贴图（含 T32 头里的矩形）。
#[derive(Debug)]
pub struct WindowAsset {
    /// 窗口键
    pub key: String,
    /// 键来自哪张表
    pub table: &'static str,
    /// 贴图（`texture.header` 就是矩形，`texture.surface` 是像素）
    pub texture: LoadedTexture,
}

/// headless 报告：解出了哪些、缺了哪些。
#[derive(Debug)]
pub struct UiLoadReport {
    /// 成功解码的窗口（已按绘制顺序排好）
    pub windows: Vec<WindowAsset>,
    /// 被跳过的窗口
    pub missing: Vec<MissingWindow>,
}

impl UiLoadReport {
    /// 矩形与 `docs/11` §6.2 吻合的窗口数。
    pub fn matched(&self) -> usize {
        self.windows
            .iter()
            .filter(|w| {
                expected_rect(&w.key)
                    == Some((
                        w.texture.header.pos_x,
                        w.texture.header.pos_y,
                        w.texture.header.width,
                        w.texture.header.height,
                    ))
            })
            .count()
    }
}

/// 从容器里按文件名取一条载荷。
fn read_named(arch: &HubArchive, name: &str) -> Option<Vec<u8>> {
    let hash = nametable::filehash(name);
    let entry = arch.find_by_hash(hash)?;
    arch.read_all(entry).ok()
}

/// 先查给定容器，再扫 [`TABLE_PAKS`]。
fn read_named_any(dir: &Path, tables: &HubArchive, name: &str) -> Option<Vec<u8>> {
    if let Some(bytes) = read_named(tables, name) {
        return Some(bytes);
    }
    for pak in TABLE_PAKS {
        if pak == tables.id() {
            continue;
        }
        if let Ok(arch) = HubArchive::open(dir, pak) {
            if let Some(bytes) = read_named(&arch, name) {
                return Some(bytes);
            }
        }
    }
    None
}

/// 从 `dat\gadat032.pak+pawwin.t32` 里拆出 `(32, "pawwin.t32")`。
///
/// 只认 `.pak+` 这个分隔符（IIDX 的值格式见 `docs/11` §3.2）；
/// `PATH` 前缀单独给时（`dat\gadat032.pak+`）文件名部分是空串，返回 `None`。
pub fn split_pak_path(value: &str) -> Option<(u32, &str)> {
    let (head, file) = value.split_once(".pak+")?;
    if file.is_empty() {
        return None;
    }
    // head 形如 `dat\gadat032`：从尾部倒着收数字
    let mut digits: Vec<char> = head
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.reverse();
    let pak = digits.iter().collect::<String>().parse().ok()?;
    Some((pak, file))
}

/// 三层链路的第一、二层：读 3 张 IIDX 表，解析出每个窗口键对应的资源。
///
/// `tables` 是打开好的表容器（惯例是 `gadat000`），`dir` 用来按 `PATH` 打开贴图容器。
fn resolve_in(dir: &Path, tables: &HubArchive) -> Result<Vec<ResolvedWindow>, UiError> {
    // ---- 第一层：ga_base.tbl 的 TEX32.ADV → "dat\...pak+Adv.tbl" ----
    let base_raw = read_named_any(dir, tables, BASE_TABLE).ok_or_else(|| {
        UiError::NoTable(format!(
            "{} 的任何容器里都找不到 {BASE_TABLE}（目录 {}）",
            "gadat000/001/002",
            dir.display()
        ))
    })?;
    let base =
        Iidx::parse(&base_raw).map_err(|e| UiError::BadTable(format!("{BASE_TABLE}: {e}")))?;
    let adv_ptr = base.get_str("TEX32", "ADV").ok_or_else(|| {
        UiError::BrokenChain(format!("{BASE_TABLE} 里没有 TEX32.ADV（段或键缺失）"))
    })?;

    // ---- 第二层 a：Adv.tbl 的 ADV 段 ----
    let (adv_pak, adv_file) = split_pak_path(&adv_ptr).ok_or_else(|| {
        UiError::BrokenChain(format!(
            "TEX32.ADV = {adv_ptr:?} 不是 `dat\\xxx.pak+yyy.tbl` 形式"
        ))
    })?;
    let adv_raw = {
        let arch = HubArchive::open(dir, adv_pak)
            .map_err(|e| UiError::NoTable(format!("打开 gadat{adv_pak:03}.pak 失败: {e}")))?;
        read_named(&arch, adv_file).ok_or_else(|| {
            UiError::BrokenChain(format!(
                "gadat{adv_pak:03}.pak 里没有 {adv_file}（TEX32.ADV 指向它）"
            ))
        })?
    };
    let adv = Iidx::parse(&adv_raw).map_err(|e| UiError::BadTable(format!("{adv_file}: {e}")))?;
    // Adv.tbl 的 PATH 前缀（`dat\gadat032.pak+`），其后的值都接在它后面
    let adv_prefix = adv.get_str("ADV", "PATH").unwrap_or_default();

    // ---- 第二层 b：map.tbl，`TIME_WIN` / `SEMICOLON` 只在这里 ----
    // 这张表读不到不算致命：其余 8 个窗口仍然可用。
    let map_raw = read_named_any(dir, tables, MAP_TABLE);
    let map = map_raw.as_ref().and_then(|raw| Iidx::parse(raw).ok());
    let map_prefix = map
        .as_ref()
        .and_then(|t| t.get_str("ADV", "PATH"))
        .unwrap_or_default();

    let mut out = Vec::with_capacity(WINDOW_KEYS.len());
    for key in WINDOW_KEYS {
        // 先 Adv.tbl（12 个 named 键的正式出处）
        let hit = adv
            .get_str("ADV", key)
            .map(|name| ("Adv.tbl", adv_prefix.as_str(), name))
            // 再退 map.tbl 的 ADV 段（TIME_WIN / SEMICOLON）
            .or_else(|| {
                map.as_ref()?
                    .get_str("ADV", key)
                    .map(|name| ("map.tbl", map_prefix.as_str(), name))
            });

        let Some((table, prefix, name)) = hit else {
            out.push(ResolvedWindow {
                key: key.to_owned(),
                table: "（无）",
                pak: None,
                file: String::new(),
            });
            continue;
        };

        // PATH 前缀 + 资源名 → 容器号。前缀缺失时保持 None，改由扫描兜底。
        let full = format!("{prefix}{name}");
        let (pak, file) = match split_pak_path(&full) {
            Some((pak, file)) => (Some(pak), file.to_owned()),
            None => (None, name),
        };
        out.push(ResolvedWindow {
            key: key.to_owned(),
            table,
            pak,
            file,
        });
    }

    Ok(out)
}

/// 打开表容器并解析第一、二层（**不解像素**，很便宜）。
///
/// 用于开窗前预检：链路断了要立刻报出来，而不是等 GPU 起来才发现。
pub fn resolve_chain(dir: &Path) -> Result<Vec<ResolvedWindow>, UiError> {
    let tables = HubArchive::open(dir, TABLE_PAK)
        .map_err(|e| UiError::NoTable(format!("打开 gadat{TABLE_PAK:03}.pak 失败: {e}")))?;
    resolve_in(dir, &tables)
}

// ---------------------------------------------------------------------------
// 第三层：资源 → T32 头里的矩形
// ---------------------------------------------------------------------------

/// 按 `PATH` 指定的容器读资源；读不到就退回扫描全部贴图容器。
///
/// 退一步的理由：`Adv.tbl` 写 `pawwin.t32`、`map.tbl` 写 `Pawwin.t32`，
/// 大小写不影响 hash；但换色深/换语言版时文件名可能整套变，扫描更稳。
fn load_resource(dir: &Path, pak: Option<u32>, file: &str) -> Result<LoadedTexture, LoadError> {
    match pak {
        Some(p) => assets::load_texture_from_pak(dir, p, file)
            .or_else(|_| assets::load_texture_from(dir, file)),
        None => assets::load_texture_from(dir, file),
    }
}

/// 绘制顺序策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawOrder {
    /// 按 `docs/16` §2 的固定层次（`BS_WIN` 垫底、`SEMICOLON` 压顶）。
    ///
    /// 默认用这个：10 个窗口一屏可见，才验证得了布局。理由见 [`DRAW_ORDER`]。
    #[default]
    Layered,
    /// 按 T32 头里的 `priority` 升序（**会互相遮挡**，仅用于对照实测）。
    Priority,
}

/// 把已解析的清单逐个解码（第三层）。
fn decode_resolved(dir: &Path, resolved: Vec<ResolvedWindow>, order: DrawOrder) -> UiLoadReport {
    let mut windows = Vec::with_capacity(resolved.len());
    let mut missing = Vec::new();

    for r in resolved {
        if r.file.is_empty() {
            missing.push(MissingWindow {
                key: r.key,
                reason: "Adv.tbl 与 map.tbl 的 ADV 段里都没有这个键".to_string(),
            });
            continue;
        }
        match load_resource(dir, r.pak, &r.file) {
            Ok(texture) => windows.push(WindowAsset {
                key: r.key,
                table: r.table,
                texture,
            }),
            Err(e) => missing.push(MissingWindow {
                key: r.key,
                reason: format!("{}（{} → {}）", e, r.table, r.file),
            }),
        }
    }

    // 排序只做一次；绘制是每帧的。
    match order {
        // 默认：按固定层次（理由见 [`DRAW_ORDER`]）
        DrawOrder::Layered => windows.sort_by_key(|w| layer_rank(&w.key)),
        // 对照用：按 priority，同值再按 layer_rank 保证稳定
        DrawOrder::Priority => {
            windows.sort_by_key(|w| (w.texture.header.priority, layer_rank(&w.key)))
        }
    }

    UiLoadReport { windows, missing }
}

/// 完整加载：三层链路 + 像素解码，**不碰 GPU**。
///
/// 找不到的窗口记进 [`UiLoadReport::missing`] 后跳过；只有第一层/第二层
/// 断了才返回 `Err`。默认按 [`DrawOrder::Layered`] 排序。
pub fn decode_windows(dir: &Path) -> Result<UiLoadReport, UiError> {
    decode_windows_ordered(dir, DrawOrder::Layered)
}

/// 同 [`decode_windows`]，但可指定绘制顺序策略。
pub fn decode_windows_ordered(dir: &Path, order: DrawOrder) -> Result<UiLoadReport, UiError> {
    let tables = HubArchive::open(dir, TABLE_PAK)
        .map_err(|e| UiError::NoTable(format!("打开 gadat{TABLE_PAK:03}.pak 失败: {e}")))?;
    let resolved = resolve_in(dir, &tables)?;
    Ok(decode_resolved(dir, resolved, order))
}

// ---------------------------------------------------------------------------
// 布局
// ---------------------------------------------------------------------------

/// 屏幕上的一个 ADV 窗口。
pub struct UiWindow {
    /// 窗口键（`TALK_WIN` …）
    pub key: String,
    /// 已上传到 GPU 的贴图句柄
    pub texture: TextureId,
    /// T32 头里的矩形：`pos_x / pos_y / width / height`
    pub rect: fmt_image::Header,
    /// 是否参与绘制
    pub visible: bool,
    /// 只显示贴图内的一块 `(src_x, src_y, src_w, src_h)`（贴图像素坐标）。
    ///
    /// `None` = 显示整张。用于"一张 T32 里有多个逻辑部件"的情况，
    /// 例如 `BS_WIN` 的右上角 `PREVIOUS MESSAGE` 标题
    /// （见 `docs/22-UI分层细化.md` 与 [`crate::adv_text::BS_WIN_TITLE_RECT`]）。
    pub clip: Option<(u32, u32, u32, u32)>,
}

impl UiWindow {
    /// 该窗口的屏幕占用 `(x0, y0, x1, y1)`。
    pub fn bounds(&self) -> (i32, i32, i32, i32) {
        (
            self.rect.pos_x,
            self.rect.pos_y,
            self.rect.pos_x + self.rect.width as i32,
            self.rect.pos_y + self.rect.height as i32,
        )
    }

    /// 矩形是否完整落在 `width × height` 的画面内。
    pub fn fits_screen(&self, width: u32, height: u32) -> bool {
        let (x0, y0, x1, y1) = self.bounds();
        x0 >= 0 && y0 >= 0 && x1 <= width as i32 && y1 <= height as i32
    }
}

impl std::fmt::Debug for UiWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UiWindow")
            .field("key", &self.key)
            .field("texture", &self.texture)
            .field(
                "rect",
                &(
                    self.rect.pos_x,
                    self.rect.pos_y,
                    self.rect.width,
                    self.rect.height,
                ),
            )
            .field("priority", &self.rect.priority)
            .field("visible", &self.visible)
            .finish()
    }
}

/// 全部 ADV 窗口 + 它们的绘制顺序。
pub struct UiLayout {
    /// 按绘制顺序（后 → 前）排好的窗口
    pub windows: Vec<UiWindow>,
    /// 没加载上的窗口（键 + 原因）
    pub missing: Vec<MissingWindow>,
}

impl UiLayout {
    /// 一次性加载：解码 + 上传，返回可直接 [`draw`](Self::draw) 的布局。
    ///
    /// `arch` 用作**表容器**（`ga_base.tbl` / `Adv.tbl` / `map.tbl` 都在
    /// `gadat000`，也就是 [`HubArchive::open`] 的 `id = 0`）；贴图容器由
    /// 表里的 `PATH` 前缀决定，本函数自己打开。
    ///
    /// 这是给「自己驱动帧循环」的调用方用的入口。用 [`rt_gfx::App`] 时帧循环
    /// 在它手里、只能拿一次绘制列表，那条路走 [`from_report`](Self::from_report)
    /// + [`sprites`](Self::sprites)。
    #[allow(dead_code, reason = "留给 M3 之后的整合管线（lead 自建帧循环时用）")]
    pub fn load(arch: &HubArchive, renderer: &mut Renderer) -> Result<Self, UiError> {
        let dir = arch
            .pak_path()
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let resolved = resolve_in(&dir, arch)?;
        let report = decode_resolved(&dir, resolved, DrawOrder::default());
        Ok(Self::from_report(report, renderer))
    }

    /// 已解码的窗口 → GPU 句柄。GPU 侧只做 `upload`，不做任何解析。
    pub fn from_report(report: UiLoadReport, renderer: &mut Renderer) -> Self {
        let mut windows = Vec::with_capacity(report.windows.len());
        for asset in report.windows {
            // header 是 Copy，先取出来再借 surface
            let rect = asset.texture.header;
            let texture = renderer.upload(&asset.texture.surface);
            windows.push(UiWindow {
                key: asset.key,
                texture,
                rect,
                visible: true,
                clip: None,
            });
        }
        Self {
            windows,
            missing: report.missing,
        }
    }

    /// 按绘制顺序把可见窗口画一遍。
    ///
    /// 位置与尺寸**直接取 T32 头**（`docs/14` §3）：UI 层不重解、不猜、不缩放。
    #[allow(dead_code, reason = "同 `load`：需要自建帧循环才能每帧调用")]
    pub fn draw(&self, renderer: &mut Renderer) {
        for w in self.windows.iter().filter(|w| w.visible) {
            renderer.draw(w.texture, w.rect.pos_x as f32, w.rect.pos_y as f32);
        }
    }

    /// 按绘制顺序生成 sprite 列表（给只能拿一次列表的 [`rt_gfx::App`] 用）。
    pub fn sprites(&self) -> Vec<rt_gfx::SpriteDraw> {
        self.windows
            .iter()
            .filter(|w| w.visible)
            .map(|w| {
                let (dx, dy) = (w.rect.pos_x as f32, w.rect.pos_y as f32);
                // 有裁剪就只画贴图内的一块，但**绘制区域也相应缩小**，
                // 位置按裁剪块在原窗口内的偏移平移。
                // 例如 `BS_WIN` 只显示 `PREVIOUS MESSAGE`：
                //   clip = (390, 0, 133, 15)  →  画在 (61+390, 7+0)，尺寸 133×15。
                // 见 `docs/22-UI分层细化.md`。
                match w.clip {
                    Some((sx, sy, sw, sh)) => rt_gfx::SpriteDraw::clipped(
                        w.texture,
                        dx + sx as f32,
                        dy + sy as f32,
                        (sw, sh),
                        (sx, sy, sw, sh),
                        (w.rect.width, w.rect.height),
                    ),
                    None => rt_gfx::SpriteDraw::new(w.texture, dx, dy),
                }
            })
            .collect()
    }

    /// 把某个窗口裁剪成只显示贴图内的一块（源码游戏像素坐标）。
    ///
    /// `None` 恢复整窗显示。键不存在时返回 `false`（不 panic）。
    pub fn set_clip(&mut self, key: &str, clip: Option<(u32, u32, u32, u32)>) -> bool {
        match self.windows.iter_mut().find(|w| w.key == key) {
            Some(w) => {
                w.clip = clip;
                true
            }
            None => false,
        }
    }

    /// 显示 / 隐藏一个窗口。键不存在时返回 `false`（不 panic）。
    pub fn set_visible(&mut self, key: &str, visible: bool) -> bool {
        match self.windows.iter_mut().find(|w| w.key == key) {
            Some(w) => {
                w.visible = visible;
                true
            }
            None => false,
        }
    }

    /// 按键取窗口。
    #[allow(dead_code, reason = "查询接口，测试与后续整合用")]
    pub fn get(&self, key: &str) -> Option<&UiWindow> {
        self.windows.iter().find(|w| w.key == key)
    }

    /// 当前可见的窗口数。
    #[allow(dead_code, reason = "查询接口，测试与后续整合用")]
    pub fn visible_count(&self) -> usize {
        self.windows.iter().filter(|w| w.visible).count()
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// 资源目录在就用，不在就跳过（与 fmt-hub / fmt-image 的既有约定一致）。
    fn report() -> Option<UiLoadReport> {
        let dir = fmt_hub::data_dir();
        if !dir.join("gadat000.pak").is_file() && !dir.join("gadat032.pak").is_file() {
            return None;
        }
        Some(decode_windows(&dir).expect("三层链路应当走得通"))
    }

    /// 同 [`report`]，但换成另一种绘制顺序。
    fn report_ordered(order: DrawOrder) -> Option<UiLoadReport> {
        let dir = fmt_hub::data_dir();
        if !dir.join("gadat000.pak").is_file() && !dir.join("gadat032.pak").is_file() {
            return None;
        }
        Some(decode_windows_ordered(&dir, order).expect("三层链路应当走得通"))
    }

    /// `set_clip` 改变的是「画贴图哪一块」和「画多大」，**不是**窗口位置。
    ///
    /// 这是修 `PREVIOUS MESSAGE` 时的真实 bug：第一版把绘制位置也移到了裁剪处，
    /// 结果在屏幕右边画出一大块青色噪声。这个测试钉住正确语义。
    #[test]
    fn clip_moves_within_window_not_across_screen() {
        let Some(r) = report() else { return };
        let mut layout = layout_without_gpu(r);
        let Some(w) = layout.windows.iter().find(|w| w.key == "BS_WIN") else {
            return;
        };
        let (wx, wy) = (w.rect.pos_x as f32, w.rect.pos_y as f32);

        // 无裁剪：画在窗口原点，尺寸默认 None（用贴图自身）
        let s = layout.sprites();
        let bs = s.iter().find(|s| s.uv == [0.0, 0.0, 1.0, 1.0]);
        assert!(bs.is_some(), "应有整张绘制的 sprite");
        assert_eq!(bs.unwrap().size, None, "无裁剪时不应指定尺寸");

        // 有裁剪：位置 = 窗口原点 + 裁剪原点，尺寸 = 裁剪宽高
        assert!(layout.set_clip("BS_WIN", Some((390, 0, 133, 15))));
        let s = layout.sprites();
        let bs = s
            .iter()
            .find(|s| s.size == Some((133.0, 15.0)))
            .expect("应有裁剪后的 sprite");
        assert_eq!(bs.x, wx + 390.0, "x 应相对窗口原点偏移");
        assert_eq!(bs.y, wy, "y 偏移为 0");
        // UV 必须是右侧那块
        assert!(bs.uv[0] > 0.7, "u0 应该在贴图右侧，实际 {}", bs.uv[0]);
        assert!((bs.uv[2] - 1.0).abs() < 1e-6, "u1 应到右边缘");
    }

    /// 裁剪回 None 后恢复整张。
    #[test]
    fn clip_can_be_cleared() {
        let Some(r) = report() else { return };
        let mut layout = layout_without_gpu(r);
        assert!(layout.set_clip("BS_WIN", Some((390, 0, 133, 15))));
        assert!(layout.set_clip("BS_WIN", None));
        let s = layout.sprites();
        assert!(
            s.iter()
                .any(|s| s.uv == [0.0, 0.0, 1.0, 1.0] && s.size.is_none()),
            "清空裁剪后应恢复整张绘制"
        );
    }

    /// 验收：10 个窗口全部解出，且矩形与 `docs/11` §6.2 的实测值一致。
    #[test]
    fn all_ten_windows_match_documented_rects() {
        let Some(r) = report() else { return };

        // 缺资源要记录而不是 panic，所以这里先看数量
        assert!(
            r.windows.len() >= 8,
            "至少要解出 8 个窗口，实际 {}；缺的：{:?}",
            r.windows.len(),
            r.missing
        );
        assert!(r.missing.is_empty(), "不该有窗口缺失：{:?}", r.missing);

        for w in &r.windows {
            let h = w.texture.header;
            let want = expected_rect(&w.key).unwrap_or_else(|| panic!("{} 不在期望表里", w.key));
            assert_eq!(
                (h.pos_x, h.pos_y, h.width, h.height),
                want,
                "{} → {}（{}）的矩形与 docs/11 §6.2 不符",
                w.key,
                w.texture.name,
                w.table
            );
            // 画布与头部必须自洽，否则画出来尺寸会错
            assert_eq!(w.texture.surface.width, h.width, "{} 画布宽", w.key);
            assert_eq!(w.texture.surface.height, h.height, "{} 画布高", w.key);
        }

        assert_eq!(r.matched(), r.windows.len(), "吻合数应等于窗口数");
    }

    /// 至少 8 个吻合——任务书要求的硬下限，单独一条便于定位。
    #[test]
    fn at_least_eight_rects_match() {
        let Some(r) = report() else { return };
        assert!(
            r.matched() >= 8,
            "吻合的窗口只有 {}/10：{:?}",
            r.matched(),
            r.windows
                .iter()
                .map(|w| (
                    w.key.as_str(),
                    w.texture.header.pos_x,
                    w.texture.header.pos_y
                ))
                .collect::<Vec<_>>()
        );
    }

    /// `TIME_WIN` / `SEMICOLON` 必须来自 `map.tbl`，不在 `Adv.tbl` 里（docs/11 §4.2）。
    #[test]
    fn time_win_and_semicolon_come_from_map_tbl() {
        let Some(r) = report() else { return };
        for key in ["TIME_WIN", "SEMICOLON"] {
            let w = r
                .windows
                .iter()
                .find(|w| w.key == key)
                .unwrap_or_else(|| panic!("{key} 没解出来"));
            assert_eq!(w.table, "map.tbl", "{key} 应当来自 map.tbl");
        }
        // 其余 8 个都在 Adv.tbl 的 ADV 段
        for key in WINDOW_KEYS {
            if key == "TIME_WIN" || key == "SEMICOLON" {
                continue;
            }
            let w = r.windows.iter().find(|w| w.key == key).unwrap();
            assert_eq!(w.table, "Adv.tbl", "{key} 应当来自 Adv.tbl");
        }
    }

    /// 绘制顺序：`BS_WIN` 垫底、`SEMICOLON` 压顶（任务书给的兜底顺序）。
    #[test]
    fn draw_order_puts_bs_win_at_back() {
        let Some(r) = report() else { return };
        let keys: Vec<&str> = r.windows.iter().map(|w| w.key.as_str()).collect();
        assert_eq!(keys, DRAW_ORDER, "绘制顺序应当与 DRAW_ORDER 完全一致");

        let bs = keys.iter().position(|k| *k == "BS_WIN").unwrap();
        let semi = keys.iter().position(|k| *k == "SEMICOLON").unwrap();
        assert_eq!(bs, 0, "BS_WIN 必须垫底：{keys:?}");
        assert_eq!(semi, keys.len() - 1, "SEMICOLON 必须压顶：{keys:?}");
    }

    /// 记录一个实测发现：**直接按 `Header.priority` 排序会把画面盖死**。
    ///
    /// `BS_WIN`(523×454) 与 `TELOP_WIN`(519×329) 的 priority 是 6400，
    /// 比其他窗口的 4352–4385 都大；升序绘制时它们最后画 → 压在最前面，
    /// 两者合起来几乎覆盖整个 640×480，其余 8 个窗口全被盖住。
    /// 这就是不直接用 priority 的原因（见 [`DRAW_ORDER`]）。
    ///
    /// 如果哪天这个断言失败了，说明资源换了版本，应当重新评估绘制策略。
    #[test]
    fn raw_priority_order_would_bury_the_ui() {
        let Some(layered) = report() else { return };
        let Some(by_prio) = report_ordered(DrawOrder::Priority) else {
            return;
        };

        let layered_keys: Vec<&str> = layered.windows.iter().map(|w| w.key.as_str()).collect();
        let prio_keys: Vec<&str> = by_prio.windows.iter().map(|w| w.key.as_str()).collect();
        let n = prio_keys.len();

        // 两种策略必须真的不同 —— 否则 DRAW_ORDER 就是多余的
        assert_ne!(
            layered_keys, prio_keys,
            "两种排序结果一致，说明 priority 可以直接用，DRAW_ORDER 该删掉"
        );

        // priority 顺序里，最后画（压最上面）的两个就是那两块大窗
        let top2 = &prio_keys[n - 2..];
        assert!(
            top2.contains(&"BS_WIN") && top2.contains(&"TELOP_WIN"),
            "按 priority 排序最后画的应当是 BS_WIN/TELOP_WIN，实际 {top2:?}"
        );

        // priority 顺序单调不减
        for pair in by_prio.windows.windows(2) {
            assert!(
                pair[0].texture.header.priority <= pair[1].texture.header.priority,
                "Priority 顺序没有单调不减：{:?} > {:?}",
                (pair[0].key.as_str(), pair[0].texture.header.priority),
                (pair[1].key.as_str(), pair[1].texture.header.priority)
            );
        }

        // 而它们确实面积巨大
        let bs = by_prio.windows.iter().find(|w| w.key == "BS_WIN").unwrap();
        let telop = by_prio
            .windows
            .iter()
            .find(|w| w.key == "TELOP_WIN")
            .unwrap();
        assert!(
            bs.texture.header.width * bs.texture.header.height > 200_000,
            "BS_WIN 应当是一块大窗"
        );
        assert!(
            telop.texture.header.width * telop.texture.header.height > 150_000,
            "TELOP_WIN 应当是一块大窗"
        );

        // 采用 Layered 时 BS_WIN 在第一（垫底）；priority 时它掉到最后两个（压顶）。
        // 注意两块大窗的 priority 都是 6400，所以谁在最上面由同值兜底顺序决定，
        // 不能断言「BS_WIN 一定最后」——这里只断言「两者都在最后两个」。
        assert_eq!(layered_keys[0], "BS_WIN", "Layered 顺序里 BS_WIN 应当垫底");
        assert!(
            top2.contains(&"BS_WIN"),
            "Priority 顺序里 BS_WIN 反而压顶 —— 这就是遮挡的根源，实际 {top2:?}"
        );
    }

    /// 全量量出「谁完全包住谁」，并把结果**钉死成表**。
    ///
    /// 实测（10 个窗口两两比对，共 10 对完全包含）分三类：
    ///
    /// | 覆盖者 | 被覆盖 | 面积比 | 性质 |
    /// |---|---|---:|---|
    /// | `TIME_WIN` | `SEMICOLON` | 0.005 | **设计如此**：冒号本来就画在时间窗上 |
    /// | `SEL_WIN2` | `SEL_WIN1` | 0.70 | **互斥**：同一个选项框的两种样式（docs/11 §8.3） |
    /// | `BS_WIN` | `ITEM_WIN` / `SEL_WIN1` / `SEL_WIN2` / `TELOP_WIN` / `SEMICOLON` | 0.20–0.72 | **模态盖死** |
    /// | `TELOP_WIN` | `ITEM_WIN` / `SEL_WIN1` / `SEL_WIN2` | 0.27–0.39 | **模态盖死** |
    ///
    /// 这张表是「为什么不直接按 priority 画」的完整依据：
    /// `BS_WIN` / `TELOP_WIN` 各自都能盖掉半屏以上的窗口，它们的 priority 又最大，
    /// 升序绘制就会把 8 个窗口全埋掉。
    ///
    /// 注意 `BS_WIN` **没有**完全盖住 `TALK_WIN`：前者 x 到 584，后者 x 到 626，
    /// 正文框右下角会露出来（y 到 475 vs 461 也是）。这也是实测结论。
    #[test]
    fn containment_table_is_pinned() {
        let Some(r) = report() else { return };

        let covers = |outer: &WindowAsset, inner: &WindowAsset| -> bool {
            let (ox0, oy0) = (outer.texture.header.pos_x, outer.texture.header.pos_y);
            let ox1 = ox0 + outer.texture.header.width as i32;
            let oy1 = oy0 + outer.texture.header.height as i32;
            let (ix0, iy0) = (inner.texture.header.pos_x, inner.texture.header.pos_y);
            let ix1 = ix0 + inner.texture.header.width as i32;
            let iy1 = iy0 + inner.texture.header.height as i32;
            ox0 <= ix0 && oy0 <= iy0 && ox1 >= ix1 && oy1 >= iy1
        };

        let mut got: Vec<(&str, &str)> = Vec::new();
        for outer in &r.windows {
            for inner in &r.windows {
                if outer.key != inner.key && covers(outer, inner) {
                    got.push((outer.key.as_str(), inner.key.as_str()));
                }
            }
        }
        got.sort_unstable();

        let want: Vec<(&str, &str)> = vec![
            // 设计如此：小部件落在容器里
            ("TIME_WIN", "SEMICOLON"),
            // 互斥：同一个选项框的样式 1 / 样式 2
            ("SEL_WIN2", "SEL_WIN1"),
            // 模态：三块大窗
            ("BS_WIN", "ITEM_WIN"),
            ("BS_WIN", "SEL_WIN1"),
            ("BS_WIN", "SEL_WIN2"),
            ("BS_WIN", "SEMICOLON"),
            ("BS_WIN", "TELOP_WIN"),
            ("TELOP_WIN", "ITEM_WIN"),
            ("TELOP_WIN", "SEL_WIN1"),
            ("TELOP_WIN", "SEL_WIN2"),
        ];
        let mut want = want;
        want.sort_unstable();

        assert_eq!(got, want, "完全包含关系与实测表不符");

        // 关键反例：BS_WIN 盖不住 TALK_WIN（正文框右下角露在回想窗外）
        assert!(
            !got.contains(&("BS_WIN", "TALK_WIN")),
            "BS_WIN 不该被算成完全盖住 TALK_WIN：前者 x→584/y→461，后者 x→626/y→475"
        );
        assert!(
            !got.contains(&("TELOP_WIN", "TALK_WIN")),
            "TELOP_WIN 不该完全盖住 TALK_WIN"
        );
    }

    /// 每个矩形都得落在 640×480 里，否则是位置读错了。
    #[test]
    fn every_rect_fits_the_screen() {
        let Some(r) = report() else { return };
        let layout = layout_without_gpu(r);
        for w in &layout.windows {
            let (x0, y0, x1, y1) = w.bounds();
            assert!(x0 >= 0 && y0 >= 0, "{} 位置为负：({x0},{y0})", w.key);
            assert!(
                w.fits_screen(rt_gfx::SCREEN_WIDTH, rt_gfx::SCREEN_HEIGHT),
                "{} 屏幕占用 x {x0}-{x1}, y {y0}-{y1} 超出 {}×{}",
                w.key,
                rt_gfx::SCREEN_WIDTH,
                rt_gfx::SCREEN_HEIGHT
            );
        }
    }

    /// 每个窗口都得真的画出东西（全透明 = 屏幕上什么都没有）。
    #[test]
    fn every_window_has_visible_pixels() {
        let Some(r) = report() else { return };
        for w in &r.windows {
            let stats = assets::AlphaStats::of(&w.texture.surface);
            assert!(
                stats.visible_percent() > 1.0,
                "{} 非透明像素只有 {:.2}%",
                w.key,
                stats.visible_percent()
            );
        }
    }

    /// `PATH` 解析：`docs/11` 里的两种写法都要认。
    #[test]
    fn split_pak_path_handles_real_values() {
        assert_eq!(
            split_pak_path("dat\\gadat032.pak+pawwin.t32"),
            Some((32, "pawwin.t32"))
        );
        // map.tbl 里是大小写混排的
        assert_eq!(
            split_pak_path("dat\\gadat032.pak+Patwin.t32"),
            Some((32, "Patwin.t32"))
        );
        // 大写的 Dat\（SLG 段就是这么写的）
        assert_eq!(
            split_pak_path("Dat\\gadat002.pak+SLGF_32.tbl"),
            Some((2, "SLGF_32.tbl"))
        );
        // 只是前缀、没有文件名
        assert_eq!(split_pak_path("dat\\gadat032.pak+"), None);
        // 不是容器路径
        assert_eq!(split_pak_path("save\\ga%02d.sav"), None);
    }

    /// `set_visible` / `visible_count` / `get`：不需要 GPU，用假句柄造布局。
    #[test]
    fn visibility_toggles_without_gpu() {
        let Some(r) = report() else { return };
        let mut layout = layout_without_gpu(r);
        let total = layout.windows.len();
        assert_eq!(layout.visible_count(), total, "默认全部可见");

        assert!(layout.set_visible("TALK_WIN", false), "TALK_WIN 应当存在");
        assert_eq!(layout.visible_count(), total - 1);
        assert!(!layout.get("TALK_WIN").unwrap().visible);

        // 不存在的键：返回 false，不 panic
        assert!(!layout.set_visible("NO_SUCH_WIN", false));

        assert!(layout.set_visible("TALK_WIN", true));
        assert_eq!(layout.visible_count(), total);
    }

    /// 测试用：把真实解出的窗口换成假 GPU 句柄，绕开无 GPU 环境。
    fn layout_without_gpu(report: UiLoadReport) -> UiLayout {
        UiLayout {
            windows: report
                .windows
                .into_iter()
                .map(|w| UiWindow {
                    key: w.key,
                    texture: TextureId(0),
                    rect: w.texture.header,
                    visible: true,
                    clip: None,
                })
                .collect(),
            missing: report.missing,
        }
    }
}
