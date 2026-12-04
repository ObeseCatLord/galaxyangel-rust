//! 执行器交给上层（渲染 / 音频 / UI）的**动作**。
//!
//! 一个 [`Action`] = 「脚本要求引擎做一件可观测的事」。
//! 只有这些动作会让 [`crate::Vm::step`] 返回；赋值、标签、条件求值、
//! `\Speaker` 这类纯状态更新**不会**单独变成一条动作。

use std::fmt;

/// 脚本要求引擎执行的一次动作。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// 一段对白（`@1(` … `@@)` 块，一次返回整块的**所有行**）。
    Dialogue {
        /// 说话人编号，来自最近一次 `\Speaker(n)`。
        ///
        /// `None` = 进入本场景后还没遇到过 `\Speaker`。
        /// 实测 `\Speaker(0)` 出现 8 次，这里**如实保留 `Some(0)`** ——
        /// 0 的含义未验证（推测是「无说话人」），不做静默改写。
        speaker: Option<u32>,
        /// 正文各行，逐字节保留（Latin-1 映射的 GBK 原文），含空行与行首缩进。
        lines: Vec<String>,
    },

    /// 换小头像：`\Face(a,b,c,d)`。
    ///
    /// `docs/10` §6.1：**只有第 1 个参数是 MINIFACE 编号**（`%03d`），
    /// b/c/d 语义未知。这里只交 `a`，不猜 b/c/d。
    ShowFace {
        /// MINIFACE 区编号（`\Face` 的第 1 个实参）。
        id: u32,
        /// 立绘三槽的 FACE 号（`\Face` 的 arg2/arg3/arg4，`0` = 空槽）。
        ///
        /// ⚠ **与 `id` 分属两个段**：`id` 查 `MINIFACE`，这三槽查 `FACE`。
        /// 实测 18287 次调用：arg1 命中 MINIFACE 17792/17792、
        /// arg2/3/4 命中 FACE 13499/13499，**跨段错配 0 个**（见 `docs/33` §3.3）。
        ///
        /// 槽位顺序就是参数顺序（`sub_427660` case 17 以 `&args[1]` 为基址，
        /// 即 `a2 + 4*slot`）：`slots[0] → x-160`、`slots[1] → x+0`、`slots[2] → x+160`。
        ///
        /// 这里只做「实参原样转写」，**不含任何渲染决定** —— 画在哪由 `modes/adv` 定。
        slots: [u32; 3],
    },

    /// 播放 BGM：`\Bgm(a,b,c,d,e)`。
    PlayBgm {
        /// `docs/04` §7.3 已注明「`\BGM` 的第二个参数（`020`/`034`/`042`）对应
        /// `BGM_Axx.wav` 的编号」⇒ 取**第 2 个实参**的数值，不是第 1 个。
        ///
        /// 第 1 个实参实测只有 0/1（`0,020,3,0,0` ×261 / `1,020,3,0,0` ×110），
        /// 语义未验证，不进 [`Action`]，但可通过 [`crate::Action::Other`] 之外的
        /// 统计接口看到（见 [`crate::VmStats`]）。
        id: u32,
    },

    /// 播放语音：`\Voice(name,n)`。
    ///
    /// ⚠ **这里偏离了任务书草稿里的 `PlayVoice { id: u32 }`**：真实数据的
    /// 第 1 个实参是**文件名基名**（`GAE01002`、`GA198010_BL`、
    /// `GAE01001`，实测 10224 种不同取值），装不进 `u32`。
    /// `docs/04` §7.3 已打通链路：`\Voice(GAE01002,3)` → `GAE01002.wav` → hash。
    PlayVoice {
        /// 语音文件名基名（不含扩展名），原文保留。
        name: String,
        /// 第 2 个实参（实测 10280 次里绝大多数是 `3`，含义未验证）。
        arg2: Option<i64>,
    },

    /// 播放音效：`\Se(slot, a, b, id)`。
    ///
    /// 语义已由伪 C 钉死（`sub_41FD10` @ `0x41FD10`，见 `docs/50`）：
    /// - `arg1` = **槽号 1..7**，越界**整体跳过**（不是钳位）
    /// - `arg4` = 音效号，引擎里是 **16 位 WORD**
    /// - `arg2` / `arg3` 未确认
    ///
    /// 同一个槽内是「先停旧的、再放新的」—— 7 个槽就是 7 路并发声道，
    /// 每个槽独占一路，这是原版的并发模型。
    PlaySe {
        /// 槽号 1..7。`0` 或 `>7` 表示原版会整体跳过。
        slot: u8,
        /// 音效号（取第 4 个实参）。
        id: u32,
    },

    /// 音效状态切换：`\SeStateChg(slot)`。
    ///
    /// ⚠ **它不播放、也不停止任何声音**，只是把第 `slot` 路的
    /// 「正在播」标志清零（伪 C：`if (n && n <= 7) this[3*n + 203] = 0;`，
    /// `sub_4209D0` @ `0x4209D0`）。
    ///
    /// 那个标志正是 `\Se` 播放成功后写的 `1`。原版**不调用** `CDS::StopWave`，
    /// 所以实现侧也只能标记空闲、**不能真去停** —— 真停比原版激进。
    /// 详见 `docs/50` §二。
    SeStateChg {
        /// 槽号 1..7。越界忽略。
        slot: u8,
    },

    /// 等待：`\Wait(t)`，单位毫秒。
    ///
    /// `docs/10` §3.6 已确认 `\Wait` 用 `GetTickCount` 记账、按 Ctrl 可跳过，
    /// 参数按 `atof` 当**秒**解析（`docs/08` §1.3）。
    Wait {
        /// 毫秒数（`t * 1000`，四舍五入）。
        ms: u32,
    },

    /// 选项框：`@(ss` … `@)ss` 块。
    ///
    /// 上层把选择结果通过 [`crate::Vm::choose`] 回填，VM 据此写 `flg0000+k`
    /// （`docs/08` §6.4：选项序号 ↔ `flg0000+k` 一一对应）。
    Choice {
        /// 选项文本，按脚本里的顺序；已去掉行首尾空白。
        ///
        /// ⚠ 原文里的引号**保留**（实测选项行普遍写成 `"对天使队伸出援手！"`，
        /// 引擎的选项收集 `sub_4202C0` 是整行拷贝，没有去引号的证据）。
        options: Vec<String>,
    },

    /// 脚本级跨文件跳转：`>` / `<` 的 `->` 目标不在已装载的场景里。
    ///
    /// 触发者：`XXXX->IDSyyyy` 里 `IDSyyyy` 与 `XXXX` 都不是已装载的场景
    /// （见 [`crate::Vm`] 模块文档的解析顺序 4）。上层应当装载 `XXXX.scn`
    /// 并用 [`crate::Vm::add_script`] 追加，然后 `start("IDSyyyy")`。
    ///
    /// ⚠ 这**不是** `\SceneChg` 指令 —— `\SceneChg(3,5,0,0,0,0,0)` 的实参是纯数字，
    /// 是演出指令（handler `sub_41F460` 返回状态码 1），归入 [`Action::Other`]。
    SceneChange {
        /// 需要装载的脚本名主干（`XXXX->` 里的 `XXXX`，引擎拼成 `XXXX.scn`）。
        /// 无前缀时为 `None`。
        file: Option<String>,
        /// 目标键（通常是场景 ID，形如 `IDS1001`）。
        target: String,
    },

    /// 脚本结束：`\Exit(n)`，或文件/场景走到头。
    Exit,

    /// 已确认存在、但本 crate 没有专用 [`Action`] 的指令（演出 / 音频状态类）。
    ///
    /// 出现在这里的指令**都是 `docs/07`/`docs/08` 表里的已知指令**，只是参数
    /// 语义未验证（`\SceneChg`、`\gFade`、`\gCut`、`\RatShow`、`\Movie`、
    /// `\TimeAdd`、`\SeStateChg` …）。保留它们是为了「不丢信息」：
    /// 上层可以选择忽略，也可以自己按参数解释。
    Other {
        /// 指令名，**规范化成大写**（便于匹配）。
        name: String,
        /// 每个实参的**原文**（保留前导零，如 `020`），按出现顺序。
        args: Vec<String>,
    },

    /// 认不出来的东西：`Stmt::Raw`（除裸 `/`）、或不在 37 条指令表里的 `\Name`。
    ///
    /// 按任务书要求：产生动作并记录，**绝不 panic、绝不静默跳过**。
    Unknown {
        /// 认不出来的名字/原文。
        /// - 未识别的指令：指令名原文（保留大小写）
        /// - `Stmt::Raw`：整行原文（例如 `\` + 两个 GBK 字节）
        name: String,
        /// 实参原文；`Stmt::Raw` 恒为空。
        args: Vec<String>,
    },
}

