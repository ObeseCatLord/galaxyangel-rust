"""在 IDA 里手动运行：给已逆向的地址打名字和注释。

⚠ 这是**生成物**，不要手改。改 reverse/symbols.toml 后重新生成。

用法（在 IDA 的 File > Script file 里选这个，或在 IDAPython 控制台 exec）：
    exec(open(r"D:\ga_remake\reverse\idb_annotate.py", encoding="utf-8").read())

只读 symbols.toml 的导出结果，**不会**修改 symbols.toml。
"""
import ida_name
import ida_bytes


NAMES = {
    0x0040ED80: 'AdvUi_CreateWindows',
    0x0040F0C0: 'AdvUi_LoadWindows',
    0x00411060: 'Adv_OnClick',
    0x00411480: 'Adv_ShowMiniFace',
    0x0041A470: 'TitleScene_Init',
    0x0041EB20: 'Scenario_Compare',
    0x0041EC60: 'Scenario_Return',
    0x0041ED80: 'Scenario_EvalCondition',
    0x0041F0A0: 'Scenario_Goto',
    0x0041F1D0: 'Scenario_Call',
    0x0041F390: 'Scenario_MatchCommand',
    0x0041F650: 'Scenario_EscapeFontColor',
    0x004202C0: 'Adv_ParseChoiceBlock',
    0x00420A00: 'Scenario_DispatchCommand',
    0x00421580: 'Scenario_KinsokuCheck',
}

COMMENTS = {
    0x0040ED80: 'AdvUi_CreateWindows | 创建 ADV 界面的窗口对象（TALK_WIN 等） | [confirmed by rev-ui] docs/10-UI交互逻辑.md §1',
    0x0040F0C0: 'AdvUi_LoadWindows | 按 ga_base.tbl 三层链路加载 UI 窗口资源 | [probable by m3-ui] docs/11 §6; apps/desktop/src/ui_layout.rs',
    0x00411060: 'Adv_OnClick | 点击推进对话 | [confirmed by rev-ui] docs/10-UI交互逻辑.md §3',
    0x00411480: 'Adv_ShowMiniFace | 显示 MINIFACE（小立绘） | [confirmed by rev-ui] docs/10-UI交互逻辑.md',
    0x0041A470: 'TitleScene_Init | 标题画面初始化：按位深选段、读 title.tbl、取 TITLE/TINY 图名与 LOGO_MOVIE/OP_MOVIE/ BGM | [confirmed by lead] docs/26-标题菜单.md',
    0x0041EB20: 'Scenario_Compare | 比较运算，实现 == != <= >= < > | [confirmed by rev-flow] docs/08-脚本控制流.md',
    0x0041EC60: 'Scenario_Return | 执行单独一行的 / （return），弹出调用帧 | [confirmed by rev-flow] docs/08-脚本控制流.md',
    0x0041ED80: 'Scenario_EvalCondition | 求值条件块 [ var op 值 ]{ } | [confirmed by rev-flow] docs/08-脚本控制流.md',
    0x0041F0A0: 'Scenario_Goto | 执行 >Lxxxx 跳转（goto） | [confirmed by rev-flow] docs/08-脚本控制流.md',
    0x0041F1D0: 'Scenario_Call | 执行 <Lxxxx 调用（gosub） | [confirmed by rev-flow] docs/08-脚本控制流.md',
    0x0041F390: 'Scenario_MatchCommand | 匹配脚本指令名，返回指令索引 0~36 | [confirmed by lead] docs/07-脚本指令语义.md §2',
    0x0041F650: 'Scenario_EscapeFontColor | 把 \\\\\\\\FontColor(n) 转成文本流里的 \\\\\\\\c(n) 转义 | [confirmed by rev-ui] docs/10-UI交互逻辑.md §2',
    0x004202C0: 'Adv_ParseChoiceBlock | 解析 @(ss ... @)ss 选项块 | [confirmed by rev-ui] docs/10-UI交互逻辑.md §4',
    0x00420A00: 'Scenario_DispatchCommand | 按指令索引分派到 37 个 handler | [confirmed by rev-flow] docs/08-脚本控制流.md',
    0x00421580: 'Scenario_KinsokuCheck | 禁则判定: strncmp(ptr, entry, 2) 比较原始字节 | [confirmed by m3-text] docs/20-文字渲染实现.md; sub_421580.asm',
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
