# 任务书（交给 DSH / DeepSeek 智能体团队）：全盘逆向函数分类、汇编核实与调用链索引

> **定位**：本轮在 DSH 中 **只做逆向梳理、命名、分类、画调用图与差异建档**，**不修改任何 Rust 源码**。  
> **交付目的**：把原版 `GA_chs_window.exe` + 4 个 DLL 共 **8,422 个函数**彻底盘清，建立精确可查的「原版函数 ↔ Rust 模块」总索引，后续再由高能力实现代理按图索骥 1:1 补全与重构。

---

## 一、必须严格遵守的防出错铁律（DSH 团队红线）

1. **只写文档与索引，严禁修改 `.rs` 源码**
   - 允许写入目录：`docs/re_map/`（新建，存放所有分类索引与调用树）、`reverse/symbols.toml`、`reverse/rev.db`（如需更新，优先走 `tools/rev_*.py`）。
   - 禁止修改 `apps/`、`crates/` 下的任何 Rust 代码。
2. **伪 C 不可全信，存疑必查原始汇编**
   - `reverse/ida_pseudo/*.c` 中的 IDA 伪 C 经常存在：**隐式 `this`（`ecx`）传参丢失、结构体偏移合并/误还原、循环变量或有符号/无符号判断失真、寄存器复用导致实参错位**。
   - **硬规则**：凡涉及以下 6 类关键逻辑，**禁止只看伪 C 下结论**，必须用 `tools/asm_query.py` 或 `tools/disasm.py` 反汇编核实原始 x86 指令，并在条目中标注 `[ASM-VERIFIED]`（否则只能标 `[PSEUDO-ONLY]`）：
     1. 窗口消息分发（`WM_MOUSEWHEEL`、`WM_RBUTTON*`、焦点、光标 `ShowCursor`）；
     2. 坐标、裁剪、排版与渲染（Backlog `BS_WIN`、`.rat` / `.tan` 帧动画、`SetEffect`、混合模式）；
     3. 音频参数、音量厘贝换算与淡入淡出（`CDS::SetVolume`、`sub_41FB00`）；
     4. 存档结构体的逐字节拷贝与读档恢复（`GAP0`、`var1`、脚本 PC 恢复）；
     5. 脚本指令参数解析与状态机跳转（`sub_424970`、`sub_4239D0`、`\Exit`）；
     6. 跨 DLL 虚表回调与结构体指针传递。
3. **小批次增量推进，多落盘且严防过时信息污染**
   - 每个二进制每次只处理 **1 个子系统（约 20–40 个核心函数）**，处理完立即落盘更新该模块索引文件与总进度表 `docs/re_map/PROGRESS.md`，防止上下文压缩丢失。
   - **唯一真相源原则**：一旦后续汇编核实推翻了早先的伪 C 猜测，必须**当场原地覆写或删除旧结论**，用完的临时草稿及时清理，绝不让过期/错误记录留存污染后续子代理。
4. **已有工具优先复用（勿重复造轮子）**
   - 伪 C 与函数地址索引：`reverse/ida_pseudo/{GA_chs_window,Iks2DGrp,IksApp,IksBase,IksSnd}.{c,index.json}`（`index.json` 为 `{ "sub_401000": { "ea": int, "end": int, "line": int } }`）。
   - 汇编与符号查询：`tools/asm_query.py`、`tools/disasm.py`、`tools/ida_query.py`、`tools/rev_query.py`。
   - 资源探测：`tools/probe_rat.py`、`tools/probe_iidx.py`、`tools/probe_icons.py`。

---

## 二、架构分类标准：按原版 5 个二进制建目录（逻辑 1:1，不做物理 `.dll`）

> **架构决议说明**：  
> - **目录分类完全按原版 EXE + 4 个 DLL 命名**，并在其下细分子系统目录（让每一个原版函数都能在文档和未来 Rust 代码里找到 1:1 归属）。  
> - **不编译成 Windows 物理 `.dll`**：Rust 跨 `.dll` 没有稳定 ABI，直接用静态链接的 workspace crate 或模块目录即可获得完全一致的边界划分，避免 `extern "C"` 胶水与所有权割裂。

建议在 `docs/re_map/` 下按以下 5 大模块 + 子分类建档（**建议推进顺序：自底向上，先底层 4 个 DLL，最后主程序 EXE**）：

