# 81 director 类型语义 —— `\exit(n)` 选中的那套画面层到底是什么

> 任务：P6。把 `docs/78` §2.1 里标「未确认」的 **8 个 director type 语义**尽量确证。
> 分析对象：`D:\ga\GA_chs.exe`（ImageBase `0x400000`）。
> 每个结论带地址锚点。**没证据的写「未确认」并说明卡在哪。**
>
> 前置：`docs/78-exit参数语义.md` §1.2 / §2（`n` → type 的映射已确证）。
> 本文**不改代码**。

---

## 0. 本轮最重要的结论（先看这个）

| `\exit(n)` | type | 资源标签 | **它建的是什么** | 证据强度 |
|---|---|---|---|---|
| `1`（26 次）| 5 | ADV 资源池（`SPEAKER`/`CHARA`/`PLACE`/`BGM`…）| **ADV 对话场景** | **已确证**（15/16 槽有效，见 §4.1 局限）|
| `2`（25 次）| 2 | 无标签 | 体量 `0x3ACC` 的场景对象，**语义未确认** | 映射确证；语义**未确认** |
| `3`（0 次）| 1 | 无标签 | 体量 `0x127B0`（与 type 11 同 ctor），**语义未确认** | 映射确证；语义**未确认** |
| **`4`（2 次）** | **8** | **`TITLE` / `TINY` / `LOGO_MOVIE` / `OP_MOVIE`** | **标题画面（+ Logo/OP 影片）** | **已确证**（五证一致）|
| **`5`（54 次）** | **6** | **`EYECATCH`** | **过场/眼捕画面（EyeCatch.tbl）** | **已确证**（三证）|

> **注意**：上一轮曾推测 `n=2` 是「ADV 主场景」。本轮**没有**找到支持该说法的证据
> （type 2 的 vtable 前没有资源段名指针池可作锚点），因此改标「未确认」。
> 只有 `n=1`（type 5）的「ADV 场景」是确证的。

> ⚠ **本表 `n=1` 行已按 v2 修正**：原写「`ADV_BGM` 标签 / 16 个段全有效」。
> 本轮做**归属判定**后发现 `ADV_BGM` 的引用者**不属于 type5**（§4.1 / §8.2），
> 故标签栏改为「ADV 资源池」，证据数改为 15/16。结论（ADV 对话场景）**不变**，
> 因为 `SPEAKER`/`CHARA`/`PLACE`/`BLOCKNO` 这些决定性槽位仍然有效。

**推翻 `docs/78` 的旧推断**：`n=4` **不是**「影片收尾后回标题」，而是
**「切到标题画面这一屏」**。它确实和影片有关（会条件性播 `LOGO_MOVIE`/`OP_MOVIE`），
但**核心是标题画面本身**（`ptscr00.rat`）。见 §3。

**另有一张 20 条的「模式名 → 值」表（`0x4D43DC`），命名与游戏模式高度吻合
（`adv`/`slg`/`dialog`/`map`/`eyecatch`/`chaptertitle`/`title`/`movie`/`exit`…），
但它的编号与 director type **不是同一套**，且与 §2/§4 存在两处硬矛盾。
如实记录在 §8.2，**不作为任何结论的依据**。**

### 0.1 ★ 修订记录（v2，修正一处方向性错误）

v1 在 §3.4 把 `TITLE`/`TINY` 的分支方向**写反了**，且把「不置位」误当成「置为 0」。
v2 已修正：

| 项目 | v1（**错**）| v2（**对**，逐字节验证）|
|---|---|---|
| `+0x3C != 0` | 用 `TINY` | **用 `TITLE`** |
| `+0x3C == 0` | 用 `TITLE` | **用 `TINY`** |
| `#291`（`w004`≥1）| `TINY` | **`TITLE`** |
| `#121`（`w004=0`）| `TITLE` | **未确证**（`+0x3C` 无清零路径，取决于历史值）|

关键机器码（`target/_flagcheck.py` 逐句验证标志位）：
```asm
0041A67F  85 C0            test eax, eax      ; 写 ZF
0041A681  A1 08 43 4D 00   mov  eax, [TITLE]  ; ★ 无条件！A1=moffs32 不改标志位
0041A686  75 05            jne  0x41A68D      ; ★ flag!=0(ZF=0) → 跳走 → 保留 TITLE
0041A688  A1 0C 43 4D 00   mov  eax, [TINY]   ; 只有 flag==0 才执行
```
详见 §3.4 / §3.4.2 / §9.1。

---

## 1. 先解决上一轮的卡点：那 8 个 type 的类名到底在哪

`docs/78` §2.1 记录了三条失败路径（RTTI 无类型信息 / 字符串池是 UI 部件名 / IDA 索引无此函数）。
**本轮找到了新的判定手段，但结论与上轮预期的不同：**

### 1.1 关键发现：vtable 前面不是 RTTI，而是一片「资源段名指针池」

上一轮我把 `vt-4` 当成类名指针去读，读出来的是 `0x4E1874` =
`'エラー'`（Shift-JIS 的「错误」），显然不是类名。本轮把**整片指针池**都读出来
（`target/_vt_ctx.py`）：

```
vtable 0x004D431C（type 8）前面 0x40 字节：
  0x004D42FC: 0x004E1874  [sjis] 'エラー'
  0x004D4300: 0x004E1AE8  [ascii] 'TEX32'
  0x004D4304: 0x004E1AE0  [ascii] 'TEX16'
  0x004D4308: 0x004E2600  [ascii] 'TITLE'          <-- ★
  0x004D430C: 0x004E25F8  [ascii] 'TINY'
  0x004D4310: 0x004E25EC  [ascii] 'LOGO_MOVIE'
  0x004D4314: 0x004E25E0  [ascii] 'OP_MOVIE'
  0x004D4318: 0x004E2234  [ascii] 'BGM'   <== vt-4
  0x004D431C: 0x0040B6D0  <type 8 的 vtable[0]>
```

```
vtable 0x004D3C34（type 6）前面：
  0x004D3C28: 0x004E1AE8  'TEX32'
  0x004D3C2C: 0x004E1AE0  'TEX16'
  0x004D3C30: 0x004E2300  [ascii] 'EYECATCH'       <-- ★
  0x004D3C34: 0x0040DF70  <type 6 的 vtable[0]>
```

这些名字（`TITLE`/`TINY`/`OP_MOVIE`/`EYECATCH`/`ADV_BGM`/`GAMEOVER`/`MENU`/`BAR`/…）
就是 `ga_base.tbl` 里**段名（section key）**，也就是 `CIdxRead::OpenSection` 的入参。
这不是类名——它是「这个类会读哪些资源段」的静态表。

### 1.2 排除「只是链接器相邻」：这些槽位**确实被代码引用**

这是本轮最需要严格的一步。指针池紧邻 vtable 可能只是数据布局巧合，
所以我专门查了每个槽位被引用的次数（`target/_pool_refs.py`）：

```
槽位 0x004D4308 (TITLE       )  被引用 3 次  0x0041A5A0, 0x0041A63C, 0x0041A682
槽位 0x004D430C (TINY        )  被引用 1 次  0x0041A689
槽位 0x004D4310 (LOGO_MOVIE  )  被引用 1 次  0x0041A64D
槽位 0x004D4314 (OP_MOVIE    )  被引用 1 次  0x0041A664
槽位 0x004D4318 (BGM         )  被引用 1 次  0x0041A7ED
槽位 0x004D431C (<type8 vtable>) 被引用 2 次  0x0041A32E, 0x0041A391

槽位 0x004D3C30 (EYECATCH    )  被引用 3 次  0x0040E188, 0x0040E1DA, 0x0040E1EF
```

**全部被引用，且引用点全部落在对应 type 的实现代码内**（`0x41A5xx` 在 type 8 里，
`0x40E1xx` 在 type 6 里）。所以这不是巧合，是真实使用。

> **证据强度：已确证**（引用点可反汇编验证，见 §2、§3）。

### 1.3 为什么这些 type 的构造函数据说「极小」

`docs/78` §2 把 `0x20`（type 6）和 `0x4C`（type 8）当成「薄壳」怀疑，本轮确认：
**它们真的是构造函数，不是转发壳。** 完整 dump（严格切到第一个 `ret`）：

```asm
; ---- type 6 (n=5), ctor 0x40DF40，11 条指令，0x20 字节 ----
0040DF40  8B C1                  mov  eax, ecx
0040DF42  8B 4C 24 04            mov  ecx, [esp+4]
0040DF46  89 48 04               mov  [eax+4], ecx        ; 存父对象
0040DF49  33 C9                  xor  ecx, ecx
0040DF4B  89 48 0C               mov  [eax+0xC], ecx
0040DF4E  89 48 10               mov  [eax+0x10], ecx
0040DF51  89 48 14               mov  [eax+0x14], ecx
0040DF54  C7 40 18 FF FF FF FF   mov  dword [eax+0x18], -1
0040DF5B  89 48 1C               mov  [eax+0x1C], ecx
0040DF5E  C7 00 34 3C 4D 00      mov  dword [eax], 0x4D3C34   ; ★ vtable = EYECATCH
0040DF64  C2 04 00               ret  4
```

```asm
; ---- type 8 (n=4), ctor 0x41A2D0，42 条指令，0x4C 字节 ----
0041A2D0  8B 44 24 04            mov  eax, [esp+4]
...
0041A2E8  C7 06 7C 38 4D 00      mov  dword [esi], 0x4D387C   ; 先挂基类 vtable
...
0041A313  C7 46 38 FF FF FF FF   mov  dword [esi+0x38], -1
0041A31B  88 4E 3C               mov  [esi+0x3C], cl
0041A31E  89 7E 40               mov  [esi+0x40], edi
0041A321  89 7E 44               mov  [esi+0x44], edi
0041A324  89 7E 48               mov  [esi+0x48], edi
0041A327  68 18 26 4E 00         push 0x4E2618          ; ★ "ddraw.dll"
0041A32C  C7 06 1C 43 4D 00      mov  dword [esi], 0x4D431C   ; ★ vtable = TITLE 组
0041A332  FF D3                  call ebx               ; = LoadLibraryExA
0041A334  57                     push edi
0041A335  57                     push edi
0041A336  68 08 26 4E 00         push 0x4E2608          ; ★ "dciman32.dll"
0041A33B  89 46 20               mov  [esi+0x20], eax
0041A33E  FF D3                  call ebx               ; LoadLibraryExA
0041A340  89 46 24               mov  [esi+0x24], eax
0041A343  8B C6                  mov  eax, esi
0041A348  C2 04 00               ret  4
```

