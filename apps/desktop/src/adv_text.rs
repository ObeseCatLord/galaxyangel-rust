//! ADV 文字层：把 [`AdvState`](crate::adv_driver::AdvState) 画成一张全屏 RGBA8 纹理。
//!
//! # 为什么不改 `rt-gfx`
//!
//! `rt-gfx` 的 [`SpriteDraw`](rt_gfx::SpriteDraw) 只有 `(texture, x, y)`，尺寸取贴图自身。
//! 文字是**动态内容**——每句台词都要重新光栅化。最省事且不污染 `rt-gfx` 的做法：
//!
//! 1. 用 `fmt-font` 在一张 **640×480 透明画布**上画字
//! 2. 把这张画布当作一张普通贴图上传
//! 3. 画在所有 UI 窗口**之后**（最上层）
//!
//! 代价是每句台词要重传一次 640×480 纹理（约 1.2 MB）。
//! M3 阶段完全可以接受；后续若成瓶颈，可以只画正文框那块（504×134，约 270 KB），
//! 或改成字形图集 + 逐字 sprite。**先正确，再快。**
//!
//! # 与原版的一致性
//!
//! 坐标、行距、字号全部来自 `fmt-font::layout` 的常量，那些常量有 IDA 证据：
//!
//! | 常量 | 值 | 证据 |
//! |---|---|---|
//! | `BODY_X` | 144 | `docs/10` §2 |
//! | `BODY_Y` | 384 | `docs/10` §2 |
//! | `BODY_LINE_HEIGHT` | 24 | `docs/10` §2 |
//! | `BODY_CELL_HEIGHT` | 20 | `CreateFontA(cHeight=-20)` @ `0x40EE0D` |
//! | `NAME_X / NAME_Y` | 172 / 349 | `docs/10` §2 |

use fmt_font::layout;
use fmt_font::render::{self, Canvas};
use fmt_font::SystemFont;
use rt_gfx::{SCREEN_HEIGHT, SCREEN_WIDTH};

use crate::adv_driver::AdvState;

/// 超采样倍数：字形按 2 倍光栅化再缩小，边缘更平滑。
///
/// 排版几何仍按 1 倍算（`docs/20` 的陷阱：直接除以倍数会逐字漂移）。
const SUPERSAMPLE: u32 = 2;

/// 绘制缩放：1.0 = 原版像素尺寸。
const DRAW_SCALE: f32 = 1.0;

/// 把当前 ADV 状态画成一张 640×480 的 RGBA8 纹理（透明底）。
///
/// 返回的 [`Canvas`] 的 `pixels` 是 RGBA8（非预乘 alpha），
/// 可直接作为纹理上传。
pub fn render_adv_layer(font: &SystemFont, state: &AdvState) -> Canvas {
    render_adv_layer_with(font, state, None)
}

/// 带说话人名表的版本。
///
/// `speakers` 为 `None` 时退回 `#n` 占位（旧行为）；
/// 传了名表就显示真实人名（例如 `#2` → 「梅尔优」）。
///
/// # 为什么做成参数而不是全局状态
///
/// 名表来自 `adv_sys.tbl`，是**数据**。做成参数让无 GPU／无资源的
/// 测试也能跑（传 `None`），不必为了画一行字去读容器。
pub fn render_adv_layer_with(
    font: &SystemFont,
    state: &AdvState,
    speakers: Option<&crate::speakers::SpeakerNames>,
) -> Canvas {
    let mut canvas = Canvas::new(SCREEN_WIDTH, SCREEN_HEIGHT);

    if state.finished {
        return canvas;
    }

    // 正文：最多 3 行，从 (144, 384) 开始，行距 24
    if !state.lines.is_empty() {
        // 进入这里时 state.lines 已经是"按 46 字节换好行"的结果，
        // 再 wrap 一次是因为 draw_lines 需要 layout::Line（带字色分组）。
        let mut lines = Vec::new();
        for text in state.lines.iter().take(layout::BODY_LINE_COUNT) {
            let mut wrapped = layout::wrap(text, layout::LINE_BYTES);
            lines.append(&mut wrapped);
            if lines.len() >= layout::BODY_LINE_COUNT {
                break;
            }
        }
        render::draw_lines(
            &mut canvas,
            font,
            &lines,
            (layout::BODY_X as i32, layout::BODY_Y as i32),
            layout::BODY_LINE_HEIGHT as i32,
            SUPERSAMPLE,
            DRAW_SCALE,
        );
    }

    // 说话人名字：原版在 (172, 349)
    if let Some(n) = state.speaker {
        let name = speaker_name(n, speakers);
        let name_lines = layout::wrap(&name, layout::LINE_BYTES);
        render::draw_lines(
            &mut canvas,
            font,
            &name_lines,
            (layout::NAME_X as i32, layout::NAME_Y as i32),
            layout::BODY_LINE_HEIGHT as i32,
            SUPERSAMPLE,
            DRAW_SCALE,
        );
    }

    canvas
}

