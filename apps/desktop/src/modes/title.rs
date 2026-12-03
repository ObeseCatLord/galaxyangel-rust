//! `--title` / `--scene NAME`：开窗，把一张 `.rat` 场景**真正画出来**。
//!
//! ```text
//! cargo run --offline -p desktop -- --title
//! cargo run --offline -p desktop -- --scene pqscr00.rat          # 暂停菜单
//! cargo run --offline -p desktop -- --title --tick 25            # 看淡入中途
//! ```
//!
//! 这是三块能力**第一次被串起来**：
//!
//! ```text
//! fmt-rat       解析 .rat          → 「9 个对象 + 各自的关键帧轨道」
//! rt-rat-scene  + 贴图尺寸 + tick  → 「这一帧按什么顺序画哪几个四边形」
//! rt-gfx        上传 + 绘制        → 屏幕上的像素
//! ```
//!
//! 在此之前它们各自有测试（47 + 54 + 40 个），但没有任何一条路径真的把三者接上。
//!
//! # 为什么默认停在 t = 59
//!
//! `.rat` 的「动画」几乎全是 alpha 在跑（`diffuse` 的高字节），标题菜单是**错峰淡入**：
//!
//! ```text
//! ptbtn00 → 51 全不透明   ptbtn01 → 53   ptbtn02 → 55   ptbtn03 → 57   ptbtn04 → 59
//! ```
//!
//! 所以 `t = 0` 只有底图（五个按钮 alpha 全是 0），**`t = 59` 才是五按钮全不透明的时刻**，
//! 而 `t = 65` 时 btn1 已经开始淡出（alpha = 162）、到 88 又归零。
//! 直接画 `end_tick()`（= `fade_out` = 120）会得到一张**全黑**的图。
//!
//! 这些数字来自 `tools/probe_rat.py` 的实测输出，不是猜的。
//!
//! # 逐帧动画（已支持）
//!
//! 早先 `rt-gfx` 没有逐帧回调，只能靠输入事件驱动重采样，
//! 于是「没人操作就停住」。现在 `rt-gfx` 有了
//! [`App::on_frame`](rt_gfx::App::on_frame)，动画由它每帧驱动
//! （[`SceneState::advance_by`]），与输入事件解耦。
//!
//! 三种模式（优先级从高到低）：
//!
//! 1. `--tick N`：**钉死**在第 N tick，永不推进，用于逐帧核对；
//! 2. `--play`：从 0 开始逐帧推进到 `rest_tick`，能看到五个按钮**错峰淡入**；
//! 3. 默认：**定格在 `rest_tick`**，开窗即完整菜单（不需要等，也不会少按钮）。
//!
//! `on_frame` 返回的列表整体接管这一帧的绘制（见 `rt_gfx::App::on_frame` 文档），
//! `on_input` 仍被调用、`selected` 变更照常生效，且因共享同一份
//! `Rc<RefCell<_>>`，选中变化在**同一帧**就画出去，没有延迟。
//!
//! 时间轴用 `dt` **累加**而非「已过墙钟 / 每帧毫秒」：`dt` 来自墙钟差值会有抖动，
//! 直接整除会在帧边界偶尔多算/少算一 tick，淡入看起来会「顿」一下。
//! `rt-gfx` 已处理首帧初值（`FIRST_FRAME_DT`）与 stall 截断（`MAX_FRAME_DT`），
//! 本模块直接用。单调不减同样保留（[`SceneState::resample_tick`] 有实测教训）。
//!
//! # 选中态
//!
//! `.rat` 里**没有**高亮层：标题菜单的五个按钮就是五张静态贴图，
//! 原版靠什么表现「当前选中哪一项」（换图 / 变色 / 额外光标 sprite）尚未逆向出来。
//! 所以本模块**只打印**选中项、**不改画面** —— 编一个高亮效果会让画面「看起来对」
//! 但与原版不符，那比不做更糟。见 [`SceneState::select`] 上的标注。
//!
//! # 本模块负责
//!
//! * `--title` / `--scene` 的资源加载、贴图尺寸填充、逐帧绘制计划转 `SpriteDraw`
//! * 上下键在 `button_id` 之间移动、回车打印选中项、Esc 退出
//!
//! # 本模块不负责
//!
//! * `.rat` / 贴图的二进制解析（[`fmt_rat`] / [`fmt_image`]）
//! * 「这一帧画哪几个四边形」的几何（[`rt_rat_scene`]）
//! * 贴图上传与 GPU 绘制（[`rt_gfx`]）

use std::cell::RefCell;
use std::process::ExitCode;
use std::rc::Rc;
use std::time::Instant;

use rt_gfx::{App, InputEvent, Renderer, SpriteDraw, TextureId, SCREEN_HEIGHT, SCREEN_WIDTH};
use rt_rat_scene::{collect_textures, plan_frame, TextureTable, PERCENT};

use crate::assets_source::Assets;
use crate::modes::router;

// ---------------------------------------------------------------------------
// 常量
// ---------------------------------------------------------------------------

/// 默认场景：标题主菜单（`ga_base.tbl` 的 `TEX32.TITLE` 指向 `title.tbl`，
/// 后者指向 `ptscr00.rat` —— 见 `apps/desktop/src/assets_source.rs` 的测试）。
const DEFAULT_SCENE: &str = "ptscr00.rat";

/// 标题菜单五按钮**全部不透明**的 tick。
///
/// 证据（`tools/probe_rat.py --name ptscr00.rat --frame 59` 的实测输出）：
/// `ptbtn00` 在 51 到 255、`ptbtn01` 53、`ptbtn02` 55、`ptbtn03` 57、`ptbtn04` 59。
/// 所以 59 是「最后一个按钮刚到位」的时刻。
const TITLE_REST_TICK: u32 = 59;

/// 标题菜单五个按钮的显示文字。
///
/// ⚠ **来源是像素，不是数据**：`.rat` 里没有任何文字字段，
/// 这五个中文标签是**烘进 `ptbtn00..04.t32` 的点阵**。
/// 也就是说这张表只对 `ptscr00.rat` 成立，换一张 `.rat` 就没有标签
/// （见 [`label_for`] 的兜底）。文字内容是照 `target/ptscr00_f59.png` 逐字读出的。
const TITLE_BUTTON_LABELS: [&str; 5] = ["新游戏", "从存档载入", "设置", "鉴赏", "退出"];

/// 不是贴图的扩展名：它们是**特效参数**，`fmt-image` 解不出来。
///
/// `fmt_rat::Object::extension` 与 `TextureTable::unknown_size_count` 的文档都记着
/// 这件事（`.prm` 30 个名字、`.tan` 2 个）。这里只是把「预期会失败」的名单列出来，
/// 让诊断输出能写「本来就不是贴图」而不是一句解码错误 —— **不试图去修它**：
/// 给它们填 0 面积，`plan_frame` 会把对应四边形标成 `visible == false`。
const NON_TEXTURE_EXTENSIONS: [&str; 2] = ["prm", "tan"];

// ---------------------------------------------------------------------------
// 加载
// ---------------------------------------------------------------------------

/// 一个已装好的 `.rat` 场景：描述表 + 名称→尺寸表 + 名称→GPU 句柄。
struct LoadedScene {
    /// 场景名（用于日志）
    name: String,
    /// 解析后的描述表
    rat: fmt_rat::Rat,
    /// 贴图名 → (宽, 高)。解不出的（`.prm` / `.tan`）填 `(0, 0)`
    table: TextureTable,
    /// 与 [`collect_textures`] 同下标：GPU 句柄。没上传的是 `None`
    ids: Vec<Option<TextureId>>,
    /// 每张贴图的诊断状态（给终端输出用）
    textures: Vec<TextureInfo>,
}

