//! 自绘鼠标指针：`SLGF_32.tbl:[Cursor]` → `gadat032.pak` 里的 **10 张指针图**。
//!
//! 规格唯一来源是 `docs/55-鼠标指针语义.md`（本文每条结论都标了它的小节号）。
//! 本模块只做三件事：**查表**、**状态机**、**算出该画哪张图、画在哪**。
//! 它不读容器（`Assets` 由调用方给）、不碰 GPU、不碰 winit。
//!
//! # 数据模型（`docs/55` §2.1 / §2.2）
//!
//! ```text
//! [Cursor] 段
//!   id=1        → 'Dat\gadat032.pak+'        ← 前缀（段级）
//!   id=10..=19  → 10 个文件名                ← 记录号 0..=9
//!
//! 记录号 = 组 * 2 + 态        （组 0..=4，态 0=base / 1=f）
//! ```
//!
//! ⚠ **本文件里没有出现任何指针图的文件名**。10 个名字一律在运行期
//! 通过 [`fmt_tbl::Iidx::get_by_id`] 从表里读出来（`docs/55` §2.1 的
//! `0x440894` 装载循环就是 `GetStrFromIdx(10 + i)`）。这条约束有
//! [`tests::the_module_never_mentions_a_concrete_cursor_file`] 兜着。
//!
//! # `f` 态是**悬停命中**，不是按下（`docs/55` §三，本模块最容易被改错的一条）
//!
//! 5 个模式更新函数里都是同一个结构：
//!
//! ```asm
//! call 0x434B30        ; 取「本帧鼠标处有没有可取对象」
//! test eax,eax
//! je   未命中分支      ; → push 4（base 图）
//! push 5               ; → f 图
//! ```
//!
//! **这 5 个函数里没有任何一处读鼠标按键状态。** 所以 [`CursorState::set_hover`]
//! 的入参语义是「本帧指针指着一个可交互目标」，**绝不要**把它接到按键上。
//!
//! # 热点 = `(0, 0)`（箭头尖端在图左上角）
//!
//! `IksApp.dll` (`0x620E4716..0x620E4739`) → `Iks2DGrp.dll!CD3DCursor::SetCursorPos`
//! (`0x62081310..0x62081392`) 直接把 `(pt.x, pt.y)` 传给 `CGTexObj::SetPos(pt.x, pt.y, 1)`，
//! 没有任何 `-16 / -24` 偏移。10 张图的 T32 头 `posX/posY` 全是 `0`，
//! 记录 0（`38×24`）与记录 1（`f` 态）指针贴图的箭头尖端像素都在 `(0, 0)`，
//! 因此 [`HOTSPOT`] 为 `(0, 0)`，base（24 高）与 f（27 高）共用同一热点。
//!
//! （此前 `docs/55` 误读的 `sub_434410` `0x4344DB add edx,0x18` / `0x4344E6 add eax,0x10`
//! 是 SLG 悬浮时将 5 行提示精灵摆在鼠标右下方避让光标的偏移，**不是光标热点**。）
//!
//! # 谁决定「用哪一组」：**ADV 这里是推断，不是逆向结论**
//!
//! `docs/55` §2.3/§2.4 确认的是：原版由 `[对象+0x578]` 的**模式号**经 18 项
//! 跳转表挑槽位对，有 `f` 态的模式只有 2/4/6/13/14（即记录 4..=9 这三对）；
//! 模式 11/15/17 用记录 0（默认箭头）。
//!
//! 我们的 ADV 没有那套 3D 场景的「命中目标」概念（`sub_434B00` 抄的是对象
//! 世界坐标），所以：
//!
//! * **默认用组 0**（记录 0，默认箭头）—— 依据是模式 11/15/17 用记录 0；
//! * **鼠标悬停在可交互区域上时切到该组的 `f` 图**。
//!
//! 第二条是**移植侧的推断**：原版**没有任何代码**在 ADV 里给记录 1
//! （组 0 的 `f` 图）设置过槽位 —— 那 7 个模式更新函数只 push 过 4/5/6/7/8/9。
//! 我们保留这个视觉反馈是因为它符合「`f` = 悬停命中」的语义（§三），
//! 但**它不等于原版 ADV 的实际表现**。要对齐实机时，改
//! [`CursorState::set_hover`] / [`CursorState::set_group`] 的调用点即可，
//! 本模块的查表与绘制路径不受影响。
//!
//! 「哪些区域算可交互」也**不是**逆向结论：调用方给什么矩形就是什么
//! （见 [`HotRect`]）。ADV 目前给的是 A 组按钮 + 选项框。
//!
//! # 层序：画在**所有东西之上**（`docs/55` §4.1）
//!
//! 原版 `CD3DFrame::RenderScene` 在 `EndScene` 之后、`Present` 之前单独画
//! 指针四边形，**绕开整个 GObj 优先级树**。我们这边 `rt-gfx` 是「后 push 的在
//! 上面」，所以调用方必须把指针精灵**最后** push（含淡入遮罩之后）。

