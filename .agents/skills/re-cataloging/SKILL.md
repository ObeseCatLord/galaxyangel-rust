---
name: re-cataloging
description: >-
  《银河天使》DSH 逆向建档与全函数分类索引技能（专供 DSH 主程与 DeepSeek 子代理团队使用）。
  规范：只读源码、不修改 Rust 代码；过滤 CRT 编译桩函数；结合汇编核对伪 C；按 5 个原版二进制建分类并输出 JSON + Markdown 索引与跨 DLL 桥接表。
---

# 《银河天使》全盘汇编建档与函数索引规范（DSH 团队专用）

## 1. 角色分工（主程 vs 子代理）
- **DSH 主程（Coordinator）**：
  - 先跑预处理脚本清洗 5 个 `reverse/ida_pseudo/*.index.json`（过滤 CRT/编译器桩函数），拆分出每次 20–40 个业务函数的微批次任务；
  - 维护总进度表 `docs/re_map/PROGRESS.md`、跨 DLL 桥接表 `CROSS_DLL_BRIDGE.md` 与虚表总表 `VTABLES.md`；
  - 严禁把多个模块混在一次任务里全扫，防止上下文丢失。
- **DSH 子代理（Workers）**：
  - 只负责各自领取的 1 个子系统（如 `IksSnd::volume_fade`、`Iks2DGrp::rat_tan_anim`）；
  - 每批次完成必须增量写盘到 `docs/re_map/<module>/<subsystem>.{json,md}`，不得只留在对话里。

## 2. 绝对红线
1. **禁止修改任何 `.rs` 源码、禁止直接修改 `reverse/ida_pseudo/*.c`**（`*.c` 是只读原始伪 C 证据，改乱会破坏行号索引）。
2. **伪 C 存疑必核原始汇编**：使用 `python tools/asm_query.py` 或 `python tools/disasm.py <VA> -n <count>` 核实 `ecx`/`this` 传参、结构体偏移、坐标、鼠标/键盘/滚轮分支、`SetEffect`/`.tan`、DirectSound 音量与存档拷贝；核实过的打 `[ASM-VERIFIED]`，未核汇编只看伪 C 的打 `[PSEUDO-ONLY]`。
3. **过滤 CRT 编译桩**：跳过 `memcpy` / `strcpy` / `malloc` / `__security_check_cookie` / `unknown_libname_*` / `nullsub_*` / 纯 `jmp` 跳板，只把真实业务函数纳入索引。
4. **多落盘防上下文丢失 + 严防过时信息污染**：
   - 每处理完 10–15 个函数或一个子步骤，**立即增量落盘**，不要攒在上下文里；
   - **原地覆写权威索引，禁绝只增不删**：被汇编推翻的旧推断、临时试探草稿、已过时的行号/状态，必须**当场删除或覆写**，不得把过期猜测留在正式 `.json` / `.md` 里污染后续代理。
   - 临时探路记忆文件（`memory_*.md`）在阶段合入权威索引后及时归档或清理，保持唯一真相源（Single Source of Truth）。

## 3. 产物与存储格式（JSON + Markdown 双轨）
- **目录按原版 5 模块划分**：`IksBase`、`IksApp`、`IksSnd`、`Iks2DGrp`、`GA_chs_window`，其下按子系统建文件。
- **机器检索索引（`functions.json`）**：每条函数包含 `ea`、`old_name`、`new_name`、`subsystem`、`vtable`、`asm_verified`、`callers`、`callees`、`cross_dll`、`rust_status`（`aligned`/`divergent`/`missing`）、`summary`。
- **人类与跨模块文档（`<subsystem>.md` / `CROSS_DLL_BRIDGE.md` / `VTABLES.md`）**：画清调用链、实参传递与与当前 Rust 代码的差异点。

## 4. 详细任务书
- 启动时先阅读 `docs/TASK-DSH-全盘汇编建档与函数索引.md` 与 `docs/HANDOFF-下周全盘逆向与修复总账.md`。