/// 说话人编号 → 显示名。
///
/// # 数据来源（2026-12-03 解出）
///
/// `ga_base.tbl:BASE.ADV_SYS` → `adv_sys.tbl` 的 `SPEAKER` 段，70 条。
/// 键是 3 位十进制字符串，值是 GBK 人名。见 [`crate::speakers`]。
///
/// # 为什么保留占位分支
///
/// 名表可能缺号（脚本里出现了表里没有的编号）。这时显示 `#n`
/// 比显示空白好 —— 至少能看出"编号确实传进来了"，
/// 而不是伪造一个名字（章程第二条：宁可交白卷也不要猜）。
fn speaker_name(n: u32, speakers: Option<&crate::speakers::SpeakerNames>) -> String {
    match speakers {
        Some(sp) => sp.get_or_placeholder(n),
        None => format!("#{n}"),
    }
}

/// 游戏的四个模式（负责人说明，见 `docs/21-游戏模式与状态机.md`）。
///
/// 游戏不是"一条 ADV 线"，而是四种模式互相切换，共用同一套资源，
/// 但 UI 布局、输入方式、渲染内容完全不同。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GameMode {
    /// 剧情：ADV 对话推进。**默认模式。**
    #[default]
    Story,
    /// 舰内游走（自由行动）：在舰船内部走动、触发事件。
    ShipWalk,
    /// 战斗。
    Battle,
    /// 过场动画。
    Cutscene,
}

impl GameMode {
    /// 该模式下常驻显示的 UI 窗口键。
    ///
    /// # ⚠ [D] 未逆向：这张表是**观察推测**，不是原版逻辑
    ///
    /// 按 `docs/00` 第二条之三的分类，本函数整体是 **D 级**：
    /// 原版「现在该显示哪些窗口」的判定逻辑还没找到，所以这里的
    /// 映射是**根据负责人描述 + 资源观察**推出来的，不是照抄。
    ///
    /// 已登记在 `docs/27-逆向缺口.md` 的 **D2**。
    /// 正解：找 `AdvUi_CreateWindows`(0x40ED80) 的调用方，
    /// 看各模式分别建了哪些窗口。线索见 `docs/22-UI分层细化.md` §7.1。
    ///
    /// **在 D2 清掉之前，不要把这个函数当成权威。**
    ///
    /// # 各窗口是什么（已用 `--dump-window` 逐张看过资源）
    ///
    /// * `TALK_WIN`（`pawwin.t32`）—— 对话框底板
    /// * `FACE_WIN`（`pafwin.t32`）—— 立绘框
    /// * `PLACE_WIN`（`papwin.t32`）—— **场景名框**。资源是一条空蓝框，
    ///   场景名文字是游戏运行时画进去的。
    /// * `TIME_WIN`（`Patwin.t32`，来自 `map.tbl`）—— **日期/曜日**控件，
    ///   资源里烤着「天」和一块品红方块。
    /// * `SEMICOLON`（`Patsc.t32`）—— 3×11 的小分隔符，夹在 `TIME_WIN` 旁。
    /// * `BS_WIN`（`pabwin.t32`）—— backlog（历史记录）大窗，
    ///   右上角的 `PREVIOUS MESSAGE` 是**这个窗的标题装饰**，不是常驻 HUD。
    /// * `TELOP_WIN` / `ITEM_WIN` / `SEL_WIN1` / `SEL_WIN2` —— 各类弹出窗。
    ///
    /// # 依据（负责人 2026-12-03 说明）
    ///
    /// 游戏有四个模式：剧情 / 舰内游走（自由行动）/ 战斗 / 过场动画。
    /// 负责人原话：「那个『天』的图层正常情况下也不是不显示的，
    /// 它是舰内游走模式才显示的」—— 所以 `TIME_WIN` 只在 `ShipWalk` 出现，
    /// 而**场景名框 `PLACE_WIN` 在剧情模式也显示**。
    ///
    /// `Battle` / `Cutscene`：窗口集**未逆向**，暂时返回空
    /// —— 宁可什么都不画，也不让全屏模态窗糊住画面。
    pub fn ambient_windows(self) -> &'static [&'static str] {
        match self {
            // 剧情：对话框 + 立绘 + **场景名框**（负责人确认场景名在剧情也显示）
            Self::Story => &["TALK_WIN", "FACE_WIN", "PLACE_WIN"],
            // 舰内游走：再加日期/曜日控件与分隔符（负责人："那个『天』的图层
            // 正常情况下不显示，是舰内游走模式才显示的"）
            Self::ShipWalk => &["TALK_WIN", "FACE_WIN", "PLACE_WIN", "TIME_WIN", "SEMICOLON"],
            Self::Battle | Self::Cutscene => &[],
        }
    }

    /// 该窗口键是否属于本模式的常驻层。
    pub fn shows(self, key: &str) -> bool {
        self.ambient_windows().contains(&key)
    }

    /// 命令行名字。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Story => "story",
            Self::ShipWalk => "shipwalk",
            Self::Battle => "battle",
            Self::Cutscene => "cutscene",
        }
    }

    /// 从命令行名字解析。
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "story" | "adv" => Some(Self::Story),
            "shipwalk" | "ship" | "walk" => Some(Self::ShipWalk),
            "battle" => Some(Self::Battle),
            "cutscene" | "movie" => Some(Self::Cutscene),
            _ => None,
        }
    }
}

