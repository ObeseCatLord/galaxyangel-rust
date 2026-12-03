# 逆向索引（自动生成，勿手改）

> 由 `tools/rev_gen.py` 从 `reverse/symbols.toml` 生成。
> 查询用 `python tools/rev_query.py <地址|--grep 关键词>`。

共 **32** 条记录。

| 地址 | 名称 | 类型 | 摘要 | 状态 | 验证者 | 详见 |
|---|---|---|---|---|---|---|
| `0x00405C70` | `SceneFactory_CreateByType` | function | 场景工厂：switch(场景类型号) 分别 new 19 种场景类。map(5)->class A(0x4D3DD8)，adv(1)/new(11)->class B(0x4D4594)，slg(2)->SLG(0x4D415C)，movie(9)->影片(0x4D424C) | ✅ | rev-modes | docs/29-模式窗口表.md §3 |
| `0x0040E9C0` | `MapScene_Ctor(classA)` | function | 舰内游走(map场景)的 UI 场景类构造器，vtable 0x4D3DD8。全程序唯一调用点 0x405DCC（sub_405C70 的 case 5） | ✅ | rev-modes | docs/29-模式窗口表.md §3.1 |
| `0x0040ED80` | `AdvUi_CreateWindows` | function | 创建 ADV 界面的窗口对象（TALK_WIN 等） | ✅ | rev-ui | docs/10-UI交互逻辑.md §1 |
| `0x0040F0C0` | `AdvUi_LoadWindows` | function | 按 ga_base.tbl 三层链路加载 UI 窗口资源 | 🔶 | m3-ui | docs/11 §6; apps/desktop/src/ui_layout.rs |
| `0x00410AF0` | `Menu_OnKeyDown` | function | 菜单/列表按键分派（虚表 off_4D3DD8+0x38）。只认 Tab / Shift+Tab / Enter / Esc / 四个方向键；不认空格、不认 A、不认 PageUp/Down | ✅ | rev-input | docs/31-输入映射.md §4.4 |
| `0x00411060` | `Adv_OnClick` | function | 点击推进对话 | ✅ | rev-ui | docs/10-UI交互逻辑.md §3 |
| `0x00411480` | `Adv_ShowMiniFace` | function | 显示 MINIFACE（小立绘） | ✅ | rev-ui | docs/10-UI交互逻辑.md |
| `0x0041A470` | `TitleScene_Init` | function | 标题画面初始化：按位深选段、读 title.tbl、取 TITLE/TINY 图名与 LOGO_MOVIE/OP_MOVIE/ BGM | ✅ | lead | docs/26-标题菜单.md |
| `0x0041AD20` | `Scenario_RequestModeChange` | function | 写 game+796 的四元组 {mode, x, 1, flag}（唯一写点），由 sub_404B20 每帧轮询消费后交给场景工厂 sub_405C70。\\Exit(n) 不写此字段。 | ✅ | rev-exit | docs/30-Exit参数.md §4.1 |
| `0x0041B240` | `EntryNameToSceneType` | function | 把 ga_base.tbl:BASE:ENTRY 的场景名字符串查表转成场景类型号（adv=1 slg=2 map=5 movie=9 new=11，默认8=title） | ✅ | rev-modes | docs/29-模式窗口表.md §2 |
| `0x0041EB20` | `Scenario_Compare` | function | 比较运算，实现 == != <= >= < > | ✅ | rev-flow | docs/08-脚本控制流.md |
| `0x0041EC60` | `Scenario_Return` | function | 执行单独一行的 / （return），弹出调用帧 | ✅ | rev-flow | docs/08-脚本控制流.md |
| `0x0041ED80` | `Scenario_EvalCondition` | function | 求值条件块 [ var op 值 ]{ } | ✅ | rev-flow | docs/08-脚本控制流.md |
| `0x0041F0A0` | `Scenario_Goto` | function | 执行 >Lxxxx 跳转（goto） | ✅ | rev-flow | docs/08-脚本控制流.md |
| `0x0041F1D0` | `Scenario_Call` | function | 执行 <Lxxxx 调用（gosub） | ✅ | rev-flow | docs/08-脚本控制流.md |
| `0x0041F390` | `Scenario_MatchCommand` | function | 匹配脚本指令名，返回指令索引 0~36 | ✅ | lead | docs/07-脚本指令语义.md §2 |
| `0x0041F650` | `Scenario_EscapeFontColor` | function | 把 \\\\FontColor(n) 转成文本流里的 \\\\c(n) 转义 | ✅ | rev-ui | docs/10-UI交互逻辑.md §2 |
| `0x004202C0` | `Adv_ParseChoiceBlock` | function | 解析 @(ss ... @)ss 选项块 | ✅ | rev-ui | docs/10-UI交互逻辑.md §4 |
| `0x00420460` | `Scenario_ExecExit` | function | 处理 \\Exit(n) 指令：无条件快照VM状态+置this+946闩锁；仅当 n==4 时用 switch(w004) 置 game[776]+0x3C 位1..5 并与 +0x38 位1，每次落盘SAVEDATA。返回值恒为15，与 n 无关。 | ✅ | rev-exit | docs/30-Exit参数.md |
| `0x004205F6` | `Scenario_Exit_EndingFlagsCheck` | const | \\\\Exit(n) 中唯一读 n 的指令：cmp eax,4。仅 n==4 才执行 switch(w004) 置 game[776]+0x3C 位1..5 + if(w005) 置 +0x38 位1 并落盘。 | ✅ | rev-exit | docs/30-Exit参数.md §2.3-2.4 |
| `0x00420A00` | `Scenario_DispatchCommand` | function | 按指令索引分派到 37 个 handler | ✅ | rev-flow | docs/08-脚本控制流.md |
| `0x00421580` | `Scenario_KinsokuCheck` | function | 禁则判定: strncmp(ptr, entry, 2) 比较原始字节 | ✅ | m3-text | docs/20-文字渲染实现.md; sub_421580.asm |
| `0x00422700` | `AdvScene_CreateWindows(classB)` | function | 剧情(adv/new 场景)的 UI 场景类建窗口函数：TALK_WIN/FACE_WIN/PLACE_WIN 为常驻，TELOP_WIN/BS_WIN 为模态，SEL_WIN*/ITEM_WIN 由 0x427660 按需创建 | ✅ | rev-modes | docs/29-模式窗口表.md §4.2 |
| `0x004239D0` | `Adv_OnKeyDown` | function | ADV 场景按键主分派：switch(wParam=虚拟键码)，按子状态 304 分支。回车=推进(仅state5无列表)/决定，空格=隐藏UI，PageUp=backlog，PageDown=backlog下翻，A=自动模式，Esc=分层退出，方向键/Tab/Shift+Tab=列表游标 | ✅ | rev-input | docs/31-输入映射.md §4.2 |
| `0x00423EF0` | `Adv_OnClickAdvance` | function | 点击推进正文：仅在 ADV 子状态 5/8 且 UI 可见时，播点击音 sub_42B0F0(0) 并 sub_424F40(this,0) 推进。被 GetAsyncKeyState(27) 屏蔽（按住 Esc 不推进） | 🔶 | rev-input | docs/31-输入映射.md §4.3 |
| `0x00426540` | `Adv_ToggleAuto` | function | 自动模式开/关：写 GameData+744（即 *(*(this+4)+776)+744），并刷新自动模式图标。由 ADV 按键 A(0x41) 触发 | ✅ | rev-input | docs/31-输入映射.md §4.2 |
| `0x0042B010` | `Adv_ToggleUi` | function | UI 显示/隐藏开关：写 this+61768（0F148h），并 Show/Hide 条目窗口。ABG 剧情推进的条件之一。空格键触发 | ✅ | rev-input | docs/31-输入映射.md §4.2 |
| `0x004E1B10` | `gBaseTablePath` | string | "dat\\\\gadat000.pak+ga_base.tbl" —— 全局配置表路径 | ✅ | fmt-script-spec | docs/04-脚本与音频规格.md |
| `0x004E26F4` | `gScenarioCommandTable` | pointer_array | 脚本指令名表，37 项，反序排列 | ✅ | lead | docs/07-脚本指令语义.md §1.2 |
| `0x004E2C6C` | `gScenarioCommandNames` | string_table | 脚本指令名字符串起始（\\\\SceneChg( 等） | ✅ | lead | docs/07 §1.1 |
| `0x004E30D8` | `gLineBreakForbiddenSJIS` | byte_array | 换行禁则表 44 项（SJIS 标点/小假名，含 !! 和 !?） | ✅ | rev-ui | docs/10-UI交互逻辑.md §2 |
| `0x004E6DF8` | `pszFaceName` | string | 字体名 = GBK 编码的「黑体」(BA DA CC E5) | ✅ | lead | IDA 实测 0x4E6DF8 |

## 状态图例

- ✅ `confirmed`：有 VA 证据且有数据验证
- 🔶 `probable`：有 VA 证据但未充分验证
- ❓ `guess`：推测，**使用前必须复验**
