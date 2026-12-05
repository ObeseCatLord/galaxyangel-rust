# 92 - CGMan 按钮系统完整逆向报告（Milestone M1）

> **验证基线**：本报告全部结论均基于对原始二进制文件 `D:\ga\Iks2DGrp.dll`、`D:\ga\GA_chs.exe`、`D:\ga\IksApp.dll` 的机器码反汇编（`capstone` x86-32）与 PE 解析（`pefile`）。**所有文件偏移均按 `pe.get_offset_from_rva(va - ImageBase)` 严格计算**，不使用 IDA 伪 C 作为证据；未经机器码或数据直接证实的内容一律标注 `未确认`。

---

## 0. 目标 PE 基本信息与 Q5 IAT 精确重算

### 0.1 模块基址与节区布局

| 模块 | 路径 | ImageBase | 关键节区 (VA / VSize / RawOff / RawSize) |
|---|---|---:|---|
| `Iks2DGrp.dll` | `D:\ga\Iks2DGrp.dll` | `0x62080000` | `.text`: `0x62081000` / `0x8AB30` / `0x1000` / `0x8B000`<br>`.rdata`: `0x6210C000` / `0xE3EB` / `0x8C000` / `0xF000`<br>`.data`: `0x6211B000` / `0x9B04` / `0x9B000` / `0x9000` |
| `GA_chs.exe` | `D:\ga\GA_chs.exe` | `0x00400000` | `.text` 起始于 `0x00401000` |
| `IksApp.dll` | `D:\ga\IksApp.dll` | `0x620E0000` | `.text` 起始于 `0x620E1000` |

### 0.2 Q5：`Iks2DGrp.dll` IAT (`0x6210C240..0x6210C2A0`) 精确重算

#### 问题根因（澄清 `docs/91` §5.1 中的 Hint-Name RVA 混淆）
在磁盘 PE 文件（未经过 Windows Loader 绑定修正）中，位于 `.rdata` 节区的 IAT 槽位存储的是指向 `IMAGE_IMPORT_BY_NAME`（`u16 Hint + ASCII Name`）的 **32 位 RVA**，Loader 在加载时将其覆写为目标函数的实际 VA：
- `0x6210C240`（`file_off = 0x8C240`）的磁盘 DWORD 是 `0x000987BC`（Hint-Name RVA），指向 `"ReleaseCapture"`。
- `0x6210C288`（`file_off = 0x8C288`）的磁盘 DWORD 是 `0x000987AE`（Hint-Name RVA），指向 `"SetCapture"`。
- 两者绝不是同一个函数：`0x6210C240 = USER32.dll!ReleaseCapture`，`0x6210C288 = USER32.dll!SetCapture`。因此 `OnLButtonUp` (`0x62093CBD`) 与 `OnRButtonDown` (`0x62093D74`) 调用的是 `ReleaseCapture`，`OnLButtonDown` (`0x62093C91`) 调用的是 `SetCapture`。

#### `pefile` 实测完整表（`0x6210C240..0x6210C2A4`）

| IAT Slot VA | File Offset (`get_offset_from_rva`) | Raw DWORD (Hint-Name RVA) | 解析导入符号 (`DLL!Symbol`) |
|---:|---:|---:|---|
| `0x6210C240` | `0x8C240` | `0x000987BC` | `USER32.dll!ReleaseCapture` |
| `0x6210C244` | `0x8C244` | `0x000986C0` | `USER32.dll!GetWindowRect` |
| `0x6210C248` | `0x8C248` | `0x000986D0` | `USER32.dll!PostMessageA` |
| `0x6210C24C` | `0x8C24C` | `0x000986E0` | `USER32.dll!ReleaseDC` |
| `0x6210C250` | `0x8C250` | `0x000986EC` | `USER32.dll!GetDC` |
| `0x6210C254` | `0x8C254` | `0x000986F4` | `USER32.dll!wsprintfA` |
| `0x6210C258` | `0x8C258` | `0x00098700` | `USER32.dll!SetRect` |
| `0x6210C25C` | `0x8C25C` | `0x0009870A` | `USER32.dll!SetRectEmpty` |
| `0x6210C260` | `0x8C260` | `0x0009871A` | `USER32.dll!OffsetRect` |
| `0x6210C264` | `0x8C264` | `0x00098728` | `USER32.dll!CharNextExA` |
| `0x6210C268` | `0x8C268` | `0x00098736` | `USER32.dll!CopyRect` |
| `0x6210C26C` | `0x8C26C` | `0x00098742` | `USER32.dll!UnionRect` |
| `0x6210C270` | `0x8C270` | `0x0009874E` | `USER32.dll!CharPrevExA` |
| `0x6210C274` | `0x8C274` | `0x0009875C` | `USER32.dll!SetCursorPos` |
| `0x6210C278` | `0x8C278` | `0x0009876C` | `USER32.dll!ClientToScreen` |
| `0x6210C27C` | `0x8C27C` | `0x0009877E` | `USER32.dll!ScreenToClient` |
| `0x6210C280` | `0x8C280` | `0x00098790` | `USER32.dll!GetCursorPos` |
| `0x6210C284` | `0x8C284` | `0x000987A0` | `USER32.dll!GetKeyState` |
| `0x6210C288` | `0x8C288` | `0x000987AE` | `USER32.dll!SetCapture` |
| `0x6210C28C` | `0x8C28C` | `0x000986B0` | `USER32.dll!SetWindowPos` |
| `0x6210C290` | `0x8C290` | `0x000986A0` | `USER32.dll!GetClientRect` |
| `0x6210C294` | `0x8C294` | `0x00098694` | `USER32.dll!PtInRect` |
| `0x6210C298` | `0x8C298` | `0x00098688` | `USER32.dll!IsWindow` |
| `0x6210C29C` | `0x8C29C` | `0x0009867A` | `USER32.dll!ShowCursor` |
| `0x6210C2A0` | `0x8C2A0` | `0x00000000` | （`USER32.dll` IAT 结束零分隔符；下一项 `0x6210C2A4` 为 `ole32.dll!CoCreateInstance`） |

---

## 1. `CGMan` 10 个按钮导出函数与核心辅助函数的完整反汇编分析