`0x4D339C` = `KERNEL32.dll!LoadLibraryExA`（`target\cur_iat.py` 查得）。
**type 8 的构造函数会加载 `ddraw.dll`（DirectDraw）与 `dciman32.dll`（DrawDib）** ——
这两个正是播放 AVI 影片所需的库。

> **证据强度：已确证。** 构造函数虽小，但**行为密度高**；
> 真正的画面逻辑在同 vtable 的 **`[1]`** 槽（见 §3.2 的槽位澄清）。

---

## 2. `n=5` → type 6 = **EYECATCH（过场/眼捕画面）**

### 2.1 证据一：vtable 标签

```
0x4D3C30 = 'EYECATCH'   (type 6 的 vtable 紧前方槽位，被 0x40E188/0x40E1DA/0x40E1EF 引用)
```

### 2.2 证据二：实现代码确实拿这个名字去 `OpenSection`

```asm
0040E14C  8B 45 04               mov  eax, [ebp+4]
0040E14F  8B B0 40 03 00 00      mov  esi, [eax+0x340]
0040E155  8B 80 08 03 00 00      mov  eax, [eax+0x308]
0040E15B  8B 48 0C               mov  ecx, [eax+0xC]      ; = colordepth
0040E15E  A1 28 3C 4D 00         mov  eax, [0x4D3C28]     ; "TEX32"
0040E163  83 F9 20               cmp  ecx, 0x20           ; 32bpp ?
0040E166  74 05                  je   0x40E16D
0040E168  A1 2C 3C 4D 00         mov  eax, [0x4D3C2C]     ; 否则 "TEX16"
0040E16D  8B 1D 14 33 4D 00      mov  ebx, [0x4D3314]     ; CIdxRead::OpenSection
0040E173  50                     push eax
0040E174  8B CE                  mov  ecx, esi
0040E176  FF D3                  call ebx                 ; OpenSection("TEX32"/"TEX16")
0040E178  85 C0                  test eax, eax
0040E17A  75 0A                  jne  0x40E186
0040E17C  B8 00 00 FF F1         mov  eax, 0xF1FF0000     ; ★ 失败码
...
0040E186  8B 0D 30 3C 4D 00      mov  ecx, [0x4D3C30]     ; ★ "EYECATCH"
0040E18C  8D 44 24 20            lea  eax, [esp+0x20]
0040E190  50                     push eax
0040E191  89 7C 24 24            mov  [esp+0x24], edi
0040E195  8B 3D F0 32 4D 00      mov  edi, [0x4D32F0]     ; CIdxRead::GetStrFromKey
0040E19B  51                     push ecx
0040E19C  8B CE                  mov  ecx, esi
0040E19E  FF D7                  call edi                 ; GetStrFromKey("EYECATCH")
```

IAT 解析（`target\cur_iat.py`）：
- `0x4D3314` = `IksBase.dll!?OpenSection@CIdxRead@@QBEHPBD@Z`
- `0x4D32F0` = `IksBase.dll!?impl_GetStrFromKey@CIdxRead@@IBEPBDPBDPAK@Z`
- `0x4D330C` = 文件/流打开相关（失败的返回码 `0xF1FF0000` 与 type 8 一致）

### 2.3 证据三：全库数据里 `EYECATCH` 段的实际内容

`gadat000.pak#6`（配置表）里：
```
TITLE    -> dat\gadat000.pak+title.tbl
DIALOG   -> dat\gadat000.pak+dialog.tbl
EYECATCH -> dat\gadat000.pak+EyeCatch.tbl     ← ★
CHAPTER  -> dat\gadat032.pak+pkscr%02d.rat
GAMEOVER -> dat\gadat032.pak+pnscr00.rat
```

`gadat000.pak#3`：
```
EYECATCH -> dat\gadat042.pak+cescr%02d.rat    ← ★ 眼捕 CG，%02d 编号
```

> **结论：type 6 = 播放「眼捕/过场 CG」的画面层，资源来自 `EyeCatch.tbl` 与 `cescrNN.rat`。**
> **证据强度：已确证**（标签被引用 + `GetStrFromKey("EYECATCH")` + 数据段实存）。

### 2.4 与 `n=5` 的 54 次调用是否自洽

全库 `\exit(5)` 的典型前置（`docs/78` §5）：
```
\BGM(0,0xx,3,x,0) ⏎ \gFade(0,0,x) ⏎ w102 = <n> ⏎ w098 = <章节>
⏎ w004 = w098 ⏎ w101 = 0NNN ⏎ \exit(5)
```
`w102`/`w101`/`w098` 都是**章节/记录号**，配合 EYECATCH（过场 CG）——
「一章结束 → 放过场 CG → 进下一章」完全自洽。**54 次 / 107 = 50%** 也符合
「每章末尾一次」的频率。

---

## 3. `n=4` → type 8 = **标题画面（含 Logo/OP 影片）** ★核心结论

### 3.1 证据一：资源段名（`vt-4` 附近指针池，全部被引用）

见 §1.1 / §1.2。四个关键名字：`TITLE`（引用 3 次）、`TINY`（1 次）、
`LOGO_MOVIE`（1 次）、`OP_MOVIE`（1 次）。

### 3.2 证据二：实现代码把 `TITLE` 当 `OpenSection` 的段名用

**先澄清槽位归属**（上一版此处写错过）：type 8 的 `vtable[0] = 0x41A350` 是
**scalar deleting destructor**（`call 0x41A370` 析构 + 可选 `call 0x403300` 释放 + `ret 4`），
**不是**画面逻辑。真正读 `TITLE` 的代码在 **`vtable[1] = 0x41A470` 的函数体里**
（`0x41A470` 有 SEH 帧 `push -1 / push 0x4D0AF7 / fs:[0]`，是大函数）：

```asm
0041A470  64 A1 00 00 00 00      mov  eax, fs:[0]        ; SEH 登记
0041A476  6A FF                  push -1
0041A478  68 F7 0A 4D 00         push 0x4D0AF7
0041A47E  8B 44 24 10            mov  eax, [esp+0x10]    ; 参数
0041A482  64 89 25 00 00 00 00   mov  fs:[0], esp
0041A489  83 EC 38               sub  esp, 0x38
0041A48D  8B D9                  mov  ebx, ecx
0041A492  89 43 08               mov  [ebx+8], eax       ; ★ 存"帧计数/参数"
...
; ---- 同一函数体内（0x41A566 起）----
0041A566  8B 43 04               mov  eax, [ebx+4]
0041A569  8B B0 40 03 00 00      mov  esi, [eax+0x340]
0041A56F  8B 80 08 03 00 00      mov  eax, [eax+0x308]
0041A575  8B 48 0C               mov  ecx, [eax+0xC]      ; colordepth
0041A578  A1 00 43 4D 00         mov  eax, [0x4D4300]     ; "TEX32"
0041A57D  83 F9 20               cmp  ecx, 0x20
0041A580  74 05                  je   0x41A587
0041A582  A1 04 43 4D 00         mov  eax, [0x4D4304]     ; "TEX16"
0041A587  50                     push eax
0041A588  8B CE                  mov  ecx, esi
0041A58A  FF 15 14 33 4D 00      call [0x4D3314]          ; OpenSection("TEX32"/"TEX16")
0041A590  85 C0                  test eax, eax
0041A592  75 0A                  jne  0x41A59E
0041A594  B8 00 00 FF F1         mov  eax, 0xF1FF0000     ; 失败码
0041A599  E9 85 03 00 00         jmp  0x41A923
0041A59E  8B 0D 08 43 4D 00      mov  ecx, [0x4D4308]     ; ★ "TITLE"
0041A5A4  8D 44 24 10            lea  eax, [esp+0x10]
0041A5A8  50                     push eax
0041A5A9  51                     push ecx
0041A5AA  8B CE                  mov  ecx, esi
0041A5AC  89 7C 24 18            mov  [esp+0x18], edi
0041A5B0  FF 15 F0 32 4D 00      call [0x4D32F0]          ; GetStrFromKey("TITLE")
0041A5B6  8B E8                  mov  ebp, eax
0041A5B8  3B EF                  cmp  ebp, edi
0041A5BA  75 0A                  jne  0x41A5C6
0041A5BC  B8 00 00 FF F1         mov  eax, 0xF1FF0000
0041A5C1  E9 5D 03 00 00         jmp  0x41A923
```

**结构与 EYECATCH 完全同构**（同样先 `OpenSection(TEX32/TEX16)`，再 `GetStrFromKey`），
只是段名换成 `TITLE`。

### 3.3 证据三：`LOGO_MOVIE` / `OP_MOVIE` 的真身是**影片编号**

```asm
0041A64B  8B 0D 10 43 4D 00      mov  ecx, [0x4D4310]     ; "LOGO_MOVIE"
0041A651  8B 35 F8 32 4D 00      mov  esi, [0x4D32F8]     ; CIdxRead::GetIntFromKey
0041A657  51                     push ecx
0041A658  8D 4C 24 30            lea  ecx, [esp+0x30]
0041A65C  FF D6                  call esi                 ; GetIntFromKey("LOGO_MOVIE")
0041A65E  66 89 43 28            mov  [ebx+0x28], ax      ; ★ 存成 16 位"影片号"
0041A662  8B 15 14 43 4D 00      mov  edx, [0x4D4314]     ; "OP_MOVIE"
0041A668  52                     push edx
0041A669  8D 4C 24 30            lea  ecx, [esp+0x30]
0041A66D  FF D6                  call esi                 ; GetIntFromKey("OP_MOVIE")
0041A66F  66 89 43 2A            mov  [ebx+0x2A], ax      ; ★ 另一个"影片号"
```

IAT：`0x4D32F8` = `IksBase.dll!?GetIntFromKey@CIdxRead@@QBEHPBD@Z`
（与 §2.2 的 `0x4D32F0 GetStrFromKey` 是同一对接口：一个取字符串、一个取整数）。

数据侧印证（`gadat000.pak#20`，标题配置表）：
```
TITLE      -> dat\gadat032.pak+ptscr00.rat     ← 标题画面本体
TINY       -> dat\gadat032.pak+ptscr01.rat     ← 小标题画面
BGM        -> dat\gadat010.pak+title.wav       ← 标题 BGM
LOGO_MOVIE -> 0                                 ← ★ 影片编号 0
OP_MOVIE   -> 2                                 ← ★ 影片编号 2
```

`0x4D32F8` 是同一族的取整数接口（与 `0x4D32F0 GetStrFromKey` 相邻槽位）。

### 3.4 证据四：**按结局旗标选 TITLE 还是 TINY** —— 与 `\Exit(4)` 的存档副作用对齐