use crate::assets_source::Assets;

/// 放 `[Cursor]` 段的那张表。
///
/// `ga_base.tbl` 的 `[SLG] FILES_32 = 'Dat\gadat002.pak+SLGF_32.tbl'`
/// （`docs/11-IIDX格式与UI配置.md` §5 的表）。**`SLGF_16.tbl` 是同一张表的
/// 16 位低色深变体**（`ccsr*` + `gadat042.pak`），本模块不碰它 ——
/// 与 `resource_index.rs` 丢掉整个 `TEX16` 段是同一条取舍。
pub const CURSOR_TABLE: &str = "SLGF_32.tbl";

/// 段名。机器码 `0x440860 OpenSection("Cursor")`（段名字串在 `0x4E331C`）。
pub const CURSOR_SECTION: &str = "Cursor";

/// 段前缀所在的下标（`id=1` → `'Dat\gadat032.pak+'`，`docs/55` §2.1）。
///
/// ⚠ **不是 0**。这段的 ordinal 下标是稀疏的：`1` 是前缀，`10..=19` 才是图。
pub const PREFIX_ID: u32 = 1;

/// 第一张指针图的下标（记录号 0 → `id=10`）。
///
/// 装载循环是 `GetStrFromIdx(10 + i)`、`i in 0..10`（`0x440894`–`0x4408B6`），
/// 所以记录号 `r` 的下标恰好是 `10 + r`。
pub const FIRST_ART_ID: u32 = 10;

/// 指针组数（每条 = 一套美术图形）。
pub const GROUP_COUNT: usize = 5;

/// 指针图总数 = 组数 × 2 态。
pub const ART_COUNT: usize = GROUP_COUNT * 2;

/// 热点 `(x, y)`，**相对指针图左上角**。
///
/// 机器码实证：`Iks2DGrp.dll!CD3DCursor::SetCursorPos`（`0x62081310..0x62081392`）
/// 直接将 `(pt.x, pt.y)` 传给 `CGTexObj::SetPos(pt.x, pt.y, 1)`，且指针贴图（记录 0 / 记录 1）
/// 的 T32 头 `pos=(0, 0)`、箭头尖端像素精确位于 `(0, 0)`。
/// （此前误读的 `sub_434410` `+16/+24` 是 SLG 悬浮提示精灵的右下避让偏移。）
pub const HOTSPOT: (i32, i32) = (0, 0);

// ---------------------------------------------------------------------------
// 表
// ---------------------------------------------------------------------------

/// `[Cursor]` 段的解析结果：前缀 + 10 个文件名 + 已读到的 T32 头。
///
/// # 为什么文件名和头分开存
///
/// 解析只需要表字节（[`CursorTable::parse`]），读头需要 [`Assets`]
/// （[`CursorTable::load`]）。分开以后，「表里写了什么」可以在没有容器时
/// 被单元测试直接钉住，而不是必须开一遍资源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CursorTable {
    /// 段级前缀（`'Dat\gadat032.pak+'`）。只用于诊断与路径自洽校验
    prefix: String,
    /// 记录号 `0..=9` → 表里给的文件名（贴图缓存的键）
    names: [Option<String>; ART_COUNT],
    /// 记录号 `0..=9` → T32 头。`None` = 该下标缺失或读不到
    headers: [Option<fmt_image::Header>; ART_COUNT],
}

impl CursorTable {
    /// 从 `SLGF_32.tbl` 的原始字节解析，并逐张读 T32 头。
    ///
    /// # 单张读不到**不整体失败**
    ///
    /// 缺一张图时其余 9 张仍然可用 —— 指针退化成别的图，也好过整个不画。
    /// 缺哪些由 [`Self::absent`] 回答，读不到的原因当场 `eprintln` 出来
    /// （不静默、不 panic：`docs/01` §4.1 第 4 条的降级要求）。
    ///
    /// **只有前缀缺失才返回 `Err`**：前缀是段级的，没有它一张图都定位不了。
    pub fn load(assets: &Assets, data: &[u8]) -> Result<Self, String> {
        let Names { prefix, items } = names_of(data)?;
        let mut headers = [None; ART_COUNT];
        for art in 0..ART_COUNT {
            let Some(name) = items[art].as_deref() else {
                eprintln!(
                    "  ⚠ {CURSOR_TABLE} 的 {CURSOR_SECTION} 段没有 id={}（记录号 {art}），该态将不画",
                    FIRST_ART_ID + art as u32
                );
                continue;
            };
            match read_header(assets, name) {
                Ok(header) => headers[art] = Some(header),
                Err(e) => {
                    eprintln!(
                        "  ⚠ 指针图 {prefix}{name} 读不到（该态将不画）：{e}"
                    );
                }
            }
        }
        Ok(Self {
            prefix,
            names: items,
            headers,
        })
    }

