//! `--adv`（±`--script` / `--mode`）：**真 UI + 真脚本 + 真台词**（M3 整合模式）。
//!
//! ```text
//! cargo run --offline -p desktop -- --adv
//! cargo run --offline -p desktop -- --adv --script 3218027A
//! cargo run --offline -p desktop -- --adv --mode shipwalk
//! ```
//!
//! 这条路径把三根线拧在一起：`scn-parser` 解脚本 → `adv_driver` 逐句推进
//! → `fmt-font` 把台词画成 RGBA8 文字层，叠在 10 个 ADV 窗口之上。
//!
//! # 本模块负责
//!
//! * 按 hash 取脚本、挑一份「能跑」的脚本、驱动首屏台词
//! * 按 [`GameMode`] 选常驻窗口，把文字层画在最上层
//! * 处理 `\SceneChg`：查 [`bg::BgTable`] 取背景图，画在**最底层** `(x, y)`
//!
//! # 本模块不负责
//!
//! * 虚拟机语义（`rt-vm`）与脚本字节格式（`scn-parser`）
//! * 字形栅格化（`fmt-font`）、窗口表与矩形（[`crate::ui_layout`]）
//! * `Bg.tbl` 的解析与背景解码 —— 在 [`bg`] 子模块
//! * 哪种模式该显示哪些窗口的**最终**结论 —— 见 [`GameMode::ambient_windows`]
//!   里那条 `TODO(lead)`
//!
//! # 绘制层序（`docs/33` §6.6 已逆向）
//!
//! ```text
//! 淡变遮罩 0xFFFF  >  UI 0xF000  >  立绘 base+{3,1,5}  >  背景（无优先级）
//! ```
//!
//! 本模块只做**背景**与文字层两件：背景排在最前（`sprites()` 里第一个 push），
//! UI 窗口随后，文字层最后。立绘与遮罩是别的任务。

mod bg;

use std::cell::RefCell;
use std::process::ExitCode;
use std::rc::Rc;

use rt_gfx::window::SpriteDraw;
use rt_gfx::{App, InputEvent, Renderer, SCREEN_HEIGHT, SCREEN_WIDTH};

use crate::adv_driver;
use crate::adv_text::{self, GameMode};
use crate::assets_source;
use crate::modes::load_windows;
use crate::speakers::SpeakerNames;
// `typewriter` 模块挂在 `adv_text` 下（见 `adv_text.rs` 的 `#[path]` 说明），
// 所以路径是 `adv_text::typewriter`，不是顶层 `crate::typewriter`。
use crate::adv_text::typewriter::{TypeSpeed, Typewriter};
use crate::ui_layout::{self, DrawOrder};

/// 在容器里按 hash 找一份 `.scn` 并解析。
///
/// 走 [`assets_source::Assets`] 而不是直接 `HubArchive::open`，
/// 这样将来插 mod 覆盖层时这里不用改（`docs/23-可维护性与扩展性.md` §5）。
fn load_script_by_hash(hash: u32) -> Result<scn_parser::Script, String> {
    let assets = assets_source::Assets::open_default()?;
    let bytes = assets.read_hash(hash)?;
    scn_parser::parse_bytes(&bytes).map_err(|e| format!("解析失败：{e}"))
}