```asm
; 0x41A673 起，逐句标注标志位
0041A673  8B 43 04               mov  eax, [ebx+4]             (不改标志位)
0041A676  8B 88 08 03 00 00      mov  ecx, [eax+0x308]         (不改标志位)  ; save 块
0041A67C  8B 41 3C               mov  eax, [ecx+0x3C]          (不改标志位)  ; ★ flag
0041A67F  85 C0                  test eax, eax                 <<< 写标志位(ZF = flag==0)
0041A681  A1 08 43 4D 00         mov  eax, [0x4D4308]          (不改标志位)  ; ★ 无条件! eax="TITLE"
0041A686  75 05                  jne 0x41A68D                  <<< 读标志位; ZF==0(flag!=0)则跳
0041A688  A1 0C 43 4D 00         mov  eax, [0x4D430C]          (不改标志位)  ; flag==0 → eax="TINY"
0041A68D  8D 54 24 14            lea edx, [esp+0x14]           ; ← 两路汇合点
```

**控制流必须这样读（`0x41A681` 的 `A1` = `mov eax, moffs32`，不修改任何标志位，
所以 `test` 设的 ZF 一直保留到 `0x41A686` 的 `jne`）：**

| `[save+0x308]+0x3C` | ZF | `jne 0x41A68D` | 结果 |
|---|---|---|---|
| **`!= 0`** | 0 | **跳转** → 跳过 `0x41A688` | **`eax = "TITLE"`** |
| **`== 0`** | 1 | 不跳 → 执行 `0x41A688` | **`eax = "TINY"`** |

即 **flag 非 0 ⇒ `TITLE`（`ptscr00.rat`）；flag 为 0 ⇒ `TINY`（`ptscr01.rat`）。**

> ⚠ **本节早先版本把方向写反了**（曾写「旗标为 0 用 TITLE、非 0 用 TINY」）。
> 已按 `target/_flagcheck.py` 的逐字节验证修正。详见 §3.4.2。

### 3.4.1 `n==4` 的完整控制流：**三条状态线**，且 `+0x38` 是串联的公共尾

`target/_cf_420662.py` 逐条标注 fall-through 后确认的**完整**控制流：

```asm
004205FE  83 FB 05               cmp  ebx, 5
00420601  77 5F                  ja   0x420662          ; w004 > 5 → 跳过 +0x3C 那组
00420603  FF 24 9D D4 06 42 00   jmp  [ebx*4+0x4206D4] ; w004 ∈ 0..5
;
; ---- 线 A：+0x3C 的 5 个位（w004 ∈ 1..5）----
0042060A  ... mov edx,[eax+0x3c] / or edx,2    ; w004=1 → bit1
0042061B  ... or [eax+0x3c], edx               ; w004=2 → bit2 (edx=4)
00420629  ... mov edx,[eax+0x3c] / or edx,8    ; w004=3 → bit3
0042063A  ... mov edx,[eax+0x3c] / or edx,0x10 ; w004=4 → bit4
0042064B  ... mov edx,[eax+0x3c] / or edx,0x20 ; w004=5 → bit5
0042065A  89 50 3C               mov  [eax+0x3c], edx
0042065D  E8 5E 54 FE FF         call 0x405AC0          ; 落盘 SAVEDATA
;                          ↓ fall-through（0x42065D+5 == 0x420662，已字节验证）
00420662  8B 85 B4 30 00 00      mov  eax, [ebp+0x30B4] ; ★ 线 B 的入口：w005
00420668  85 C0                  test eax, eax
0042066A  74 19                  je   0x420685          ; w005 == 0 → 什么都不写
; ---- 线 B：+0x38 的 bit1（条件 = w005 != 0）----
0042066C  8B 6D 00               mov  ebp, [ebp]
0042066F  8B 85 08 03 00 00      mov  eax, [ebp+0x308]
00420675  8B 48 38               mov  ecx, [eax+0x38]   ; ★ 是 +0x38，不是 +0x3C
00420678  83 C9 02               or  ecx, 2             ; ★ 只置 bit1
0042067B  89 48 38               mov  [eax+0x38], ecx
00420680  E8 3B 54 FE FF         call 0x405AC0          ; 再次落盘
```

**关键结构（这是本轮对 Lead 指出的修正）：**

`0x420662` **不是**「`w004=0` 专用分支」，而是**所有路径的公共后继**：
- `w004 ∈ 1..5` → 置 `+0x3C` → `call 0x405AC0` → **fall through** 到 `0x420662`
- `w004 == 0` 或 `w004 > 5` → `ja`/跳表直接到 `0x420662`

所以 **`+0x38` 那条线跟 `w004` 无关，它只由 `w005`（`[ebp+0x30B4]`）控制**，
而且**每次 `n==4` 都会经过它**。

| 状态线 | 触发条件 | 目标字段 | 操作 | 是否被 `w004` 影响 |
|---|---|---|---|---|
| A | `w004 ∈ 1..5` | `[save+0x308]+0x3C` | `or` 对应位 | 是 |
| B | `w005 != 0`（`[ebp+0x30B4]`）| `[save+0x308]+0x38` | `or 2`（只 bit1）| **否** |
| C | `0x41A67F` 的 `test` | 读 `+0x3C` 整个 dword | 非 0→`TITLE`，0→`TINY` | 是（间接）|

> **三条线是独立的**：A 写 `+0x3C`，B 写 `+0x38`，C 只读 `+0x3C`。
> `+0x38` 目前**和 TITLE/TINY 的选择无关**（C 不读它）。
> `w005` 的含义、`+0x38` bit1 被谁读 —— **本轮未追，标为未确认（§8.8）**。

#### 3.4.2 ★ `test` 测的是**整个 dword**，不是某一位

`target/_verify3.py` 直接读字节：

```
0x41A67C: 8B 41 3C     mov eax, [ecx+3C]
0x41A67F: 85 C0        TEST EAX, EAX     ← 整 32 位与 0 比较
0x41A686: 75 05        JNE rel8
```

若编译器想测 bit1，会生成 `A8 02`（`test al,2`）或 `F7 C0 02 00 00 00`
（`test eax,2`）。实际字节是 `85 C0`，即 `test eax,eax`。

⇒ **只要 `+0x3C` 有任何一位被置过，`test` 就为真（ZF=0），`jne` 跳走，保留 `TITLE`。**

**由此得到的推论（Lead 提出，我验证后确认成立）：**

`TINY` 出现的前提是 `+0x3C` **整个 dword 为 0**。
而 `+0x3C` 只能被 `or` 累加、**没有任何清零路径**（下节字节扫描确证），
所以 `TINY` 只可能在「**从未有任何一次 `\exit(4)` 走过 `w004 ∈ 1..5`**」的情况下出现。

> ⚠ 但「`+0x3C` 的初值是否为 0」**尚未确证**（§8.7），
> 所以「`TINY` 只在首次进标题时出现」目前是**推论，不是结论**。

#### 3.4.3 `+0x3C` 与 `+0x38` 全二进制**都没有清零路径**

`target/_bytepattern.py` / `_verify5.py` / `_verify6.py` 用**字节模式**穷举
（不依赖反汇编对齐，避开内嵌跳转表导致的失步）：

```
[reg+0x3C]  AND imm8  (83 6x 3C)   2 处 → 0x4A67A0 [ebp+3C],0   0x4A915F [esi+3C],0
[reg+0x3C]  AND imm32 (81 Ax 3C)   0 处
[reg+0x3C]  MOV 0     (C7 4x 3C)   9 处（全部落在别的类上，见下）
[reg+0x38]  AND imm8  (83 6x 38)   3 处 → 0x416DD9 [eax+38],0   0x4A679C [ebp+38],0
                                          0x4A915B [esi+38],0
[reg+0x38]  OR  imm8  (83 4x 38)   0 处
```

**逐一排除这 5 处候选（都验到了具体上下文）：**

| 地址 | 指令 | 为什么不是 save 块 |
|---|---|---|
| `0x4A67A0` | `and [ebp+3C], 0` | 与 `0x4A679C` 的 `and [ebp+38],0` 成对；`0x4A667D` 有 `push ebp; mov ebp,esp`，**`ebp` 是栈帧指针**，`[ebp+0x38]` 是栈上参数。旁边还有 `movsd` 块拷贝。是某个 GDI/DIB 结构。 |
| `0x4A915F` | `and [esi+3C], 0` | 与 `0x4A915B` 的 `and [esi+38],0` 成对；紧邻 `shl eax,4` / `shr eax,2` / `imul ecx,eax`，是**位图跨距/尺寸计算**。 |
| `0x416DD9` | `and [eax+38], 0` | 在 type 1/2 的构造函数区（`0x4164D0` 附近），操作的是那个大对象自己的字段。 |
| `0x44B372` | `mov [edi+3C], 0` | 在 `cmp eax,7` / `jmp [eax*4+0x44BD08]` 的 8 路 switch 里，是另一个类。 |

⇒ **save 块（`[adv+0x308]` 指向的对象）的 `+0x3C` 和 `+0x38`，在整个运行期只有 `or`，没有清零。**

这意味着：

- `\exit(4)` + `w004 = 0` **不等于**「让 flag 变成 0」，
  而只等于「**本次不新增位**」，flag **保留此前的累积值**。
- 所以 `#121`（`w004 = 0`）到底走 `TITLE` 还是 `TINY`，
  **取决于跑到那里时 `+0x3C` 是否已非 0**，这需要动态分析或完整追这个 dword 的
  初值与存档继承关系 —— **本轮未确证，标为未确认（见 §8.7）。**

> **已被推翻的旧结论（必须撤回）：**
> `docs/81` 早先版本写「`#121` 的 `w004=0` ⇒ flag 为 0 ⇒ 用 `TITLE`；
> `#291` 的 `w004=1..5` ⇒ flag 非 0 ⇒ 用 `TINY`」。
> 这里**有两处错**：
> 1. 分支方向反了（见 §3.4 表格）；
> 2. 把「不置位」当成了「置为 0」（见本节）。
>
> 按目前证据，**唯一能确证的是**：
> `#291` 会置位 ⇒ flag 非 0 ⇒ 走 **`TITLE`**（`ptscr00.rat`）。
> `#121` 因为不置位，**结果取决于历史值，未确证**。

### 3.5 第五证：`n=4` 的两处调用点

`target/_exit4_locate.py` 的全库定位（2 处，与 `docs/78` §3 的计数一致）：

