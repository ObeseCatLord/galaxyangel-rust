# 76 · `CGMan::OnKeyDown` 并行输入链路排查

> ## ⚠ 本文已被 `docs/80` 修正（2026-12-05）
>
> 下面**原文保留不动**，错误处按本节标注阅读。**后来人请勿照抄被修正的数值。**
>
> | # | 位置 | 原文（错） | 正确值（`docs/80` §3.1） |
> |---:|---|---|---|
> | 1 | §6.1 第 3 条 / §6.2 / §9 #3 | `EnableRatButton` **全 exe 4 处调用** | **6 处**。漏了 `0x40D1A3`、`0x412B19`。PE 导入表实测：`0x40b2c9 0x40d1a3 0x40d593 0x40d8ab 0x412b19 0x4151e5` |
> | 2 | §6.2 列表第 2 行 | `0x40D593` 那处「`0x40D58B`-`0x40D59E` 连续两次，参数 `0x13` / `0x12`」暗示同一 API | 是**两个不同 API**：`0x40D593` = `EnableRatButton(cgman,rat,19,0)`；`0x40D5A4` = **`LockRatButton(cgman,rat,18,1)`**（IAT `0x4D309C` = `?LockRatButton@CGMan@@QAEJPAXJH@Z`） |
> | 3 | §6.2 列表 | 4 个地址 | 6 个，见上 |
> | 4 | §9 #3（open 项） | 「4 个 callsite 归属哪个界面」 | **已关闭**。6 处全在 `config`(设置,3 处) / `menu`(暂停菜单,1) / `load`(存读档,1) / 批量设置工具(1)，**一处都不在 ADV 正文**。详见 `docs/80` §3.2–§3.3 |
>
> **对本文结论的影响**：
> - §6.1 第 4 条「【推断】ADV 正文不创建 rat button」—— `docs/80` §3.3 已把它**从推断升级为确证**
>   （ADV 代码区内 `EnableRatButton` 调用数 = 0）。
> - §6.2 的担心**方向仍然成立，但对象错了**：不是 ADV 缺键盘导航，
>   而是 `config` / `menu` / `load` 这三个界面缺。
>
> 本文 §9 #4（`0x484A` 语义）**仍未解决**，`docs/80` §7.3 接续追踪。

> 任务来源：`docs/74` §11 #3 自己列出的「最大潜在盲点」——
> `Iks2DGrp.dll!CGMan::OnKeyDown (0x6208AE30)` 到底做什么，是不是一条
> 与 ADV 语义层（`0x423D10`/`0x4239D0`）**并行且会叠加**的输入链路。
>
> 结论分三档标注：**【已确证】**（有机器码）/ **【推断】**（有依据但无直接证据）/ **【未确认】**。

---

## 0. 一句话结论

> **它确实被调用，而且就挂在 `WM_KEYDOWN` 上、在 ADV 分派器之前执行 —— 但它只吃 4 个键
> （Tab / Enter / ←↑ / →↓），并且被运行时门控挡着。
> 它和我们的 ADV 语义在 Tab、Enter、方向键上有重叠，但**没有** Space / Esc / PageUp / PageDown / A。
> 也就是说：`docs/74` §11 #3 担心的「CGMan 也吃空格」——**已被证伪**。**
>
> **它的语义是「控件焦点管理」（rat button 的 Tab/方向键导航 + Enter 激活），
> 与 ADV 的「选项列表」是两套独立机制。**
> 我们现在缺这一层的实际影响**大概率很小，但未经动态验证**（见 §6.1 的诚实说明）。

**分项结论：**

| 问题 | 结论 | 档位 |
|---|---|---|
| 1. 它是不是真的被调用？ | **是**。`WM_KEYDOWN` → `0x4046C0` → `0x4046E2 call [0x4D30F8]` | **已确证** |
| 2. 它吃哪些键？ | **只有 Tab(0x09) / Enter(0x0D) / ←↑(0x25,0x26) / →↓(0x27,0x28)** | **已确证** |
| 3. 语义是什么？ | **控件焦点切换（Tab、方向键）+ 控件激活（Enter）**，对象是 `CGMan` 的 rat button 列表 | **已确证**（行为）/ **推断**（「焦点」这个词） |
| 4. 我们缺了它会怎样？ | **大概率无感** —— 有门控 + 只在有 rat button 时生效；但**没有动态验证**，所以「无感」只是推断 | **推断**（未验证） |
| 5. 和 ADV 层重叠吗？ | **Tab / Enter / 方向键重叠**；Space/Esc/A/PageUp/PageDown **不重叠** | **已确证** |
| 6. KEYUP 那边呢？ | **KEYUP 路径完全不调 CGMan** —— `0x404710` 里没有任何 IAT 调用 | **已确证** |

---

## 1. 调用链（从 `WM_KEYDOWN` 到 `CGMan`）

### 1.1 完整链路图

```
WM_KEYDOWN (0x100)
  └─ IksApp.dll!CD3DFrame::MsgProc @0x620E4DA8
       └─ call [eax+0x2C]                       ; 应用帧 vtable +0x2C
            └─ GA_chs.exe!0x4046C0              ; ★ 应用帧 WM_KEYDOWN 处理
                 ├─ 门控①: test byte [ebx+0x344], 1
                 ├─ 门控②: mov eax,[ebx+0x314] / test eax,eax
                 │
                 ├─ call [0x4D30F8]  ← ★ Iks2DGrp!CGMan::OnKeyDown  【并行层】
                 │    └─ 0x6208AE30  (临界区包装, EnterCriticalSection)
                 │         └─ 0x620956D0
                 │              └─ 0x62093B80  (真正逻辑 + VK 跳转表)
                 │
                 └─ call [edx+0x34]  ← ADV 层 = 0x423D10  (只处理 PageUp/PageDown)
```