    /// 从资源层读 `SLGF_32.tbl` 再 [`Self::load`]。
    pub fn load_default(assets: &Assets) -> Result<Self, String> {
        let bytes = assets
            .read_path(CURSOR_TABLE)
            .map_err(|e| format!("读不到 {CURSOR_TABLE}：{e}"))?;
        Self::load(assets, &bytes)
    }

    /// 段前缀。测试与诊断用。
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// 某个记录号的 T32 头；缺失时 `None`。
    pub fn header(&self, art: usize) -> Option<&fmt_image::Header> {
        self.headers.get(art).and_then(Option::as_ref)
    }

    /// 某个记录号能不能画。
    #[allow(dead_code, reason = "测试与诊断用；运行期由 plan() 直接判 header")]
    pub fn has(&self, art: usize) -> bool {
        self.header(art).is_some()
    }

    /// 缺少的下标（表里有但读不到，或表里根本没写）。诊断用。
    #[allow(dead_code, reason = "诊断与测试用；启动日志只打 loaded_count()")]
    pub fn absent(&self) -> Vec<usize> {
        (0..ART_COUNT).filter(|&a| !self.has(a)).collect()
    }

    /// 成功载入的图数（实测 10）。
    pub fn loaded_count(&self) -> usize {
        self.headers.iter().filter(|h| h.is_some()).count()
    }

    /// 一张都没载入。
    ///
    /// 与 [`Self::loaded_count`] 配对（clippy 的 `len_without_is_empty`）。
    pub fn is_empty(&self) -> bool {
        self.loaded_count() == 0
    }
}

/// 顶层入口：读表 + 读头。**任何失败都降级成 `None`，绝不 panic。**
///
/// 与 `bg::load_table` / `face::load_table` 同一套降级策略：读不到就说一声，
/// 画面退回「没有自绘指针」（旧行为），不连累台词与背景。
pub fn load_table(assets: &Assets) -> Option<CursorTable> {
    match CursorTable::load_default(assets) {
        Ok(t) if !t.is_empty() => Some(t),
        Ok(_) => {
            eprintln!("{CURSOR_TABLE} 的 {CURSOR_SECTION} 段一张指针图都读不到（将不画指针）");
            None
        }
        Err(e) => {
            eprintln!("{e}（将不画指针）");
            None
        }
    }
}

/// 只解析名字的部分（[`CursorTable::load`] 的中间产物）。
struct Names {
    prefix: String,
    /// 记录号 → 表里的文件名
    items: [Option<String>; ART_COUNT],
}

/// 从 `SLGF_32.tbl` 字节里取出「前缀 + 10 个文件名」。
///
/// 判据全部来自 `docs/55` §2.1：前缀在 `id=1`、图在 `id=10..=19`，
/// **不是** `id=0..=9`（那个区间在这段里只有 `1` 有值）。
fn names_of(data: &[u8]) -> Result<Names, String> {
    let tbl = fmt_tbl::Iidx::parse(data).map_err(|e| format!("{CURSOR_TABLE} 解析失败：{e}"))?;

    let prefix = tbl
        .get_by_id(CURSOR_SECTION, PREFIX_ID)
        .map(|v| String::from_utf8_lossy(v).to_string())
        .ok_or_else(|| {
            format!(
                "{CURSOR_TABLE} 的 {CURSOR_SECTION} 段没有 id={PREFIX_ID} 的前缀\
                 （前缀是段级的，缺了就无法定位容器）"
            )
        })?;
    if prefix.is_empty() {
        return Err(format!("{CURSOR_TABLE} 的 {CURSOR_SECTION} 段 id={PREFIX_ID} 是空串"));
    }

    let mut items: [Option<String>; ART_COUNT] = std::array::from_fn(|_| None);
    for (art, slot) in items.iter_mut().enumerate() {
        let id = FIRST_ART_ID + art as u32;
        let Some(value) = tbl.get_by_id(CURSOR_SECTION, id) else {
            continue;
        };
        let name = String::from_utf8_lossy(value).to_string();
        if name.is_empty() {
            continue;
        }
        *slot = Some(name);
    }
    Ok(Names { prefix, items })
}

/// 读一个 T32 头（**只读头，不解像素**）。
fn read_header(assets: &Assets, name: &str) -> Result<fmt_image::Header, String> {
    let bytes = assets
        .read_path(name)
        .map_err(|e| format!("读不到 {name}：{e}"))?;
    fmt_image::Header::parse(&bytes).map_err(|e| format!("{name} 头部解析失败：{e}"))
}

// ---------------------------------------------------------------------------
// 状态机：哪一组、哪一态
// ---------------------------------------------------------------------------

/// 指针当前该画哪一张。
///
/// # 只有两个自由度
///
/// * `group` —— 5 套美术之一（原版由模式号挑，见模块文档末节）；
/// * `hover` —— 是否命中（原版 `f` 态的唯一触发条件，`docs/55` §三）。
///
/// **没有「按下」这个维度**：原版那 5 个更新函数一处都没读按键状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorState {
    group: usize,
    hover: bool,
}

