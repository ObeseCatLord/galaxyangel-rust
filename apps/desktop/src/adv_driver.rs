//! ADV 场景驱动：把 [`rt_vm::Vm`] 的动作流翻译成"画面该显示什么"。
//!
//! 这一层是**纯逻辑**——不碰 wgpu、不碰文件，只把动作转成状态。
//! 好处是能用合成脚本做单元测试，不需要真跑窗口。
//!
//! # 与原版的关系
//!
//! 原版把对话状态都存在窗口对象的 `this+NNNN` 字段里（见 `docs/10`）。
//! 这里用显式结构体表达同样的东西，语义一一对应：
//!
//! | 原版 | 这里 |
//! |---|---|
//! | 当前说话人 | [`AdvState::speaker`] |
//! | 当前对白（多行） | [`AdvState::lines`] |
//! | 立绘编号 | [`AdvState::face_id`] |
//! | 选择支 | [`AdvState::choices`] |
//! | 是否等待点击 | [`AdvState::waiting`] |
//!
//! # 编码说明
//!
//! [`rt_vm::Action::Dialogue::lines`] 是 **Latin-1 字节串**（`scn-parser` 的无损映射）。
//! 这里用 [`fmt_font::gbk::decode_script_text`] 转成 UTF-8，且**只在这里转一次**，
//! 之后全链路都是 UTF-8。

use fmt_font::gbk;
use fmt_font::layout;
use rt_vm::{Action, Vm};

/// 一屏对白最多几行（原版 `BODY_LINE_COUNT = 3`）。
pub const MAX_LINES: usize = layout::BODY_LINE_COUNT;

/// 推进一屏对白的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Advance {
    /// 前进到了新的一屏对白。
    NextLine,
    /// 有选择支要玩家选。
    Choices(Vec<String>),
    /// 脚本结束。
    End,
    /// 卡住了。附原因，以及**「当前状态无出口」**这个更具体的判定。
    ///
    /// 后者（`needs_preceding_state == true`）表示 VM 本身没出错，
    /// 只是脚本依赖的全局 flag 在当前状态全是 0 —— 例如 `7090.scn` 的
    /// `IDS0740`，它的选项中枢由前置剧情写入的 `flg0791..flg0795` 门控。
    /// 原版玩家走到那里时这些 flag 必然已置好（入边图证明），
    /// 是「逐文件冷启动」造出了原版静态不可达的全 0 状态。见 `docs/46`。
    Stalled {
        /// 人类可读的原因（含原始 VM 错误文本）。
        why: String,
        /// 是否属于「当前状态无出口、疑似缺前置剧情状态」。
        needs_preceding_state: bool,
    },
}

/// ADV 当前画面状态。
#[derive(Debug, Default, Clone)]
pub struct AdvState {
    /// 当前说话人编号（`\Speaker(n)`），`None` = 还没遇到过。
    pub speaker: Option<u32>,
    /// 当前这一屏的对白行（**UTF-8**，已按原版 46 字节规则换好行）。
    pub lines: Vec<String>,
    /// 当前立绘编号（`\Face(a,...)` 的 `a`）。
    pub face_id: Option<u32>,
    /// 选择支；非空时游戏在等玩家选。
    pub choices: Vec<String>,
    /// 是否在等玩家点击/选择。
    pub waiting: bool,
    /// 脚本是否已经结束。
    pub finished: bool,
}

impl AdvState {
    /// 当前是否有内容可显示（台词或选项）。
    ///
    /// 目前没有被调用点 —— 它是给"渲染前先判断要不要画文字层"用的，
    /// 现在恒画文字层（空白时不画任何字，开销可忽略）。保留是因为
    /// 模式切换时（战斗/过场无对话框）会用到。
    #[allow(dead_code, reason = "为无对话框的模式预留的判断")]
    pub fn ready(&self) -> bool {
        !self.lines.is_empty() || !self.choices.is_empty()
    }
}