**① `gadat001.pak#121`，场景 `IDS1121`，偏移 `0x23D4`**
```
... \BGM(0,020,3,5.0,0) ⏎ \gFade(0,0,5.0) ⏎ \movie(32) ⏎ w004 = 0 ⏎ \exit(4)
    ⏎ >0000->IDS0001 ⏎ } ⏎ :L1190005 ⏎ >11A0->IDS1122
```
`w004 = 0` ⇒ 走 `0x420662` ⇒ **不写 `+0x3C`** ⇒ flag 保留历史值。
**⇒ 走 `TITLE` 还是 `TINY` 未确证**（见 §3.4.2 / §8.7）。

**② `gadat001.pak#291`，场景 `IDS1136`，偏移 `0x17D`**（条目只有 395 字节）
```
IDS1136:{ \movie(32)
  [ flg0791 == 1 ]{ w004 = 1 ⏎ >L11C0001 }
  [ flg0792 == 1 ]{ w004 = 2 ⏎ >L11C0001 }
  [ flg0793 == 1 ]{ w004 = 3 ⏎ >L11C0001 }
  [ flg0794 == 1 ]{ w004 = 4 ⏎ >L11C0001 }
  [ flg0795 == 1 ]{ w004 = 5 ⏎ >L11C0001 }
  @1( ... ) ⏎ w004 = 1 ⏎ >L11C0001
:L11C0001
  [ flg799 == 1 ]{ w005 = 1 } ⏎ w005 = 0 ⏎ \exit(4) }
```
在这里 `w004` **必定 ≥ 1**（5 个 flag 分支各赋 1..5；无 flag 命中时兜底
`@1(...)` 之后的 `w004 = 1`）。`w004 ∈ 1..5` ⇒ 置 `+0x3C` 的某一位 ⇒ **flag 非 0** ⇒
走 **`TITLE`**（`ptscr00.rat`）。

> ⚠ **这一条与早先版本相反**。早先写「`#291` → `TINY`」是**双重错误**
> （方向反 + 把不置位当清零）。修正后：**`#291` → `TITLE`**。
> 这个结论只依赖「`w004 ≥ 1` ⇒ `or` 置位 ⇒ flag 非 0 ⇒ `jne` 跳走 ⇒ 保留 `TITLE`」，
> 每一步都有 §3.4 的机器码支撑，**不依赖 flag 的初值**，所以是稳的。

**跳转目标验证**：`#121` 之后 `>0000->IDS0001`，而 `IDS0001`
（`gadat001.pak#0`）是全局初始化块，结尾 `>0100->IDS0100` 进正文开头。
**⇒ 回到游戏起点的路径。**

> **对 `docs/78` 旧推断的修正仍然成立**：`n=4` 不是「影片收尾所以退出」，
> 而是**切到标题画面 director**；它会条件性播 `LOGO_MOVIE(0)` / `OP_MOVIE(2)`。
> 被修正的只是「条件的方向」和「`w004=0` 的含义」，不影响「切标题画面」这个大方向。

---

## 4. `n=1` → type 5 = **ADV 对话场景**

```
vtable 0x4D3DD8，标签 'ADV_BGM'（被 0x41D05B / 0x41D87C / 0x41F969 引用）
vtable 前指针池（0x4D3D98..0x4D3DD8）：
  SEMICOLON / MAP / PATH / BASE / CHARA / BLOCKNO / MINIFACE / PATH
  PLACE / PATH / ADV_SYS / SPEAKER / BASE / ADV_SND / BGM / ADV_BGM
```

这一串是**标准 ADV 场景所需的资源段全集**（说话人表、立绘、场景名、
MAP、BGM、音效）。构造函数 `0x40E9C0`（`0x1370` 字节，17 个 ctor 里第二大）
会建 `CDS` 音频对象。

### 4.1 引用验证（同 §1.2 的严格标准，`target/_pool5_refs.py`）

这 16 个槽位**全部被代码引用**：

```
SEMICOLON 1次 0x40F894    MAP     1次 0x40F302    PATH    2次 0x40F315,0x411D1C
BASE      1次 0x40F37C    CHARA   1次 0x411FF9    BLOCKNO 1次 0x410FA5
MINIFACE  1次 0x4114CA    PATH    1次 0x4114F3    PLACE   1次 0x41199B
PATH      1次 0x4119CA    ADV_SYS 1次 0x40F278    SPEAKER 2次 0x411702,0x4118CC
BASE      3次 0x40EE40,0x40F259,0x4107AA          ADV_SND 1次 0x40EE61
BGM       1次 0x40EE95    ADV_BGM 1次 0x40EEC0    vtable  2次 0x40E9EB,0x40EB3F
```

**16/16 槽位全被引用，无一是「仅相邻」。** 但见下方局限说明 —— 这 16/16 只
证明「池不是垃圾数据」，不证明「引用者属于 type5」。

> ⚠ **§4.1 的局限（本轮补正）：** 「槽位被引用」只证明**池不是垃圾数据**，
> **不证明引用者属于 type5**。我按 §9.11 的方法补做归属判定后，
> 发现 **`ADV_BGM` 的引用点 `0x40EEC0` 所在的函数 `0x40ED86..0x40FADC`
> 不在 type5 的 vtable 里**（详见 §8.2 的判定表）。
> 所以「`ADV_BGM` 属于 type5」这条**不成立**，本节结论依据的是另外 15 个槽
> （`SPEAKER`/`CHARA`/`PLACE`/`BLOCKNO`/`BGM`/`ADV_SND` 等），那些仍然有效。

### 4.2 定性

`SPEAKER`（说话人）+ `CHARA`/`MINIFACE`（立绘/小头像）+ `PLACE`（场景名）
+ `BGM`/`ADV_SND`（音乐/音效）+ `BLOCKNO`（脚本块号）
= **一整套 ADV 对话演出所需的资源**，这是全库出现频率最高的场景类型。

> **结论：type 5 = 常规 ADV 对话场景。**
> **证据强度：已确证**（15 个资源段名被引用 + 池含完整的 ADV 资源全集
> + `0x40E9C0` 的 `0x1370` 字节构造）。
> **`ADV_BGM` 这个槽不属于 type5（本轮修正，见 §4.1 的局限说明）。**
> 「`ADV_BGM` 到底属于哪个 type」**未确认**。

---

## 5. `n=2` → type 2、`n=3`/默认 → type 1 —— **未确认**

| type | ctor | 分配大小 | vtable 标签 | 判定 |
|---|---|---|---|---|
| 1 | `0x42B620`（与 type 11 共用）| `0x127B0` | 无 | **未确认** |
| 2 | `0x4164D0`（独用）| `0x3ACC` | 无 | **未确认** |

> ⚠ 上一轮脚本报「type 1 和 type 2 共用 ctor `0x4164D0`」是**错的**，
> 已按 case 体原文修正，详见 §6.1。

两者的 vtable 都是 `0x4D387C`（基类）+ 一个派生 vtable
（type 1 → `0x4D45EC`，type 2 → `0x4D415C`）。
它们的 vtable 前面**没有**资源段名指针池，只有通用的
`アプリケーションステータス / メモリ確保 / ファイル入出力 / DirectX / GDI / カーネル / エラー`
这一组**错误类别名**（`0x4D4134..0x4D4158`）——所以无法用 §1 的方法定性。

**卡在哪：**
1. 这两个 type 的派生 vtable 槽 `[0]` 分别是 `0x416600`（type 2）和
   `0x42B620` 之后的实现，体量大得多，且没有资源段名可作锚点。
2. `n=2` 有 25 次调用、`n=3` **全库 0 次**，无法从数据侧反推。
3. 找不到像 `TITLE`/`EYECATCH` 这样能一句话定性的字符串锚点。

**已排除的路径：** 不是 EYECATCH（type 6）、不是标题（type 8）、不是 ADV_BGM（type 5）。

---

## 6. 全部 17 个 type 的汇总表

`0x4061BC` 跳转表实测，index = type-1。**「分配大小 / ctor」两列已逐个回到 case 体原文核对过**
（见 §6.1 的勘误说明），不是沿用上一轮脚本的推断。

| type | case 地址 | 分配大小 | ctor | 资源标签 | 判定 |
|---:|---|---:|---|---|---|
| 1 | `0x405D12` | `0x127B0` | `0x42B620` | — | 未确认 |
| 2 | `0x405D2D` | `0x3ACC` | `0x4164D0` | — | 未确认 |
| 3 | `0x405D58` | `0x24` | `0x418E40` | `HYPHEN` | 未确认 |
| 4 | `0x405D80` | `0x128` | `0x40D970` | `FN_BASE` | 未确认 |
| **5** | `0x405DAB` | `0x1370` | `0x40E9C0` | **`ADV_BGM`** | **ADV 场景+BGM（确证）** |
| **6** | `0x405DD6` | `0x20` | `0x40DF40` | **`EYECATCH`** | **眼捕/过场（确证）** |
| 7 | `0x405DFE` | `0x1C` | `0x40C1D0` | `CHAPTER` | 未确认 |
| **8** | `0x405E51` | `0x4C` | `0x41A2D0` | **`TITLE`/`TINY`/`LOGO_MOVIE`/`OP_MOVIE`** | **标题画面（确证）** |
| 9 | `0x405E79` | `0x188` | `0x412E30` | `PATH` | 未确认 |
| 10 | `0x405EA4` | `0x20` | `0x413510` | `BAR` | 未确认 |
| 11 | `0x405E26` | `0x127B0` | `0x42B620` | — | 未确认 |
| 12 | `0x405EF4` | `0x38` | `0x414930` | — | 未确认 |
| 13 | `0x405F09` | `0x38` | `0x414930` | — | 未确认 |
| 14 | `0x405F2A` | `0x9C` | `0x40C680` | — | 未确认 |
| 15 | `0x405ECC` | `0x34` | `0x40A8C0` | `BGM2` | 未确认 |
| 16 | `0x405F4E` | `0x1C` | `0x412740` | `MENU` | 未确认（很可能 = 菜单）|
| 17 | `0x405F6F` | `0x18` | `0x40E550` | `GAMEOVER` | 未确认（很可能 = 游戏结束）|

> type 16 `MENU`、type 17 `GAMEOVER` 有很强的名字暗示，但我**没有**做
> 「引用点 + 数据段资源」双重验证，所以只标「很可能」，不算确证。

### 6.1 ★ 勘误：type 1 与 type 11 共用 ctor `0x42B620`，不是 type 1/2 共用

上一轮脚本（`_dir_map.py`）报「type 1 和 type 2 共用 ctor `0x4164D0`」、
「type 1 和 type 11 共用 `0x42B620`」，**这个配对是错的**。回到 case 体原文：