`Iks2DGrp.dll` 中 `CGMan` 按钮相关导出均使用同一套模板：
1. 加全局静态临界区 `CGMan::ms_cs`（`0x621230C8`）保护（C++ EH frame 包裹）。
2. 对象级函数将 `void* hObj` 传入 `ValidateGObj`（`0x6208F1C0`）校验非空与自指针，再调用虚槽 `[vtable+0x24]` 检查返回 `0x2000`（`CGRatObj`）。
3. 全局输入导出（`OnLButtonDown` / `OnLButtonUp` / `OnMouseMove` / `OnRButtonDown` / `OnKeyDown`）均为 `__cdecl` 静态函数，经 `0x62095650..0x620956D0` 的 cdecl 中转桩进入 `CGRatBtnMgr` 输入实现。

### 1.1 `EnableRatButton` (`0x6208A7E0`, `off=0xA7E0`)
- 原型：`long __thiscall CGMan::EnableRatButton(void* hObj, int buttonID, int bEnable)`（`ret 0xC`）
- 逻辑：`EnterCriticalSection` -> `ValidateGObj(hObj)` -> `[esi+0x24]() == 0x2000` -> 调用 `CGRatObj::EnableButton(buttonID, bEnable)`（`0x62094ED0`）。若任一校验或按钮查找失败，返回 `0xF1FFFFFF`；成功返回 `0`。

```text
6208A7E0  push -1 / push 0x6210AAF8 / push fs:[0] ...  ; SEH + EnterCriticalSection(0x621230C8)
6208A80A  mov eax, [esp+0x18]      ; hObj
6208A816  push eax
6208A817  call 0x6208F1C0          ; ValidateGObj(hObj)
6208A81C  mov esi, eax
6208A821  test esi, esi / je fail
6208A825  mov edx, [esi] / mov ecx, esi
6208A829  call [edx+0x24]          ; CGObj::GetType()
6208A82C  cmp eax, 0x2000 / jne fail
6208A833  mov eax, [esp+0x20]      ; bEnable
6208A837  mov ecx, [esp+0x1C]      ; buttonID
6208A83B  push eax / push ecx / mov ecx, esi
6208A83F  call 0x62094ED0          ; CGRatObj::EnableButton
6208A844  ... LeaveCriticalSection ...
6208A862  ret 0xC
fail (0x6208A865): LeaveCriticalSection -> mov eax, 0xF1FFFFFF -> ret 0xC
```

### 1.2 `EnumRatButtonID` (`0x6208A890`, `off=0xA890`)
- 原型：`int __thiscall CGMan::EnumRatButtonID(void* hObj)`（`ret 4`）
- 逻辑：校验 `ValidateGObj(hObj)` 且 `GetType() == 0x2000` 后，调用 `0x62094EC0` -> `jmp 0x62092A00`（`CGRatBtnMgr::EnumButtonID`）。内部以全局游标 `[0x6211B3C0]` 在 `[btn_mgr+4]`（`std::map<int, BtnEntry>`）上做 `lower_bound` / 中序后继遍历，返回下一个 `buttonID`（遍历完毕或空时返回 `-1`）。校验失败返回 `0xF1FFFFFF`。

```text
6208A890..6208A8CC  EnterCriticalSection -> ValidateGObj(hObj)
6208A8D5..6208A8DC  call [esi->vtable+0x24]; cmp eax, 0x2000
6208A8E5            call 0x62094EC0 (-> jmp 0x62092A00)
6208A908            ret 4
fail (0x6208A90B):  LeaveCriticalSection -> mov eax, 0xF1FFFFFF -> ret 4
```

### 1.3 `GetNumRatButton` (`0x6208A930`, `off=0xA930`)
- 原型：`int __thiscall CGMan::GetNumRatButton(void* hObj)`（`ret 4`）
- 逻辑：校验 `ValidateGObj(hObj)` 与 `GetType() == 0x2000` 后，调用 `0x62094EB0`：直接读取 `[[hObj + 0x88] + 0x10]`（即 `btn_map.size()`）。失败返回 `0xF1FFFFFF`。

```text
6208A983  mov ecx, esi / call 0x62094EB0  ; mov eax, [ecx+0x88]; mov eax, [eax+0x10]; ret
6208A9A8  ret 4
fail (0x6208A9AB): mov eax, 0xF1FFFFFF -> ret 4
```

### 1.4 `LockRatButton` (`0x6208A9D0`, `off=0xA9D0`)
- 原型：`long __thiscall CGMan::LockRatButton(void* hObj, int buttonID, int bLock)`（`ret 0xC`）
- 逻辑：校验后调用 `0x62094F10` -> `CGRatBtnMgr::LockButton(buttonID, bLock)`（`0x620930A0`）。成功时置 `[esi+8] |= 0x2000` 并返回 `0`；失败返回 `0xF1FFFFFF`。

```text
6208AA23  mov eax, [esp+0x20] / mov ecx, [esp+0x1C]
6208AA2B  push eax / push ecx / mov ecx, esi
6208AA2F  call 0x62094F10          ; CGRatObj::LockButton
6208AA52  ret 0xC
fail (0x6208AA55): mov eax, 0xF1FFFFFF -> ret 0xC
```

### 1.5 `SetRatExclusiveMode` (`0x6208AA80`, `off=0xAA80`)
- 原型：`long __thiscall CGMan::SetRatExclusiveMode(void* hObj, int bExclusive)`（`ret 8`）
- 逻辑：校验后调用 `0x62094F60` -> `CGRatBtnMgr::SetExclusive(bExclusive)`（`0x62092AC0`），然后**固定返回 `0`**（成功分支 `0x6208AAEA xor eax, eax`）。失败返回 `0xF1FFFFFF`。

```text
6208AAD3  mov eax, [esp+0x1C] / mov ecx, esi / push eax
6208AADA  call 0x62094F60          ; CGRatObj::SetExclusive
6208AAEA  xor eax, eax / ... / ret 8
fail (0x6208AAFE): mov eax, 0xF1FFFFFF -> ret 8
```

### 1.6 `IsRatExclusive` (`0x6208AB20`, `off=0xAB20`)
- 原型：`int __thiscall CGMan::IsRatExclusive(void* hObj)`（`ret 4`）
- 逻辑：校验后调用 `0x62094F80`：读取 `([[hObj+0x88]] >> 1) & 1`（`CGRatBtnMgr` 状态字 bit 1，`0x02`）。**注意失败返回 `0`（而非 `0xF1FFFFFF`）**。