| 顺序 | 原版模块 | `index.json` 函数数 | 建议子分类（`docs/re_map/<模块>/`） |
|---:|---|---:|---|
| 1 | **`IksBase`** (`IksBase.dll`) | 923 | `mem_buf`（`CMem`/内存池）、`pak_archive`（容器读取）、`idx_table`（`CIdxRead` 索引/键值表）、`timer`（`CMMTimer`）、`z0_compress`（Z0 压缩） |
| 2 | **`IksApp`** (`IksApp.dll`) | 660 | `app_loop`（主消息泵/窗口生命周期）、`input_cursor`（键鼠/`WM_MOUSEWHEEL`/光标）、`scene_host`（场景切换框架） |
| 3 | **`IksSnd`** (`IksSnd.dll`) | 574 | `dsound_device`（`CDS` 初始化/句柄管理）、`wave_stream`（IMA ADPCM/流播放）、`volume_fade`（`SetVolume` 厘贝表/淡入淡出/通知回调） |
| 4 | **`Iks2DGrp`** (`Iks2DGrp.dll`) | 2,887 | `cgman`（`CGMan` 对象管理/渲染树/红黑树/priority）、`gobj_t32_tbm`（图像解码/混合/裁剪）、`rat_tan_anim`（`.rat` 与 `.tan` 序列帧/`SetEffect`）、`font_text`（`ResetText`/字库渲染） |
| 5 | **`GA_chs_window`** (`GA_chs_window.exe`) | 3,378 | `entry_factory`（入口/19类场景工厂/四元组）、`title_2d`（Title/Config/Album/SaveLoad/Dialog）、`adv_vm`（脚本解析/VM/指令）、`adv_scene`（对话/Backlog/选择支/菜单/按钮）、`adv_visual`（BG/立绘/小头像/名条/特效/RAT）、`save_data`（`GameData`/`GAS1`/`GAP0` 读写与精确恢复）、`battle_slg_cutscene`（战斗 3D/SLG/Cutscene） |

---

## 三、跨程序调用（EXE ↔ DLL）怎么追踪与建档？

原版大量核心逻辑横跨 EXE 与 4 个 DLL（例如 `GA_chs_window` 调 `CGMan::SetEffect`，或把子场景虚表传给 `IksApp` 回调）。DSH 团队必须在 `docs/re_map/CROSS_DLL_BRIDGE.md` 维护一张**双向跨模块调用桥接表**，处理三类跨程序调用：

1. **直接导入调用（EXE → DLL / DLL → DLL）**
   - 在伪 C 中通常表现为带作用域的名字（如 `CIdxRead::GetStrFromKey`、`CGMan::OpenGObj`、`CDS::SetVolume`）或 `__imp_...` 指针调用。
   - **登记格式**：`[调用方模块::函数(VA)] --(导出符号名)--> [被调方DLL::函数(VA)]` + 传参约定（`__thiscall` 的 `ecx` 是哪个结构体）。
2. **虚表指针传递（EXE 把对象交给 DLL，DLL 回调 EXE）**
   - 例如 `GA_chs_window` 构造场景类（虚表 `off_4D3DD8` / `off_4D4594` 等），注册到 `IksApp` 主循环；`IksApp` 在 `WndProc` / `OnIdle` 中调 `[obj->vtable + 0xXX]`。
   - **登记格式**：建立 `docs/re_map/VTABLES.md`，列出每个虚表地址、各槽位偏移（`[0]..[N]`）、对应函数 `VA` 与实际触发时机（初始化 / 每帧 Tick / 键盘 / 鼠标 / 析构）。
3. **跨模块共享内存偏移（如 `GameData` / `[app+0x308]`）**
   - 在 `docs/re_map/DATA_STRUCTS.md` 记录跨 DLL 读写的全局结构体偏移表（偏移、字节大小、读写函数列表）。

---

## 四、DSH 智能体团队的分工与标准工作流

建议在 DSH 中按以下 **3 角色流水线** 分批推进（最大化节省额度且不遗漏）：