```asm
; ---- type 1, case 0x405D12 ----
00405D12  68 B0 27 01 00         push 0x127B0
00405D17  E8 24 D4 FF FF         call 0x403140        ; operator new
00405D1C  83 C4 04               add  esp, 4
00405D1F  89 44 24 18            mov  [esp+0x18], eax
00405D23  C6 44 24 58 01         mov  byte [esp+0x58], 1     ; ★ RAII 标记 = 1
00405D28  E9 0F 01 00 00         jmp  0x405E3C          ; ★ 跳到共享尾，不是直接 call
...
; ---- type 11, case 0x405E26 ----
00405E26  68 B0 27 01 00         push 0x127B0
00405E2B  E8 10 D3 FF FF         call 0x403140
00405E30  83 C4 04               add  esp, 4
00405E33  89 44 24 18            mov  [esp+0x18], eax
00405E37  C6 44 24 58 08         mov  byte [esp+0x58], 8     ; RAII 标记 = 8
00405E3C  85 C0                  test eax, eax                 ; <== type 1 从 0x405D28 jmp 到这里
00405E3E  0F 84 4C 01 00 00      je   0x405F90
00405E44  55                     push ebp
00405E45  8B C8                  mov  ecx, eax
00405E47  E8 D4 57 02 00         call 0x42B620              ; ★ ctor
00405E4C  E9 41 01 00 00         jmp  0x405F92
```

**结论：type 1 与 type 11 共用分配大小 `0x127B0` 和构造函数 `0x42B620`，
只是 RAII 标记字节不同（1 vs 8）。**
type 2 才是独立的：`0x3ACC` + `0x4164D0`。

```asm
; ---- type 2, case 0x405D2D ----
00405D2D  68 CC 3A 00 00         push 0x3ACC
00405D32  E8 09 D4 FF FF         call 0x403140
00405D3A  89 44 24 18            mov  [esp+0x18], eax
00405D3E  85 C0                  test eax, eax
00405D40  C6 44 24 58 02         mov  byte [esp+0x58], 2
00405D45  0F 84 45 02 00 00      je   0x405F90
00405D4B  55                     push ebp
00405D4C  8B C8                  mov  ecx, eax
00405D4E  E8 7D 07 01 00 00      call 0x4164D0              ; ★ ctor
```

> **这就是「线性扫描会失步」的又一个实证**：type 1 走的是 `jmp` 到共享尾，
> 而不是在 case 体内直接 `call ctor`。脚本若在 case 体内找 ctor，
> 会把「上一个 case 落下来的指令」误认成本 case 的。
> 教训同 §9.1：**必须跟着控制流走，不能按地址区间切。**

---

## 7. `\exit(n)` → 画面 的最终答案

| `\exit(n)` | 全库次数 | type | 建的是哪一屏 | 证据强度 |
|---|---:|---|---|---|
| 1 | 26 | 5 | ADV 场景（16 个资源段全集）| 已确证 |
| 2 | 25 | 2 | **未确认** | 映射确证，语义未确认（§8.1 有两条可行路线）|
| 3 | 0 | 1 | **未确认**（数据 0 次）| — |
| **4** | **2** | **8** | **标题画面（`ptscr00/01.rat` + Logo/OP 影片）** | **已确证（五证）** |
| **5** | **54** | **6** | **眼捕/过场 CG（`EyeCatch.tbl`、`cescrNN.rat`）** | **已确证（三证）** |

**`n` 是「下一屏用哪个画面层」的选择码 —— 这句话现在有了具体内容：**
`n=4` 切标题、`n=5` 放过场、`n=1` 回 ADV。

### 7.1 `n=4` 内部的 TITLE / TINY 选择（修正后的准确表述）

```
\exit(4)
  ├─ 一级 handler (0x4205FC)：
  │    w004 ∈ 1..5  → or [save+0x308]+0x3C, 对应位  → 落盘 SAVEDATA
  │    w004 == 0    → 不碰 +0x3C（只可能写 +0x38）   → 落盘 SAVEDATA
  └─ 二级 (0x423686: mov ecx,8) → type 8 → 标题画面 director
                                 └─ vtable[1] 读 +0x3C：
                                      != 0 → "TITLE" (ptscr00.rat)
                                      == 0 → "TINY"  (ptscr01.rat)
```

| 调用点 | `w004` | 对 `+0x3C` 的作用 | 结果 |
|---|---|---|---|
| `gadat001.pak#291` (`IDS1136`) | **必 ≥ 1** | `or` 置位 | **flag 非 0 ⇒ `TITLE`** ✅ 确证 |
| `gadat001.pak#121` (`IDS1121`) | `0` | **不写** | 取决于历史值 ⇒ **未确证**（§8.7）|

> 注意：`+0x3C` **没有清零路径**（§3.4.2 字节扫描确证），
> 所以「`w004 = 0`」绝不等于「flag = 0」。

---

## 8. 未确认项（明写，含卡点）

1. **type 1 / 2（`n=2`、`n=3`）是什么画面。**
   卡点：两者的派生 vtable 前都**没有**资源段名指针池（只有通用错误类别名），
   体量大且无字符串锚点；`n=3` 数据 0 次无法反推。**未确认。**
   （勘误：type 2 用 `0x4164D0`，type 1 与 type 11 共用 `0x42B620`，见 §6.1。）
2. **type 3/4/7/9..17 各自的语义。** 只有名字（`HYPHEN`/`FN_BASE`/`CHAPTER`/
   `PATH`/`BAR`/`BGM2`/`MENU`/`GAMEOVER`），**未做引用点+数据双重验证**。
3. **`LOGO_MOVIE(0)` / `OP_MOVIE(2)` 这两个编号怎么映射到实际影片文件。**
   已确证它们是 `CIdxRead::GetIntFromKey` 取出的整数并存入对象 `+0x28`/`+0x2A`，
   **影片文件在哪、怎么播** 未追。**未确认。**
4. **`0x4D330C`（type 5/6/8 共用的那个调用）的确切函数名。**
   `target\cur_iat.py` 对它返回占位符，未能解析成符号名。
   （`0x4D32F8` 已确认 = `CIdxRead::GetIntFromKey`，不再是未确认项。）
5. **`+0x3C` 的 5 个位（2/4/8/0x10/0x20）分别代表什么。**
   已确证 `n=4` 会按 `w004∈1..5` 用 `or` 置位、type 8 只判「是否非 0」选
   `TITLE`（非 0）/`TINY`（为 0），但**每个位单独的语义**未追
   （需要找其他读 `+0x3C` 的点，字节扫描已确认**没有**清零点，见 §3.4.2）。
6. **director 对象建好后存在哪、谁每帧驱动它。**
   `0x405C70` 按 type 建对象后，对象指针的去向没有追到。
   我试过扫 `[reg+0x2FC]` 形式的指令，只命中 `0x46ABC0`，但那个函数附近有
   `fsin`/`fcos` 三角函数运算，属于**另一个 3D 结构体的同名偏移**，
   是假阳性，不能采用。**未确认。**
   → 这一项不影响 §3 的结论（`TITLE`/`EYECATCH` 的段名读取在
   `vtable[1]` 实现里是自洽的），但**影响「每帧何时切画面」的实现细节**。
7. ★ **`#121`（`w004 = 0`）到底走 `TITLE` 还是 `TINY`。**
   所以结果取决于跑到 `#121` 时 `+0x3C` 的历史累积值。
   → `#291` 不受影响（`w004 ≥ 1` 必置位 ⇒ 必走 `TITLE`，不依赖初值）。
8. ★ **`[save+0x308]+0x3C` 的初值（新存档时是否为 0）。** —— 这是 §8.7 的前提。
   本轮**静态方法全部失败**，失败点明确记录：
   - `mov [reg+0x308], r32` 全库 12 处（字节扫描，`target/_savealloc.py`），
     逐一验上下文后**没有一处是「分配并填充 `+0x3C`」**：
     `0x403B01`/`0x403CCB` 是**释放后置空**（先 `call 0x403300`=free，再置 `ebx`=0）；
     `0x432DAA` 是 `[esi+0x308] = [esi+0x2d4]>>1 + 2`，是个**计数/步长**，
     后面紧接 `lea ecx,[eax+eax*8+0x24] / shl ecx,2` 算数组大小，与 AdvScene 无关；
     其余 9 处同属别的类（`0x46AC02` 附近有 `fsin/fcos`）。
   - 反推 `[adv+0x308]` 的写入者失败 ⇒ 找不到 save 块的真实分配点。
   - **未确认。** 下一步该查：`[adv+0x308]` 的 `adv` 从哪个函数来
     （即 `0x4205E2` 里 `[ebp]` 的 `ebp` 是什么），从 AdvScene 构造函数
     （`0x42B620`/`0x432xxx` 区）反查它为何赋 `+0x308`。或用调试器直接看新存档。
9. ★ **`w005`（`[ebp+0x30B4]`）是什么，`+0x38` bit1 被谁读。**
   §3.4.1 已证 `w005 != 0` ⇒ `or [save+0x308]+0x38, 2`（每次 `n==4` 都经过这条线）。
   但 `w005` 的语义、以及**谁读 `+0x38`** 未追。**未确认。**
   → 下一步：字节扫 `[reg+0x38]` 的 `test`/`and` 读点，对照 `w005` 的 282 处写入之一。
10. ★ **`[ebp+0x25A4]`（路 B 的目标）没有直接写点。**
    `target/_verify4.py`/`_verify5.py`/`_verify7.py` 穷举了全部存取形式，结果：
    ```
    66 89 xx A4 25 00 00   MOV [r+25A4], AX     → 0 处
    89    xx A4 25 00 00   MOV [r+25A4], r32    → 0 处
    88/8A                  MOV byte [r+25A4]    → 0 处
    C7 /0                  MOV [r+25A4], imm32  → 0 处
    66 C7 /0               MOV word [..], imm16 → 0 处
    8D /r                  LEA r32, [r+25A4]    → 0 处（连取地址都没有）
    读点：66 8B / 8B        只有 0x42366D / 0x42367D 两处（都在 n 分派里）
    ```
    **⇒ `+0x25A4` 是「只读、无直接写点」的字段。** 这有两种可能：
    (a) 被更大范围的整块清零/块拷贝写入（未定位到）；
    (b) 它其实不是独立字段，而是某个数组/结构体的一部分，从别的偏移写。
    **未确认。** 附带发现：相邻的 `+0x25A0` 同样无写点（只有 `0x428883` 一处读，
    且与 `[esi+0x259C]` 配对比较，看起来是**鼠标/坐标**，不是 payload）。
    → 这使**路 B 的成本高于我原先估计**，§8.1 已按实情调整。