impl Action {
    /// 动作种类名（统计与日志用，稳定不随字段变化）。
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Dialogue { .. } => "Dialogue",
            Self::ShowFace { .. } => "ShowFace",
            Self::PlayBgm { .. } => "PlayBgm",
            Self::PlayVoice { .. } => "PlayVoice",
            Self::PlaySe { .. } => "PlaySe",
            Self::SeStateChg { .. } => "SeStateChg",
            Self::Wait { .. } => "Wait",
            Self::Choice { .. } => "Choice",
            Self::SceneChange { .. } => "SceneChange",
            Self::Exit => "Exit",
            Self::Other { .. } => "Other",
            Self::Unknown { .. } => "Unknown",
        }
    }

    /// 是不是 `Exit`。
    pub const fn is_exit(&self) -> bool {
        matches!(self, Self::Exit)
    }

    /// 是不是 `Unknown`（认不出来的东西）。
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown { .. })
    }

    /// 对白的正文行数（非对白恒为 0）。
    pub fn dialogue_line_count(&self) -> usize {
        match self {
            Self::Dialogue { lines, .. } => lines.len(),
            _ => 0,
        }
    }
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dialogue { speaker, lines } => {
                write!(f, "Dialogue(speaker={speaker:?}, {} 行)", lines.len())
            }
            Self::ShowFace { id, slots } => {
                // 三槽全空时只报小头像，否则把立绘槽一起打出来 ——
                // 立绘没出现时，一眼能看出是「脚本没给」还是「我们没画」。
                if slots == &[0, 0, 0] {
                    write!(f, "ShowFace({id})")
                } else {
                    write!(f, "ShowFace({id};立绘 {},{},{})", slots[0], slots[1], slots[2])
                }
            }
            Self::PlayBgm { id } => write!(f, "PlayBgm({id})"),
            Self::PlayVoice { name, arg2 } => write!(f, "PlayVoice({name},{arg2:?})"),
            Self::PlaySe { slot, id } => write!(f, "PlaySe(槽{slot},{id})"),
            Self::SeStateChg { slot } => write!(f, "SeStateChg(槽{slot})"),
            Self::Wait { ms } => write!(f, "Wait({ms}ms)"),
            Self::Choice { options } => write!(f, "Choice({} 项)", options.len()),
            Self::SceneChange { file, target } => match file {
                Some(name) => write!(f, "SceneChange({name}->{target})"),
                None => write!(f, "SceneChange({target})"),
            },
            Self::Exit => f.write_str("Exit"),
            Self::Other { name, args } => write!(f, "Other({name},{})", args.len()),
            Self::Unknown { name, args } => write!(f, "Unknown({name:?},{})", args.len()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_covers_every_variant() {
        // 每个变体一个样本，确保 kind() 没漏
        let samples = [
            Action::Dialogue {
                speaker: None,
                lines: vec![],
            },
            Action::ShowFace {
                id: 1,
                slots: [0, 0, 0],
            },
            Action::PlayBgm { id: 20 },
            Action::PlayVoice {
                name: "GAE01002".into(),
                arg2: Some(3),
            },
            Action::PlaySe { slot: 1, id: 900 },
            Action::SeStateChg { slot: 1 },
            Action::Wait { ms: 1000 },
            Action::Choice { options: vec![] },
            Action::SceneChange {
                file: Some("0100".into()),
                target: "IDS1001".into(),
            },
            Action::Exit,
            Action::Other {
                name: "GCUT".into(),
                args: vec!["1".into()],
            },
            Action::Unknown {
                name: "raw".into(),
                args: vec![],
            },
        ];
        let kinds: Vec<&str> = samples.iter().map(Action::kind).collect();
        assert_eq!(
            kinds,
            vec![
                "Dialogue",
                "ShowFace",
                "PlayBgm",
                "PlayVoice",
                "PlaySe",
                // `\SeStateChg` 与 `\Se` 是两个不同指令（`docs/50`）：
                // 前者只清音效槽状态、不出声，所以必须有独立的 kind。
                "SeStateChg",
                "Wait",
                "Choice",
                "SceneChange",
                "Exit",
                "Other",
                "Unknown"
            ]
        );
        assert!(samples[9].is_exit());
        assert!(samples[11].is_unknown());
        assert_eq!(samples[0].dialogue_line_count(), 0);
    }
}