```text
6208AB73  mov ecx, esi / call 0x62094F80  ; (flags >> 1) & 1
6208AB98  ret 4
fail (0x6208AB9B): xor eax, eax -> ret 4
```

### 1.7 `SetFocusRat` (`0x6208ABC0`, `off=0xABC0`)
- 原型：`int __thiscall CGMan::SetFocusRat(void* hObj)`（`ret 4`）
- 逻辑：校验后先调用 `0x62094EB0`（`GetNumRatButton`）检查按钮数量是否 `!= 0`；非零则调用 `0x62094F50` -> `0x62092BC0`（`CGRatBtnMgr::SetFocus`），把该 `CGRatBtnMgr*` 节点挪到全局独占表 `0x62123180` 头部（仅在同时具备 `exclusive(bit1)` 与 `active(bit0)` 时生效，返回值即 `eax` 为空或节点指针）；校验失败或按钮数为 0 时返回 `0`。

```text
6208AC15  call 0x62094EB0 / test eax, eax / je 0x6208AC46
6208AC20  call 0x62094F50 (-> jmp 0x62092BC0)
6208AC43  ret 4
fail (0x6208AC46): xor eax, eax -> ret 4
```

### 1.8 `OnLButtonDown` (`0x6208AC70`, `off=0xAC70`)
- 原型：`void __cdecl CGMan::OnLButtonDown(UINT nFlags, POINT pt)`（栈由调用者平衡；内层加锁转发 3 个 DWORD 到 `0x62095650` -> `0x62093C50`）
- 核心逻辑（`0x62093C50`）：**不做任何命中测试、不发送窗口消息、不切换任何按钮贴图**；仅在激活且未受 `[0x62123174]` bit3 抑制且存在活动 RAT 时，置位 `[0x62123174] |= 0x02` 并调用 `SetCapture(g_hwnd)`（`0x6210C288`）。

```text
6208AC70..6208ACA8  EnterCriticalSection -> push [esp+0x1C], [esp+0x18], [esp+0x14]
6208ACB0            call 0x62095650  -> call 0x62093C50 -> add esp, 0xC
6208ACB8..6208ACD1  LeaveCriticalSection -> ret
```

### 1.9 `OnLButtonUp` (`0x6208ACE0`, `off=0xACE0`)
- 原型：`void __cdecl CGMan::OnLButtonUp(UINT nFlags, POINT pt)`（转发到 `0x62095670` -> `0x62093CA0`）
- 核心逻辑（`0x62093CA0`）：
  1. 若 `[0x62123174]` bit3 (`0x08`) 置位或 bit1 (`0x02`) 未置位，直接返回。
  2. 清除 bit1（`and al, 0xFD`）并调用 `ReleaseCapture()`（`0x6210C240`）。
  3. 检查当前焦点按钮 `[0x6211B3B8]` (`!= -1`) 与 `[0x62123178]` (`g_focus_rat != NULL`，若独占链表非空则必须等于独占链表头元素)，通过 `FindBtn` (`0x620926C0`) 查得 `FindBtn_ret`（map 节点 `+0x0C`），按钮标志位于 `[FindBtn_ret + 8]`（即 `BtnEntry + 0x04`）。
  4. 若 `[FindBtn_ret + 8]` 含 `0x2000` 则 `PostMessageA(hwnd, 0x484A, 1, 1)`（通知客户端播放 1 号点击音效），否则若含 `0x4000` 则 `PostMessageA(hwnd, 0x484A, 1, 0)`（通知播放 2 号点击音效）。
  5. 最后必然 `PostMessageA(hwnd, 0x48AB, buttonID, [g_focus_rat + 0x18])`（即 `lParam = hRatObj`）。注意：`OnLButtonUp` **不二次检查 `[BtnEntry + 0x04] & 0x10`**，完全依赖 `EnableButton(0)` 时清除 `0x10`/`0x02` 并重置焦点。

### 1.10 `OnRButtonDown` (`0x6208ADC0`, `off=0xADC0` -> `0x620956B0` -> `0x62093D60`)
- 原型：`void __cdecl CGMan::OnRButtonDown(UINT nFlags, POINT pt)`
- 逻辑：`0x6208ADC0` 加锁转发到 `0x620956B0` (`off=0x156B0`) -> `0x62093D60` (`off=0x13D60`)：
```text
62093D60  mov eax, [0x62123174]
62093D65  test al, 8 / jne ret       ; bit3 抑制时不处理
62093D69  test al, 2 / je ret        ; 仅当之前有 LButtonDown 捕获时有效
62093D6D  and al, 0xFD               ; 清除 bit1
62093D6F  mov [0x62123174], eax
62093D74  jmp dword ptr [0x6210C240] ; USER32.dll!ReleaseCapture
```
- **结论**：`CGMan::OnRButtonDown` 只负责在“左键按下拖动期间按右键”时取消待决点击并释放鼠标捕获，本身不处理游戏界面逻辑或发出消息。

---

### 1.11 核心支撑辅助函数反汇编摘要