`0x4046C0` 全文（22 条指令，无遗漏）：

```asm
004046C0  53                    push ebx
004046C1  8B D9                 mov  ebx, ecx
004046C3  F6 83 44 03 00 00 01  test byte ptr [ebx+0x344], 1   ; ★ 门控①
004046CA  74 33                 je   0x4046FF                  ;   不满足 → 整个 handler 直接返回
004046CC  8B 83 14 03 00 00     mov  eax, [ebx+0x314]
004046D2  85 C0                 test eax, eax                ; ★ 门控②
004046D4  74 29                 je   0x4046FF                  ;   为 0 → 直接返回
004046D6  56                    push esi
004046D7  8B 74 24 10           mov  esi, [esp+0x10]         ; lParam
004046DB  57                    push edi
004046DC  8B 7C 24 10           mov  edi, [esp+0x10]         ; wParam (VK)
004046E0  56                    push esi
004046E1  57                    push edi
004046E2  FF 15 F8 30 4D 00     call [0x4D30F8]              ; ★ CGMan::OnKeyDown(VK, lParam)
004046E8  8B 83 10 03 00 00     mov  eax, [ebx+0x310]        ; ← ADV 层对象
004046EE  83 C4 08              add  esp, 8
004046F1  8B 08                 mov  ecx, [eax]
004046F3  56                    push esi
004046F4  57                    push edi
004046F5  8B 49 18              mov  ecx, [ecx+0x18]
004046F8  8B 11                 mov  edx, [ecx]
004046FA  FF 52 34              call [edx+0x34]              ; ★ ADV KEYDOWN = 0x423D10
004046FD  5F 5E 5B              pop edi / pop esi / pop ebx
00404700  C2 08 00              ret  8
```

**【已确证】要点：**
1. `CGMan::OnKeyDown` 在 ADV 分派器**之前**被调用（`0x4046E2` 早于 `0x4046FA`）。
2. 两者**受同一对门控管辖** —— 门控不满足时，`CGMan` 和 ADV **都不执行**。
3. **`wParam` 原样传入**：`edi = wParam`（VK），`esi = lParam`。

### 1.2 IAT 解析（`pefile` 直读，非转述）

```
0x004D30F8  Iks2DGrp.dll!?OnKeyDown@CGMan@@SAXHJ@Z
0x004D30FC  Iks2DGrp.dll!?OnLButtonDown@CGMan@@SAXIUtagPOINT@@@Z
0x004D30E4  Iks2DGrp.dll!?OnLButtonUp@CGMan@@SAXIUtagPOINT@@@Z
0x004D30E8  Iks2DGrp.dll!?OnMouseMove@CGMan@@SAXIUtagPOINT@@@Z
```

`OnKeyDown@CGMan@@SAXHJ@Z` 的修饰名解码：
- `SA` = `static`（**不是** thiscall，没有 `this`）
- `X` = `void` 返回
- `H` = `int`（VK），`J` = `long`（lParam）

⇒ **静态函数，签名 `void CGMan::OnKeyDown(int vk, long lParam)`**，与 `docs/74` §2.3 的观察一致。

### 1.3 全 exe 只有一个调用点

`skipdata=True` 全扫（266 597 条指令），`call [0x4D30F8]` **命中 1 处**：`0x4046E2`。

⇒ **没有第二处调用**，不存在「某条冷门路径偷偷调它」。（【已确证】）

---

## 2. `0x6208AE30` 本体：只是一个加锁包装

```asm
6208AE30  6A FF                  push -1                      ; SEH
6208AE32  68 58 AC 10 62         push 0x6210AC58
6208AE37  64 A1 00 00 00 00      mov  eax, fs:[0]
6208AE3D  50                     push eax
6208AE3E  64 89 25 00 00 00 00   mov  fs:[0], esp
6208AE45  51                     push ecx
6208AE46  68 C8 30 12 62         push 0x621230C8              ; 临界区对象
6208AE4B  C7 44 24 04 C8 30 12 62  mov [esp+4], 0x621230C8
6208AE53  FF 15 98 C0 10 62      call [0x6210C098]            ; EnterCriticalSection
6208AE59  8B 44 24 18            mov eax, [esp+0x18]          ; lParam
6208AE5D  8B 4C 24 14            mov ecx, [esp+0x14]          ; VK
6208AE61  50                     push eax
6208AE62  51                     push ecx
6208AE63  C7 44 24 14 00 00 00 00  mov [esp+0x14], 0
6208AE6B  E8 60 A8 00 00         call 0x620956D0              ; ★ 转调
6208AE70  83 C4 08               add esp, 8
6208AE73  68 C8 30 12 62         push 0x621230C8
6208AE78  FF 15 9C C0 10 62      call [0x6210C09C]            ; LeaveCriticalSection
6208AE7E  8B 4C 24 04            mov ecx, [esp+4]
6208AE82  64 89 0D 00 00 00 00   mov fs:[0], ecx
6208AE89  83 C4 10               add esp, 0x10
6208AE8C  C3                     ret
```