/// 驱动一个脚本的执行，并把动作累积成画面状态。
pub struct AdvDriver {
    vm: Vm,
    state: AdvState,
    /// 已经消费掉多少条"副作用"动作（Bgm/Se/Face 等），用于统计。
    pub side_effects: usize,
}

impl AdvDriver {
    /// 用一份脚本启动。
    pub fn new(script: scn_parser::Script) -> Self {
        Self {
            vm: Vm::new(script),
            state: AdvState::default(),
            side_effects: 0,
        }
    }

    /// 追加一份脚本（跨文件跳转需要）。
    #[allow(dead_code, reason = "跨脚本跳转还没接进来")]
    pub fn add_script(&mut self, id: &str, script: scn_parser::Script) {
        self.vm.add_script(id, script);
    }

    /// 从某个场景开始。
    #[allow(dead_code, reason = "命令行目前只从第一个场景开始")]
    pub fn start(&mut self, scene_id: &str) -> rt_vm::Result<()> {
        self.vm.start(scene_id)
    }

    /// 从头开始（第一个场景）。
    pub fn start_first(&mut self) -> rt_vm::Result<()> {
        self.vm.start_first()
    }

    /// 当前画面状态。
    pub fn state(&self) -> &AdvState {
        &self.state
    }

    /// 可用场景 ID 列表。
    pub fn scene_ids(&self) -> Vec<&str> {
        self.vm.scene_ids()
    }

    /// 变量读取（调试用）。
    #[allow(dead_code, reason = "调试入口，暂未接 UI")]
    pub fn var(&self, name: &str) -> i64 {
        self.vm.var(name)
    }

    /// 设置变量（调试用）。
    #[allow(dead_code, reason = "调试入口，暂未接 UI")]
    pub fn set_var(&mut self, name: &str, v: i64) {
        self.vm.set_var(name, v)
    }

    /// 选一个选择支（`index` 从 0 开始）。
    #[allow(dead_code, reason = "选项交互还没接 UI")]
    pub fn choose(&mut self, index: usize) {
        let n = self.state.choices.len();
        if n > 0 {
            self.vm.choose(index, n);
            self.state.choices.clear();
        }
    }

    /// 一直消费动作，直到遇到需要玩家介入的东西。
    ///
    /// 途中把 `\Face` / `\Bgm` / `\Se` 等更新进状态。
    pub fn advance(&mut self) -> rt_vm::Result<Advance> {
        if self.state.finished {
            return Ok(Advance::End);
        }
        loop {
            let action = match self.vm.step() {
                Ok(a) => a,
                Err(e) => {
                    // 把"数据层死点"和"实现 bug"分开报。
                    //
                    // 单步配额用尽是**状态**问题不是**实现**问题：
                    // 脚本在「所有前置 flag 为 0」时确实没有出口，
                    // 而原版玩家走不到那个状态。所以要保留这个区分，
                    // 不能像以前那样一律吞成「卡住」。
                    let needs_preceding_state =
                        matches!(e, rt_vm::VmError::StepLimitExceeded { .. });
                    let msg = format!("{e}");
                    self.state.waiting = false;
                    return Ok(Advance::Stalled {
                        why: msg,
                        needs_preceding_state,
                    });
                }
            };
            match action {
                Action::Dialogue { speaker, lines } => {
                    if let Some(n) = speaker {
                        self.state.speaker = Some(n);
                    }
                    self.state.lines = self.layout_lines(&lines);
                    self.state.waiting = true;
                    return Ok(Advance::NextLine);
                }
                Action::Choice { options } => {
                    self.state.choices = options.iter().map(|s| self.decode(s)).collect();
                    self.state.waiting = true;
                    return Ok(Advance::Choices(self.state.choices.clone()));
                }
                Action::ShowFace { id } => {
                    self.state.face_id = Some(id);
                    self.side_effects += 1;
                }
                Action::Exit => {
                    self.state.finished = true;
                    self.state.waiting = false;
                    return Ok(Advance::End);
                }
                Action::PlayBgm { .. }
                | Action::PlaySe { .. }
                | Action::PlayVoice { .. }
                | Action::Wait { .. }
                | Action::Other { .. }
                | Action::Unknown { .. }
                | Action::SceneChange { .. } => {
                    self.side_effects += 1;
                }
            }
        }
    }