/// `BS_WIN` 里 `PREVIOUS MESSAGE` 标题装饰在贴图内的矩形 `(x, y, w, h)`。
///
/// # ⚠ 目前**未使用**，保留作备用
///
/// 这是 backlog 窗的标题装饰，正常情况下跟着 `BS_WIN` 一起隐藏，
/// 不需要单独显示。保留这个常量与 `UiLayout::set_clip` 是因为
/// 「一张 T32 里有多个逻辑部件、要分别控制可见性」这种情况还会遇到
/// （见 `docs/22-UI分层细化.md`），届时直接可用。
///
/// # 怎么量出来的（不是猜的）
///
/// 用 `desktop --dump-window BS_WIN` 导出原始像素（`pabwin.t32`，523×454），
/// 再逐行统计 alpha>8 的像素：
///
/// ```text
///   y=  0  n=128  x: 390 .. 517
///   y=  1  n=129  x: 390 .. 518
///   y=  4  n=132  x: 390 .. 521     ← 标题条到 y=4 结束
///   y=  5  n=519  x:   3 .. 522     ← 底板从这里开始
/// ```
///
/// 所以标题占 `x 390..=522`（宽 133）、`y 0..=14`（高 15）。
#[allow(
    dead_code,
    reason = "backlog 标题装饰；正常随窗隐藏，保留供拆分部件时用"
)]
pub const BS_WIN_TITLE_RECT: (u32, u32, u32, u32) = (390, 0, 133, 15);

#[cfg(test)]
mod tests {
    use super::*;

    /// 字体加载失败时跳过（不制造假失败）。
    fn font() -> Option<SystemFont> {
        let path = fmt_font::font::find_heiti()?;
        SystemFont::load(path, fmt_font::BODY_CELL_HEIGHT).ok()
    }

    #[test]
    fn empty_state_draws_nothing() {
        let Some(font) = font() else { return };
        let state = AdvState::default();
        let canvas = render_adv_layer(&font, &state);
        assert_eq!(canvas.width, SCREEN_WIDTH);
        assert_eq!(canvas.height, SCREEN_HEIGHT);
        assert!(
            canvas.pixels.chunks_exact(4).all(|p| p[3] == 0),
            "空状态不应画出任何像素"
        );
    }

    #[test]
    fn dialogue_draws_pixels() {
        let Some(font) = font() else { return };
        let state = AdvState {
            lines: vec!["测试文字".into()],
            ..Default::default()
        };
        let canvas = render_adv_layer(&font, &state);
        let painted = canvas.pixels.chunks_exact(4).filter(|p| p[3] > 0).count();
        assert!(painted > 50, "应该画出文字，实际只有 {painted} 个像素");
    }

    #[test]
    fn finished_draws_nothing() {
        let Some(font) = font() else { return };
        let state = AdvState {
            lines: vec!["不该显示".into()],
            finished: true,
            ..Default::default()
        };
        let canvas = render_adv_layer(&font, &state);
        assert!(
            canvas.pixels.chunks_exact(4).all(|p| p[3] == 0),
            "结束后不应再画字"
        );
    }
}