| 函数 | VA (`off`) | 关键机制 |
|---|---|---|
| `CGMan::OnMouseMove` | `0x6208AD50` (`0xAD50`) -> `0x62095690` -> `0x62093E10` (`0x13E10`) | 若 `[0x6211B3BC] == -1` 或 `([0x62123174] & 0x0C) != 0` 直接返回；调用 `0x62093D80`（对独占表头或正常表调用 `CGMan::PtCanClick`）获得命中 `CGObj*`。若未命中且原有焦点则 `ClearFocus`；若命中同一按钮（比较 normal/focus/lock/block 四个 GObj*）则不变；否则 `ClearFocus` 后在所属 `CGRatBtnMgr` map 中查找具备 `focus_gobj != NULL` 且匹配当前状态（normal+bit0 / lock+bit2 / block+bit3）的按钮，调用 `SetMouseFocus` (`0x62093A70`)。 |
| `CGMan::OnKeyDown` | `0x6208AE30` (`0xAE30`) -> `0x620956D0` -> `0x62093B80` (`0x13B80`) | 检查 `[0x62123174] & 8 == 0` 且存在活动 RAT。查表 `0x62093C24`（覆盖 `VK 0x09..0x28`）：`VK_TAB (0x09)` 查 `GetKeyState(VK_SHIFT)` 决定向前/向后 `MoveFocus`；`VK_RETURN (0x0D)` 跳 `0x62093400` 触发当前焦点按钮（同样发 `0x484A` + `0x48AB` 并清 bit2）；`VK_LEFT/UP (0x25/0x26)` 向后移动，`VK_RIGHT/DOWN (0x27/0x28)` 向前移动。 |
| `CGMan::PtCanClick` | `0x62088A00` (`0x8A00`) | 从 `[esi+0x1C]` RB-树 `end()` 开始，用 `0x6208BAB0` (`operator--`，中序前驱) **从高优先级向低优先级（逆绘制顺序、从前景到背景）**遍历对象。跳过 `[obj+8] & 1`（隐藏对象）。调用 `[obj->vtable+0x1C](pt)`：返回 `0` 则继续下探；返回 `1`（不透明阻挡且不可点击）则**提前中断并整体返回 `NULL`**；返回 `3`（命中可点击对象）则返回 `[obj+4]`（自身句柄）。 |
| `CGMan::UpdateObjects` | `0x620886F0` (`0x86F0`) | 若 `[esi+4] & 0x80000000` 且 `[esi+0x1C]` 有对象且 `dt != 0`，顺序遍历所有 `CGObj` 并调用 `0x6208BD10`（更新各对象时间帧，包括 `CGRatObj::Update`）。 |
| `CGMan::SetClickMode` | `0x62089140` (`0x9140`) | `ret 0xC` `(hObj, bClickable, bPassThrough)`：调用 `0x6208F1C0` 校验 `hObj`，设/清 `[obj+8]` 的 `0x100` (`bClickable == 1`) 与 `0x800` (`bPassThrough == 1`)。当 `0x100` 为 0 时，`0x800` 置 1 表示穿透（`PtCanClick` 返回 `0`），清 0 表示不透明阻挡（返回 `1`）；对应 `GA_chs.exe` `0x43C19B` (`SetClickMode(obj, 0, 1)`) 与 `0x43C1D9` (`SetClickMode(obj, 1, 0)`)。 |
| `CGRatBtnMgr::FindBtn` | `0x620926C0` (`0x126C0`) | 在 `[this+4]` (`std::map<int, BtnEntry>`) 中 `lower_bound(buttonID)` 并检查 key 相等，返回 `&node->value`（即 `BtnEntry*`），未找到返回 `NULL`。 |
| `CGRatBtnMgr::EnableButton` | `0x62092FA0` (`0x12FA0`) | 找 `BtnEntry`；`bEnable != 0` 时清 bit3 (`0x08`)，按 focus(bit1)->lock(bit2)->normal(bit0) 优先级调用 `ApplyVisual` (`0x62092C60`) 并置 bit4 (`0x10` 可点击)；`bEnable == 0` 时清 bit0 置 bit3 并通过 `0x62093050` 选择 `disabled(%sb%s)` 贴图，必要时清空全局焦点。 |
| `CGRatObj` 按钮包装族 | `0x62094EB0..0x62094F80` | `0x62094EB0`: 取 `numButtons` (`[[ecx+0x88]+0x10]`)；`0x62094EC0`: 跳 `0x62092A00` (`Enum`)；`0x62094ED0`: 调 `0x62092FA0` (`Enable`) 成功置 `[esi+8]|=0x2000` 返 0；`0x62094F10`: 调 `0x620930A0` (`Lock`) 成功置 `[esi+8]|=0x2000` 返 0；`0x62094F50`: 跳 `0x62092BC0` (`SetFocus`)；`0x62094F60`: 调 `0x62092AC0` (`SetExcl`)；`0x62094F80`: 返回 `(flags>>1)&1`。 |

---

## 2. 五大核心问题（Q1–Q5）机器码级实证解答

### Q1：`0x6208F1C0` 的完整语义、参数、返回值与错误码
- **真实语义**：`CGObj* __cdecl ValidateGObj(void* hObj)`（文件偏移 `0xF1C0`）——**带有 SEH 内存异常捕获的 `CGObj*` 句柄校验器**。
- **参数**：`[ebp+8]` = 调用方传入的 `void* hObj`（在 `Iks2DGrp.dll` 体系中，“对象句柄”就是堆上 `CGObj` 实例裸指针）。
- **机器码执行流**（`0x6208F1C0..0x6208F244`）：
  1. 若 `ecx == 0` 直接跳向 `0x6208F232` 返回 `0` (`NULL`)。
  2. 进入 `__try` 块（局部 SEH filter `0x6208F214` 判定 `ExceptionCode == 0xC0000005` `STATUS_ACCESS_VIOLATION` 返回 `1` 捕获野指针/已释放内存）。
  3. 执行 **`cmp ecx, dword ptr [ecx + 4]`**：每个已构造的 `CGObj` 在基类构造 `0x6208C770` 处将自身指针或由 `OpenGObj` 写入 `[obj + 4] == obj`（自指针魔数）。相等则 `eax = ecx`，不等则 `eax = 0`。
- **返回值与上层错误码**：`0x6208F1C0` 本身只返回有效 `CGObj*` 或 `NULL (0)`。外层导出根据自身签名转换错误码：
  - 返回 `0xF1FFFFFF` 的导出：`EnableRatButton`、`EnumRatButtonID`、`GetNumRatButton`、`LockRatButton`、`SetRatExclusiveMode`（失败包括 `ValidateGObj == NULL` 或 `GetType() != 0x2000`）。
  - 返回 `0` 的导出：`IsRatExclusive`、`SetFocusRat`（以及 `GetType` 等布尔/指针接口）。

---

### Q2：`call [vtable+0x24] == 0x2000` 的真实含义（与 `[obj+8]` bit `0x2000` 的本质区分）

在 `Iks2DGrp.dll` 中，虚函数槽 `[vtable + 0x24]` 是 **`CGObj::GetType()`（RTTI 类标识）**，与成员字段 `[obj + 8]` 的状态位完全不是同一维度的概念：

#### 全 7 个 `CGObj` 虚表实测（`+0x24 GetType` 与 `+0x1C PtCanClick`）