IAT 解析：
```
0x6210C098 = KERNEL32.dll!EnterCriticalSection
0x6210C09C = KERNEL32.dll!LeaveCriticalSection
```

⇒ **`0x6208AE30` 纯粹是 `EnterCriticalSection / LeaveCriticalSection` 包一层，
把 `(VK, lParam)` 原样转给 `0x620956D0` → `0x62093B80`。它本身不含任何 VK 判断。**（【已确证】）

这很重要：**如果我只看 `0x6208AE30` 就下结论「它什么都不做」，那是第 9 类事故的变体**
（只看包装层）。真正的逻辑在 `0x62093B80`。

---

## 3. ★ 真正的 VK 分派：`0x62093B80`

```asm
62093B80  83 3D BC B3 11 62 FF   cmp dword [0x6211B3BC], -1     ; ★ 门控 A：图形系统未初始化
62093B87  0F 84 80 00 00 00      je  0x62093C0D               ;    → 直接 ret
62093B8D  F6 05 74 31 12 62 08   test byte [0x62123174], 8      ; ★ 门控 B：某个禁用位
62093B94  75 77                  jne 0x62093C0D                ;    → 直接 ret
62093B96  A1 80 31 12 62         mov eax, [0x62123180]
62093B9B  8B 48 08               mov ecx, [eax+8]              ; ★ 门控 C：焦点链表非空？
62093B9E  85 C9                  test ecx, ecx
62093BA0  75 0D                  jne 0x62093BAF
62093BA2  8B 0D 84 31 12 62      mov ecx, [0x62123184]
62093BA8  8B 41 08               mov eax, [ecx+8]
62093BAB  85 C0                  test eax, eax
62093BAD  74 5E                  je  0x62093C0D                ;   两个链表都空 → 直接 ret
62093BAF  8B 54 24 04            mov edx, [esp+4]              ; ★ edx = VK
62093BB3  8D 42 F7               lea eax, [edx-9]              ; ★ VK - 9
62093BB6  83 F8 1F               cmp eax, 0x1F                 ;   VK ∈ [9, 40]
62093BB9  77 52                  ja  0x62093C0D                ;   越界 → 直接 ret
62093BBB  33 C9                  xor ecx, ecx
62093BBD  8A 88 24 3C 09 62      mov cl, [eax+0x62093C24]      ; 索引表
62093BC3  FF 24 8D 10 3C 09 62   jmp [ecx*4+0x62093C10]        ; ★ 跳转表
```

### 3.1 表解码（**已确证**）

```
索引表 @0x62093C24 (32 字节):
  00 04 04 04 01 04 04 04 04 04 04 04 04 04 04 04
  04 04 04 04 04 04 04 04 04 04 04 04 02 02 03 03

跳转表 @0x62093C10 (5 个有效项; [5] 是索引表数据的溢读, 不可达):
  [0]=0x62093BEF  [1]=0x62093BCA  [2]=0x62093BCF
  [3]=0x62093BDF  [4]=0x62093C0D
```

> 索引表里出现的最大索引是 **4**，所以 `[5]`（读到 `0x04040400`，明显是数据不是代码）
> **永远不会被跳转到**，无需担心。

逐 VK 展开（`i = VK - 9`）：

| VK | 键 | 索引 | 目标 | 行为 |
|---|---|---|---|---|
| `0x09` | **Tab** | 0 | `0x62093BEF` | `GetKeyState(0x10)` 判 Shift → 焦点上/下移 |
| `0x0D` | **Enter** | 1 | `0x62093BCA` | `jmp 0x62093400` → 激活当前焦点控件 |
| `0x25` | ← | 2 | `0x62093BCF` | `call 0x620934C0(0, lParam)` → 焦点左/上移 |
| `0x26` | ↑ | 2 | `0x62093BCF` | 同上 |
| `0x27` | → | 3 | `0x62093BDF` | `call 0x620934C0(1, lParam)` → 焦点右/下移 |
| `0x28` | ↓ | 3 | `0x62093BDF` | 同上 |
| **`0x10` Shift** | — | 4 | `0x62093C0D` | **无动作（ret）** |
| **`0x1B` Esc** | — | 4 | `0x62093C0D` | **无动作（ret）** |
| **`0x20` Space** | — | 4 | `0x62093C0D` | **无动作（ret）** |
| **`0x21` PageUp** | — | 4 | `0x62093C0D` | **无动作（ret）** |
| **`0x22` PageDown** | — | 4 | `0x62093C0D` | **无动作（ret）** |
| `0x11` Ctrl | — | 4 | `0x62093C0D` | 无动作 |
| 其它（VK<9 或 >40） | — | — | `0x62093C0D` | **无动作** |

> **`0x41`（'A'）不在 `[9, 40]` 区间内**（0x41 = 65 > 40）⇒
> 直接走 `ja 0x62093C0D` 返回。**CGMan 不处理 A 键。**（【已确证】）

### 3.2 三个分支体

**Tab（`0x62093BEF`）** —— `GetKeyState(VK_SHIFT)` 判方向：

```asm
62093BEF  8B 4C 24 08            mov ecx, [esp+8]              ; lParam
62093BF3  51                     push ecx
62093BF4  6A 10                  push 0x10                     ; ★ VK_SHIFT
62093BF6  FF 15 84 C2 10 62      call [0x6210C284]             ; GetKeyState(0x10)
62093BFC  F7 D0                  not eax
62093BFE  C1 E8 0F               shr eax, 0xF                  ; 取符号位取反 → Shift 是否按下
62093C01  83 E0 01               and eax, 1                    ; → 0 或 1
62093C04  50                     push eax
62093C05  E8 B6 F8 FF FF         call 0x620934C0               ; 焦点移动(方向)
```
```
0x6210C284 = USER32.dll!GetKeyState
```

