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

**★★ 另有一张 20 条的「模式名 → 值」表（`0x4D43DC`），v4 已确证它就是
`\Exit` 的目标类型名表，与 director type 是同一个枚举**（我 v1..v3 因结构对齐
错位一条而误判为「两套编号」，§8.2 已彻底重写）：

| value | name | | value | name |
|---|---|---|---|---|
| 1 | `adv` | | 11 | `new` |
| 2 | `slg` | | 12 | `load` |
| 3 | `slg_result` | | 13 | `save` |
| 4 | `dialog` | | 14 | `config` |
| 5 | `map` | | 15 | `appendix` |
| 6 | `eyecatch` | | 16 | `menu` |
| 7 | `chaptertitle` | | 17 | `gameover` |
| 8 | `title` | | 18 | `ending` |
| 9 | `movie` | | 19 | `test` |
| 10 | `param` | | 0 | （哨兵，表结束）|

**两条独立证据链互证**：表 `value 8='title'` ↔ `n=4`→type8 ↔ type8 资源段名 `TITLE`；
表 `value 6='eyecatch'` ↔ `n=5`→type6 ↔ type6 资源段名 `EYECATCH`。

> **★★ 对用户记忆的判定：`\Exit(4)` → `title`（标题画面），不是战斗模式。**
> 全表 19 个名字中**没有任何「战斗」**相关项。详见 §8.2.3 / §8.2.4。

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

#### ⚠️ 1.1.1 ★★ 这条规律的**适用范围**（必须读，否则会得到假结论）

> **「vtable 前面是资源段名指针池」只在「小对象 type」上成立，不能外推到大对象。**

| 类别 | 尺寸范围 | vtable 前是什么 | 已验证的 type |
|---|---|---|---|
| **小对象** | `0x1C` ~ `0x1370` | **资源段名指针池** ✅ | 4/5/6/7/8/10/12/14/15/16/17 |
| **大对象** | **`0x127B0`**（75,696）| **日文崩溃报告字符串池** ❌ | **1、11** |

**大对象的实际情况**（`playable` 独立 dump，我复核一致）：

```
vtable 0x4D45EC（type 1/11）前面：
  0x4D45E8: 'エラー'
  0x4D45E4: '未知のエラーによりアプリケーションを終了します。CODE = '
  0x4D45E0: 'サポートされないカラーモードです。…'
  0x4D45DC: 'における致命的なエラーが発生しました。…CODE = '
  0x4D45D8: 'カーネル'  0x4D45D4: 'GDI'  0x4D45D0: 'DirectX'
  0x4D45CC: 'ファイル入出力'  0x4D45C8: 'メモリ確保'
```

**全是崩溃报告串，没有资源段名。**

> **⇒ 若照本方法查 type 1/11，会得到「这个 type 没有资源段」的假结论。
> 正确结论是「这个方法在这个 type 上不适用」。**
>
> **为什么大对象不同：** `0x127B0` 的类内嵌了完整脚本 VM 状态（`0x3264` 字节
> 清零缓冲区，见 §5.3.2），它的资源是按运行时状态动态取的，
> 不需要在 vtable 前放静态段名表。
> **这与 §4/§5.3 的结论一致**：type 1/11 是「跑脚本的容器」，
> 而 type 6/8/12/15 是「显示固定画面的容器」。

**遇到大对象该用什么方法：** 见 §5.3.4 的反面 ——
不是「扫不到资源」，而是改查**它调用了哪个脚本 VM / 哪个 ID 拼装函数**
（如 `0x41C35A push "ID_%04d"`）。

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

## 5. `n=2` → type 2、`n=3` → type 1，以及 **type 11 / 12 / 15**（本轮新增确证）

> 本节 v5 新增 §5.3 / §5.4 / §5.5：type 11 / 12 / 15 的资源路由。
> 这是 Lead 指定的最高优先级（「新游戏」按不了 = 玩家可见阻塞）。

### 5.1 `n=2` → type 2 = `slg`（名字来自 §8.2 表，画面未确证）

- `n=2` → `0x423668 mov ecx,2`（§10 字节确证）
- 表 `value 2 = 'slg'`（§8.2 正确对齐）
- type 2 case `0x405D2D`：`push 0x3ACC`（对象 15,052 字节）+ ctor `0x4164D0`
- **该 ctor 写入的 vtable 前没有资源段名指针池**，vtable 里也没有字符串引用
  ⇒ **画面内容未确证。** 仅有「名字 = slg」这一条推断（[B] 级）。

### 5.2 `n=3` → type 1 = `adv`（名字来自 §8.2 表）

- `n=3` → `0x42368D mov ecx,1`
- 表 `value 1 = 'adv'`
- type 1 case `0x405D12`：`push 0x127B0` + ctor `0x42B620`
- **★★ 关键：type 1 与 type 11 创建的是同一个对象**（见 §5.3）
  ⇒ 两者共用 ctor `0x42B620`、共用 vtable `0x4D45EC`、共享全部方法体。
  **在对象类型层面 type1 ≡ type11**，差别只在于 `req` 里携带的参数。

---

### 5.3 ★★ type 11 = **`new`（新游戏）** —— 但它是**与 type 1 同一个类**

**这是本轮最重要的发现，也是「新游戏」按不了的直接原因。**

#### 5.3.1 载体证据（[A] 级）

type 11 的 case（`0x4061BC` 第 11 项 → `0x405E26`）：

```asm
00405E26  push 0x127B0              ; ★ 对象大小 75,696 字节
00405E2B  call 0x403140             ; operator new
00405E30  add  esp, 4
00405E33  mov  [esp+0x18], eax
00405E37  mov  byte [esp+0x58], 8   ; ← SEH 状态码，不是类型（见 §5.3.3）
00405E3C  test eax, eax
00405E3E  je   0x405F90
00405E44  push ebp
00405E45  mov  ecx, eax
00405E47  call 0x42B620             ; ★★ ctor
00405E4C  jmp  0x405F92
```

对比 **type 1** 的 case（`0x405D12`）：

```asm
00405D12  push 0x127B0              ; ★ 同样大小
00405D17  call 0x403140
00405D1C  add  esp, 4
00405D1F  mov  [esp+0x18], eax
00405D23  mov  byte [esp+0x58], 1   ; ← 只有这个状态码不同
00405D28  jmp  0x405E3C             ; ★ 跳到 type11 的同一段尾
```

**⇒ `0x127B0` 大小相同、ctor `0x42B620` 相同、连跳转目标都共用 (`0x405E3C`)。
type 1 与 type 11 在「创建什么对象」上完全等价。**

#### 5.3.2 ctor `0x42B620` 建出的对象（[A] 级）

```asm
0042B620  push -1 / push 0x4D1043 / mov eax,fs:[0] / push eax / mov fs:[0],esp
0042B63D  mov esi, ecx
0042B643  mov [esi+4], edi
0042B646  mov dword [esi], 0x4D387C    ; ← 先装基类 vtable
0042B64C  lea ebx, [esi+0x10]
0042B65B  lea ecx, [ebx+4]
0042B662  call 0x41BF00                ; 子对象 1（含 [+0x334]/[+0x330]/[+0x340] 引用）
0042B668  lea ecx, [ebx+0x3528]
0042B673  call 0x422250                ; 子对象 2（含 CDS::ctor + 0x3264 字节清零块）
0042B67C  mov dword [esi], 0x4D45EC    ; ★★ 再覆盖为派生类 vtable
0042B691  ret 4
```

- 派生 vtable = **`0x4D45EC`**，**27 个槽**
- 子对象 2（`0x422250`）里有 `mov ecx, 0x3264` 的 `xor eax,eax` 清零循环
  —— 与 `docs/81` 早前记录的 `0x4233E5 lea edi,[esi+0x26AC] / mov ecx,0x326B` 同区，
  说明**这个类内嵌了一个大型脚本状态缓冲区**

#### 5.3.3 `[esp+0x58]` 是 SEH 状态码，**不是**类型判别（[A] 级，重要）

我一度以为 `mov byte [esp+0x58], 8`（type 11）vs `1`（type 1）是类型标记。
**它其实是 MSVC 的 SEH 清理状态槽**，证据：

```asm
00405F94  mov byte [esp+0x58], 0        ; ← 归零（清理开始）
00405F9F  mov byte [esp+0x58], 0xffffffff  ; ← -1（清理结束）
```

全部 18 个 case 都在这里写 `1,2,3,...,0xD`（`target/_t11g.py` 输出），
**是逐 case 编号的 SEH 状态，与 director type 无关。**

> **方法学教训（补入 §9.13）：** 一个 `mov byte [esp+0x58], N` 里的 `N`
> 恰好等于 type 号时**极容易误判为类型标记**。判据是看它是否在函数出口被
> 重置为 `0` / `-1`——SEH 状态槽会，真实类型字段不会。

#### 5.3.4 type 11 里**没有任何资源段名引用**（[A] 级，负结果）

用 §9.11 的归属判定法（逐槽算函数起止，只在 vtable 槽指向的函数体内找），
扫了 `0x4D45EC` 全部 27 个槽 + ctor 之后整片 `0x42B620..0x42C400`：

```
type 11 vtable 0x4D45EC 27 槽：字符串字面量引用 = 0 条
ctor 之后 0x42B620..0x42C400：字符串字面量引用 = 0 条
```

**⇒ type 11（= type 1）是一个「不读任何命名资源段」的类。**
这与 type 6（EYECATCH）/ type 8（TITLE）/ type 12（SAVELOAD）/ type 15（ALBUM）
**全部相反** —— 那四个都强制读段名。type 11 什么都不读。

**这解释了为什么它是「新游戏」：** 新游戏不需要读标题/存读档/画廊的图，
它要的是**空脚本状态 + 从第一句开始跑**。而 `0x42B620` 建出的对象正好内嵌
一个 `0x3264` 字节的脚本缓冲区（§5.3.2）。

#### 5.3.5 结论与置信度

| 项 | 结论 | 级别 |
|---|---|---|
| type 11 的对象大小 / ctor / vtable | `0x127B0` / `0x42B620` / `0x4D45EC`(27 槽) | **[A]** |
| type 1 与 type 11 创建同一类对象 | 是（大小+ctor+跳转目标全同）| **[A]** |
| type 11 不读任何资源段名 | 是（27 槽 + ctor 区均 0 引用）| **[A]** |
| type 11 的名字 | `new`（§8.2 表 `value 11='new'`）| **[A]**（表已确证为同一枚举）|
| **type 11 之后进入 ADV 第一句** | **倾向成立** | **[B]** |

> ⚠ **仍未直接确证的一点**：我没有找到「type 11 创建后立刻把脚本指针设到
> `IDS0001`/`0000.scn`」的**代码级**证据。推理链是：
> 「`new` 这个名字 + 不读任何资源 + 内嵌脚本缓冲区」⇒ 从脚本开头跑。
> **这不等于确证。** 若要坐实，需动态调试跟一次「新游戏」点击。

---

### 5.4 ★★ type 12 = **`load`（存读档画面）** —— 资源路由已确证

#### 5.4.1 载体证据（[A] 级）

type 12 case `0x405EF4`：`push 0x38`（56 字节）+ ctor `0x414930`。
ctor 内 `mov dword [eax], 0x4D40C8` ⇒ **vtable `0x4D40C8`，27 槽。**

ctor 极小（`0x414963 ret 4` 前只有 14 条），全是在填字段：
`[+0x24] = 0xFFFFFFFF`、`[+0x28] = dl`（构造参数）。

#### 5.4.2 `vtable[1]` 用的资源段名（[A] 级，决定性）

`vtable[1] = 0x414AF0`，函数体 `0x414AF0..0x415245`，引用了 9 个段名槽：

```
0x414BEC -> [0x4D406C] = 'BASE'       ← 基础段
0x414C00 -> [0x4D4080] = 'SAVEDATA'   ★ 存档数据段
0x414C86 -> [0x4D4084] = 'SAVELOAD'   ★★ 存读档菜单段
0x414D4E -> [0x4D4070] = 'TEX32'      ← 32 位纹理
0x414D58 -> [0x4D4074] = 'TEX16'      ← 16 位纹理
0x414D6F -> [0x4D407C] = 'SAVE'       ★
0x414D76 -> [0x4D4078] = 'LOAD'       ★
0x414E13 -> [0x4D4084] = 'SAVELOAD'   ★★
0x414EE3 -> [0x4D40C4] = 'ｺﾚﾌ'        ← 半角片假名 UI 字串
```

**`SAVEDATA` + `SAVELOAD` + `SAVE` + `LOAD` 四重命中** ⇒ **type 12 = 存读档画面，确证。**

#### 5.4.3 指针池里还有存档 UI 的格式串（旁证）

`vtable 0x4D40C8` 之前的指针池（`0x4D4068..0x4D40C4`）含：