| 类名 | Vtable VA | `+0x24 GetType()` VA -> 返回常量 | `+0x1C PtCanClick()` VA | 对应资源/对象类型 |
|---|---:|---|---|---|
| `CGObj` (基类) | `0x6210C4CC` | `0x6209FAEB` (`_purecall`) | `0x62090260`（直接返回 `0`） | 抽象基类 |
| `CGTextObj` | `0x6210C594` | `0x620915E0` -> **`0x20`** | `0x62090260`（返回 `0`） | 文字对象 (`CreateTextObj`) |
| `CGTexObj` | `0x6210C760` | `0x62099750` -> **`0x200`** | `0x62098C70`（矩阵逆变+`PtInRect`+alpha掩码） | `.t32` / 静态纹理贴图 |
| `CGTbmObj` | `0x6210C890` | `0x6209BCC0` -> **`0x400`** | `0x6209B5E0`（TBM 区域+掩码测试） | `.tbm` 图像块 |
| `CGTanObj` | `0x6210C7F0` | `0x6209AD30` -> **`0x800`** | `0x6209A500`（转发给当前帧纹理） | `.tan` 帧动画 |
| `CGPrimeObj` | `0x6210C624` | `0x62091710` -> **`0x1000`** | `0x62090260`（返回 `0`） | 图元/纯色矩形 (`PRM`) |
| `CGRatObj` | `0x6210C6C0` | `0x620969C0` -> **`0x2000`** | `0x62096980`（**固定返回 `0`**，其子按钮在内部子 `CGMan` 中测试） | `.rat` 复合UI/按钮动画容器 |

#### 三种容易混淆的 `0x2000` 字段严格区分
1. **`[vtable + 0x24] == 0x2000`**：对象虚表 RTTI，专指 **`CGRatObj` 实例**。所有 `Rat` 系列导出用它拒绝非 `CGRatObj` 对象。
2. **`[CGObj + 8] & 0x2000`（`docs/80`, `docs/87` 脏/重绘/显示标志位）**：所有 `CGObj` 共有，表示对象属性/状态变更需要更新/重绘（如 `CGObj_flag_EC10` `0x6208EC10` 显示/隐藏置位、`CGRatObj::EnableButton` `0x62094EF0` / `LockButton` `0x62094F30` / `Update` `0x62094D80` 置位，并在 `Update` 结尾 `0x62094D99 and ah, 0xDF` 清除）。
3. **`[BtnEntry + 0x04] & 0x7000`（即 map 节点 `+0x14`，或 `FindBtn_ret + 0x08` 中的 `0x1000` / `0x2000` / `0x4000`）**：`CGRatBtnMgr::AddButton` (`0x62092746`) 将 `.rat` 按钮字段 `(arg2 & 0x7000) | 0x11` 存入 `BtnEntry + 0x04`：
   - `0x1000`: 鼠标悬停 (`SetMouseFocus` `0x62093AAF`) 时发 `0x484A(0, 0)`（触发 UI 音效 0）；
   - `0x2000`: 点击/回车提交 (`0x62093D15` / `0x62093465`) 时发 `0x484A(1, 1)`（触发 UI 音效 1）；
   - `0x4000`: 点击/回车提交 (`0x62093D2C` / `0x6209347C`) 时发 `0x484A(1, 0)`（触发 UI 音效 2）。

---

### Q3：`[0x62123174]` 全局标志与按钮每帧完整执行链（命中、四态贴图、焦点、独占、锁定、右键）

#### 3.1 `[0x62123174]`（`g_mouse_flags`）全部 28 处交叉引用实证

经全 `.text` 扫描，**仅有 3 个比特位（bit 1/2/3）被使用**，`docs/91` 猜测 bit1 为“queued mouse move”为误判：

| 比特位 | 掩码 | 真实语义 | 置位站点 | 清零站点 | 消费/阻断位置 |
|---|---|---|---|---|---|
| **bit 1** | `0x02` | **左键按下且持有 `SetCapture`** | `0x62093C87` (`OnLButtonDown_impl`) | `0x62093CB6` (`OnLButtonUp_impl`)<br>`0x62093D6D` (`OnRButtonDown_impl`)<br>`0x620924C1`/`0x620925EF` (销毁清零) | `0x62093CAE` (`OnLButtonUp` 必须为1才派发点击)<br>`0x62093D69` (`OnRButtonDown` 为1时释放捕获) |
| **bit 2** | `0x04` | **键盘 `MoveFocus` 100ms 平滑光标插值中** | `0x620939DC` (`MoveFocus` `0x620934C0` 结尾) | `0x620931F9` (`WarpUpdate` `0x62093140` 满 `0x64`=100ms)<br>`0x620934B3` (`CommitFocused` 回车立即停止)<br>`0x620924C1`/`0x620925EF` | `0x62093E29` (`OnMouseMove` 在 bit2\|bit3 != 0 时屏蔽鼠标悬停命中)<br>`0x6209314A` (`WarpUpdate` 驱动 `SetCursorPos`) |
| **bit 3** | `0x08` | **`CGRatObj` 过场/淡入期间全局按钮输入抑制** | `0x62094805` / `0x6209485D` (`CGRatObj::Play` `0x620947B0` 在启动且 `numBtn>0` 时置位) | `0x62094C19` / `0x62094D2B` (`CGRatObj::Update` 在淡入时间耗尽到达稳态时清零)<br>`0x620924C1`/`0x620925EF` | `0x62093E29` (`OnMouseMove`), `0x62093C5B` (`OnLButtonDown`), `0x62093CA1` (`OnLButtonUp`), `0x62093D61` (`OnRButtonDown`), `0x62093B8F` (`OnKeyDown`), `0x62093411` (`CommitFocused`), `0x620934D9` (`MoveFocus`) |

