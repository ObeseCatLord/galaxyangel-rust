"""在 IDA 里手动运行：给已逆向的地址打名字和注释。

⚠ 这是**生成物**，不要手改。改 reverse/symbols.toml 后重新生成。

用法（在 IDA 的 File > Script file 里选这个，或在 IDAPython 控制台 exec）：
    exec(open(r"D:\ga_remake\reverse\idb_annotate.py", encoding="utf-8").read())

只读 symbols.toml 的导出结果，**不会**修改 symbols.toml。
"""
import ida_name
import ida_bytes


NAMES = {
    0x00405C70: 'SceneFactory_CreateByType',
    0x0040E9C0: 'MapScene_Ctor(classA)',
    0x0040ED80: 'AdvUi_CreateWindows',
    0x0040F0C0: 'AdvUi_LoadWindows',
    0x00410AF0: 'Menu_OnKeyDown',
    0x00411060: 'Adv_OnClick',
    0x00411480: 'Adv_ShowMiniFace',
    0x0041A470: 'TitleScene_Init',
    0x0041AD20: 'Scenario_RequestModeChange',
    0x0041B240: 'EntryNameToSceneType',
    0x0041EB20: 'Scenario_Compare',
    0x0041EC60: 'Scenario_Return',
    0x0041ED80: 'Scenario_EvalCondition',
    0x0041F0A0: 'Scenario_Goto',
    0x0041F1D0: 'Scenario_Call',
    0x0041F390: 'Scenario_MatchCommand',
    0x0041F650: 'Scenario_EscapeFontColor',
    0x004202C0: 'Adv_ParseChoiceBlock',
    0x00420460: 'Scenario_ExecExit',
    0x00420A00: 'Scenario_DispatchCommand',
    0x00421580: 'Scenario_KinsokuCheck',
    0x00422700: 'AdvScene_CreateWindows(classB)',
    0x004239D0: 'Adv_OnKeyDown',
    0x00423EF0: 'Adv_OnClickAdvance',
    0x00426540: 'Adv_ToggleAuto',
    0x0042B010: 'Adv_ToggleUi',
}