```
'%4d/%02.2d/%02.2d %2.2d:%2.2d ｵﾚ'   ← 存档条目的日期时间格式
'ﾕﾂ %1.24s'                            ← 存档名格式
'----/--/-- --:-- ｵﾚ'                 ← 空槽占位
'--'
'ﾕﾂ ------------------------'
'｣ｱ' '｣ｲ' ... '｣ｹ'                     ← 半角片假名（UI 标签）
```

**日期时间格式化串 + 空槽占位串 = 存档槽列表 UI。这是极强的旁证。**

#### 5.4.4 结论

| 项 | 结论 | 级别 |
|---|---|---|
| type 12 对象 / ctor / vtable | `0x38` / `0x414930` / `0x4D40C8`(27 槽) | **[A]** |
| `vtable[1]` 读 `SAVELOAD`/`SAVEDATA`/`SAVE`/`LOAD` | 是 | **[A]** |
| 指针池含存档 UI 格式串（日期/空槽）| 是 | **[A]** |
| **type 12 = 存读档画面** | **确证** | **[A]** |

---

### 5.5 ★★ type 15 = **`appendix`（画廊 / ALBUM 回顾）** —— 资源路由已确证

#### 5.5.1 载体证据（[A] 级）

type 15 case `0x405ECC`：`push 0x34`（52 字节）+ ctor `0x40A8C0`。
ctor 内 `mov dword [eax], 0x4D3810` ⇒ **vtable `0x4D3810`，54 槽。**

#### 5.5.2 `vtable[1]` 用的资源段名（[A] 级，决定性）

`vtable[1] = 0x40AB10`，函数体 `0x40AB10..0x40B18D`：

```
0x40AC04 -> [0x4D37B4] = 'TEX32'
0x40AC0E -> [0x4D37B8] = 'TEX16'
0x40AC29 -> [0x4D37BC] = 'ALBUM'      ★★★ 决定性
0x40ACDC -> [0x4D37BC] = 'ALBUM'      ★★★ 第二次
0x40AD32 -> [0x4D37F0] = 'PATH'
0x40AD64 -> [0x4D37C0] = 'BASE'
0x40AD73 -> [0x4D37C0] = 'BASE'
0x40B11B -> [0x4D3804] = 'BGM'
0x40B12E -> [0x4D37F4] = 'ENTRY'
```

**`ALBUM` 命中两次 + `PATH` + `BGM`** ⇒ **type 15 = 画廊/相册回顾画面，确证。**

#### 5.5.3 结论

| 项 | 结论 | 级别 |
|---|---|---|
| type 15 对象 / ctor / vtable | `0x34` / `0x40A8C0` / `0x4D3810`(54 槽) | **[A]** |
| `vtable[1]` 两次读 `ALBUM`，另读 `PATH`/`BGM` | 是 | **[A]** |
| **type 15 = 画廊 / ALBUM 回顾** | **确证** | **[A]** |

---

### 5.6 ★ 对 Lead 的「标题画面 5 个按钮」的对应

Lead 实测的按钮 `new / load / config / appendix / dialog`，对照 §8.2 表的
`value 11/12/14/15/4`：

| 按钮 | 表说 | director type | 本轮结论 | 状态 |
|---|---|---|---|---|
| 1 `new` | value **11** | type **11** | 与 type1 同类，不读资源段，`new` | **[B]** 语义 |
| 2 `load` | value **12** | type **12** | **`SAVELOAD`/`SAVEDATA` 确证** | **[A] ✅** |
| 3 `config` | value **14** | type **14** | ctor `0x40C680`（本轮未展开）| 未查 |
| 4 `appendix` | value **15** | type **15** | **`ALBUM` 确证** | **[A] ✅** |
| 5 `dialog` | value **4** | type **4** → 后经 `\Exit(n)` | 见 §7 | — |

> **⇒ 5 个按钮里 `load`(12) 和 `appendix`(15) 的资源路由本轮已确证 [A]。
> `new`(11) 的载体 [A] 确证、语义 [B]。
> `config`(14) 本轮未查，是下一个该做的。**
>
> ⚠ **注意按钮 1 的推断链**：Lead 说「按钮 1 → 场景 `new`（11）」，
> 而 type 11 与 type 1 创建**同一个对象**（§5.3.1）。
> 若「新游戏」实际走的是 type 1 而不是 type 11，两者在代码上**无法区分**
> —— 因为大小和 ctor 完全一样。**实现时应当让 type 1 和 type 11 走同一条路径。**

---

### 5.7 ★★ type 14 = **`config`（设置画面）** —— 资源路由已确证

#### 5.7.1 载体证据（[A] 级）

type 14 case `0x405F2A`：`push 0x9C`（156 字节）+ ctor `0x40C680`。
ctor 有**两次** vtable 写入（典型的派生类构造）：

```asm
0040C6A5  mov dword [esi], 0x4D387C   ; 先装基类 vtable
0040C6B7  call dword [0x4D3360]       ; CDS::ctor（子对象）
0040C750  mov dword [esi], 0x4D3AF0   ; ★★ 覆盖为派生 vtable
0040C764  ret 4
```

**⇒ 真正 vtable = `0x4D3AF0`，27 槽。**
（⚠ 我第一版脚本只截到第一次写入，误报成 `0x4D387C` —— 见 §9.14 教训。）

ctor 里的字段初值也很能说明问题：

```asm
0040C6BD  mov eax, 1
0040C6C2  mov edx, 0x3E8        ; 1000
0040C6C7  mov ecx, 0x12C        ; 300
0040C6CF  mov [esi+0x1C], edi   ; 0
0040C6D5  mov [esi+0x24], eax   ; 1
0040C6DB  mov [esi+0x2C], 0x20  ; 32
0040C6E5  mov [esi+0x34], edx   ; 1000  ← 音量/速度类默认值
0040C6F1  mov [esi+0x44], ecx   ; 300
```

`0x3E8`(1000) 和 `0x12C`(300) 是典型的**音量上限/滑块范围**默认值。

#### 5.7.2 `vtable[1]` 用的资源段名（[A] 级，决定性）

`vtable[1] = 0x40CB40`，函数体 `0x40CB40..0x40D28D`，**12 处段名引用**：

```
0x40CBD6 -> [0x4D39B0] = 'BASE'
0x40CBEB -> [0x4D39B4] = 'CONFIG'        ★★★ 决定性
0x40CCB2 -> [0x4D39C0] = 'SOUND'         ★★★
0x40CD05 -> [0x4D39C4] = 'SE'            ★★ 音效
0x40CD9D -> [0x4D39C8] = 'VOICE'         ★★ 语音
0x40CE49 -> [0x4D39CC] = 'BGM'           ★★ 背景音乐
0x40CF00 -> [0x4D39B8] = 'TEX32'
0x40CF0A -> [0x4D39BC] = 'TEX16'
0x40CF32 -> [0x4D39D0] = 'DISABLE_V'     ★★★
0x40CF3F -> [0x4D39D8] = 'DISABLE_AV'    ★★★
0x40CF4D -> [0x4D39B4] = 'CONFIG'        ★★★（第二次）
0x40CF57 -> [0x4D39D4] = 'DISABLE_A'     ★★★
```

**`CONFIG` 命中两次、`SOUND`/`SE`/`VOICE`/`BGM` 四路音频开关、
`DISABLE_A`/`DISABLE_V`/`DISABLE_AV` 三个屏蔽开关** ⇒
**type 14 = 设置画面（音频/语音/音效 开关），确证。**

#### 5.7.3 结论

| 项 | 结论 | 级别 |
|---|---|---|
| type 14 对象 / ctor / vtable | `0x9C` / `0x40C680` / `0x4D3AF0`(27 槽) | **[A]** |
| `vtable[1]` 两次读 `CONFIG`，读 `SOUND`/`SE`/`VOICE`/`BGM` | 是 | **[A]** |
| `vtable[1]` 读 `DISABLE_A`/`DISABLE_V`/`DISABLE_AV` | 是 | **[A]** |
| **type 14 = 设置画面** | **确证** | **[A]** |
| 它读 `.rat` 图片吗 | **不读**（12 处段名全是配置段，无 `.rat`）| **[A]** |

> **★★ 这条对 Lead 的路由模型很关键**：type 14 虽然「有」，但它
> **不是一张 `.rat` 图片**，而是读 `CONFIG`/`SOUND`/`SE`/`VOICE`/`BGM` 这些
> **配置数据段** + `TEX32`/`TEX16` 纹理。**它和 type 11 一样，不属于
> 「按钮 → 一张 .rat」的模型。**

---

### 5.8 ★★ 对象同一性表（尺寸 + ctor 双判据）

Lead 要求：「如果两个 type 尺寸相同 + 同 ctor，那它们就是同一个类。
这是一张『对象同一性表』，比 vtable 更直接。」

从 `0x4061BC` 的 18 个 case 逐个提取 `push <size>` 与第一个非 `new` 的 `call`：

| type | 分配大小 | (dec) | ctor | 备注 |
|---|---|---|---|---|
| **1** | **`0x127B0`** | **75,696** | **`0x42B620`**（经 `jmp 0x405E3C`）| ★ 与 11 同类 |
| 2 | `0x3ACC` | 15,052 | `0x4164D0` | `slg` |
| 3 | `0x24` | 36 | `0x418E40` | `HYPHEN` |
| 4 | `0x128` | 296 | `0x40D970` | `dialog` |
| 5 | `0x1370` | 4,976 | `0x40E9C0` | `map` |
| 6 | `0x20` | 32 | `0x40DF40` | `eyecatch` |
| 7 | `0x1C` | 28 | `0x40C1D0` | `chaptertitle` |
| 8 | `0x4C` | 76 | `0x41A2D0` | `title` |
| 9 | `0x188` | 392 | `0x412E30` | `movie` |
| 10 | `0x20` | 32 | `0x413510` | `param` |
| **11** | **`0x127B0`** | **75,696** | **`0x42B620`** | ★ 与 1 同类 |
| **12** | **`0x38`** | **56** | **`0x414930`** | ★ 与 13 同类 |
| **13** | **`0x38`** | **56** | **`0x414930`** | ★ 与 12 同类 |
| 14 | `0x9C` | 156 | `0x40C680` | `config` |
| 15 | `0x34` | 52 | `0x40A8C0` | `appendix` |
| 16 | `0x1C` | 28 | `0x412740` | `menu` |
| 17 | `0x18` | 24 | `0x40E550` | `gameover` |
| 18 | — | — | — | **不是 case，是错误出口**（见 §5.9）|

#### ★ 同一类分组（尺寸 + ctor 都相同）

| 尺寸 | ctor | types | 判定 |
|---|---|---|---|
| `0x127B0` | `0x42B620` | **1, 11** | **同一个类**（`adv` / `new`）|
| `0x38` | `0x414930` | **12, 13** | **同一个类**（`load` / `save`）|

**其余 12 个 type 各自独占一对「尺寸+ctor」，互不同类。**

> **★★ 这两组是「实现时必须合并」的：**
> - **type 1 ≡ type 11**：`adv`（ADV 推进）与 `new`（新游戏）**是同一个类**，
>   尺寸 75,696 字节、ctor 完全相同、连跳转目标 `0x405E3C` 都共用。
> - **type 12 ≡ type 13**：`load`（读档）与 `save`（存档）**是同一个类**，
>   尺寸 56 字节、ctor `0x414930` 完全相同。
>   这与 type 12 `vtable[1]` 同时读 `SAVE` **和** `LOAD` 两个段名互相印证（§5.4.2）。
>
> **⇒ 实现时只需写 2 个类，覆盖 4 个 type。**

---

### 5.9 ★★ 合法 type 是 **1..18**（type 18 是**显式注册到表里的错误出口**）

> ⚠ **本节 v2 修正**：上一版说「实际有效 type = 1..17，type 18 恰好落在错误出口」，
> **这是 off-by-one 错误。** 正确结论：**type 1..18 全部通过 `cmp` 检查**，
> type 18 是**合法但拒绝创建**的特殊项。详见 §5.9.1。

#### 5.9.1 边界计算：`type - 1 <= 17` ⇒ `type <= 18`（[A] 级）

```asm
00405CFB  mov  edi, [esp+0x60]        ; edi = &req
00405CFF  mov  eax, [edi]             ; eax = req[0] = type
00405D01  dec  eax                    ; ★ eax = type - 1
00405D02  cmp  eax, 0x11              ; ★★ 0x11 = 17
00405D05  ja   0x406192               ; type-1 > 17 → 越界
00405D0B  jmp  dword [eax*4+0x4061BC] ; 查表
```

**`type - 1 <= 17` ⇔ `type <= 18`。** 逐值验算：

| type | `eax = type-1` | `>17`? | 去向 |
|---|---|---|---|
| 17 | 16 | 否 ✓ | `table[16] = 0x405F6F` |
| **18** | **17** | **否 ✓** | **`table[17] = 0x40617D`** |
| 19 | 18 | **是** ✗ | `ja 0x406192`（越界） |