> **注意用 `GetKeyState` 而不是 `GetAsyncKeyState`** —— 前者取的是**线程消息队列同步的**
> 键状态，与当前处理的 `WM_KEYDOWN` 处于同一消息序列，语义更严谨。
> （ADV 层 `0x423A95` 用的是 `GetAsyncKeyState`，两者行为在快速连按时可能微差 —— 【推断】）

**Enter（`0x62093BCA`）**：

```asm
62093BCA  E9 31 F8 FF FF         jmp 0x62093400                ; 激活
```

`0x62093400` 的骨架（激活当前焦点控件）：

```asm
62093400  A1 BC B3 11 62         mov eax, [0x6211B3BC]
62093405  56                     push esi
62093406  83 F8 FF               cmp eax, -1                   ; 门控：图形系统
62093409  0F 84 AB 00 00 00      je  0x620934BA
6209340F  F6 05 74 31 12 62 08   test byte [0x62123174], 8     ; 门控：禁用位
62093416  0F 85 9E 00 00 00      jne 0x620934BA
6209341C  8B 0D 78 31 12 62      mov ecx, [0x62123178]
62093422  85 C9                  test ecx, ecx                 ; 门控：当前控件非空
62093424  0F 84 90 00 00 00      je  0x620934BA
6209342A  8B 15 B8 B3 11 62      mov edx, [0x6211B3B8]
62093430  83 FA FF               cmp edx, -1
62093433  0F 84 81 00 00 00      je  0x620934BA
...
6209344F  52                     push edx
62093450  E8 6B F2 FF FF         call 0x620926C0                ; 按 id 找控件
62093455  8B F0                  mov esi, eax
62093457  85 F6                  test esi, esi
62093459  74 5F                  je  0x620934BA
6209345B  8B 46 08               mov eax, [esi+8]
6209345E  57                     push edi
6209345F  8B 3D 48 C2 10 62      mov edi, [0x6210C248]          ; ★ PostMessageA
62093465  F6 C4 20               test ah, 0x20                  ;   控件样式位
62093468  74 12                  je  0x6209347C
6209346A  8B 0D 8C 31 12 62      mov ecx, [0x6212318C]
62093470  6A 01                  push 1
62093472  6A 01                  push 1
62093474  68 4A 48 00 00         push 0x484A                    ; ★ WM_USER+0x84A?
62093479  51                     push ecx
6209347A  EB 15                  jmp 0x62093491
```
```
0x6210C248 = USER32.dll!PostMessageA
```

⇒ **Enter 的行为是「向当前焦点控件投递一条窗口消息（`0x484A`）」，不是直接调函数。**
`0x484A` 是 `WM_USER (0x400) + 0x44A` 附近的自定义消息号 —— 正是「按钮被点击」这类通知。
（【已确证】投递行为；【推断】`0x484A` 的具体语义名）

**方向键（`0x62093BCF` / `0x62093BDF`）**：

```asm
62093BCF  8B 54 24 08            mov edx, [esp+8]              ; lParam
62093BD3  52                     push edx
62093BD4  6A 00                  push 0                         ; ★ 方向 = 0 (上/左)
62093BD6  E8 E5 F8 FF FF         call 0x620934C0
62093BDB  83 C4 08               add esp, 8
62093BDE  C3                     ret

62093BDF  8B 44 24 08            mov eax, [esp+8]
62093BE3  50                     push eax
62093BE4  6A 01                  push 1                         ; ★ 方向 = 1 (下/右)
62093BE6  E8 D5 F8 FF FF         call 0x620934C0
62093BEB  83 C4 08               add esp, 8
62093BEE  C3                     ret
```

`0x620934C0` 的头部（焦点环形链表遍历）：

```asm
620934C0  A1 BC B3 11 62         mov eax, [0x6211B3BC]
620934C5  83 EC 30               sub esp, 0x30
620934C8  83 CA FF               or  edx, -1
620934CE  3B C2                  cmp eax, edx
620934D1  0F 84 20 05 00 00      je  0x620939F7
620934D7  F6 05 74 31 12 62 08   test byte [0x62123174], 8
620934DE  0F 85 13 05 00 00      jne 0x620939F7
620934E4  A1 80 31 12 62         mov eax, [0x62123180]
620934E9  8B 48 08               mov ecx, [eax+8]              ; 当前焦点
620934EC  85 C9                  test ecx, ecx
620934EE  0F 84 A0 01 00 00      je  0x62093694
620934F4  8B 40 04               mov eax, [eax+4]
620934F7  8B 08                  mov ecx, [eax]
620934F9  8B 79 08               mov edi, [ecx+8]
...
62093517  8D 4F 04               lea ecx, [edi+4]
6209351A  E8 D1 29 00 00         call 0x62095EF0               ; 取下一个候选
...
62093533  83 C0 0C               add eax, 0xC
62093536  8D 4C 24 20            lea ecx, [esp+0x20]
6209353A  50                     push eax
6209353B  E8 C0 04 00 00         call 0x62093A00               ; 命中测试
62093540  84 C0                  test al, al
62093542  75 13                  jne 0x62093557                ; 命中 → 停止
```