11. ★ **入口 ②（`0x40529C`）的调用者未找到。**
    它既无 `e8` 直接调用者，地址也不在任何 `.rdata` 指针表里（§11.3）。
    可能通过 `call [reg+disp]` 动态派发，或是某 vtable 槽的内联副本。
    **未确认。** 但不影响 §11 的结论 —— 「它会 `call 0x405C70`」是字节确证的。
    → 下一步：扫 `call [reg+0x??]` 形式的间接调用，或从
    `0x4D36C0` 那张 46 槽 vtable 逐个比对函数体。

12. ★ **`0x4D43DC` 的 20 条「模式名→值」表的确切用途。**
    §8.2 已确证：`0x41B240` 查它、唯一调用方是 `0x4054FE`（入口 ② 的
    `ENTRY` 键解析）。但「这张表代表游戏模式还是别的枚举」**未确认**。
    已知它的值与 director type 冲突（`eyecatch=5` vs type5=ADV）。
    → 下一步：查 `BASE` 段 `ENTRY` 键的**实际数据值**（是 `title`？`adv`？），
    再对照 `0x4D43DC` 表反推它期望的是什么编号。

13. ★ **`ENTRY` 键在真实数据里存的是什么、`BASE` 段配置长什么样。**
    入口 ② 依赖它决定首个 director。**本轮未查数据侧**（只查了代码侧）。
    → 下一步：复用 `_dump_sections.py` 的方法 dump `BASE` 段，
    看 `ENTRY` 的值域是否落在 20 条表的名字里。

---

## 8.1 「下一步该查什么」—— 给 `n=2` / `n=3` 留的活路（不是死路）

Lead 问：type 1/2 除了「vtable 前没有资源段名池」之外，还有没有办法？
**有，两条，都可行：**

### 路 A：从数据侧反推（25 处 `\exit(2)` 的上下文）

`n=2` 全库 25 次，`n=3` 0 次。把 25 处的**前后文**拉出来，
看它们是出现在「ADV 对话中间」还是「场景切换处」，就能反推 type 2 是不是 ADV 类。

- **具体做法**：`target/_exit_cases.py` 已有 dump 代表性上下文的能力，
  改成「枚举全部 25 处 + 每处前后各 400 字节 + 记录所在场景 ID / 最近的
  `\Speaker` `\Face` `\BGM` `\gFade` 指令」，做频次统计。
- **判据**：如果 25 处里绝大多数紧跟在 `\BGM`/`\gFade` 之后、且**不含** `\Speaker`，
  说明它是「非对话型的画面层」（更像菜单/演出）；如果和 `\exit(1)` 的上下文分布接近，
  则可能是 ADV 的另一个变体。
- **成本**：低（纯脚本，半小时内）。
- **可信度**：中等 —— 只能给「倾向」，不能像 §2/§3 那样给确证。**必须标注为推断。**

### 路 B：追 `[ebp+0x25A4]` 这个 16 位 payload（**本轮试过，成本比预估高**）

`n==2` 和 `n==5` 的分支里都有 `mov ax, word [ebp+0x25A4]`，
存进 `[adv+0x31C+0xC]`（请求结构第 4 个 dword）。

**本轮实际尝试的结果（诚实记录）：**

```
读点：0x42366D  MOV AX, [ebp+25A4]     ← n==2 分支
      0x42367D  MOV AX, [ebp+25A4]     ← n==5 分支
写点：全部形式穷举 = 0 处（见 §8.10）
```

**`+0x25A4` 没有任何直接写入点**，连 `lea` 取地址都没有。这推翻了我原先
「它是单一来源字段、好追」的判断 —— 它更像是被**整块清零或块拷贝**间接写入的，
或者根本不是独立字段。**所以路 B 的第一步（「反查谁写 `+0x25A4`」）就走不通。**

**修正后的路 B 建议（换个入口）：**

1. **从请求结构的消费端反推**（比从 payload 反推容易）：
   `[adv+0x31C]` 是 4 个 dword 的请求结构，`0x404B20` 会读它并 `call 0x405C70`
   按 type 建对象。**关键问题：`0x405C70` 建完对象后，有没有把 payload
   `[req+0xC]` 传给构造函数？** 如果传了，payload 的用途就在对象里，
   可以直接顺着看（这条路我在 §8.6 卡住过，但那是查对象「存到哪」，
   不是查 payload「传没传」，值得重试）。
2. **`0x405C70` 入口处的 `push ebp` / `push esi` 是否带 payload**：
   18 路跳转表各 case 里都是 `push <size> / call new / mov ecx,eax / call <ctor>`，
   **注意 type 8 的 case（`0x405E6C`）有 `push ebp`** —— `ebp` 很可能就是 payload。
   这可以直接静态确认。
3. 若确认 payload 传进了 ctor，再去该 ctor 里看它存到哪个字段、被谁用。

**这条路仍然可行，但第一步要从 `0x405C70` 的传参看起，不是从 `+0x25A4` 看起。**

### 路 A'：另一条更省力的交叉验证

`n=2` 有 25 次。**不必逐处看上下文**，只需统计一件事：
这 25 处的**所在场景**是否与 `\exit(1)`（type 5 = 已确证 ADV）**重叠**。
- 若完全不重叠 ⇒ type 2 是**非 ADV** 的画面层（菜单/演出/标题类）。
- 若大量重叠 ⇒ type 2 是 ADV 的另一种变体。
- 脚本：复用 `_exit4_locate.py`，把正则换成 `\exit(2)`，输出场景 ID 集合即可。
- **成本：很低（一次跑完）。可信度：中等（只能给倾向）。**

### 建议顺序（按实际成本重排）

1. **先做路 A'**（最便宜，一次脚本出结果，能立刻排除一半可能）
2. **再做路 B 的修正版**（从 `0x405C70` 的传参看起，不做 `+0x25A4` 的写入反查）
3. `+0x3C` 初值 / `w005` / `+0x38` 读点（§8.8、§8.9）—— 需要动态调试或
   找到 `[adv+0x308]` 的真实分配点，静态成本高，建议放到最后

---

## 8.2 ★ 本轮新发现：一张 20 条的「模式名 → 值」表（与 §2/§4 编号冲突，如实记录）

`target/_table_verify.py` 在 `0x4D43DC` 发现一张 **8 字节/条 × 20 条**的表，
条目 = `[值 dword, 名字符串指针]`：

```
0x4D43D4  [-1] 值=0x4E1874  名='adv'          ← 注意这一条是前半部分
0x4D43DC  [ 0] 值=1         名='slg'
0x4D43E4  [ 1] 值=2         名='slg_result'
0x4D43EC  [ 2] 值=3         名='dialog'
0x4D43F4  [ 3] 值=4         名='map'
0x4D43FC  [ 4] 值=5         名='eyecatch'
0x4D4404  [ 5] 值=6         名='chaptertitle'
0x4D440C  [ 6] 值=7         名='title'
0x4D4414  [ 7] 值=8         名='movie'
0x4D441C  [ 8] 值=9         名='param'
0x4D4424  [ 9] 值=10        名='new'
0x4D442C  [10] 值=11        名='load'
0x4D4434  [11] 值=12        名='save'
0x4D443C  [12] 值=13        名='config'
0x4D4444  [13] 值=14        名='appendix'
0x4D444C  [14] 值=15        名='menu'
0x4D4454  [15] 值=16        名='gameover'
0x4D445C  [16] 值=17        名='ending'
0x4D4464  [17] 值=18        名='test'
0x4D446C  [18] 值=19        名=''（空串）
0x4D4474  [19] 值=0         名='exit'
```

**用法（已确证，`0x41B240`）**：这是一个 **字符串→值 的线性查表函数**，
逐条 `strcmp`，命中返回 `[edi*8+0x4D43DC]` 的值。
它**唯一的调用方**是 `0x4054FE`（`target/_second_path.py` 全库扫描）。

### ★ 但这张表**不能**直接对应 §2/§4 的 director type —— 存在两处硬矛盾

| 表的说法 | `docs/81` 已确证的 | 矛盾 |
|---|---|---|
| 值 5 = `eyecatch` | type5 的资源段名引用是 `ADV_BGM` | 名字不同 |
| 值 6 = `chaptertitle` | type6 的资源段名引用是 `EYECATCH`（3/3 引用落在 `type6 vtable[1]`）| 名字不同 |

**我做了归属判定（`target/_resolve_conflict.py`，逐函数求起止地址）**：

```
EYECATCH(槽 0x4D3C30) 的三处引用  0x40E188 / 0x40E1DA / 0x40E1EF
  → 全部落在  type6 vtable[1] (0x40E0B0..0x40E39A)   3/3 ✓

ADV_BGM (槽 0x4D3DD4) 的唯一引用  0x40EEC0
  → 落在 0x40ED86..0x40FADC 这个大函数内
  → ★ 该函数【不在】type5 vtable 的任何槽里（type5 槽为
     0x40EB00/0x40EB70/0x40C280/0x410A30/0x41AB60/0x413610/0x412720/0x4126F0）
  → ★ 也不是被直接 call 的（全库无 `e8` 指向它）
```

**⇒ 结论（这是对 §4 的重要限定）：**
- **type6 = `EYECATCH`：成立**（3/3 引用都在 type6 的虚函数内，最硬的归属证据）。
- **type5 = `ADV_BGM`：这条证据不成立。** 读 `ADV_BGM` 的函数**不属于 type5**。
  §4 的「16/16 引用验证」只证明了「`ADV_BGM` 槽确实被引用」，
  **没有验证「引用者属于 type5」** —— 这是我上一轮的逻辑缺口，本轮补上并撤回。
- 两套编号**不是同一个枚举**：字符串区不同（表用 `0x4E2644..0x4E26E8`，
  资源段名用 `0x4E2300`/`0x4E2600`/`0x4E2318`），值是 `1..19,0`（含 19 和 0），
  而 director type 只接受 `1..18`（`0x405D02` 的 `cmp eax,0x11` 在 `dec eax` 之后）。

**这张表到底是什么，尚不能定性** —— 但它的**命名规律**（`adv/slg/dialog/map/
eyecatch/chaptertitle/title/movie/param/new/load/save/config/appendix/menu/
gameover/ending/test/exit`）与「游戏模式」高度吻合，且 `adv`、`exit` 两条
分别对应 `docs/78` 的主场景与 `\Exit` 本身，**极可能是「游戏模式枚举」而非
「director type 枚举」**。**标为未确认（§8.11），不做进一步推断。**

> **方法学（本轮最重要的一条，已加入 §9）：**
> 「某段资源名被引用」**不等于**「它属于我认定的那个 type」。
> 必须把**引用点地址**与该 type 的 **vtable 函数区间**做归属判定。
> 我上一轮漏了这一步，导致 §4 的结论建立在未验证的归属上。

---

## 9. 本轮方法学教训（写给后面的人）