**⇒ 合法 type = 1..18。type 18 是走合法路径进表的，不是越界落到那里的。**

#### 5.9.2 type 18 的 `0x40617D` 与越界出口 `0x406192` 结构完全对称

```asm
; ── type 18：table[17] 指向这里（0x40617D）──
0040617D  mov  ecx, [esi]
0040617F  mov  dword [esp+0x58], 0xFFFFFFFF   ; SEH 状态 = -1（清理）
00406187  mov  eax, [ecx]
00406189  call dword [eax]                    ; 虚调用（清理）
0040618B  mov  eax, 0xF11F0001                ; ★ 错误码 A
00406190  jmp  0x4061A5

; ── 越界兜底：type >= 19 落到这里（0x406192）──
00406192  mov  ecx, [esi]
00406194  mov  dword [esp+0x58], 0xFFFFFFFF   ; SEH 状态 = -1
0040619C  mov  edx, [ecx]
0040619E  call dword [edx]                    ; 虚调用（清理）
004061A0  mov  eax, 0xF11F0002                ; ★ 错误码 B

; ── 统一出口 ──
004061A5  mov  ecx, [esp+0x50]
004061A9  pop  edi / pop esi / pop ebp / pop ebx
004061AD  mov  fs:[0], ecx
004061B4  add  esp, 0x4C
004061B7  ret  4
```

**两个出口逐指令同构，唯一差别是错误码：`0xF11F0001` vs `0xF11F0002`。**

> **⇒ type 18 是「显式注册到跳转表里的错误出口」**，
> 与「越界兜底」并列，但**走的是合法路径**。

#### 5.9.3 三种情况的区分（对实现有直接意义）

| 输入 | 路径 | 错误码 | 含义 |
|---|---|---|---|
| `type ∈ 1..17` | 查表 → 构造对象 | — | 正常 |
| **`type == 18`** | **查表 → `0x40617D`** | **`0xF11F0001`** | **合法但原版拒绝创建** |
| `type <= 0` 或 `>= 19` | `ja 0x406192` | **`0xF11F0002`** | **输入非法（挡在 `cmp` 外）** |

> **实现含义：**
> 1. **必须区分 `0xF11F0001` 和 `0xF11F0002` 两种错误**，不能合并成一个「非法 type」。
> 2. type 18 是**保留/占位**语义 —— 原版明确登记了它，但又让它直接失败。
>    最可能是「曾经计划过第 18 种 director，最终没实现，留了壳」。
> 3. 需要实现的 director 类型是 **1..17 共 17 个**（这点上一版没说错），
>    其中 2 组同类 ⇒ **15 个类**；type 18 只需返回对应错误码。

**（correction by lead，本轮独立复核通过，见 `target/_p12_type18.py`）**

---

### 5.9.4 ★★ 跳转表的**地址顺序与 case 编号不一致**（方法学，必读）

逐项解出 `0x4061BC` 表后，地址**不是单调递增**的：

```
type  1 -> 0x405D12      type 10 -> 0x405EA4
type  2 -> 0x405D2D      type 11 -> 0x405E26   ★ 比 type 10 小！
type  3 -> 0x405D58      type 12 -> 0x405EF4
type  4 -> 0x405D80      type 13 -> 0x405F09
type  5 -> 0x405DAB      type 14 -> 0x405F2A
type  6 -> 0x405DD6      type 15 -> 0x405ECC   ★ 比 type 14 小！
type  7 -> 0x405DFE      type 16 -> 0x405F4E
type  8 -> 0x405E51      type 17 -> 0x405F6F
type  9 -> 0x405E79      type 18 -> 0x40617D
```

**两个逆序点：`type 11 (0x405E26) < type 10 (0x405EA4)`、
`type 15 (0x405ECC) < type 14 (0x405F2A)`。**

> **⇒ 若用线性反汇编从 `0x405D12` 顺序往下读，会得出错误的 type→函数对应关系。**
>
> **规则：跳转表项的地址顺序不保证与 case 编号一致。
> 必须按跳转表逐个解，不能靠「线性反汇编顺序」推断归属。**
>
> **这也解释了为什么 type 1 和 type 11 会"看起来不相邻"却共用尾部**
> （§5.3.1）：type 11 的代码块（`0x405E26`）物理上夹在 type 8/9 之间，
> 但逻辑上属于不同 case。**编译器按某种顺序排放，不是按 case 号。**

---
### 5.10 ★★ `sub_41AD20` 的跳转表 —— case 解码（回应 Lead 任务 2）

> ⚠ **先纠正一个前提：`sub_41AD20` 没有 case 11。它的表只有 5 项（值 1..5）。**
> `playable` 说的「case 1 vs case 11」不适用于这个函数 —— 见 §5.10.1。

#### 5.10.1 跳转表的真实结构（[A] 级，字节确证）

```asm
0041AD20  mov  eax, fs:[0] / push -1 / push 0x4D0B8F   ; SEH 序言
0041AD2E  mov  eax, 0xCCC0                              ; ★ 大栈帧 52,416 字节
0041AD3A  call 0x495860                                 ; __chkstk
0041AD41  mov  ebp, ecx                                 ; this
...
0041AD5D  mov  edx, [esp+0xCCD8]                        ; ★ 分派值（来自参数）
0041AD68  dec  edx
0041AD69  cmp  edx, 4
0041AD6C  ja   0x41B00C                                ; 越界 → 统一出口
0041AD72  jmp  dword [edx*4 + 0x41B040]                 ; ★ 跳转表
```

**表 `0x41B040` 原始字节**（`target/_sub41ad20b.py`）：

```
79 AD 41 00   D9 AF 41 00   E5 AF 41 00   F1 AF 41 00   FD AF 41 00
```

| 分派值 | 目标 |
|---|---|
| 1 | `0x41AD79` |
| 2 | `0x41AFD9` |
| 3 | `0x41AFE5` |
| 4 | `0x41AFF1` |
| 5 | `0x41AFFD` |

**⇒ 只有 5 个 case，值域 `1..5`。没有 case 11。**
这与 `\Exit(n)` 的 `n` 值域（1..5，§10）相同，**但两者是不同的分派**（见 §5.10.4）。

#### 5.10.2 五个 case 逐个（[A] 级）

**case 1（`0x41AD79`）—— 唯一做「初始化」的 case，最长**

```asm
0041AD79  push esi / push edi
0041AD7B  lea  ecx, [esp+0x1C]
0041AD7F  call 0x406AA0              ; ★ 生成 v25（7 个 dword）
0041AD84  mov  eax, [ebp+4]
0041AD87  mov  ecx, 7                ; ★ 7 个 dword = 0x1C 字节
0041AD8C  lea  esi, [esp+0x1C]       ; 源 = v25
0041AD90  mov  edi, [eax+0x308]      ; ★ 保存/进度块
0041AD96  add  edi, 0x90             ; ★★ 目标 = save块+0x90
0041AD9C  rep movsd                  ; ★★ 复制 7 个 dword
0041AD9E  mov  esi, [0x4D32C0]       ; CMem ctor
...
0041ADCC  call 0x412570
0041ADF3  call 0x412600
; 之后继续做大量初始化（0x41AD9E..0x41AFD8，约 570 字节）
```

**case 2/3/4/5 —— 都只有 3~4 条，全部是「构造一个请求结构」**

```asm
; case 2 (0x41AFD9)
0041AFD9  mov eax, 0xC      ; req[0] = 12
0041AFDE  mov ecx, 3        ; req[1] = 3
0041AFE3  jmp 0x41B00C

; case 3 (0x41AFE5)
0041AFE5  mov eax, 0xE      ; req[0] = 14
0041AFEA  mov ecx, 2        ; req[1] = 2
0041AFEF  jmp 0x41B00C

; case 4 (0x41AFF1)
0041AFF1  mov eax, 0xF      ; req[0] = 15
0041AFF6  mov ecx, 1        ; req[1] = 1
0041AFFB  jmp 0x41B00C

; case 5 (0x41AFFD)
0041AFFD  mov eax, 4        ; req[0] = 4
0041B002  mov ecx, 3        ; req[1] = 3
0041B007  mov ebx, 1        ; req[3] = 1  ← payload
; ↓ 五个 case 的统一出口
0041B00C  mov edx, [ebp+4]
0041B00F  pop ebp
0041B010  add edx, 0x31C            ; ★★ 目标 = AdvScene + 0x31C（就是请求结构！）
0041B016  mov [edx], eax            ; req[0] = type
0041B018  mov eax, 1
0041B01D  mov [edx+4], ecx          ; req[1]
0041B020  mov ecx, [esp+0xCCC4]
0041B027  mov [edx+8], eax          ; req[2] = 1
0041B02A  mov [edx+0xC], ebx         ; req[3] = payload
```

> **★★★ 这是本轮最重要的结构发现：`sub_41AD20` 的 case 2/3/4/5
> 就是「向 `[adv+0x31C]` 请求结构写入 type」，和 `\Exit` 做的事完全一样！**
>
> ```
> case 2 → req.type = 12  ('load')
> case 3 → req.type = 14  ('config')
> case 4 → req.type = 15  ('appendix')
> case 5 → req.type = 4   ('dialog')
> ```
>
> **这四个 type 号（12/14/15/4）正好是 Lead 的标题画面 5 个按钮里除 `new` 外的 4 个！**
> （§5.6 的按钮表：`new`=11, `load`=12, `config`=14, `appendix`=15, `dialog`=4）

#### 5.10.3 ★★★ 因此「新游戏」的行为链闭合了

| 按钮 | `sub_41AD20` 的 case | `req.type` | 之后 |
|---|---|---|---|
| `load` | case 2 | **12** | 走 §11.1 的 `0x404B20` → `0x405C70` 建 type12 |
| `config` | case 3 | **14** | 同上 → type14 |
| `appendix` | case 4 | **15** | 同上 → type15 |
| `dialog` | case 5 | **4** | 同上 → type4 |
| **`new`** | **case 1** | **不写 req** | ★ **就地初始化，不切换 director** |

> **★★ 关键结论：`new`（新游戏）和其他四个按钮走的是完全不同的机制。**
> - **`load`/`config`/`appendix`/`dialog`**：写 `[adv+0x31C]` 请求 → 由 `0x404B20`
>   在下次泵动时建新 director（**跨帧**）。
> - **`new`**：**不写请求**，直接在当前 director 里执行 `0x1C` 字节初始化
>   （`qmemcpy` 到 `save块+0x90`），然后继续跑（`0x41AD9E..0x41AFD8` 的初始化代码）。
>
> **这解释了为什么 type 11 的语义是「从第一句开始跑」**（§5.3.5 的 [B] 结论）：
> 它不需要切换到另一个 director，因为它**已经在正确的 director 里**，
> 只需要把状态清零。
>
> ⇒ **§5.3.5 的 [B] 可以升到 [A]：`new` = 就地重置状态后继续跑当前 ADV。**

#### 5.10.4 `sub_41AD20` 的输入不是 director type（[A] 级）

`sub_41AD20` 的两个调用点（`target/_sub41ad20d.py` 全库 `e8` 扫描）：

```asm
; 调用点 1: 0x41B0DE
0041B0D8  mov  ecx, [esi+0x38]      ; ★ 动态值（对象字段 +0x38）
0041B0DB  push ecx
0041B0DC  mov  ecx, esi
0041B0DE  call 0x41AD20             ; ← 传 [esi+0x38]

; 调用点 2: 0x41B157
0041B153  push 5                    ; ★ 硬编码常量 5
0041B155  mov  ecx, esi
0041B157  call 0x41AD20             ; ← 传 5
```

**调用点 2 传常量 `5`** ⇒ 走 case 5 ⇒ `req.type = 4`（`dialog`）。
所以这是「按某个模式决定切到哪个画面」的**按钮/菜单分派器**，
**输入是「菜单项编号」或「模式编号」，不是 director type。**

> **命名建议：** 不要叫它 `case N`（会和 director type 混淆），
> 叫「**菜单项 N**」或「**模式项 N**」。

#### 5.10.5 清档的具体动作（[A] 级）

Lead 问「清档动作是什么、清了哪些字段」：

```asm
0041AD7F  call 0x406AA0             ; 生成 7 个 dword
0041AD90  mov  edi, [eax+0x308]     ; save/进度块
0041AD96  add  edi, 0x90            ; ★ 偏移 +0x90
0041AD9C  rep movsd                 ; ★ 写 7 个 dword = 0x1C 字节
```

**清的是 `[save块]+0x90` 起、`0x1C` 字节（7 个 dword）**。
`0x406AA0` 生成的内容（[A] 级，函数体只有 12 条）：