⇒ **这是「在控件环形链表里按方向找下一个可聚焦控件」的标准实现。**
依据：链表遍历（`[eax+4]` / `[eax+8]` 双向指针）、`0x62093A00` 的命中测试、`0x62095EF0` 取候选。
（【已确证】行为；【推断】"焦点/可聚焦"这个术语）

---

## 4. 与 ADV 层的重叠分析

### 4.1 键集合对比（**已确证**）

| VK | 键 | `CGMan::OnKeyDown`（KEYDOWN） | ADV `0x423D10`（KEYDOWN） | ADV `0x4239D0`（KEYUP） | 重叠？ |
|---|---|---|---|:---:|
| `0x09` | Tab | **✓ 焦点切换** | ✗ | ✓ 选项切换 | **是（不同边沿）** |
| `0x0D` | Enter | **✓ 激活控件** | ✗ | ✓ 选项决定/推进 | **是（不同边沿）** |
| `0x20` | Space | ✗ | ✗ | ✓ 切 UI | 否 |
| `0x1B` | Esc | ✗ | ✗ | ✓ 取消 | 否 |
| `0x21` | PageUp | ✗ | ✓ | ✓ | 否 |
| `0x22` | PageDown | ✗ | ✓ | ✓ | 否 |
| `0x25` | ← | **✓ 焦点移动** | ✗ | ✓ 选项上一条 | **是（不同边沿）** |
| `0x26` | ↑ | **✓ 焦点移动** | ✗ | ✓ 选项上一条 | **是（不同边沿）** |
| `0x27` | → | **✓ 焦点移动** | ✗ | ✓ 选项下一条 | **是（不同边沿）** |
| `0x28` | ↓ | **✓ 焦点移动** | ✗ | ✓ 选项下一条 | **是（不同边沿）** |
| `0x41` | A | ✗（越界） | ✗ | ✓ 自动模式 | 否 |

### 4.2 ★ 关键结构性事实：**`CGMan` 只挂 KEYDOWN，ADV 只挂 KEYUP（除翻页键）**

这意味着**同一个键按下→松开会依次触发两个不同层的动作**：

```
按下 Tab ──► CGMan::OnKeyDown(0x09) ──► 焦点在 rat button 间移动
松开 Tab ──► ADV 0x4239D0 ──► 选项列表上/下一条
```

**两层是串联的，不是互斥的**（【已确证】：`0x4046E2` 和 `0x4046FA` 之间无早退，顺序执行）。

⇒ 对玩家的意义：**如果某个场景既有 rat button 又有 ADV 选项列表，一次 Tab 会同时
移动按钮焦点和选项选中项。** 但见 §5 的门控 —— 这种场景可能根本不存在。

### 4.3 KEYUP 路径不调 CGMan（**已确证**）

```asm
00404710  F6 81 44 03 00 00 01  test byte ptr [ecx+0x344], 1
00404717  74 24                 je   0x40473D
00404719  8B 81 14 03 00 00     mov  eax, [ecx+0x314]
0040471F  85 C0                 test eax, eax
00404721  74 1A                 je   0x40473D
00404723  8B 81 10 03 00 00     mov  eax, [ecx+0x310]
00404729  8B 08                 mov  ecx, [eax]
0040472B  8B 44 24 08           mov  eax, [esp+8]
0040472F  50                    push eax
00404730  8B 44 24 08           mov  eax, [esp+4]
00404734  8B 49 18              mov  ecx, [ecx+0x18]
00404737  50                    push eax
00404738  8B 11                 mov  edx, [ecx]
0040473A  FF 52 38              call [edx+0x38]          ; 直接进 ADV，中间无 CGMan
0040473D  C2 08 00              ret  8
```

**13 条指令，只有一个 `call`（`[edx+0x38]`）。没有任何 IAT 调用。**

⇒ **`Iks2DGrp` 甚至没有导出 `OnKeyUp`**（115 个导出里只有 `OnKeyDown` / `OnLButtonDown` /
`OnLButtonUp` / `OnMouseMove`）。`docs/74` 的 KEYUP 结论不受 CGMan 影响。（【已确证】）

> 这也解释了一个设计上的不对称：**CGMan 这个控件库只关心「按下」，不关心「松开」** ——
> 典型的 Win32 按钮语义（`BN_CLICKED` 由 DOWN 驱动）。

---

## 5. ★ 三道门控：为什么它大概率不生效

### 5.1 门控① `[+0x344] & 1`（应用帧对象上）

```asm
004046C3  F6 83 44 03 00 00 01  test byte ptr [ebx+0x344], 1
004046CA  74 33                 je   0x4046FF
```

**写入点全扫（`skipdata`）**：

| 地址 | 指令 | 效果 |
|---|---|---|
| `0x403A3F` | `mov [esi+0x344], edi`（ctor，`edi` 已被 `xor edi,edi` 清 0） | **初始 = 0** |
| `0x406167` | `or al, 1` → `0x406169 mov [ebp+0x344], eax` | **置位 bit0** |
| `0x404C18`→`0x404C23` | `mov ecx,[edi+0x344]; and ecx,0xFFFFFFFE; mov [edi+0x344],ecx` | 清 bit0 |
| `0x404FDB`→`0x404FDE` | `and ecx, 0xFFFFFFFE` → `mov [edi+0x344], ecx` | 清 bit0 |
| `0x405C9A`→`0x405CA1` | `and ecx, 0xFFFFFFFE` → `mov [ebp+0x344], ecx` | 清 bit0 |
| `0x4044D3` | `or al, 8`（清/置 bit3） | 与 bit0 无关 |
| `0x403F5B` | `and al, 0xFB`（清 bit2） | 与 bit0 无关 |
| `0x404DD0` | `or al, 2`（置 bit1） | 与 bit0 无关 |
| `0x4584CD` | `mov [ebp+0x344], esi`（整字覆盖） | 【未确认】 |