#### 3.2 每帧与输入全链路（`IksApp.dll` -> `GA_chs.exe` -> `Iks2DGrp.dll`）
1. **消息入口**：`IksApp.dll!?MsgProc@CAppFrame@@EAEJPAUHWND__@@IIJ@Z` (`0x620E1410`, `off=0x1410`) 分发 `WM_MOUSEMOVE (0x200)`、`WM_LBUTTONDOWN (0x201)`、`WM_LBUTTONUP (0x202)`、`WM_RBUTTONDOWN (0x204)`、`WM_RBUTTONUP (0x205)`、`WM_KEYDOWN (0x100)`，并将用户消息 `0x400..0x7FFF`（包括 `0x4845`、`0x4846`、`0x48AB`）转发到虚槽 `[esi+0x24]`。
2. **`GA_chs.exe!CApp` 转接**（虚表 `0x004D36C0`，校验 `[this+0x344] & 1` 与 `[this+0x314] != 0`）：
   - `CApp::OnLButtonDown` (`0x00404780`, 虚表槽 `0x004D3704`) -> 调用 `CGMan::OnLButtonDown` -> 调当前 `Scene` `[+0x40]`
   - `CApp::OnLButtonUp` (`0x004047D0`, 虚表槽 `0x004D3708`) -> 调用 `CGMan::OnLButtonUp` -> 调当前 `Scene` `[+0x44]`
   - `CApp::OnMouseMove` (`0x00404920`, 虚表槽 `0x004D371C`) -> 当 `[scene+8] != 9` 时调用 `CGMan::OnMouseMove` -> 调当前 `Scene` `[+0x58]`
   - `CApp::OnRButtonDown` (`0x004049C0`, 虚表槽 `0x004D3730`) -> 调用 `CGMan::OnRButtonDown` -> 调当前 `Scene` `[+0x60]`
   - `CApp::OnRButtonUp` (`0x00404A10`, 虚表槽 `0x004D3734`) -> 调当前 `Scene` `[+0x64]`（**不调用 `Iks2DGrp`**）
   - `CApp::OnKeyDown` (`0x004046C0`) -> 调用 `CGMan::OnKeyDown` -> 调当前 `Scene` `[+0x34]`
3. **真实命中测试与绘制顺序一致性**：
   - `CGMan::Render` (`0x6208DA00`) 从 RB-树 `begin()`（按 `CGMan_tree_cmp` `0x6208BC20`：先比较 `[node+0xC]` 优先级无符号升序，再比较 `[node+0x2C]` 有符号升序）用后继迭代绘制（先绘背景、后绘前景）。
   - `CGMan::PtCanClick` (`0x62088A00`) 从 `end()` 用 `operator--` (`0x6208BAB0`) **严格按绘制的逆序（从最上层到最下层）**测试每个可见对象：
     - 虚槽 `[vtable+0x1C]` (`CGTexObj` `0x62098C70` / `CGTbmObj` `0x6209B5E0` / `CGTanObj` `0x6209A500`) 检查 `[obj+8] & 0x1000`（必有，否则返 `0`）以及 `([obj+8] & 0x100) || !([obj+8] & 0x800)`（即 `bClickable == 0` 且 `bPassThrough(0x800) == 1` 时直接返 `0` 穿透）；非单位矩阵时做逆矩阵变换；调 `PtInRect`；若 `[obj+8] & 0x400` 则查 1-bit Alpha 掩码 `[obj+0xBC]`（透明像素返回 `0` 穿透）；若不透明且 `0x100` 为 0（`0x800` 为 0）返回 `1`（**遮挡下方所有对象并立即返回 `NULL`**）；可点击（`0x100` 置位）返回 `3`（返回 `[obj+4]`）。
4. **四态贴图切换机制（无“按下态”贴图）与 M3 实现边界条件**：
   - `CGRatObj::LoadButtons` (`0x62094460`) -> `CGRatBtnMgr::AddButton` (`0x62092710`) 以按钮基础资源名 `<stem><ext>`（例如 `foo.t32`）拆分为 4 个 `GObj`：
     - `+0x0C` **Normal 默认态**：`<stem><ext>`（`OpenGObj(..., 1)` 默认显示）
     - `+0x10` **Focus 悬停态**：`"%sf%s"` (`0x6211B3CC` via `0x6210C6B8`，`OpenGObj(..., 0)` 默认隐藏)
     - `+0x14` **Lock 锁定/选中态**：`"%sl%s"` (`0x6211B3D4` via `0x6210C6B4`，`OpenGObj(..., 0)`)
     - `+0x18` **Block 禁用态**：`"%sb%s"` (`0x6211B3C4` via `0x6210C6BC`，`OpenGObj(..., 0)`)
   - **重要结论**：`Iks2DGrp.dll` 中**没有独立“按下（Pressed）”贴图**；`OnLButtonDown` 不切换贴图。
   - **M3 边界条件 1（拖拽期间悬停跟随）**：`OnMouseMove` (`0x62093E27`) 仅屏蔽 `[0x62123174] & 0x0C`（`bit2 | bit3`），**不屏蔽 `bit1`**（左键 `SetCapture` 中）。因此左键按下后移动鼠标仍会实时重算命中并更新 `g_focus_btn_id`（移出按钮会调用 `ClearFocus` 将 `0x6211B3B8` 置 `-1` 从而释放时不触发，移回原按钮则重新聚焦并可在释放时触发）。
   - **M3 边界条件 2（禁用与提交依赖关系）**：`OnLButtonUp` (`0x62093CA0`) **不会**在松开时再次检查 `[BtnEntry + 0x04] & 0x10`（`clickable` 位），完全依赖 `EnableButton(0)` (`0x62092FA0`) / `PickDisabled` (`0x62093050`) 在禁用时清除 `0x10` 与 `0x02` 并清理 `g_focus_btn_id` / `g_focus_rat`。
   - `ApplyVisual` (`0x62092C60`) 切换贴图时会将旧当前显示贴图的可见性、透明度(`[+0x78]`)与矩阵(`[+0x6C]`)同步复制到新贴图并调整位置，保证四态无缝替换。
   - **优先级**：`Block (bit3)` / `Focus (bit1)` / `Lock (bit2)` / `Normal (bit0)`。当 `EnableRatButton(0)` 时 `PickDisabled` (`0x62093050`) 使用 `%sb%s`，若缺 `%sb%s` 则在有 `Lock` 时回退 `%sl%s` 否则回退 Normal；`LockRatButton(1)` 置 bit2 并切换 `%sl%s`（前提是有 `%sl%s`），若当前正悬停 (`bit1`) 则保持 `%sf%s` 直到失去焦点后才显现 `%sl%s`。