```asm
00406AA0  mov eax, 1
00406AA5  mov [ecx],   eax      ; v25[0] = 1
00406AA7  mov [ecx+4], eax      ; v25[1] = 1
00406AAA  mov [ecx+8], eax      ; v25[2] = 1
00406AAD  xor eax, eax
00406AAF  mov [ecx+0xC],  eax   ; v25[3] = 0
00406AB2  mov [ecx+0x10], eax   ; v25[4] = 0
00406AB5  mov [ecx+0x14], eax   ; v25[5] = 0
00406AB8  mov [ecx+0x18], eax   ; v25[6] = 0
00406ABB  ret
```

**⇒ 硬编码常量 `{1, 1, 1, 0, 0, 0, 0}`**，不是从别处读来的。

**这七个值的确切含义：未确认。** 已知的只有：
- `v25[2]` 被 `0x41C250` 读到 `[ebp+0x5D8]`（`playable` 报告，`add esi,0x90` 后 `mov [ebp+0x5d8], v25[2]`）
- 前三个为 1、后四个为 0 的模式，**像是「三个开关全开 + 四个计数器/索引全零」**

> **⚠ 未确认（§8.16）：** 这 7 个字段各自的名字和语义。
> **卡在哪**：`[save块+0x90]` 这个结构没有在其他地方被命名，
> `0x41C250` 只读了 `[2]` 一个。要全查需追踪 `save块+0x90..+0xAC` 的**全部读者**，
> 而这需要先把 `[adv+4]`（`[ebp+4]`）指向的那个对象的完整布局摸清。
> **这一项不影响「new 就地重置」这个结论。**

#### 5.10.6 结论表

| 问题 | 答案 | 级别 |
|---|---|---|
| `sub_41AD20` 跳转表在哪、几个 case | `0x41B040`，**5 个**（值 1..5）| **[A]** |
| 有 case 11 吗 | **没有。** `playable` 的「case 1 vs case 11」不适用于此函数 | **[A]** |
| case 1（`new`）做什么 | 生成 `{1,1,1,0,0,0,0}` → `qmemcpy` 到 `[save+0x308]+0x90`，**再执行约 570 字节初始化** | **[A]** |
| case 2/3/4/5 做什么 | 写 `[adv+0x31C]` 请求：type = **12/14/15/4** | **[A]** |
| 「清档」具体动作 | 向 `[save块]+0x90` 写 `0x1C` 字节硬编码 `{1,1,1,0,0,0,0}` | **[A]** |
| `v25` 七个值的含义 | **未确认**（只知道 `[2]` → `[+0x5D8]`）| 未确认 §8.16 |
| type 1 与 type 11 的初始化区别 | **没有区别** —— 两者 ctor 相同，差异只在「从哪个菜单项进来」 | **[A]** |

> **★★ 对实现的直接建议：**
> 1. **`new` 不需要新建 director** —— 就地重置 `[save+0x90]` 的 7 个 dword，
>    然后继续当前 ADV。**这和 `playable` 现在的「按钮 → 一张 .rat」模型冲突**，
>    它们需要改。
> 2. **`load`/`config`/`appendix`/`dialog` 才走请求 → 新建 director**（跨帧）。
> 3. **type 1 和 type 11 只需实现一个类**（§5.8 已证同尺寸同 ctor）。
>    它们的初始化代码完全一样，因为 `sub_41AD20` case 1 是**两条路共用**的。

---
### 5.11 ★★★ `[save+0x90]` 那 28 字节结构的完整语义（Lead 优先级 1）

> **结论先说：这 7 个 dword 不是「7 个含义不明的开关」，
> 而是「存档进度指针组的当前位置」——`[2]` 就是脚本 ID（`SCE_ID`）。**

#### 5.11.1 只有两处碰它（[A] 级，全库扫描确证）

扫 `.text` 里所有 `+0x308]` / `+0x30C]` / `+0x310]` 的访问（67 处），
再筛出「`[x+0x308]` 之后 `add 0x90`」的两处：

```asm
; ── 写：sub_41AD20 case 1（菜单项「新游戏」）──
0041AD90  mov edi, [eax+0x308]
0041AD96  add edi, 0x90
0041AD9C  rep movsd                  ; 7 dwords ← {1,1,1,0,0,0,0}

; ── 读：0x41C250（vtable 0x4D45EC 槽[1] = 0x42B730 内部调用）──
0041C2A8  mov esi, [esi+0x308]
0041C2B3  add esi, 0x90
0041C2BD  rep movsd                  ; 7 dwords → 栈 buf[0..6]
```

**全库仅此两处。** ⇒ 这个结构是**「当前进度」的读写点**，没有别的消费者。

#### 5.11.2 `[2]` 的语义已确证 = 脚本 ID（[A] 级）

`0x41C250` 读出到栈 `buf[0..6]` 后，紧接着：

```asm
0041C2BF  mov ecx, [esp+0x44]        ; ★ buf[2]（= [save+0x90]+0x8）
0041C2C8  mov [ebp+0x5D8], ecx       ; ★ 存到对象 +0x5D8
0041C2D1  call [0x4D3314]            ; OpenSection("BASE")   [0x4E186C]
...
0041C307  push 0x4E2E2C              ; ★ 'SCE_ID'
0041C314  call GetStrFromKey         ; 读 BASE 段的 SCE_ID 键
0041C332  push 0x4E19D0              ; '%s%s'
0041C338  call wsprintfA             ; 拼路径前缀
...
0041C34F  mov ecx, [ebp+0x5D8]       ; ★ 取回 buf[2]
0041C35A  push 0x4E2E24              ; ★ 'ID_%04d'
0041C360  call wsprintfA             ; ★★ buf[2] → "ID_0001"
0041C36E  call OpenSection           ; 用 "ID_0001" 打开脚本段
0041C380  push 0x4E2E18              ; 'FILENAME'
0041C389  call GetStrFromKey         ; 取脚本文件名
0041C392  push 0x4E2E10              ; 'CODE'
0041C39B  call GetStrFromKey         ; 取脚本内容
```

**字符串常量表**（紧邻 `0x4E2E04`，一条完整的脚本装载协议）：

```
0x4E2E04  'SCE_OFFSET'
0x4E2E10  'CODE'
0x4E2E18  'FILENAME'
0x4E2E24  'ID_%04d'
0x4E2E2C  'SCE_ID'
0x4E2E34  'ADV_SE'
0x4E2E3C  '効果音番号にミス。番号 = %d を確認。'
```

**⇒ `buf[2]` = `SCE_ID`（脚本编号），值为 1 时拼出 `ID_0001`。**
**`playable` 报告的 `ID_0001` → `0000.scn` 链路，本轮独立复现并补全了上游。**

#### 5.11.3 其余 6 个字段的最佳解释（[B] 级，标注为推断）

`0x41C250` 只读了 `buf[2]` 一个。`buf[0]`/`buf[1]`/`buf[3..6]` 在该函数内**未被使用**。

| 索引 | 初值 | 我的解释 | 级别 |
|---|---|---|---|
| `[0]` `+0x90` | **1** | 未知。同 `[1]` 一起置 1 | 未确认 |
| `[1]` `+0x94` | **1** | 未知。同 `[0]` | 未确认 |
| **`[2]` `+0x98`** | **1** | **`SCE_ID` 脚本编号** | **[A]** |
| `[3]` `+0x9C` | 0 | 未知（4 个 0 之一）| 未确认 |
| `[4]` `+0xA0` | 0 | 未知 | 未确认 |
| `[5]` `+0xA4` | 0 | 未知 | 未确认 |
| `[6]` `+0xA8` | 0 | 未知 | 未确认 |

> **⚠ `[0]`/`[1]`/`[3..6]` 的语义：已排除「存档序列化」，结论是「无消费者的保留/运行期字段」。**
>
> **任务 B 判据已执行完毕（Lead 指定），三条独立证据：**
>
> **证据 1 —— 全库没有「`0x1C` 字节 + 涉及 `+0x90`」的整块拷贝。**
> 扫 `target/_p11_saveser.py`：
> - 全库 `mov ecx,7` / `push 0x1C` 前后 10 条内含 `0x90]` 的模式 —— **0 命中**
> - type 12/13 的 `vtable[1] = 0x414AF0..0x415245` 全区 —— 唯一的
>   `push 0x1C` 在 `0x414BAC`，但它是 **`operator new(0x1C)`**
>   （`0x414BAE call 0x403140` = operator new，随后 `call [0x4D3304]` 是
>   `CIdxRead` 拷贝构造）—— **是分配对象，不是 memcpy**。
>
> **证据 2 —— type 12/13 根本没有「写」的能力（`target/_p12_save2.py`）。**
> 完整列出 `0x414AF0..0x415245` 的全部 33 处外部调用，**没有任何写文件 API**：
> ```
> CIdxRead::ctor / OpenSection / Open / impl_GetStrFromKey   ← 全是读
> CGMan::ctor / Init / OpenGObj / SetRatExclusiveMode        ← 图形
> CGMan::LockRatButton / EnableRatButton                     ← 按钮状态
> GDI32: GetDC / ReleaseDC / CreateFontIndirectA / MulDiv
> wsprintfA
> ```
> 段名引用也全是读向：`BASE` / `SAVEDATA` / `SAVELOAD` / `SAVE` / `LOAD` /
> `TEX32` / `TEX16` / `ｺﾚﾌ`（"这是…"）。
> **`OpenSection` × 4 + `Open` × 1，没有 `Save`/`Write` 类调用。**
>
> **证据 3 —— exe 里 `WriteFile`/`CreateFileA` 的调用点是 0 处。**
> IAT 里确实存在 `0x4D33B4 = WriteFile`、`0x4D33B8 = CreateFileA`，
> 但全库反汇编扫描 **0 处调用**。仅有的 `CloseHandle` 4 处全在
> `0x406227` 起的**引擎初始化**函数里（配套 `CreateSemaphoreA` +
> `'AngelFrame - ProjectGA - 2002'` 签名串），与存档无关。
> ⇒ **真正的存档文件读写发生在 `IksBase.dll` 内部**
> （`CIdxRead` 是 DLL 导出类，`SAVE` 可能是 DLL 侧的动作）。
>
> **⇒ 三条证据合起来：`[save+0x90]` 的 28 字节不参与存档序列化，
> 且这 6 个字段在 exe 范围内没有消费者。**
>
> **当前最佳解释（[B] 级推断）**：结合 `[2]=SCE_ID` 与 `{1,1,1,0,0,0,0}` 的模式，
> 前三个同置 1 很可能是**三级进度坐标**（章节/场景/脚本），后四个 0 是
> **从零开始的状态量**。**但没有机器码证据能确认这 6 个名字。**
>
> **实现建议**：最小正确集是 `[2]=1` 必须写对；其余 6 个按原值
> `{1,1,1,0,0,0,0}` 整体写即可 —— **因为 exe 里没有任何代码读它们，
> 所以写什么都不会影响行为。**

#### 5.11.4 为什么前三个是 1 而后面是 0

`{1, 1, 1, 0, 0, 0, 0}` 这个模式，结合 `[2]` = 脚本 ID = 1：

- **`[2] = 1`** ⇒ 「从第 1 个脚本开始」= 第 1 章第 1 句 ⇒ **这就是「新游戏」的定义**
- **`[0] = [1] = 1`** ⇒ 与 `[2]` 同置 1，很可能是**同级的三个进度坐标**
  （如「章节 / 场景 / 脚本」三层编号，新游戏时全为 1）
- **`[3..6] = 0`** ⇒ 四个从零开始的量（标志位组 / 计数器 / 已解锁项）

> **这个解释与「新游戏 = 重置到初始进度」完全自洽，但 `[0]`/`[1]`/`[3..6]`
> 的具体名字仍是推断，不是确证。** 实现时最小正确集只有一条：
> **`[2] = 1` 必须写对**（其余按 `{1,1,1,0,0,0,0}` 整体写即可）。

#### 5.11.5 结论表

| 问题 | 答案 | 级别 |
|---|---|---|
| `[save+0x90]` 是谁写的 | `sub_41AD20` case 1（新游戏），全库唯一写点 | **[A]** |
| 谁读它 | `0x41C250`，全库唯一读点 | **[A]** |
| 结构大小 | **`0x1C` 字节 = 7 个 dword** | **[A]** |
| `[2]` 的语义 | **`SCE_ID` 脚本编号**，用于拼 `ID_%04d` | **[A]** |
| 完整装载链 | `SCE_ID` → `ID_%04d` → `OpenSection` → `FILENAME` + `CODE` | **[A]** |
| `[0]`/`[1]`/`[3..6]` 语义 | **未确认**（无消费者可追）| 未确认 §8.16 |
| 初值 `{1,1,1,0,0,0,0}` | 硬编码于 `0x406AA0`（12 条指令）| **[A]** |

---

### 5.12 ★ `pxscr02.rat` / `SELECT` 的真相（回应 Lead 关于 `playable` 的疑问）

Lead 问：`Album.tbl` 里的 `[SELECT] BASE = pxscr02.rat` 是谁读的？

