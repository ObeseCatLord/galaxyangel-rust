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
//! # 关键实现决策（都有实证，逐条写在代码里）
//!
//! 1. **场景体在执行前先「摊平」成线性指令流**（[`instr`]）。条件块被编译成
//!    「条件假 → 跳到 body 之后」，因此 `Cond` 的嵌套、以及跳进条件块内部
//!    这类真实数据里存在的情形（实测 57 次）都自然成立。
//! 2. **标签表在 `new()` 时从场景 body 里扫出来**（`Stmt::Label`）。真实引擎用
//!    `IIDX` 索引，但 `docs/08` §4.3 已用 5 个标签的字节偏移逐一验证过「扫标签
//!    等价的只有查表」，所以本 crate 先按「扫标签」实现（任务书允许的简化）。
//! 3. **`->` 跳转按「目标存在性」解析**：`XXXX->IDS1001` 里 `IDS1001` 若在本
//!    `Script` 里就是同文件跳场景（真实数据里 `->` 的绝大多数），否则视为
//!    **跨文件**，产生 [`Action::SceneChange`] 并结束本文件的执行 —— 因为
//!    跨文件意味着引擎要换 buffer，本 crate 只持有一份 `.scn`。
//! 4. **先不做随机与用户输入**：`\GetRand` / `\RandJump` 归入 [`Action::Other`]。
//!    选项由 [`Vm::choose`] 显式告知，VM 据此写 `flg0000+k`（`docs/08` §6.4）。
//!
//! # 实测数据支撑（318 个真实 `.scn`，见 `tests/real_data.rs`）
//!
//! | 观测 | 数量 |
//! |---|---:|
//! | 场景块 | 787（唯一 ID 787，无重名） |
//! | 指令种类 | 24 种出现在 `Stmt::Command`（共 37 条已知，其余 13 条本作不用） |
//! | `Stmt::Raw` 变体 | 仅 2 种：裸 `/`（47，本 crate 当 return 实现）、`\`+GBK（56，当 Unknown） |
//! | 选项块 | 257，全部以 `\SelStart(0)` 开头，文本项 1~5 条 |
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
//! assert!(matches!(vm.step().unwrap(), Action::Exit));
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
pub use stats::VmStats;
pub use vm::{Frame, Limits, Vm};