5. **独占模式 (`Exclusive`) 与右键对比**：
   - `SetRatExclusiveMode(1)` 置 `CGRatBtnMgr` bit1 (`0x02`)，注册激活 (`0x62092D50`) 时入独占链表 `0x62123180` 头部并清空全局焦点。只要独占链表非空，`OnMouseMove` / `OnKeyDown` / `OnLButtonUp` **只认独占链表首节点 (`front()`)**，完全屏蔽所有普通 RAT (`0x62123184`)。
   - `OnRButtonDown` 在 `Iks2DGrp` 中仅取消拖拽中的左键捕获；而在 `GA_chs.exe` ADV 场景中，右键菜单/隐藏 UI 是在 `CApp::OnRButtonUp` (`0x404A10`) -> `ADV_vslot64` (`0x42BAA0`) -> `ADV_OnRButtonUp` (`0x423E30`) 触发：状态 `5..8` 时调用 `0x42B010` 切换 `[ecx+0xF148]` 隐藏/显示对话框 UI（或调 `0x426540`），状态 `0x10` 时调用 `0x425DA0`。

---

### Q4：`buttonID` 编号空间与路由规则（`.rat` 按钮 vs ADV `Adv.tbl` `.t32` 按钮）

#### 4.1 `Iks2DGrp.dll` 侧存储与枚举方式
- **并非全局唯一编号表**：每个 `CGRatObj` 各自持有独立的 `CGRatBtnMgr`（`[obj+0x88]`），其内部 `std::map<int, BtnEntry>`（`[btn_mgr+4]`）按 `buttonID` 存储按钮。
- 活动按钮还会注册到 3 个全局容器：独占链表 `0x62123180`、普通链表 `0x62123184`、以及按所有普通 RAT 的 `(buttonID, btn_mgr*)` 聚集的 `multiset` `0x62123188`（用于跨 RAT 键盘 `Tab`/方向键在普通 RAT 间移动焦点）。
- 派发 `0x48AB` 时，`wParam = buttonID`，`lParam = [btn_mgr + 0x18]` = 所属 `CGRatObj*`（由 `0x620940D3` -> `0x62092680` 绑定为 `[CGRatObj + 4]`）。

#### 4.2 `GA_chs.exe` 全 `0x48AB` / `0x484A` 路由实证表

1. **`0x484A` 在 `GA_chs.exe!CApp::OnUserMsg` (`0x00404A50`, `off=0x4A50`) 中被直接消费（UI 音效触发）**：
   - `0x00404A58` 通过 `sub eax, 0x4849`（先用 `je 0x404AF7` 处理 `0x4849`）接 `0x00404A66 dec eax; je 0x404AC6` 分发 `0x484A`（因此在二进制内不会出现字面量 `0x484A`）。
   - `0x404AC6` 逻辑：`wParam == 0` 时调用 `0x4055B0(0)`（悬停音效 0）；`wParam != 0` 时按 `lParam` 映射：`lParam != 0` (`neg/sbb + 2`) -> `0x4055B0(1)`（对应 `BtnEntry+0x04 & 0x2000`），`lParam == 0` -> `0x4055B0(2)`（对应 `BtnEntry+0x04 & 0x4000`）。`0x4055B0` 检查 `[[this+0x308]+0x28] == 0` 后，在 `[this+0x338]` 上调用 `0x403840` 按索引播放 UI 音效，**不转发给 `Scene`**；而 `0x48AB`（`0x4845 + 0x66`）则走 `0x404ABD` 转发给当前 `Scene` 虚槽 `[+0x68]`。
2. **关于 `.rat` 文件名与 `buttonID` 绑定**：`GA_chs.exe` 中不存在 `ptscr` / `pqscr` / `pfscr` / `Adv.tbl` 明文字符串（仅发现 `dat\ga_base.tbl` / `02d.tbl` / `1d.tbl`），资源名通过 `IksBase.dll!CIdxRead::GetStrFromIdx` 从 `dat\ga_base.tbl` 索引读取；因此**在机器码单独层面上，`ptscr00.rat` 等文件名与场景类的绑定属于 `未确认`（需 M2 联合解析 `.tbl` 与 `.rat`）**，各场景类内部分发的 `buttonID` 范围实测如下：

| 场景消息处理函数 | 所在虚表地址 | 分发消息 | `buttonID` 范围与路由行为（实测机器码） |
|---|---|---|---|
| `Scene_41B060` | `0x004D4384` | `0x48AB`, `0x4845`, `0x4853`, `0x5849` | **`1..5`**（跳表 `0x41B1D0`）：`1/2/4` -> `0x41ACE0` + 状态标志 `0x10020000`；`3` -> 置 `0x80000` + `0x41ACE0`；`5` -> `0x41AB70(0)` + `0x41AD20(5)` |
| `Scene_412D60` | `0x004D3EEC` | `0x48AB`, `0x4845` | **`91..95`** (`0x5B..0x5F`)：`91..94` (`0x5B..0x5E`) 置 `[esi+0x10] |= 0x1000000` 并 `SetEffect(..., 2)`；`95` (`0x5F`) 直接 `SetEffect(..., 2)` 退出 |
| `Scene_40E420` | `0x004D3C9C` | `0x48AB`, `0x4845` | **`104..108`** (`0x68..0x6C`, 跳表 `0x40E504`)：分别调用 `0x40B210` 跳转状态 (`12/13/14/4/5`) 或 `Show(0)` |
| `Scene_40DE20` | `0x004D3BFC` | `0x48AB`, `0x4845` | 检查 `lParam == [esi+0x1C]` (`hRatObj`)；`buttonID == 110 (0x6E)` 在场景阶段 `1/4` 执行特殊动作并 `SetEffect(..., 2)` |
| `Scene_414170` / `0x414260` | `0x004D4040` | `0x48AB`, `0x4845` | `0x414170` 处理 `buttonID == 170 (0xAA)` 关闭全组效果；`0x414260` 在子回调收到 `0x1B` 时内部 `PostMessageA(hwnd, 0x48AB, 0xAA, 0)` |
| `Scene_4096F0` | （由子场景调用） | `0x48AB`, `0x4845` | **`180..194`** (`0xB4..0xC2`, 跳表 `0x4097E4` + 字节表 `0x4097F8`)：`180..185` -> `0x4081A0`；`186..191` -> `0x4087B0`；`192/193` 上/下翻页；`194` -> `0x4096A0` |
| `Scene_40A250` | （父场景转发） | `0x48AB`, `0x4741`, `0x7400` | **`195..199`** (`0xC3..0xC7`, 跳表 `0x40A2D4`)：分别调用 `0x40A4A0` / `0x40A0A0` / `0x40A6C0` / `0x40A5B0` / `0x40A7C0` |
| `Scene_40B380` | （父场景转发） | `0x48AB`, `0x4845`, `0x7400` | **`200` (`0xC8`)**：执行确认/返回并更新 `[0x4EBE00]` |
| `Scene_416030` -> `0x415F70` | `0x004D4130` | `0x48AB`, `0x4845` | **`210..242`** (`0xD2..0xF2`, 含 `218`、`222`, 跳表 `0x415FF0` + 字节表 `0x416000`)：`210..220`（含 `218`）-> `0x415FD4` (设置选中项 `0..10` 并调 `0x40B210(4,3,2)`)；`222` & `242` -> `0x415F8F` -> `0x415EC0`；`230..240` -> `0x415F98` (索引 `id-230` 查找数组调 `0x40B210(4,3,edx)`) |
| `Scene_419E20` | `0x004D42B4` | `0x48AB`, `0x4845` | **`350` (`0x15E`)**：调用 `SetEffect(..., 2)` 并循环关闭多组子项 (`0x419CC0`) |
| `Scene_40E8E0` | `0x004D3D3C` | `0x48AB`, `0x4845` | **`360` (`0x168`)**：设置 `[esi+0x14] |= 1` 并 `SetEffect(..., 2)` |
| `Scene_40D290` -> `0x40D310` | `0x004D3B58` | `0x48AB`, `0x4845` | **`10..43`**（含 `18..35`, 跳表 `0x40D3F0` + 字节表 `0x40D41C`）：`10..12`->`0x40D4F0`; `13..15`->`0x40D510`; `16..17`->`0x40D530`; `18..19`->`0x40D550`; `20..22`->`0x40D5E0`; `23`->nop; `24..29`->`0x40D600`; `30..35`->`0x40D690`; `36..41`->`0x40D710`; `42`->`[esi+0x18]|=1`; `43`->停音/淡出+`SetEffect(2)` |
| `Scene_40C590`, `0x410A90` | `0x004D3984`, `0x004D3E40` | 仅 `0x4845` (或 `0x4741`) | 无 `.rat` `0x48AB` 路由 |