**唯一的置位点是 `0x406167 or al,1`**，位于函数 `0x405C70`–`0x4061B7`
（SEH 开头 `push -1; push 0x4CFD43`，结尾 `0x4061B7 ret 4`）内。

该函数的调用者只有 2 处（`skipdata` 全扫）：
```
0x404CD9   call 0x405C70
0x405517   call 0x405C70
```

置位分支的确切结构（**这一条我第一版写反了，此处已更正**）：

```asm
004060F7  8B 13                 mov edx, [ebx]              ; vtable
004060F9  83 C0 08              add eax, 8
004060FC  50                    push eax
004060FD  8B CB                 mov ecx, ebx
004060FF  FF 52 04              call [edx+4]                ; 虚调用，返回 esi
00406102  8B F0                 mov esi, eax
00406104  85 F6                 test esi, esi
00406106  74 51                 je  0x406159               ; ★ 返回 0 → 走 0x406159（置位 bit0）
00406108  8B 13                 mov edx, [ebx]
0040610A  6A 01                 push 1
0040610C  8B CB                 mov ecx, ebx
0040610E  FF 12                 call [edx]                  ; 非 0 路径：先做一次调用
...
00406155  8B C6                 mov eax, esi
00406157  EB 4C                 jmp 0x4061A5                ; → 返回，**不置位**
...
00406159  8B 85 44 03 00 00     mov eax, [ebp+0x344]        ; ★ je 落点
0040615F  C7 44 24 58 FF FF FF FF  mov dword [esp+0x58], -1
00406167  0C 01                 or  al, 1                   ; ★ 置 bit0
00406169  89 85 44 03 00 00     mov [ebp+0x344], eax
0040616F  8B 44 24 10           mov eax, [esp+0x10]
...
00406179  33 C0                 xor eax, eax
0040617B  EB 28                 jmp 0x4061A5
```

**准确的表述是：那个虚调用返回 `0`（`esi == 0`）时才置 bit0。**
（我最初写成「返回非空时置位」，方向反了 —— 已按 `0x406104 test esi,esi / je 0x406159` 更正。）

**【推断，不是已确证】**：这个位像是「**需要（或已经接管）键盘**」的标志 ——
一个 `[ebx]` 上的虚调用「查不到东西」时把它打开。
但虚调用的身份和语义我**没有**解析出来（`[ebx]` 是哪个对象、`+4` 槽是什么），
而且「返回 0」到底代表「没有控件」还是「查询失败」也无从判断。
**所以「置位 = 键盘交给控件库」这个解释是推断，不是已确证。**
清零点有 3 处（`0x404C23` / `0x404FDE` / `0x405CA1`），像是每个状态退出时的清理。

### 5.2 门控② `[+0x314] != 0`（应用帧对象上）

```asm
004046CC  8B 83 14 03 00 00     mov eax, [ebx+0x314]
004046D2  85 C0                 test eax, eax
004046D4  74 29                 je   0x4046FF
```

`[+0x314]` 的读写模式：**`inc` / `dec` 计数**（`0x4060A3 inc edi`、`0x406136 dec eax`、
`0x405031 dec ecx`），且与 `[+0x318]` 配对写入。

**【推断】**：这是一个**对象/引用计数**（`[+0x318]` 像是配套的指针或类型）。
非 0 = 至少有一个对象存活。

### 5.3 门控③ `CGMan` 内部：焦点链表非空

```asm
62093B9B  8B 48 08              mov ecx, [eax+8]     ; 全局 CGMan 的焦点链表头
62093B9E  85 C9                 test ecx, ecx
62093BA0  75 0D                 jne 0x62093BAF
62093BA2  8B 0D 84 31 12 62     mov ecx, [0x62123184]
62093BA8  8B 41 08              mov eax, [ecx+8]
62093BAB  85 C0                 test eax, eax
62093BAD  74 5E                 je  0x62093C0D        ; 两个链表都空 → 什么都不做
```

**两个候选链表都空时直接返回。** 这说明 CGMan 的键盘处理**完全依赖已注册的控件**。

### 5.4 门控的综合效果

```
WM_KEYDOWN(Tab)
  ├─ 门控① [0x344]&1 == 0  ──► 什么都不发生（连 ADV 都不执行！）
  ├─ 门控② [0x314] == 0    ──► 什么都不发生（同样连 ADV 都不执行）
  └─ 门控③ 无焦点控件      ──► CGMan 无动作，但 ADV 仍照常执行
```

> ⚠ **门控①② 是 ADV 层共享的**（见 §1.1 的 `0x4046C0` 全文）：
> 它们不满足时，`0x423D10`（ADV KEYDOWN）**也不会执行**。
> 所以「门控不满足」不等于「CGMan 被跳过而 ADV 正常」——**两层一起被跳过**。
>
> 这一条对 `docs/74` 的结论有影响吗？**没有**：`docs/74` 的核心证据是
> `0x423D10` **内部没有 `0x20` 比较**，以及 `0x4239D0` 里有。
> 门控只影响「整个 ADV KEYDOWN 是否执行」，不改变「它执行时处理哪些键」。