1. **`test` + `jne` + 「先无条件 `mov` 再条件覆盖」是编译器生成的常见形态。**
   读这种代码必须**逐句标注「无条件还是条件」**，不能因为 `mov A` 出现在 `jne` 前面
   就以为 A 是条件分支。以 §3.4 为例：
   ```asm
   0041A67F  85 C0            test eax, eax      ; 写 ZF
   0041A681  A1 08 43 4D 00   mov  eax, [TITLE]  ; ★ 无条件执行！A1 不改标志位
   0041A686  75 05            jne  0x41A68D      ; ★ 真正的条件在这里
   0041A688  A1 0C 43 4D 00   mov  eax, [TINY]   ; 只有不跳才执行
   ```
   `0x41A681` 是无条件执行的，真正的条件是 `0x41A686` 的 `jne`。
   **判断要点：`mov`（含 `A1` 这种 `moffs32` 形式）不修改标志位，
   所以 `test` 设的 ZF 会一路保留到 `jne`。**
   我第一版把方向读反了，就是因为没做这一步。
   验证方法：`target/_flagcheck.py` 会逐句打印「是否写标志位 / 是否读标志位」。

2. **「`or` 置位」不等于「`mov` 赋值」—— 别把「不置位」当成「置为 0」。**
   `\exit(4)` 在 `w004==0` 时**一条指令都不写** `+0x3C`（走 `0x420662`），
   而字节扫描证明全二进制**没有**对 save 块 `+0x3C` 的清零路径（§3.4.2）。
   所以 `w004=0` 只表示「本次不新增位」，flag 保留历史累积值。
   **看到 `or [mem], imm` 这种置位操作，必须反问「那谁清零？」并去证明。**

3. **线性反汇编在数据密集区会失步。** 本轮第一版 `_dir_name.py` 从 case 起点扫固定长度，
   越界扫进邻居函数，把 `0x4D387C`（基类 vtable）当成本 case 的。**改成「切到第一个 `ret`」后修正。**

4. **但「切到第一个 ret」也不够 —— 必须跟着控制流走。**
   §6.1 的 type 1 就是反例：它的 case 体里**没有** `call ctor`，
   而是 `jmp 0x405E3C` 到与 type 11 共享的尾段才调 `0x42B620`。
   按地址区间找 ctor 必然错。**要么跟 `jmp`，要么回原文逐条读。**

5. **`vt[-4]` 不是 RTTI。** 这个 exe 的 vtable 前面是**资源段名指针池**，
   而且 `vt-4` 恰好落在池子的最后一个槽（往往是 `BGM` 或 `エラー`），
   单独读它必然误判。**要读整片池子。**

6. **「紧邻」不等于「被使用」。** 我专门写了 `_pool_refs.py` / `_pool5_refs.py`
   统计每个槽位的代码引用次数，确认 `TITLE`/`EYECATCH`/`ADV_BGM` 等
   **真的被引用**，才敢下结论。这一步是本次结论可信的根本原因。

7. **vtable 槽 `[0]` 通常是删除析构函数，不是业务逻辑。**
   我一开始把 `0x41A350`/`0x40DF70` 当成 update 函数去读，
   结果读到的是「析构 + 可选 free」。**业务逻辑要看 `[1]` 及以后。**

8. **`[reg+disp32]` 的扫描必须看函数上下文。**
   `0x46ABC0` 那处 `[eax+0x2FC]` 就是纯粹的同偏移假阳性（附近有 `fsin`/`fcos`）。
   只看 disp32 相等就下结论，会得出完全错误的生命周期图。

9. **穷举清零点时，用字节模式而非反汇编线性扫描。**
   第一次我用 capstone 线性扫 `.text` 找 `[reg+0x3C]` 的写操作，
   结果两段查询都返回空 —— 因为 `.text` 里有内嵌跳转表，线性反汇编会失步。
   改用 `target/_bytepattern.py` 直接匹配指令字节编码
   （`83 6x 3C` = `and [r+3C],imm8`、`C7 4x 3C` = `mov [r+3C],0` 等），
   不依赖对齐，才穷举干净。**要证明「某操作不存在」，这种穷举比抽样可靠。**

10. **上一轮的「影片收尾→回标题」推断方向对、机制错。**
    不要因为结论「大致对」就停止验证——机制搞错会导致实现做错
    （比如去等影片播完，而实际该做的是切标题画面）。

11. ★ **「某资源段名被引用」≠「它属于我认定的那个 type」。**
    必须把**引用点地址**与该 type 的 **vtable 各槽函数区间**做归属判定。
    做法：把 vtable 每个槽的函数起止算出来（线性反汇编到第一个 `ret`），
    再看引用点落在哪个区间。
    §4 的 `ADV_BGM` 就是这样被推翻的：引用点 `0x40EEC0` 落在
    `0x40ED86..0x40FADC`，而 type5 的槽是
    `0x40EB00/0x40EB70/0x40C280/0x410A30/0x41AB60/0x413610/0x412720/0x4126F0`
    —— **一个都不包含它**。对照组 `EYECATCH` 三处引用**全部**落在
    `type6 vtable[1]` 内，所以那条结论反而被加强了。
    **这个判定成本很低（一个函数就能做完），但能挡掉整类错误。**

12. ★ **发现两张「看起来一样」的名字表时，先比字符串地址区间。**
    `0x4E2644..0x4E26E8`（20 条模式表）与 `0x4E2300`/`0x4E2600`/`0x4E2318`
    （资源段名）是**两组不同数据**，虽然都含 `title`/`eyecatch` 这类词。
    比地址区间就能立刻确认「这是两套独立枚举」，避免把两套编号硬对上。

---

## 10. 复用探针：`n` → type 的跳转表（本轮字节复验）

`\Exit` 一级 handler 的分派表在 **`0x4237A0`**（`index = n-1`，6 项）。
本轮用**原始字节**重读了一次（`target/_resolve_conflict.py` 同款读法），
避免依赖反汇编器的表长度推断：

```
0x4237A0  dword[0] = 0x0042365F   ; n=1
0x4237A4  dword[1] = 0x00423666   ; n=2
0x4237A8  dword[2] = 0x0042368D   ; n=3
0x4237AC  dword[3] = 0x00423686   ; n=4
0x4237B0  dword[4] = 0x00423676   ; n=5
0x4237B4  dword[5] = 0x90909090   ; 填充（nop×4）⇒ 表只有 5 项，n∈1..5
```

各 case 首条指令（逐条确认）：

```asm
n=1  0x42365F  mov ecx, 5   ; → type 5  (ADV 对话场景)
n=2  0x423666  xor eax,eax
     0x423668  mov ecx, 2   ; → type 2
     0x42366D  mov ax, [ebp+0x25A4]   ; payload（16 位，无写点，见 §8.10）
n=3  0x42368D  mov ecx, 1   ; → type 1
n=4  0x423686  mov ecx, 8   ; → type 8  (TITLE/TINY)
n=5  0x423676  xor eax,eax
     0x423678  mov ecx, 6   ; → type 6  (EYECATCH)
     0x42367D  mov ax, [ebp+0x25A4]   ; payload
```

> **`n=6` 不在表内** —— `0x4237B4` 是 `90 90 90 90`（`nop`）。
> 这坐实了「`\Exit` 只支持 `n ∈ 1..5`」，也就是全库统计里只会出现 1/2/3/4/5
> 的原因（实际数据：5×54、2×25、1×26、4×2，`n=3` 为 0 次）。

---

## 11. ★ 进入 director 的全部入口（对实现有直接价值）

**关键前提已穷举干净：`0x405C70` 是唯一的 director 创建函数**
（它按 `[req+0]` 的 type 走 18 路跳转表 `0x4061BC` 建对象，见 §6）。

所以「进入 director 的入口」≡「**谁调用 `0x405C70`**」。
用字节模式扫全 `.text` 的 `e8 rel32`（`target/_entrances.py`）：

```
call 0x405C70 的全部站点（恰好 2 处）：
  0x00404CD9      ← 入口 ①（\Exit 路径）
  0x00405517      ← 入口 ②（ENTRY 键路径）
```

**没有第三处。** 两个入口都在 `0x404xxx`..`0x405xxx` 这一片，且**上游没有直接
`e8` 调用者** —— 说明它们都是**通过 vtable 间接调用**的（见 §11.3）。

---

### 11.1 入口 ①：`\Exit` 驱动（消费 pending 请求）

函数入口 **`0x404B20`**（在 AdvScene vtable `0x4D36C0` 的 **`[+0xA0]`** 槽里，
即第 41 个槽 —— 见 §11.3）。

```asm
00404B20  sub  esp, 0x14
00404B27  mov  edi, ecx                 ; this = AdvScene
00404B29  xor  ebp, ebp                 ; ebp = 0
00404B2B  mov  ecx, [edi+0x31c]         ; ★ 请求结构基址
00404B31  lea  eax, [edi+0x31c]
00404B37  cmp  ecx, ebp
00404B39  jne  0x404CAA                 ; ★ req != 0 → 走「消费」分支
00404B3F  test byte [edi+0x344], 1      ; ★ pending 标志 bit0
00404B46  je   0x404C84                 ; 未 pending → 什么都不做
00404B4C  cmp  dword [edi+0x314], ebp
00404B52  je   0x404C84
...
; ---- 消费分支 0x404CAA ----
00404CAA  mov  ecx, eax                 ; eax = &req
00404CAC  mov  edx, [ecx]               ; req[0] = type
00404CAE  mov  [esp+0x14], edx          ; → 复制到栈上临时结构
00404CB2  mov  edx, [ecx+4]
00404CB5  mov  [esp+0x18], edx
00404CB9  mov  edx, [ecx+8]
00404CBC  mov  [esp+0x1c], edx
00404CC0  lea  edx, [esp+0x14]
00404CC4  mov  ecx, [ecx+0xc]            ; req[0xC] = payload
00404CC7  push edx                      ; ← 参数：栈上的 req 副本
00404CC8  mov  [esp+0x24], ecx
00404CCC  mov  ecx, edi
00404CCE  mov  dword [eax], ebp         ; ★ 清空原 req[0]
00404CD0  mov  dword [eax+4], ebp
00404CD3  mov  dword [eax+8], ebp
00404CD6  mov  dword [eax+0xc], ebp     ; ★ 清空原 req[3]
00404CD9  call 0x405C70                 ; ★★ 创建 director
00404CDE  cmp  eax, ebp
00404CE0  jne  0x404CF1
00404CE2  mov  ecx, [esp+0x28]
00404CE6  mov  eax, [edi]
00404CE8  push ecx
00404CE9  mov  ecx, edi
00404CEB  call dword [eax+0x94]         ; 失败回调（AdvScene vtable[+0x94]）
```