**答案：`pxscr02.rat` 这个字符串在 exe 里根本不存在。**（[A] 级，全库字节扫描）

| 字符串 | 在 exe 中出现次数 |
|---|---|
| `pxscr02.rat` | **0** |
| `pxscr09.rat` | **0** |
| `pxscr02` / `pxscr09` | **0** |
| `SELECT2` | **0** |
| `Album.tbl` | **0** |
| `SELECT` | 2——但两处都是 **MSVC 运行时串的子串** |

**`SELECT` 的两处命中位置（真实上下文）：**

```
0x4D628E:  '...__GLOBAL_HEAP_SELECTED\x00\x00__MSVCRT_HEAP_SELECT...'
0x4D62A6:  '...__MSVCRT_HEAP_SELECT...'
```

**⇒ 是 `__GLOBAL_HEAP_SELECTED` / `__MSVCRT_HEAP_SELECT` 的一部分，
CRT 的堆选择变量名，与 `Album.tbl` 毫无关系。**

#### 5.12.1 对 `playable` 的结论

1. **`SELECT` / `SELECT2` 不是 exe 里的段名**，`pxscr0x.rat` 也不是 exe 里的常量。
   ⇒ 这些名字**只存在于 `.tbl` 数据文件里**，由**数据驱动**读取，
   不是硬编码。
2. **type 15 的池里没有 `SELECT`/`SELECT2`**（§5.5 已列全 23 个名字）。
   ⇒ 即使 `Album.tbl` 里真有 `[SELECT]` 段，**读它的也不是 type 15 的 director 代码**。
3. **最可能的情况**：`playable` 看到的 `[SELECT]` 是 **`.tbl` 文件内部的段结构**，
   而该文件的读取方是**通用的 `.tbl` 解析器**（`CIdxRead::OpenSection`），
   不是某个特定 director。

> **⇒ 建议 `playable` 先确认 `Album.tbl` 的段清单**（用 `CIdxRead` 枚举），
> 再决定 `[SELECT]` 到底属于谁。**从 exe 这一侧已经证明：
> type 15 不读 `SELECT`。**

---
### 5.13 ★★ `[adv+0x31C]` 请求结构的完整格式（Lead 优先级 2）

#### 5.13.1 结构定义（[A] 级，字节确证）

```
struct DirectorRequest {        // 位于 AdvScene + 0x31C，共 4 个 dword = 0x10 字节
    int type;                   // +0x31C  req[0]  ← director type（1..18，18=错误出口）
    int arg1;                   // +0x320  req[1]
    int arg2;                   // +0x324  req[2]
    int arg3;                   // +0x328  req[3]
};
```

**证明：`0x404B20` 里的完整使用序列**

```asm
00404B2B  mov ecx, [edi+0x31C]        ; 读 req[0]
00404B31  lea eax, [edi+0x31C]        ; eax = &req
00404B??  cmp ecx, ebp                ; req[0] == 0 ? → 无请求，走正常帧
00404B??  jne 0x404CAA                ; req[0] != 0 → 有请求，处理
...
; ── 有请求时（0x404CAA）──
00404CAA  mov ecx, eax                ; ecx = &req
00404CAC  mov edx, [ecx]              ; ★ req[0]
00404CAE  mov [esp+0x14], edx         ;   拷到栈
00404CB2  mov edx, [ecx+4]            ; ★ req[1]
00404CB5  mov [esp+0x18], edx
00404CB9  mov edx, [ecx+8]            ; ★ req[2]
00404CBC  mov [esp+0x1C], edx
00404CC0  lea edx, [esp+0x14]         ; edx = &栈上的副本
00404CC4  mov ecx, [ecx+0xC]          ; ★ req[3]
00404CC7  push edx                    ; ★★ 传 &副本（不是传原地址！）
00404CC8  mov [esp+0x24], ecx
00404CCC  mov ecx, edi                ; this
00404CCE  mov dword [eax],    ebp     ; ★★ 原地清零 req[0]
00404CD0  mov dword [eax+4],  ebp     ;    req[1] = 0
00404CD3  mov dword [eax+8],  ebp     ;    req[2] = 0
00404CD6  mov dword [eax+0xC], ebp    ;    req[3] = 0
00404CD9  call 0x405C70               ; 建 director(&副本)
```

**三个关键点：**

1. **结构是 4 个 dword**（`req[0]`..`req[3]`），全部在 `0x404CCE..0x404CD6` 一次性清零。
2. **清零点在调用之前** ⇒ 这是「取走请求」的语义，处理后请求自动复位。
3. **传给 `0x405C70` 的是栈上副本的指针**（`lea edx,[esp+0x14]` + `push edx`），
   **不是 `&req` 本身** —— 所以 `0x405C70` 无法改回原结构。

#### 5.13.2 `0x405C70` 只用了 `req[0]`（[A] 级）

```asm
00405C70  push -1 / push 0x4CFD43 / ...   ; SEH
00405C8A  mov ebp, ecx                     ; this = AdvScene
00405C8E  mov ecx, [ebp+0x344]             ; 读请求标志位
00405C94  mov esi, [ebp+0x2FC]             ; 读 director 对象槽
00405C9A  and ecx, 0xFFFFFFFE              ; ★ 清 bit0（pending 标志）
00405CA1  mov [ebp+0x344], ecx
...
00405CFB  mov edi, [esp+0x60]              ; ★★ edi = req 指针（栈副本）
00405CFF  mov eax, [edi]                   ; ★★ 只读 req[0]！
00405D01  dec eax
00405D02  cmp eax, 0x11
00405D05  ja  0x406192                     ; 越界 → 错误出口
00405D0B  jmp dword [eax*4+0x4061BC]       ; 分派到 18 个 case
```

**`0x405C70` 全程只访问 `[edi]`，没有 `[edi+4]` / `[edi+8]` / `[edi+0xC]`。**
⇒ **`req[1]`/`req[2]`/`req[3]` 目前没有消费者。**

#### 5.13.3 谁写这个结构，各写了什么（[A] 级，全库 26 处）

| 写点 | 位置 | `req[0]` | `req[1]` | `req[2]` | `req[3]` |
|---|---|---|---|---|---|
| `0x403A10..0x403A22` | 构造/初始化 | 0 | 0 | 0 | 0 |
| **`0x4236A7`**（`\Exit`）| VM handler | **`n→type` 映射表** | 未写 | 未写 | 未写 |
| **`0x41B016..0x41B02A`**（`sub_41AD20` case 2..5）| 菜单分派 | **12/14/15/4** | **3/2/1/3** | **1** | **0 或 1** |
| `0x4054C0`/`0x4054C6` | 入口② | — | 0 | 0 | — |

**`sub_41AD20` 各 case 的具体值：**

| case | `req[0]` | `req[1]` | `req[2]` | `req[3]` |
|---|---|---|---|---|
| 2 | `12`（load）| `3` | `1` | 不变 |
| 3 | `14`（config）| `2` | `1` | 不变 |
| 4 | `15`（appendix）| `1` | `1` | 不变 |
| 5 | `4`（dialog）| `3` | `1` | **`1`** |

```asm
0041B016  mov [edx],   eax      ; req[0] = type
0041B018  mov eax, 1
0041B01D  mov [edx+4], ecx      ; req[1]
0041B020  mov ecx, [esp+0xCCC4]
0041B027  mov [edx+8], eax      ; req[2] = 1
0041B02A  mov [edx+0xC], ebx    ; req[3] = ebx（case 5 里是 1，其余是 0）
```

#### 5.13.4 ★★★ 发现：存在一个**请求封装函数** `0x40B210`，11 处调用（Lead 任务 C 的意外收获）

任务 C 本意是扫 `req[1..3]` 的读者，结果发现了**写侧的统一入口**：

```asm
0040B210  mov ecx, [ecx+4]        ; ecx = adv 对象
0040B213  mov eax, [esp+4]        ; ★ 参数 1 = type
0040B217  mov edx, [esp+8]        ; ★ 参数 2 = arg1
0040B21B  add ecx, 0x31C          ; ★ ecx = &req
0040B221  push esi
0040B222  mov esi, [esp+0x10]     ; ★ 参数 3 = arg3
0040B226  mov [ecx], eax          ; req[0] = type
0040B229  mov edi, 1
0040B22E  mov [ecx+4], edx        ; req[1] = arg1
0040B231  mov [ecx+8], edi        ; ★★ req[2] = 1（硬编码！）
0040B235  mov [ecx+0xC], esi      ; req[3] = arg3
0040B239  ret 0xC                 ; ★ 3 个参数，调用方清栈
```

**这个函数完整解释了 `req[2]` 为什么恒为 1 —— 它是封装函数里写死的常量，
不是调用方传的。**

**签名：`void RequestScene(int type, int arg1, int arg3)`，`__thiscall`（`this` 在 `ecx`）。**

#### 5.13.5 11 个调用点传的参数（[A] 级）

| 调用点 | `type` | `arg1` | `arg3` | 推测含义 |
|---|---|---|---|---|
| `0x407E6B` | `9` | `2` | `eax`（动态）| movie |
| `0x40B3C0` | `8` | `1` | `1` | title |
| `0x40E40C` | `1` | `1` | `0` | adv |
| `0x40E481` | `0xE`=**14** | `2` | `0` | config |
| `0x40E4CC` | `4` | `3` | `4` | dialog |
| `0x415FCB` | `4` | `3` | `edx`（动态）| dialog |
| `0x4160F9` | `ecx`（动态）| `1` | `1` | ? |
| `0x419F0B` | `1` | `1` | `0` | adv |
| `0x40E49A` / `0x40E4B3` / `0x415FE5` | 参数来自寄存器/栈，需单独判读 | | | |

> **★★ 关键交叉验证：`0x40E4CC` 传 `(4, 3, 4)`，
> 而 `sub_41AD20` case 5（dialog）写的是 `req[0]=4, req[1]=3, req[3]=1`。
> 两者 type/arg1 完全相同，只有 arg3 不同（4 vs 1）——
> 说明 arg3 是**同一场景内的变体参数**，不影响 director 类型判定。**

#### 5.13.6 `req[1]`/`req[2]`/`req[3]` 的读者：**仍然是 0 个**（[A] 级）

任务 C 的正面扫描结果（`target/_p12_req_readers.py` + `_p12_req2.py`）：

**按 `+0x31C` 直接寻址的全部指令（4 处）：**
```
00403A10  mov [esi+0x31C], edi     ← 写（构造时清零）
00404B2B  mov ecx, [edi+0x31C]     ← ★ 唯一的读（OnUpdate 判空）
00404B31  lea eax, [edi+0x31C]     ← 取地址
004054AF  lea esi, [ebp+0x31C]     ← 取地址
```

**按 `+0x320`/`+0x324`/`+0x328` 的全部指令：**
```
+0x320: 00403A16 写(清零)   0054C0 写(清零)     ← 无读
+0x324: 00403A1C 写(清零)   004054C6 写(清零)   ← 无读
+0x328: 00403A22 写(清零)                      ← 无读
```

**加上 `add ecx,0x31C` 形态后追踪到的封装函数 `0x40B210`：
它只写 `[ecx]`/`[ecx+4]`/`[ecx+8]`/`[ecx+0xC]`，不读。**

> **⇒ 结论：`req[1]`/`req[2]`/`req[3]` 在整个 exe 里没有任何读者。**
> 它们是**为未来扩展预留的参数位**，或者原版 DLL 侧会读（`CIdxRead` 在 DLL 里，
> 我们无法从 exe 静态确认）。
>
> **⚠ 这个"无读者"是 exe 范围内的结论。** 严格说法：
> 「在 `Ga_chs.exe` 里无读者」。若 DLL 侧有读，静态分析看不到。

> **⚠ 补充说明（disp8 陷阱）**：我最初按字节模式扫 `0x320` 的 4 字节序列，
> 只找到 2 处；改用反汇编器扫 `[reg + 0x320]` 后仍是 2 处 —— 说明这个偏移
> 确实只有 2 个写点。**但 `+0x328` 若被写成 `[reg+0x328]` 之外的形态
> （如 `[reg+0x320+8]` 的复合寻址）会漏，本轮未发现这类形态。**

#### 5.13.7 对 `playable` 实现的最终建议

> **跨帧建 director 只需要保存 `req[0]`（一个 int）。**
>
> 但**建议用封装函数的语义来实现**，而不是直接写内存：
> ```
> RequestScene(type, arg1, arg3) {
>     req.type = type;
>     req.arg1 = arg1;
>     req.arg2 = 1;          // 永远为 1
>     req.arg3 = arg3;
> }
> ```
> **`arg2` 恒为 1 是原版硬编码的，实现时照抄即可。**

---

### 5.14 ★★ 第二张表 `0x4D4478` 的用途（Lead 优先级 3）

> **结论：两张表是同一套 `{name, value}` 结构的两张表，
> 分别被「名字→值」和「值→名字」两个查找函数使用。**