**关于「门控① 在正常游玩中开不开」，我明确说：未确认。**
`[+0x344]` 初始为 0（ctor 写 0），唯一置位点在 `0x406167`（依赖那个虚调用返回 0），
清零点 3 处。**这个位什么时候是 1，只能靠动态调试验证**，静态分析到这一步就到头了。
因此 §6 里「我们缺了它几乎无感」的结论**必须降级为推断**。

---

## 6. 我们现在缺了它，玩家会感觉到什么？

### 6.1 结论：**大概率无感，但这是推断，没有动态验证**

理由（按强度排序）：

1. **【已确证】** 它只吃 Tab / Enter / 方向键 —— 这些键我们**已经在 ADV 层实现了**
   （`docs/74` §5.1 的 KEYUP 表）。它提供的是**额外一层**（控件焦点），不是替代。
2. **【已确证】** `[+0x344]` 的 bit0 在构造函数里被写成 **0**，唯一置位点很窄。
   **但「它运行时到底是不是 0」我没有验证** —— 见 §5.4 的明确声明。
3. **【已确证】** 即使门控打开，CGMan 内部还要**焦点链表非空**才动
   （`0x62093B9E test ecx,ecx` + `0x62093BAB`，两个链表都空就直接 `ret`）。
   链表由 `EnableRatButton`（`0x4D3088`，全 exe 4 处调用）填充。
   > **⚠ 此句有误，见文首修正表 #1**：实为 **6 处**，漏 `0x40D1A3`、`0x412B19`。
4. **【推断，未验证】** ADV 正文画面（状态 5/6/7/8）通常**不创建 rat button**，
   所以门控③ 大概率是空的。**这一条我没有任何机器码证据，纯属推测，请勿当结论用。**

> **诚实地说**：静态分析能确证的是「它吃哪些键」「它被谁调」「它内部做了什么」。
> **「它在我们关心的场景里是否生效」需要动态验证**（下断点看 `[+0x344]`、看链表是否非空）。
> 本轮的结论强度到此为止。

### 6.2 但有一个真实风险需要 Lead 知道

**【推断，需实测验证】** 如果某些**菜单/选项界面**用 rat button 做按钮
（而不是用 ADV 的选项列表），那么原版玩家可以：
- 按 Tab 在按钮间移动焦点
- 按方向键在按钮间移动焦点
- 按 Enter 激活获得焦点的按钮

**我们的实现完全没有这一层。** 如果 `EnableRatButton` 的 4 个调用点落在
我们已实现或计划实现的界面上，就会出现「鼠标能点、键盘按不动」的差异。

**这 4 个调用点**（【已确证】地址，【未确认】归属哪个界面）：
```
0x40B2C9   （紧邻 0x40B2B6 的循环，疑似批量 enable）
0x40D593   （0x40D58B-0x40D59E 连续两次，参数 0x13 / 0x12）
0x40D8AB
0x4151E5
```

> **⚠ 上表已由 `docs/80` §3.2 补全为 6 处，且归属已查明，见文首修正表 #2–#4。**
> 完整表：
> ```
> 0x40B2C9  sub_40B290  批量设置（遍历对象表）
> 0x40D1A3  sub_40CB40  config 设置（buttonID 30..35）      ← 本文原缺
> 0x40D593  sub_40D550  config 设置（禁用 19 = 32bit）
> 0x40D8AB  sub_40D820  config 音量组
> 0x412B19  sub_412840  menu 暂停菜单（buttonID 91/92/93）  ← 本文原缺
> 0x4151E5  sub_414AF0  load 存读档（12 槽）
> ```
> 注意 `0x40D59E` **不是** `EnableRatButton`，是 `LockRatButton`（IAT `0x4D309C`）。

**建议**：下一轮把这 4 个 callsite 归属到具体界面（对应 `docs/28-rat格式.md` /
`docs/10-UI交互逻辑.md`），再判断是否需要补键盘导航。

### 6.3 反向确认：不会「多按」什么

因为 CGMan **不吃** Space / Esc / A / PageUp / PageDown
（全部落到 `0x62093C0D` 直接 `ret`），所以：

- **我们不改 Space/Esc/A/PageUp/PageDown 的边沿判断就对了** —— CGMan 不会在这几个键上
  额外做任何事，`docs/74` 的 KEYUP 结论**不受 CGMan 影响**。
- 特别地，**Space 在 CGMan 里是彻底的 no-op** ——
  这排除了我原先担心的「CGMan 也吃空格做按钮焦点」（`docs/74` §11 #3 的假设）。
  那个怀疑**已经被证伪**。（【已确证】）

---

## 7. 三条最有说服力的机器码证据（给 Lead 摘要用）

### 证据 1：调用确实存在，且在 ADV 之前

```asm
004046E2  FF 15 F8 30 4D 00     call [0x4D30F8]    ; Iks2DGrp!CGMan::OnKeyDown
004046FA  FF 52 34              call [edx+0x34]    ; ADV 0x423D10
```
两者在同一个函数、无分支隔开 → **串联执行，CGMan 先**。

### 证据 2：VK 表只认 4 个键，且不含 Space