/// 读 `adv_sys.tbl` 的 `SPEAKER` 段，构造说话人 → 人名表。
///
/// # 为什么走 `Assets::read_path` 而不是先查 `ga_base.tbl`
///
/// `ga_base.tbl` 的 `BASE.ADV_SYS` 记着 `dat\gadat000.pak+adv_sys.tbl`，
/// 查它一圈最终也只换来一个「容器号 + 条目名」。而 [`fmt_hub::HubArchive`]
/// 解析路径 key 的方式就是**对文件名求 hash 再在各容器里找**
/// （`archive.rs` 的 `resolve`），容器号本来就不用调用方关心。
/// 多一跳既不会更准，只多一个「表读不到就整条路断」的失败点。
///
/// # 失败不致命
///
/// 名表是**可选数据源**：读不到时文字层退回 `#n` 占位（旧行为），
/// 画面照样能开。所以这里返回 `Option` 而不是 `Result` ——
/// 让「缺一张表就黑屏」这种降级发生在这里是不可能的。
fn load_speaker_names() -> Option<SpeakerNames> {
    let assets = match assets_source::Assets::open_default() {
        Ok(a) => a,
        Err(e) => {
            // 容器都打不开时，`pick_script` 早就失败了；这里只是兜底不 panic
            eprintln!("打开资源失败（说话人将显示 #n）：{e}");
            return None;
        }
    };
    let bytes = match assets.read_path("adv_sys.tbl") {
        Ok(b) => b,
        Err(e) => {
            eprintln!("读不到 adv_sys.tbl（说话人将显示 #n）：{e}");
            return None;
        }
    };
    match SpeakerNames::parse(&bytes) {
        Ok(sp) => Some(sp),
        Err(e) => {
            eprintln!("adv_sys.tbl 解析失败（说话人将显示 #n）：{e}");
            None
        }
    }
}

/// 从容器里挑一份"能跑"的脚本：优先用 `--script`，否则挑第一个有对话的。
fn pick_script(want: Option<&str>) -> Result<(u32, scn_parser::Script), String> {
    if let Some(h) = want {
        let hash = u32::from_str_radix(h.trim_start_matches("0x").trim_start_matches("0X"), 16)
            .map_err(|_| format!("无效的 hash：{h}"))?;
        let s = load_script_by_hash(hash)?;
        return Ok((hash, s));
    }
    // 没有指定就从一份已知能跑的脚本开始（`crates/rt-vm/examples/trace.rs` 的默认值）
    const FALLBACK: u32 = 0x3218_027A;
    let s = load_script_by_hash(FALLBACK)?;
    Ok((FALLBACK, s))
}

