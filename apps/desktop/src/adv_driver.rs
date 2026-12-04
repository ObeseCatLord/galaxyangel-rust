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

/// `\SceneChg(...)` 里本层要用的三个值。
///
/// # 为什么只留这三个
///
/// 原语是 7 个实参，`docs/33` §3 已逐参逆向。本任务只做到「换背景图」，
/// 所以只保留绘制背景需要的：
///
/// | 实参 | 语义 | `docs/33` 依据 |
/// |---|---|---|
/// | 1 | 过渡种类（`1` 淡入型 / `3` 瞬切型） | §3.1，本任务**故意丢弃**（不做过渡动画） |
/// | 2 | BG 号 | §3 表，`"%03d"` 归一化后 1306/1306 命中 |
/// | 3 | BG X | §2.3，`CGMan::Move(obj, arg3, arg4, 1)` |
/// | 4 | BG Y | §2.3 同上 |
/// | 5–7 | 立绘三槽 | §3.2，本任务不处理 |
///
/// # 为什么 `bg_id` 是 `u32`、坐标是 `i32`
///
/// BG 号是表的键，本质是下标，负数没有意义；坐标来自
/// `CGMan::Move(cgman, obj, x, y, 1)`，那个函数的形参是有符号的。
/// 实测 1306 次里 arg3/arg4 **全是 0**（§2.3），但这里仍然如实保存 ——
/// 写死 0 就等于把「参数已经接上」这件事变成假的。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneChange {
    /// BG 号（`Bg.tbl:[BG]` 的键，查表前由调用方补零成 3 位十进制）。
    pub bg_id: u32,
    /// 背景左上角 X（`\SceneChg` 第 3 参）。
    pub x: i32,
    /// 背景左上角 Y（`\SceneChg` 第 4 参）。
    pub y: i32,
}

/// 把一个实参原文解析成整数。
///
/// # 为什么不能直接 `parse::<i64>()`
///
/// `rt_vm::Vm` 交出来的实参原文来自 `Arg::Int/Float/Time/Word/Raw` 五种之一
/// （见 `crates/rt-vm/src/vm.rs` 的 `arg_raw`），所以同一个位置的字符串可能是
/// `"530"`、`"005"`（保留前导零）、`"3.0"` 甚至任何 `Word`/`Raw` 文本。
/// 直接 `parse` 会把后两种整体判死，而它们在这个游戏里**并没有出现过** ——
/// 但「没出现过」不等于「不能出现」，所以按「先整数、再浮点截断」两级解析，
/// 都失败才返回 `None`，由调用方决定降级。
fn parse_arg_int(s: &str) -> Option<i64> {
    let s = s.trim();
    if let Ok(v) = s.parse::<i64>() {
        return Some(v);
    }
    // "3.0" / "1.0s" 这类：取前导的数字/符号/小数点部分当浮点
    let head: String = s
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '+' || *c == '.')
        .collect();
    head.parse::<f64>().ok().map(|f| f as i64)
}