### 阶段 0：全量预处理（跑 1 次 Python 脚本，几乎 0 模型开销）
- 编写一个只读扫描脚本读取 `reverse/ida_pseudo/*.index.json` 与 `*.c`，自动完成：
  1. 过滤纯 CRT / 编译器生成函数（`__security_check_cookie`、`unknown_libname_*`、`nullsub_*` 等），输出每个模块真实的「待命名业务函数清单」`docs/re_map/00-raw_inventory/<module>.md`；
  2. 自动提取每个函数的：函数大小（`end - ea`）、内部调用的外部/内部符号列表、引用的字符串常量（`.rat`/`.tbl`/`.t32`/`%s`/日志字面量）。

### 阶段 1：分模块小批次命名与分类（Agent 1 负责）
- 按「`IksBase` → `IksApp` → `IksSnd` → `Iks2DGrp` → `GA_chs_window`」顺序，每次取 1 个子系统（20–40 个函数）：
  - 结合上下文和字符串引用给每个 `sub_XXXXXX` 赋予语义化命名（如 `Adv_OpenBacklog`、`CGMan_SetEffect`）；
  - 标出它归属的类/虚表、作用一句话摘要、以及它依赖的跨 DLL 调用；
  - 对关键函数按第 1 节铁律调 `asm_query.py` / `disasm.py` 验证，打上 `[ASM-VERIFIED]` 或 `[PSEUDO-ONLY]`。

### 阶段 2：调用链梳理与 Rust 核销（Agent 2 负责）
- 为每个子系统画出清晰的调用链（入口 → 分发 → 子调用 → 跨 DLL 终点）；
- 对照当前 Rust 代码（`apps/desktop/src/`、`crates/`），在每个函数后标出移植状态：
  - `✅ 1:1对齐`（附 Rust 文件与符号名）
  - `⚠️ 有偏差`（写明偏差点与玩家可感知症状）
  - `❌ 未实现`（写明影响范围）

---

## 五、标准索引卡片格式（所有产物必须遵守，方便后续检索）

在 `docs/re_map/<module>/<subsystem>.md` 中使用统一结构：

```markdown
### `CGMan_SetEffect` (`Iks2DGrp::0x10012340`) [ASM-VERIFIED]
- **伪C位置**: `reverse/ida_pseudo/Iks2DGrp.c:4510` (大小: 184 B)
- **所属类/虚表**: `CGMan` (非虚函数 / `__thiscall`, `ecx = CGMan*`)
- **参数与语义**: `(obj: *GObj, effect_id: i32, duration_ms: i32, ...)` — `effect_id=1` 为淡入(0→255)，`2` 为淡出(255→0)...
- **调用者**: `GA_chs_window::sub_412D20 (0x412D20)`, `GA_chs_window::sub_4266F0 (0x4266F0)`
- **跨DLL关系**: EXE 通过 `__imp_CGMan_SetEffect` 调用
- **Rust 对照状态**: ⚠️ 有偏差 — 对应 `apps/desktop/src/modes/adv/effects.rs`，但 `.tan` 对象未接入 `SetEffect`
```

---

## 六、实测已曝光的高优核查靶点（建档时优先标注）

梳理对应模块时，请优先用汇编实锤以下 7 个真机实测问题（详见 `docs/HANDOFF-下周全盘逆向与修复总账.md`）：
1. `IksApp` / `GA_chs_window` 中的鼠标滚轮消息（`0x020A` `WM_MOUSEWHEEL`）如何调出及翻页 Backlog；
2. `GA_chs_window` Backlog 绘制循环（`sub_425FA0` 周边）在 `BS_WIN` 中的真实坐标、行距、以及到顶/到底按钮隐藏逻辑；
3. `Iks2DGrp` 中 `.tan` 序列帧动画的加载与驱动（Auto 开启闪烁 `patbtn02.tan`、对话框右下角闪烁倒三角）；
4. `ADV -> Esc 暂停菜单 -> SaveLoad -> 返回` 时场景栈回退回到暂停菜单的真实机制；
5. 读档（如第 1 个存档）时 `sub_415B00` 之后如何从 `GAP0` (`var1` 等) 精确恢复到存盘句而非章首；
6. `IksSnd` `CDS::SetVolume` 厘贝音量曲线与 `GA_chs_window::sub_41FB00` (`dword_4D44D8`)；
7. 窗口失焦 / 鼠标离开客户区时 `ShowCursor(TRUE)` 恢复系统箭头的完整逻辑与 Ctrl 快进的帧推进机制。