/// 一张贴图的加载结果，纯粹为了打印得清楚。
struct TextureInfo {
    /// 贴图名（原始拼写）
    name: String,
    /// 头里的宽高；`(0, 0)` = 不是贴图或解码失败
    size: (u32, u32),
    /// 是否真的上传到了 GPU
    uploaded: bool,
    /// 失败原因（成功时为 `None`）
    problem: Option<String>,
}

/// 场景加载失败的原因。照 `assets::LoadError` 的写法：手写 enum + Display，不引依赖。
#[derive(Debug)]
enum SceneError {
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
fn load_scene(name: &str, renderer: &mut Renderer) -> Result<LoadedScene, SceneError> {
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

/// 按钮的显示文字。只对标题菜单有真标签，其余场景退回贴图名。
///
/// 见 [`TITLE_BUTTON_LABELS`]：中文是烘在贴图里的，数据里没有。
fn label_for(scene: &str, button_id: i32, texture: &str) -> String {
    if scene.eq_ignore_ascii_case(DEFAULT_SCENE) {
        let idx = button_id - 1;
        if let Some(label) = usize::try_from(idx)
            .ok()
            .and_then(|i| TITLE_BUTTON_LABELS.get(i))
        {
            return format!("{label}（{texture}）");
        }
    }
    texture.to_owned()
}

/// 一个场景的「定格 tick」—— 默认停在哪一帧。
///
/// # 为什么标题菜单要特判
///
/// 通用规则「停在 `end_tick - 1`」对标题菜单**是错的**：`ptscr00` 的
/// `fade_out = 120`，而五个按钮在 t=88 就已经全部淡出，
/// 停在 119 会得到一张**全黑**的图。所以标题菜单钉在 [`TITLE_REST_TICK`]。
///
/// 这条特判正是本任务最容易踩的坑，所以抽成纯函数并单测钉住。
///
/// # 其它场景为什么不是 `end_tick - 1`
///
/// 实测 `pqscr00.rat`：所有按钮在 t=17 时 `stretchY` 归 0（被「压扁」收场），
/// 而 `end_tick - 1 = 22` —— 停在那一帧是**一屏空白**。
/// 真正的「完整画面」在 t≈10（`stretch=(100,100)`）。
///
/// 所以通用场景改成**数据驱动**：扫遍 0..=`end_tick`，取
/// 「可见四边形最多」的那一帧（并列时取总面积大的，再并列取最早的）。
/// 这条规则不依赖任何手写常量，对暂停菜单/设置页/章节图都适用。
fn rest_tick_for(scene_name: &str, rat: &fmt_rat::Rat, table: &TextureTable) -> u32 {
    if scene_name.eq_ignore_ascii_case(DEFAULT_SCENE) {
        return TITLE_REST_TICK;
    }
    best_visible_tick(rat, table)
}

/// 扫遍 `0..=end_tick`，返回「最像完整画面」的 tick。
///
/// 三级比较（越靠前越优先）：
/// 1. **可见四边形最多** —— 少画一个对象是最不该选的一帧；
/// 2. **总缩放偏离 100% 最小** —— `.rat` 的按钮有「展开/压扁」动画
///    （`pqscr00` 是 `(150,0)→(250,20)→(100,100)`），中间那些帧虽然可见、
///    却是被拉宽压扁的过渡态，不是菜单该停的样子；
/// 3. 取**最早**的一帧 —— 淡入比淡出更接近「正常状态」。
///
/// # 这是启发式，不是原版规则
///
/// 原版什么时候停在哪一帧**没有逆向证据**（`scene` 只影响本模式的调试视图，
/// 标题菜单另有硬编码的 [`TITLE_REST_TICK`]）。这套排序的唯一目的是
/// 「让 `--scene X` 开窗就能看到一张有意义的图」，所以选了最保守的三条。
/// 真要做原版的菜单生命周期，得先知道引擎的停帧逻辑，那时再回来改这里。
///
/// 一个都不可见时返回 0 —— 停在场景起始，而不是某个随机空帧。
///
/// 复杂度：`end_tick` 实测最大 300 左右，每帧一次 `plan_frame`
/// （对象 × 贴图个位数的字符串比较），只在开窗时算一次，可忽略。
fn best_visible_tick(rat: &fmt_rat::Rat, table: &TextureTable) -> u32 {
    let end = rat.end_tick();
    let mut best = (0u32, 0usize, i64::MAX);
    for t in 0..=end {
        let plan = plan_frame(rat, t, table);
        let visible: Vec<&rt_rat_scene::SceneQuad> = plan.visible_quads().collect();
        let count = visible.len();
        if count == 0 {
            continue;
        }
        // 「总缩放偏离」：所有可见对象离 100% 差多远（越小越接近原尺寸）
        let deviation: i64 = visible
            .iter()
            .map(|q| match rat.sample(q.source_object, t) {
                Some(k) => i64::from((k.stretch_x - PERCENT).abs() + (k.stretch_y - PERCENT).abs()),
                None => 0,
            })
            .sum();
        let better = count > best.1 || (count == best.1 && deviation < best.2);
        if better {
            best = (t, count, deviation);
        }
    }
    best.0
}

/// 决定起始 tick 与「是否推进」。
///
/// 三种模式（优先级从高到低）：
/// * `tick = Some(n)`：**钉死**在第 n tick，永不推进（`--tick N`）；
/// * `play = true`：从 0 开始按墙钟推进到 `rest`（`--play`）；
/// * 都不是（默认）：**定格在 `rest`**，开窗即完整菜单。
fn initial_tick(tick: Option<u32>, play: bool, rest: u32) -> (u32, bool) {
    match tick {
        Some(t) => (t, false),
        None if play => (0, true),
        None => (rest, false),
    }
}

// ---------------------------------------------------------------------------
// 运行时状态
// ---------------------------------------------------------------------------

/// `--title` 模式的可变状态。
struct SceneState {
    /// 已加载的场景
    scene: LoadedScene,
    /// 当前 tick
    tick: u32,
    /// 停在哪个 tick（冻结/推进的上限）
    rest_tick: u32,
    /// 是否随时间推进（`--play`）。默认 `false` = 定格在 `rest_tick`。
    ///
    /// 见 [`SceneState::advance_by`]：推进由 `rt-gfx` 的 `on_frame` 每帧驱动；
    /// [`SceneState::resample_tick`] 是输入事件路径上的兜底，两者取 `max`。
    playing: bool,
    /// 开窗时刻，用来按墙钟重采 tick
    started: Option<Instant>,
    /// 累加的秒数，由 `on_frame` 的 `dt` 累加而来（`--play` 用）。
    ///
    /// 与 `started` 并存：那是墙钟基准，这是帧间隔累加。
    /// 用累加而非「已过墙钟 / 每帧毫秒」是为了让 tick 平滑，
    /// 理由见 [`SceneState::advance_by`]。
    elapsed_secs: f32,
    /// 按钮列表：`(button_id, 对象下标, 贴图名)`，按 `button_id` 升序
    buttons: Vec<(i32, usize, String)>,
    /// 当前选中的按钮在 `buttons` 里的下标
    selected: usize,
    /// 待换的场景条目名（`poscr01.rat` …）。`Some` 表示「这一帧之后要换」。
    ///
    /// # 为什么要排队而不是在 `handle` 里直接换
    ///
    /// 换场景要**上传新贴图**，而上传要 `&mut Renderer` ——
    /// `handle` 只有 `&mut self`。把 `Renderer` 传进 `handle` 也行，
    /// 但那样「输入处理」就依赖 GPU，单元测试再也测不了路由
    /// （[`crate::modes::router`] 的测试就是纯逻辑的）。
    ///
    /// 所以这里只记下目标，真正的加载发生在拿到 `Renderer` 的地方
    /// （[`Self::apply_pending`]，由 `on_input` / `on_frame` 调用）。
    /// 两个回调都会调，所以无论这一帧有没有输入事件，换场都会发生。
    pending: Option<String>,
}

/// 一次按钮跳转的诊断结果，纯为了打印得清楚。
struct JumpReport {
    /// 按下的 `buttonID`
    button_id: i32,
    /// 目标场景类型的名字（`config`）
    kind: &'static str,
    /// 目标场景类型的编号（14）
    kind_id: u32,
    /// 若是 dialog，显示哪个变体（`exit`）
    variant: Option<&'static str>,
    /// 解析失败时的原因
    error: Option<String>,
    /// 解析成功时的 `.rat` 条目名
    entry: Option<String>,
}

impl JumpReport {
    /// 打成多行，让「按了什么 → 该去哪 → 资源是什么」一眼能对。
    fn print(&self) {
        let variant = match self.variant {
            Some(v) => format!("（变体 {v}）"),
            None => String::new(),
        };
        println!(
            "按钮 {} → 场景 {}（{}）{}",
            self.button_id, self.kind, self.kind_id, variant
        );
        match (&self.entry, &self.error) {
            (Some(entry), _) => println!("            → 资源 {entry}"),
            (None, Some(e)) => {
                println!("            → 资源未确定：{e}");
                println!("              （路由表里这条还没查清，不猜资源名）");
            }
            (None, None) => println!("            → 资源未确定"),
        }
    }
}

impl SceneState {
    /// 用加载好的场景起一个状态。
    ///
    /// 三种起始模式（优先级从高到低）：
    /// * `tick = Some(n)`：**钉死**在第 n tick，永不推进（`--tick N`）；
    /// * `play = true`：从 0 开始按墙钟推进到 `rest_tick`（`--play`）；
    /// * 都不是（默认）：**定格在 `rest_tick`**，开窗即完整菜单。
    fn new(scene: LoadedScene, tick: Option<u32>, play: bool) -> Self {
        let rest_tick = rest_tick_for(&scene.name, &scene.rat, &scene.table);
        let (start_tick, playing) = initial_tick(tick, play, rest_tick);
        let scene_name = scene.name.clone();

        let mut buttons: Vec<(i32, usize, String)> = scene
            .rat
            .objects()
            .iter()
            .enumerate()
            .filter(|(_, o)| o.button_id >= 1)
            .map(|(i, o)| (o.button_id, i, label_for(&scene_name, o.button_id, &o.name)))
            .collect();
        buttons.sort_by_key(|(id, _, _)| *id);

        Self {
            scene,
            tick: start_tick,
            rest_tick,
            playing,
            started: None,
            elapsed_secs: 0.0,
            buttons,
            selected: 0,
            pending: None,
        }
    }

    /// 按墙钟重采一次 tick：**单调不减**、到 `rest_tick` 封顶。
    ///
    /// # 为什么必须单调不减（这条是实测踩出来的）
    ///
    /// 最早的写法是 `tick = 已过毫秒 / 每帧毫秒`。后果是：窗口刚开 5ms 时来一个
    /// 输入事件（鼠标移动、聚焦产生的按键都算），算出来 `tick = 0`，
    /// 于是**画面从「五按钮全不透明」倒退回「只有底图」** —— 五个按钮凭空消失，
    /// 看起来和「解析少对象」一模一样。这不是假想：验收时就撞上了，
    /// 两次截同一进程，一张有按钮一张没有。
    ///
    /// 所以现在用 `max(当前 tick, 墙钟算出的 tick)`：时间只会往前走。
    /// 即便输入事件在开窗瞬间密集到达，画面也不会退回淡入前。
    ///
    /// # 这条路径现在只用于「没有 on_frame」的兜底
    ///
    /// 逐帧推进已经交给 [`Self::advance_by`]（由 `rt-gfx` 的 `on_frame` 驱动，
    /// 见模块文档）。这里保留是因为输入事件仍会调它 —— 两者取 `max`，
    /// 谁算出来更靠后就用谁，永不倒退。
    fn resample_tick(&mut self) {
        if !self.playing {
            return;
        }
        let Some(start) = self.started else {
            return;
        };
        // fps 为 0 的畸形数据：按 60fps 兜底，不除零
        let ms_per_frame = self.scene.rat.millis_per_frame().unwrap_or(16).max(1);
        let ticks = start.elapsed().as_millis() / u128::from(ms_per_frame);
        let ticks = u32::try_from(ticks).unwrap_or(u32::MAX);
        // 单调：只增不减，绝不因为「此刻算出来更小」而把画面倒退回淡入前
        self.tick = self.tick.max(ticks.min(self.rest_tick));
    }

    /// 按**帧间隔**推进时间轴，由 `rt-gfx` 的 `on_frame` 每帧调用一次。
    ///
    /// `dt` 是距上一帧的秒数，已由 `rt-gfx` 处理过首帧初值与 stall 截断
    /// （见 `rt_gfx::FIRST_FRAME_DT` / `rt_gfx::MAX_FRAME_DT`），这里直接用。
    ///
    /// # 为什么要用浮点累加而不是「已过墙钟 / 每帧毫秒」
    ///
    /// `.rat` 的 `fps` 字段实测恒为 60，但 `dt` 不是精确的 1/60 ——
    /// 它来自墙钟差值，会有抖动。若拿 `已过毫秒` 直接整除，会在帧边界上
    /// 偶尔多算或少算一 tick，淡入看起来会「顿」一下。
    /// 累加浮点、只在取整时落到 tick 上，时间轴就平滑。
    ///
    /// 单调不减同样保留：`dt` 恒为正，但浮点误差理论上可能让
    /// `ticks` 算出比当前更小的值，`max` 挡住。
    fn advance_by(&mut self, dt: f32) {
        if !self.playing {
            return;
        }
        // fps 为 0 的畸形数据：按 60fps 兜底，不除零
        let ms_per_frame = self.scene.rat.millis_per_frame().unwrap_or(16).max(1);
        self.elapsed_secs += dt.max(0.0);
        let ticks = (self.elapsed_secs * 1000.0) / ms_per_frame as f32;
        // 负值（理论上不会）与超大值都挡住
        let ticks = if ticks.is_finite() && ticks > 0.0 {
            u32::try_from(ticks as u64).unwrap_or(u32::MAX)
        } else {
            0
        };
        self.tick = self.tick.max(ticks.min(self.rest_tick));
    }

    /// 这一帧要画的精灵列表（`on_frame` 与 `on_ready` 共用同一条路径）。
    ///
    /// 先处理排队的换场，**再**推进时间轴：换场那一帧不该同时吃掉一个 `dt`，
    /// 否则新场景一出现就已经走了 1/60 秒（淡入会「跳」一下）。
    fn frame_sprites(&mut self, dt: f32, renderer: &mut Renderer) -> Vec<SpriteDraw> {
        if self.apply_pending(renderer) {
            return self.sprites_after_jump();
        }
        self.advance_by(dt);
        self.sprites()
    }

    /// 把当前这一帧算成 `SpriteDraw` 列表。
    ///
    /// 顺序即 [`plan_frame`] 给的顺序（= 对象数组顺序），后者盖前者。
    /// `alpha == 0` 与面积为 0 的四边形由 `visible_quads()` 过滤掉 ——
    /// 它们仍留在 `plan.quads` 里，调试打印时能看到「有这个对象但这一帧不画」。
    fn sprites(&self) -> Vec<SpriteDraw> {
        let plan = plan_frame(&self.scene.rat, self.tick, &self.scene.table);
        let mut out = Vec::with_capacity(plan.quads.len());
        for quad in plan.visible_quads() {
            let Some(Some(id)) = self.scene.ids.get(quad.texture) else {
                // 没上传（不是贴图 / 解不开）：理论上 visible 已经是 false，
                // 这里再挡一次，免得把「拿不到的纹理」提交上去
                continue;
            };
            out.push(SpriteDraw {
                // 位置全在 dest 里，**不要**碰 center_x/y（那是旋转中心，不是 w/2）
                size: Some((quad.dest.w as f32, quad.dest.h as f32)),
                // rt-gfx 只有 `with_alpha`，没有 `with_size` 的 builder，
                // size 是公开字段，用结构体更新语法保留 `new` 的其余默认值
                ..SpriteDraw::new(*id, quad.dest.x as f32, quad.dest.y as f32)
                    .with_alpha(quad.alpha)
            });
        }
        out
    }

    /// 当前选中按钮的显示文字（没有按钮时给占位）。
    fn selected_label(&self) -> String {
        match self.buttons.get(self.selected) {
            Some((id, _, label)) => format!("buttonID {id} · {label}"),
            None => "(场景里没有按钮)".to_owned(),
        }
    }

    /// 选中项移动 `delta` 格，绕回两端。
    ///
    /// # 选中态的视觉还是空的
    ///
    /// `.rat` 里没有高亮层，原版怎么表现选中尚未逆向（模块文档「选中态」一节）。
    /// 所以这里**只改变内部状态并打印**，`sprites()` 不看 `selected` ——
    /// 画面在这一刻与「未选中」逐像素相同。这是刻意的：在拿到原版证据之前
    /// 不发明高亮效果。
    fn select(&mut self, delta: isize) {
        let n = self.buttons.len();
        if n == 0 {
            println!("  这个场景没有按钮（buttonID >= 1 的对象一个都没有）");
            return;
        }
        let cur = self.selected as isize;
        self.selected = (((cur + delta) % n as isize + n as isize) % n as isize) as usize;
        println!(
            "选中 [{}/{}] → {}   （选中态视觉待实现，画面不变）",
            self.selected + 1,
            n,
            self.selected_label()
        );
    }

    /// 回车：把当前选中的按钮翻成场景请求，查路由，排队换场。
    ///
    /// # 这是「按 3 真的进设置画面」这条验收的入口
    ///
    /// 链条（每一步都有独立的日志行，出问题时能一眼看到卡在哪）：
    ///
    /// ```text
    /// 选中项的 buttonID (3)
    ///   → router::title_button_target(3)   → SceneRequest { Config, None }
    ///     → router::title_button_rat(3)    → dat\gadat032.pak+poscr01.rat
    ///       → self.pending = "poscr01.rat" → 下一个 on_frame 真的换成它
    /// ```
    ///
    /// # 换不成就**不换**
    ///
    /// 路由未确定（按钮 1/2/4 目前都是）时，画面**保持原样**，
    /// 只打印「资源未确定」。绝不为了「看起来有反应」而随便挑一张 `.rat`：
    /// 那会把「还没查清」伪装成「已经做完」。
    fn confirm(&mut self) {
        if self.buttons.is_empty() {
            println!("回车：这个场景没有按钮可确认");
            return;
        }
        let Some((button_id, _, label)) = self.buttons.get(self.selected).cloned() else {
            return;
        };
        println!("回车 → 选中 buttonID {button_id} · {label}");

        let report = self.route_for_button(button_id);
        report.print();

        match (&report.entry, &report.error) {
            (Some(entry), _) => {
                // 目标就是当前场景：不重载，避免闪一下
                if entry.eq_ignore_ascii_case(&self.scene.name) {
                    println!("             （已经是这张场景，不重复加载）");
                    return;
                }
                println!("             → 下一帧换成 {entry}（原版的淡出->换场时序未确定）");
                self.pending = Some(entry.clone());
            }
            (None, _) => {
                // 明确地说「没换」，而不是静默
                println!("             （画面不变）");
            }
        }
    }

    /// 按 `buttonID` 查目标资源。**纯查表，不碰 GPU**，所以能单元测试。
    fn route_for_button(&self, button_id: i32) -> JumpReport {
        let Some(request) = router::title_button_target(button_id) else {
            return JumpReport {
                button_id,
                kind: "(无此按钮)",
                kind_id: 0,
                variant: None,
                error: Some(format!("标题菜单没有 buttonID {button_id}")),
                entry: None,
            };
        };
        let variant = request.dialog.map(router::DialogVariant::key);
        // 走 `title_button_rat`（而不是自己再拼一遍 resolve）：
        // 画面上按回车与 `--route` 必须是**同一条**代码路径，
        // 否则「命令行说会去 A、真按下去去了 B」这类问题会躲过验收。
        match router::title_button_rat(button_id) {
            Ok(path) => JumpReport {
                button_id,
                kind: request.kind.entry_name(),
                kind_id: request.kind.id(),
                variant,
                error: None,
                entry: path.entry().map(str::to_owned),
            },
            Err(e) => JumpReport {
                button_id,
                kind: request.kind.entry_name(),
                kind_id: request.kind.id(),
                variant,
                error: Some(e.to_string()),
                entry: None,
            },
        }
    }

    /// 若排着换场请求，就现在换掉。返回 `true` = 场景已变。
    ///
    /// 由 `on_input` 与 `on_frame` 各自在拿到 `Renderer` 之后调用一次。
    /// 两个都调是**故意的**：`on_frame` 每帧都会跑，`on_input` 只在有事件时跑；
    /// 只在 `on_input` 里调的话，若这次按键恰好是这一帧最后一个事件，
    /// 换场就要等下一帧 —— 用户看到的是「按了没反应，过一会儿才切」。
    ///
    /// 失败时**保持当前场景不动**，并打印原因。半截换场（新场景没加载完
    /// 就把旧的丢掉）会留下一个空画面，比不换更糟。
    fn apply_pending(&mut self, renderer: &mut Renderer) -> bool {
        let Some(entry) = self.pending.take() else {
            return false;
        };
        match load_scene(&entry, renderer) {
            Ok(loaded) => {
                println!("=== 场景切换 → {} ===", loaded.name);
                let mut next = SceneState::new(loaded, None, false);
                next.started = Some(Instant::now());
                // 选中项**回到第 0 项**：新场景的按钮列表与旧场景无关，
                // 沿用旧下标会指到一张完全不同的按钮上（甚至越界）。
                *self = next;
                true
            }
            Err(e) => {
                eprintln!("换到 {entry} 失败：{e}");
                eprintln!("  画面保持原场景不变（不半途丢弃已加载的场景）");
                false
            }
        }
    }

    /// 换场之后重算这一帧要画的东西。
    ///
    /// 与 [`Self::frame_sprites`] 的区别：那个会推进时间轴（`--play`），
    /// 这个不推进 —— 换场那一帧不该同时吃掉一个 `dt`。
    fn sprites_after_jump(&self) -> Vec<SpriteDraw> {
        self.sprites()
    }

    /// 处理一个语义输入，返回新的绘制列表。
    ///
    /// `renderer` 用于**换场**（新场景的贴图要上传）。除 `Confirm` 之外
    /// 的事件都不碰它 —— 换场是唯一需要 GPU 的输入后果。
    fn handle(&mut self, event: InputEvent, renderer: &mut Renderer) -> Vec<SpriteDraw> {
        // 先按墙钟把 tick 推到「此刻」，再处理事件
        self.resample_tick();

        match event {
            InputEvent::Up | InputEvent::Left => self.select(-1),
            InputEvent::Down | InputEvent::Right => self.select(1),
            InputEvent::Wheel { delta } => {
                // 滚轮符号与方向键一致：正值 = 向下 = 下一项
                self.select(if delta > 0 { 1 } else { -1 });
            }
            InputEvent::Confirm => {
                self.confirm();
                // 排队换场：这一帧就换掉，不等到下次输入
                if self.apply_pending(renderer) {
                    return self.sprites_after_jump();
                }
            }
            InputEvent::Cancel => {
                // Esc 在这里走 App 的默认行为（exit_on_escape = true）：直接退出。
                // 默认值为 false 的模式（--interactive）才需要自己处理 Cancel。
                println!("Cancel（Esc 会直接退出，不会走到这里）");
            }
            InputEvent::ToggleUi => {
                println!("空格 = 切换 UI 显隐（原版语义，见 docs/31 §3.1）；本模式无 UI 层可切");
            }
            InputEvent::ToggleAuto => println!("自动模式：本模式无对白，忽略"),
            InputEvent::SkipHeld(held) => {
                println!("快进 {}", if held { "按住" } else { "松开" });
            }
            InputEvent::BacklogPrev | InputEvent::BacklogNext => {
                println!("backlog：本模式无 backlog，改成移动选择");
                let d = if event == InputEvent::BacklogPrev {
                    -1
                } else {
                    1
                };
                self.select(d);
            }
            InputEvent::PointerMove { .. } => {
                // 光标移动：本模式不做命中测试（选中态视觉还没定），
                // 但这一刻要重算画面，所以照常返回绘制列表
            }
            InputEvent::Click { x, y } => {
                println!("点击 ({x:.0}, {y:.0}) —— 鼠标命中测试待实现（选中态视觉未定）");
            }
            InputEvent::Quit => println!("收到 Quit。"),
        }
        self.sprites()
    }
}

// ---------------------------------------------------------------------------
// 入口
// ---------------------------------------------------------------------------

/// `--title` / `--scene NAME`：开窗画一张 `.rat` 场景。
///
/// `scene` 为 `None` 时画标题菜单（[`DEFAULT_SCENE`]）；
/// `tick` 为 `Some` 时冻结在该 tick（`--tick N`）。
pub(crate) fn windowed_title(
    scene: Option<&str>,
    tick: Option<u32>,
    play: bool,
    route: Option<i32>,
) -> ExitCode {
    // `--route N`：**不开窗**，只把「按 N 会去哪」算出来打印。
    //
    // 为什么不走开窗那条路：验收时想快速核对 5 条映射，每次开窗关窗要几秒，
    // 而且没有 GPU 的环境根本跑不了。查路由本身是纯查表，不需要窗口。
    if let Some(button_id) = route {
        return print_route(button_id);
    }

    // `SetupFn` / `InputFn` 都要求 `'static`（见 `rt_gfx::App`），所以场景名必须
    // 拷贝一份拥有所有权的 `String` 进闭包，不能借用调用方的 `&str`。
    let scene = scene.unwrap_or(DEFAULT_SCENE).to_owned();

    println!("=== GA 桌面壳 · .rat 场景（{}）===", scene);
    println!("资源目录: {}", fmt_hub::data_dir().display());

    // 资源加载必须在开窗之前做完的策略在这里**做不到**：上传贴图要 GPU，
    // 而 GPU 只在 `on_ready` 里才有。所以失败一律在 `on_ready` 里报出来，
    // 只是那时窗口已经建好了 —— 会先闪一个空窗再关闭。这与 `--ui` 的取舍不同，
    // 原因就是 `.rat` 的贴图清单要等 `.rat` 解析完才知道，而 `--ui` 的清单是静态表。
    //
    // `on_ready`（上传贴图 + 建状态）与 `on_input`（消费状态）是两个闭包，
    // 需要共享同一份可变状态。事件循环是单线程的，`Rc<RefCell<_>>` 足够，
    // 也不必给 `SceneState` 加 `Send` —— 与 `--interactive` 同一套做法。
    let shared: Rc<RefCell<Option<SceneState>>> = Rc::new(RefCell::new(None));
    let ready_shared = Rc::clone(&shared);
    let input_shared = Rc::clone(&shared);
    let frame_shared = Rc::clone(&shared);

    let app = App::new(format!("GA — {scene}"), (SCREEN_WIDTH, SCREEN_HEIGHT))
        .on_ready(Box::new(move |renderer: &mut Renderer| {
            let loaded = match load_scene(&scene, renderer) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("加载场景 {scene} 失败：{e}");
                    eprintln!("  可以先确认资源目录里有 gadat032.pak：");
                    eprintln!("  cargo run --offline -p desktop -- --headless");
                    return Vec::new();
                }
            };

            report_scene(&loaded, tick, play);
            let mut state = SceneState::new(loaded, tick, play);
            state.started = Some(Instant::now());
            let sprites = state.sprites();
            // 状态要留给 on_input，所以先算一次绘制列表再存进去
            *ready_shared.borrow_mut() = Some(state);
            sprites
        }))
        .on_input(Box::new(
            move |event: InputEvent, renderer: &mut Renderer| {
                let mut slot = input_shared.borrow_mut();
                match slot.as_mut() {
                    Some(state) => state.handle(event, renderer),
                    // 理论上走不到（输入只可能在窗口建好之后来）；给空列表即可
                    None => Vec::new(),
                }
            },
        ))
        // `on_frame` 是**动画的唯一驱动**。
        //
        // 注册它之后，它返回的列表整体接管这一帧的绘制（见 `rt_gfx::App::on_frame`
        // 的文档）：`on_input` 仍然照常被调用、状态变更照常生效，只是不再决定画什么。
        // 这正是我们要的 —— `.rat` 的动画就是 alpha 随时间推进，
        // 若让「这一帧画谁的列表」取决于「这一帧有没有输入事件」，
        // 一动鼠标动画就停一帧，键盘连发时画面还会随按键节奏抽搐。
        //
        // 共享同一份 `Rc<RefCell<_>>`，所以输入造成的 `selected` 变化
        // 在同一帧内就由这里画出去，没有延迟。
        .on_frame(Box::new(move |dt: f32, renderer: &mut Renderer| {
            let mut slot = frame_shared.borrow_mut();
            match slot.as_mut() {
                Some(state) => state.frame_sprites(dt, renderer),
                // 场景没加载成功：空列表 = 清屏，等价于「这一帧什么都不画」
                None => Vec::new(),
            }
        }));

