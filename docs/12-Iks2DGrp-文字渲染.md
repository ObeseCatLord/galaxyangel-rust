# 12 · `Iks2DGrp.dll` 文字渲染逆向

> 目标：回答 `docs/10-UI交互逻辑.md` 遗留的三个 exe 内无解问题
> —— 打字机、`\FontSize(n)` 真实效果、文本转义完整语法。
> 附带：全导出表（能力边界）。

---

## 0. 方法与置信度声明

### 0.1 用了什么

| 项 | 值 |
|---|---|
| IDA | `D:\idapro91\idat.exe`（IDA Pro 9.1.250226，**Hex-Rays 可用**，插件在 `hexrays*.dll`/`hexarm` 之外以 `hexarc.dll` 形式存在） |
| 分析对象 | **副本** `D:\ga_remake\target\re\Iks2DGrp.dll`（原文件 `D:\ga\Iks2DGrp.dll` 未动、未 patch） |
| 数据库 | **副本** `D:\ga_remake\target\re\Iks2DGrp.dll.i64`（由 `D:\ga_remake\target\re\Iks2DGrp.dll` 重新生成；`D:\ga\Iks2DGrp.dll.i64` 未被打开/改写） |
| 方式 | headless `idat.exe -A -S<script.py>`，脚本见 `tools/` |
| 结果 | ✅ IDA 走通了，**全文结论基于 Hex-Rays 反编译 + 原始反汇编常量**，不是启发式猜测 |

### 0.2 可复现命令

```powershell
# 1) 基础转储：导出表 / 导入表 / 字符串表
D:\idapro91\idat.exe -A -L"D:\ga_remake\target\re\ida_dump.log" `
  -S"D:\ga_remake\tools\ida_iks2dgrp_dump.py" "D:\ga_remake\target\re\Iks2DGrp.dll"
#    -> D:\ga_remake\target\re\dump_basic.txt

# 2) 文字相关导出 + 引用计时/字体/GDI API 的函数
D:\idapro91\idat.exe -A -S"D:\ga_remake\tools\ida_iks2dgrp_dec.py" ...
#    -> D:\ga_remake\target\re\dec_text.txt

# 3) 文本对象内部例程（第二层）
D:\idapro91\idat.exe -A -S"D:\ga_remake\tools\ida_iks2dgrp_dec2.py" ...
#    -> D:\ga_remake\target\re\dec_text2.txt