```asm
62093BB3  8D 42 F7              lea eax, [edx-9]        ; VK - 9
62093BB6  83 F8 1F              cmp eax, 0x1F           ; 只接受 9..40
62093BB9  77 52                 ja  0x62093C0D          ; 0x41('A')=65 > 40 → 越界返回
62093BC3  FF 24 8D 10 3C 09 62  jmp [ecx*4+0x62093C10]
```
索引表 `00 04 04 04 01 04×(19) 02 02 03 03`：
只有 idx 0(Tab) / 1(Enter) / 2(←↑) / 3(→↓) 有效，**idx 4 = `0x62093C0D` = `ret`**
覆盖 `0x10/0x11/0x1B/0x20/0x21/0x22` 等全部其它键。

### 证据 3：KEYUP 路径根本无法到达 CGMan

```asm
00404710  F6 81 44 03 00 00 01  test byte ptr [ecx+0x344], 1
0040471F  85 C0                 test eax, eax
0040473A  FF 52 38              call [edx+0x38]         ; 直接进 ADV，没有 [0x4D30F8]
0040473D  C2 08 00              ret  8
```
整个 KEYUP handler 只有 13 条指令、**1 个 `call`**，且 `Iks2DGrp` 根本没有 `OnKeyUp` 导出。

---

## 8. 复现命令

```powershell
cd D:\ga_remake
$env:PYTHONIOENCODING='utf-8'

# 1) 反汇编 DLL（注意 t74_dis.py 支持任意 PE，tools/disasm.py 只吃 exe）
python target\t74_dis.py D:\ga\Iks2DGrp.dll 6208AE30 -n 60     # 包装层
python target\t74_dis.py D:\ga\Iks2DGrp.dll 62093B80 -n 90     # 真正分派
python target\t74_dis.py D:\ga\Iks2DGrp.dll 620934C0 -n 45     # 焦点移动
python target\t74_dis.py D:\ga\Iks2DGrp.dll 62093400 -n 40     # Enter 激活

# 2) 导出表（确认 0xAE30 = OnKeyDown，且没有 OnKeyUp）
python -c "import pefile; pe=pefile.PE(r'D:\ga\Iks2DGrp.dll'); pe.parse_data_directories(directories=[pefile.DIRECTORY_ENTRY['IMAGE_DIRECTORY_ENTRY_EXPORT']]); [print(hex(e.address), e.name) for e in pe.DIRECTORY_ENTRY_EXPORT.symbols if e.name and b'Key' in e.name]"

# 3) IAT 名称解析
python -c "import pefile; pe=pefile.PE(r'D:\ga\Iks2DGrp.dll'); [print(hex(i.address), e.dll, i.name) for e in pe.DIRECTORY_ENTRY_IMPORT for i in e.imports if i.address in (0x6210c098,0x6210c284,0x6210c248)]"

# 4) 全 exe 找 call [0x4D30F8]（必须 skipdata）
python -c "..."
```

---

## 9. 未确认清单（诚实版）

| # | 事项 | 为什么没查清 |
|---|---|---|
| 1 | **`[+0x344]` bit0 的确切语义** | 只确认了「唯一置位点 `0x406167`，依赖一个非空查询」；没读通 `0x405C70` 整个函数（它有 5 个 `call`、SEH）。**这是本文最大的推断。** |
| 2 | **`[+0x314]` 是引用计数还是别的** | 只看到 `inc`/`dec` 模式，没找到 `new`/`delete` 配对点。 |
| 3 | **4 个 `EnableRatButton` callsite 归属哪个界面** | **✅ 已由 `docs/80` §3.2 关闭**：实为 6 处，全在 config/menu/load/批量工具，**没有一处是 ADV**。⇒「ADV 缺键盘导航」不成立；但 config/menu/load 三界面确实缺。 |
| 4 | **`0x484A` 这个 PostMessage 消息号的语义** | 没在 DLL/exe 里找到对应的消息处理函数（可能是 `Iks2DGrp` 内部或窗口类自处理）。 |
| 5 | **`0x62123174` bit3 / `0x62123180` / `0x62123184` 三个全局的身份** | 只确认它们是 CGMan 的全局状态；没解析出类/结构名。 |
| 6 | **`0x62095EF0` / `0x62093A00` / `0x620926C0` 的具体判据** | 焦点移动的「下一个候选」「命中测试」「按 id 找控件」三个函数没细读；只凭调用形态推断语义。 |
| 7 | **门控① 在正常游玩中到底开不开** | 需要动态验证（或把 `0x405C70` 完整读通）。这决定 CGMan 这条链路是「死代码」还是「活的」。 |
| 8 | **ADV 的 `GetAsyncKeyState` vs CGMan 的 `GetKeyState` 差异是否可感知** | 理论上前者看物理状态、后者看消息队列同步状态；实际差异未测。 |

---

## 10. 对 `docs/74` 的回填

本文结论**不需要修改 `docs/74` 的按键边沿结论**，但明确了 §11 #3 那条盲点：

> **原怀疑**：「如果 CGMan 也吃空格（比如做按钮焦点），那是另一条并行链路」
> **结论**：**已证伪。CGMan 对 Space(0x20) 是完全 no-op（索引表 idx 4 → `0x62093C0D` 直接 `ret`）。**

另外两条可以互补的补充：
- CGMan **只挂 KEYDOWN**，ADV 主要挂 KEYUP ⇒ 两层串联而非互斥，同一键可在按下/松开时各触发一次。
- CGMan 与 ADV 共享 `0x4046C0` 的双门控 ⇒ 门控关闭时**两层一起失效**。
