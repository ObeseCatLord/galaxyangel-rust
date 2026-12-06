---
name: iks-re-porting
description: >-
  《银河天使》（Iks 引擎）无头逆向与 1:1 移植工作流规范。涵盖无头静态取证（IDA 9.1 / capstone / probe_rat）、
  渲染树与时间轴对齐铁律（禁止启发式猜帧与手写叠层）、pi(DeepSeek) 切片监管、以及 GA_SHOT_DIR 真机截图对照验收。
  在修改任何渲染、UI 状态机、动画时序、存档恢复或 3D 场景前必须阅读并遵守本 Skill。
---

# 《银河天使》Iks 引擎逆向与 1:1 移植规范

## 1. 无头逆向工具链（全部无需人工点击 GUI）

1. **反汇编与 PE 校验（证据底线 & 查表提效）**：
   - `python tools/disasm.py <VA> -n <count>`（基于 `pefile` + `capstone`，直接反汇编 `D:\ga\{GA_chs.exe, Iks2DGrp.dll, IksApp.dll, IksBase.dll, IksSnd.dll}`）。
   - **禁止整本通读大 `.c` 文件**：全量伪 C 文件（`target/ida_pseudo/*.c`）达 3–4MB，必须先查 `*.index.json`、`docs/96-全二进制函数总地图.md` 或 `Select-String` 定位目标函数行号，再 `read_file(StartLine, EndLine)` 仅看 50–150 行；已核实的函数名/结构体偏移建议同步回写符号表，避免重复识别 `sub_xxxx`。
   - 需要批量自动分析结构体/交叉引用时，直接调用无头 IDA 9.1：`D:\idapro91\idat.exe -A -S"<script.py>" <binary>`。
2. **资源与 `.rat` 结构无头探测**：
   - `python tools/probe_rat.py --name <xxx.rat>`：直接打印 `.rat` 头（`fps / frame / fade_in / fade_out / priority`）与全部对象关键帧。
   - `python tools/iidx_dump.py dump <xxx.tbl>`：只读查看 `.tbl` 段与键值。
   - **红线**：绝不解包/回封 `D:\ga\Dat`，所有读取走只读流式 `Assets` / `HubArchive`。

---

## 2. 渲染与状态机三条铁律（禁绝“测试全绿但画面不对”）

1. **图层合成必须严格按 `CGRat` `priority` 排序（Painter's Algorithm）**
   - `Iks2DGrp` 中 **`CGRat` 的 `priority` 数值越小越先画（底层背景），数值越大越后画（顶层 UI / 遮罩）**。
   - 实测：`ALBUM` 的 `pxscr00.rat` (`41473`，含 `pxbase.tbm` 背景+底栏) → `pxscr02.rat` (`41489`，6 角色卡) → `pxscr01.rat` (`41985`，`pxeff00.prm` 全屏淡入淡出遮罩)。
   - **禁止**把背景/叠加 `.rat` 硬追加在主场景之后，必须按 `priority` 升序统一排序输出 `SpriteDraw`（自绘鼠标光标永远最后压顶）。
2. **动画与定格必须遵循 `.rat` 时间轴（`fade_in` / 静止 / `SetEffect` 退场）**
   - **禁止**用拍脑袋的启发式（如随便挑某帧）破坏真实 `fade_in` / `fade_out` 关键帧位置。
   - 当有多个 `.rat` 同屏时，每个 `.rat` 必须使用各自正确的 tick（如各自的 `fade_in` 结束帧或独立的动画播放器）。
3. **禁止用“合成假数据单测通过”代替真实画面验收，且严禁留下“先这样写、以后再对齐”的刻意分歧**
   - 任何涉及界面/绘制/动画的改动，**必须**用 release 二进制设置 `GA_SHOT_DIR` 真开窗输出 GPU 回读 PNG，并用 `read_file` 逐张对照原版截图目视检查以下 4 项（缺一不可）：
     1. **文本与数据完整性**：存档槽章节副标题/`★完成`、相册 BGM 曲号/曲名贴图、页码等是否真实接入（禁止留空或“等之后接线”）；
     2. **全扩展名控件齐全**：含 `.t32`/`.tbm` 与 `.tan`（如播放/暂停键）在内的全部按钮是否可见；
     3. **四态与变色一致性**：`Focus > Locked > Normal`（启用态）与 `Blocked > Locked > Normal`（禁用态）的悬停（`%sf`）、锁定（`%sl`）、禁用（`%sb`）贴图及颜色是否与原版一致；
     4. **叠加层与背景关系**：底部栏、遮罩、确认弹窗等是否正确叠加在父场景或目标层之上，无黑边、无错位、无遮挡。
   - 禁止在基础层留下与逆向证据相反的逻辑并用“以后再改”测试豁免（如曾导致设置界面 `%sl`/`%sf` 冲突的 `Locked > Focus` 历史遗留）；发现与汇编不符必须当场对齐。

---

## 3. 1 主 4h + 并行 `pi`（DeepSeek）高效协作纪律

1. **4h 先定接口与证据，再派 `pi`**：
   - 4h 先核实精确汇编地址、函数签名与行号，再写“零探索”任务单给 `pi`，避免 `pi` 花 50 步盲搜。
   - 跨模块小胶水、编译修错与 `behavior_evidence.rs` 同步由 4h 直接完成。
2. **防偷懒审查**：
   - 每个 `pi` 分支合并前，4h 必须核对 `git diff`（严查 `todo!()`、空实现、错误调用顺序、多余 `#[allow]`、修改范围越界）。
   - 每次改动后必须重跑离线测试（`cargo test --offline`）+ `behavior_evidence` 21/21 + `GA_SHOT_DIR` 实机截图检查。