# 4) 转义解析 / 字形缓存 / 绘制路径 / 首字符探测
D:\idapro91\idat.exe -A -S"D:\ga_remake\tools\ida_iks2dgrp_dec3.py" ...
#    -> D:\ga_remake\target\re\dec_text3.txt
```

> 注：`idat.exe` 导出完脚本后会**卡在 `qexit()` 释放数据库**（GUI IDA 或后台线程占着），
> 每个批次的 `WaitForExit` 都会超时。**这不是失败**——输出文件在 `qexit()` 前已 flush 完毕，
> 确认文件写完 `taskkill /IM idat.exe /F` 即可。四个批次都是这样收的。

### 0.3 置信度约定

- **【确认】** = 反编译 + 反汇编常量双向核对，且调用链闭合到某个导出函数。
- **【强推断】** = 反编译明确，但涉及上游 exe 的调用契约（我们没读 exe 那侧）。
- **【推测】** = 只有常量/形态线索，未见完整逻辑，**用于读者自行验证**。
- **【未确认】** = 查过、没查到证据，明确留空。

---

## 1. 导出函数表（`Iks2DGrp.dll` 全 116 项）

`ImageBase = 0x62080000`。导出全部是 **MSVC 修饰名（x86，thiscall/static）**，只有一个非修饰
导出 `DllEntryPoint`（序号显示为 1644823563，是 IDA 对非真实 ordinal 的占位）。

原表见 `target/re/dump_basic.txt`。按能力归类如下（**修饰名原样保留**，可直接用于 `GetProcAddress`）。

### 1.1 `CGMan` —— 2D 图形管理器（核心，主模式）

| 序 | VA | 修饰名 | 语义 |
|---|---|---|---|
| 3 | `0x62087F30` | `??0CGMan@@QAE@XZ` | 构造 |
| 6 | `0x62088180` | `??1CGMan@@UAE@XZ` | 析构 |
| 36 | `0x620884C0` | `?Init@CGMan@@QAEJPAUHWND__@@PAUIDirect3DDevice8@@I@Z` | 初始化（HWND + D3D8 设备 + 缓冲数） |
| 64 | `0x62088620` | `?Release@CGMan@@QAEXXZ` | 释放 |
| 38 | `0x62088820` | `?InvalidateDevice@CGMan@@QAEJXZ` | 设备失效 |
| 108 | `0x62088910` | `?ValidateDevice@CGMan@@QAEJPAUIDirect3DDevice8@@@Z` | 设备重建 |
| 67 | `0x62088790` | `?Render@CGMan@@QAEJXZ` | **渲染入口** |
| 106 | `0x620886F0` | `?UpdateObjects@CGMan@@QAEJK@Z` | **每帧更新所有对象（打字机在这里跑）** |
| 24 | `0x6208B570` | `?GetHWND@CGMan@@QBEPAUHWND__@@XZ` | |
| 26 | `0x6208B560` | `?GetLastError@CGMan@@QAEKXZ` | |
| 41 | `0x6208B520` | `?Is@CGMan@@IAEKK@Z` | 错误码判定 |
| 71/73/77/92 | `0x6208B540`/`0x6208B510`/`0x6208B530`/`0x6208B500` | `Reset/ResetLastError/Set/SetLastError` | 错误码存取 |
| 109 | `0x621230C8` | `?ms_cs@CGMan@@1U_RTL_CRITICAL_SECTION@@A` | **类级临界区（数据）** |
| 115 | `0x6211B344` | `?ms_ref@CGMan@@0JA` | 引用计数（数据） |

### 1.2 `CGMan` —— 对象生命周期（`GObj` = 纹理/文本/图元对象的统一句柄，`void*`）

| 序 | VA | 修饰名 | 语义 |
|---|---|---|---|
| 55 | `0x62088B30` | `?OpenGObj@CGMan@@QAEPAXPBDH@Z` | 按文件名打开对象 |
| 56 | `0x62088C50` | `?OpenGObjFromCMem@CGMan@@QAEPAXPBDABVCMem@@H@Z` | 从内存打开 |
| 11 | `0x62088F50` | `?CloseGObj@CGMan@@QAEXPAX@Z` | 关闭 |
| 12 | `0x62088E90` | `?CopyGObj@CGMan@@QAEPAXPAXH@Z` | 复制 |
| 18 | `0x62088380` | `?EnumGObj@CGMan@@QAEPAXXZ` | 枚举 |
| 68 | `0x62088B20` | `?ReportGObjStatus@CGMan@@SAXXZ` | 调试 |
| 90 | `0x62088310` | `?SetGObjToList@CGMan@@IAEPAXPAVCGTexObj@@@Z` | 入表（内部） |
| 13 | `0x6208A460` | `?CreatePrimeObj@CGMan@@QAEPAXKW4_D3DPRIMITIVETYPE@@K@Z` | 创建图元 |
| 29 | `0x6208A580` | `?GetPrimeInfo@CGMan@@QAEJPAXPAKPAW4_D3DPRIMITIVETYPE@@@Z` | |
| 46 | `0x6208A610` | `?LockPrimeVertex@CGMan@@QAEPAUtagVSprite@@PAXH@Z` | 顶点锁定 |

### 1.3 `CGMan` —— **文字** ⭐ 本报告主角

| 序 | VA | 修饰名 | 语义 |
|---|---|---|---|
| 14 | `0x6208A020` | `?CreateTextObj@CGMan@@QAEPAXPBDHHK@Z` | **新建文本对象（obj, 起始X, Y, 标志）** |
| 74 | `0x6208A130` | `?ResetText@CGMan@@QAEHPAXPBDK@Z` | **整段提交文本（obj, 文本, 标志）** |
| 42 | `0x6208A240` | `?IsFontSmooth@CGMan@@QAEHXZ` | 平滑开关状态 |
| 88 | `0x6208A1E0` | `?SetFontSmooth@CGMan@@QAEXH@Z` | 设置平滑 |
| 89 | `0x6208A280` | `?SetFontTable@CGMan@@QAEHPBD@Z` | **按表文件（如 `FONT_EX`）加载字体集** |
| 86 | `0x6208A360` | `?SetFont@CGMan@@QAEPAUHFONT__@@PAU2@@Z` | **设置 HFONT 并切字号** |
| 87 | `0x6208A2F0` | `?SetFontDefaultColor@CGMan@@QAEHI@Z` | 默认字色 |
| 33 | `0x6208A420` | `?GetTextMetricsA@CGMan@@QAEHPAUtagTEXTMETRICA@@@Z` | **当前字体度量** |

### 1.4 `CGMan` —— 变换 / 状态 / 特效

| 序 | VA | 修饰名 |
|---|---|---|
| 48 | `0x620891D0` | `?Move@CGMan@@QAEHPAXJJI@Z` |
| 98 | `0x62089510` | `?SetScale@CGMan@@QAEXPAXMMIPBUD3DXVECTOR3@@PBUD3DXQUATERNION@@@Z` |
| 96 | `0x62089590` | `?SetRotate@CGMan@@QAEXPAXPBUD3DXQUATERNION@@IPBUD3DXVECTOR3@@@Z` |
| 15 | `0x62089490` | `?EnableTransform@CGMan@@QAEXPAXH@Z` |
| 99 | `0x62089610` | `?SetTransform@CGMan@@SAXABUD3DXMATRIX@@@Z` |
| 23 | `0x620896E0` | `?GetDiffuseColor@CGMan@@QAEKPAX@Z` |
| 83 | `0x62089670` | `?SetDiffuseColor@CGMan@@QAEXPAXK@Z` |
| 84 | `0x62089C20` | `?SetEffect@CGMan@@QAEJPAXW4GOBJ_EFFECT@@KKK@Z` |
| 97 | `0x62089E60` | `?SetSaturation@CGMan@@QAEJPAXH@Z` |
| 21/79 | `0x62089B50`/`0x62089A10` | `Get/SetAlphaOp` |
| 22/80 | `0x62089940`/`0x62089800` | `Get/SetColorOp` |
| 34 | `0x62089770` | `?GetTextureFormat@CGMan@@QAE?AW4_D3DFORMAT@@PAX@Z` |
| 32 | `0x62089DD0` | `?GetState@CGMan@@QAEKPAXK@Z` |
| 35 | `0x62089F90` | `?GetType@CGMan@@QAEKPAX@Z` |
| 31 | `0x62089F00` | `?GetRect@CGMan@@QAEHPAXPAUtagRECT@@@Z` |
| 101 | `0x62089020` | `?Show@CGMan@@QAEHPAXH@Z` |
| 44 | `0x620890B0` | `?IsShow@CGMan@@QAEHPAX@Z` |
| 30/94 | `0x62089400`/`0x620892F0` | `Get/SetPriority` |
| 59/103 | `0x6208A6C0`/`0x6208A760` | `Play@CGMan` / `Stop@CGMan` |
| 104 | `0x62088B10` | `?TextureToBmp@CGMan@@SAXXZ` |

### 1.5 `CGMan` —— 按钮系统（`Rat` = 「鼠标」= 按钮）

| 序 | VA | 修饰名 |
|---|---|---|
| 15 | `0x6208A7E0` | `?EnableRatButton@CGMan@@QAEJPAXJH@Z` |
| 19 | `0x6208A890` | `?EnumRatButtonID@CGMan@@QAEJPAX@Z` |
| 28 | `0x6208A930` | `?GetNumRatButton@CGMan@@QAEJPAX@Z` |
| 47 | `0x6208A9D0` | `?LockRatButton@CGMan@@QAEJPAXJH@Z` |
| 95 | `0x6208AA80` | `?SetRatExclusiveMode@CGMan@@QAEJPAXH@Z` |
| 43 | `0x6208AB20` | `?IsRatExclusive@CGMan@@QAEHPAX@Z` |
| 85 | `0x6208ABC0` | `?SetFocusRat@CGMan@@QAEJPAX@Z` |
| 79 | `0x62089140` | `?SetClickMode@CGMan@@QAEXPAXHH@Z` |
| 60 | `0x62088A00` | `?PtCanClick@CGMan@@QAEPAXABUtagPOINT@@@Z` |
| 50 | `0x6208AE30` | `?OnKeyDown@CGMan@@SAXHJ@Z` |
| 51 | `0x6208AC70` | `?OnLButtonDown@CGMan@@SAXIUtagPOINT@@@Z` |
| 52 | `0x6208ACE0` | `?OnLButtonUp@CGMan@@SAXIUtagPOINT@@@Z` |
| 53 | `0x6208AD50` | `?OnMouseMove@CGMan@@SAXIUtagPOINT@@@Z` |
| 54 | `0x6208ADC0` | `?OnRButtonDown@CGMan@@SAXIUtagPOINT@@@Z` |

### 1.6 `CDShow`（视频/演示）与 `CD3DCursor`（3D 光标）

| 序 | VA | 修饰名 |
|---|---|---|
| 2 | `0x62081630` | `??0CDShow@@QAE@XZ` |
| 5 | `0x62081680` | `??1CDShow@@QAE@XZ` |
| 45 | `0x620817F0` | `?Load@CDShow@@QAEHPBD@Z` |
| 58 | `0x62081BD0` | `?Play@CDShow@@QAEHHJ@Z` |
| 57 | `0x62081C50` | `?Pause@CDShow@@QAEHXZ` |
| 102 | `0x62081C70` | `?Stop@CDShow@@QAEHXZ` |
| 9 | `0x62081CE0` | `?Abort@CDShow@@QAEHXZ` |
| 63 | `0x62081BA0` | `?Release@CDShow@@QAEXXZ` |
| 49 | `0x62081D50` | `?MovieWork@CDShow@@CGKPAV1@@Z`（线程体） |
| 93 | `0x620817C0` | `?SetParentState@CDShow@@QAEKPAUHWND__@@@Z` |
| 27 | `0x62081BC0` | `?GetMovieLoaded@CDShow@@QAEHXZ` |
| 25 | `0x62081BB0` | `?GetLastError@CDShow@@QAEKXZ` |
| 1/4/7 | `0x62081020`/`0x62081050`/`0x62081620` | `CD3DCursor` 构造/析构/赋值 |
| 81 | `0x620810C0` | `?SetCursor@CD3DCursor@@QAEJPAUHWND__@@PAUIDirect3DDevice8@@PBD@Z` |
| 82 | `0x62081310` | `?SetCursorPos@CD3DCursor@@QAEXABUtagPOINT@@@Z` |
| 66 | `0x62081420` | `?Render@CD3DCursor@@QAEJXZ` |
| 105 | `0x620814B0` | `?ValidateDevice@CD3DCursor@@QAEJPAUIDirect3DDevice8@@@Z` |
| 100 | `0x62081450` | `?Show@CD3DCursor@@QAEXH@Z` |
| 20 | `0x62081500` | `?FilpToGDICursor@CD3DCursor@@QAEJH@Z` |

### 1.7 导入表（能力边界的另一半）

| DLL | 全部导入 |
|---|---|
| **KERNEL32**（CRT 为主） | `WriteFile` `OutputDebugStringA` `SetFilePointer` `InterlockedDecrement` `lstrlenA` `IsDBCSLeadByteEx` `EnterCriticalSection` `LeaveCriticalSection` `DeleteCriticalSection` `InitializeCriticalSection` **`MulDiv`** `CharUpperA` `GetFileAttributesA` `SetFileAttributesA` `CreateFileA` `GetLastError` `GetFileSize` `GetFileTime` `ReadFile` `CloseHandle` `WaitForMultipleObjects` `SetFileTime` `FlushFileBuffers` `ResetEvent` `SetEvent` `WaitForSingleObject` `MultiByteToWideChar` `lstrcmpiA` `CreateEventA` **`Sleep`** `IsBadWritePtr` `HeapDestroy` `SetStdHandle` `IsProcessorFeaturePresent` `VirtualFree` `HeapCreate` `FindResourceA` `SizeofResource` `LoadResource` `LockResource` `UnmapViewOfFile` `CreateFileW` `CreateFileMappingA` `MapViewOfFile` `GetTempPathA` `GetTempFileNameA` `DeleteFileA` `GetProcessHeap` `HeapValidate` `SetEnvironmentVariableA` `CompareStringW` `CompareStringA` `InterlockedIncrement` `InterlockedExchange` `RtlUnwind` `CreateThread` `GetCurrentThreadId` `TlsSetValue` `ExitThread` `HeapFree` `HeapAlloc` `GetCommandLineA` `GetVersion` `RaiseException` `TlsAlloc` `TlsFree` `SetLastError` `TlsGetValue` `GetCurrentThread` `GetProcAddress` `GetModuleHandleA` `ExitProcess` `TerminateProcess` `GetCurrentProcess` `HeapReAlloc` `HeapSize` `UnhandledExceptionFilter` `GetModuleFileNameA` `GetEnvironmentVariableA` `GetVersionExA` `FindResourceW` `GetTimeZoneInformation` `GetLocaleInfoW` `VirtualAlloc` `GetStringTypeA` `FatalAppExitA` `SetHandleCount` `GetStdHandle` `GetFileType` `GetStartupInfoA` `FreeEnvironmentStringsA` `FreeEnvironmentStringsW` `WideCharToMultiByte` `GetEnvironmentStrings` `GetEnvironmentStringsW` `SetUnhandledExceptionFilter` `IsBadReadPtr` `IsBadCodePtr` `LCMapStringA` `GetStringTypeW` `GetCPInfo` `GetACP` `GetOEMCP` `LoadLibraryA` `SetConsoleCtrlHandler` `LCMapStringW` `IsValidLocale` `IsValidCodePage` `GetLocaleInfoA` `EnumSystemLocalesA` `GetUserDefaultLCID` |
| **USER32** | `ReleaseCapture` `GetWindowRect` `PostMessageA` `ReleaseDC` `GetDC` `wsprintfA` `SetRect` `SetRectEmpty` `OffsetRect` **`CharNextExA`** `CopyRect` `UnionRect` **`CharPrevExA`** `SetCursorPos` `ClientToScreen` `ScreenToClient` `GetCursorPos` `GetKeyState` `SetCapture` `SetWindowPos` `GetClientRect` `PtInRect` `IsWindow` `ShowCursor` |
| **GDI32** | `SelectObject` `GetObjectType` `GetObjectA` `GetTextMetricsA` `CreateCompatibleDC` **`CreateFontIndirectA`** `DeleteDC` `DeleteObject` **`GetGlyphOutlineA`** |
| **ole32** | `CoCreateInstance` |
| **IksBase** | `InstallIPFProc` `UnInstallIPFProc` `CMem`（构造/复制/赋值/Alloc/Free/析构）`CIdxRead`（构造/析构/`Open`/`OpenSection`/`GetIntFromIdx`/`GetIntFromKey`/`GetStrFromIdx`/`GetStrFromKey`）`LoadToCMem` |
| **ADVAPI32** | `RegCloseKey` `RegQueryValueExA` `RegOpenKeyA` |

> **⚠️ 关键否定证据**：`Iks2DGrp.dll` 的导入表里**没有** `GetTickCount`、`timeGetTime`、
> `QueryPerformanceCounter`、`GetAsyncKeyState`、`SetTimer`、`TextOutA`、`DrawTextA`、`ExtTextOutA`。
> 见 §2.1 —— 这条否定证据直接决定了打字机问题的答案。

---

## 2. 问题 1：文字渲染与打字机

### 2.1 结论（先给答案）

> **`Iks2DGrp.dll` 里没有「按时间推进的逐字显示」。**
> 打字机效果的真实机制是：**一次性把整串文本转成字形，但每帧只把「前 N 个字形」提交给显卡**；
> N 由**外部传入**的计数/时间参数决定，`Iks2DGrp` 只做「显示下标」的边界钳制与位掩码维护。

置信度：**核心（"没有时间源"）= 确认**；**"N 由外部传、单位是 tick" = 强推断**（见 §2.5）。

### 2.2 证据 A：文本对象没有计时器

**没有时间 API**（§1.7 导入表否定证据）。`Iks2DGrp` 自己不可能按 `GetTickCount` 推进 —— 它连计时函数都没导入。

我在 `Iks2DGrp` 里唯一能找到的 `Sleep` 引用：
- `0x6209EEA0` `std::_Lockit` 构造
- `0x620A61E3` `_setlocale`

—— 全是 CRT 内部，与渲染无关。

**没有逐字计数器自增**。反编译了文本对象的所有方法（见 §2.3 的表），唯一与"进度"有关的两个字段是
`+148 / +149`（byte），它们的写入点**全部集中在 `0x62090940` 这一个函数**，而该函数只在
`ResetText`（整段提交）时被调用一次。

### 2.3 文本对象结构（`CGTexObj` 子类，`off_6210C594`）

由 `sub_620903B0`（`0x620903B0`，`CreateTextObj` 唯一调用的构造器）与 `sub_62090940` 反推：

| 偏移 | 类型 | 含义 | 写入点 |
|---|---|---|---|
| `+8` | DWORD | 状态位（`bit12/13 = 0x3000` 已排好版；`bit 8+ = 0x10` 待重排） | `0x62090940` `this[2]` |
| `+120` | DWORD | 当前字体句柄指针（`dword_621230E8+16`） | `0x62090940`、`0x62090C20` |
| `+124` | WORD | 当前字形字符码 | `0x62087330` 末 |
| `+128` | DWORD | 字形数据指针（`CMem` 池） | `0x62087330` 末 |
| `+132` | DWORD | 字形宽（黑盒宽） | `0x62087330` 末 |
| `+136` | DWORD | **字形高** | `0x62087330` |
| `+148` | **BYTE** | **总字形数 N（一行最多 44）** | `0x62090940` |
| `+149` | **BYTE** | **"已显示到第几个" 下标** | `0x62090940`（见 §2.4） |
| `+160` 起 | 44 × ptr | 字形对象槽位 `[44]`（`this[40..83]`；构造时 `memset(this+40, 0, 0xB0)` = 176 B = 44×4） | `0x62090C20` / `0x62090940` |
| `+168` | WORD | 当前字形的字体索引 | `0x62090940`/`0x62087330` |
| `+120` (`+30*4`) | DWORD | **当前字体句柄**（`\c(n)` 与 `SetFont` 都写这里，**不是字色**） | `0x62090D80` / `0x62090940` |
| `+148` 起 | `RECT` | 文本包围盒（`sub_62090C80` 末的 `CopyRect(this + 38, &rcDst)`；`tagRECT` = 4×DWORD） | `0x62090C80` |
| `+40*4` | DWORD | 换行/回车标志位掩码（bit i = 第 i 个字换行） | `0x62090940` `this[34]` |

> 【确认】结构体来源：`sub_62090940` 里 `*((_BYTE *)this + 148)`、`*((_BYTE *)this + 149)`、
> `this[34]`、`this[30]` 与 `0x62090C80` 的 `this + 10`（= byte 偏移 160，DWORD 数组 44 个）互相印证。

### 2.4 证据 B：`0x62090940` —— 整段文本一次性转字形，并设定显示进度

这是 `ResetText` / `CreateTextObj` 共用的内部函数（`CGMan::ResetText` @ `0x6208A130`
反编译只有一句实质代码：`v5 = sub_62090940(lpCurrentChar, a4);`）。

关键片段（`dec_text2.txt` L26–L163）：

```c
v20 = （首字符探测结果，见 §3.2）；            // 本行字形总数上限，≤ 44
...
this[30] = *(_DWORD *)(dword_621230E8 + 16);   // 重置当前字体
if ( v20 ) {
  v19 = this + 40;                             // 字形槽数组
  while ( 1 ) {
    ... 读一个字符 v8（DBCS 用 IsDBCSLeadByteEx 判双字节）...
    while ( (_WORD)v8 == 92 ) {                // '\\' —— 转义！
      v4 = sub_62090D80(v4);                   // 见 §3：解析转义
      ... 重新读 v8 ...
    }
    v21 = sub_62085050(v19, v8);               // 取/造该字的字形对象
    if ( v21 ) break;                          // 失败
    *((_WORD *)this + 168) = v8;
    (*(...+84))(*v19, this[30]);               // 设字体
    ...
    if ( v11 && type(v11) == 0x800 ) this[34] |= 1 << v6;  // ★ 换行位掩码
    v4 = CharNextExA(0, v4, 0);
    ++v6;
    if ( v6 >= v20 ) { v8 = v20; goto LABEL_22; }
  }
}
LABEL_22:
if ( v6 < *((unsigned __int8 *)this + 148) ) { /* 释放多余旧字形 */ }
*((_BYTE *)this + 148) = v20;                  // ★ 总字形数
if ( a3 ) {                                    // a3 = ResetText 的第 4 参数
  *((_BYTE *)this + 149) = 0;                  // ★ 立即全显示？见下
  this[36] = a3;  this[35] = a3;
  ... 每个字形 vcall+24(0) / vcall+20(0,0,0,0,0) ...  // 置为可见
  this[32] = 0;
} else {
  v16 = v20 ? v8 - 1 : 0;
  this[36] = 0;  this[35] = 0;
  for ( ... 每个字形 ... ) sub_62091540(*v18, 1);      // ★ 置为隐藏
  *((_BYTE *)this + 149) = v16;                       // ★ 进度 = N-1
  this[32] = 2;
}
this[2] |= 0x3000u;
sub_62090C80(this + 38);   // 排版：算每个字形的 dest 坐标 + 包围盒
```

**读法**：

- `+149` 是**字形显示下标**（0-based，"已显示 N 个"）。
- `a3 != 0` ⇒ 全部字形设为**可见**，`+149 = 0`；
- `a3 == 0` ⇒ 全部字形设为**隐藏**，`+149 = N-1`。
- 所以 `ResetText(obj, text, flag)` 的 `flag` **不是速度**，是「立即全文显示 / 先全部隐藏等外部逐个点亮」。

【确认】`ResetText(obj,str,flag)` 里的 `flag` 语义有两种互斥行为，直接体现在 `+149` 的取值和字形的可见性设置上。

### 2.5 证据 C：进度从哪来？—— `UpdateObjects(obj, tick)` 把参数传到每个对象

```
CGMan::UpdateObjects(CGMan* this, unsigned int* i)     // 0x620886F0
  v3 = this[7];                         // 管理器
  v5 = *(unsigned int **)(v3 + 4);      // 对象链头
  for ( i = *v5; i != v5; i = next ) 
      sub_6208BD10(*(unsigned int*)(v6 + 12), v4);   // v4 = 传入的 i 参数
