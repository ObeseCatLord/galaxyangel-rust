//! 错误类型。
//!
//! 设计原则：**执行期的「认不出」不是错误**。认不出来的语句变成
//! [`crate::Action::Unknown`]，脚本继续跑（任务书要求「不要 panic」）。
//! 这里只表达「VM 无法继续」的三种情况。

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
    /// 单次 [`crate::Vm::step`] 内的语句配额用尽（防御死循环）。
    ///
    /// 正常脚本不会触发：每次 `step` 默认最多执行 [`crate::Limits::default`] 条指令。
    /// 触发说明脚本里存在 `:L1 >L1` 这类**纯空转循环**（真实数据里没有）。
    StepLimitExceeded {
        /// 本次 `step` 已执行的指令数。
        executed: u32,
        /// 当时的场景 ID。
        scene: String,
        /// 当时的程序计数器。
        pc: usize,
    },
    /// 调用栈超过上限（`<L` 递归失控）。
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
                "单步配额 {executed} 条指令用尽（场景 {scene}，pc {pc}）——疑似空转循环"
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