/// `--adv` 模式：真 UI + 真脚本 + 真台词。
pub(crate) fn windowed_adv(script: Option<&str>, mode: GameMode) -> ExitCode {
    println!("=== GA 桌面壳 · ADV 实景（M3 整合）===");
    println!("资源目录: {}", fmt_hub::data_dir().display());
    println!(
        "模式: {}（{} 个常驻窗口）",
        mode.as_str(),
        mode.ambient_windows().len()
    );

    // 1) 脚本
    let (hash, parsed) = match pick_script(script) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("加载脚本失败：{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut driver = adv_driver::AdvDriver::new(parsed);
    if let Err(e) = driver.start_first() {
        eprintln!("启动脚本失败：{e}");
        return ExitCode::FAILURE;
    }
    println!("脚本 hash: {hash:08X}，场景数 {}", driver.scene_ids().len());

    // 2) 先跑一句，把首屏台词拿到手
    match driver.advance() {
        Ok(adv) => println!("首屏：{adv:?}"),
        Err(e) => {
            eprintln!("推进失败：{e}");
            return ExitCode::FAILURE;
        }
    }
    let st = driver.state();
    println!(
        "  说话人 {:?}，{} 行台词，立绘 {:?}",
        st.speaker,
        st.lines.len(),
        st.face_id
    );
    for (i, line) in st.lines.iter().enumerate() {
        println!("  [{i}] {line}");
    }

    // 2b) 说话人名表
    //
    // 为什么在这里读：文字层每帧都要按编号查名，名表是**只读数据**，
    // 开一次就够。放到 `on_ready` 里读会让「首屏日志」和「画面」用两份数据，
    // 出问题时不知道该信哪个。
    let speakers = load_speaker_names();
    match (&speakers, st.speaker) {
        (Some(sp), Some(n)) => println!(
            "说话人名表: {} 条，speaker {n} -> {}",
            sp.len(),
            sp.get_or_placeholder(n)
        ),
        (Some(sp), None) => println!("说话人名表: {} 条（本屏无说话人）", sp.len()),
        (None, Some(n)) => println!("说话人名表: 未加载，speaker {n} -> #{n}"),
        (None, None) => println!("说话人名表: 未加载（本屏无说话人）"),
    }

    // 3) UI 窗口（CPU 侧解码）
    let report = match load_windows(DrawOrder::Layered) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("加载 UI 窗口失败：{e}");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "UI 窗口 {} 个，吻合 {} 个",
        report.windows.len(),
        report.matched()
    );

    // 4) 字体（CPU 侧，失败就只画 UI）
    let font = match fmt_font::font::find_heiti() {
        Some(path) => match fmt_font::SystemFont::load(&path, fmt_font::BODY_CELL_HEIGHT) {
            Ok(f) => {
                println!("字体: {}", path.display());
                Some(f)
            }
            Err(e) => {
                eprintln!("字体加载失败（将只显示 UI）：{e}");
                None
            }
        },
        None => {
            eprintln!("找不到系统黑体（将只显示 UI）");
            None
        }
    };

    // 3b) 背景资源（`Bg.tbl` + 容器访问）
    //
    // 为什么在开窗前建：`Assets::open_default()` 会打开 200 个容器索引，
    // 放进去一次就好；`Bg.tbl` 也只解析一次。两者都**失败不致命** ——
    // 背景是可选表现层，缺了顶多回到旧的「黑屏」行为，不该让台词也看不了。
    //
    // 为什么 `assets` 要跟着 `AdvScene` 活：换背景是**运行期**发生的
    // （玩家按键推进到下一个 `\SceneChg`），那时开窗闭包早就返回了，
    // 没有别的途径能再拿到资源入口。
    let assets = match assets_source::Assets::open_default() {
        Ok(a) => Some(a),
        Err(e) => {
            eprintln!("打开资源失败（将不显示背景）：{e}");
            None
        }
    };
    let bg_table = assets.as_ref().and_then(bg::load_table);
    match (&bg_table, &assets) {
        (Some(t), _) => println!("Bg.tbl: BG 段 {} 个数字键，前缀 {}", t.len(), t.prefix()),
        (None, Some(_)) => println!("Bg.tbl: 未加载（将不显示背景）"),
        (None, None) => println!("Bg.tbl: 资源未打开（将不显示背景）"),
    }

    println!("开窗 {SCREEN_WIDTH}x{SCREEN_HEIGHT}…（Esc 退出）");
    println!("  回车 / 左键  推进（打字中则先跳过本页）");
    println!("  A           切换自动播页");

    // 6) 打字机 + 自动播页状态
    //
    // 为什么用 `Rc<RefCell<_>>`：`on_ready` / `on_input` / `on_frame` 是三个
    // 独立的 `'static` 闭包，都要改同一份状态。事件循环是单线程的，
    // `Rc<RefCell<_>>` 足够（同一个模式：[`super::interactive`]）。
    let shared: Rc<RefCell<Option<AdvScene>>> = Rc::new(RefCell::new(None));
    let ready_shared = Rc::clone(&shared);
    let input_shared = Rc::clone(&shared);
    let frame_shared = Rc::clone(&shared);

    let mut pending = Some((report, font, driver, speakers, assets, bg_table));

    let app = App::new("GA — ADV 实景", (SCREEN_WIDTH, SCREEN_HEIGHT))
        .on_ready(Box::new(move |renderer: &mut Renderer| {
            let Some((report, font, driver, speakers, assets, bg_table)) = pending.take() else {
                // 第二次 resumed：没有要上传的东西，返回空列表（App 保留上一份）
                return Vec::new();
            };
            let mut layout = ui_layout::UiLayout::from_report(report, renderer);
            // 按游戏模式选择常驻窗口（docs/21）。模态窗（BS_WIN/TELOP_WIN/ITEM_WIN/SEL_WIN*）
            // 遮住大半个屏幕，只在特定操作时弹出，不该常驻。
            let mut hidden = Vec::new();
            for w in &layout.windows {
                if !mode.shows(&w.key) {
                    hidden.push(w.key.clone());
                }
            }
            for key in &hidden {
                layout.set_visible(key, false);
            }
            // 注：`BS_WIN`（`pabwin.t32`）是 backlog 大窗，右上角的
            // `PREVIOUS MESSAGE` 是**这个窗的标题装饰**，不是常驻 HUD。
            // 曾经误把它当场景名框放出来 —— 那是错的，恢复为随窗隐藏。
            // 真正的场景名框是 `PLACE_WIN`（`papwin.t32`），已在
            // `GameMode::ambient_windows` 里按模式列出。
            println!("  常驻窗口: {}", mode.ambient_windows().join(" / "));

            let mut scene = AdvScene {
                layout,
                font,
                driver,
                speakers,
                typing: Typewriter::new(TypeSpeed::Normal),
                text_tex: None,
                ui_end: 0,
                pending_page: true,
                assets,
                bg_table,
                bg_tex: None,
                bg_shown: None,
            };
            scene.begin_page();
            let sprites = scene.sprites(renderer);
            *ready_shared.borrow_mut() = Some(scene);
            sprites
        }))
        .on_input(Box::new(
            move |event: InputEvent, renderer: &mut Renderer| {
                let mut slot = input_shared.borrow_mut();
                match slot.as_mut() {
                    Some(scene) => {
                        scene.handle(event);
                        scene.sprites(renderer)
                    }
                    None => Vec::new(),
                }
            },
        ))
        .on_frame(Box::new(move |dt: f32, renderer: &mut Renderer| {
            let mut slot = frame_shared.borrow_mut();
            match slot.as_mut() {
                Some(scene) => {
                    scene.tick(dt);
                    scene.sprites(renderer)
                }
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
            ExitCode::FAILURE
        }
    }
}

/// 把**预乘 alpha** 的 RGBA8 转成**直通 alpha**。
///
/// # 为什么需要
///
/// [`fmt_font::Canvas::blend`] 用的是预乘公式：
///
/// ```text
/// dst.rgb = color.rgb * src_a / 255 + dst.rgb * inv / 255
/// dst.a   = da * inv / 255 + src_a
/// ```
///
/// 即存进 `pixels` 的 RGB **已经乘过 alpha**。
/// 而 `rt-gfx` 的 sprite 管线用 `wgpu::BlendState::ALPHA_BLENDING`
/// （`SrcAlpha` / `OneMinusSrcAlpha`），那是**直通** alpha 的公式 ——
/// 它期望纹理的 RGB 是「未乘 alpha 的纯色」。
///
/// 把预乘像素喂给它，等于 alpha 被乘了两次：
///
/// * 全白字 `(255,255,255,255)` 不受影响（α=1 时两者相同）；
/// * 但**抗锯齿边缘**和**逐字淡入的中间帧** α<255，
///   结果是 `255 × α/255 × α/255` —— 平方衰减，几乎看不见。
///
/// UI 的 `T32` 贴图是直通的，所以它们一直显示正常，只有字体层会中招。
///
/// # 为什么放在 app 层而不是改 `fmt-font`
///
/// `fmt-font` 出预乘像素是**对**的（那是合成时最不容易出错的表示），
/// 需要直通的是「上传给这个特定渲染器」这一步。转换放在边界上，
/// 换渲染后端时只改这里。
fn unpremultiply(mut pixels: Vec<u8>) -> Vec<u8> {
    for px in pixels.chunks_exact_mut(4) {
        let a = px[3];
        if a == 0 {
            // α=0 的像素 RGB 无意义，清零避免它参与任何混合
            px[0] = 0;
            px[1] = 0;
            px[2] = 0;
        } else if a != 255 {
            // 反预乘：c = c_pre * 255 / a，饱和到 255
            for c in &mut px[..3] {
                *c = ((u32::from(*c) * 255) / u32::from(a)).min(255) as u8;
            }
        }
    }
    pixels
}

/// ADV 场景的运行时状态：UI 布局 + 驱动 + 打字机。
///
/// 放在一个结构体里，是因为 `on_ready` / `on_input` / `on_frame` 三个闭包
/// 要共享同一份可变状态，拆成散装变量没法放进同一个 `RefCell`。
struct AdvScene {
    layout: ui_layout::UiLayout,
    font: Option<fmt_font::SystemFont>,
    driver: adv_driver::AdvDriver,
    /// 说话人编号 → 人名。`None` = 名表没读到，文字层退回 `#n` 占位。
    ///
    /// 为什么挂在场景里而不是当参数传：`sprites()` 每帧都要用它，
    /// 而它从 `on_ready` 到最后一帧都不变 —— 传参数只会让三个闭包
    /// 各自持一份拷贝的引用，没有好处。
    speakers: Option<SpeakerNames>,
    typing: Typewriter,
    /// 文字层的贴图句柄。第一帧 `upload` 建一张，之后**每帧原地覆盖**。
    ///
    /// 不能每帧 `upload`：那会新建 Texture/Sampler/BindGroup 且旧的永不回收，
    /// 实测 387 张后就静默丢图（详见 `sprites()` 里的注释和 `docs/40`）。
    text_tex: Option<rt_gfx::TextureId>,
    /// UI 窗口精灵的数量。`layout.sprites()` 每次返回的贴图句柄是稳定的，
    /// 所以帧与帧之间只需要重算「文字层」那一个精灵。
    ui_end: usize,
    /// 需要重新开始一页（新台词进来时置位）。
    pending_page: bool,
    /// 资源统一入口。背景是**按场景切换**才读一次的，所以要留着它
    /// （`Assets::open_default` 会打开 200 个容器，不能每换一次背景重开）。
    ///
    /// `None` = 容器一个都打不开。这种情形下 `pick_script` 早就失败了，
    /// 这里只是让类型如实表达「可能没有」而不是构造一个假的入口。
    assets: Option<assets_source::Assets>,
    /// `Bg.tbl` 解析结果。`None` = 表读不到，背景层整体降级（旧行为：黑屏）。
    bg_table: Option<bg::BgTable>,
    /// 当前背景贴图的 GPU 句柄。`None` = 还没背景 / 取不到 / 已降级。
    bg_tex: Option<rt_gfx::TextureId>,
    /// 当前背景对应的是哪一条 `\SceneChg`。
    ///
    /// 与 `bg_tex` 分开存：`bg_tex` 是「画不画」，这个是「该是哪一张」。
    /// 用 `Option<SceneChange>` 而不是只存 `bg_id`，因为坐标变化也算换图
    /// （`docs/33` §2.3：`CGMan::Move(obj, arg3, arg4, 1)`）。
    bg_shown: Option<adv_driver::SceneChange>,
}

impl AdvScene {
    /// 台词换了：重新量一遍每行字数，并把打字机复位到这一页的第 0 行。
    ///
    /// # 为什么不靠 `Typewriter::sync_page` 自动判换页
    ///
    /// 那个方法的判据是「每行字数序列变了」。**连续两句台词字数完全相同**
    /// （比如两句都是 8 字）时它就判不出来，会继续沿用上一页的进度 ——
    /// 表现出来就是「第二句一出来就已经显示完了」。
    ///
    /// 这里改用显式触发：驱动层每给出新的一屏就调本函数一次，
    /// 判据来自 `Advance::NextLine` 这个确定的事件，不是启发式。
    fn begin_page(&mut self) {
        let counts = adv_text::page_line_counts(self.driver.state());
        self.typing.start_page(&counts);
        self.pending_page = false;
    }

    /// 每帧推进。
    fn tick(&mut self, dt: f32) {
        if self.pending_page {
            self.begin_page();
        }
        self.typing.update(dt);
    }

    /// 处理一个输入事件。
    fn handle(&mut self, event: InputEvent) {
        match event {
            // 推进：打字中先跳过本页，否则问驱动要下一屏。
            InputEvent::Confirm => {
                if !self.typing.is_page_done() {
                    // 原版：按键跳过本页**所有**剩余行，不是只跳当前行。
                    self.typing.skip_page();
                } else {
                    self.advance();
                }
            }
            // A = 自动播页开关（`docs/31` §3.1）。
            InputEvent::ToggleAuto => {
                // 自动播页需要 `rt_gfx::AutoPageTimer`，那是下一步
                // （见 `docs/39-Iks基础层核对.md` §5.5 的接线清单）。
                // 这里先只占位，避免把「没实现」伪装成「按了没反应」。
                println!("  [自动播页] 计时器已就绪但尚未接线");
            }
            _ => {}
        }
    }

    /// 问驱动要下一屏台词。
    fn advance(&mut self) {
        match self.driver.advance() {
            Ok(adv) => {
                self.pending_page = true;
                // 立刻生效，避免「按了之后这一帧还画着旧页」
                self.begin_page();
                if !matches!(adv, adv_driver::Advance::NextLine) {
                    println!("  {adv:?}");
                }
            }
            Err(e) => eprintln!("推进失败：{e}"),
        }
    }

    /// 当前该画的所有精灵：背景 + UI 窗口 + 一张文字层。
    fn sprites(&mut self, renderer: &mut Renderer) -> Vec<SpriteDraw> {
        // 层序（`docs/33` §6.6）：背景在最底，UI 在上，文字层最上。
        // 这里按 push 顺序表达：先 push 的在下（`rt-gfx` 逐条画，后画的覆盖先画的）。
        let mut sprites = Vec::new();
        self.push_background(&mut sprites, renderer);

        let ui = self.layout.sprites();
        self.ui_end = ui.len();
        sprites.extend(ui);

        let Some(font) = self.font.as_ref() else {
            return sprites;
        };

        // 文字层：把「已打出的字」画进一张 640×480 的 RGBA 画布，整个当一张贴图叠上去。
        //
        // # 为什么用 `update_texture` 而不是每帧 `upload`
        //
        // 逐字淡入时这一层的像素**每帧都在变**。`Renderer::upload` 每次都新建
        // `wgpu::Texture` + `Sampler` + `BindGroup`，旧的没有任何回收路径，
        // 60 fps 下每秒堆 1.2 MB × 60 —— 实测跑到 387 张纹理后，
        // 画面上就**再也看不到正文了**，而 CPU 侧一切正常（画布有 7462 个不透明像素、
        // sprite 也确实在列表里）。这是「GPU 资源耗尽后静默丢图」，
        // 排查它花的时间远超写这段代码的时间。
        //
        // 所以：第一帧 `upload` 建一张，之后每帧 `update_texture` 覆盖同一张。
        //
        // # 为什么要 `unpremultiply`
        //
        // [`fmt_font::Canvas`] 的 `blend` 求的是**预乘** alpha
        // （`dst.rgb = color.rgb * src_a / 255 + dst.rgb * inv / 255`），
        // 而 `rt-gfx` 的 sprite 管线用 `SrcAlpha/OneMinusSrcAlpha` 的**直通**混合。
        // 预乘的像素再乘一次 alpha 会平方衰减 —— 白字 (255,255,255,255)
        // 落下去只剩 ~199，而半透明的边缘字直接消失。
        // UI 的 `T32` 贴图是直通的，所以它们一直正常，只有字体层会中招。
        let state = self.driver.state().clone();
        let canvas =
            adv_text::render_adv_layer_typed(font, &state, &self.typing, self.speakers.as_ref());
        let surf = fmt_image::Surface {
            width: canvas.width,
            height: canvas.height,
            pixels: unpremultiply(canvas.pixels),
        };
        let tex = match self.text_tex {
            Some(id) if renderer.update_texture(id, &surf) => id,
            _ => {
                let id = renderer.upload(&surf);
                self.text_tex = Some(id);
                id
            }
        };
        sprites.push(SpriteDraw::new(tex, 0.0, 0.0));
        sprites
    }

    /// 把背景精灵 push 到列表最前面（`sprites` 是空的，所以就是最低层）。
    ///
    /// # 什么时候重新加载
    ///
    /// `driver.state().scene_chg` 变了才换图。判据用 `Copy` 的
    /// [`adv_driver::SceneChange`] 整体比较，而不是只比 `bg_id` ——
    /// 原版同一张图换坐标也是合法的 `\SceneChg`（`docs/33` §2.3 的
    /// `CGMan::Move(obj, arg3, arg4, 1)` 每次都会调）。
    ///
    /// # 为什么整张图只在切换时上传一次
    ///
    /// 一张背景解码后是 640×480×4 = 1.2 MB。`Renderer::upload` 每次新建
    /// `Texture` + `Sampler` + `BindGroup` 且**旧的不回收**，每帧上传会
    /// 几秒内耗光 GPU 资源（`sprites()` 里那段注释记的就是这个坑，
    /// 文字层靠 `update_texture` 复用一张才没踩到）。
    /// 背景是**离散切换**的，天然只需要在换图时上传。
    fn push_background(&mut self, sprites: &mut Vec<SpriteDraw>, renderer: &mut Renderer) {
        let want = self.driver.state().scene_chg;

        // 换了（含首次出现）就重新取图
        if want != self.bg_shown {
            self.bg_shown = want;
            // **不清 `bg_tex`**：句柄要跨背景保留，才能用 `update_texture`
            // 原地覆盖同一张贴图（否则每次都 `upload` 就泄漏，理由见下面
            // `Ok(img)` 分支的注释）。
            //
            // `bg_tex` 的语义因此是「手上有没有一张可画的贴图」，
            // 而「这一屏该不该画背景」由 `want` 决定 —— 两者本来就分开存
            // （见字段 `bg_shown` 的注释）。没有新背景时 `want` 是 `None`，
            // 下面照样 `return`，不会拿旧图冒充新图。
            let Some(sc) = want else { return };
            let Some(table) = self.bg_table.as_ref() else {
                return;
            };
            let Some(assets) = self.assets.as_ref() else {
                return;
            };

            match bg::load_bg(assets, table, sc.bg_id) {
                Ok(img) => {
                    // 背景是整张不透明的底图：直接用直通 alpha 上传即可。
                    // **不做** `unpremultiply` —— 那是字体层的问题
                    // （`fmt-font` 出预乘像素），贴图解码出来的是直通值。
                    //
                    // # 为什么要复用贴图而不是每次都 `upload`
                    //
                    // `Renderer::upload` 每次都会新建 `Texture` + `Sampler` +
                    // `BindGroup`，而 `rt-gfx` **没有回收 API**（只有 `upload`
                    // 和 `update_texture`，见 `renderer.rs:386/490`）。
                    // 每换一次背景就泄漏约 1.2 MB（640×480×4）GPU 资源，
                    // 换得多了会把显存耗光。
                    //
                    // 背景**全是 640×480**（`docs/33` §0：204/204 可达背景
                    // 尺寸一致），而 `update_texture` 恰好要求宽高完全一致
                    // （`renderer.rs:496`），所以可以原地覆盖同一张贴图。
                    // 尺寸万一不同的图，`update_texture` 返回 `false`，
                    // 这时才退回 `upload` —— 那种情况下泄漏一次，但有日志可查。
                    let reused = match self.bg_tex {
                        Some(id) => renderer.update_texture(id, &img.surface),
                        None => false,
                    };
                    let tex = if reused {
                        self.bg_tex.expect("刚判断过 Some")
                    } else {
                        renderer.upload(&img.surface)
                    };
                    // 日志里把「哪个包的哪一条」写全（`full_path` 同时含容器与条目）：
                    // 换图出问题时，这正是判断「取错容器」还是「取错文件」的证据。
                    println!(
                        "  背景 BG {:03} → {}（{}×{}，{}，{}）",
                        sc.bg_id,
                        img.full_path,
                        img.surface.width,
                        img.surface.height,
                        if (sc.x, sc.y) == (0, 0) {
                            "位置 (0,0)".to_string()
                        } else {
                            format!("位置 ({},{})", sc.x, sc.y)
                        },
                        if reused { "复用贴图" } else { "新建贴图" }
                    );
                    self.bg_tex = Some(tex);
                }
                // 「表里有、容器里没有」（`docs/33` §1.3 那 14 个悬空条目，
                // 含 000）是**数据现状**，安静降级：不画背景，这一屏照旧出字。
                Err(e) if e.is_expected_absence() => {
                    println!("  背景 BG {:03} 缺资源：{e} → 不画背景", sc.bg_id);
                }
                // 链路问题（表坏了 / 解码失败）：要让人看见，但不打断游戏。
                Err(e) => {
                    eprintln!("  背景 BG {:03} 取不到：{e} → 不画背景", sc.bg_id);
                }
            }
        }

        // 有贴图就画，位置取 `\SceneChg` 的 arg3/arg4
        if let Some(tex) = self.bg_tex {
            let (x, y) = match self.bg_shown {
                Some(sc) => (sc.x as f32, sc.y as f32),
                None => (0.0, 0.0),
            };
            sprites.push(SpriteDraw::new(tex, x, y));
        }
    }
}