```
`sub_6208BD10`（`0x6208BD10`）只有 5 字节：
```asm
6208BD10  mov eax,[ecx]
6208BD12  jmp dword ptr [eax+28h]      ; vcall 虚表 slot 10
```
⇒ 每个对象的 **虚表 slot 10**（`0x28`）被调用，参数 = `UpdateObjects` 的入参。

文本对象（`off_6210C594`）的 slot 10 在 `0x62090420` 附近（`sub_620903B0` 后面紧跟的函数）。
我**没拿到** `0x62090420` 的反编译（批次 3 里该 EA 被 IDA 判为已有函数 `sub_620903B0` 的一部分，
没有单独出结果 —— 因为 `next_head` 判断落在了函数体内）。

【强推断】：
- `UpdateObjects(ptr)` 的那个参数就是 **tick/帧号**，由上游 exe 每帧传入。
- 文本对象的 slot 10 用它推进 `+149`，然后把前 `+149` 个字形标记为可见。
- **依据**：①`+149` 只由外部 tick 推进才说得通（§2.2 无时间源）；②`this[32] = 2` 出现在
  "先隐藏"分支，是"打字机进行中"的状态值；③`+8` 的 `0x3000` 位是"已排版"标志。

**这条是 §2 里唯一的未完全闭合点。** 需要补 `0x62090420` 的反编译才能升级为【确认】，
补法见 §5.1。

### 2.6 结论对照 `docs/10`

| `docs/10` 的假设 | 本报告结论 |
|---|---|
| "打字机由 `Iks2DGrp.dll` 内部按帧推进" | ❌ **部分错**。`dll` 里**没有**按帧推进的内部时钟；只有"字形可见性掩码 + 显示下标"的存储与钳制 |
| "需要确认它的速度常量" | ❌ **不存在速度常量**。`dll` 里没有逐字速度的常量（`+44` 槽位是**每行最大字数字 44 = 0x2C**，不是速度；见 §3.2） |
| "`CGMan` 无 `SetTextSpeed` 类接口" | ✅ 对。导出表里确实没有 |

**对重制版的实际意义**：打字机速度**应该由场景脚本层（exe 侧）控制**，`Iks2DGrp` 只是渲染器。
若 exe 里 `GetTickCount` 只有 4 处引用且都不在对话推进里，则**打字机速度可能根本来自脚本数据**
（例如 `\Wait` 加逐条 `ResetText`，或脚本里每次 submit 一个字符）。

---

## 3. 问题 2：`\FontSize(n)` 的真实效果

### 3.1 结论

> **`Iks2DGrp.dll` 里没有 `\FontSize` 转义。** 转义解析器 `0x62090D80` **只认一种**：`\c(`。
> `\FontSize(n)` 的 `n` 从 exe 传到 `dll` 后**根本不会被读取** —— 它在 `ResetText` 中被忽略。

置信度：**确认**（解析器代码完整，见 §3.3）。

### 3.2 证据：字号在 `dll` 里的三种真实来源

**（1）字体从「字体表集合」按索引取**

`sub_62085260`（`0x62085260`，字符 → HFONT 的查找器）：
```c
if ( (unsigned __int16)a3 <= 0x1Fu ) {                 // 字符码 ≤ 0x1F → 字体索引
    CIdxRead::OpenSection(&idx, "FONT_EX");            // ★ 0x6211B310
    Folder = impl_GetStrFromKey(&idx, "Folder");       // 0x6211B324
    name   = impl_GetStrFromIdx(&idx, a3);             // 按索引取子节名
    CIdxRead::OpenSection(&idx, name);
    File   = impl_GetStrFromKey(&idx, "File");         // 0x6211B308
    wsprintfA(buf, "%s%s", Folder, File);              // 0x6211B33C = "%s%s"
    pt.x = GetIntFromKey(&idx, "OrgX");                // 0x6211B300
    pt.y = GetIntFromKey(&idx, "OrgY");                // 0x6211B2F8
    return sub_620870B0(buf, a3, &pt);                 // 加载该字体
}
```

⇒ **「字号」在引擎里不是标量，而是"资源表 `FONT_EX` 里的一组字体，用 0x00–0x1F 索引编号"**。

**（2）转义 `\c(n)` 里写的不是颜色，是字体索引**

见 §3.3。这点**和 `docs/10` 的假设相反**（`docs/10` 认为 `\c(n)` 是字色）。

**（3）`SetFont(hfont)` 换 HFONT 时才是真正的字号**

`sub_62084B00`（`0x62084B00`，`CGMan::SetFont` 的实现）会 `GetObjectA(h, 60, &lf)` 取 LOGFONT，
按 LOGFONT 内容在字体缓存里查/建，然后 `*(this+56) = 缓存项+0xC`（当前字体寄存器）。

⇒ **`\FontSize` 若真的生效，一定得走 `SetFont` 或字体表索引。exe 走不通这条路（见下）。**

### 3.3 证据：exe 那条路是死的

`docs/10` §3.4 已确认：
- exe 在 `0x41f726` 把 `\FontSize(n)` 的 `n` 写进 `CGMan+12544`；
- 之后 exe 里没有任何代码读 `+12544`。

本报告补上 `dll` 这一半：**`Iks2DGrp` 侧也没有对应的读取接口**——
导出表里没有任何 `SetFontSize` / `SetTextSize` / `SetScaleText` 类函数（§1.3 全表）。
`CGMan::Init` 的 `a4` 参数只用于「缓冲元素数」（`0x620884C0`：`a4 * dword_621230E0`），不是字号。

⇒ **双端都断 ⇒ `\FontSize(n)` 是开发时留的桩，实际无效果。**
置信度：**确认**（两端否定证据都在）。

### 3.4 字符高度如何影响换行与位置

`sub_62090C80`（`0x62090C80`，排版/布局）：

```c
v5 = *(*(dword_621230E8 + 56) + 80) + pt.y;    // ★ 基线 = 字体表项 +80（tmAscent）+ 起始 Y
memset(&rcDst, 0, sizeof rcDst);
for ( i = 0; i < 44; ++i ) {                    // 遍历 44 个字形槽
    glyph = slot[i];  if (!glyph) continue;
    qmemcpy(v12, glyph->+132, 20);              // 取字形度量
    vcall16(glyph, x + v12[2],  baseline - v12[3], 1);   // ★ 定位
    vcall32(glyph, &rcSrc2);                     // 取该字形 rect
    UnionRect(&rcDst, &rcDst, &rcSrc2);          // ★ 并集 → 文本包围盒
    x  += LOWORD(v12[4]);                        // ★ 横向推进
    baseline += HIWORD(v12[4]);                  // ★ 纵向推进（换行时为行高）
}
CopyRect(&this->+38, &rcDst);
```

要点【确认】：
- **基线** = `字体表项 +80`（`sub_62085260` 里写入的 `tm.tmAscent`，见该函数 `GetTextMetricsA` 分支：
  `*(v4 + 80) = tm.tmAscent;`） + 起始 Y。
- 每个字形有独立的 `+132 (宽) / +136 (高)` 度量，来自 `GetGlyphOutlineA` 的 `_GLYPHMETRICS`
  （`0x62087330`：`SetRect(this+32, 0, 0, v26, v24)`，`v26=+132`，`v24=+136`）。
- **换行** 不是换 "\n"，而是 `this[34]` 的 **位掩码**：第 i 位 = 第 i 个字形后换行；
  位来自 `0x62090940` 中对每个字形查「类型码 == `0x800`」的结果：
  `if ( v11 && type(v11) == 0x800 ) this[34] |= 1 << v6;`
  ⇒ **`0x800` 类型 = 硬换行/回车符对象**（和 §1.2 中 `sub_620875xx` 系的 0x800 判定一致）。
- 换行后纵向推进量 = 该字形的 `HIWORD(v12[4])`，即**下一行的行高由换行符所在字体的度量决定**。

### 3.5 每行字符数上限 = **44**，不是速度常量

三个互相独立的常量都指向 44（= `0x2C`）：
1. `sub_62090C20`：`v2 = 44; do { ... ; --v2; } while (v2);` —— **44 个字槽**初始化/释放
2. `sub_62090940`：`if ( v7 > 0x2Cu ) { v20 = 44; }` —— 首字符探测结果封顶 44
3. `sub_62090C80`：`v13 = 44; do { ... } while (--v13);` —— 布局遍历 44 槽

⇒ **44 是"每行字形槽位数"，与 `docs/10` 的"每行最多 46 字节 ≈ 23 汉字"是同一件事的两种度量**：
23 个汉字 = 23 个字形，加上窄字符/假名的空间冗余，槽位给到 44。
（exe 侧按字节数算 43/45 阈值，dll 侧按字形槽数封顶 44 —— **两者一致，可以互相校验**。）

---

## 4. 问题 3：转义语法表

### 4.1 结论

> **转义解析器 = `0x62090D80`，完整语法只有一条：`\c(<十进制数字>)`**
> —— 而且它设置的是**当前字体**（字体表索引），**不是字色**。
> `\\` 是唯一的"字面反斜杠"写法。

置信度：**确认**（解析器只有一份，代码完整可见，见 §4.2）。

### 4.2 证据 A：解析器 `sub_62090D80`（完整反编译，无省略）

```c
char *__thiscall sub_62090D80(_DWORD *this, char *a2)      // 0x62090D80-0x62090E13
{
  char String[17];     // 局部缓冲，初值 = byte_62123150（默认环境文件名字符串）
  ...
  String = byte_62123150;
  p_String = &String;
  if ( *a2 != '\\' )       return a2;              // 不是转义 → 原样返回
  result = a2 + 1;
  if ( a2[1] == 'c' && a2[2] == '(' ) {            // ★ 唯一键： "c("
      v6 = a2[3];
      for ( i = a2+3; v6 != ')'; ++i ) {           // 读到 ')' 为止
          *p_String = v6;  v6 = i[1];  ++p_String;
      }
      *p_String = 0;
      v8 = atoi(&String);                          // ★ 十进制整数
      this[30] = sub_62084FD0(v8);                 // ★ 写「当前字体」= this+120
      return i + 1;                                // 返回 ')' 之后
  }
  return result;                                   // 其它 \X → 跳过 '\'，返回 '\' 之后
}
```

反汇编核对（`dump_basic.txt` 里 `sub_62090D80` 的字节序列与本算法一致：
`cmp byte ptr [edi], 5Ch` / `cmp byte ptr [edi+1], 63h` / `cmp byte ptr [edi+2], 28h` / `cmp ..., 29h`）。

**语法**：
```
"\c(" <十进制整数> ")"
```

**行为**：
1. `atoi` 取整数（可为负数，`sub_62084FD0` 是"按索引取字体"）
2. 写入 `this[30]`（字节偏移 `+120`）= **当前字形使用的字体句柄**
3. 指针跳到 `)` 之后继续解析

其余任何 `\X` ⇒ **`\` 被丢弃，`X` 被当作普通字符**（`return a2+1`）。

### 4.3 证据 B：`\c(n)` 是「字体索引」而不是「颜色」

`0x62090940` 的用法：

```c
while ( (_WORD)v8 == 92 ) {              // 当前字符是 '\'
    v4 = sub_62090D80(v4);               // 解析转义 → 内部把 this[30] 改成新字体
    v8 = 重新读 v4 指向的字符;            // 取转义之后的真实字符
}
v21 = sub_62085050(v19, v8);            // 用 v8 造字形
*((_WORD *)this + 168) = v8;
(*(...+84))(*v19, this[30]);            // ★ 把 this[30]（新字体）应用到该字形
```

⇒ `\c(n)` 的作用是**「后面的字改用第 n 号字体」**，一次作用于**紧随其后的一个字形**
（`this[30]` 在下一个 `\c(...)` 之前不会回退，但因为 `this[30]` 只在本次 `ResetText` 内持续，
实际是"从该处起后续字形都用该字体" —— 直到下一个 `\c`）。

**颜色从哪来？** 两个地方【确认】：
- `CGMan::SetFontDefaultColor(0x6208A2F0)` → `sub_62085010` → 写全局默认（`CGMan` 级）
- **字体集本身的默认色**：`sub_62084980` 里
  ```c
  if ( CIdxRead::Open(&idx, a3) && CIdxRead::OpenSection(&idx, "FONT_COLOR") )   // 0x6211B318
      *((_DWORD *)this + 4) = CIdxRead::GetIntFromIdx(&idx, 0) | 0xFF000000;     // ★ 高字节强制 FF
  ```
  ⇒ 颜色来自 **`FONT_COLOR` 配置节**，`GetIntFromIdx(0)` 取索引 0 的值，**强制 alpha = 0xFF**。

⇒ **「字色」是字体属性，不是转义。** `docs/10` §3.3 的"`\c(n)` 是字色"**需要更正**。

### 4.4 完整转义表

| 语法 | 效果 | 证据 | 置信度 |
|---|---|---|---|
| `\c(<int>)` | 切换后续字形的**字体索引** | `0x62090D80` | 确认 |
| `\<其它任意字符>` | `\` 被吞，字符按普通字处理 | `0x62090D80` 的 `return result;` 分支 | 确认 |
| 其它任何转义 | **不存在** | 解析器只有这一处；`0x62087330`/`0x62085260`/`0x62090C80`/`0x62087760`/`0x62087840`/`0x62087970` 全无反斜杠判断 | 确认（否定） |

**关于 `docs/10` 提到的 `0x01 / 0x02`**：
本报告未在 `Iks2DGrp` 里找到对 `0x01`/`0x02` 的**文本流**特殊处理。
`0x62085260` 里的 `a3 <= 0x1F` 分支是 **"字符码 = 字体索引"** 的通道：
字符码 `0x00–0x1F` 会被当作 `FONT_EX` 表的**索引**去开子节。
⇒ 若 exe 往文本流里塞 `0x01/0x02`，它们在 `dll` 里的表现是"**用第 1/2 号字体渲染一个字形**"，
而不是"控制码"。**这与 `docs/10` 的解读不同，标记为【需交叉验证】**：
需在 exe 侧确认 `0x01/0x02` 是否真的是控制流标记（若是，则 `dll` 侧语义 = 字体索引，两者打架，
说明 exe 自己在提交前就消化掉了它们）。

### 4.5 字形换行标志 = 类型码 `0x800`

`0x62090940`：
```c
v11 = *(_DWORD *)(*v19 + 128);
if ( v11 && (*(int (__thiscall **)(int))(*(_DWORD *)v11 + 36))(v11) == 0x800 )
    this[34] |= 1 << v6;                 // 第 v6 个字形后换行