#### 5.14.1 三张表在同一片内存里（[A] 级，逐 dword dump）

```
0x4D43D8  表 A：19 条 + 哨兵（第 20 条 name=''，value=0）
   [0] 'adv'=1          [1] 'slg'=2         [2] 'slg_result'=3
   [3] 'dialog'=4       [4] 'map'=5         [5] 'eyecatch'=6
   [6] 'chaptertitle'=7 [7] 'title'=8       [8] 'movie'=9
   [9] 'param'=10       [10] 'new'=11       [11] 'load'=12
   [12] 'save'=13       [13] 'config'=14    [14] 'appendix'=15
   [15] 'menu'=16       [16] 'gameover'=17  [17] 'ending'=18
   [18] 'test'=19       [19] ''=0 ← 哨兵

0x4D4478  表 B：6 条 + 哨兵
   [20] 'exit'=1        [21] 'load'=2        [22] 'overwrite'=3
   [23] 'go_title'=4    [24] 'go_next'=5     [25] 'save'=6
   [26] ''=0 ← 哨兵

0x4D44B0  之后是别的数据（崩溃串指针 + 浮点常量 0xC5800000/0x43FA0000）
```

#### 5.14.2 表 A 的查找函数 `0x41B240`（名字 → 值）

```asm
0041B240  mov eax, [0x4D43DC]      ; 哨兵（第一条的 value）
0041B24B  test eax,eax / je 0x41B274   ; 空表保护
0041B24F  mov ebx, [esp+0x14]      ; ebx = 待查名字
0041B253  mov ebp, [0x4D33A0]      ; strcmp
0041B259  mov esi, 0x4D43DC
0041B25E  mov eax, [esi-4]         ; ★ name = esi-4
0041B261  push eax / push ebx
0041B263  call ebp                 ; strcmp(input, name)
0041B265  test eax,eax / je 0x41B27B
0041B269  mov eax, [esi+8]         ; 下一条 value
0041B26C  add esi, 8 / inc edi
0041B270  test eax,eax / jne 0x41B25E   ; value==0 ⇒ 停
0041B274  ; 未找到 → return 0
0041B27B  mov eax, [edi*8+0x4D43DC]     ; ★ 返回 value
0041B286  ret
```

**函数范围 `0x41B240..0x41B287`（`ret` 在 `0x41B286`），之后是 3 个 `nop`。**

#### 5.14.3 表 B 的查找函数 `0x41B290`（值 → 名字 / 成员判定）

```asm
0041B290  mov eax, [0x4D447C]      ; ★ 表 B 的哨兵
0041B295  xor edx, edx
0041B297  test eax,eax
0041B299  push esi
0041B29A  je 0x41B2B4              ; 空表 → return 0
0041B29C  mov esi, [esp+8]         ; esi = 待查 value
0041B2A0  mov ecx, 0x4D447C        ; ★ 表 B 的 value 起始地址
0041B2A5  cmp esi, eax             ; 比较
0041B2A7  je 0x41B2B8              ; 命中
0041B2A9  mov eax, [ecx+8]         ; 下一个 value
0041B2AC  add ecx, 8 / inc edx
0041B2B0  test eax,eax / jne 0x41B2A5
0041B2B4  xor eax,eax
0041B2B6  pop esi / ret            ; 未找到 → 0
0041B2B8  ...                      ; 命中 → 返回（edx 索引）
```

**注意两者的差异：**

| | 表 A（`0x41B240`）| 表 B（`0x41B290`）|
|---|---|---|
| 起点常量 | `0x4D43DC`（value 起始）| `0x4D447C`（value 起始）|
| 输入 | **名字字符串** | **整数值** |
| 比较方式 | `strcmp`（`call [0x4D33A0]`）| `cmp esi, eax` |
| 输出 | `value`（`[edi*8+0x4D43DC]`）| **索引 `edx`** |
| 用途 | **名字 → 编号** | **编号 → 是否合法/索引** |

**⇒ 表 B 是「值 → 索引」的反向查找，和表 A 完全对称。**

#### 5.14.4 表 B 的 6 个名字是什么

```
'exit'=1  'load'=2  'overwrite'=3  'go_title'=4  'go_next'=5  'save'=6
```

**这 6 个词全部是「离开当前场景的动作」，和表 A 的「场景模式名」是不同维度：**

| 表 A（19 个）| 表 B（6 个）|
|---|---|
| director **模式**名（`adv`/`title`/`load`…）| **离开方式**（`exit`/`overwrite`/`go_title`/`go_next`…）|
| 值域 1..19 | 值域 1..6 |
| 用于 `0x405C70` 分派 | 用于**判定某种退出/转移行为是否合法** |

> **`load` 和 `save` 在两张表里都有**，但值不同：
> 表 A 里 `load=12`/`save=13`（director type），
> 表 B 里 `load=2`/`save=6`（**能不能覆盖已有存档 / 离开时是否存盘**）。
> **这正是之前「两套独立枚举」的正确解读 —— 不是冲突，是两张表。**

#### 5.14.5 结论表

| 问题 | 答案 | 级别 |
|---|---|---|
| 第二张表在哪 | **`0x4D4478`**（不是 `0x4D447C`，后者是 value 那一列）| **[A]** |
| 它有几条 | **6 条 + 1 哨兵**（`''`=0）| **[A]** |
| 谁用它 | **`0x41B290`**（`0x41B290..0x41B2B7`），值→索引反向查找 | **[A]** |
| 和表 A 什么关系 | 同结构、同 stride(8)、不同表；表 A 名字→值，表 B 值→索引 | **[A]** |
| 这 6 个名字的含义 | `exit`/`load`/`overwrite`/`go_title`/`go_next`/`save` —— **离开/转移方式** | **[A]**（名字）/ **[B]**（确切语义）|
| `load`/`save` 两表都有值不同 | 表 A 的 12/13 是 director type；表 B 的 2/6 是转移动作 | **[A]** |

---
### 5.15 ★★★ `ENTRY` 键的完整用法（§8.13 结案）

> **`ENTRY` 是 `BASE` 段里的一个字符串键，值是一个「模式名」**
> （`adv`/`title`/`load`/… 等 19 个之一），**查表后变成 director type**。
> 查不到或表里没有 → **默认 type 8（`title`）**。

#### 5.15.1 完整逻辑（[A] 级，入口② `0x40529C` 内）

```asm
; ── 1. 先预置默认请求：type=8, arg1=1, arg2=1 ──
004054A9  mov  ecx, [ebp+0x340]        ; CIdxRead 对象
004054AF  lea  esi, [ebp+0x31C]        ; ★ esi = &req
004054B5  mov  eax, 1
004054BA  mov  dword [esi], 8          ; ★★ req[0] = 8（默认 title）
004054C0  mov  [ebp+0x320], eax        ; req[1] = 1
004054C6  mov  [ebp+0x324], eax        ; req[2] = 1

; ── 2. 打开 BASE 段 ──
004054CC  mov  edx, [0x4D3634]         ; 'BASE'
004054D3  call OpenSection             ; OpenSection("BASE")
004054D9  test eax, eax
004054DB  je   0x405514                ; 打开失败 → 用默认值 8

; ── 3. 读 ENTRY 键 ──
004054DD  mov  edx, [0x4D3654]         ; ★ 'ENTRY'
004054E3  mov  ecx, [ebp+0x340]
004054E9  lea  eax, [esp+0x1C]
004054ED  mov  dword [esp+0x1C], edi
004054F1  push eax
004054F2  push edx
004054F3  call impl_GetStrFromKey      ; ★ 读 BASE 段的 ENTRY 键（返回 char*）
004054F9  cmp  eax, edi
004054FB  je   0x405514                ; 读不到 → 用默认值 8

; ── 4. 名字 → 值（用 §5.14 的表 A）──
004054FD  push eax
004054FE  call 0x41B240                ; ★★ 名字→值查找（19 条表）
00405503  add  esp, 4
00405506  cmp  eax, edi
00405508  je   0x40550E                ; 表里没找到 → 用默认值 8
0040550A  mov  dword [esi], eax        ; ★★★ req[0] = 查到的 type
0040550C  jmp  0x405514

; ── 5. 默认兜底 ──
0040550E  mov  dword [esi], 8          ; type = 8（title）

; ── 6. 建 director + 清请求 ──
00405514  push esi
00405515  mov  ecx, ebp
00405517  call 0x405C70                ; ★ 建 director
0040551C  mov  dword [esi],    edi     ; req[0] = 0
0040551E  mov  dword [esi+4],  edi     ; req[1] = 0
00405521  mov  dword [esi+8],  edi     ; req[2] = 0
00405524  mov  dword [esi+0xC], edi    ; req[3] = 0
00405527  pop edi / pop esi / pop ebp / pop ebx
00405539  ret
```

#### 5.15.2 三条结论（[A] 级）

| 问题 | 答案 | 依据 |
|---|---|---|
| `ENTRY` 存在哪 | **`BASE` 段的一个字符串键** | `0x4054D3 OpenSection("BASE")` → `0x4054F3 GetStrFromKey("ENTRY")` |
| `ENTRY` 的值是什么 | **一个模式名字符串**（`adv`/`title`/`load`/…）| `0x4054FE call 0x41B240`（名字→值查找） |
| 怎么变成 type | 经 `0x41B240`（§5.14.2 的表 A）**查表得值** | 同上是 |
| **查不到怎么办** | **默认 `type = 8`（`title`）** | `0x4054BA mov [esi],8` + `0x40550E mov [esi],8` |

> **★★ 这解释了游戏为什么启动进入标题画面：**
> **`ENTRY` 缺失/无效时，硬编码默认值是 `8` = `title`。**
> 这与 `playable` 观察到的「启动到标题画面」完全一致。

#### 5.15.3 三种失败路径都落到同一个默认值（[A] 级）

```asm
004054DB  je 0x405514      ; ① BASE 段打不开          → type 保持 8
004054FB  je 0x405514      ; ② ENTRY 键读不到         → type 保持 8
00405508  je 0x40550E      ; ③ ENTRY 名字不在 19 条表里 → 显式 mov [esi],8
```
**前两条是「保持预置值 8」，第三条是「显式重写为 8」—— 效果完全相同。**

> **实现建议：**
> ```
> req.type = 8;                       // 默认 title
> req.arg1 = 1; req.arg2 = 1;
> if (OpenSection("BASE")) {
>     char* entry = GetStrFromKey("ENTRY");
>     if (entry) {
>         int t = LookupModeName(entry);   // 19 条表
>         if (t) req.type = t;
>     }
> }
> CreateDirector(req.type);
> ```

#### 5.15.4 「真实数据里 `ENTRY` 存什么」—— 未确认（数据侧，不在 exe 内）

**⚠ 这是 §8.13 唯一仍未确证的部分。**

- **exe 侧已完全查清**：`ENTRY` 是 `BASE` 段的字符串键，值经 19 条表转成 type。
- **`ENTRY` 的实际字符串值在 `.tbl` 数据文件里**（`ga_base.tbl`），
  **不在 exe 里**，静态分析 exe 无法读到。
- **卡在哪**：需要解析 `gadat000.pak` 里的 `ga_base.tbl`（或 `gadat001.pak`）才能读到。

> **但这对实现几乎没有影响**：因为三种失败路径全部兜底到 `type = 8`（title），
> **实现时只需支持「读不到就进 title」**，就能复现原版启动行为。
> 若要完整复现剧情入口，再补数据侧解析。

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

13. ✅ **[已查清 exe 侧，数据侧未查] `ENTRY` 键。**
    **§5.15 已完全确证 exe 侧的用法链（[A] 级）**：
    - `ENTRY` 是 **`BASE` 段的一个字符串键**：
      `0x4054D3 OpenSection("BASE")` → `0x4054F3 GetStrFromKey("ENTRY")`
    - 它的值是一个**模式名字符串**（`adv`/`title`/`load`/… 19 个之一）
    - 经 `0x4054FE call 0x41B240`（§5.14.2 表 A）**查表变成 director type**
    - `0x40550A mov [esi],eax` → `0x405517 call 0x405C70` 建 director
    - **三条失败路径全部兜底到 `type = 8`（`title`）**：
      BASE 段打不开 / ENTRY 键读不到 / 名字不在 19 条表里
    **⇒ 这就是「游戏启动进标题画面」的机器码依据。**

    **仍未确认的部分（数据侧）**：`ENTRY` 的实际字符串值。
    **卡在哪**：它在 `ga_base.tbl` 里（`.pak` 内部），**不在 exe 里**，
    静态分析 exe 读不到。**下一步**：解析 `gadat000.pak` 的 `ga_base.tbl` 的 `BASE` 段。
    **但对实现影响很小** —— 兜底是 `type=8`，实现「读不到就进 title」即可复现原版行为。

