//! 错误类型。
//!
//! 设计原则：**执行期的「认不出」不是错误**。认不出来的语句变成
//! [`crate::Action::Unknown`]，脚本继续跑（任务书要求「不要 panic」）。
//! 这里只表达「VM 无法继续」的情况。
//!
//! # 为什么这里**没有**「死循环」这个错误
//!
//! 曾经有过一个 [`VmError::StalledLoop`]（回到同一个 `(场景, pc)` 且期间无变量
//! 写入 ⇒ 判定死循环）。**已删除**：原版引擎没有任何死循环检测（`docs/42` §4），
//! 那个判定是我方发明的；而且它的判据不成立（执行状态不止「变量」，还有跨场景的
//! 门控标志、玩家是否按键），在真实数据上把一个合法状态判成了致命错误
//! （`7090.scn` 的 `IDS0740`）。
//!
//! 删除后 `--sweep` 的结论**没变**（仍是 316/317，`7090.scn` 跑不完）：那个场景
//! 在变量全 0 的冷启动前提下确实没有出口，原版同样会一直转。删除的目的**不是**
//! 让数字变好看，而是不替原版发明「什么时候算卡死」。
//! 详见 [`crate::Vm::step`] 的文档与 `docs/45-对白块单位结论.md`。

use std::fmt;

/// VM 的错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmError {
    /// 找不到要启动的场景 ID。
    SceneNotFound {
        /// 被请求的场景 ID。
        id: String,
        /// 本文件里可用的场景 ID（最多列 8 个，避免报错信息爆炸）。
        available: Vec<String>,
    },
    /// 跳转/调用的目标既不是本地标签，也不是可解析的场景。
    TargetNotFound {
        /// 原始跳转目标原文。
        target: String,
        /// 当前场景 ID。
        scene: String,
    },
    /// 单次 [`crate::Vm::step`] 内的语句配额用尽。
    ///
    /// 这是**开发期的兜底**，不是原版的机制：原版没有这条上限，也不会有
    /// 「疑似死循环」的判定。保留它只是为了「坏数据不许把进程卡死」这条
    /// 工程要求，且配额（默认 100 万条）远大于真实数据里任何一段无动作指令流。
    StepLimitExceeded {
        /// 本次 `step` 已执行的指令数。
        executed: u32,
        /// 当时的场景 ID。
        scene: String,
        /// 当时的程序计数器。
        pc: usize,
    },
    /// 调用栈超过上限（`<L` 递归失控）。
    ///
    /// 同 [`Self::StepLimitExceeded`]：只为「不许崩溃」存在，不是原版语义。
    CallDepthExceeded {
        /// 上限。
        limit: usize,
        /// 当前场景 ID。
        scene: String,
    },
}

impl fmt::Display for VmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SceneNotFound { id, available } => {
                write!(f, "找不到场景 {id:?}；本文件可用场景：{available:?}")
            }
            Self::TargetNotFound { target, scene } => {
                write!(f, "场景 {scene} 里的跳转目标 {target:?} 解析不到")
            }
            Self::StepLimitExceeded {
                executed,
                scene,
                pc,
            } => write!(
                f,
                "单步配额 {executed} 条指令用尽（场景 {scene}，pc {pc}）——\
                 当前状态无出口（疑似缺少前置剧情状态）"
            ),
            Self::CallDepthExceeded { limit, scene } => {
                write!(f, "调用栈超过 {limit} 层（场景 {scene}）")
            }
        }
    }
}

impl std::error::Error for VmError {}

/// 本 crate 的 `Result` 别名。
pub type Result<T> = std::result::Result<T, VmError>;
