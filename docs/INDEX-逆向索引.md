# 逆向索引（自动生成，勿手改）

> 由 `tools/rev_gen.py` 从 `reverse/symbols.toml` 生成。
> 查询用 `python tools/rev_query.py <地址|--grep 关键词>`。

共 **20** 条记录。

| 地址 | 名称 | 类型 | 摘要 | 状态 | 验证者 | 详见 |
|---|---|---|---|---|---|---|
| `0x0040ED80` | `AdvUi_CreateWindows` | function | 创建 ADV 界面的窗口对象（TALK_WIN 等） | ✅ | rev-ui | docs/10-UI交互逻辑.md §1 |
| `0x0040F0C0` | `AdvUi_LoadWindows` | function | 按 ga_base.tbl 三层链路加载 UI 窗口资源 | 🔶 | m3-ui | docs/11 §6; apps/desktop/src/ui_layout.rs |
| `0x00411060` | `Adv_OnClick` | function | 点击推进对话 | ✅ | rev-ui | docs/10-UI交互逻辑.md §3 |
| `0x00411480` | `Adv_ShowMiniFace` | function | 显示 MINIFACE（小立绘） | ✅ | rev-ui | docs/10-UI交互逻辑.md |
| `0x0041A470` | `TitleScene_Init` | function | 标题画面初始化：按位深选段、读 title.tbl、取 TITLE/TINY 图名与 LOGO_MOVIE/OP_MOVIE/ BGM | ✅ | lead | docs/26-标题菜单.md |
| `0x0041EB20` | `Scenario_Compare` | function | 比较运算，实现 == != <= >= < > | ✅ | rev-flow | docs/08-脚本控制流.md |
| `0x0041EC60` | `Scenario_Return` | function | 执行单独一行的 / （return），弹出调用帧 | ✅ | rev-flow | docs/08-脚本控制流.md |
| `0x0041ED80` | `Scenario_EvalCondition` | function | 求值条件块 [ var op 值 ]{ } | ✅ | rev-flow | docs/08-脚本控制流.md |
| `0x0041F0A0` | `Scenario_Goto` | function | 执行 >Lxxxx 跳转（goto） | ✅ | rev-flow | docs/08-脚本控制流.md |
| `0x0041F1D0` | `Scenario_Call` | function | 执行 <Lxxxx 调用（gosub） | ✅ | rev-flow | docs/08-脚本控制流.md |
| `0x0041F390` | `Scenario_MatchCommand` | function | 匹配脚本指令名，返回指令索引 0~36 | ✅ | lead | docs/07-脚本指令语义.md §2 |
| `0x0041F650` | `Scenario_EscapeFontColor` | function | 把 \\\\FontColor(n) 转成文本流里的 \\\\c(n) 转义 | ✅ | rev-ui | docs/10-UI交互逻辑.md §2 |
| `0x004202C0` | `Adv_ParseChoiceBlock` | function | 解析 @(ss ... @)ss 选项块 | ✅ | rev-ui | docs/10-UI交互逻辑.md §4 |
| `0x00420A00` | `Scenario_DispatchCommand` | function | 按指令索引分派到 37 个 handler | ✅ | rev-flow | docs/08-脚本控制流.md |
| `0x00421580` | `Scenario_KinsokuCheck` | function | 禁则判定: strncmp(ptr, entry, 2) 比较原始字节 | ✅ | m3-text | docs/20-文字渲染实现.md; sub_421580.asm |
| `0x004E1B10` | `gBaseTablePath` | string | "dat\\\\gadat000.pak+ga_base.tbl" —— 全局配置表路径 | ✅ | fmt-script-spec | docs/04-脚本与音频规格.md |
| `0x004E26F4` | `gScenarioCommandTable` | pointer_array | 脚本指令名表，37 项，反序排列 | ✅ | lead | docs/07-脚本指令语义.md §1.2 |
| `0x004E2C6C` | `gScenarioCommandNames` | string_table | 脚本指令名字符串起始（\\\\SceneChg( 等） | ✅ | lead | docs/07 §1.1 |
| `0x004E30D8` | `gLineBreakForbiddenSJIS` | byte_array | 换行禁则表 44 项（SJIS 标点/小假名，含 !! 和 !?） | ✅ | rev-ui | docs/10-UI交互逻辑.md §2 |
| `0x004E6DF8` | `pszFaceName` | string | 字体名 = GBK 编码的「黑体」(BA DA CC E5) | ✅ | lead | IDA 实测 0x4E6DF8 |

## 状态图例

- ✅ `confirmed`：有 VA 证据且有数据验证
- 🔶 `probable`：有 VA 证据但未充分验证
- ❓ `guess`：推测，**使用前必须复验**