    /// 把一个 Latin-1 字节串解成 UTF-8，并按原版规则换行。
    ///
    /// # 为什么用 `text_to_bytes` 而不是 `as_bytes()`
    ///
    /// `scn-parser` 把原始字节 0xD6 存成 `char` U+00D6。若直接 `s.as_bytes()`，
    /// Rust 会把它**重新编码成 UTF-8** `[0xC3, 0x96]`，GBK 解码器拿到的就不是
    /// 原始字节了 —— 症状是台词显示成 `脰脮脫脷`（GBK 字节被当 UTF-8 又转了一次）。
    /// `text_to_bytes` 才是正确的逆运算：把 `char` U+00D6 还原回单字节 0xD6。
    fn layout_lines(&self, raw: &[String]) -> Vec<String> {
        let mut out = Vec::new();
        for line in raw {
            let bytes = match scn_parser::text_to_bytes(line) {
                Some(b) => b,
                None => {
                    // 不是本 crate 的 Latin-1 映射（例如测试里传进来的真 UTF-8）
                    line.as_bytes().to_vec()
                }
            };
            let (text, _offsets) = gbk::decode_script_text(&bytes);
            // 按原版 46 字节规则换行；结果可能超过 3 行，只取前 3 行（一屏）
            for wrapped in layout::wrap_to_strings(&text, layout::LINE_BYTES) {
                if out.len() >= MAX_LINES {
                    return out;
                }
                out.push(wrapped);
            }
        }
        out
    }

    /// 解一行（用于选项等短文本）。
    fn decode(&self, raw: &str) -> String {
        let bytes = match scn_parser::text_to_bytes(raw) {
            Some(b) => b,
            None => raw.as_bytes().to_vec(),
        };
        gbk::decode_script_text(&bytes).0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialogue_reaches_state() {
        // 真实格式（见 `scn-parser` 的 parser.rs 测试）：
        //   IDS0001:{\n@1(\n  正文\n@@)\n}/
        let src = "IDS0001:{\n\\Speaker(3)\n@1(\n  你好，世界。\n@@)\n}/";
        let script = scn_parser::parse(src).expect("应能解析");
        let mut d = AdvDriver::new(script);
        d.start_first().expect("应能启动");
        let adv = d.advance().expect("应能推进");
        assert!(matches!(adv, Advance::NextLine), "got {adv:?}");
        assert_eq!(d.state().speaker, Some(3));
        assert!(!d.state().lines.is_empty(), "应该有台词");
    }

    #[test]
    fn exit_marks_finished() {
        let src = "IDS0001:{\n\\Exit\n}/";
        let script = scn_parser::parse(src).expect("应能解析");
        let mut d = AdvDriver::new(script);
        d.start_first().expect("应能启动");
        let adv = d.advance().expect("应能推进");
        assert!(matches!(adv, Advance::End), "got {adv:?}");
        assert!(d.state().finished);
        // 结束后再推进仍然返回 End，不会重跑
        assert!(matches!(d.advance().unwrap(), Advance::End));
    }

    #[test]
    fn lines_are_utf8_after_layout() {
        // 「你好」的 GBK 是 C4 E3 BA C3。scn-parser 把每个字节映射成一个 char，
        // 所以脚本源里要写 U+00C4 U+00E3 U+00BA U+00C3（Latin-1 映射）。
        // 走 layout_lines 后必须还原成正常汉字「你好」。
        let src = "IDS0001:{\n@1(\n\u{C4}\u{E3}\u{BA}\u{C3}\n@@)\n}/";
        let script = scn_parser::parse(src).expect("应能解析");
        let mut d = AdvDriver::new(script);
        d.start_first().expect("应能启动");
        d.advance().expect("应能推进");
        let lines = &d.state().lines;
        assert!(!lines.is_empty(), "应该有对白行");
        assert_eq!(lines[0], "你好", "GBK -> UTF-8 应还原成汉字");
    }
}