#### 4.3 ADV 界面 `Adv.tbl` `.t32` 按钮（A/B/C 组）与 `CGMan` `.rat` 按钮的架构对比
`GA_chs.exe` 在 ADV 对话框界面 **完全绕开 `CGRatObj` / `CGRatBtnMgr` / `0x48AB` 机制**，自建了一套 `.t32` 按钮组系统：
- **加载器 (`0x0042C340`..`0x0042CE9B`)**：通过 `CIdxRead` 打开索引文件与 section，读取条数并按索引 `0x64+i` 等从表中拼装路径、调用 `LoadToCMem` / 创建各 `.t32` `CGObj` 句柄，分别存入按钮对象数组（每项大小 `0x548`；基础 `.t32` 句柄分别保存在 `[btn+4]`、`[btn+8]`、`[btn+0xC]`、`[btn+0x10]`）。
- **每帧命中测试 (`0x0042D1F0` -> `0x0042BE30`, `0x0042C050`, `0x0042C0A0`, `0x0042C150`)**：
  1. 自行调用 `CGMan::PtCanClick(pt)`（`0x0042D244`）获取最上层被命中 `CGObj*`。
  2. 遍历 `ADV_BtnGrp` 实例（`0x0042C050`）：比对返回的 `CGObj*` 是否等于 `[btn+4]` 或 `[btn+8]`（而 `[btn+0xC]` 为非激活/隐藏态，若命中 `[btn+0x10]` 则只阻止背景点击不触发按钮），决定悬停标志 `[btn+0x2C]`。
  3. 当按下/点击发生时，由 `0x0042C0A0` 更新 `[btn+0x28]` 触发状态（或 `[btn+0x30]` 开关态），并调用 `0x0042D1E0` / `0x0042BE30` 直接通过 `CGMan::Show(obj, 1/0)` 手动显隐 `[btn+4]`/`[btn+8]`/`[btn+0xC]`/`[btn+0x10]`，同时用 `GetRect` 计算提示气泡位置，**不注册 `CGRatBtnMgr`，也不通过 `PostMessageA(0x48AB)` 路由**。

---

## 3. 可复用数据偏移速查表（`Iks2DGrp.dll`）

- 全局变量：
  - `0x6211B3B8`：`g_focus_btn_id`（当前焦点按钮 ID，无焦点为 `-1`）
  - `0x6211B3BC`：`g_rat_init_refcount`（`CGRatBtnMgr` 全局初始化引用计数，`-1` 表示未初始化）
  - `0x6211B3C0`：`g_enum_cursor_id`（`EnumRatButtonID` 全局枚举游标）
  - `0x62123174`：`g_mouse_flags`（bit1=`0x02` 左键捕获中，bit2=`0x04` 100ms 光标插值中，bit3=`0x08` 淡入抑制）
  - `0x62123178`：`g_focus_rat`（当前焦点所属 `CGRatBtnMgr*`）
  - `0x6212317C`：`g_warp_elapsed_ms`（光标平滑移动累计毫秒，上限 `0x64`=100ms）
  - `0x62123180` / `0x62123184` / `0x62123188`：独占 RAT 链表 / 普通 RAT 链表 / 全局 `(buttonID, mgr*)` `multiset`
  - `0x6212318C`：`g_hwnd`（接收 `0x48AB` / `0x484A` 的目标窗口句柄）
- `CGRatBtnMgr` 关键偏移：`+0x00` 标志（`bit0` 激活、`bit1` 独占），`+0x04` `std::map<int, BtnEntry>`，`+0x10` `btn_count`，`+0x14` 子 `CGMan*`，`+0x18` 父 `CGRatObj*` 句柄（即 `0x48AB` 的 `lParam`）。
- `BtnEntry`（从 map 节点 `+0x10` 起，即 `EnableBtn`/`ApplyVisual` 内 `esi`；其中 `FindBtn` 返回 `node + 0x0C`）：`+0x00` `buttonID`，`+0x04` 按钮状态+行为位（`0x01` normal / `0x02` focus / `0x04` lock / `0x08` block / `0x10` clickable / `0x1000..0x4000` 通知位），`+0x08` `CGObj** curr_gobj_slot`（指向 `CGRatObj` 子元素槽位），`+0x0C` Normal GObj*，`+0x10` Focus (`%sf%s`) GObj*，`+0x14` Lock (`%sl%s`) GObj*，`+0x18` Block (`%sb%s`) GObj*。
