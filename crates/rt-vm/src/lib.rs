//! 《银河天使》初代 `.scn` 脚本**执行器**（VM）。
//!
//! 把 [`scn_parser`] 解析出的 AST 变成一台可单步驱动的状态机，每次
//! [`Vm::step`] 向前执行到「下一条能产生 [`Action`] 的语句」为止。
//!
//! > **本 crate 是纯逻辑**：不依赖 wgpu / winit / 音频库，只依赖 `scn-parser`。
//! > 渲染、音频、UI 由上层根据 [`Action`] 自己做。
//!
//! # 语义依据
//!
//! 全部控制流语义来自 `docs/08-脚本控制流.md`（IDA 逆向 + 313 个真实脚本统计），
//! 本 crate **不自创语义**。逐条对应关系：
//!
//! | 语法 | 语义 | 依据 |
//! |---|---|---|
//! | `>Lxxxx` | goto（不压栈） | `sub_41F0A0` @ `0x41F0A0` |
//! | `<Lxxxx` | call（压返回帧后 goto） | `sub_41F1D0` @ `0x41F1D0` |
//! | 裸 `/` | return（弹帧） | `sub_41EC60` @ `0x41EC60` |
//! | `}/` | 场景块结束 | `sub_41EF20` @ `0x41EF20` |
//! | `}`（执行期） | 空操作 | `sub_421D00` 的 `case '}'` |
//! | 条件 `[ e ]{ }` | 假时整块跳过，**无 else** | `sub_41ED80` @ `0x41ED80` |
//! | 多行条件 | 隐式 AND | `0x41EE45` 的 `jbe` 循环 |
//! | `:Lxxxx` | 执行期空操作（只作跳转目标） | `docs/08` §2.1 表下注 |
//!
//! # 三个关键实现决策（都有实证）
//!
//! ## 1. 场景体在执行前「摊平」成线性指令流（[`Program`]）
//!
//! 条件块被编译成「条件假 → 跳到 body 之后」，与引擎的「前向扫描 `[`+1 / `}`-1」
//! 同构。免费获得两个真实数据里确实存在的能力：**跳进条件块内部**（实测 57 次）
//! 与**掉出条件块**。
//!
//! ## 2. 标签表从场景 body 扫 `Stmt::Label`（不用 IIDX）
//!
//! 真实引擎查 `IIDX`（`名字\0十进制偏移\0` 流）。`docs/08` §4.3 已用 5 个标签的
//! 字节偏移逐一验证过「扫标签等价于查表」，所以本 crate 按任务书允许的简化实现。
//! 实测 318 个脚本共 **726 个不同标签，0 个跨文件重名**（`L0690001` 里的 `069`
//! 就是文件号），所以标签可以做成全局表。
//!
//! ## 3. 一个 VM 可以装多个 `.scn`（[`Vm::add_script`]）
//!
//! 引擎的 `->` 只是**换 buffer**（`sub_41F0A0`：`load(XXXX.scn)` 后继续查同一张
//! 键值表），变量与调用栈都不动。实测支持这个模型：
//!
//! | 观测 | 数量 |
//! |---|---:|
//! | 场景 ID 全局唯一 | 787 / 787（0 重名） |
//! | `XXXX->KEY` 跳转全部可解析 | 1238 / 1238 |
//! | 无 `->` 跳转全部可解析 | 985 / 985 |
//!
//! 只装一份脚本时，跳不出去的目标会变成 [`Action::SceneChange`] 交给上层；
//! 装了全部脚本时则**直接穿过去执行**（这才是引擎的真实行为）。
//!
//! # 快速上手
//!
//! ```
//! use rt_vm::{Action, Vm};
//!
//! let src = "IDS0001:{\r\nw001 = 1\r\n@1(\r\n你好。\r\n@@)\r\n\\Exit(0)\r\n}/\r\n";
//! let script = scn_parser::parse(src).unwrap();
//! let mut vm = Vm::new(script);
//! vm.start("IDS0001").unwrap();
//!
//! match vm.step().unwrap() {
//!     Action::Dialogue { lines, .. } => assert_eq!(lines, vec!["你好。".to_string()]),
//!     other => panic!("应当是对白，实际 {other:?}"),
//! }
//! assert_eq!(vm.var("w001"), 1);
//! // `\Exit(0)` 不终止脚本（`docs/78` §4），它只是一条普通指令，
//! // 带出参数后继续跑；跑到 `}` 才由 `Finished` 收尾。
//! assert!(matches!(vm.step().unwrap(), Action::Exit { n: 0 }));
//! assert!(matches!(vm.step().unwrap(), Action::Finished));
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod action;
pub mod error;
pub(crate) mod instr;
pub mod stats;
pub mod vm;

pub use action::Action;
pub use error::{Result, VmError};
pub use instr::{Instr, Program};
pub use stats::VmStats;
pub use vm::{is_known_command, Frame, Limits, SceneKey, Vm, KNOWN_COMMANDS};

/// 真值判定别名：「把 [`Action::Other`] 当作可接受动作跑到底」时用。
///
/// 单独开一个函数而不是常量，是为了让调用方的意图写在代码里：
/// 真实跑剧情时 [`Action::Other`] 表示「演出指令，上层可以忽略或实现」，
/// 但**它绝不是失败**。
pub const fn is_acceptable(action: &Action) -> bool {
    !action.is_unknown()
}