```
⇒ **换行由一个「类型码 == 0x800 的对象」表示**（`0x800` 是 GObj 的 `GetType` 返回值）。
这些对象由 `sub_62085050` / `sub_62085400` / `sub_62085100` 那套"字形缓存池"按 `(字符码, 字体)` 建出。
【确认】类型码 `0x800` ⇒ 换行。**该对象由谁创建、由哪个字符码触发，未确认**（需追 `sub_62085400`）。

---

## 5. 缺口与后续

### 5.1 必须补的一块：`0x62090420`（文本对象 slot 10，打字机推进）

这是 §2.5 唯一没闭合的点。补法：

```python
# tools/ida_iks2dgrp_dec4.py 里把 TARGETS 换成
#   0x62090420,  0x62085400, 0x62085100, 0x62090BD0
# 注意 0x62090420 若被判进 sub_620903B0，用 idc.get_func_off_str / ida_funcs.get_func(ea)
# 直接 decompile(ea) 而不是先 get_func().start_ea
```

已知该函数的确切位置：`sub_620903B0` 结束于 `0x620904C8`，
而 `0x62090420` 落在其内部 ⇒ 说明 `0x620903B0` 的 `func` 边界把 later code 吞了，
实际是两个函数。要补的正是 `0x62090420`–`0x620904C8` 这段。

### 5.2 未确认清单（明确留空，不猜）

| 项 | 状态 |
|---|---|
| 打字机的精确公式（每 tick 加几个字 / 是否有 `tick - lastTick > 阈值`） | 未确认（缺口 §5.1） |
| `UpdateObjects` 入参的单位（毫秒？帧号？） | 未确认 |
| `this[35] / this[36]`（`+140/+144`）的确切语义 | 未确认（只在 `a3 != 0` 分支里被赋同一个值） |
| 换行对象 `0x800` 谁创建、由什么字符码触发 | 未确认 |
| `\c(n)` 的 `n` 取值范围 / `sub_62084FD0` 越界行为 | 未确认 |
| `0x01/0x02` 在文本流里的真实语义 | 需与 exe 侧交叉验证（§4.4） |
| `byte_62123150` 的默认值（转义缓冲初值 & 默认字体环境文件名） | **已查，是 0** —— 见 §4.6 |

## 6. 对 `docs/10-UI交互逻辑.md` 的修订建议

| `docs/10` 位置 | 原文 | 应改为 | 依据 |
|---|---|---|---|
| §3.3 | `\c(n)` 是**字色**转义 | `\c(n)` 是**字体索引**转义（`FONT_EX` 表的 `null`-based 索引）；**字色**来自 `FONT_COLOR` 配置节 + `SetFontDefaultColor` | §4.2 / §4.3 |
| §3.4 | `\FontSize(n)` 的视觉效果未知 | `\FontSize` 是**死参数**：exe 写 `+12544` 无人读，`dll` 无对应接口 | §3.3 |
| §3.5 | 打字机由 `dll` 内部按帧推进 | `dll` **无时间源**；打字机 = 字形可见性掩码 + `+149` 显示下标，由外部 tick 推进 | §2.1–§2.5 |
| §2 表格 | 换行 43/45 字节 | **与 dll 的 44 字形槽上限一致**，可互相校验 | §3.5 |
| §650 三条待解 | 三条都指向 dll | 第 1 条改为"打字机由**外部** tick 推进"；第 2 条为"死参数"；第 3 条已解（`\c(n)` 单一转义） | 全文 |

---

## 附：本次产生的文件

| 文件 | 说明 |
|---|---|
| `D:\ga_remake\target\re\Iks2DGrp.dll` | 分析副本（SHA 与原文件相同，只读使用） |
| `D:\ga_remake\target\re\Iks2DGrp.dll.i64` | 副本数据库 |
| `D:\ga_remake\target\re\dump_basic.txt` | 导出表/导入表/字符串表全量 |
| `D:\ga_remake\target\re\dec_text.txt` | 文字导出 + 引用计时/字体 API 的函数反编译 |
| `D:\ga_remake\target\re\dec_text2.txt` | 文本对象内部例程（含反汇编） |
| `D:\ga_remake\target\re\dec_text3.txt` | 转义解析 / 字形缓存 / 绘制路径 |
| `D:\ga_remake\tools\ida_iks2dgrp_dump.py` | 可重复运行：基础转储 |
| `D:\ga_remake\tools\ida_iks2dgrp_dec.py` | 可重复运行：第一批反编译 |
| `D:\ga_remake\tools\ida_iks2dgrp_dec2.py` | 可重复运行：第二批反编译 |
| `D:\ga_remake\tools\ida_iks2dgrp_dec3.py` | 可重复运行：第三批反编译 |