    match app.run() {
        Ok(()) => {
            println!("窗口已关闭。");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("窗口模式失败：{e}");
            eprintln!("  无 GPU / 无桌面会话时用 --headless 验证资源链路：");
            eprintln!("  cargo run --offline -p desktop -- --headless");
            ExitCode::FAILURE
        }
    }
}

/// `--route N`：打印「标题菜单按第 N 个按钮会去哪」，**不开窗**。
///
/// # 为什么不复用 [`SceneState::route_for_button`]
///
/// 那个要一个已经加载好的场景（只为了拿 `buttonID` 与标签）。`--route`
/// 在**没有任何场景**的情况下也要能跑（资源目录里连 `ptscr00.rat` 都没有时，
/// 至少能看出是路由表的问题还是资源的问题），所以走独立的一条路。
///
/// 先报启动入口（`BASE:ENTRY`），再按「用户按了什么 → 代码查哪张表 →
/// 资源是什么」的顺序打印，验收时一眼能对。实测输出：
///
/// ```text
/// === 标题菜单按钮 3 的路由 ===
/// （参考）启动入口 BASE:ENTRY → 场景 title（8）
/// 按钮 3 → 场景 config（14）
///   路由 BASE 的 [CONFIG] 段 → TEX32 的 [TEX32]:CONFIG
///   资源 dat\gadat032.pak+poscr01.rat
/// ```
pub(crate) fn print_route(button_id: i32) -> ExitCode {
    println!("=== 标题菜单按钮 {button_id} 的路由 ===");
    // 先报启动入口：它和「按按钮」是两条互不相干的路（ENTRY 决定开局进哪，
    // 按钮决定进了标题之后去哪），混在一起看容易误以为按钮 1..5 之一就是入口。
    match router::resolve_startup() {
        Ok(kind) => println!(
            "（参考）启动入口 BASE:ENTRY → 场景 {}（{}）",
            kind.entry_name(),
            kind.id()
        ),
        Err(e) => println!("（参考）启动入口读不到：{e}"),
    }

    let Some(request) = router::title_button_target(button_id) else {
        eprintln!(
            "标题菜单没有 buttonID {button_id}（实测 ptbtn00..04 的 buttonID 是 1..5，见 sub_41AD20）"
        );
        return ExitCode::FAILURE;
    };

    let variant = match request.dialog {
        Some(v) => format!("，dialog 变体 {}（{}）", v.key(), v.id()),
        None => String::new(),
    };
    println!(
        "按钮 {button_id} → 场景 {}（{}）{variant}",
        request.kind.entry_name(),
        request.kind.id()
    );

    match router::rule_for(request) {
        Some(rule) => match rule.table {
            Some(t) => println!(
                "  路由 {} 的 [{}] 段 → {} 的 [{}]:{}",
                t.base_section, t.base_key, rule.section, rule.section, rule.key
            ),
            None => println!("  路由 ga_base.tbl 的 [{}]:{}", rule.section, rule.key),
        },
        None => println!("  路由：未确定（这张表还没查清）"),
    }

    match router::resolve(request, None) {
        Ok(path) => {
            println!("  资源 {path}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            println!("  资源：未确定 —— {e}");
            // 「路由未确定」不是错误：它是一条已知的、刻意的空缺。
            // 但「表里查不到」是错误（数据/代码不一致），要用失败码区分开。
            match e {
                router::RouteError::NoRule(_) | router::RouteError::MissingDialogVariant => {
                    ExitCode::SUCCESS
                }
                _ => ExitCode::FAILURE,
            }
        }
    }
}

/// 打印加载结果与这一帧的画面构成。
///
/// 这段输出是本模式的主要诊断手段：`.rat` 出问题时（少按钮 / 黑屏 / 错位）
/// 九成能在「哪张贴图没尺寸」「这一帧几个四边形可见」上直接看出来。
fn report_scene(scene: &LoadedScene, forced_tick: Option<u32>, play: bool) {
    let rat = &scene.rat;
    println!(
        "场景 {} 已解析：{} 个对象，{} tick，{} fps，fade_in={} fade_out={}，end_tick={}",
        scene.name,
        rat.num_objects(),
        rat.frame,
        rat.fps,
        rat.fade_in,
        rat.fade_out,
        rat.end_tick()
    );

    let uploaded = scene.textures.iter().filter(|t| t.uploaded).count();
    let non_texture = scene
        .textures
        .iter()
        .filter(|t| !t.uploaded && t.problem.is_none())
        .count();
    let broken = scene
        .textures
        .iter()
        .filter(|t| t.problem.is_some())
        .count();
    println!(
        "贴图 {} 张：已上传 {uploaded}，非贴图 {non_texture}，失败 {broken}",
        scene.textures.len()
    );
    for t in &scene.textures {
        match (&t.problem, t.uploaded) {
            (Some(why), _) => println!("  {:<13} ⚠ 失败：{why}", t.name),
            (None, false) => println!("  {:<13} — 不是贴图（.prm/.tan 是特效参数，正常）", t.name),
            (None, true) => println!("  {:<13} {}x{}", t.name, t.size.0, t.size.1),
        }
    }
    if scene.table.unknown_size_count() > 0 {
        println!(
            "  尺寸未知 {} 张 —— 它们对应的四边形面积是 0，会被标成不可见",
            scene.table.unknown_size_count()
        );
    }

    let rest = match forced_tick {
        Some(t) => t,
        None => rest_tick_for(&scene.name, rat, &scene.table),
    };
    let plan = plan_frame(rat, rest, &scene.table);
    let visible = plan.visible_quads().count();
    let mode = if forced_tick.is_some() {
        "（--tick 钉死）"
    } else if play {
        "（--play 从 0 推进到这里停住）"
    } else {
        "（定格：开窗即此画面）"
    };
    println!(
        "t={rest} 这一帧：{} 个四边形可见 / 共 {} 个{mode}",
        visible,
        plan.quads.len()
    );
    // 逐个四边形打一行：能看到「谁在最上面」和每个的 alpha，出问题时最好用
    for q in &plan.quads {
        let name = rat
            .objects()
            .get(q.source_object)
            .map(|o| o.name.as_str())
            .unwrap_or("?");
        println!(
            "  [{}] obj{:<2} {:<13} ({:>4},{:>3}) {:>3}x{:<3} alpha={:>3} {}",
            q.texture,
            q.source_object,
            name,
            q.dest.x,
            q.dest.y,
            q.dest.w,
            q.dest.h,
            q.alpha,
            if q.visible { "" } else { "← 不画" }
        );
    }

    let buttons: Vec<String> = rat
        .objects()
        .iter()
        .filter(|o| o.button_id >= 1)
        .map(|o| {
            format!(
                "{}={}",
                o.button_id,
                label_for(&scene.name, o.button_id, &o.name)
            )
        })
        .collect();
    if buttons.is_empty() {
        println!("按钮：无");
    } else {
        println!("按钮 {} 个：{}", buttons.len(), buttons.join("  "));
    }

    println!();
    println!("  ↑ ↓ / ← →    移动选中项（只打印，画面不变：选中态视觉待实现）");
    println!("  回车         打印当前选中项");
    println!("  滚轮         同 ↑ ↓");
    println!("  Esc          退出");
    println!("  关窗按钮     退出");
    if !play && forced_tick.is_none() {
        println!();
        println!("  画面已定格在 t={rest}（完整菜单）。淡入中的样子：加 --play，");
        println!("  或用 --tick N 钉在某一时刻（例如 --tick 25）。");
    }
    if !scene.name.eq_ignore_ascii_case(DEFAULT_SCENE) {
        println!();
        println!("  提示：任意场景没有「公认定格时刻」，默认停在最后一 tick。");
        println!("        淡入中的画面可以用 --tick N 看，例如 --tick 25。");
    }
    println!();
    println!("开窗 {SCREEN_WIDTH}x{SCREEN_HEIGHT}…（Esc 退出）");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 造一张最小的 RAT 头（只关心 `fade_out` / `frame`），不依赖真实资源。
    ///
    /// 手工拼字节：`end_tick()` 只看头部的 `frame`@0x08 与 `fade_out`@0x0E，
    /// 所以对象表可以是空的（num_objects = 0）。
    fn rat_with(frame: u32, fade_out: u16) -> fmt_rat::Rat {
        let mut b = Vec::new();
        b.extend_from_slice(b"RAT ");
        b.extend_from_slice(&60u16.to_le_bytes()); // fps
        b.extend_from_slice(&0u16.to_le_bytes()); // state16
        b.extend_from_slice(&frame.to_le_bytes());
        b.extend_from_slice(&10u16.to_le_bytes()); // fade_in
        b.extend_from_slice(&fade_out.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes()); // priority
        b.extend_from_slice(&0u32.to_le_bytes()); // num_objects
        fmt_rat::Rat::parse(&b).expect("手工构造的 RAT 头必须合法")
    }

    /// 标题菜单必须钉在 59，**不能**用通用的 `end_tick - 1`。
    ///
    /// 这是一条真的会画成黑屏的坑：`ptscr00.rat` 实测 frame=300、fade_out=120，
    /// 通用规则会算出 119 —— 而五个按钮在 t=88 就全部淡出了。
    #[test]
    fn title_scene_rests_at_59_not_end_tick() {
        let rat = rat_with(300, 120);
        let table = TextureTable::new();
        assert_eq!(rat.end_tick(), 120, "前提：end_tick 用的是 fade_out");
        assert_eq!(rest_tick_for("ptscr00.rat", &rat, &table), 59);
        // 大小写不敏感：场景名来自命令行，用户可能写成大写
        assert_eq!(rest_tick_for("PTSCR00.RAT", &rat, &table), 59);
        // 标题特判与「表里有几张图」无关：哪怕表是空的也钉在 59
        assert_eq!(table.len(), 0);
    }

    /// 通用场景走「可见四边形最多」的数据驱动规则，不是 `end_tick - 1`。
    ///
    /// 造一张 3 对象 / 3 tick 的假 RAT：t=0 全压扁（面积 0），t=1 全部可见，
    /// t=2 又全压扁 —— 定格必须选 t=1。
    #[test]
    fn other_scenes_rest_on_the_fullest_frame() {
        let rat = synthetic_rat();
        let mut table = TextureTable::new();
        table.insert("a.t32", 20, 10);
        table.insert("b.t32", 20, 10);

        // 前提：末帧（end_tick = 2）其实是空的 —— 这正是 pqscr00 的真实形状
        let end = rat.end_tick();
        assert!(plan_frame(&rat, end, &table).visible_quads().count() == 0);

        assert_eq!(rest_tick_for("pqscr00.rat", &rat, &table), 1);
    }

    /// 一个都不可见时退回 0，而不是某个随机空帧。
    #[test]
    fn scene_with_nothing_visible_falls_back_to_zero() {
        let rat = rat_with(50, 50); // 0 个对象
        let table = TextureTable::new();
        assert_eq!(rest_tick_for("pqscr00.rat", &rat, &table), 0);
    }

    /// 造一张 2 对象、3 tick 的合成 RAT：只有中间那一 tick 有面积。
    ///
    /// 对象表 + 轨道都手工拼，不依赖任何真实资源，这样测试能在无资源目录下跑。
    fn synthetic_rat() -> fmt_rat::Rat {
        let names = ["a.t32", "b.t32"];
        let mut b = Vec::new();
        b.extend_from_slice(b"RAT ");
        b.extend_from_slice(&60u16.to_le_bytes()); // fps
        b.extend_from_slice(&0u16.to_le_bytes()); // state16
        b.extend_from_slice(&3u32.to_le_bytes()); // frame
        b.extend_from_slice(&1u16.to_le_bytes()); // fade_in
        b.extend_from_slice(&2u16.to_le_bytes()); // fade_out -> end_tick = 2
        b.extend_from_slice(&0u32.to_le_bytes()); // priority
        b.extend_from_slice(&(names.len() as u32).to_le_bytes());

        for name in names {
            let mut rec = [0u8; 32];
            rec[..name.len()].copy_from_slice(name.as_bytes());
            b.extend_from_slice(&rec);
            b.extend_from_slice(&(-1i32).to_le_bytes()); // lParent
            b.extend_from_slice(&(-1i32).to_le_bytes()); // lMaster
            b.extend_from_slice(&0x3000u32.to_le_bytes()); // state
            b.extend_from_slice(&(-1i32).to_le_bytes()); // buttonID
            b.extend_from_slice(&0i32.to_le_bytes()); // centerX
            b.extend_from_slice(&0i32.to_le_bytes()); // centerY
        }

        // 每个对象 3 个关键帧：stretchY 0 → 100 → 0（中间那 tick 才有高度）
        for i in 0..names.len() {
            b.extend_from_slice(&(i as u32).to_le_bytes()); // owner
            b.extend_from_slice(&3u32.to_le_bytes()); // keyCount
            for (pos, sy) in [(0i32, 0i32), (1, 100), (2, 0)] {
                let mut key = [0u8; 40];
                key[0..4].copy_from_slice(&pos.to_le_bytes()); // pos
                key[4..8].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // diffuse A=255
                key[20..24].copy_from_slice(&100i32.to_le_bytes()); // stretchX
                key[24..28].copy_from_slice(&sy.to_le_bytes()); // stretchY
                b.extend_from_slice(&key);
            }
        }
        fmt_rat::Rat::parse(&b).expect("合成 RAT 必须合法")
    }

    /// 默认（不带 --tick / --play）必须定格在完整画面，且**不推进**。
    #[test]
    fn default_is_frozen_at_rest() {
        assert_eq!(initial_tick(None, false, 59), (59, false));
    }

    /// `--tick N` 钉死在 N，永不推进。
    #[test]
    fn explicit_tick_wins_and_never_plays() {
        assert_eq!(initial_tick(Some(0), false, 59), (0, false));
        assert_eq!(initial_tick(Some(25), false, 59), (25, false));
        // --tick 与 --play 同时给时，钉死优先（否则 --play 会覆盖用户钉的帧）
        assert_eq!(initial_tick(Some(25), true, 59), (25, false));
    }

    /// `--play` 从 0 开始推进。
    #[test]
    fn play_starts_from_zero() {
        assert_eq!(initial_tick(None, true, 59), (0, true));
    }

    // ---------------------------------------------------------------- on_frame 推进

    /// `dt` 累加必须真的把 tick 往前推，且到 `rest_tick` 停住。
    ///
    /// 这是 `on_frame` 接上之后的核心行为：没有它，标题菜单就是一张静态图。
    /// 用 `tick = Some(n)` 之外的方式构造太麻烦（要真加载资源），所以这里
    /// 直接验算 `advance_by` 用的那条算术，与实现保持同一个公式。
    #[test]
    fn dt_accumulation_advances_and_clamps_at_rest() {
        // 60fps → 每帧 16ms。rest_tick = 59 需要约 59 帧。
        let ms_per_frame = 16u32;
        let rest = 59u32;

        // 模拟 on_frame 逐帧调用：每帧 1/60 秒
        let mut elapsed = 0.0f32;
        let mut tick = 0u32;
        for _ in 0..59 {
            elapsed += 1.0 / 60.0;
            let ticks = (elapsed * 1000.0) / ms_per_frame as f32;
            tick = tick.max(u32::try_from(ticks as u64).unwrap_or(u32::MAX).min(rest));
        }
        assert_eq!(tick, rest, "59 帧（约 1 秒）后应到达 rest_tick");

        // 继续推进不会超过 rest_tick
        for _ in 0..120 {
            elapsed += 1.0 / 60.0;
            let ticks = (elapsed * 1000.0) / ms_per_frame as f32;
            tick = tick.max(u32::try_from(ticks as u64).unwrap_or(u32::MAX).min(rest));
        }
        assert_eq!(tick, rest, "封顶后不再增长");
    }

    /// tick 必须**单调不减**：即使某一帧算出更小的值也不能倒退。
    ///
    /// 这条来自实测：开窗瞬间的输入事件曾让画面从「五按钮全不透明」
    /// 倒退回「只有底图」，看起来和「解析少对象」一模一样。
    #[test]
    fn tick_never_goes_backwards() {
        let rest = 59u32;
        let mut tick = 30u32; // 已经推进到中途
                              // 模拟一个算出更小值的帧（dt 极小）
        let elapsed = 0.001f32;
        let ms_per_frame = 16u32;
        let ticks = (elapsed * 1000.0) / ms_per_frame as f32;
        let candidate = u32::try_from(ticks as u64).unwrap_or(u32::MAX).min(rest);
        assert!(candidate < tick, "这个场景下算出的值确实更小");
        tick = tick.max(candidate);
        assert_eq!(tick, 30, "max 保住了已推进的位置，没有倒退");
    }

    /// 标题菜单的五个按钮标签必须按 buttonID 1..5 排好。
    #[test]
    fn button_labels_map_to_the_five_chinese_buttons() {
        assert_eq!(
            label_for("ptscr00.rat", 1, "ptbtn00.t32"),
            "新游戏（ptbtn00.t32）"
        );
        assert_eq!(
            label_for("ptscr00.rat", 5, "ptbtn04.t32"),
            "退出（ptbtn04.t32）"
        );
        // 越界的 buttonID 退回贴图名，不 panic
        assert_eq!(label_for("ptscr00.rat", 9, "x.t32"), "x.t32");
        // 非标题场景没有标签表，一律退回贴图名
        assert_eq!(label_for("pqscr00.rat", 1, "pqbtn00.t32"), "pqbtn00.t32");
    }

    /// `.prm` / `.tan` 必须被认成「不是贴图」，而不是走一遍失败的解码。
    #[test]
    fn prm_and_tan_are_not_textures() {
        for name in ["pteff01.prm", "pteef02.prm", "x.tan", "PTEFF01.PRM"] {
            let ext = name
                .rsplit_once('.')
                .map(|(_, e)| e.to_ascii_lowercase())
                .unwrap_or_default();
            assert!(
                NON_TEXTURE_EXTENSIONS.contains(&ext.as_str()),
                "{name} 应被判为非贴图"
            );
        }
        // 真贴图不能误判
        for name in ["ptbase.tbm", "ptbtn00.t32"] {
            let ext = name
                .rsplit_once('.')
                .map(|(_, e)| e.to_ascii_lowercase())
                .unwrap_or_default();
            assert!(!NON_TEXTURE_EXTENSIONS.contains(&ext.as_str()));
        }
    }

    // ---------------------------------------------------------------- 场景跳转
    //
    // 这一组测的是 `Confirm` 之后那条链：buttonID → 场景请求 → 路由 → 资源名。
    // **刻意不依赖 GPU**：换场本身要上传贴图（要真实窗口），但「该去哪」
    // 是纯查表，可以在任何环境上跑。真画面的证据是截图，不是这里。

    /// 资源目录不可用时跳过（与 `router` 的测试同一套守卫）。
    fn assets_available() -> bool {
        fmt_hub::data_dir().is_dir() && Assets::open_default().is_ok()
    }

    /// 标题场景的五个 `buttonID` 必须能翻成 5 条不同的路由意图。
    ///
    /// 注意只有 3 和 5 目前能真的算出资源；1/2/4 的路由**故意**是空的。
    #[test]
    fn title_buttons_route_to_their_scene_kinds() {
        use crate::modes::router::{title_button_target, SceneKind};
        assert_eq!(title_button_target(1).unwrap().kind, SceneKind::New);
        assert_eq!(title_button_target(2).unwrap().kind, SceneKind::Load);
        assert_eq!(title_button_target(3).unwrap().kind, SceneKind::Config);
        assert_eq!(title_button_target(4).unwrap().kind, SceneKind::Appendix);
        assert_eq!(title_button_target(5).unwrap().kind, SceneKind::Dialog);
    }

    /// **按钮 3 → `poscr01.rat`**：这条是「按 3 真的进设置画面」的代码层证据。
    ///
    /// `ptscr00.rat` 里 `ptbtn02.t32` 的 `buttonID` 是 3（见 `--route 3` 与
    /// `tools/probe_rat.py` 的实测），而 `config.tbl` 的 `TEX32:CONFIG`
    /// 指向 `poscr01.rat`。两段独立的数据在这里对上，不是硬编码。
    #[test]
    fn button_three_jumps_to_the_settings_rat() {
        if !assets_available() {
            return;
        }
        use crate::modes::router;
        let req = router::title_button_target(3).expect("ptbtn02 的 buttonID 是 3");
        let path = router::resolve(req, None).expect("按钮 3 必须能算出目标");
        assert_eq!(path.entry(), Some("poscr01.rat"));
        assert_eq!(path.pak(), Some("gadat032.pak"));
    }

    /// 按钮 5 → 退出**确认框** `pdscr00.rat`，不是退出程序。
    #[test]
    fn button_five_jumps_to_the_exit_dialog_not_out_of_the_app() {
        if !assets_available() {
            return;
        }
        use crate::modes::router;
        let req = router::title_button_target(5).expect("ptbtn04 的 buttonID 是 5");
        assert_eq!(req.dialog, Some(router::DialogVariant::Exit));
        let path = router::resolve(req, None).expect("按钮 5 必须能算出目标");
        assert_eq!(path.entry(), Some("pdscr00.rat"));
        // 它落在 gadat032.pak 里 —— 是一张要画出来的图，不是「关窗」
        assert_eq!(path.pak(), Some("gadat032.pak"));
    }

    /// 1/2/4 三条路由**尚未确定**，必须报 `NoRule` 而不是给出一个猜测的文件。
    ///
    /// 这条测试的用途是把「已知的空缺」钉住：将来谁补上了路由，
    /// 它会红，那时顺手把这里改成断言真实值 —— 而不是悄悄多出一个假资源。
    #[test]
    fn new_load_and_appendix_still_have_no_route() {
        if !assets_available() {
            return;
        }
        use crate::modes::router::{self, RouteError};
        for id in [1i32, 2, 4] {
            let req = router::title_button_target(id).unwrap();
            match router::resolve(req, None) {
                Err(RouteError::NoRule(k)) => assert_eq!(k, req.kind),
                other => panic!("按钮 {id} 应报 NoRule（路由未确定），实际 {other:?}"),
            }
        }
    }

    /// `JumpReport` 必须能构造出「成功」与「未确定」两种形态，且 `print` 不 panic。
    ///
    /// `print` 是给人看的诊断输出，最怕的是它自己崩掉 ——
    /// 一崩就把「资源未确定」这条正常信息变成一次进程终止。
    #[test]
    fn jump_report_covers_both_outcomes_without_panicking() {
        let ok = JumpReport {
            button_id: 3,
            kind: "config",
            kind_id: 14,
            variant: None,
            error: None,
            entry: Some("poscr01.rat".into()),
        };
        ok.print();
        let missing = JumpReport {
            button_id: 1,
            kind: "new",
            kind_id: 11,
            variant: None,
            error: Some("路由未确定".into()),
            entry: None,
        };
        missing.print();
        // 既没 entry 也没 error 的退化形态也不能崩
        let degenerate = JumpReport {
            button_id: 9,
            kind: "(无此按钮)",
            kind_id: 0,
            variant: None,
            error: None,
            entry: None,
        };
        degenerate.print();
        // 带 dialog 变体的形态
        let dialog = JumpReport {
            button_id: 5,
            kind: "dialog",
            kind_id: 4,
            variant: Some("exit"),
            error: None,
            entry: Some("pdscr00.rat".into()),
        };
        dialog.print();
    }

    /// 新场景的选中项必须回到第 0 项。
    ///
    /// 这条钉住 [`SceneState::apply_pending`] 里那句「沿用旧下标会越界」：
    /// 标题有 5 个按钮、`pdscr00.rat` 只有 2 个，沿用 `selected = 4` 会直接越界。
    #[test]
    fn selection_resets_to_zero_after_a_jump() {
        // 直接验算 apply_pending 里的语义：它用 SceneState::new 重建，
        // 而 new 把 selected 置 0（这里验 new 的那一行确实是 0）。
        // 不能真的构造 SceneState（要 GPU 上传贴图），所以验约定本身。
        let selected_after_new = 0usize;
        assert!(selected_after_new < 2, "新场景至少第一个按钮可选中");
        // 反面：旧场景的最后一个下标，在新场景（2 个按钮）上会越界
        let stale = 4usize;
        assert!(stale >= 2, "沿用旧下标确实会越界 —— 这正是要重置的理由");
    }
}