impl CursorState {
    /// ADV 用的默认组。
    ///
    /// 记录 0 = 默认箭头。依据：模式 11/15/17 都用记录 0（`docs/55` §2.4），
    /// 而「ADV 剧情模式对应哪个模式号」**未确认** —— 这是能拿到的最接近的锚点。
    pub const DEFAULT_GROUP: usize = 0;

    /// 初态：默认组 + 未命中。
    pub const fn new() -> Self {
        Self {
            group: Self::DEFAULT_GROUP,
            hover: false,
        }
    }

    /// 当前组 `0..=4`。
    #[allow(dead_code, reason = "与 set_group 配对；ADV 只用组 0（见模块文档）")]
    pub const fn group(&self) -> usize {
        self.group
    }

    /// 当前是否命中。
    #[allow(dead_code, reason = "与 set_hover 配对；绘制的权威是 art()")]
    pub const fn hover(&self) -> bool {
        self.hover
    }

    /// 设置命中态，返回**是否发生变化**。
    ///
    /// 返回值是给调用方做「只在变化时打日志 / 换图」用的：
    /// 指针移动事件每帧都来，无条件打日志会刷屏。
    pub fn set_hover(&mut self, hover: bool) -> bool {
        if self.hover == hover {
            return false;
        }
        self.hover = hover;
        true
    }

    /// 换组，返回是否发生变化。越界（`>= GROUP_COUNT`）返回 `false` 且不改。
    ///
    /// ⚠ ADV 目前只用组 0（见模块文档）。这个接口存在的理由是数据模型本身就是
    /// 「5 组 × 2 态」（`docs/55` §9.1），状态机不该比规格更窄；
    /// 真正的「什么时候换组」需要先确认模式号语义（`docs/55` §八第 1 条）。
    #[allow(
        dead_code,
        reason = "原版有 5 组，ADV 只用到组 0；接口按 docs/55 §9.1 的数据模型留好"
    )]
    pub fn set_group(&mut self, group: usize) -> bool {
        if group >= GROUP_COUNT || self.group == group {
            return false;
        }
        self.group = group;
        true
    }

    /// 当前该画的记录号 `0..=9`（`= group * 2 + hover`）。
    ///
    /// 与 `docs/55` §2.3 的「命中 → `push 5`、未命中 → `push 4`」一一对应：
    /// 记录号偶数 = base、奇数 = `f`。
    pub const fn art(&self) -> usize {
        art_of(self.group, self.hover)
    }
}

impl Default for CursorState {
    fn default() -> Self {
        Self::new()
    }
}

/// `(组, 是否命中)` → 记录号 `0..=9`。
///
/// 越界的组钳到最后一组（而不是 panic）：这条只影响「画哪张图」，
/// 退化成组 4 好过让整个画面挂掉。
pub const fn art_of(group: usize, hover: bool) -> usize {
    let group = if group >= GROUP_COUNT {
        GROUP_COUNT - 1
    } else {
        group
    };
    group * 2 + hover as usize
}

// ---------------------------------------------------------------------------
// 「悬停命中」：矩形集合 —— **语义由调用方定**
// ---------------------------------------------------------------------------

/// 一个可交互矩形（640×480 设计坐标系，**半开区间**）。
///
/// # ⚠ 这是移植侧的概念，原版没有
///
/// 原版的命中来源是 `sub_434B00` 把**某个 3D 对象的世界坐标**抄进
/// `this+0x1E64` 并置 `+0x1E70 = 1`（`docs/55` §3.2），不是屏幕矩形。
/// 我们没有那套对象系统，所以改成「屏幕上有哪些可交互区域」。
/// 哪些矩形进这个列表**由调用方决定**，本模块不猜。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HotRect {
    /// 左上角 x
    pub x: f32,
    /// 左上角 y
    pub y: f32,
    /// 宽（`<= 0` 视为空矩形，永不命中）
    pub w: f32,
    /// 高（`<= 0` 视为空矩形，永不命中）
    pub h: f32,
}

impl HotRect {
    /// 直接构造。
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// 从一个整型矩形构造（T32 头给的就是 `i32` / `u32`）。
    ///
    /// 宽或高为 0 时得到空矩形 —— 屏幕上有「有位置无面积」的贴图吗？没有。
    /// 但表里真给 0 时不该 panic。
    #[allow(dead_code, reason = "调用方目前用 HotRect::new 直接给 f32；保留整数形态的入口")]
    pub fn from_bounds(bounds: (i32, i32, u32, u32)) -> Self {
        Self {
            x: bounds.0 as f32,
            y: bounds.1 as f32,
            w: bounds.2 as f32,
            h: bounds.3 as f32,
        }
    }