14. ✅ **[已结案，§8.14] type5 到底是 `map` 还是「ADV 对话场景」。**
    **答案是「两者都对，不矛盾」**：type 5 的资源池把 `ADV` 和 `MAP` 两套段名
    **放在同一个池子里**（`0x4D3D68..0x4D3DD4`，28 槽，`ADV`×2 + `MAP`×2 共存）。
    引用簇分析显示 `MAP`（`0x40F113`）和 `ADV`（`0x40F20B`）**在同一个函数内**，
    相隔 `0x30F8`。那两个函数都不在任何 vtable 里、也没有 `e8` 调用者 ——
    它们是**实现细节成员函数**（`mov ebp,ecx`），由 `0x4D3DD8` 的虚函数调用。
    **⇒ 表名 `map`（模式维度）和 §4 的「ADV 对话场景」（内容维度）
    描述的是同一个 type 的两个侧面，都不算错。**
    （§4 里「`ADV_BGM` 不在 vtable 里所以不属于 type 5」那条推理当时是错的 ——
    「不在 vtable 里」不等于「不属于这个 type」，因为还有实现细节成员函数。
    结论对，理由已修正。）

15. ★ **`\Exit` 到 `OnUpdate` 之间是否真隔一帧**（§11.5 第 5 条）。
    需动态调试：在 `0x4236A7`（填 req）与 `0x404CAA`（消费）双下断，
    看同一次 `OnUpdate` 内是否先填后消费。**静态分析已到边界。**

16. ✅ **[已结案] `[save+0x90]` 那 7 个 dword 中 `[0]`/`[1]`/`[3..6]` 的语义。**
    §5.11 已确证 `[2]` = **`SCE_ID`（脚本编号）**，并**排除了「存档序列化」**
    （三条独立证据：全库无 `0x1C`+`0x90` 整块拷贝；type12/13 全部 33 处外部调用
    里零写文件 API；`WriteFile`/`CreateFileA` 在 exe 里 0 处调用）。
    **⇒ 这 6 个字段在 exe 范围内无消费者。**
    **仍不确知的部分**：它们各自的名字（是三级进度坐标？标志位？）。
    **卡在哪**：没有代码读它们，**无法从机器码反推语义**。
    **但这对实现无影响** —— 写什么都不会改变行为。
    **一句话**：名字未知，但**作用已知（无作用）**。

17. ★ **`sub_41AD20` 的输入（那个 5 值分派量）的具体来源 —— 已定位到写入点，但值域未穷尽。**
    **已确证它是「菜单项编号」而不是 director type**（case 2/3/4/5 写出的
    `req.type` 分别是 12/14/15/4，与分派值 2/3/4/5 不同）。

    **本轮新增（§5.10 补充）—— 该编号的来源链已查清**：
    ```asm
    0041B102  mov eax, [esi+0x1C]        ; 状态位
    0041B105  test eax, 0x10000000
    0041B10A  jne 0x41B1CC               ; 已处理过 → 跳过
    0041B110  mov ecx, [esp+0xC]         ; ★★ 第 3 个参数 = 菜单项编号
    0041B114  mov [esi+0x38], ecx        ; ★★ 存进 [esi+0x38]
    0041B117  dec ecx                    ; ★ ecx = 编号 - 1
    0041B118  cmp ecx, 4
    0041B11B  ja  0x41B163               ; 编号 > 5 → 走别的分支
    0041B11D  jmp dword [ecx*4+0x41B1D0] ; 5 项跳转
    ```
    **`0x41B1D0` 的 5 项表（本轮解出）：**
    ```
    编号 1 -> 0x41B12C
    编号 2 -> 0x41B12C
    编号 3 -> 0x41B124   ← 唯一独立的分支
    编号 4 -> 0x41B12C
    编号 5 -> 0x41B14A
    ```
    **⇒ 1/2/4 共用 `0x41B12C`，3 走 `0x41B124`，5 走 `0x41B14A`。**
    随后 `0x41B0D8 mov ecx,[esi+0x38]` / `0x41B0DE call 0x41AD20`
    —— **确认 `sub_41AD20` 的输入就是 `[esi+0x38]`，即这个菜单项编号。**

    **仍未查全的部分**：那个「第 3 个参数」的**完整值域**。它由外层函数
    （含 `0x41B102` 的那个）的第 3 个参数传入，而**该函数没有 `e8` 调用者**
    —— 说明它是虚函数（通过 `call [reg+offset]` 调用）。
    **卡在哪**：需要在虚表里定位它，再追调用方传参。**静态分析成本高，
    但不影响已有结论**（编号 = 菜单项，非 director type，已确证）。

18. ✅ **[已结案] `req[1]`/`req[2]`/`req[3]` 是否有读者。**
    §5.13.6 已做完整扫描（三种基址计算形态全覆盖：`+0x31C` 直接寻址、
    `lea [r+0x31C]`、`add r,0x31C`）：
    - `+0x31C` 4 处（1 读 + 3 写/取址）
    - `+0x320` 2 处（**全为写**）
    - `+0x324` 2 处（**全为写**）
    - `+0x328` 1 处（**写**）
    - 封装函数 `0x40B210`（11 处调用）也只写不读
    **⇒ 在 `Ga_chs.exe` 范围内，`req[1..3]` 无读者。**
    **⚠ 严格边界**：这是「exe 内无读者」的结论。若 `IksBase.dll` 侧读取，
    静态分析看不到。**但这不影响实现 —— 只需保证 `req[0]` 正确。**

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

## 8.2 ★★ 20 条「模式名 → 值」表 —— v4 彻底重读（对齐错误已修正）

> ⚠ **本节 v4 全面替换。** 我 v1..v3 的读法**整体错位了一条**，
> 由此得出的「值 5=eyecatch、值 6=chaptertitle、与 §2/§4 冲突」**全部作废**。
> 下面是 Lead 提示后的正确读法与自洽验证。

### 8.2.1 我之前错在哪（结构对齐）

`0x41B240` 的循环是**先取名字、后取值**，所以结构是 `{char* name; int value}`，
**name 在前**：

```asm
0041B240  mov  eax, [0x4D43DC]        ; 首条 value（用作循环哨兵）
0041B259  mov  esi, 0x4D43DC          ; ★ esi 指向「value」字段
0041B25E  mov  eax, [esi-4]           ; ★★ 名字 = esi-4
0041B263  call ebp                    ; strcmp
0041B267  je   0x41B27B               ; 命中
0041B269  mov  eax, [esi+8]           ; 下一条的 value
0041B26C  add  esi, 8
0041B26F  inc  edi
0041B270  test eax, eax
0041B272  jne  0x41B25E               ; value==0 → 停
0041B27B  mov  eax, [edi*8+0x4D43DC]  ; 返回 value
```

⇒ **第 k 条：`name @ 0x4D43D8+8k`，`value @ 0x4D43DC+8k`。**

我 v1..v3 把 `0x4D43DC` 当成了 name 指针，于是**每条都错位一格**，
才出现「值 5=eyecatch / 值 6=chaptertitle」这种假矛盾。

### 8.2.2 正确读法（`target/_verify_ntype.py` 输出）

| k | value | name | | k | value | name |
|---|---|---|---|---|---|---|
| 0 | 1 | `adv` | | 10 | 11 | `new` |
| 1 | 2 | `slg` | | 11 | 12 | `load` |
| 2 | 3 | `slg_result` | | 12 | 13 | `save` |
| 3 | 4 | `dialog` | | 13 | 14 | `config` |
| 4 | 5 | `map` | | 14 | 15 | `appendix` |
| 5 | 6 | `eyecatch` | | 15 | 16 | `menu` |
| 6 | 7 | `chaptertitle` | | 16 | 17 | `gameover` |
| 7 | 8 | `title` | | 17 | 18 | `ending` |
| 8 | 9 | `movie` | | 18 | 19 | `test` |
| 9 | 10 | `param` | | **19** | **0** | `''`（哨兵，循环在此停）|

**表的真实长度 = 20 条（k=0..19）**，判据是 `0x41B270 test eax,eax / jne` —— 
遇到 `[19]` 的 `value == 0` 就停。`[20]` 起的 `exit/load/overwrite/go_title/go_next`
是**紧邻的第二张表**（`{exit,1},{load,2},{overwrite,3},{go_title,4},{go_next,5},{save,6}`），
**不属于** `0x41B240` 的查表范围。

### 8.2.3 ★★★ 与 `\Exit` 的 `n → type` 交叉核对 —— 完全自洽

`n → type`（§10 字节确证）：`1→5, 2→2, 3→1, 4→8, 5→6`

| `\Exit(n)` | director type | 表里该 type 的名字 | 与已确证事实对照 |
|---|---|---|---|
| `n=1` | **5** | `map` | type5 资源池是 ADV 对话类（待复核，见下）|
| `n=2` | **2** | `slg` | type2 未确证 |
| `n=3` | **1** | `adv` | type1 含 `HYPHEN` ✓ |
| `n=4` | **8** | **`title`** | **type8 資源段名 = `TITLE`/`TINY` ✓✓ 完全一致** |
| `n=5` | **6** | **`eyecatch`** | **type6 資源段名 = `EYECATCH` ✓✓ 完全一致** |

> **★★ 这是本轮最硬的一条互证：**
> 表里 `value 8 = 'title'`，而 `n=4` 恰好 → type 8，而 type8 的资源段名已独立确证是 `TITLE`。
> 表里 `value 6 = 'eyecatch'`，而 `n=5` 恰好 → type 6，而 type6 的资源段名已独立确证是 `EYECATCH`。
> **两条独立证据链（代码跳转表 vs 数据段名字符串）指向同一结论** ⇒ 这张表**就是**
> `\Exit` 的目标类型名表，`0x4D43DC` 的表与 director type **是同一个枚举**。

⇒ **§8.2 v1..v3 的「两套编号不是同一个枚举」「存在硬矛盾」全部撤回。**
它们是同一个枚举，我之前读错位了。

### 8.2.4 因此 `\Exit(n)` 的语义可以定名（[B] 级，名字来自表）

```
n=1 → type5  = map        （地图画面）
n=2 → type2  = slg        （SLG / 战略画面）
n=3 → type1  = adv        （ADV 对话画面）
n=4 → type8  = title      （标题画面）   ← 用户记忆「4 是战斗模式」【不成立】
n=5 → type6  = eyecatch   （过场/眼捕）
```

> **★★ 对用户记忆的直接判定：`\Exit(4)` 进入的是 `title`（标题画面），不是战斗模式。**
> 证据链：`n=4` → `0x423686 mov ecx,8` → type 8 → 表 `value 8 = 'title'`
> → type8 资源段名 `TITLE`/`TINY` → `ptscr00.rat`/`ptscr01.rat`（标题画面图）。
> `4 ≠ 战斗`。全表 19 个名字里**没有任何一个是战斗**（`adv/slg/slg_result/dialog/map/
> eyecatch/chaptertitle/title/movie/param/new/load/save/config/appendix/menu/
> gameover/ending/test`）。

> ⚠ **仍未完全解释的一点（如实标注）：** type5 在 `docs/78`/§4 里被我描述为
> 「ADV 对话场景」（16 槽资源池），但表里 `value 5 = 'map'`。
> 两者**名字不一致**。可能是「map」这个模式内部用 ADV 引擎渲染对话（Galaxy Angel
> 的地图对话很常见），也可能我 §4 的「ADV 对话」定性仍然偏了。
> **标为未确认（§8.14）**，但**不影响** `n=4 → title` 这条结论。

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

13. ★★★ **`mov byte [esp+0x58], N` 里的 `N` 恰好等于 type 号时，极容易误判为类型标记。
    它是 MSVC 的 SEH 清理状态槽。**
    我在 type 11 上差点犯这个错：`0x405E37 mov byte [esp+0x58], 8`（type 11）、
    `0x405D23 mov byte [esp+0x58], 1`（type 1）—— `N` 依次是 `1,2,3,...,0x11`，
    **恰好和 type 号一一对应**，看起来就是类型判别。
    **但它在函数出口被统一重置：**
    ```asm
    00405F94  mov byte [esp+0x58], 0           ; 归零
    00405F9F  mov byte [esp+0x58], 0xFFFFFFFF  ; -1（清理结束）
    ```
    **判据：出口处被重置为 `0`/`-1` 的是 SEH 状态槽；真实类型字段不会被重置。**
    **代价**：若误判，会以为「type 1 和 type 11 是两个不同类型的对象」，
    从而去实现两套 —— 而它们其实是**同一个类**（同 `0x127B0` 尺寸、同 ctor
    `0x42B620`、连跳转目标 `0x405E3C` 都共用，见 §5.8）。
    → **Lead 已确认这条并写入 `docs/01`。**

