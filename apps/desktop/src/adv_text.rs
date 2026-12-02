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
        let name = speaker_name(n);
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
/// ⚠ 现在只有编号到名字的**占位**实现：真实人名表还没解出来。
/// 在解出之前显示 `#n`，让"编号确实传进来了"这件事可见，
/// 而不是伪造一个名字（章程第二条：宁可交白卷也不要猜）。
fn speaker_name(n: u32) -> String {
    format!("#{n}")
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
    /// # 依据
    ///
    /// * `Story`：对话框 + 立绘框。负责人明确说"那个图层正常情况下不显示"，
    ///   只有舰内游走模式才显示 —— 所以剧情模式**不含**地点/时间 HUD。
    /// * `ShipWalk`：加上左上角那组 HUD（`PLACE_WIN` / `TIME_WIN` / `SEMICOLON`，
    ///   三个位置相邻，都在 0-250 × 0-83 区域，很可能是一组）。
    /// * `Battle` / `Cutscene`：窗口集**未逆向**，暂时返回空
    ///   —— 宁可什么都不画，也不让全屏模态窗糊住画面。
    ///
    /// `BS_WIN` / `TELOP_WIN`（6400 优先级的全屏窗）和
    /// `ITEM_WIN` / `SEL_WIN1` / `SEL_WIN2` 都是**按需弹出**的模态窗，
    /// 不属于任何模式的常驻层。
    pub fn ambient_windows(self) -> &'static [&'static str] {
        match self {
            Self::Story => &["TALK_WIN", "FACE_WIN"],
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

/// 该窗口键是否属于 ADV 常驻层（兼容旧调用）。
///
/// ⚠ 新代码请用 [`GameMode::shows`]，因为它区分模式。
pub fn is_ambient(key: &str) -> bool {
    GameMode::Story.shows(key)
}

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