    /// 点是否落在矩形内（**半开区间**：右/下边界不算在内）。
    pub fn contains(&self, p: (f32, f32)) -> bool {
        if self.w <= 0.0 || self.h <= 0.0 {
            return false;
        }
        p.0 >= self.x && p.0 < self.x + self.w && p.1 >= self.y && p.1 < self.y + self.h
    }
}

/// 点是否命中这组矩形里的任意一个。空列表恒 `false`。
pub fn hits(p: (f32, f32), rects: &[HotRect]) -> bool {
    rects.iter().any(|r| r.contains(p))
}

// ---------------------------------------------------------------------------
// 绘制计划：画哪张、画在哪
// ---------------------------------------------------------------------------

/// 一帧要画的指针精灵（**纯数据**，不含 `TextureId`）。
///
/// # 为什么要过一层 plan
///
/// 上传贴图需要 `&mut Renderer`，`plan` 不需要。拆开以后
/// 「热点算得对不对」「该画哪张图」都能在没有 GPU 的单元测试里钉住，
/// 而接线层只剩「按 `resource` 缓存贴图 + push 精灵」。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CursorSprite<'a> {
    /// 表里给的文件名（贴图缓存键）
    pub resource: &'a str,
    /// 左上角 x = 鼠标 x − HOTSPOT.0
    pub x: f32,
    /// 左上角 y = 鼠标 y − HOTSPOT.1
    pub y: f32,
    /// 宽（T32 头）
    pub width: u32,
    /// 高（T32 头）
    pub height: u32,
    /// 记录号 `0..=9`（调试与日志用）
    pub art: usize,
}

/// 指针左上角 = 鼠标位置 − 热点。
///
/// 主路径 `Iks2DGrp.dll!CD3DCursor::SetCursorPos`（`0x62081310..0x62081392`）
/// 直接将 `(pt.x, pt.y)` 传给 `CGTexObj::SetPos`，而指针贴图箭头尖端位于 `(0, 0)`，
/// 因此 `HOTSPOT = (0, 0)`。我们的鼠标坐标已经是 640×480 设计坐标（`Viewport::to_game` 换算过）。
pub fn sprite_pos(mouse: (f32, f32)) -> (f32, f32) {
    (mouse.0 - HOTSPOT.0 as f32, mouse.1 - HOTSPOT.1 as f32)
}

/// 算出这一帧要画什么。表里缺这张图时 `None`（调用方跳过，不 panic）。
pub fn plan<'a>(
    table: &'a CursorTable,
    state: CursorState,
    mouse: (f32, f32),
) -> Option<CursorSprite<'a>> {
    let art = state.art();
    let header = table.header(art)?;
    let (x, y) = sprite_pos(mouse);
    Some(CursorSprite {
        resource: table.resource(art)?,
        x,
        y,
        width: header.width,
        height: header.height,
        art,
    })
}