/// 从 `\SceneChg` 的实参原文里取出 [`SceneChange`]。
///
/// # 降级规则（都不 panic）
///
/// * 实参不足 2 个 → `None`（连 BG 号都没有，无从下手）
/// * BG 号不是非负整数 → `None`（`u32` 装不下的值一律不要）
/// * X / Y 缺失或解析不出 → 按 **0**（`docs/33` §2.3 实测 1306/1306 全 0，
///   缺失时退回 0 与实测分布一致）
fn parse_scene_chg(args: &[String]) -> Option<SceneChange> {
    let bg_id = u32::try_from(parse_arg_int(args.get(1)?)?).ok()?;
    let coord = |i: usize| -> i32 {
        args.get(i)
            .and_then(|s| parse_arg_int(s))
            .and_then(|v| i32::try_from(v).ok())
            .unwrap_or(0)
    };
    Some(SceneChange {
        bg_id,
        x: coord(2),
        y: coord(3),
    })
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
    /// 最近一次 `\SceneChg` 指定的背景。
    ///
    /// `None` = 本脚本还没遇到过 `\SceneChg`（开场就没有背景指令的情形）。
    /// 调用方负责把它换算成像素 —— 驱动层**不碰文件、不碰 GPU**，
    /// 连 BG 号 → 文件名的查表都不在这里做（那是 `Bg.tbl` 的事）。
    pub scene_chg: Option<SceneChange>,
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
                    // `\SceneChg` 走的就是 `Action::Other`（见 `rt-vm/src/action.rs:92`
                    // 的说明：它不是跨文件跳转那个 `Action::SceneChange`）。
                    //
                    // 这里顺手把背景参数记下来，但仍然照旧 `side_effects += 1` ——
                    // 那条计数是既有行为，改变它会让 `--sweep` 一类统计漂移。
                    if let Action::Other { name, args } = &action {
                        if name.eq_ignore_ascii_case("SCENECHG") {
                            if let Some(sc) = parse_scene_chg(args) {
                                self.state.scene_chg = Some(sc);
                            }
                        }
                    }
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

    // ---------------------------------------------------------- \SceneChg

    /// 真实脚本形态：`\SceneChg(3,530,0,0,0,0,0)` → `bg_id = 530`。
    ///
    /// 530 是 `docs/33` 里 `>= 500`（事件 CG）那一族的样本，
    /// `Bg.tbl:[BG]` 给的是 `pjc3_01a.tbm`（**不是** `pjc530*`）。
    #[test]
    fn scene_chg_records_bg_id() {
        let src = "IDS0001:{\n\\SceneChg(3,530,0,0,0,0,0)\n@1(\n  台词\n@@)\n}/";
        let script = scn_parser::parse(src).expect("应能解析");
        let mut d = AdvDriver::new(script);
        d.start_first().expect("应能启动");
        d.advance().expect("应能推进");
        let sc = d.state().scene_chg.expect("应记下 \\SceneChg");
        assert_eq!(sc.bg_id, 530, "arg2 才是 BG 号，arg1 是过渡种类");
        assert_eq!((sc.x, sc.y), (0, 0), "实测 1306/1306 的 arg3/arg4 全 0");
    }

    /// `\SceneChg` 走的是 `Action::Other`，**不是** `Action::SceneChange`
    /// （后者是跨文件跳转）。这里顺带钉住「没有误伤 side_effects 的语义」。
    #[test]
    fn scene_chg_still_counts_as_side_effect() {
        let src = "IDS0001:{\n\\SceneChg(3,5,0,0,0,0,0)\n@1(\n  台词\n@@)\n}/";
        let script = scn_parser::parse(src).expect("应能解析");
        let mut d = AdvDriver::new(script);
        d.start_first().expect("应能启动");
        d.advance().expect("应能推进");
        assert_eq!(
            d.side_effects, 1,
            "\\SceneChg 仍要计入 side_effects（既有行为不能变）"
        );
    }

    /// 短形式 `5` 与补零形式 `005` 必须得到同一个 `bg_id`。
    ///
    /// `docs/33` §1.2：1306 次里 **619 次**写成 `5` / `11` / `28` 这种短形式，
    /// 补零是运行时（`wsprintfA("%03d")`）做的。驱动层存**整数**，
    /// 补零留给查表那一步 —— 这样两种写法天然同义。
    #[test]
    fn scene_chg_accepts_padded_and_unpadded() {
        for (arg, want) in [("5", 5u32), ("005", 5), ("066", 66), ("620", 620)] {
            let src = format!("IDS0001:{{\n\\SceneChg(3,{arg},0,0,0,0,0)\n@1(\n  台词\n@@)\n}}/");
            let script = scn_parser::parse(&src).expect("应能解析");
            let mut d = AdvDriver::new(script);
            d.start_first().expect("应能启动");
            d.advance().expect("应能推进");
            let sc = d.state().scene_chg.expect("应记下 \\SceneChg");
            assert_eq!(sc.bg_id, want, "arg2 = {arg} 应解析成 {want}");
        }
    }

    /// 实参不足不能 panic（脚本写错 / 格式异常）。
    #[test]
    fn scene_chg_with_short_args_does_not_panic() {
        // 只有 1 个实参：连 BG 号都没有
        assert!(parse_scene_chg(&["3".to_string()]).is_none());
        assert!(parse_scene_chg(&[]).is_none());
        // 有 BG 号但没有 X/Y：坐标按 0（与实测全 0 的分布一致）
        assert_eq!(
            parse_scene_chg(&["3".to_string(), "530".to_string()]),
            Some(SceneChange {
                bg_id: 530,
                x: 0,
                y: 0
            })
        );
        // 非数字不能 panic，也不能瞎填一个号
        assert!(parse_scene_chg(&["3".to_string(), "abc".to_string()]).is_none());
        // 负数 BG 号装不进 u32 → 丢弃整条，而不是变成 0 号背景
        assert!(parse_scene_chg(&["3".to_string(), "-5".to_string()]).is_none());
    }

    /// 实参原文可能是浮点/时间形态（`Arg::Float` / `Arg::Time`）。
    #[test]
    fn scene_chg_parses_non_integer_arg_forms() {
        let got = parse_scene_chg(&[
            "3.0".to_string(),
            "530.0".to_string(),
            "1.5s".to_string(),
            "-2.0".to_string(),
        ])
        .expect("浮点形态应能截断成整数");
        assert_eq!(got.bg_id, 530);
        assert_eq!(got.x, 1, "1.5s 截断成 1");
        assert_eq!(got.y, -2, "负坐标要保留符号");
    }

    /// 没遇到 `\SceneChg` 的脚本，`scene_chg` 必须是 `None`（不能凭空造背景）。
    #[test]
    fn no_scene_chg_leaves_background_unset() {
        let src = "IDS0001:{\n@1(\n  台词\n@@)\n}/";
        let script = scn_parser::parse(src).expect("应能解析");
        let mut d = AdvDriver::new(script);
        d.start_first().expect("应能启动");
        d.advance().expect("应能推进");
        assert!(d.state().scene_chg.is_none());
    }
}