**语义**：每帧检查 `[adv+0x31C]` 是否有非空请求结构（由 `\Exit` 的
`0x4237A0` 分派 + `0x423694` 填充，见 §10）；有则**复制→清空→建对象**。

> **这就是 `\Exit(n)` 的落地机制**：`\Exit` 只负责**填请求结构**，
> 真正建 director 是 `0x404B20` 在**下一帧**做的。
> ⇒ 实现上「`\Exit` 立即切模式」是错的，应该是「置位 → 下一帧生效」。

---

### 11.2 入口 ②：`ENTRY` 键驱动（启动时决定首个模式）

函数体 **`0x40529C` .. `0x405539`**（`ret` 在 `0x405539`）。
**这个函数一眼看上去像两段，实际是一个函数** —— 我用 `ret` 边界确认过。

```asm
; ---- 第一段：读 PARAM 段 ----
0040529C  mov  eax, [0x4D3668]         ; "BLANK"
004052A1  mov  ecx, [ebp+0x340]
004052B5  call [0x4D32F0]              ; CIdxRead::impl_GetStrFromKey
...
004053DB  mov  eax, [0x4D3640]         ; ★ "PARAM"  段名
004053E7  call [0x4D3314]              ; OpenSection("PARAM")
004053F1  mov  ecx, [0x4D3658]         ; ★ "NUM_HEROINES" 键名
004053FE  call [0x4D32F8]              ; GetIntFromKey
00405404  mov  ebx, eax
00405406  test ebx, ebx
00405408  jne  0x40540F
0040540A  mov  ebx, 5                  ; ★ 读不到 → 默认 5
;
; ---- 第二段：检查 pending 标志 ----
00405496  mov  cl, byte [ebp+0x344]    ; ★ 同一个 pending 标志
0040549C  xor  edi, edi
004054A0  test cl, 1
004054A3  jne  0x405590                ; 已 pending → 走另一分支（不覆盖）
;
; ---- 第三段：ENTRY 键 → 解析成 type ----
004054A9  mov  ecx, [ebp+0x340]
004054AF  lea  esi, [ebp+0x31C]        ; ★ req 结构
004054BA  mov  dword [esi], 8          ; ★★ 先硬编码 type = 8
004054C0  mov  [ebp+0x320], eax        ; =1
004054C6  mov  [ebp+0x324], eax        ; =1
004054CC  mov  edx, [0x4D3634]         ; ★ "BASE"  段名
004054D3  call [0x4D3314]              ; OpenSection("BASE")
004054D9  test eax, eax
004054DB  je   0x405514                ; 打不开 → 保留 type=8
004054DD  mov  edx, [0x4D3654]         ; ★ "ENTRY" 键名
004054F3  call [0x4D32F0]              ; GetStrFromKey("ENTRY") → 字符串
004054F9  cmp  eax, edi
004054FB  je   0x405514                ; 没有该键 → 保留 type=8
004054FD  push eax
004054FE  call 0x41B240                ; ★★ 字符串 → 值（20 条表查表，§8.2）
00405503  add  esp, 4
00405506  cmp  eax, edi
00405508  je   0x40550E
0040550A  mov  [esi], eax              ; ★★ 用解析结果覆盖 type
0040550C  jmp  0x405514
0040550E  mov  dword [esi], 8          ; 查不到 → 兜底 type=8
;
; ---- 建对象 ----
00405514  push esi                     ; ← 参数：req 结构
00405515  mov  ecx, ebp
00405517  call 0x405C70                ; ★★ 创建 director
0040551C  mov  dword [esi], edi        ; 清空 req
0040551E  mov  [esi+4], edi
00405521  mov  [esi+8], edi
00405524  mov  [esi+0xC], edi
00405539  ret
```

**语义**：启动/初始化时，从 `BASE` 段读 `ENTRY` 键（一个**字符串**），
用 `0x41B240` 查 20 条表转成 type，**读不到就默认 type = 8（标题画面）**。

> **★★ 这条对实现极重要：游戏默认从标题画面启动。**
> `ENTRY` 键缺失 → `type 8` → `TITLE`/`TINY`。
> 这与 §3 的 `n=4` 走的是**同一个 director 类型**，但**入口完全不同**。

---

### 11.3 两个入口的调用方式：都是虚函数

两个入口函数**都没有任何 `e8` 直接调用者**（`target/_entrances3.py` 全库扫描）。
它们的地址出现在指针表里：

```
0x404B20  →  出现在 0x4D3760（= AdvScene vtable 0x4D36C0 的 [+0xA0] 槽）
0x40529C  →  未在 .rdata 指针表中找到（见下方说明）
```

`0x4D36C0` 是一张 **46 槽**的大 vtable（AdvScene 基类），此前 `docs/81` 里
`0x4D387C` 是它的子集/另一视角。槽位含 `0x403C30`（`0x403CCB` 那处释放函数的所在区）。

> ⚠ **入口 ② 的调用者未找到**：`0x40529C` 不在指针表、也无人 `e8` 调用。
> 可能它是 `0x4D36C0` vtable 中某槽的**内联副本**，或通过
> `call [reg+disp]` 动态调用。**标为未确认（§8.12）**，
> 但**不影响结论** —— 因为「它会调 `0x405C70`」这一点是字节确证的。

---

### 11.4 结论表：三条进入 director 的路径

| # | 入口 | 触发者 | type 来源 | 默认/兜底 |
|---|---|---|---|---|
| **①** | `0x404B20`（`0x404CD9`）| `\Exit(n)` 填 `[adv+0x31C]` 请求结构 | `n` → `0x4237A0` → `0x423694` 填 `req[0]` | 无（必须有请求）|
| **②** | `0x40529C`（`0x405517`）| 启动/初始化 | `BASE` 段 `ENTRY` 键的字符串 → `0x41B240` 查表 | **`type 8`（标题画面）** |
| **③** | —— | **不存在** | —— | —— |

**⇒ 只有两个入口，没有第三条。**（`0x41B240` 的唯一调用方是 `0x4054FE`，
而 `0x4054FE` 只在入口 ② 里 —— 所以 20 条表也只被入口 ② 使用。）

> **对实现的两条硬要求：**
> 1. **不能只做 `\Exit(4)`** —— 启动时会走入口 ②，`ENTRY` 缺失时默认进
>    **type 8（标题）**。若只实现 `\Exit`，游戏启动就会卡住。
> 2. **`\Exit` 的生效时机是下一帧**，不是立即 —— 它只填请求结构，
>    由 `0x404B20` 消费。见 §11.1 的「复制→清空→建对象」流程。

---

---

## 12. 复现脚本（都在 `target/`）

### 12.1 基础脚本

| 脚本 | 作用 |
|---|---|
| `target/_dir_map.py` | dump 跳转表 `0x4061BC`，逐 type 提取 case 地址/大小/ctor（**ctor 列有失步错误，见 §6.1**）|
| `target/_dir_strict.py` | **严格切割构造函数**（切到第一个 ret）+ 提取 vtable + 全局扫描带标签的 vtable |
| `target/_vt_ctx.py` | dump 某个 vtable **前面一整片指针池**，ASCII/SJIS 双解码 |
| `target/_pool_refs.py` | **统计 type 6/8 池槽位的代码引用次数**（判断「紧邻」还是「真被用」）|
| `target/_pool5_refs.py` | 同上，针对 **type 5 的 16 个槽位** |
| `target/_dir_strings.py` | 提取每个 ctor 里 push 的字符串常量（仅 type 8 命中 `ddraw.dll`/`dciman32.dll`）|
| `target/_exit4_locate.py` | 定位全库 `\exit(4)` 的 pak 条目 / 场景 ID / 上下文 |
| `target/_section_names.py` | 全库搜资源段名，确认它们是真实数据 |
| `target/_dump_sections.py` | dump 段配置原文（`TITLE -> ptscr00.rat` 等）|
| `target/_adv_slots.py` | 扫 `[reg+disp32]` 找 adv 槽位访问者（**产出假阳性，见 §9.6**）|
| `target/_slot_callers.py` | 扫 `call [reg]` / `call [reg+4]`（过于宽泛，未用于结论）|
| `target/_dir_name.py` / `_dir_map2.py` / `_dir_use.py` / `_label_refs.py` | 中间尝试（有失步/误判，保留供对照）|

### 12.2 v2/v3 新增脚本

| 脚本 | 作用 |
|---|---|
| `target/_flagcheck.py` | ★ **逐句标注「写标志位/读标志位」**，坐实 §3.4 的 `test`+`jne` 方向 |
| `target/_bytepattern.py` | ★ **字节模式**扫 `[r+0x3C]` 清零/置位（不依赖反汇编对齐）|
| `target/_verify3.py` / `_verify4.py` / `_verify5.py` / `_verify6.py` | `+0x38`/`+0x3C` 空集证明、`test eax,eax` 字节判定、`+0x25A4` 全形式穷举 |
| `target/_verify7.py` | `+0x25A4` 的 `lea`/byte/SIB 形式（全部 0 命中）|
| `target/_savealloc.py` | 列出全部 12 处 `mov [reg+0x308], r32`，逐个排除「分配点」|
| `target/_cf_420662.py` | ★ 逐条标 fall-through，证明 `0x420662` 是**公共后继** |
| `target/_payload_trace.py` | 追 `[adv+0x31C]` 请求结构与 `+0x328` payload 的读写 |
| `target/_second_path.py` / `_final_verdict.py` | 发现**第二条进 type8 的路径**（`0x4054A0` 起，不经 `\Exit`）|
| `target/_table_verify.py` / `_table_vs_type.py` | ★ 解出 `0x4D43DC` 的 20 条「模式名→值」表 |
| `target/_who_is_40ED86.py` | 查 `0x40ED86` 是否在 vtable / 有无直接 call（**都不在**）|
| `target/_resolve_conflict.py` | ★ **归属判定**：把引用点地址与 vtable 槽函数区间比对，推翻 §4 的 `ADV_BGM` |
| `target/_entrances.py` | ★ **穷举谁 call `0x405C70`**（结果：恰好 2 处）|
| `target/_entrances2.py` | 展开两个入口的前置逻辑（req 来源、ENTRY 解析）|
| `target/_entrances3.py` / `_entrances4.py` | 找函数起点、判定入口是否虚函数（指针表命中）|
| `target/_entrances5.py` / `_entrances6.py` | 两入口语义对比、入口② 的函数边界（`ret` @ `0x405539`）|

> **★ 标注的是本轮方法论上有复用价值的探针**，尤其是
> `_resolve_conflict.py`（归属判定）和 `_bytepattern.py`（空集穷举）——
> 这两类问题以后还会遇到。