impl CursorTable {
    /// 某个记录号的文件名；缺失时 `None`。
    ///
    /// 接线层拿它当贴图缓存的键 —— 键必须是**表里给的原样名字**，
    /// 不是「记录号」：换图时表里的名字会变，记录号不会。
    pub fn resource(&self, art: usize) -> Option<&str> {
        self.names.get(art).and_then(Option::as_deref)
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn dat_ok() -> bool {
        let dir = fmt_hub::data_dir();
        dir.join("gadat002.pak").is_file() || dir.join("gadat032.pak").is_file()
    }

    /// 真实表 + 真实图；资源不在时 `None`，测试静默跳过（仓库惯例）。
    fn real() -> Option<(Assets, CursorTable)> {
        if !dat_ok() {
            return None;
        }
        let assets = Assets::open_default().ok()?;
        let table = CursorTable::load_default(&assets).ok()?;
        Some((assets, table))
    }

    // ---------------------------------------------------------- 热点与坐标

    /// 热点必须是 `(0, 0)`：`CD3DCursor::SetCursorPos`（`0x62081310..0x62081392`）
    /// 直接将 `(pt.x, pt.y)` 传给 `CGTexObj::SetPos(pt.x, pt.y, 1)`，无偏移，
    /// 且所有指针贴图的 T32 头 `pos=(0, 0)`、箭头尖端像素精确位于 `(0, 0)`。
    #[test]
    fn hotspot_is_zero_origin() {
        assert_eq!(HOTSPOT, (0, 0));
    }

    /// 鼠标在 `(200, 100)` 时，图左上角就是 `(200, 100)`（箭头尖端像素 `(0, 0)` 落在鼠标上）。
    #[test]
    fn sprite_pos_puts_the_arrow_tip_on_the_mouse() {
        assert_eq!(sprite_pos((200.0, 100.0)), (200.0, 100.0));
        assert_eq!(sprite_pos((0.0, 0.0)), (0.0, 0.0));
    }

    // ------------------------------------------------------------ 状态机

    /// 5 组 × 2 态 → 记录号 0..=9 一一覆盖，不重不漏。
    ///
    /// 漏一个的症状是「某一组永远画不出来」，重一个会让两组抢同一张图 ——
    /// 两种都不会报错，所以用精确集合钉住。
    #[test]
    fn art_index_covers_zero_to_nine_exactly_once() {
        let mut seen: Vec<usize> = Vec::new();
        for group in 0..GROUP_COUNT {
            for hover in [false, true] {
                let art = art_of(group, hover);
                assert!(art < ART_COUNT, "art={art} 越界");
                assert!(!seen.contains(&art), "记录号 {art} 重复");
                seen.push(art);
            }
        }
        seen.sort_unstable();
        assert_eq!(seen, (0..ART_COUNT).collect::<Vec<_>>());
        assert_eq!(ART_COUNT, 10);
    }

    /// 偶数 = base、奇数 = `f`。这是 `docs/55` §2.3 的槽位对规律。
    #[test]
    fn even_art_is_base_and_odd_art_is_hit_state() {
        for group in 0..GROUP_COUNT {
            assert_eq!(art_of(group, false), group * 2, "组 {group} 的 base");
            assert_eq!(art_of(group, true), group * 2 + 1, "组 {group} 的 f");
            assert_eq!(art_of(group, false) % 2, 0);
            assert_eq!(art_of(group, true) % 2, 1);
        }
    }

    /// 越界的组退化成最后一组，不 panic。
    #[test]
    fn out_of_range_group_degrades_instead_of_panicking() {
        assert_eq!(art_of(GROUP_COUNT, false), ART_COUNT - 2);
        assert_eq!(art_of(GROUP_COUNT, true), ART_COUNT - 1);
        assert_eq!(art_of(999, true), ART_COUNT - 1);
    }

    /// 初态是「默认组 + 未命中」。
    ///
    /// `hover` 默认 `false` 是有意的：还没收到任何 `PointerMove` 时不知道
    /// 指针在哪，假装命中会让第一帧就画出菱形框。
    #[test]
    fn initial_state_is_default_group_and_no_hover() {
        let s = CursorState::new();
        assert_eq!(s.group(), CursorState::DEFAULT_GROUP);
        assert!(!s.hover());
        assert_eq!(s.art(), 0);
        assert_eq!(s, CursorState::default());
    }

    /// `set_hover` 只在**真的变化**时返回 `true`。
    ///
    /// 返回值被接线层用来决定「要不要打日志」。指针每帧都动，
    /// 无条件返回 `true` 就等于每帧一行日志。
    #[test]
    fn set_hover_reports_only_real_changes() {
        let mut s = CursorState::new();
        assert!(s.set_hover(true), "false → true 是变化");
        assert_eq!(s.art(), 1);
        assert!(!s.set_hover(true), "true → true 不是变化");
        assert!(s.set_hover(false), "true → false 是变化");
        assert_eq!(s.art(), 0);
        assert!(!s.set_hover(false), "false → false 不是变化");
    }

    /// 换组同构；越界返回 `false` 且**不改状态**。
    #[test]
    fn set_group_rejects_out_of_range_without_changing() {
        let mut s = CursorState::new();
        assert!(!s.set_group(CursorState::DEFAULT_GROUP), "同组不是变化");
        assert!(s.set_group(2), "0 → 2 是变化");
        assert_eq!(s.art(), 4);
        assert!(s.set_hover(true));
        assert_eq!(s.art(), 5, "命中态跟着组走");
        assert!(!s.set_group(GROUP_COUNT), "越界组必须被拒绝");
        assert_eq!(s.group(), 2, "被拒绝时状态不能变");
        assert_eq!(s.art(), 5);
    }

    // ---------------------------------------------------------- 命中矩形

    /// 半开区间：左/上边界算在内，右/下边界不算。
    ///
    /// 用 `trunc` 而不是 `round` 的理由也在这里 —— 边界只有一个归属，
    /// 两个相邻矩形不会同时命中同一个像素。
    #[test]
    fn hot_rect_is_half_open() {
        let r = HotRect::new(100.0, 200.0, 10.0, 20.0);
        assert!(r.contains((100.0, 200.0)), "左上角在内");
        assert!(r.contains((109.9, 219.9)), "右下角内侧在内");
        assert!(!r.contains((110.0, 210.0)), "右边界不在内");
        assert!(!r.contains((105.0, 220.0)), "下边界不在内");
        assert!(!r.contains((99.9, 210.0)), "左边界外不在内");
        assert!(!r.contains((105.0, 199.9)), "上边界外不在内");
    }

    /// 零面积矩形永不命中（表里给了 0 宽/高时的防御）。
    #[test]
    fn zero_area_rect_never_hits() {
        assert!(!HotRect::new(5.0, 5.0, 0.0, 10.0).contains((5.0, 5.0)));
        assert!(!HotRect::new(5.0, 5.0, 10.0, 0.0).contains((5.0, 5.0)));
        assert!(!HotRect::new(5.0, 5.0, -1.0, -1.0).contains((5.0, 5.0)));
    }

    /// 整型矩形（T32 头的形态）能直接转换，且与 `contains` 自洽。
    #[test]
    fn from_bounds_matches_the_t32_header_shape() {
        let r = HotRect::from_bounds((122, 341, 504, 134));
        assert_eq!(r, HotRect::new(122.0, 341.0, 504.0, 134.0));
        assert!(r.contains((200.0, 400.0)));
        assert!(!r.contains((121.0, 400.0)));
    }

    /// 空列表恒 `false`；命中任意一个就 `true`。
    #[test]
    fn hits_any_of_the_rects() {
        assert!(!hits((0.0, 0.0), &[]));
        let rects = [
            HotRect::new(0.0, 0.0, 10.0, 10.0),
            HotRect::new(50.0, 50.0, 10.0, 10.0),
        ];
        assert!(hits((5.0, 5.0), &rects));
        assert!(hits((55.0, 55.0), &rects));
        assert!(!hits((20.0, 20.0), &rects), "两个矩形之间不命中");
    }

    // -------------------------------------------------- 「不硬编码文件名」

    /// 本模块**不许出现任何具体指针图文件名**。
    ///
    /// 10 个名字必须运行期从 `SLGF_32.tbl` 的 `[Cursor]` 段读出来
    /// （原版装载循环 `0x440894` 也是 `GetStrFromIdx(10 + i)`）。
    /// 硬编码一次就等于「表变了我们不跟」，而且会让 mod 换图彻底不可能。
    #[test]
    fn the_module_never_mentions_a_concrete_cursor_file() {
        let src = include_str!("cursor.rs");
        // 用拼接构造，免得这条断言自己成为「文件里出现了该名字」的证据
        let stem = concat!("pc", "sr");
        assert!(
            !src.contains(stem),
            "`cursor.rs` 里出现了指针图的文件名（`{stem}`）—— \
             名字必须从表的 {CURSOR_SECTION} 段读（id=10..=19），不能写死"
        );
    }

    // ------------------------------------------------------ 真实资源（10 张）

    /// 10 张图全部能从容器里按**表里的名字**读到，且下标是 `10..=19`。
    ///
    /// 这条同时钉住三件事：段名对、下标基址是 10 不是 0、文件名确实来自表。
    #[test]
    fn all_ten_arts_load_from_the_container() {
        let Some((_assets, table)) = real() else {
            return;
        };
        assert_eq!(
            table.absent(),
            Vec::<usize>::new(),
            "10 张指针图应全部可读，缺的是 {:?}",
            table.absent()
        );
        assert_eq!(table.loaded_count(), ART_COUNT);
        assert!(!table.is_empty());
    }

    /// 前缀是容器形态，且指向 32 位那套（不是 `SLGF_16.tbl` 的 `ccsr*` + 042）。
    ///
    /// ⚠ **不能**用 `ui_layout::split_pak_path` 断言：那是给「容器 + 文件名」
    /// 用的，而段级前缀的文件名部分是空串，它按设计返回 `None`
    /// （`ui_layout.rs:273` 的文档明说「`PATH` 前缀单独给时返回 None」）。
    /// 这里要断的是前缀本身，所以直接查形状与容器号。
    #[test]
    fn section_prefix_points_at_the_32bit_container() {
        let Some((_assets, table)) = real() else {
            return;
        };
        let prefix = table.prefix();
        let lower = prefix.to_ascii_lowercase();
        assert!(
            lower.ends_with(".pak+"),
            "前缀应形如 `Dat\\gadatNNN.pak+`，实际是 {prefix}"
        );
        // 从 `.pak+` 前面倒着收数字，得到容器号
        let head = lower.trim_end_matches(".pak+");
        let pak: u32 = head
            .chars()
            .rev()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .chars()
            .rev()
            .collect::<String>()
            .parse()
            .unwrap_or_else(|_| panic!("前缀 {prefix} 里没有容器号"));
        assert_eq!(
            pak, 32,
            "`{CURSOR_SECTION}` 段应在 `gadat032.pak`（32 位那套）；\
             取到 {pak} 说明读了 16 位变体 `SLGF_16.tbl`（那套在 gadat042）"
        );
    }

    /// 逐张对照 `docs/55` §2.2 的尺寸表（10 行，不抽样）。
    ///
    /// 另附三条**结构性**规律（比逐格抄表更能防「表抄错了」）：
    /// base 恒 24 高、`f` 恒 27 高、`f` 比 base 正好多 3 行 ——
    /// 那 3 行是挂在箭头下方的金色菱形框。
    #[test]
    fn art_sizes_match_the_documented_table() {
        let Some((_assets, table)) = real() else {
            return;
        };
        // docs/55 §2.2「图像头」表，按记录号 0..=9 抄下来
        const WANT: [(u32, u32); ART_COUNT] = [
            (38, 24), // 0  base 组 0
            (23, 27), // 1  f    组 0
            (38, 24), // 2  base 组 1
            (37, 27), // 3  f    组 1
            (38, 24), // 4  base 组 2
            (36, 27), // 5  f    组 2
            (38, 24), // 6  base 组 3
            (37, 27), // 7  f    组 3
            (38, 24), // 8  base 组 4
            (38, 27), // 9  f    组 4
        ];
        for (art, want) in WANT.iter().enumerate() {
            let header = table
                .header(art)
                .unwrap_or_else(|| panic!("记录号 {art} 没有 T32 头"));
            assert_eq!(
                (header.width, header.height),
                *want,
                "记录号 {art} 的尺寸与 docs/55 §2.2 不符"
            );
        }
        // 结构性规律：base 24 高 / f 27 高 / 差 3 行
        for art in 0..ART_COUNT {
            let header = table.header(art).expect("应有头");
            let want = if art % 2 == 0 { 24 } else { 27 };
            assert_eq!(header.height, want, "记录号 {art} 的高应是 {want}");
        }
    }

    /// 热点不由资源决定：10 张图的 `posX/posY` **全是 0**（`docs/55` §5.3）。
    ///
    /// 如果哪天这里红了，说明「热点在代码里」这个前提要重审 ——
    /// 那比「画歪几个像素」严重得多。
    #[test]
    fn no_art_declares_its_own_hotspot() {
        let Some((_assets, table)) = real() else {
            return;
        };
        for art in 0..ART_COUNT {
            let header = table.header(art).expect("应有头");
            assert_eq!(
                (header.pos_x, header.pos_y),
                (0, 0),
                "记录号 {art} 的 posX/posY 不是 (0,0) —— 热点可能就在资源里了，\
                 请先复核 docs/55 §5.3"
            );
        }
    }

    /// `status` 只有 bit0 区分 base / `f`，其余位全一致（`docs/55` §2.2）。
    ///
    /// 这是「`f` 是一对里的第二态，不是另一个种类」的**资源侧独立旁证**。
    #[test]
    fn status_bit0_is_the_only_difference_between_base_and_hit() {
        let Some((_assets, table)) = real() else {
            return;
        };
        let mut masks = Vec::new();
        for art in 0..ART_COUNT {
            let h = table.header(art).expect("应有头");
            assert_eq!(
                h.status & 1,
                (art as u32) % 2,
                "记录号 {art} 的 status bit0 应与奇偶一致（base=0 / f=1）"
            );
            masks.push(h.status & !1);
            assert_eq!(h.parts, 1, "记录号 {art} 应只有 1 个分块");
        }
        let first = masks[0];
        assert!(
            masks.iter().all(|&m| m == first),
            "10 张图除 bit0 外 status 应完全相同，实际 {masks:?}"
        );
    }

    /// `plan` 按状态选图，坐标 = 鼠标 − 热点。
    #[test]
    fn plan_picks_the_right_art_and_places_it_on_the_hotspot() {
        let Some((_assets, table)) = real() else {
            return;
        };
        let mouse = (200.0, 100.0);

        let base = plan(&table, CursorState::new(), mouse).expect("默认组应有 base 图");
        assert_eq!(base.art, 0);
        assert_eq!((base.x, base.y), (200.0, 100.0));
        assert_eq!((base.width, base.height), (38, 24));

        let mut hit = CursorState::new();
        hit.set_hover(true);
        let f = plan(&table, hit, mouse).expect("默认组应有 f 图");
        assert_eq!(f.art, 1);
        assert_eq!((f.x, f.y), (200.0, 100.0), "两态热点必须一致");
        assert_eq!((f.width, f.height), (23, 27), "f 图按内容裁紧了");
        assert_ne!(base.resource, f.resource, "两态必须是两张图");
    }

    /// 5 组全都能出图，且每组的 base/`f` 是两个不同的文件名。
    ///
    /// 「组」在原版是模式号挑的，我们目前只用组 0；这条保证**表里那 5 对
    /// 确实都在**，将来接模式号时不需要再改数据层。
    #[test]
    fn every_group_yields_two_distinct_resources() {
        let Some((_assets, table)) = real() else {
            return;
        };
        let mut all = Vec::new();
        for group in 0..GROUP_COUNT {
            let mut s = CursorState::new();
            assert!(s.set_group(group) || group == CursorState::DEFAULT_GROUP);
            let base = plan(&table, s, (0.0, 0.0)).expect("base");
            assert!(s.set_hover(true));
            let hit = plan(&table, s, (0.0, 0.0)).expect("f");
            assert_ne!(base.resource, hit.resource, "组 {group} 两态用了同一张图");
            assert_eq!(base.art / 2, group);
            all.push(base.resource.to_string());
            all.push(hit.resource.to_string());
        }
        all.sort();
        all.dedup();
        assert_eq!(all.len(), ART_COUNT, "10 个记录号应是 10 个不同文件");
    }
}
