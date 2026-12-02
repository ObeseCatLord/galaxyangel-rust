//! 错误类型。
//!
//! 设计原则：**执行期的「认不出」不是错误**。认不出来的语句变成
//! [`crate::Action::Unknown`]，脚本继续跑（任务书要求「不要 panic」）。
//! 这里只表达「VM 无法继续」的四种情况。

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
    /// 可证明的原地打转：回到了同一个 `(场景, pc)`，且期间没有任何变量写入。
    ///
    /// **这不是 VM 的 bug**，而是脚本在「变量全 0」的状态下没有出口。
    /// 典型例子是 `ADS 0740`（hash `4232B2E3`）的宿舍闲聊中枢：
    /// `flg0791..flg0795` 门控 5 个话题，单独启动时全为 0 ⇒ 无限重扫同名标签。
    /// 这些标志位本该由更早的场景写入。详见 [`crate::Vm::step`]。
    StalledLoop {
        /// 本轮已执行的指令数。
        executed: u32,
        /// 打转发生的场景（`脚本#场景`）。
        scene: String,
        /// 打转发生的 `pc`。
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
            Self::StalledLoop {
                executed,
                scene,
                pc,
            } => write!(
                f,
                "{executed} 条指令后回到场景 {scene} 的 pc {pc} 且期间无变量变化 —— \
                 脚本在该状态下没有出口（数据层面的死点，非 VM 缺陷）"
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