COMMENTS = {
    0x00405C70: 'SceneFactory_CreateByType | 场景工厂：switch(场景类型号) 分别 new 19 种场景类。map(5)->class A(0x4D3DD8)，adv(1)/new(11)->class B(0x4D4594)，slg(2)->SLG(0x4D415C)，movie(9)->影片(0x4D424C) | [confirmed by rev-modes] docs/29-模式窗口表.md §3',
    0x0040E9C0: 'MapScene_Ctor(classA) | 舰内游走(map场景)的 UI 场景类构造器，vtable 0x4D3DD8。全程序唯一调用点 0x405DCC（sub_405C70 的 case 5） | [confirmed by rev-modes] docs/29-模式窗口表.md §3.1',
    0x0040ED80: 'AdvUi_CreateWindows | 创建 ADV 界面的窗口对象（TALK_WIN 等） | [confirmed by rev-ui] docs/10-UI交互逻辑.md §1',
    0x0040F0C0: 'AdvUi_LoadWindows | 按 ga_base.tbl 三层链路加载 UI 窗口资源 | [probable by m3-ui] docs/11 §6; apps/desktop/src/ui_layout.rs',
    0x00410AF0: 'Menu_OnKeyDown | 菜单/列表按键分派（虚表 off_4D3DD8+0x38）。只认 Tab / Shift+Tab / Enter / Esc / 四个方向键；不认空格、不认 A、不认 PageUp/Down | [confirmed by rev-input] docs/31-输入映射.md §4.4',
    0x00411060: 'Adv_OnClick | 点击推进对话 | [confirmed by rev-ui] docs/10-UI交互逻辑.md §3',
    0x00411480: 'Adv_ShowMiniFace | 显示 MINIFACE（小立绘） | [confirmed by rev-ui] docs/10-UI交互逻辑.md',
    0x0041A470: 'TitleScene_Init | 标题画面初始化：按位深选段、读 title.tbl、取 TITLE/TINY 图名与 LOGO_MOVIE/OP_MOVIE/ BGM | [confirmed by lead] docs/26-标题菜单.md',
    0x0041AD20: 'Scenario_RequestModeChange | 写 game+796 的四元组 {mode, x, 1, flag}（唯一写点），由 sub_404B20 每帧轮询消费后交给场景工厂 sub_405C70。\\\\Exit(n) 不写此字段。 | [confirmed by rev-exit] docs/30-Exit参数.md §4.1',
    0x0041B240: 'EntryNameToSceneType | 把 ga_base.tbl:BASE:ENTRY 的场景名字符串查表转成场景类型号（adv=1 slg=2 map=5 movie=9 new=11，默认8=title） | [confirmed by rev-modes] docs/29-模式窗口表.md §2',
    0x0041EB20: 'Scenario_Compare | 比较运算，实现 == != <= >= < > | [confirmed by rev-flow] docs/08-脚本控制流.md',
    0x0041EC60: 'Scenario_Return | 执行单独一行的 / （return），弹出调用帧 | [confirmed by rev-flow] docs/08-脚本控制流.md',
    0x0041ED80: 'Scenario_EvalCondition | 求值条件块 [ var op 值 ]{ } | [confirmed by rev-flow] docs/08-脚本控制流.md',
    0x0041F0A0: 'Scenario_Goto | 执行 >Lxxxx 跳转（goto） | [confirmed by rev-flow] docs/08-脚本控制流.md',
    0x0041F1D0: 'Scenario_Call | 执行 <Lxxxx 调用（gosub） | [confirmed by rev-flow] docs/08-脚本控制流.md',
    0x0041F390: 'Scenario_MatchCommand | 匹配脚本指令名，返回指令索引 0~36 | [confirmed by lead] docs/07-脚本指令语义.md §2',
    0x0041F650: 'Scenario_EscapeFontColor | 把 \\\\\\\\FontColor(n) 转成文本流里的 \\\\\\\\c(n) 转义 | [confirmed by rev-ui] docs/10-UI交互逻辑.md §2',
    0x004202C0: 'Adv_ParseChoiceBlock | 解析 @(ss ... @)ss 选项块 | [confirmed by rev-ui] docs/10-UI交互逻辑.md §4',
    0x00420460: 'Scenario_ExecExit | 处理 \\\\Exit(n) 指令：无条件快照VM状态+置this+946闩锁；仅当 n==4 时用 switch(w004) 置 game[776]+0x3C 位1..5 并与 +0x38 位1，每次落盘SAVEDATA。返回值恒为15，与 n 无关。 | [confirmed by rev-exit] docs/30-Exit参数.md',
    0x004205F6: 'Scenario_Exit_EndingFlagsCheck | \\\\\\\\Exit(n) 中唯一读 n 的指令：cmp eax,4。仅 n==4 才执行 switch(w004) 置 game[776]+0x3C 位1..5 + if(w005) 置 +0x38 位1 并落盘。 | [confirmed by rev-exit] docs/30-Exit参数.md §2.3-2.4',
    0x00420A00: 'Scenario_DispatchCommand | 按指令索引分派到 37 个 handler | [confirmed by rev-flow] docs/08-脚本控制流.md',
    0x00421580: 'Scenario_KinsokuCheck | 禁则判定: strncmp(ptr, entry, 2) 比较原始字节 | [confirmed by m3-text] docs/20-文字渲染实现.md; sub_421580.asm',
    0x00422700: 'AdvScene_CreateWindows(classB) | 剧情(adv/new 场景)的 UI 场景类建窗口函数：TALK_WIN/FACE_WIN/PLACE_WIN 为常驻，TELOP_WIN/BS_WIN 为模态，SEL_WIN*/ITEM_WIN 由 0x427660 按需创建 | [confirmed by rev-modes] docs/29-模式窗口表.md §4.2',
    0x004239D0: 'Adv_OnKeyDown | ADV 场景按键主分派：switch(wParam=虚拟键码)，按子状态 304 分支。回车=推进(仅state5无列表)/决定，空格=隐藏UI，PageUp=backlog，PageDown=backlog下翻，A=自动模式，Esc=分层退出，方向键/Tab/Shift+Tab=列表游标 | [confirmed by rev-input] docs/31-输入映射.md §4.2',
    0x00423EF0: 'Adv_OnClickAdvance | 点击推进正文：仅在 ADV 子状态 5/8 且 UI 可见时，播点击音 sub_42B0F0(0) 并 sub_424F40(this,0) 推进。被 GetAsyncKeyState(27) 屏蔽（按住 Esc 不推进） | [probable by rev-input] docs/31-输入映射.md §4.3',
    0x00426540: 'Adv_ToggleAuto | 自动模式开/关：写 GameData+744（即 *(*(this+4)+776)+744），并刷新自动模式图标。由 ADV 按键 A(0x41) 触发 | [confirmed by rev-input] docs/31-输入映射.md §4.2',
    0x0042B010: 'Adv_ToggleUi | UI 显示/隐藏开关：写 this+61768（0F148h），并 Show/Hide 条目窗口。ABG 剧情推进的条件之一。空格键触发 | [confirmed by rev-input] docs/31-输入映射.md §4.2',
    0x004E1B10: 'gBaseTablePath | "dat\\\\\\\\gadat000.pak+ga_base.tbl" —— 全局配置表路径 | [confirmed by fmt-script-spec] docs/04-脚本与音频规格.md',
    0x004E26F4: 'gScenarioCommandTable | 脚本指令名表，37 项，反序排列 | [confirmed by lead] docs/07-脚本指令语义.md §1.2',
    0x004E2C6C: 'gScenarioCommandNames | 脚本指令名字符串起始（\\\\\\\\SceneChg( 等） | [confirmed by lead] docs/07 §1.1',
    0x004E30D8: 'gLineBreakForbiddenSJIS | 换行禁则表 44 项（SJIS 标点/小假名，含 !! 和 !?） | [confirmed by rev-ui] docs/10-UI交互逻辑.md §2',
    0x004E6DF8: 'pszFaceName | 字体名 = GBK 编码的「黑体」(BA DA CC E5) | [confirmed by lead] IDA 实测 0x4E6DF8',
}

def apply():
    n_ok = 0
    for va, name in NAMES.items():
        try:
            if ida_name.set_name(va, name, ida_name.SN_NOCHECK | ida_name.SN_FORCE):
                n_ok += 1
        except Exception as ex:
            print(f"set_name 0x{va:X} 失败: {ex}")
    c_ok = 0
    for va, cmt in COMMENTS.items():
        try:
            if ida_bytes.set_cmt(va, cmt, False):
                c_ok += 1
        except Exception as ex:
            print(f"set_cmt 0x{va:X} 失败: {ex}")
    print(f"已命名 {n_ok}/{len(NAMES)}，已注释 {c_ok}/{len(COMMENTS)}")


apply()