14. ★★ **派生类的 ctor 会写两次 vtable，不能只看第一次。**
    type 14 的 ctor `0x40C680`：
    ```asm
    0040C6A5  mov dword [esi], 0x4D387C   ; 第一次 = 基类 vtable
    0040C6B7  call dword [0x4D3360]       ; 构造子对象
    0040C750  mov dword [esi], 0x4D3AF0   ; ★ 第二次 = 真正的派生 vtable
    ```
    **我第一次只扫到第一条就返回，误报成 `0x4D387C`。**
    `0x4D387C` 是**整个场景类族的基类 vtable**，用它去查段名会查到别的类的资源。
    **规则：扫 ctor 必须扫到 `ret`，取最后一次 vtable 写入。**
    同理，type 1/11 的 ctor `0x42B620` 也是先写 `0x4D387C` 再写 `0x4D45EC`。

15. ★★ **「尺寸 + ctor」是比 vtable 更直接的对象同一性判据。**
    统计 18 个 case 的 `push <size>` 与 ctor 后，立刻暴露出两组同类：
    ```
    size=0x127B0 ctor=0x42B620  → types [1, 11]   ← adv ≡ new
    size=0x38    ctor=0x414930  → types [12, 13]  ← load ≡ save
    ```
    这两组在 vtable 层面**看不出来**（各自有独立 vtable 地址），
    但尺寸和 ctor 完全一致 ⇒ **是同一个类**。
    **用途：实现时可以少写 2 个类；也可以用这条快速判断「两个 type 是否同一个东西」。**

16. ★★ **分派表里可能有一项是「合法但拒绝服务」的错误出口 —— 它不是越界兜底。**
    `0x4061BC` 第 18 项 → `0x40617D`：
    ```asm
    0040617D  mov ecx,[esi] / mov byte [esp+0x58],0xFFFFFFFF
    00406189  call dword [eax]        ; 清理
    0040618B  mov eax, 0xF11F0001     ; ★ 错误码 A
    00406190  jmp 0x4061A5
    ```
    而越界兜底 `0x406192` 结构**逐指令同构**，只有错误码不同（`0xF11F0002`）。
    **⇒ 两者是并列的两个错误出口，但 type 18 是走合法路径进表的。**
    **规则 1**：跳转表的项数 ≠ 「能正常工作的 case 数」。
    必须逐项看是不是构造代码，**并对比它和越界兜底的差异**。
    **规则 2**：`dec eax` + `cmp eax, N` + `ja` 的边界要算对：
    **`type-1 <= N` ⇒ `type <= N+1`**。本例 `N=0x11=17` ⇒ 合法 `type` 到 **18**。
    （我上一版就在这里 off-by-one，把 type 18 说成「恰好落在错误出口」。
    **教训：看到 `dec` 就要在纸上把 `type` 和 `idx` 两列都写出来验算。**）

17. ★★ **跳转表的项地址顺序不保证与 case 编号一致。**
    `0x4061BC` 实测有两个逆序点：
    ```
    type 10 -> 0x405EA4    type 11 -> 0x405E26   ★ 11 比 10 小
    type 14 -> 0x405F2A    type 15 -> 0x405ECC   ★ 15 比 14 小
    ```
    **⇒ 若用线性反汇编从 `0x405D12` 顺序往下读，会得出完全错误的
    type→函数对应关系。**
    **规则：必须按跳转表逐项解，不能靠「代码地址递增 = case 编号递增」推断。**
    这条同时解释了为什么 type 1 和 type 11 的代码块在物理上不相邻
    却共用同一段尾部（§5.3.1）—— **编译器按自己的顺序排放，不按 case 号。**

18. ★ **判「是否两个独立函数」，可以看两个地址之间有没有 `nop`(0x90) 填充。**
    实例：表 A 的查找函数 `0x41B240..0x41B286`（`ret` 结束）之后是
    `0x41B287/288/289` 三个 `90`，然后 `0x41B290` 是表 B 的查找函数。
    **有 `nop` 填充 ⇒ 两个独立函数；无填充直接连续 ⇒ 可能是同一函数的连续块。**
    （这条是 Lead 提示的，本轮在 §5.14.2/5.14.3 实际用上了。）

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

> ⚠ **本节 v4 已按 `playable` 的质疑降级。** 原写「`\Exit` 下一帧生效」，
> 现重标为 **「[B] `\Exit` 只置标志，由每帧泵动的 `OnUpdate(dt)` 在下次泵动时创建」**。
> 完整分级见 §11.5。

**函数 `0x404B20`**，完整大小 **`0x1DC` 字节**（`0x404B20..0x404CFC`），
**6 个 `ret` 出口**（`0x404C50/5F/72/81/A7/F8`），前后都是 `nop` 填充，边界确凿。
位于 AdvScene 基类 vtable **`0x4D36C0` 的 `[+0xA0]` 槽**（46 槽）。

```asm
; ===== 入口与分派 =====
00404B20  sub  esp, 0x14
00404B27  mov  edi, ecx                 ; this = AdvScene
00404B29  xor  ebp, ebp
00404B2B  mov  ecx, [edi+0x31c]         ; ★ 请求结构
00404B31  lea  eax, [edi+0x31c]
00404B37  cmp  ecx, ebp
00404B39  jne  0x404CAA                 ; req != 0 → 消费
00404B3F  test byte [edi+0x344], 1      ; pending bit0
00404B46  je   0x404C84                 ; ★ 未 pending → 每帧更新
00404B4C  cmp  dword [edi+0x314], ebp
00404B52  je   0x404C84
00404B58  mov  eax, [edi+0x310]         ; 脚本 VM
00404B5E  mov  eax, [eax]
00404B60  mov  [edi+0x318], eax
00404B66  mov  ecx, [eax+0x18]
00404B69  lea  esi, [eax+8]
00404B6C  mov  eax, [esp+0x28]          ; ★ 参数 dt
00404B70  mov  edx, [ecx]
00404B72  push eax
00404B73  call dword [edx+0xC]          ; 脚本 VM 推进一步
00404B76  cmp  eax, ebp
00404B78  jne  0x404CF1
00404B7E  mov  eax, [esi+8]
00404B81  cmp  eax, 6
00404B84  ja   0x404C84
00404B8A  jmp  dword [eax*4+0x404CFC]   ; ★ 7 路内层表
;
; ===== ★★ 0x404C84：req 为空且未 pending —— 无条件每帧更新 =====
00404C84  fld   dword [esp+0x28]        ; dt
00404C88  fmul  dword [0x4D3778]        ; × 1000.0（秒→毫秒）
00404C8E  call  0x494D2C
00404C93  mov   ecx, [edi+0x32C]
00404C99  push  eax
00404C9A  call  dword [0x4D30C4]        ; ★★ CGMan::UpdateObjects
00404CA0  pop edi / pop esi / pop ebp / pop ebx
00404CA4  add   esp, 0x14
00404CA7  ret   4
;
; ===== 0x404CAA：消费请求 =====
00404CAA  mov  ecx, eax
00404CAC  mov  edx, [ecx]               ; req[0] = type
00404CAE  mov  [esp+0x14], edx          ; 复制到栈
00404CB2  mov  edx, [ecx+4]
00404CB5  mov  [esp+0x18], edx
00404CB9  mov  edx, [ecx+8]
00404CBC  mov  [esp+0x1C], edx
00404CC0  lea  edx, [esp+0x14]
00404CC4  mov  ecx, [ecx+0xC]            ; payload
00404CC7  push edx                      ; ← 参数
00404CC8  mov  [esp+0x24], ecx
00404CCC  mov  ecx, edi
00404CCE  mov  dword [eax], ebp         ; 清空 req[0]
00404CD0  mov  dword [eax+4], ebp
00404CD3  mov  dword [eax+8], ebp
00404CD6  mov  dword [eax+0xC], ebp     ; 清空 req[3]
00404CD9  call 0x405C70                 ; ★★ 同步创建 director
00404CDE  cmp  eax, ebp
00404CE0  jne  0x404CF1
00404CE2  mov  ecx, [esp+0x28]
00404CE6  mov  eax, [edi]
00404CE8  push ecx
00404CE9  mov  ecx, edi
00404CEB  call dword [eax+0x94]         ; 失败回调
00404CF1  pop edi / pop esi / pop ebp / pop ebx
00404CF5  add  esp, 0x14
00404CF8  ret  4
```

**签名推导（这是 [A] 级证据）**：
`sub esp,0x14`(20) + 4×`push`(16) = `0x24`，+ 返回地址 4 = **`0x28`**
⇒ 参数就在 `[esp+0x28]`，且 `0x404C84` 直接 `fld` 它 ⇒ 是 **float dt**。
`ret 4` ⇒ 恰好一个 4 字节参数 ⇒ **`void f(float dt)`**。

**★★ `0x404C84` 分支是 [A] 级决定性证据**：当 `req == 0`（无切换请求）时，
函数仍然 `dt×1000.0` → `CGMan::UpdateObjects`。
**只有「每帧调用一次的更新函数」才会无条件更新全部对象。**
⇒ `0x404B20` = AdvScene 的 **`OnUpdate(dt)`**，身份确定 [A]。

**⇒ `\Exit` 与创建 director 的关系 [B]：**
`\Exit` handler（`0x4236A7` 填 `[adv+0x31C]`，VM 指令处理区）与
`OnUpdate`（`0x404B20`，AdvScene 方法区）**相隔 `0x1EB87` 字节，是两个函数**。
`\Exit` 只写内存；`OnUpdate` 在它自己每帧的泵动里才读。
**但「`\Exit` 之后是否一定等到下一帧」取决于 `OnUpdate` 相对脚本 VM 的执行顺序，
这一点静态分析到不了边界（见 §11.5）。**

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
> 2. **`\Exit` 的生效时机见 §11.5**（已从「下一帧」降级为 [B] 级推断，
>    实现时**不要假设**一定是下一帧，见该节的取舍建议）。

---

### 11.5 ★ `\Exit` 的生效时机：证据分级（回应 `playable` 的质疑）

`playable` 指出：「`call 0x405C70` 是同步调用，这 12 条指令证明不了下一帧」。
**这个质疑成立，我采纳，并把原结论降级。** 逐条重列证据：

| # | 事实 | 级别 | 依据 |
|---|---|---|---|
| 1 | `0x404B20` 是 **`OnUpdate(float dt)`**，**每帧调用一次** | **[A]** | `ret 4` + `[esp+0x28]` 是 `fld` 的 dt；`req==0` 时仍走 `0x404C84` → `dt×1000.0` → `CGMan::UpdateObjects`。**只有每帧函数才无条件更新全部对象。** |
| 2 | `\Exit` handler 只写 `[adv+0x31C]`，**不直接建 director** | **[A]** | `0x4236A7..0x4236AF` 四条 `mov [edi+*], ...`；全库 `call 0x405C70` 只有 2 处，都不在 `0x4236xx` 区 |
| 3 | 填（`0x4236A7`）与消费（`0x404CD9`）**在两个函数里**，相隔 `0x1EB87` 字节 | **[A]** | 字节距离 + 函数边界（`nop` 填充 / `ret`） |
| 4 | 消费时是**同步** `call 0x405C70`，同一函数内完成 | **[A]** | `0x404CD9` 上一条 `push`，下一条 `cmp eax,ebp` 立即判返回值 |
| 5 | **`\Exit` 之后到 `OnUpdate` 之间是否隔了一帧** | **[B] 推断** | 见下 |

**为什么第 5 条只能是 [B]：**

`OnUpdate` 每帧被调用一次（[A]），`\Exit` 只写内存（[A]）。
所以「`\Exit` 写的请求，要在**下一次** `OnUpdate` 才被消费」——
**前提是 `\Exit` 执行时，本帧的 `OnUpdate` 已经跑过了。**

如果脚本 VM 的推进（`0x404B73 call [edx+0xC]`）发生在 `OnUpdate` **内部**，
而 `\Exit` 又在 VM 推进中被执行，那么：
- `\Exit` 在 `0x404B73` 这次 VM 推进里执行 → 写入 `[adv+0x31C]`
- 同一次 `OnUpdate` 里，`0x404CAA` 的检查**已经过了**（在 `0x404B2B`）
- ⇒ 只能等**下一次** `OnUpdate` ⇒ **确实是下一帧**

**但这一步我证不到底**：`0x404B73` 的 `call [edx+0xC]` 只推进**一步** VM，
而 `\Exit` 是否就在这一步内执行，取决于 VM 的指令调度。
**静态分析到此为止，需要动态调试确认**（下断点 `0x4236A7` 与 `0x404CAA`，看命中顺序）。

> **对实现的取舍建议（保守做法）：**
> 把 `\Exit` 实现为「**置位 pending，在下一帧 update 里处理**」——
> 这与 [B] 级推断一致，且与 [A] 级事实（`OnUpdate` 每帧泵、`\Exit` 只置位）不冲突。
> **但不要把它写成「经过整整一帧的画面延迟」** ——
> 若实际是同帧末尾消费，多等一帧会造成**可感知的卡顿**。
> 建议实现成「**下一次 update 调用时消费**」（而非「N+1 帧」），
> 这样两种情形都正确。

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
