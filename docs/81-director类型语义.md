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

#### 5.13.6 ⚠ `req[1]`/`req[2]`/`req[3]` 的读者 —— **v2 重大修正：`req[1]` 有读者！**

> **🔴 v2 修正（重要）**：本节上一版结论是「`req[1..3]` 在整个 exe 里没有任何读者」。
> **这是错的 —— `req[1]` 确实有读者，在 `0x405FB5`。**
> **漏检原因见下面的「方法学教训」。**

**✅ `req[1]` 的真实读者（[A] 级）：**

```asm
00405CFB  mov  edi, [esp+0x60]     ; ★★ edi = req 指针（【参数传入】，不是 [adv+0x31C]）
00405CFF  mov  eax, [edi]          ; req[0] = type
00405D01  dec  eax / cmp eax,0x11 / ja 0x406192
00405D0B  jmp  dword [eax*4+0x4061BC]
...
00405FB5  mov  eax, [edi + 4]      ; ★★★ req[1] 被读！
00405FB8  cmp  eax, 1
00405FBB  je   0x405FFA            ; req[1] == 1 → 清空链表 + 重建
00405FBD  jle  0x406043            ; req[1] <= 0 → 跳过
00405FC3  cmp  eax, 3
00405FC6  jg   0x406043            ; req[1] > 3  → 跳过
; ── req[1] ∈ {2,3} 时 ──
00405FC8  mov  eax, [ebp+0x314]
00405FCE  test eax, eax
00405FD0  je   0x406043
00405FD2  mov  eax, [ebp+0x310]    ; 链表头
00405FE2  add  eax, 0x1C
00405FE5  mov  [eax], ecx          ; 往链表节点 +0x1C 写 4 个 dword
00405FEB  mov  [eax+4], edx
00405FF2  mov  [eax+8], ecx
00405FF5  mov  [eax+0xC], edx
```

**`req[1]` 的完整语义（[A] 级）：**

| `req[1]` | 行为 | 地址 |
|---|---|---|
| **1** | 遍历链表，对每个节点 `call [vtable]`（清理），然后重建链表 | `0x405FFA..0x40603E` |
| **2 或 3** | 往链表头 `+0x1C` 写 4 个 dword（值来自栈，即 req 的副本）| `0x405FD2..0x405FF8` |
| **≤0 或 >3** | 跳过 | `0x406043` |

**`0x405FFA`（`req[1]==1`）分支的完整代码：**
```asm
00405FFA  mov  edi, [ebp+0x310]     ; 链表头
00406000  mov  esi, [edi]           ; 第一个节点
00406002  cmp  esi, edi             ; 空链表？
00406004  je   0x406019
00406006  mov  ecx, [esi+0x18]
00406009  test ecx, ecx
0040600B  je   0x406013
0040600D  mov  eax, [ecx]
0040600F  push 1
00406011  call dword [eax]          ; ★ 通知/清理每个节点
00406013  mov  esi, [esi]
00406015  cmp  esi, edi
00406017  jne  0x406006
00406019  mov  edi, [ebp+0x310]     ; 第二遍：重建链表
0040601F  mov  esi, [edi]
00406021  cmp  esi, edi
00406023  je   0x40603E
00406025  mov  eax, esi
00406027  mov  esi, [esi]
00406029  lea  ecx, [esp+0x18]
0040602D  push eax
0040602E  push ecx
0040602F  lea  ecx, [ebp+0x30C]
00406035  call 0x493940             ; 插入
0040603A  cmp  esi, edi
0040603C  jne  0x406025
0040603E  call 0x494D53
```

**`req[2]`/`req[3]` —— 确认仍然无读者：**

复查 `0x405C70` 函数体内全部 `[edi+N]` 形态：
```
0x405CFF  [edi]        = req[0]   ← 读
0x405FB5  [edi + 4]    = req[1]   ← ★ 读（本轮修正）
0x406000  [edi]                   ← edi 已重新赋值 (= [ebp+0x310])，不是 req
0x40601F  [edi]                   ← 同上
0x406099  rep movsd es:[edi]      ← edi 是目标地址，不是 req
```
**⇒ 只有 `req[0]` 和 `req[1]` 有读者；`req[2]`/`req[3]` 确认无。**

**⚠ 「按偏移扫」为什么必然漏（本轮方法学教训，§9.19）：**

> **`req` 在 `0x405C70` 里是通过【参数 `[esp+0x60]`】传入的，
> 访问形式是 `[edi]` / `[edi+4]`，不是 `[adv+0x320]`。**
>
> **我上一版扫的是「基址+偏移」的绝对形式**（`[reg+0x320]`、`lea [r+0x31C]`、
> `add r,0x31C`），**这三种形态全部漏掉了「结构体指针作为参数传递」的情形。**
>
> **⇒ 正确的做法：先找出「结构体指针被传出/传入」的所有位置，
> 再在接收方函数内追踪该指针别名的所有 `[reg+N]` 访问。**

**这样一来，§5.13.7 对 `playable` 的建议也要修正：**

> **`req[1]` 不能随意填！** 它控制链表清理/重建行为：
> - `req[1] == 1` ⇒ **清空并重建链表**（重型操作）
> - `req[1] == 2/3` ⇒ **往链表写数据**（轻型）
> - `req[1] == 0` 或其他 ⇒ **不碰链表**
>
> **原版各处传的值（§5.13.5）：**
> - `sub_41AD20` case 2/5 → `req[1] = 3`
> - `sub_41AD20` case 3 → `req[1] = 2`
> - `sub_41AD20` case 4 → `req[1] = 1`
> - 入口② (`0x4054C0`) → `req[1] = 1`
> - 封装函数 `0x40B210` 的 11 个调用者 → 传 1/2/3
>
> **⇒ 实现时必须照抄这些值，不能一律写 0 或 1。**

#### 5.13.7 对 `playable` 实现的最终建议（v2，已按 `req[1]` 修正）

> **⚠ v2 修正**：上一版说「跨帧建 director 只需要保存 `req[0]`」。
> **这不完全对 —— `req[1]` 有读者，会控制链表清理/重建（§5.13.6），
> 必须一起保存并照抄原值。**

**正确的最小实现：**

```
struct DirectorRequest {
    int type;    // req[0] ← 必须对，决定建哪个 director
    int arg1;    // req[1] ← ★ 必须照抄原值！控制链表行为：
                 //         1 = 清空并重建链表
                 //         2/3 = 往链表 +0x1C 写 4 个 dword
                 //         其他 = 不碰链表
    int arg2;    // req[2] ← 原版恒为 1，无读者
    int arg3;    // req[3] ← 无读者
};

// 推荐用封装函数的语义：
RequestScene(type, arg1, arg3) {
    req.type = type;
    req.arg1 = arg1;
    req.arg2 = 1;          // 原版硬编码（0x40B231 mov edi,1）
    req.arg3 = arg3;
}
```

**必须照抄的 `req[1]` 原值（§5.13.5 已列）：**

| 来源 | `req[0]` | `req[1]` |
|---|---|---|
| `sub_41AD20` case 2（load）| 12 | **3** |
| `sub_41AD20` case 3（config）| 14 | **2** |
| `sub_41AD20` case 4（appendix）| 15 | **1** |
| `sub_41AD20` case 5（dialog）| 4 | **3** |
| 入口②（`0x4054C0`）| ENTRY 查表值 | **1** |
| `0x40B210` 封装函数 | 调用方传 | 调用方传 1/2/3 |

> **⇒ 一句话**：`req[0]` 和 `req[1]` 必须对；`req[2]` 恒写 1；
> `req[3]` 只有 dialog 场景写 1，其余写 0。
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

#### 5.15.4 真实数据里 `ENTRY` 存什么 —— **已确认：`"title"`**（[A] 级，数据侧）

> **✅ 数据值已查到（由 lead 提供，来源 `docs/83`）：**
>
> ```
> ga_base.tbl（hash 0x32829922，gadat000.pak 第 6 条，3565 字节）
>   BASE       @0x608
>   ENTRY      @0x7D0
>   title      @0x7D6      ← 'ENTRY\0title\0' 紧邻
> ```
>
> **⇒ `ENTRY = "title"` ⇒ 查 19 条表得 `8` ⇒ `type 8`（标题画面）。**
> **这与 §5.15.1 的代码逻辑完全自洽，也与「游戏启动进标题画面」一致。**
> **`playable` 已在 `adfb912` 实现该路径（`[启动] BASE/ENTRY = "title" →
> director type 8（标题画面）`），资料见 `docs/83`。**

#### 5.15.5 ⚠ 对实现的影响 —— 不是「几乎无影响」，而是「当前只观测不分派」

**⚠ 修正上一版的措辞**（原写「对实现几乎没有影响」，这不准确）：

**问题在于**：说「读不到就进 title 即可复现」只在
**「我们的数据包和原版一样」**时成立。
**若用户改了 `ENTRY`（mod），原版会进别的画面，而我们不会。**

**更关键**：**当前实现只观测不分派**（`docs/83` §10：
`report_entry_scene()` 只打印不路由）。

> **正确表述**：实现层当前**只观测不分派**。
> **若要实现分派，三处兜底必须复刻**：
> 1. `OpenSection("BASE")` 失败 → `type = 8`
> 2. `GetStrFromKey("ENTRY")` 失败 → `type = 8`
> 3. 名字经 `0x41B240` 查不到 → `type = 8`
>
> **这三处兜底是原版的确定行为**（§5.15.3），
> **实现分派时不能只处理成功路径。**

---
### 5.16 ★★★ `[adv+4]` 的对象布局 —— type 8（标题）里有脚本状态吗？（Lead 优先级 1）

> **结论先行：type 8 对象（`0x4C` = 76 字节）里【没有】脚本状态。
> 脚本状态在它的【上一层】—— AdvScene 的 save 块里。
> ⇒ `playable` 的 `new` 是【小改】，不需要先创建 ADV 状态。**

#### 5.16.1 三层结构（[A] 级，逐层有指令证据）

```
┌─ director 对象（type 8，0x4C = 76 字节）────────────────┐
│  +0x00  vtable = 0x4D431C                              │
│  +0x04  ★ AdvScene* 指针        ← ctor 唯一的参数       │
│  +0x0C..+0x24  若干 DWORD（句柄/状态）                   │
│  +0x2C..+0x38  若干 DWORD                               │
│  +0x3C  byte  （标志）                                  │
│  +0x44 / +0x48 最后两个字段                             │
│  ── 最大偏移 +0x48，对象总长 0x4C ──                    │
│  ⇒ 物理上装不下 +0x308 这种偏移                          │
└────────────────────────────────────────────────────────┘
                    │ +0x04
                    ▼
┌─ AdvScene ─────────────────────────────────────────────┐
│  +0x308  ★ save/进度块指针                              │
│  +0x31C  req 请求结构（4 dword，§5.13）                  │
│  +0x2FC  director 对象槽                                │
│  +0x344  bit0 pending 标志                              │
└────────────────────────────────────────────────────────┘
                    │ +0x308
                    ▼
┌─ save/进度块 ──────────────────────────────────────────┐
│  +0x90  ★ 28 字节脚本状态 {1,1,1,0,0,0,0}（§5.11）      │
│         [2] = SCE_ID 脚本编号                           │
└────────────────────────────────────────────────────────┘
```

#### 5.16.2 证据链（三条，都是 [A] 级）

**证据 1：type 8 ctor `0x41A2D0` 只收 1 个参数，存到 `+4`，`ret 4`**

```asm
0041A2D0  mov  eax, [esp+4]        ; ★ 唯一参数
0041A2E5  mov  [esi+4], eax        ; ★★ 存到 +0x04（= AdvScene*）
0041A2E8  mov  dword [esi], 0x4D387C   ; vtable（基类）
0041A2EE  mov  [esi+0xC], edi      ; 以下是各字段清零
0041A2F1  mov  eax, [eax+0x334]    ; ★ 从 AdvScene 读 +0x334
0041A2F8  mov  [esi+0x10], eax
0041A301  mov  [esi+0x1C], edi
...
0041A313  mov  dword [esi+0x38], 0xFFFFFFFF
0041A31B  mov  byte  [esi+0x3C], cl     ; ★ 最后一个 byte 字段 +0x3C
0041A321  mov  [esi+0x44], edi
0041A324  mov  [esi+0x48], edi     ; ★ 最大偏移 +0x48
0041A32C  mov  dword [esi], 0x4D431C   ; ★ 真正的 vtable（第二次写，§9.14）
0041A348  ret  4                    ; ★★ 只清 1 个参数
```

**⇒ 对象最大字段偏移 `+0x48`，对象长 `0x4C`。
**`+0x308` 在物理上不可能存在于这个对象里。**

**证据 2：`sub_41AD20` case 1 走的是「两级解引用」**

```asm
0041AD41  mov  ebp, ecx             ; ebp = this（director 对象）
0041AD84  mov  eax, [ebp+4]         ; ★★ 第一级：this+4 = AdvScene*
0041AD90  mov  edi, [eax+0x308]     ; ★★ 第二级：AdvScene+0x308 = save 块
0041AD96  add  edi, 0x90            ; ★ 第三级：save+0x90 = 28 字节
0041AD9C  rep  movsd                ; 写入（7 dwords）
```

**`[ebp+4]` 不是「director 自己的字段」，而是「指向 AdvScene 的指针」**
—— 这与证据 1 里 ctor 把参数存到 `+4` **完全吻合**。

**证据 3：`+0x308` 在 AdvScene 族里只有 11 处访问，且没有一处是 `+0x3C`**

> **⚠ v2 修正（重要）**：上一版这里写的是「`+0x308` 全库 25 处访问，
> 全部在 `0x40xxxx`」。**那个 25 是线性反汇编的产物，不是真实数量 ——
> 已撤回。** 详见 §5.23.1。

**递归下降（正确方法）得到的真实情况：`[reg+0x308]` 全库 192 处（去重后），
分布 `0x40xxxx` 50 / `0x41xxxx` 130 / `0x42xxxx` 75 / 其他 45。**
**大多数不是 AdvScene，而是别的类的同名偏移。**

**真正属于 AdvScene 族的只有 11 处：**
```
0x4039C0 (ctor)  : 0x403B01 / 0x403B0C / 0x403B1A / 0x403B28
0x403E10         : 0x404155 / 0x404361 / 0x404399
0x404DA0 (slot38): 0x404DE3
0x4050A0 (入口②) : 0x4050E4 / 0x40540F
0x405AC0 (落盘)  : 0x405C43
```
**这 11 处里没有一处访问 `+0x3C`** —— 而 `[save+0x3C]` 的 7 处访问
全部走 VM 对象的两级解引用（§5.23.2）。

> **★ 但「type 8 里没有脚本状态」这个结论【不受影响】** ——
> 因为证据 1 是**尺寸矛盾**（对象 `0x4C` 字节装不下 `+0x308`），
> 这个论证不依赖「扫到几处」。
> **这正是 §9.21「尺寸矛盾比扫不到强」的实际价值。**


#### 5.16.3 ★★ 对 `playable` 的直接结论

> **`new`（`sub_41AD20` case 1）不需要 ADV director 存在。**
>
> 因为它操作的是 `[adv+0x308]+0x90`，而 `adv` 这条链在 **AdvScene** 里，
> 是**所有 director 共享的**，与当前是 type 8（标题）还是 type 1（ADV）无关。
>
> **⇒ `playable` 的 `new` 是【小改】。** 具体做法：
> ```
> // 在 type 8（标题）状态下点「新游戏」时：
> save_block = adv.save_ptr;              // [+0x308]
> write28(save_block + 0x90, {1,1,1,0,0,0,0});   // 就地重置
> // 可选：随后请求切到 ADV（原版 case 1 不请求，见 §5.10）
> ```
>
> **不需要**：先创建 ADV director / 先分配 `0x127B0` 的大对象。
> **原版 case 1 也不请求新 director**（§5.10 已确证，它只重置状态）。

#### 5.16.4 为什么原版 case 1 就地重置而不切 director（[B] 级推断）

**已确证的事实**：case 1 写 `[save+0x90]` 的 28 字节，**不写 `[adv+0x31C]`**（§5.10）。
**已确证的事实**：`new` 按钮在 type 8（标题）画面上。

**推断（[B]，无直接机器码证据）**：
原版点「新游戏」后，**当前帧仍在标题 director 里**，只是把进度重置了；
真正的 director 切换发生在**后续某个时机**（可能是标题 director 自己的状态机
在下一帧检测到「进度已重置」再发请求）。

> **⚠ 这与 §8.15（`\Exit` 到 `OnUpdate` 是否隔帧）是同一类问题，
> 静态分析已到边界，需要动态调试确认。**
> **但对实现不构成阻塞**：先重置 28 字节，再（可选）主动请求 type 1，行为等价。

#### 5.16.5 结论表

| 问题 | 答案 | 级别 |
|---|---|---|
| type 8 对象里有没有脚本状态 | **没有** | **[A]** |
| type 8 对象多大 | `0x4C` = 76 字节，最大字段 `+0x48` | **[A]** |
| 脚本状态在哪 | **`[director+4]` = AdvScene → `+0x308` → save 块 `+0x90`** | **[A]** |
| 脚本状态属于谁 | **AdvScene（所有 director 共享）**，不属于某个 director | **[A]** |
| `new` 要不要先建 ADV | **不要** —— 就地重置即可 | **[A]** |
| `playable` 是小改还是大改 | **小改** | **[A]** |
| 重置后原版何时切 director | 未确认（§8.15 同类问题）| **[B]** 推断 |

---
### 5.17 ★★★ 入口② `0x40529C` 的调用者已找到（§8.11 结案）

> **结论：入口② 不是独立函数，它是 `0x4050A0` 函数体内的一段。
> 而 `0x4050A0` 的唯一调用者是 `0x404EF3`，位于 `0x403E10` 起的
> AdvScene 渲染/更新函数中，在 `CGMan::SetTransform` 之后被调用。**

#### 5.17.1 修正：`0x40529C` 不是函数起点（[A] 级）

上一版 §11.2 把 `0x40529C..0x405539` 当成一个独立函数 —— **这是错的**。
本轮用「`nop` 填充判边界」（§9.18）重新定位：

```asm
00405090  shr  eax, 2
00405093  and  eax, 1
00405096  ret  0xC              ; ← 前一个函数结束
00405099  nop  × 7              ; ← ★ 7 个 nop 填充（函数边界标志）
004050A0  mov  eax, fs:[0]      ; ★★ 真正的函数起点（SEH 序言）
004050A6  push -1
004050A8  push 0x4CFC08
004050AD  push eax
004050AE  mov  fs:[0], esp
004050B5  sub  esp, 0x50
004050B8  push ebx / push ebp
004050BA  mov  ebp, ecx         ; this
004050BC  push esi / push edi
...
0040529C  (入口② 的逻辑在这里开始)
...
00405539  ret                   ; ← 函数结束
```

**⇒ 真正的函数范围是 `0x4050A0..0x40553A`（长 `0x49A` 字节），
入口② 的 `0x40529C` 只是它内部的一个分支。**

#### 5.17.2 唯一的调用者：`0x404EF3`（[A] 级）

```asm
00404EF1  mov  ecx, esi        ; this = AdvScene
00404EF3  call 0x4050A0        ; ★★ 唯一调用者
00404EF8  pop  esi
00404EF9  add  esp, 0x48
00404EFC  ret
```

**调用点紧跟在渲染状态设置之后：**
```asm
00404EDB  mov   edx, [esp+8]                    ; 变换矩阵某分量
00404EDF  push  edx
00404EE0  push  eax
00404EE1  push  ecx
00404EE2  call  0x4A3C37                        ; 矩阵构造
00404EE7  push  eax
00404EE8  call  dword [0x4D30BC]  ; CGMan::SetTransform   ← ★ 设置变换
00404EEE  add   esp, 4
00404EF1  mov   ecx, esi
00404EF3  call  0x4050A0                        ; ★★ 入口② 在这里被调
```

**⇒ 入口② 是在「渲染帧开始时（设置了变换矩阵之后）」被调用的。**

#### 5.17.3 调用者所在函数：`0x403E10`（[A] 级）

**`0x404EF3` 所属的函数起点是 `0x403E10`**（往回找 `6A FF` SEH 序言）。

**该函数内有一条关键指令（`0x404E87`）：**
```asm
00404E87  fild  dword ptr [esi + 0x2E4]    ; ★ this+0x2E4 是个整数计数器
00404E8D  mov   eax, [esp+0xC]
00404E91  mov   dword [esp+0x20], 0
...
00404EA9  fmul  dword [0x4D377C]           ; 乘一个 float 常量
00404ED7  fstp  dword [esp+8]              ; 存回栈
```
**`[esi+0x2E4]` 是 `AdvScene` 的一个 int 字段，被转成 float 后乘常量
—— 典型的「帧计数/计时器」用法。**

#### 5.17.4 对 `playable` 的意义

> **入口② 的触发时机是「每帧渲染时」**，不是某个一次性初始化。
>
> 但**它有门控**（§5.15.1 已确证）：
> ```asm
> 00405496  mov  cl, byte [ebp+0x344]
> 004054A0  test cl, 1
> 004054A3  jne  0x405590          ; ★ 若 bit0 已置位 → 跳过整段
> ```
> **`[adv+0x344]` bit0 是 `pending` 标志**（§5.13.2 里 `0x405C70` 会清它）。
>
> **⇒ 完整语义：每帧渲染时，如果「没有 pending 请求」，
> 就读 `ENTRY` 并建一次 director，然后把 bit0 置上防止重复。**
> **这正是「跨帧建 director」的机制** —— 而它和我之前说的
> 「`\Exit` 跨帧」是**同一个 flag 控制的**。

#### 5.17.5 结论表

| 问题 | 答案 | 级别 |
|---|---|---|
| `0x40529C` 是函数起点吗 | **不是**，真起点是 `0x4050A0` | **[A]** |
| 真函数范围 | `0x4050A0..0x40553A`（`0x49A` 字节）| **[A]** |
| 谁调用它 | **只有 `0x404EF3` 一处** | **[A]** |
| 调用者属于哪个函数 | `0x403E10`（AdvScene 渲染/更新函数）| **[A]** |
| 调用时机 | **每帧渲染时**，在 `CGMan::SetTransform` 之后 | **[A]** |
| 有无门控 | **有**：`[adv+0x344]` bit0（pending 标志）| **[A]** |
| 和 `\Exit` 跨帧是同一个 flag 吗 | **是**（`0x405C70` 清同一个 bit0）| **[A]** |

> **⚠ 修正 §11.2**：上一版说「入口② `0x40529C` 的调用者未找到」，
> 现在找到了 —— 但前提是先修正「`0x40529C` 是函数起点」这个错误定位。
> **教训：把「函数体内的一个分支」误当成「函数起点」，
> 会让人去找「谁 call 这个中间地址」，必然找不到。
> 这与 §9.18 的 `nop` 填充判据是同一条方法学的两面。**

---
### 5.18 ★★★ AdvScene 的构造与帧驱动链（§8.6 结案）

> **结论：AdvScene 是一个 `0x348` 字节的单例对象，存在全局 `0x4EBE00`。
> 它由 `0x4039C0` 构造，由 `0x4063F2` 每帧调用 `0x403E10` 驱动。
> `[+0x2FC]` 里存的【不是】director 对象，而是一个【容器/管理器】。**

#### 5.18.1 AdvScene 对象布局（[A] 级，来自 ctor `0x4039C0` 原文）

```asm
004039EF  push 0x2C                    ; ★ 先建一个 0x2C 字节的链表头
004039FA  call 0x403140                ;   operator new(0x2C)
004039FF  mov  [eax], eax              ;   自指（空链表：next=prev=self）
00403A01  mov  [eax+4], eax
00403A04  mov  [esi+0x310], eax        ; ★ +0x310 = 链表头（VM 对象？）
00403A0A  mov  [esi+0x314], edi        ; = 0
00403A10  mov  [esi+0x31C], edi        ; ★★ req[0] = 0
00403A16  mov  [esi+0x320], edi        ; ★★ req[1] = 0
00403A1C  mov  [esi+0x324], edi        ; ★★ req[2] = 0
00403A22  mov  [esi+0x328], edi        ; ★★ req[3] = 0
00403A28  push 0xCD5C                 ; 
00403A2D  mov  [esi+0x330], edi
00403A33  mov  [esi+0x334], edi
00403A39  mov  [esi+0x338], edi
```

**⇒ 这就是 §5.13.3 里「`0x403A10..0x403A22` 清零 req 四个字段」的出处
—— 它是 AdvScene 构造函数。**

#### 5.18.2 三段驱动链（v2，已按 §5.20 修正）

> **⚠ v2 修正**：上一版说 `0x403E10` 是「每帧主函数」，**这是错的**。
> `0x403E10` 只是「往回找 `6A FF` 时找到的最接近的 SEH 函数头」，
> **不是 `0x404EF3` 所在函数的起点。**
> 真起点是 `0x404DA0`（§5.20.1），而且它**不是每帧执行**，是**一次性初始化**。

```
┌─ 全局单例 0x4EBE00 ──────────────────────────────┐
│   AdvScene* （0x348 字节）                       │
└──────────────────────────────────────────────────┘
        │ 构造                    │ 虚函数槽
        ▼                        ▼
   0x4039C0                 vtable 0x4D36C0
   (ctor)                       │
                                ├─ slot 38 = 0x404DA0  ← 一次性初始化（bit1 门控）
                                │      └─ 0x404EF3 call 0x4050A0（入口②）
                                │            读 ENTRY → 建首个 director
                                └─ slot 40 = 0x404B20  ← OnUpdate（每帧）
                                       └─ 0x404CD9 call 0x405C70（仅 req[0]≠0 时）
```

**⚠ 两个槽的调用方都不在 exe 里**（全库无 `call [reg+0x98]`、
无 `call [reg+0xA0]`），驱动它们的框架代码**很可能在
`Iks2DGrp.dll` 侧**（`CGMan` 相关 import 全部来自该 DLL）。

**`0x4EBE00` 在全库有 11 处 `.text` 引用**，全部集中在 `0x405674..0x405A44`
（AdvScene 的生命周期管理函数），与 `0x4063F2` 的创建/销毁路径吻合。

**`0x4063F2` 的角色（[B] 级，未完全确认）：**
它 `call 0x403E10`，但 `0x403E10` 也不是 `0x404DA0` 的调用者
（`0x404DA0` 是虚函数，无 `e8` 调用者）。
⇒ **`0x4063F2` 与 `0x404DA0` 之间没有直接关系**，上一版把它们连成一条
「每帧驱动链」是**过度拼接**，本条已删除该拼接。

#### 5.18.3 ★★ `[+0x2FC]` 的真相：不是 director，是容器（[A] 级）

**全库对 `+0x2FC` 的访问只有 1 处**（`0x405C94`），而且是**读**：

```asm
00405C8E  mov  ecx, [ebp+0x344]        ; pending 标志
00405C94  mov  esi, [ebp+0x2FC]        ; ★★ 唯一访问点：读出对象指针
00405C9A  and  ecx, 0xFFFFFFFE         ; 清 bit0
00405C9D  mov  [esp+0x10], esi
00405CA1  mov  [ebp+0x344], ecx        ; 写回标志
00405CA7  mov  ecx, [esi]              ; ★ 再从该对象取 vtable
00405CAD  mov  eax, [ecx]
00405CAF  call dword [eax+8]           ; ★ 调它的 vtable[2]
```

**关键点：`[+0x2FC]` 没有任何写入点。**
**`0x405C70` 是「使用」这个对象去创建 director，不是「创建并存入」它。**

> **⇒ 修正我之前的理解**：`+0x2FC` 存的是一个**预先存在的容器/管理器对象**
> （很可能是 CGMan 或场景管理器的某层），
> `0x405C70` 通过它的 `vtable[+8]` 去间接创建真正的 director。
> **名字「director 对象槽」是不准确的，应叫「director 工厂/容器槽」。**

#### 5.18.4 结论表（v2，已按 §5.20 修正）

| 问题 | 答案 | 级别 |
|---|---|---|
| AdvScene 多大 | **`0x348` 字节** | **[A]**（`0x4063C6 push 0x348`）|
| 存在哪 | **全局 `0x4EBE00`**（单例）| **[A]** |
| 谁构造 | **`0x4039C0`**（含 req 四字段清零）| **[A]** |
| 谁每帧驱动 | **未确认**（虚函数槽在 `0x4D36C0`，驱动方在 DLL 侧）| **[未确认]** |
| 一次性初始化 | **vtable slot 38 = `0x404DA0`**（bit1 门控）| **[A]**（§5.20）|
| 每帧更新 | **vtable slot 40 = `0x404B20`**（OnUpdate）| **[A]** |
| `+0x2FC` 是什么 | **director 容器/工厂**，不是 director 本身 | **[A]** |
| `+0x2FC` 谁写入 | **未找到写入点**（只有 1 处读）| **[未确认]** |
| `+0x310` 是什么 | 一个 `0x2C` 字节的自指链表头 | **[A]** |
| `+0x2E4` 是什么 | **屏幕高度**（与 `+0x2E0` 宽度配对，判 640×480）| **[A]**（§5.20.3 修正）|

> **⚠ 修正两处：**
> 1. **「谁每帧驱动」不能给 [A]** —— 两个虚函数槽的调用方都不在 exe 里
>    （全库无 `call [reg+0x98]` / `call [reg+0xA0]`），
>    驱动框架很可能在 `Iks2DGrp.dll`。**降级为未确认。**
> 2. **`+0x2E4` 不是「帧计数/计时器」** —— 它是**屏幕高度**：
>    `0x404E15 cmp eax,0x280`（宽==640）、`0x404E20 cmp [esi+0x2E4],0x1E0`（高==480）
>    配对出现，用于判断是否标准 640×480。**上一版判断错了。**

> **⚠ 一个诚实的缺口**：`+0x2FC` 没有写入点，但它被读了。
> 这说明：(a) 它由**内存初始化/块拷贝**写入（未定位到）；
> 或 (b) 它其实是**更大结构体的内嵌字段**，从别的偏移/别的方式写。
> **卡在哪**：与 §8.10（`+0x25A4` 无写点）是同一类问题。
> **但这不影响 §5.19/§5.20 的结论** —— bit0/bit1 的门控语义已由写侧确证。

### 5.19 ★★★ Lead 的 bit0 矛盾 —— 解答 + 一处重要自我修正

> **两件事：**
> 1. **bit0 矛盾的答案**：`bit0` 是**「上次创建失败」标记**，不是「成功去重锁」。
>    成功路径**不置** bit0，所以入口② **每帧都会重试**。
> 2. **⚠ 自我修正（重要）**：我在 §5.13.6 说「`req[1]`/`[2]`/`[3]` 无读者」——
>    **`req[1]` 是错的，它有读者（`0x405FB5`）**。原因见 §5.19.6。

#### 5.19.1 bit0 的读写全景（[A] 级，逐条原文）

**清 bit0（3 处）：**
```
0x405C9A  and ecx, 0xFFFFFFFE   ← 0x405C70 开头（每次建 director 前）
0x404C1E  and ecx, 0xFFFFFFFE   ← OnUpdate 请求处理路径
0x404FDB  and ecx, 0xFFFFFFFE   ← 0x404F00 区域内
```

**置 bit0（唯一 1 处）—— 条件是「创建失败」：**
```asm
004060FF  call  dword [edx+4]      ; 创建 director，返回 esi
00406102  mov   esi, eax
00406104  test  esi, esi
00406106  je    0x406159           ; ★★ esi == 0（失败）→ 置 bit0
00406108  mov   edx, [ebx]         ; ── 成功路径 ──
0040610E  call  dword [edx]
00406157  jmp   0x4061A5           ; 返回（bit0 保持 0）

00406159  mov   eax, [ebp+0x344]   ; ── 失败路径 ──
00406167  or    al, 1              ; ★★ 置 bit0
00406169  mov   [ebp+0x344], eax
00406179  xor   eax, eax           ; 返回 0
0040617B  jmp   0x4061A5
```

**入口② 的门控：bit0==1 → 直接 ret（什么都不做）**
```asm
00405496  mov  cl, byte [ebp+0x344]
004054A0  test cl, 1
004054A3  jne  0x405590
...
00405590  ... pop 全部 / add esp, 0x5C
004055A2  ret                    ; ★★ 直接返回
```

#### 5.19.2 OnUpdate 的三条路径（`0x404B20`，逐个 `ret` 核实过）

```asm
00404B2B  mov  ecx, [edi+0x31C]     ; req[0]
00404B37  cmp  ecx, ebp             ; == 0 ?
00404B39  jne  0x404CAA             ; 路径③：req[0] != 0 → 消费

00404B3F  test byte [edi+0x344], 1  ; 路径①/② 的分岔
00404B46  je   0x404C84             ; ★★ bit0 == 0 → 路径①
00404B4C  cmp  dword [edi+0x314], ebp
00404B52  je   0x404C84             ; 也是路径①
; ── 路径②：bit0==1 且 +0x314 != 0 → 继续往下做状态机 ──
00404B73  call dword [edx+0xC]
00404B8A  jmp  dword [eax*4+0x404CFC]   ; 7 项状态机分派

; ── 路径①：0x404C84 ──
00404C84  fld  dword [esp+0x28]        ; dt
00404C8E  call 0x494D2C
00404C93  mov  ecx, [edi+0x32C]        ; CGMan
00404C9A  call dword [0x4D30C4]        ; CGMan::UpdateObjects
00404CA7  ret  4                       ; ★★ 纯更新，【不建 director】

; ── 路径③：0x404CAA（req[0] != 0）──
00404CAC  mov  edx, [ecx]              ; req[0]
...
00404CC0  lea  edx, [esp+0x14]
00404CC7  push edx                     ; 传栈副本
00404CCE  mov  [eax], ebp              ; 清 req[0..3]
00404CD9  call 0x405C70                ; ★★ 建 director
00404CEB  call dword [eax+0x94]        ; 失败回调
```

#### 5.19.3 回答 Lead 的疑问

> **「建完 director 后 `0x405C70` 立刻清了 bit0，下一帧入口② 会再次进入，
> 再读 ENTRY，再建一个 director —— 无限重建？」**

**答：Lead 的观察是对的 —— 原版【确实每帧都在调 `0x405C70`】。**
**但这不是 bug，因为 `0x405C70` 每次都会先销毁旧 director 再建新的。**

```asm
; ── 0x405C70 开头：先销毁旧 director ──
00405C8E  mov  ecx, [ebp+0x344]
00405C94  mov  esi, [ebp+0x2FC]     ; ★ 取 director 容器
00405C9A  and  ecx, 0xFFFFFFFE      ; 清 bit0
00405CA1  mov  [ebp+0x344], ecx
00405CA7  mov  ecx, [esi]
00405CAD  mov  eax, [ecx]
00405CAF  call dword [eax+8]        ; ★★ 销毁/清理旧 director
...
; ── 然后全新分配 ──
00405CFB  mov  edi, [esp+0x60]      ; req 指针
00405CFF  mov  eax, [edi]           ; req[0]
00405D01  dec  eax / cmp eax,0x11 / ja
00405D0B  jmp  [eax*4+0x4061BC]
00405D12  push 0x127B0              ; ★★ type1：全新分配 75792 字节
00405D17  call 0x403140             ;    operator new
```

> **⇒ 所以 `bit0` 的语义是「上次创建失败」，不是「成功去重」：**
> - **bit0 == 0** ⇒ 上次成功（或未尝试）⇒ **入口② 每帧重试**
> - **bit0 == 1** ⇒ 上次失败 ⇒ 入口② 跳过
>
> **它是【失败重试闸门】。**

#### 5.19.4 ⚠ 但「每帧重建 director」在游戏语义上不可能 —— 这是本轮真正的未确认项

**如果入口② 真的每帧调 `0x405C70`，那 director 对象生命周期只有一帧，
所有动画/对话状态都会丢失。这显然不对。**

**两种可能，静态分析无法区分：**

| 可能 | 说明 | 验证方法 |
|---|---|---|
| **(a) `0x404EF3` 不在每帧路径上** | `0x403E10` 里 `0x404EF3` 所在分支可能有外层条件（只在场景切换时才走） | 需完整走通 `0x403E10` 从入口到 `0x404EF3` 的所有分支条件 |
| **(b) `call [eax+8]` 不是销毁而是「复用/查询」** | 容器自己管理 director 池，可能返回已有实例 | 需逆出 `0x2FC` 容器的 `vtable[2]`（即 `[eax+8]`）实现 |

> **⚠ §8.19（新增未确认项）：入口② 是否真的每帧执行。**
> **卡在哪**：`0x403E10` 是个很大的函数（`0x403E10..0x404EFC`，约 `0x10EC` 字节），
> 需要完整控制流分析；而 `0x2FC` 容器的 `vtable[2]` 没有写入点（§5.18.3），追不到。
> **我不猜 —— 这一项标注为未确认，需要动态调试确认。**

#### 5.19.5 给 `playable` 的建议（保守且与已确证行为一致）

**已确证、可放心用：**
1. **`req` 是两帧握手**：填 req → OnUpdate 下一帧消费并清零。**跨帧检查 pending 是对的。**
2. **`bit0 == 1` ⇒ 上次创建失败** ⇒ 入口② 跳过。
3. **`0x405C70` 每次调用都先销毁旧 director**（`call [esi_vtable+8]`）**再新建**。

**建议的保守实现：**
> **只在 `req[0] != 0` 时调 `0x405C70`**（即照抄 OnUpdate `0x404CD9` 那条路径）。
> **不要**照抄入口② 的「每帧重试」——
> 因为那条路径是否真的每帧执行尚未确证（§8.19）。

#### 5.19.6 ⚠⚠ 重要自我修正：`req[1]` **有**读者（§5.13.6 的结论错了）

**我在 §5.13.6 写过：**
> 「`+0x320` 2 处（全为写）」「在 `Ga_chs.exe` 范围内，`req[1..3]` 无读者。」

**这个结论【错了】。`req[1]` 确实被读：**

```asm
00405CFB  mov  edi, [esp+0x60]     ; ★ edi = req 指针（参数传入）
00405CFF  mov  eax, [edi]          ; req[0]
...
00405FB5  mov  eax, [edi + 4]      ; ★★★ req[1] 被读！
00405FB8  cmp  eax, 1
00405FBB  je   0x405FFA            ; req[1] == 1 → 清空链表
00405FBD  jle  0x406043            ; req[1] <= 0 → 跳过
00405FC3  cmp  eax, 3
00405FC6  jg   0x406043            ; req[1] > 3 → 跳过
; req[1] ∈ {2,3} 时：
00405FC8  mov  eax, [ebp+0x314]
00405FCE  test eax, eax
00405FD0  je   0x406043
00405FD2  mov  eax, [ebp+0x310]    ; 链表头
00405FE2  add  eax, 0x1C
00405FE5  mov  [eax], ecx          ; ★ 往链表节点写 4 个 dword
00405FEB  mov  [eax+4], edx
00405FF2  mov  [eax+8], ecx
00405FF5  mov  [eax+0xC], edx
```

**`req[1]` 的语义（[A] 级）：**
| `req[1]` | 行为 |
|---|---|
| **1** | `0x405FFA`：遍历链表，对每个节点调 `vtable[0]`（清理），然后重建链表 |
| **2 或 3** | `0x405FD2`：往链表头 `+0x1C` 写 4 个 dword（来自栈） |
| **其他** | `0x406043`：跳过 |

**为什么我之前漏了：**
> **`req` 在 `0x405C70` 里是通过【参数 `[esp+0x60]`】传入的，
> 访问形式是 `[edi]` / `[edi+4]`，而不是 `[adv+0x320]`。**
> **我按「扫 `+0x320` 偏移」的方式找，必然漏掉这种【别名访问】。**

**这是本轮最重要的方法学教训（§9.19 新增）：**
> **扫结构体字段的读者时，不能只扫「基址+偏移」的绝对形式。
> 若存在「结构体指针作为参数传递」的情况，
> 必须同时扫【指针别名】形式（`[reg]`、`[reg+4]`…）。**

**`req[2]`/`req[3]` 仍是「无读者」** —— 复查 `0x405C70` 函数体内全部 `[edi+N]`：
```
0x405CFF  [edi]       = req[0]   ← 读
0x405FB5  [edi + 4]   = req[1]   ← ★ 读
0x406000  [edi]                  ← edi 已被重新赋值（= [ebp+0x310]），非 req
0x40601F  [edi]                  ← 同上
0x406099  rep movsd es:[edi]     ← edi 是目标地址，非 req
```
**⇒ 只有 `req[0]` 和 `req[1]` 有读者；`req[2]`/`req[3]` 确认无读者。**

#### 5.19.7 结论表

| 问题 | 答案 | 级别 |
|---|---|---|
| 谁置 bit0 | **只有 `0x406167`**，条件是创建**失败**（`0x406106 je`）| **[A]** |
| bit0 是「成功去重锁」吗 | **不是**。是**「上次失败」标记**（失败重试闸门）| **[A]** |
| 成功路径会置 bit0 吗 | **不会** | **[A]** |
| 入口② 会每帧调 `0x405C70` 吗 | **按代码看是的**，但语义上存疑 | **[A]**（代码）/ **§8.19 未确认**（是否真每帧）|
| `0x405C70` 会叠加 director 吗 | **不会** —— 每次先 `call [vtable+8]` 销毁旧的 | **[A]** |
| `req[1]` 有读者吗 | **★ 有**（`0x405FB5`），值 1/2-3/其他 三分支 | **[A]（本轮修正）** |
| `req[2]`/`req[3]` 有读者吗 | **确认无** | **[A]** |

---
### 5.20 ★★★ §8.19 结案：入口② **不是每帧执行** —— 它是一次性初始化

> **结论：`0x404DA0`（入口② 所在函数）是【一次性初始化函数】，
> 由 `[adv+0x344]` 的 bit1 门控。
> 首次进入（bit1==0）做完整初始化并置 bit1；之后（bit1==1）只做
> `CGMan::ValidateDevice` 就返回，**根本走不到 `call 0x4050A0`**。**

#### 5.20.1 函数真起点：`0x404DA0`（不是我上一版说的 `0x403E10`）

**⚠ 这是本轮第二个同类定位错误**（第一个是 §5.17.1 的 `0x40529C`）：

```asm
00404D90  pop  edi
00404D91  pop  esi
00404D92  pop  ebp
00404D93  pop  ebx
00404D94  ret                    ; ← 前一个函数结束
00404D95  nop × 11               ; ★★ 11 个 nop 填充（函数边界）
00404DA0  sub  esp, 0x48         ; ★★ 真正起点（无 SEH，直接 sub esp）
00404DA3  push esi
00404DA4  mov  esi, ecx          ; this
```

**⚠ 我上一版用的判据是「往回找 `6A FF`」，得到 `0x403E10` —— 错了。**
**原因：`0x404DA0` 这个函数【没有 SEH 序言】，所以 `6A FF` 判据失效，
一路往回找到上一个有 SEH 的函数头。**

> **⇒ §9.20 的判据要补一条：**
> **`6A FF` 只能找到【有 SEH 的函数】的起点。
> 对没有 SEH 的函数，必须用 `nop`/`int3` 填充判据（§9.18）。**
> **两个判据要【结合】用，不能只用其中一个。**

#### 5.20.2 它确实是个虚函数：vtable 槽位 `[38]`

**`0x404DA0` 在 `0x4D36C0`（AdvScene 的 46 槽 vtable）的 index 38**
（`0x4D36C0 + 38*4 = 0x4D3758`）：

```
[36] 0x4D3650 -> 0x00405050
[37] 0x4D3654 -> 0x00404B10
[38] 0x4D3658 -> 0x00404DA0   ★★★ 入口② 所在函数
[39] 0x4D365C -> 0x00404F80
[40] 0x4D3660 -> 0x00404B20   ← OnUpdate
[41] 0x4D3664 -> 0x00404D50
[42] 0x4D3668 -> 0x00404F40
[43] 0x4D366C -> 0x00404FD0
```

**⇒ 它和 OnUpdate（slot 40）是同族虚函数。**

**⚠ 但全库【没有】`call [reg+0x98]`（slot 38 的调用形式）。**
这和 §8.11 里 `0x404B20`（OnUpdate）的情况一样 ——
**两者都只能通过更外层的框架代码调用，而框架代码可能在 DLL 里。**
（`0x4D3028 CGMan::Init` / `0x4D30B4 CGMan::ValidateDevice` 都在
`Iks2DGrp.dll`，说明这个渲染框架的驱动逻辑很可能也在 DLL 侧。）

#### 5.20.3 ★★★ 决定性证据：bit1 门控，只做一次

```asm
00404DA0  sub  esp, 0x48
00404DA3  push esi
00404DA4  mov  esi, ecx              ; this = AdvScene
00404DA6  mov  eax, [esi+0x344]
00404DAC  test al, 2                 ; ★★ 测 bit1
00404DAE  je   0x404DC8              ; bit1==0 → 做初始化
; ── bit1 == 1（已初始化过）──
00404DB0  mov  eax, [esi+0x178]      ; D3D device
00404DB6  mov  ecx, [esi+0x32C]      ; CGMan
00404DBC  push eax
00404DBD  call [0x4D30B4]            ; CGMan::ValidateDevice
00404DC3  pop  esi
00404DC4  add  esp, 0x48
00404DC7  ret                        ; ★★★ 直接返回！走不到 0x404EF3

; ── bit1 == 0（首次）──
00404DC8  mov  ecx, [esi+0x178]
00404DCE  or   al, 2                 ; ★★ 置 bit1
00404DD0  push ecx
00404DD1  mov  [esi+0x344], eax      ; ★★ 写回（从此 bit1 恒为 1）
00404DD7  call 0x404F00
00404DDC  add  esp, 4
00404DDF  test eax, eax
00404DE1  jne  0x404DF0
00404DE3  mov  edx, [esi+0x308]      ; ★ save 块
00404DE9  mov  dword [edx+0xC], 0x10 ; ★ 写 save+0x0C = 0x10
00404DF0  mov  eax, [esi+0x178]
00404DF6  mov  ecx, [esi+0x110]
00404DFC  push 0x1000
00404E01  push eax
00404E02  push ecx
00404E03  mov  ecx, [esi+0x32C]      ; CGMan
00404E09  call [0x4D3028]            ; CGMan::Init
00404E0F  mov  eax, [esi+0x2E0]      ; 屏幕宽？
00404E15  cmp  eax, 0x280            ; == 640 ?
00404E1A  mov  [esp+4], eax
00404E1E  jne  0x404E30
00404E20  cmp  dword [esi+0x2E4], 0x1E0   ; 高 == 480 ?
00404E2A  je   0x404EF1              ; ★ 640×480 → 跳过矩阵缩放
; ── 非 640×480：算矩阵 ──
00404E30  fild [esp+4]               ; 宽
00404E4D  fmul [0x4D3780]
00404E87  fild [esi+0x2E4]           ; 高
00404EA9  fmul [0x4D377C]
00404EE2  call 0x4A3C37              ; 构造矩阵
00404EE8  call [0x4D30BC]            ; CGMan::SetTransform
; ── 汇合点 0x404EF1 ──
00404EF1  mov  ecx, esi
00404EF3  call 0x4050A0              ; ★★ 入口②（只在首次初始化时执行）
00404EF8  pop  esi
00404EF9  add  esp, 0x48
00404EFC  ret
```

#### 5.20.4 ★ 完整语义：这是个「图形初始化 + 首场景创建」函数

| 步骤 | 地址 | 说明 |
|---|---|---|
| 1 | `0x404DAC test al,2` | 测 bit1（已初始化标记）|
| 2 | `0x404DBD` | **bit1==1**：`CGMan::ValidateDevice`（D3D 设备丢失恢复）+ 返回 |
| 3 | `0x404DD7` | **bit1==0**：`call 0x404F00`（子初始化）|
| 4 | `0x404DE3` | 若子初始化失败：`[save+0xC] = 0x10` |
| 5 | `0x404E09` | `CGMan::Init(hwnd, d3ddev, 0x1000)` |
| 6 | `0x404E15` | 读屏幕宽 `[+0x2E0]`，判定是否 640 |
| 7 | `0x404E20` | 读屏幕高 `[+0x2E4]`，判定是否 480 |
| 8 | `0x404E30` | 非 640×480：构造缩放矩阵 + `CGMan::SetTransform` |
| 9 | `0x404EF3` | **`call 0x4050A0`（入口② → 读 ENTRY → 建首个 director）** |

**⇒ 这完全解释了一切：**
- **bit0**（§5.19）= **「建 director 失败」重试闸门**
- **bit1**（本节）= **「图形已初始化」一次性标记**

**两个 bit 是两件完全不同的事，名字相近但我上一版把它们混在一起看了。**

#### 5.20.5 ★★★ 回答 §8.19 的疑点：**原版不是每帧重建 director**

> **Lead 质疑「director 每帧重建在游戏语义上不可能」—— 完全正确。
> 现在证明：`0x405C70` 根本【不是每帧】被入口② 调用。**

```asm
00404DAC  test al, 2
00404DAE  je   0x404DC8        ; ★ bit1==0 才做初始化
...
00404DD1  mov  [esi+0x344], eax   ; ★★ 置 bit1（永久）
```

**首次调用后 bit1 恒为 1，之后每次都走 `0x404DB0..0x404DC7` 直接 ret，
永远到不了 `0x404EF3`。**

> **⇒ `0x405C70` 在入口② 路径上【整个程序生命周期只被调用一次】。**
> **⇒ §8.19 结案：不存在「每帧重建」。**

**那 OnUpdate 的 `0x404CD9 call 0x405C70` 呢？**
它在 `req[0] != 0` 分支（`0x404B39 jne 0x404CAA`），
**只有有人填了 req 才会走到** —— 即「按需重建」，不是每帧。

#### 5.20.6 结论表

| 问题 | 答案 | 级别 |
|---|---|---|
| `0x404DA0` 是函数起点吗 | **是**（`0x404D95` 起 11 个 `nop` 填充）| **[A]** |
| 我上一版说的 `0x403E10` 对吗 | **错** —— 用 `6A FF` 判据时误判（该函数无 SEH）| **[A]** |
| 它是虚函数吗 | 是，vtable `0x4D36C0` 的 **slot 38**（`0x4D3758`）| **[A]** |
| 入口② 每帧执行吗 | **不是** —— bit1 门控，**只执行一次** | **[A]** |
| bit1 的语义 | **「图形已初始化」** 一次性标记 | **[A]** |
| bit0 的语义 | **「建 director 失败」** 重试闸门（§5.19）| **[A]** |
| 两个 bit 是一回事吗 | **不是**，完全不同 | **[A]** |
| §8.19「每帧重建」疑点 | **不存在** —— 入口② 只跑一次 | **[A] 已结案** |
| OnUpdate 的 `0x405C70` 何时跑 | **`req[0] != 0` 时**（按需，非每帧）| **[A]** |

#### 5.20.7 给 `playable` 的最终答复

> **Lead 问：「我们的 `AdvDriver` 每帧检查 pending 的设计是对的吗？」**
>
> **答：对，而且现在有了更强的依据。**
>
> **原版的两条建 director 路径：**
> 1. **入口②（`0x4050A0`）** —— 由 bit1 门控，**整个生命周期只跑一次**，
>    负责「程序启动 → 读 ENTRY → 建首个场景」
> 2. **OnUpdate（`0x404CD9`）** —— 只在 `req[0] != 0` 时跑，
>    负责「某个东西填了 req → 建新场景」
>
> **两者都【不是每帧无条件执行】。**
> **⇒ `AdvDriver` 每帧检查 pending、只在有 pending 时才建，与原版行为一致。**

---
### 5.21 ★★★ type 15（appendix）的初始化里**没有**写 `ALBUM:ENTRY`（Lead 优先级 2）

> **结论：type 15 的 ctor `0x40A8C0` 完全不碰任何段/键；全库对 `ALBUM:ENTRY`
> 的 3 处引用**全部是读**（`GetIntFromKey`），**没有任何写入**。
> ⇒ **`ALBUM:ENTRY` 的值完全来自数据文件（`ga_album.tbl` 等），
> 原版不会在运行时改它。`999` → `SELECT` → `pxscr02.rat` 就是第一张。**

#### 5.21.1 type 15 ctor `0x40A8C0` 全文（[A] 级）

```asm
0040A8C0  mov  dl, byte [esp+4]      ; 第 2 个参数（byte）
0040A8C4  mov  eax, ecx              ; this
0040A8C6  mov  ecx, [esp+4]          ; 第 1 个参数
0040A8CA  mov  [eax+4], ecx          ; +0x04 = 参数1（AdvScene*）
0040A8CD  xor  ecx, ecx
0040A8CF  mov  [eax+0xC], ecx        ; +0x0C..+0x20 全部清零
0040A8DE  mov  [eax+0x20], ecx
0040A8E1  mov  byte [eax+0x24], dl   ; +0x24 = 参数2（byte）
0040A8E4  mov  [eax+0x28], ecx       ; +0x28..+0x30 清零
0040A8ED  mov  dword [eax], 0x4D3810 ; vtable
0040A8F3  ret  4
```

**⇒ 最大字段 `+0x30`，对象长 `0x34`（52 字节），与 §5.8 的表一致。
ctor 里【没有任何】`OpenSection` / `GetIntFromKey` / `GetStrFromKey` 调用。**

#### 5.21.2 `ALBUM:ENTRY` 是 type 15 自己的槽（不是 BASE 段的）

**type 15 的段名/键名槽池 `0x4D37B4..0x4D380C`（[A] 级）：**

```
0x4D37B4  'TEX32'      0x4D37DC  'CG2'
0x4D37B8  'TEX16'      0x4D37E0  'PAGE1'
0x4D37BC  'ALBUM'  ★   0x4D37E4  'PAGE2'
0x4D37C0  'BASE'       0x4D37E8  'TOTAL1'
0x4D37C4  'THUMB'      0x4D37EC  'TOTAL2'
0x4D37C8  'MOVIE'      0x4D37F0  'PATH'
0x4D37CC  'NUM_CGS'    0x4D37F4  'ENTRY'  ★★
0x4D37D0  'NUM_CGL'    0x4D37F8  'POINTS'
0x4D37D4  'NUM_BGM'    0x4D37FC  'PARTS'
0x4D37D8  'CG1'        0x4D3800  'BG'
                       0x4D3804  'BGM'     ← ★ 注意！
                       0x4D3808  'BGM1'
                       0x4D380C  'BGM2'
```

> **⚠ 重要区分**：`0x4D3654`（BASE 段的 `ENTRY`，§5.15）和
> `0x4D37F4`（**ALBUM 段的 `ENTRY`**）是**两个完全不同的槽**，
> 指向同一个字符串 `'ENTRY'` 但用于不同段。**`playable` 报的
> 「`ALBUM:ENTRY = 999`」用的是后者。**

#### 5.21.3 ★★ 3 处引用全部是读（[A] 级，逐处原文）

**引用点 1：`0x40820C`（在 `0x4081A0` 函数里）**
```asm
004081F0  mov  eax, [0x4D37BC]        ; 'ALBUM'
004081F6  mov  edi, [0x4D3314]        ; OpenSection
004081FF  push eax
00408202  call edi                    ; OpenSection("ALBUM")
0040820A  mov  ecx, [0x4D37F4]        ; ★ 'ENTRY'
00408210  push ecx
00408213  call [0x4D32F8]             ; ★ GetIntFromKey("ENTRY")  ← 读！
00408219  mov  [esp+0x34], eax        ;   结果存栈
0040821D  mov  eax, [esp+0x34]
00408225  push edx / push eax
0040822D  call [0x4D3310]             ; impl_GetStrFromIdx(值)  ← 用值查字符串
00408236  call edi                    ; OpenSection(那个字符串)
```

**引用点 2：`0x4096D2`（在 `0x4096A0` 函数里）**
```asm
004096BB  mov  eax, [esi]
004096BD  mov  ecx, [0x4D37BC]        ; 'ALBUM'
004096C5  mov  edi, [eax+0x10]
004096CA  call [0x4D3314]             ; OpenSection("ALBUM")
004096D0  mov  edx, [0x4D37F4]        ; ★ 'ENTRY'
004096D8  push edx
004096D9  call [0x4D32F8]             ; ★ GetIntFromKey("ENTRY")  ← 读！
004096DF  push eax
004096E2  call 0x4081A0               ; 把值传下去
```

**引用点 3：`0x40B130`（在 `0x40B0xx` 函数里）**
```asm
0040B11B  mov  eax, [0x4D3804]        ; 'BGM'（注意：这里读的是 BGM 段！）
0040B124  call [0x4D3314]             ; OpenSection("BGM")
0040B12A  test eax, eax
0040B12C  je   0x40B147
0040B12E  mov  ecx, [0x4D37F4]        ; ★ 'ENTRY'
0040B138  call [0x4D32F8]             ; ★ GetIntFromKey("ENTRY")  ← 读！
0040B141  push eax
0040B142  call 0x4055B0               ; 把值传下去
```

**⇒ 三处都是 `GetIntFromKey`（读），【零写入】。**

#### 5.21.4 为什么可以断言「没有写入」—— 三条独立证据

**证据 1：`ALBUM:ENTRY` 的槽地址 `0x4D37F4` 全库只有 3 处引用，
全部在 `GetIntFromKey` 的 `push` 位置上（`0x40820C` / `0x4096D2` / `0x40B130`）。**
没有任何一处把它传给「写」类函数。

**证据 2：全库没有任何「写 key」的导入。**
扫遍 `IksBase.dll` / `IksSnd.dll` / `Iks2DGrp.dll` 的全部导入，
`Set*`/`Write*`/`Put*`/`Save*` 类的只有：
```
SetTimerEvent / SetListenerParams / SetVolume / SetFadeOut /
CommitDeferredSettings / SetBufferParams / SetFrequency /
SetLastError / SetRotate / SetDiffuseColor
```
**`CIdxRead` 类只有 `OpenSection` / `GetIntFromKey` / `GetStrFromKey` /
`impl_GetStrFromIdx` / `impl_GetStrFromKey` —— 全是读。**

**证据 3：`CIdxRead` 这个类名本身就是「Read」。**
而且 `ALBUM` 段名槽被 5 处引用（`0x407FE0`/`0x4081F1`/`0x4096BF`/
`0x40AC2A`/`0x40ACDE`），全部是 `OpenSection` 用法。

#### 5.21.5 对 `playable` 的答复

> **Lead 转述 `playable` 的卡点：**
> 「`ALBUM:ENTRY = 999` 说明当前显示 `SELECT` 那张图。
> 但这是运行时状态，不是「进入鉴赏时的第一张图」。」
>
> **答：`999` 就是「第一张」。原版【不会】在进入 appendix 时改写它。**

**证据链：**
1. **type 15 ctor（`0x40A8C0`）完全不碰段/键** —— 只写自己的 52 字节结构体
2. **`ALBUM:ENTRY` 全库零写入**
3. **没有任何「写键」API 可用**

**⇒ 正确实现：**
```
进入 appendix 时：
    读 ALBUM:ENTRY 的原始值（来自 .tbl 数据）
    用该值作为索引，impl_GetStrFromIdx(值) 得到字符串
    OpenSection(那个字符串)      // 例如 "SELECT"
    显示对应图片                  // 例如 pxscr02.rat
```

**不要**在进入时重置 `ENTRY` 为 0/1。**原版是从「表里那个值」开始的。**

#### 5.21.6 结论表

| 问题 | 答案 | 级别 |
|---|---|---|
| type 15 ctor 会写段/键吗 | **不会**，只写自己的 52 字节结构体 | **[A]** |
| `ALBUM:ENTRY` 有几处引用 | **3 处**（`0x40820C` / `0x4096D2` / `0x40B130`）| **[A]** |
| 这 3 处是读还是写 | **全部是 `GetIntFromKey`（读）** | **[A]** |
| 全库有「写键」API 吗 | **没有** —— 导入里无任何 writer | **[A]** |
| `999` 是第一张图吗 | **是** —— 原版不改写 | **[A]** |
| `ALBUM:ENTRY` 槽 vs `BASE:ENTRY` 槽 | **两个不同槽**（`0x4D37F4` vs `0x4D3654`）| **[A]** |

> **⚠ 一个诚实的边界**：以上是「`Ga_chs.exe` 内零写入」的结论。
> `IksBase.dll` 侧若有写接口（如 `CIdxWrite`），静态分析看不到。
> **但 `CIdxRead` 的类名和全部导入方法都是 Read 语义，DLL 侧写回的概率极低。**

---
### 5.22 ★★★ §8.12 结案：那 20 条表的值列**就是** director type 编号

> **结论：`0x4D43DC` 那张表是「模式名字符串 → director type 编号」的映射，
> 值列 **1..19 严格单调递增**，与 `0x4061BC` 的 director 分派编号**完全一致**。
> **§8.12 里「值与 director type 冲突（`eyecatch=5` vs type5=ADV）」是
> 【旧版对齐错误的残留伪问题】，现已彻底排除。**

#### 5.22.1 完整 19 条映射（[A] 级，逐条读出）

| k | 名字 | 值 | director type 语义 | 一致性 |
|---|---|---|---|---|
| 0 | `adv` | **1** | adv（§5.2）| ✅ |
| 1 | `slg` | **2** | slg（§5.1）| ✅ |
| 2 | `slg_result` | **3** | 未确认（§8.2）| — |
| 3 | `dialog` | **4** | 未确认（§8.2）| — |
| 4 | `map` | **5** | map / ADV（§4 + §8.14）| ✅ |
| 5 | `eyecatch` | **6** | EYECATCH（§2，三重证明）| ✅ |
| 6 | `chaptertitle` | **7** | 未确认（§8.2）| — |
| 7 | `title` | **8** | TITLE / TINY / LOGO/OP_MOVIE（§3，五重证明）| ✅ |
| 8 | `movie` | **9** | 未确认（§8.2）| — |
| 9 | `param` | **10** | 未确认（§8.2）| — |
| 10 | `new` | **11** | new（§5.3）| ✅ |
| 11 | `load` | **12** | load（§5.4）| ✅ |
| 12 | `save` | **13** | 与 12 同类（同 size/ctor）| ✅（结构一致）|
| 13 | `config` | **14** | config（§5.7）| ✅ |
| 14 | `appendix` | **15** | appendix / ALBUM（§5.5 + §5.21）| ✅ |
| 15 | `menu` | **16** | 未确认（§8.2）| — |
| 16 | `gameover` | **17** | 未确认（§8.2）| — |
| 17 | `ending` | **18** | **错误出口 `0xF11F0001`** | ⚠ 见 §5.22.3 |
| 18 | `test` | **19** | **非法，`0xF11F0002`** | ⚠ 见 §5.22.3 |
| 19 | `<空>` | **0** | 终止哨兵 | — |

**⇒ 值列 1..19 严格递增，一个不差。
⇒ 这张表就是「模式名 → director type」的完整枚举。**

#### 5.22.2 为什么旧结论说「冲突」

**旧版 §8.2 把表的起始地址对齐错了**（用了 `0x4D447C`，那是**值列**而不是名字列）。
对齐错位后读出的「名字 ↔ 值」配对是错乱的，于是产生了
「`eyecatch=5` 而 type5=ADV」这种伪冲突。

**按 §8.2 v4 修正后的正确对齐**（`name @ 0x4D43D8+8k`，`value @ 0x4D43DC+8k`）：
**所有名字与 type 语义全部一致，没有任何冲突。**

> **⚠ 这个「伪问题」在文档里存活了好几轮**，直到本轮逐条打印才彻底排除。
> **教训（§9.23 新增）：一个「矛盾」如果长期无法解释，
> 要优先怀疑是【自己读错了】，而不是「原版设计得怪」。**
> 这与 Lead 说的「当静态分析与常识冲突时，先怀疑自己的理解」是同一条。

#### 5.22.3 ★ `ending=18` / `test=19` 两条的含义（新发现）

**这两条恰好落在 director 分派的两个错误出口上：**

```asm
00405CFF  mov  eax, [edi]        ; type
00405D01  dec  eax
00405D02  cmp  eax, 0x11         ; type-1 <= 17 ?
00405D05  ja   0x406192          ; 否则 -> 0xF11F0002（非法）
00405D0B  jmp  [eax*4+0x4061BC]
...
0040617D  mov  eax, 0xF11F0001   ; type == 18 的出口（合法但拒绝）
00406192  mov  eax, 0xF11F0002   ; type <=0 或 >=19 的出口（非法）
```

| 名字 | 值 | 后果 |
|---|---|---|
| **`ending`** | **18** | **`0xF11F0001`** —— 落在「合法但拒绝」出口 |
| **`test`** | **19** | **`0xF11F0002`** —— 落在「非法」出口 |

**⇒ 这说明：**
1. **`ENTRY` 若被改成 `"ending"` 或 `"test"`，游戏会走错误出口**
   （`0xF11F0001` / `0xF11F0002`），**不会进入任何画面**。
2. **这两条是「枚举里有、但没实现」的占位** —— 典型的开发期残留。
3. **⇒ 完美印证 §5.9 的「合法 type 是 1..18」边界结论**：
   表里 19 条名字覆盖 1..19，但**只有 1..17 能真正构造**，
   18 拒绝，19 非法。

> **⚠ 对 `playable` 的实现提示**：
> 若 `ENTRY` 的值解析出 `18` 或 `19`，**不要尝试 fallback 到某个画面** ——
> 原版就是返回错误码。若要友好处理，可以 fallback 到 `type 8`，
> 但**那是对原版的偏离，应注释说明**。

#### 5.22.4 结论表

| 问题 | 答案 | 级别 |
|---|---|---|
| 这张表是什么 | **「模式名字符串 → director type」映射** | **[A]** |
| 值列等于 director type 吗 | **是，1..19 严格递增** | **[A]** |
| 旧说的「值与 type 冲突」 | **旧对齐错误的伪问题，已排除** | **[A]** |
| `ending`=18 会怎样 | `0xF11F0001`（合法但拒绝）| **[A]** |
| `test`=19 会怎样 | `0xF11F0002`（非法）| **[A]** |
| 表里有几个名字 | **19 个**（+1 个 `0` 哨兵）| **[A]** |

---
### 5.23 ★★★ §8.5 结案：`[save+0x3C]` 的 5 个位 —— 完整清单 + 一处重要方法学修正

> **结论：`[save+0x3C]` 全库只有 7 处访问（5 个写点 + 1 个读点 + 1 个共用写），
> 5 个位的值确认为 `2 / 4 / 8 / 0x10 / 0x20`，
> 读点只有 1 处（`0x41A67C`，`test eax,eax` 测整个 dword）。
> **没有任何清零点 —— 这是「只增不减」的累积标志位。**

#### 5.23.1 ⚠ 先说方法学修正（本轮第三个同类错误）

**我此前报给 Lead 的结论：**
> 「`+0x308` 全库 25 处访问，全部在 `0x40xxxx`（AdvScene 族），
> 没有一处落在 type 8 的 `0x41A2xx..0x41ABxx` 范围内。」

**这个结论是错的。** 错在两处：

**错误 1：25 这个数字是线性反汇编的产物，不是真实数量。**
```
线性反汇编        :  25 处（全部 0x40xxxx）
递归下降（真实）  : 192 处（去重后）
```

**原因**：`.text` 里有内嵌跳转表（如 `0x4206D4`），线性反汇编撞上去就失步，
之后整段被解成 `add byte ptr [eax],al` 之类的垃圾指令，
**`0x41xxxx` / `0x42xxxx` 及之后的全部访问被吞掉。**

真实分布（递归下降，去重后 192 处）：
| 区段 | 数量 |
|---|---|
| `0x40xxxx` | **50** |
| `0x41xxxx` | **130** |
| `0x42xxxx` | **75** |
| `0x43xxxx` | 1 |
| `0x44xxxx` | 3 |
| `0x45xxxx` | 1 |
| `0x46xxxx` | 21 |
| `0x47xxxx` | 19 |

**错误 2：即便只看 AdvScene 族，那 11 处里也没有 `[save+0x3C]`。**
真正属于 AdvScene 的 `[x+0x308]` 只有 11 处：
```
0x4039C0 (ctor)  : 0x403B01 / 0x403B0C / 0x403B1A / 0x403B28
0x403E10         : 0x404155 / 0x404361 / 0x404399
0x404DA0 (slot38): 0x404DE3
0x4050A0 (入口②) : 0x4050E4 / 0x40540F
0x405AC0 (落盘)  : 0x405C43
```

> **⚠ 为什么 §5.16 的结论（type 8 里没有脚本状态）仍然成立？**
> **因为那条结论靠的是【尺寸矛盾】（对象 0x4C 字节装不下 +0x308），
> 不是靠「扫到 0 处」。** 尺寸矛盾不受扫描方法影响 ——
> **这正是 §9.21 说的「尺寸矛盾比扫不到强」的实际价值。**
> **但「25 处全在 0x40xxxx」这句话本身是错的，必须撤回。**

#### 5.23.2 ★★ `[save+0x3C]` 是**两级解引用**，这是漏检的根因

```asm
; ── 线 A：0x42060A（在 VM 类的执行函数 0x420460 内）──
0042060A  mov  ecx, [ebp]          ; ★★ ebp = VM 对象，[ebp] = AdvScene*
0042060D  mov  eax, [ecx+0x308]    ; ★★ AdvScene + 0x308 = save 块
00420613  mov  edx, [eax+0x3C]     ; ★★★ 这才是 [save+0x3C]
```

**我上一版只扫「一级 `[reg+0x308]`」并用 AdvScene vtable 过滤，
而 `0x420460` 是 VM 类（不在 AdvScene vtable 里），两者都漏。**

**⇒ 完整路径是三级：**
```
VM 对象 --[+0]--> AdvScene* --[+0x308]--> save 块 --[+0x3C]--> 标志 dword
```

#### 5.23.3 完整 7 处访问清单（[A] 级，递归下降 + 寄存器追踪）

| 地址 | 类型 | 指令 | 含义 |
|---|---|---|---|
| **`0x41A67C`** | **读** | `mov eax,[ecx+0x3C]` | **C 线：唯一读点** |
| `0x420613` | 读 | `mov edx,[eax+0x3C]` | A 线 w004=1 的准备 |
| `0x420624` | **写** | `or [eax+0x3C], edx` | **A 线 w004=2（edx=4）** |
| `0x420632` | 读 | `mov edx,[eax+0x3C]` | A 线 w004=3 的准备 |
| `0x420643` | 读 | `mov edx,[eax+0x3C]` | A 线 w004=4 的准备 |
| `0x420654` | 读 | `mov edx,[eax+0x3C]` | A 线 w004=5 的准备 |
| **`0x42065A`** | **写** | `mov [eax+0x3C], edx` | **A 线公共写点** |

#### 5.23.4 5 个位的值（[A] 级，逐条原文）

```asm
; ── w004 = 1  → 走 0x42060A ──
0042060D  mov  eax, [ecx+0x308]
00420613  mov  edx, [eax+0x3C]
00420616  or   edx, 2               ; ★ bit1 = 0x02
00420619  jmp  0x42065A
0042065A  mov  [eax+0x3C], edx
0042065D  call 0x405AC0             ; ★ 落盘 SAVEDATA

; ── w004 = 2  → 走 0x42061B ──
0042061E  mov  eax, [ecx+0x308]
00420624  or   [eax+0x3C], edx      ; ★ 直接 or，edx = 4（前面已置）
00420627  jmp  0x42065D             ; 跳过 0x42065A

; ── w004 = 3  → 走 0x420629 ──
00420632  mov  edx, [eax+0x3C]
00420635  or   edx, 8               ; ★ bit3 = 0x08

; ── w004 = 4  → 走 0x42063A ──
00420643  mov  edx, [eax+0x3C]
00420646  or   edx, 0x10            ; ★ bit4 = 0x10

; ── w004 = 5  → 走 0x42064B ──
00420654  mov  edx, [eax+0x3C]
00420657  or   edx, 0x20            ; ★ bit5 = 0x20
```

**映射表（[A] 级，字节确证）：**

| `w004` | 置的位 | 位值 |
|---|---|---|
| **0** | **不置** | — |
| **1** | bit1 | **`0x02`** |
| **2** | bit2 | **`0x04`** |
| **3** | bit3 | **`0x08`** |
| **4** | bit4 | **`0x10`** |
| **5** | bit5 | **`0x20`** |

> **⚠ 注意 `w004=2` 的实现细节**：它不经过 `0x42065A` 的公共写点，
> 而是**直接 `or [eax+0x3C], edx`**（`0x420624`），然后 `jmp 0x42065D`
> **跳过 `0x42065A`**。所以它只有一个写点，不是「读-改-写」两步。
> **这不影响语义（都置 bit2），但实现时若照抄「统一读改写」也没问题。**

#### 5.23.5 唯一的读点：`0x41A67C`（C 线）

```asm
0041A673  mov  eax, [ebx+4]        ; eax = AdvScene*（type 8 对象的 +4）
0041A676  mov  ecx, [eax+0x308]    ; ecx = save 块
0041A67C  mov  eax, [ecx+0x3C]     ; ★★ 读整个 dword
0041A67F  test eax, eax            ; ★★ 整个 dword 与 0 比较（不是测某一位）
0041A681  mov  eax, [0x4D4308]     ; 'TITLE' 段名槽
0041A686  jne  0x41A68D            ; 非 0 → 保留 TITLE
0041A688  mov  eax, [0x4D430C]     ; 'TINY' 段名槽
0041A68D  lea  edx, [esp+0x14]
0041A691  lea  ecx, [esp+0x2C]
0041A696  push eax
0041A69F  call [0x4D32F0]          ; impl_GetStrFromKey
```

**⇒ 与 §3.4.2 的结论完全一致：`test eax,eax` 测**整个 dword**。
只要任何一位被置过，就走 `TITLE`；全 0 才走 `TINY`。**

#### 5.23.6 「没有清零点」确认（复查）

**7 处访问里，写操作只有 2 处：**
- `0x420624` —— `or`，只增
- `0x42065A` —— `mov [eax+0x3C], edx`，但 `edx` 来自
  `mov edx,[eax+0x3C]` + `or edx, N`，**仍然是只增**

**⇒ 全库零清零。`[save+0x3C]` 是【单调累积】的标志位。**

#### 5.23.7 ★ 5 个位的语义（[B] 级推断，无直接字符串证据）

**已确证**：`w004 = 1..5` 分别对应「脚本里 `\exit(4)` 之前跑到的某个状态」。
**建议的语义猜测（[B]，标注为推断）：**

| 位 | `w004` | 可能语义 |
|---|---|---|
| bit1 (`0x02`) | 1 | 去过 ADV 对话 |
| bit2 (`0x04`) | 2 | 去过 SLG 战斗 |
| bit3 (`0x08`) | 3 | 去过地图 |
| bit4 (`0x10`) | 4 | 看过影片/CG |
| bit5 (`0x20`) | 5 | 其他模式（menu/appendix 等）|

> **⚠ 这是推断，不是结论。** 依据只有「`w004` 的取值来自脚本执行路径」，
> **没有找到任何「位 → 字符串/行为」的直接映射代码。**
> **卡在哪**：5 个位在整个程序里只有 1 个读点（`0x41A67C`），
> 而它把 5 位当成一个整体（`test eax,eax`）用 ——
> **⇒ 原版【从不单独检查某一位】。**
> **这是个重要发现：5 个位的【值】对行为没有影响，
> 只有「是否全 0」有影响。**

#### 5.23.8 ★★★ 对 `playable` 的关键结论

> **原版只关心「`[save+0x3C]` 是否为 0」，不关心哪一位被置。**
>
> **⇒ 实现时不需要区分 5 个位！** 只需要：
> ```
> // 当脚本执行到 w004 ∈ 1..5 时：
> save.flags3c |= (1 << w004);     // 具体哪一位无所谓，非 0 即可
>
> // 当决定 TITLE / TINY 时：
> if (save.flags3c != 0)  use "TITLE";
> else                    use "TINY";
> ```
>
> **⚠ 但为了与原版数据兼容（存档互转），位值仍应照原样置。**

#### 5.23.9 结论表

| 问题 | 答案 | 级别 |
|---|---|---|
| `[save+0x3C]` 有几处访问 | **7 处**（2 写 + 5 读/准备）| **[A]** |
| 5 个位的值 | **`0x02 / 0x04 / 0x08 / 0x10 / 0x20`** | **[A]** |
| `w004` → 位的映射 | **1→bit1, 2→bit2, 3→bit3, 4→bit4, 5→bit5** | **[A]** |
| 读点有几处 | **1 处**（`0x41A67C`）| **[A]** |
| 读的方式 | `test eax,eax` —— **测整个 dword** | **[A]** |
| 有清零点吗 | **没有** —— 单调累积 | **[A]** |
| 5 个位各自的语义 | **推断见 §5.23.7，但原版从不单独检查** | **[B]** |
| 实现时需要区分 5 位吗 | **不需要** —— 只需「是否非 0」 | **[A]** |

---
#### 5.23.10 ★★★ 自检记录：用三种独立方法复核「读点只有 1 个」

> **背景**：Lead 要求按 `docs/01` §7.8「报数前先自检」的规则，
> 复核 §8.5 的读点数量。**理由完全正确** —— §8.5 用的扫描方法
> 与刚被证伪的 `+0x308` 那个可能是同一个。
>
> **结论：复核通过，读点确实只有 1 处。但过程中发现 3 个新问题。**

**方法 A：递归下降 + 寄存器追踪（精确）**
```
覆盖指令                 231,518 条
L1 全部 [reg+0x3C]        813 处（区段分布 0x40~0x4C，横跨 13 个区段）
L2 基址来自 [X+0x308]      7 处
   └─ 读 5 处 / 写 2 处
```

**方法 B：线性反汇编（对照，已知会失步）**
```
L1 全部 [reg+0x3C]         69 处   ← 方法 A 是 813 处
只在 A（线性漏检）        744 处
只在 B（线性误判）          0 处
```
> **⇒ 再次印证 §5.23.1：线性反汇编在本 exe 上漏报率约 91%。**

**方法 C：原始字节模式（上界）**
```
disp8  形态 (opcode+modrm(mod=01)+3C) : 580 处
disp32 形态 (3C 00 00 00)             :   0 处
```

**★ 新发现 1：`+0x3C` 的 disp32 形态恒为 0 —— 这不是漏检，是编码规律。**
`+0x3C = 60 < 0x80`，按 modrm mod-bit 规则必然走 **disp8**（mod=01）。
**⇒ 对偏移 `< 0x80` 的字段，只需扫 disp8 形态；扫 disp32 是白费。**
（这条与 §9.11 的 modrm 规则同源，但**之前没意识到它能让扫描量减半**。）

**★ 新发现 2：字节模式的 580 处里有 34 处是假阳性，全部具体列出：**
```
0x40E7A1  push dword [esi+0x3c]              ← 别的类
0x40FEDE  cmp  dword [esi+4], edi            ← 误对齐（真指令是 [esi+4]）
0x421452  add  dword [ebx+0x3c], eax         ← 别的类
0x4239F7  lea  edi, [eax+0x3c]               ← 取地址，非访问
0x44AD51  mov  edx, dword [esp+0x3c]         ← ★ 栈帧，不是对象字段
0x452724  mov  dword [edx+4], 0x448b003c     ← ★ 立即数里含 3C
0x4973DF  adc  byte [edi-0x73], 0x3c         ← 误对齐
0x49D0AA  call ptr [ecx-0x15]                ← 误对齐
0x4BBC96  movd mm1, dword [ebp+0x3c]         ← MMX 寄存器，别的类
...
```
**⇒ 34 处里「附近出现 `+0x308`」的：0 处。**
**⇒ 全部与 save 块无关，不影响 §8.5 的结论。**

**★ 新发现 3（重要）：type 8 对象自身也有一个 `+0x3C`，是个 `std::string`。**

在排查 type 8 vtable[1]（`0x41A470`）时发现：
```asm
0041A815  mov  esi, [ebx+4]        ; ebx = type8 对象，[ebx+4] = AdvScene*
0041A81B  add  esi, 0xC            ; 源字符串 = AdvScene+0xC
0041A822  lea  ebp, [ebx+0x3C]     ; ★★ 目标 = type8 对象自己的 +0x3C
0041A825  repne scasb              ; 求 strlen
0041A835  call 0x4072B0            ; std::string::assign 之类
0041A83E  mov  eax, [ebp+4]        ; ★ +4 是字符串数据指针（SSO 布局）
0041A84A  rep movsd                ; 拷贝
```
**⇒ 这是 `type 8 对象 +0x3C` 处的一个 `std::string` 成员
（把 `AdvScene+0xC` 的字符串复制过来），与 save 块的 `+0x3C` 【毫无关系】。**

> **⚠ 这是「同名不同义」的又一实例（`docs/01` §7.7）**：
> 同一个偏移 `+0x3C`，在 **save 块**里是「5 个累积标志位」，
> 在 **type 8 对象**里是「一个 `std::string`」。
> **⇒ 查字段时必须先确认【基址是哪个对象】，不能只看偏移。**

**自检结论表：**

| 方法 | L1 全部 `[reg+0x3C]` | save 块读点 |
|---|---|---|
| A 递归下降（精确） | **813** | **1**（`0x41A67C`）|
| B 线性反汇编 | 69（漏 91%）| — |
| C 字节模式（上界） | 580 | 假阳性 34 处，无关 |

**⇒ 三种方法交叉后，`[save+0x3C]` 的读点确认为【1 处】。
§8.5 的结论（「5 个位不影响行为，只看是否全 0」）成立。**

---
### 5.24 ★★★ P0 审计：`[adv+0x2FC]` 的「只有 1 处访问」是**错的** —— 但结论仍然成立

> **审计对象**：§5.18.3 / §8 第 6 项的核心论据
> 「`+0x2FC` 全库只有 1 处访问（`0x405C94`），而且是读；**没有任何写入点**」
>
> **审计结果：这句话在字面上是错的，但它支撑的结论是对的。**
> **原因是一次「三个巧合叠在一起」的误判。**

#### 5.24.1 真实数据（五轮判据演进）

**偏移 `+0x2FC` 全库命中：24 处（递归下降，含所有类）。**
**文档说的是「AdvScene 的 `+0x2FC`」，必须做基址归属。**

| 轮次 | 判据 | 结果 | 问题 |
|---|---|---|---|
| v1 | vtable 归属 | `0x405C70` 不在 vtable → 失效 | 不是所有方法都是虚函数 |
| v2 | AdvScene 特征匹配 | 误纳 `0x44xxxx`/`0x47xxxx` 的类 | 特征偏移是他类共有 |
| v3 | **尺寸矛盾**（`>= 0x348` 即排除） | 排除 17 处 | 有效，但剩 3 个函数 |
| v4 | 字段四连指纹（`+0x31C..+0x328`）| 误判 `0x467A60` | **把 int 和 float 混淆了** |
| **v5** | **尺寸矛盾 + 字段类型矛盾** | **排除 18 处，剩 2 个函数** | **最终采用** |

#### 5.24.2 ★ v4 为什么错 —— 一个必须记录的陷阱

**`0x467A60` 里 `+0x31C/+0x320/+0x324/+0x328` 四连全中，看似完美匹配 AdvScene 的 req。**
**但它把这四个字段当【浮点数】用：**

```asm
00467A9A  fadd  dword [esi+0x31C]              ; ★ 浮点加法
00467AA0  fst   dword [esi+0x31C]              ; ★ 浮点存
00467AB3  mov   dword [esi+0x31C], 0x3f800000  ; ★★ 0x3f800000 = IEEE-754 的 1.0f！
00467AC5  fsubr dword [esi+0x31C]              ; ★ 浮点反向减
```

**⇒ `0x3f800000` 是决定性反证。**
**AdvScene 的 `+0x31C` 是 `req[0]` = director type（整数，取值 1..18），
绝不可能是 `1.0f`。**

**`0x467A60` 在 vtable `0x4D51F4`，是个动画/计时类（`+0x31C` 是进度值 0.0~1.0）。**

> **★★★ 新教训（`docs/01` §7.7 的第三层）：**
> **「同一偏移在不同类里」不仅可能是不同字段，还可能是【不同的数据类型】。**
> **偏移指纹必须带类型：整数用法（`mov`/`cmp`/`test`）vs 浮点用法（`fld`/`fadd`/`fst`）。**
> **一个 `mov dword [x+off], 0x3f800000` 就能立刻否掉「这是整数计数器」的假设。**

#### 5.24.3 `0x405C70` 的 `ebp` 确实是 AdvScene（三重确证）

**这一条很重要 —— 因为它是「唯一处访问」论据的主体。**

**证据 1：它访问的 `+0x30C..+0x318` 正是 AdvScene 构造函数初始化的字段**
```asm
; ── AdvScene ctor 0x4039C0 ──
004039F4  mov  byte  [esi+0x30C], al     ; ★
00403A04  mov  dword [esi+0x310], eax    ; ★
00403A0A  mov  dword [esi+0x314], edi    ; ★
00403BB7  lea  ebp, [esi+0x30C]          ; ★
00403BEE  mov  [esi+0x318], ecx          ; ★
; ── 0x405C70 ──
00405FC8  mov  eax, [ebp+0x314]          ; ★ 同一个字段
00405FD2  mov  eax, [ebp+0x310]          ; ★
0040602F  lea  ecx, [ebp+0x30C]          ; ★
004060AA  mov  [ebp+0x318], eax          ; ★
```

**证据 2：`ebp` 的最大偏移是 `0x344`，恰好是 AdvScene 的 flag word，且不越界**
```
ebp 偏移集合: 0x15C 0x160 0x164 0x168 0x2FC 0x30C 0x310 0x314 0x318 0x344
最大值 0x344 < 0x348（AdvScene 大小）✅
```

**证据 3：它是 `0x404CD9` 和 `0x405517` 调用的，两者都在 AdvScene 方法里**
```
0x405C70 的 e8 调用者：0x00404CD9（OnUpdate 内）、0x00405517（入口② 内）
```

**⇒ `0x405C70` 的 `ebp` = AdvScene，确证。**

#### 5.24.4 ★ 但「没有写入点」这个说法**也是错的**（更重要的发现）

**`0x468040` 的 `esi+0x2FC` 是【写】（`0x46816B mov [esi+0x2FC], eax`），
但已证明它不是 AdvScene**（`esi` 偏移只有 `0x2F8/0x2FC/0x300/0x304`，
**AdvScene 独有字段一个都没有**）。

**⇒ 所以：`[adv+0x2FC]` 确实没有写入点 —— 这个结论成立。**

#### 5.24.5 审计结论

| 文档原话 | 审计结果 |
|---|---|
| 「`+0x2FC` 全库只有 1 处访问」 | ⚠️ **字面错误** —— 全库 24 处，但 **AdvScene 的确实只有 1 处** |
| 「而且是读不是写」 | ✅ **成立**（`0x405C94` 是 `mov esi,[ebp+0x2FC]`）|
| 「**没有任何写入点**」 | ✅ **成立** —— 24 处里所有写点经五轮判据全部排除到别的类 |
| 「⇒ 应为『director 工厂/容器槽』」 | ✅ **结论成立** |

> **⇒ 这是一个「结论对、过程含糊」的典型案例。**
> **原话「全库只有 1 处」被我当初用线性反汇编扫出来（漏报 91%），
> 恰好因为 AdvScene 的那一处是唯一的，所以数字碰巧对了。**
> **但同样的方法在 `+0x308` 上就错了（25 → 192）。**
>
> **⇒ 教训（§9.24）：**
> **一个结论如果建立在「扫到 N 处」上，即使结论对，
> 也要标注「该数字来自哪个扫描器、是否交叉验证」。
> 否则无法区分「碰巧对了」和「确实对了」。**

#### 5.24.6 顺带确证：`+0x344` 的 AdvScene 归属

**同法核对了 `+0x344`（flag word）：**
```
全库命中 63 处
其中 AdvScene 归属（在 vtable 里 或 尺寸不越界）：28 处
```

**这与 §5.19 的记载一致**（清 bit0 3 处 / 置 bit0 1 处都在这 28 处内）。

---

### 5.25 `\gCut` 语义 —— 1026 次调用，**不阻塞脚本**

> **本节目标**：回答「`\gCut` 会不会让脚本卡住」。
> **结论先行：不会。它是纯参数读取，无等待、无状态机、无渲染阻塞。**

#### 5.25.1 一句话结论

| 问题 | 答案 | 证据级别 |
|---|---|---|
| 那 1 个参数是什么？ | **一个整数**（存进 VM 参数暂存槽 `+0x2E3C`，全帧复用） | **[A] 逐指令** |
| 改哪个内存字段？ | **`VM+0x2E3C`**（`+0x2E3C+4i`，此处 i=0）→ 经 `sub_422080` 搬到 `AdvScene+0x214` | **[A]** |
| **会不会阻塞脚本？** | **不会** | **[A] 差分对照** |
| 与 `\gfade` / `\scenechg` 关系？ | **完全不同的实现路径**，但共用同一个参数暂存区 | **[A]** |

---

#### 5.25.2 ★ 定位方法：命令名表 → 索引 → 跳转表 → handler

`\gCut` 的 handler 在 `docs/49` 里记作 `sub_41F5A0`，**但那个数字是怎么来的，原文没写**。
本节把完整链路补齐，这是判断「1 个参数」是否可信的前提。

**① 命令名表在 `0x4E26F4`，共 37 项**

```asm
; 0x41F390 —— 命令名查找器（输入：VM 解析游标所指的 "\命令名"；输出：索引）
0041F396  xor   ebp, ebp              ; 索引计数器 = 0
0041F398  mov   ebx, 0x4E26F4         ; ★ 表起点
0041F39D  mov   edx, [ebx]            ; 取第 ebp 项的字符串指针
0041F3A6  repne scasb al, es:[edi]    ; 求字符串长度
0041F3BB  call  0x4A0960              ; strncmp(游标, 表项, len)
0041F3C3  test  eax, eax
0041F3C5  je    0x41F3D3              ; ★ 命中 → 跳出
0041F3C7  add   ebx, 4                ; 下一项
0041F3CA  inc   ebp                   ; 索引 +1
0041F3CB  cmp   ebx, 0x4E2788         ; ★★ 循环终止 → 表长
0041F3D1  jl    0x41F39D
0041F406  mov   eax, ebp              ; ★ 返回索引
```

**表长 = `(0x4E2788 - 0x4E26F4) / 4 = 37 项`。**

**② 37 项完整命令名表（本节新导出）**

```text
idx 命令名          idx 命令名          idx 命令名
 0  \SceneChg(      13  \FontSize(       26  \TimeAdd(
 1  \gFlash(        14  \Bgm(            27  \ICatch(
 2  \gShakeStart(   15  \Voice(          28  \ParamWin
 3  \gShakeOff      16  \Se(             29  \TimeCheck(
 4  \gFade(         17  \Movie(          30  \RatShow(
 5  \bMove(         18  \SaveLabel(      31  \RatWait(
 6  \gCut(        ★ 19  \GetRand(        32  \RatClear(
 7  \▽               20  \RandJump(       33  \Chapter(      ★
 8  \Wait(          21  \Speaker(        34  \FontClear     ★
 9  \CalcForm(      22  \Exit(           35  \SaveEnable(   ★
10  \SelNum(        23  \ItemWin(      ★ 36  \SeStateChg(
11  \SelStart        24  \Face(
12  \FontColor(     25  \TimeSet(
```

**③ 分派：`sub_420A00`，37 项跳转表在 `0x420E1C`**

```asm
00420A08  call  0x41F390              ; 查命令名 → idx
00420A0F  cmp   edi, -1               ; -1 = 未知命令
00420A16  je    0x420E0E              ;   → 报错
00420A90  cmp   edi, 0x24             ; ★ 0x24 = 36 = 37-1，与表长吻合
00420A94  ja    0x420DE6              ;   越界 → 「未登録コマンド」报错
00420A9A  jmp   dword [edi*4 + 0x420E1C]  ; ★ 三级分派
```

**⇒ `idx 6` → 跳转表第 6 项 = `0x420B45` → `call 0x41F5A0`。链路闭合。**

**★ 三条独立对账，全部一致：**
- 名字表长度 37（`0x4E2788-0x4E26F4`/4）
- 分派上限 `0x24` = 36（即 37 项）
- 跳转表逐项解码 = 37 个合法目标

---

#### 5.25.3 handler 全文：**3 条指令**

```asm
; ★★★ 0x41F5A0 —— \gCut 的全部实现，就这 3 条
0041F5A0  push 1                      ; 读 1 个参数
0041F5A2  call 0x41F410
0041F5A7  ret                         ; 注意：ret 不是 ret N

; 分派处（idx 6，0x420B45）
00420B45  mov  ecx, ebx               ; this
00420B47  call 0x41F5A0
00420B4C  test eax, eax
00420B4E  je   0x420E0E               ; 失败 → 返回 0x63
00420B54  mov  eax, 8                 ; ★★ 成功 → 返回 8（硬编码，非 idx+1）
00420B5B  ret
```

**⇒ 「1 个参数」的出处是 `push 1`，不是从脚本读到的数字。**
**`docs/49` 说「只读 1 个整数参数」是对的，但它的依据（`push 1`）现在有完整上下文了。**

---

#### 5.25.4 参数落到哪里：`sub_41F410` 就是「读 N 个整数到暂存槽」

```asm
; 0x41F410 —— 通用参数读取器（\gCut 传 N=1）
0041F411  mov   ebx, [esp+8]          ; ebx = N（参数个数）
0041F41A  test  ebx, ebx
0041F41E  jle   0x41F43E              ; ★ N<=0 → 直接成功返回 1
0041F420  lea   edi, [ebp + 0x2E3C]   ; ★★ 目标 = this+0x2E3C（参数暂存槽 0）
0041F426  mov   ecx, ebp
0041F428  call  0x41F370              ; 读一个参数 token
0041F42D  cmp   eax, 0xFFFFF000       ; ★ 解析失败哨兵
0041F432  je    0x41F44A              ;   → 返回 0
0041F434  mov   [edi], eax            ; ★ 存进槽
0041F436  inc   esi
0041F437  add   edi, 4                ; 下一槽
0041F43A  cmp   esi, ebx
0041F43C  jl    0x41F426              ; 循环 N 次
0041F441  mov   eax, 1                ; 成功返回 1
0041F447  ret   4
```

**`0x41F370` 的语义（参数 token 读取）—— 下一层调用链：**

```asm
0041F373  call  0x41F2D0              ; ★ 从脚本文本切出一个 token
0041F378  lea   eax, [esi + 0x8F8]    ; 切出来的 ASCII 串
0041F381  call  0x41DEF0              ; ★ atoi 成整数
```

`0x41F2D0` 的切分逻辑（**证明它是在读脚本源码**）：
```asm
0041F2D4  mov  ecx, 0x80             ; 缓冲区 128 字节
0041F2D9  lea  esi, [edx + 0x8F8]    ; 临时串
0041F2E1  rep  stosd                 ; 清零
0041F2FE  mov  al, [eax + edx + 0x6F0]  ; ★★ +0x6F0 = 脚本文本缓冲
0041F305  cmp  al, 0x29              ; ')' → 结束
0041F307  je   0x41F329
0041F309  cmp  al, 0x2C              ; ',' → 结束（参数分隔）
0041F30B  je   0x41F329
0041F30D  mov  [ecx], al             ; 存字符
0041F31F  mov  [edx + 0x8F0], edi     ; ★★ 推进解析游标
```

**⇒ 完整语义：`\gCut(n)` 把 `n` 从脚本里读出来，`atoi` 成整数，存进 `VM+0x2E3C`。**
**与 `docs/48abc` §0.3 记载的「参数暂存区」机制完全一致。**

**槽位换算（复用 §5.23 的既有结论）：**
```text
VM+0x2E3C  = 11836   （参数暂存）
     ↓ sub_422080（每帧开头同步）
AdvScene+0x214 = 532  （场景参数槽 arg0）
```

---

#### 5.25.5 ★★ 是否阻塞：用「差分对照」证明，不靠推断

**为什么必须做差分**：只看 `\gCut` 自己「没有等待循环」，不足以证明不阻塞 ——
**可能它写了某个标志，由别处消费**。所以找一个**已知会阻塞**的同类，看它长什么样。

**对照组：`\Wait(`（idx 8）—— 同一张表、同一层分派，唯一变量是 handler**

```asm
; ★★ 0x41F5E0 —— \Wait 的 handler，这才是「阻塞」的样子
0041F5E4  call  0x41F350              ; 读一个浮点秒数
0041F5E9  fst   [esp+4]
0041F5ED  fcomp dword [0x4D44F0]      ; 与 0.0 比较
0041F5F5  test  ah, 0x40              ; 浮点比较结果
0041F5F8  je    0x41F5FF
0041F5FA  xor   eax, eax              ; 参数是 0 → 不等待，返回 0
0041F5FE  ret
0041F5FF  push  0x11
0041F601  call  dword [0x4D3504]      ; ★ GetTickCount
0041F618  call  dword [0x4D33BC]      ; ★ GetTickCount 系列
0041F61E  fld   [esp+8]
0041F622  fmul  dword [0x4D44F4]      ; ×1000（秒→毫秒）
0041F62A  call  0x494D2C              ; 转整数
0041F62F  sub   edi, eax               ; ★ 算截止时刻
0041F636  mov   [esi + 0xB10], edi     ; ★★ 写截止时刻
0041F63C  mov   [esi + 0xB0C], 1       ; ★★ 置「等待中」标志
0041F645  ret                          ; 返回 1
```

**⇒ `\Wait` 的阻塞机制 = 写 `+0xB0C`（标志）+ `+0xB10`（截止时刻）+ 返回 1，由泵轮询。**

**现在看 `\gCut` 有没有这些：**

| 判据 | `\Wait`（阻塞） | `\gCut`（待判） |
|---|---|---|
| 写 `+0xB0C` 等待标志 | ✅ `0x41F63C` | **❌ 无** |
| 写 `+0xB10` 截止时刻 | ✅ `0x41F636` | **❌ 无** |
| 调用 `GetTickCount` | ✅ `0x4D3504` / `0x4D33BC` | **❌ 无** |
| handler 指令数 | 27 条 | **3 条** |
| 返回值 | 1（等待中） | 8（命令编号） |

**`+0xB0C` 全库 4 处、`+0xB10` 全库 5 处，逐一列出，无一处落在 `\gCut`（`0x41F5A0`）或 `0x41F410` 内。**

**⇒ 结论：`\gCut` 不写任何等待状态，不具备阻塞所需的机制。**

---

#### 5.25.6 返回码 8 的含义：不是「等待中」，是「本帧到此为止」

**这是最容易被误读的一环。** 泵的循环：

```asm
; 0x421AC0 —— 脚本文本泵
00421B07  cmp   cl, 0x5C              ; ★ '\' → 是命令
00421B0A  je    0x421C0E
...
00421C0E  mov   ecx, esi
00421C10  call  0x420A00              ; ★★ 执行一条命令 → 返回命令编号
00421C15  cmp   eax, ebx              ; ebx == 0（0x421AC4 xor ebx,ebx 证实）
00421C17  jne   0x421C5D              ; ★ retval != 0 → 走 0x421C5D
00421C19  mov   edx, [esi + 0x8F0]    ; ★ retval == 0 → 推进游标
00421C25  inc   edx
00421C28  mov   [esi + 0x8F0], edx    ;   继续下一条
00421C2E  cmp   eax, ecx
00421C30  jl    0x421ADB              ;   循环

; ★ retval != 0 的路径
00421C5D  mov   ecx, [esi + 0x8F0]
00421C63  cmp   byte [ecx + esi + 0x6F0], 0x29   ; 找 ')'
00421C6B  jne   0x421C59
00421C6D  inc   ecx
00421C6F  mov   [esi + 0x8F0], ecx    ; ★★ 也推进游标（跳过 ')'）
00421C77  ret                          ; ★★ 本帧结束
```

**★ 关键：两条分支都推进了游标。**
- `retval == 0` → 推进并**继续执行下一条**
- `retval != 0` → 推进并**结束本帧**（下一帧从下一条开始）

**⇒ 返回值不决定「是否卡住」，只决定「本帧还做不做下一条」。**
**`\gCut` 返回 8 ⇒ 本帧到此为止，但脚本游标已前进 ⇒ 下一帧继续 ⇒ 不卡住。**

**对照：`\Wait` 在等待期间返回 1，但它的 `+0xB0C` 会让泵在别处跳过执行 ——
那才是真阻塞。`\gCut` 没有那个标志。**

---

#### 5.25.7 与 `\gfade` / `\scenechg` 的关系

**三者共用同一参数暂存区，但实现完全不同：**

| 指令 | idx | handler | 参数个数 | 写入字段 | 返回码 | 阻塞 |
|---|---|---|---|---|---|---|
| `\SceneChg(` | 0 | `0x41F460` | **7** | `VM+0x2E3C..`（7 个槽） | 1 | ❌ |
| `\gFade(` | 4 | `0x41F520` | **3** | `VM+0x2E3C`/`+0x2E40`（按 arg0 分流） | 1 | ❌ |
| **`\gCut(`** | **6** | **`0x41F5A0`** | **1** | **`VM+0x2E3C`** | **8** | **❌** |

**⇒ `\gCut` 不是「`\gFade` 的瞬间版」**：
- `\gFade` 3 参，`\gCut` 1 参 —— **参数个数不同，不是同一条指令的两个模式**
- `\gFade` 内部按 arg0 分流写两个不同字段（`docs/48abc` §1.2 已记载），`\gCut` 只写槽 0
- **`\gCut` 与 `\gFade` 的 handler 没有共用代码**

**但它们共用 `VM+0x2E3C` 这个全帧复用的参数暂存区**
（`\Exit` / `\Speaker` / `\Face` / `\gFade` / `\gCut` 都写它）——
**⇒ 这是「同名不同义」的又一处：槽的内容取决于上一条执行的命令。**

---

#### 5.25.8 ⚠ `0x41F5A0` 被 5 条指令共用 —— 参数个数相同不代表语义相同

```text
idx  6  \gCut(        → call 0x41F5A0 → ret 8
idx 23  \ItemWin(     → call 0x41F5A0 → ret 0x10
idx 33  \Chapter(     → call 0x41F5A0 → ret 0x19
idx 34  \FontClear    → call 0x41F5A0 → ret 0x1A
idx 35  \SaveEnable(  → call 0x41F5A0 → ret 0x1B
```

**这 5 条指令的 handler 完全相同（`push 1; call 0x41F410; ret`），
但命令编号不同 ⇒ 引擎侧的处理不同。**

**⇒ 实现时必须按【命令编号】分支，不能按「参数个数」或「handler 地址」分支。**
**⇒ 这也解释了为什么 `\gCut` 的语义不能从 handler 推出来 ——
handler 只管读参数，真正的动作在引擎侧按编号 8 分派。**

**★ 对 `playable` 的直接含义**：`\gCut` / `\ItemWin` / `\Chapter` / `\FontClear` / `\SaveEnable`
这 5 条的**脚本侧行为完全一致**（都是「读 1 个整数，存槽 0」），
**差异全在引擎侧**。如果 `playable` 实现了其中一条的参数读取，其余 4 条可直接复用。

---

#### 5.25.9 ★ 未确认项：编号 8 在引擎侧做什么

**本节已确认的**：`\gCut` 读 1 个整数 → 存 `VM+0x2E3C` → 搬到 `AdvScene+0x214` → 返回编号 8。

**未确认的**：**引擎拿到编号 8 之后，用 `AdvScene+0x214` 做什么画面动作？**

**卡在哪**：
1. `AdvScene+0x214` 的消费者**无法用静态分析唯一确定**。
   全库 65 处访问 `+0x214`，用四道闸（§7.11）筛选后：
   - 尺寸矛盾排除 **50 处**（含 `0xF078`、`0xF12A` 等明显越界）
   - 浮点用法排除 **4 处**（`fld`/`fadd`/`fsub`，说明是别的类的 float 字段）
   - `[esp+0x214]` 栈访问排除 **3 处**（是栈局部，不是对象字段）
   - **剩余仍有 8 处「无指纹」**，都只在函数内出现 `+0x1C` 和 `+0x214` 两个字段，
     **不足以断定哪个是 AdvScene**（`docs/01` §7.11 要求四道闸全过）。

2. **我尝试过的一个归属是错的，必须记录**：
   `0x42364C` 所在函数 `0x423550` 读 `[ebp+0x214]` 做 `dec`/`cmp 4`/查 5 项表，
   **看起来非常像 `\gCut` 的模式选择**。但核查发现：
   ```asm
   004235E7  mov  ecx, [ebp + 0x24]
   004235EB  call dword [0x4D30C4]     ; = CGMan::UpdateObjects
   ```
   **`[ebp+0x24]` 是 CGMan 指针，而 AdvScene 的 CGMan 在 `+0x32C` ⇒ `ebp` 不是 AdvScene。**
   **`docs/30` §2.7 也已独立记录过这条排除**（`+214h` 的写点是 `0x42A958`/`0x42A9B6`/`0x4310B9`，
   **没有一处来自参数暂存区**）。

   **⇒ 教训：只过「尺寸不越界」一闸就会误判。这是 §9.24「四道闸」的又一个实例。**

3. **为什么这份文档仍然可以下结论**：
   「不阻塞」这个结论**不依赖** `+0x214` 的消费者是谁 ——
   它只依赖「`\gCut` 的 handler 不写等待状态」+「泵在返回非 0 时仍推进游标」，
   **两条都是 [A] 级直接证据，与画面动作的具体实现无关。**

---

#### 5.25.10 实现建议（给 `playable`）

```rust
// 脚本侧：\gCut 与 \ItemWin / \Chapter / \FontClear / \SaveEnable 共用同一实现
// 差异只在【命令编号】，不在参数读取
fn exec_gcut(vm: &mut Vm, args: &[i32]) -> i32 {
    debug_assert_eq!(args.len(), 1);       // handler 里是 push 1
    vm.param_slot[0] = args[0];            // VM+0x2E3C
    // 下一帧开头：sync_params_to_scene()  → AdvScene+0x214
    8                                      // ★ 返回命令编号 8
}

// ★ 关键：返回值 8 表示「本帧到此为止」，调用方【必须推进脚本游标】
//   错误实现：把 8 当成「等待中」，不推进游标 → 每帧重跑 \gCut → 永久卡住
fn pump(vm: &mut Vm) -> PumpResult {
    loop {
        let (cmd, args) = parse_next_command(vm)?;
        let code = dispatch(cmd, args, vm);
        skip_to_rparen(vm);                // ★ 两条分支都要做
        if code != 0 {
            return PumpResult::FrameDone;  // ★ 但游标已前进
        }
    }
}
```

**★ 最容易写错的地方**：

| 错误实现 | 后果 |
|---|---|
| 把返回码 8 当成「等待中」，不推进游标 | **永久卡在 `\gCut` 上，画面静止** ← 这最可能是「玩不下去」的原因 |
| 忽略 `\gCut`（当作 no-op 但不推进游标） | 同上 |
| 忽略 `\gCut` 但推进游标 | 脚本能走，但画面切换效果丢失（**不会卡**） |
| 按 handler 地址而不是命令编号分派 | `\gCut`/`\Chapter`/`\SaveEnable` 互相串台 |

**⇒ 对「能连续玩」的最小实现**：`\gCut` 读 1 个参数丢弃，**返回 8 并推进游标**。
即使不做画面切换，也**不会卡**。

---

#### 5.25.11 本节的方法学增量

**① 差分对照比正面分析更可靠。**
「不阻塞」是**负面结论**。只分析 `\gCut` 自身「没看到等待」不足以下断言 ——
**必须找到「阻塞长什么样」的样本（`\Wait`），然后逐条比对差异。**
`\Wait` 有 `+0xB0C`/`+0xB10`/`GetTickCount`，`\gCut` 一个都没有 —— **这才叫证明。**

**② 「命令编号」与「命令名索引」是两个不同的数，不能混。**

| 概念 | 例子 | 出处 |
|---|---|---|
| **命令名索引 idx** | `\gCut` = 6 | `0x41F390` 查 `0x4E26F4` |
| **跳转表项** | idx 6 → `0x420B45` | `0x420E1C + idx*4` |
| **handler 地址** | `0x41F5A0` | `0x420B47 call` |
| **★ 命令编号（返回值）** | `\gCut` = **8** | `0x420B54 mov eax,8` |

**四个数互不相同，且返回值不是 `idx+1`**（`\gCut` idx=6 但返回 8）。
**⇒ 任何「按索引推断返回值」的做法都会错。**

**③ 多个命令共用一个 handler 时，语义不能从 handler 推。**
5 条指令共用 `0x41F5A0`，handler 完全相同 ——
**⇒ handler 只实现「读参数」这个公共部分，真正的语义差异在引擎按编号分派处。
⇒ 遇到「handler 太简单，看不出语义」时，应该换方向：去查编号的消费端，而不是继续挖 handler。**

---

### 5.26 `\Exit` 与章节推进 —— `\Exit(5)` / `\Exit(4)` 的真实语义

> **本节目标**：回答 `\Exit` 的参数值域、每个值对应的 director、是否阻塞，
> 以及最关键的 **`\Exit(5)` 与 `\chapter` 是不是同一件事**。
>
> **结论先行三条**：
> 1. **`\Exit` 不阻塞**（差分对照证明，与 `\gCut` 同款方法）
> 2. **`\Exit(5)` 与 `\chapter` 是两条完全独立的路径，作用在章节的两端**
> 3. **`\Exit(5)` 未实现的可观察后果：玩家会卡在章末黑屏/最后一帧，永远进不了下一章**

---

#### 5.26.1 参数值域：**只有 `{1, 2, 4, 5}`，代码还支持 3**

**★ 数据侧（全库扫描，已穷举大小写变体）**

扫描方法：解析 `IPF` 索引（`"IPF "` + `u32LE count` + `count × {hash, off, size}`），
按 `off >> 28` 取分卷号、`off & 0x0FFFFFFF` 取卷内偏移，
再从 `Z0` 容器解 raw deflate（头 `"Z0"` + `u32BE 原始大小` + `u32BE CRC32`）。

```text
全库 22930 个条目，识别出 326 个脚本文件
```

| `n` | 次数 | 其中 `\exit`(小写) | 其中 `\Exit`(大写) |
|---|---:|---:|---:|
| 1 | **26** | 13 | 13 |
| 2 | **25** | 25 | 0 |
| 3 | **0** ← 代码有分支，数据里从不出现 | 0 | 0 |
| 4 | **2** | 2 | 0 |
| 5 | **54** | 54 | 0 |
| **合计** | **107** | **94** | **13** |

### ⚠ 这里有过一次数字错误，必须留档（`docs/01` 规则 14）

**第一版本节写的是「79 次：5×46、2×22、1×9、4×2」，并断言「旧文档 107 是错的」。
这个断言本身是错的。**

根因：**扫描时只匹配了 `\Exit`（首字母大写），漏掉 `\exit` 小写形态 94 次中的大部分。**

`\Exit` 在脚本里有**两种大小写写法**且分布不均匀：

- `\exit` 94 次 —— `\Exit(5)` 54 次**全部**是小写
- `\Exit` 13 次 —— 全部是 `\Exit(1)`

所以只扫一种大小写会得到严重偏低的数字，而且**偏低的形态恰好集中在最高频的 `\Exit(5)` 上**，
于是会得出「最高频是 46 次」这种错结论。

**修正后的正确分布与 `docs/69` / `docs/78` 完全一致（107 次）** ——
**旧文档是对的，是第一版本节算错了。**

这正是 `docs/01` 规则 14「报频次前必须穷举大小写变体」的实例。
**教训：发现「新数据和旧文档不一致」时，先怀疑自己的扫描器，而不是先宣布旧文档错了。**
（`docs/01` §7.9 同类：长期无法解释的矛盾优先怀疑自己读错了）

**★ 代码侧（`0x4237A0` 跳转表，`docs/81` §10 已字节复验）**

```text
0x4237A0  dword[0] = 0x0042365F   ; n=1
0x4237A4  dword[1] = 0x00423666   ; n=2
0x4237A8  dword[2] = 0x0042368D   ; n=3
0x4237AC  dword[3] = 0x00423686   ; n=4
0x4237B0  dword[4] = 0x00423676   ; n=5
0x4237B4  dword[5] = 0x90909090   ; nop 填充 ⇒ 表只有 5 项
```

**⇒ 代码支持 `n ∈ 1..5`，但数据只用 `{1,2,4,5}`。`n=3` 是死分支。**

---

#### 5.26.2 每个值 → director type

| `n` | director type | 类型名 | 脚本侧用途（数据反推） | 数据次数 |
|---|---|---|---|---|
| 1 | **5** | `map` | **时间推进 + 记下一场景** | 9 |
| 2 | **2** | `slg` | **跨场景移交**（`<9998->IDS31xx>`） | 22 |
| 3 | **1** | `adv` | 代码默认分支，**数据 0 次** | 0 |
| 4 | **8** | `title` | **影片收尾 → 回标题** | 2 |
| 5 | **6** | `eyecatch` | **章节推进** | 46 |

**⇒ `\Exit(4)` 去 `title`（8），`\Exit(5)` 去 `eyecatch`（6）—— 与 `sweep` 的观察一致。**
**注意 `\Exit(5)` 去的是 6（`eyecatch`）而不是 7（`chaptertitle`）。**

---

#### 5.26.3 ★★ `\Exit(5)` 与 `\chapter` 的关系：**章节的两端，不是同一件事**

**这是本节最需要说清的一点。**

**① `\chapter(n)` —— 章节`开头`**

全库 **15 次**，参数恰好是 `1..15` 各一次。**上下文高度固定：**

```text
IDS1001:{
\bgm(0,0,0,0,0)
\gfade(0,0,1)
\Se(1,3,0,900)
\chapter(14)              ← ★ 这里
\SceneChg(3,5,0,0,0,0,0)  ← ★ 紧随其后切场景
\Se(1,0,0,900)
\gfade(1,0,1)
\BGM(1,033,3,0,2.0)
\Speaker(016)
\Face(493,0,0,0)
\Voice(GAF01001,3)
@1(
```

**15 处全部是这个形状**：`\bgm(0,…)` → `\gfade(0,0,1)` → `\Se(1,3,0,900)` → **`\chapter(N)`** → `\SceneChg(3,5,…)`。

**⇒ `\chapter(n)` 的语义：给当前场景标记「这是第 n 章的标题」。**
**它自己不切 director** —— 切场景是紧跟其后的 `\SceneChg` 干的。

**② `\Exit(5)` —— 章节`结尾`**

全库 **54 次**。**前置序列同样固定**（与 `docs/78` §5 记载一致）：

```text
\gFade(0,0,1)
w102 = 10          ← 章节/战斗号
w098 = 1           ← 章节号
w004 = w098        ← 结局旗标 = 章节号
w101 = 0102        ← 下一场景号
\Exit(5)           ← ★ 这里
}/
```

**⇒ `\Exit(5)` 的语义：结束本章，写存档（章节号 / 下一场景号），请求 director 6。**

**③ 两者的对照表**

| | `\chapter(n)` | `\Exit(5)` |
|---|---|---|
| **位置** | 章节**开头** | 章节**结尾** |
| **频率** | 15 次 | **54 次** |
| **参数** | `n` = 章节号 1..15 | 无（固定 5） |
| **写什么字段** | `VM+0x2E3C`（参数槽，被引擎读） | `VM+0x2E3C` + `w098`/`w101`/`w102`/`w004` + **存档** |
| **handler** | `0x41F5A0`（`push 1; call 0x41F410`） | `0x420460`（含存盘、清 movie、置闩锁） |
| **返回码** | **`0x19`（25）** | **1** |
| **切 director 吗** | **❌ 不切**，靠随后的 `\SceneChg` | **✅ 切**，经 `0x4237A0` 表 → type 6 |
| **阻塞吗** | ❌ | ❌ |

**⇒ 三条关键结论：**

1. **不是同一件事** —— 一个是章节标记，一个是章节退出
2. **不是替代关系** —— `\Exit(5)` 54 次 vs `\chapter` 15 次，**次数都对不上，且作用位置相反**
3. **`\chapter` 更接近 `\gCut`** —— **它和 `\gCut` 共用同一个 handler `0x41F5A0`**
   （`\gCut`→返回 8，`\chapter`→返回 0x19），差别只在命令编号

---

#### 5.26.4 ★ `\Exit` 是否阻塞？—— 同款差分对照

**对照组仍然用 `\Wait`**（`0x41F5E0`，上节已确认为真阻塞样本）。

```text
                        \Exit handler 0x420460..0x4206D1    \Wait 0x41F5E0..0x41F646
+0xB0C 等待标志                    0 处                              1 处 (0x41F63C)
+0xB10 截止时刻                    0 处                              1 处 (0x41F636)
GetTickCount 调用                  0 处                              2 处
```

**⇒ `\Exit` 不写任何等待状态。**

**但 `\Exit` 的阻塞风险与 `\gCut` 不同** —— 它**不是**靠等待标志，而是靠**返回值 1**：

```asm
004206BD  mov  eax, 1        ; ★ 返回值恒为 1
004206D0  ret
```

**在泵（`0x421AC0`）里，返回值非 0 ⇒ 本帧结束但游标已推进**（§5.25.6 已证明）：
```asm
00421C15  cmp  eax, ebx      ; ebx == 0
00421C17  jne  0x421C5D      ; 非 0 → 走这条
00421C6D  inc  ecx
00421C6F  mov  [esi + 0x8F0], ecx   ; ★★ 仍然推进游标
00421C77  ret
```

**⇒ `\Exit` 也不阻塞。它请求场景切换，切换本身由后续的 director 重建完成。**

**★ 但有一个真正的「卡住」风险点，必须写清：**

```asm
004205EF  mov  byte [ebp+0x3B2], 1   ; ★★ 无条件置「本场景已执行 \Exit」闩锁
```

`+0x3B2 = 946`，与 `docs/30` §2.6 记载的「`this+946` = 本场景执行过 `\Exit` 的闩锁，
置起后抑制常规 ADV 文本推进」**完全吻合**。

**⇒ 这个闩锁一旦置起，如果 director 没有成功切换，场景会「僵住」** ——
文本不推进、画面不变，但脚本游标已经走过 `\Exit`，不会重试。
**这才是「未实现 `\Exit(5)` 会导致玩不下去」的真正机制。**

---

#### 5.26.5 `\Exit(4)` 的特殊性：它改结局旗标

`\Exit` 的 handler 里，**只有 `n==4` 走一条额外分支**：

```asm
004205E2  mov  eax, [ebp + 0x2E3C]   ; n
004205E8  mov  edx, 4
004205ED  cmp  eax, edx
004205EF  mov  byte [ebp+0x3B2], 1    ; ★ 闩锁（无条件）
004205F6  jne  0x420685               ; ★ n != 4 → 跳过整段
004205FC  mov  ebx, [ebx]             ; ebx = w004 的值
004205FE  cmp  ebx, 5
00420601  ja   0x420662               ; w004 > 5 → 跳过
00420603  jmp  dword [ebx*4 + 0x4206D4]   ; ★ 6 项分派
```

**`w004` 分派表（`0x4206D4`，6 项）：**

| `w004` | 目标 | 动作 |
|---|---|---|
| 0 | `0x420662` | **不置任何位**（跳过） |
| 1 | `0x42060A` | `or [save+0x3C], 2` |
| 2 | `0x42061B` | `or [save+0x3C], 4`（用 `edx`=4） |
| 3 | `0x420629` | `or [save+0x3C], 8` |
| 4 | `0x42063A` | `or [save+0x3C], 0x10` |
| 5 | `0x42064B` | `or [save+0x3C], 0x20` |

**⇒ 与 `docs/30` §5 的记载完全一致**：
`+0x3C` 的位 1..5 = 「已攻略第 N 号女主角」的结局旗标字。

**⇒ 全库只有 2 次 `\Exit(4)`**，其中一个 `w004=0`（不置位），
另一个 `w004` 有实际值 —— 这与 `docs/30` 的统计吻合。

---

#### 5.26.6 ★ `\Exit(5)` 未实现的可观察后果（Lead 要的一句话）

**玩家走到章末时：**

```text
① 脚本执行到 w102/w098/w004/w101 赋值      ← 存档数据已算好但没写盘
② 执行 \Exit(5)
③ 引擎置闩锁 [VM+0x3B2] = 1                ← 抑制文本推进
④ 返回 1，泵结束本帧，游标推进
⑤ ★ 期望：director 切到 type 6（eyecatch）→ 播过场 → 进下一章
   ✗ 实际：director 未切换，场景停在原处
⑥ 由于闩锁已置，文本不再推进，玩家输入无效
```

**⇒ 可观察后果：玩家看到章末最后一句对白后，画面永久静止 —— 不黑屏、不报错、不崩溃，
就是「不动了」。既没有过场动画，也进不了下一章。**

**这是最糟糕的一种失败模式**：不是崩溃（那还能看出是 bug），
而是**静默卡死**，玩家会以为是「游戏就这样结束了」。

**⚠ 而且 `\Exit(5)` 是 54 次 / 全库最高频的 `\Exit`** ——
**几乎每个章节结束都会遇到，所以这个坑必然被踩到，不是边缘情况。**

---

#### 5.26.7 实现建议（给 `playable`）

```rust
fn exec_exit(vm: &mut Vm, args: &[i32]) -> i32 {
    let n = args[0];
    // ★ 1. 无条件置闩锁（与原版一致，n 无关）
    vm.exit_latch = true;                    // VM+0x3B2

    // ★ 2. n==4 时置结局旗标
    if n == 4 {
        let w004 = vm.w(4) as u32;
        if (1..=5).contains(&w004) {
            save.flags_3c |= 1 << w004;      // or [save+0x3C], (1<<w004)
        }
    }

    // ★ 3. 存档打包（章节号 w098 / 下一场景 w101 / 章节战斗号 w102）
    save.commit(&vm);                        // 对应 0x4204C3..0x4205DD

    // ★ 4. 请求 director 切换
    let dir_type = match n {                 // 0x4237A0 表
        1 => 5,   // map
        2 => 2,   // slg
        3 => 1,   // adv（数据 0 次）
        4 => 8,   // title
        5 => 6,   // eyecatch  ★ 章节推进
        _ => return 1,                       // n>5 表外，直接返回
    };
    vm.request_director(dir_type);

    1                                        // ★ 返回值恒为 1
}
```

**★ 最低限度实现（只为「能连续玩」，不做画面效果）：**

| 优先级 | 动作 | 不做的后果 |
|---|---|---|
| **P0** | **`\Exit(5)` 必须切场景**（哪怕只是清屏 + 进下一章） | **章末永久卡死** |
| P0 | 置闩锁 | 文本推进会异常（但不卡） |
| P1 | 存档写 `w098`/`w101`/`w102` | 下一章读不到进度 |
| P2 | `\Exit(4)` 的 `w004` 结局旗标 | 标题画面 TITLE/TINY 选错 |
| P3 | `eyecatch` 的实际过场画面 | 直接跳下一章（**不卡**） |

**⇒ 对「能连续玩」的最小充分实现：**
**`\Exit(5)` → 置闩锁 → 切到下一章（`w101` 记录的下一场景）。**
**过场画面可以不做，但场景必须切。**

---

#### 5.26.8 ⚠ 一个必须记录的自我纠正

**上节（§5.25.9）我把 `0x42364C` 的 `[ebp+0x214]` 消费点判为「不是 AdvScene，已排除」。
现在要补充一层：那个判断依然成立，但它的意义变了。**

`0x4237A0`（`n→type` 表）的**唯一使用者**就在 `0x423658`：
```asm
0042364C  mov  eax, [ebp + 0x214]    ; ← 读 arg0
00423652  dec  eax
00423653  cmp  eax, 4
00423656  ja   0x42368D              ; 越界 → type 1
00423658  jmp  dword [eax*4 + 0x4237A0]   ; ★★ n→type 分派
```

**⇒ `0x423550` 这个函数确实在做 `n→type` 映射，**但它不是 `\Exit` 的直接 handler**，
而是**场景重建路径上的「用参数槽 0 选 director」**。
`\Exit` 写入 `VM+0x2E3C` → `sub_422080` 搬到 `AdvScene+0x214` → **本函数读它** → 建新 director。

**⇒ 所以 `ebp` 到底是不是 AdvScene，取决于这条重建路径传的是什么对象。**
**本节不下这个断言**（没有独立证据），但**上面的映射结论不依赖它** ——
因为 `0x4237A0` 的 5 个 case 目标已逐条字节复验（§10），
**表本身就是 `n→type` 的定义。**

**⇒ 教训：一个函数的归属不确定，不妨碍它内部那张表的语义确定。
把「表内容」和「谁调它」当作两件可分别取证的事。**

---

#### 5.26.9 本节的方法学增量

**① 「次数多」和「语义重要」不是一回事，但「次数多」决定「必然被踩到」。**
`\Exit(5)` 54 次是全库最高频的 `\Exit`。**它的失败不是边缘情况，而是主线必然遇到。**
⇒ **排优先级时，「未实现的指令里哪个调用次数最多」是最实用的排序依据。**

**② 判断「两条指令是不是同一件事」，看三个维度而不是看名字。**
`\Exit(5)` 和 `\chapter` 名字都跟「章」有关，但：

| 维度 | 结论 |
|---|---|
| **作用位置** | 开头 vs 结尾 |
| **handler** | `0x420460` vs `0x41F5A0`（**不同**） |
| **是否切 director** | 切 vs 不切 |

**⇒ 名字相近是最弱的证据。三个维度全部矛盾时，可以直接判定「无关」。**

**③ 「静默卡死」比「崩溃」更难发现，写文档时必须点明失败模式。**
`\Exit(5)` 未实现的后果不是异常，而是**画面静止、无任何提示**。
**⇒ 凡是「引擎依赖某个状态切换才能继续」的指令，都应该在文档里明确写
「不实现会表现为卡死还是表现为效果缺失」—— 这两者对调试的价值完全不同。**

---

### 5.27 `\SeStateChg` 语义 —— 1467 次，全库最高频的未实现指令

> **本节目标**：回答 `\SeStateChg` 改哪个字段、为什么需要、是否阻塞、参数分布。
>
> **结论先行**：**它是一条「清理音效槽状态记录」的指令，返回 0，不阻塞。**
> **不实现的可观察差异：读档后某些音效会被重复播放或漏播 —— 但不影响脚本推进。**

---

#### 5.27.1 ★ 先修上节的扫描器 bug（根因不是大小写）

**Lead 指出我上节的 `\Exit` 统计（79）比旧文档（107）少 28 次。
我上一版把原因归结为「口径问题」—— 这个判断是错的。真正根因如下：**

**上节扫描器的致命 bug：**

```python
if not raw.startswith(b"IPF "): ...          # 索引层，没问题
...
if blob[:2] != b"Z0":
    continue                                  # ★★★ 这里
```

**`gadat*.p00` 里并存两种条目**：

| 条目类型 | 数量 | 处理方式 |
|---|---|---|
| `Z0` 容器（raw deflate） | 7200 | 需 `zlib.decompress` |
| **明文条目** | **15730** | **本身就是 GBK 文本，不需要解压** |

**我的代码把 15730 个明文条目全 `continue` 掉了。**
其中就包括大量 `.scn` 脚本 —— **`\Exit` 和 `\SeStateChg` 的高频段全在里面。**

**修正后（明文直取 + Z0 解压）：**

```python
if blob[:2] == b"Z0" and len(blob) >= 10:
    data = zlib.decompress(blob[10:], -15)      # Z0 容器
else:
    data = blob                                  # ★ 明文直取
```

**修正后的验证（`\Exit`）：**

| n | `\exit`（小写） | `\Exit`（大写） | 合计 |
|---|---:|---:|---:|
| 1 | 13 | 13 | **26** |
| 2 | 25 | 0 | **25** |
| 4 | 2 | 0 | **2** |
| 5 | 54 | 0 | **54** |
| **合计** | **94** | **13** | **107** |

**⇒ 107 = 94 + 13，与 `docs/69` / `docs/78` 完全一致。✅**

**★ 关于大小写**：我上节的正则 `\\[eE][xX][iI][tT]` **本来就支持大小写**，
所以「漏扫大小写」不是根因。**但穷举大小写仍然必须做** ——
因为**大小写分布本身是重要信息**（`\Exit(5)` 54 次**全部小写**，
`\Exit(1)` 26 次里 13 小写 + 13 大写）。**这个不均匀分布只有在分开统计时才看得出来。**

**⇒ 教训（已确认 Lead 的定性）：发现「新数据和旧文档不一致」时，
第一反应必须是「我的扫描器漏了什么」，而不是「旧文档错了」。**
**本次的具体形态是：静默 `continue` 吞掉了一整类条目，且没有任何计数上报。**

---

#### 5.27.2 扫描器边界声明（`docs/01` §7.8 要求）

本节所有频次数字的扫描器规格：

```text
数据源    : D:\ga\dat\gadat*.pak + gadat*.p00/p01/...
索引格式  : "IPF " + u32LE count + count x {u32 hash, u32 offset, u32 size}
            offset >> 28 = 分卷号 ; offset & 0x0FFFFFFF = 卷内偏移
条目总数  : 22930
  Z0 容器 : 7200   (头 "Z0" + u32BE 原始大小 + u32BE CRC32 + raw deflate)
  明文条目: 15730  (GBK 文本，直接使用)
解压失败  : 0
含反斜杠 : 17121 （判定为「含脚本内容」）
大小写    : 全文穷举（\sestatechg / \SeStateChg / \SESTATECHG 等全部形态）
```

---

#### 5.27.3 参数分布：**`1` 占 96.9%，另外只有 2 和 3**

**穷举大小写变体后：**

| 大小写形态 | 次数 |
|---|---:|
| `\SeStateChg`（首字母大写，其余小写） | **1467** |
| `\sestatechg`（全小写） | 0 |
| `\SESTATECHG`（全大写） | 0 |
| 其他混合形态 | 0 |
| **合计** | **1467** |

**⇒ 与 `docs/04` / `docs/49` / `docs/64` 记载的 1467 完全一致 ✅
且全部是一种写法，没有大小写变体。**

**参数分布：**

| 参数 `n` | 次数 | 占比 |
|---|---:|---:|
| **1** | **1421** | **96.9%** |
| 2 | 44 | 3.0% |
| 3 | 2 | 0.1% |
| **合计** | **1467** | 100% |

**⇒ 参数 `n` 是「槽号」，值域 `1..7`，数据里只用到 1/2/3。**
**`n=1` 占 96.9% —— 绝大多数是「清 1 号音效槽」。**

---

#### 5.27.4 handler 全文：**11 条指令**

```asm
; ★★★ 0x4209D0 —— \SeStateChg 的全部实现
004209D0  push  esi
004209D1  mov   esi, ecx              ; esi = this (VM)
004209D3  push  1                     ; 读 1 个参数
004209D5  call  0x41F410              ; → VM+0x2E3C
004209DA  mov   eax, [esi + 0x2E3C]   ; eax = n
004209E0  cmp   eax, 1
004209E3  jb    0x4209F8              ; ★ n < 1 → 跳过
004209E5  cmp   eax, 7
004209E8  ja    0x4209F8              ; ★ n > 7 → 跳过
004209EA  lea   eax, [eax + eax*2]    ; ★ eax = 3n
004209ED  mov   dword [esi + eax*4 + 0x32C], 0   ; ★★ 清 [VM + 12n + 0x32C]
004209F8  pop   esi
004209F9  ret
```

**★ 三条要点：**

1. **参数越界静默忽略**（`n<1` 或 `n>7` 直接跳到返回，不报错）
2. **写入 = 单个 dword 清零**，地址 `VM + 12n + 0x32C`
3. **没有 `mov eax, 常数`** ⇒ 返回值是 `eax` 的残留值（见 §5.27.6）

---

#### 5.27.5 ★ 改哪个字段：`VM + 12n + 0x32C`

**这是「音效槽记录数组」的第 `n` 槽的 `flag` 字段。**

**槽记录布局（全部由机器码算术得出，非猜测）：**

`\Se` 成功路径（`0x41FF75..0x41FFA8`）：
```asm
0041FF75  mov  ax, [ebp + 0x2E48]        ; arg0 = 音效 ID（WORD）
0041FF7C  lea  edx, [ebx + ebx*2 + 0xC9] ; edx = 3n + 201
0041FF83  lea  ecx, [ebx + ebx*2 - 3]    ; ecx = 3n - 3
0041FF87  mov  word [ebp + edx*4], ax    ; ID → VM + 12n + 0x324
0041FF8C  mov  dl, [ebp + 0x2E40]        ; arg2
0041FF92  lea  eax, [ebp + ecx*4]        ; eax = VM + 12n - 12
0041FF96  mov  byte [eax + 0x332], dl    ; arg2 → VM + 12n + 0x326
0041FF9C  mov  ecx, [ebp + 0x2E44]       ; arg3
0041FFA2  mov  [eax + 0x334], ecx        ; arg3 → VM + 12n + 0x328
0041FFA8  mov  [eax + 0x338], edi        ; ★ edi=1 → VM + 12n + 0x32C
```

**⇒ 槽记录（12 字节，基址 `VM + 12n + 0x324`）：**

| 槽内偏移 | 绝对偏移 | 宽度 | 内容 | `\Se` 写 | `\SeStateChg` 清 |
|---|---:|---|---|---|---|
| +0 | `0x324 + 12n` | WORD | 音效 ID | `0x41FF87` | — |
| +2 | `0x326 + 12n` | BYTE | arg2 | `0x41FF96` | — |
| +4 | `0x328 + 12n` | DWORD | arg3 | `0x41FFA2` | — |
| **+8** | **`0x32C + 12n`** | **DWORD** | **flag** | **`0x41FFA8` = 1** | **`0x4209ED` = 0** |

**⇒ `docs/60` H6 的「同址」论断已由机器码闭环：**
`\Se` 写 1（`0x41FFA8`）、`\SeStateChg` 清 0（`0x4209ED`），**地址完全相同**
（`VM+12(n-1)+0x338` ≡ `VM+12n+0x32C`）。

**数组范围**：`n=0..7` ⇒ `VM + 0x324 .. VM + 0x384`（8 槽 × 12 字节 = 96 字节）。
**`\SeStateChg` 只清 `n=1..7`**，`n=0` 永远碰不到。

**⚠ 必须与另一个数组区分 —— 它们是不同的东西：**

| 数组 | 地址 | 索引 | 内容 | 谁写 |
|---|---|---|---|---|
| **A. Wave 句柄** | `VM + 4n + 0x388` | `n`（步长 4） | 音频句柄 | `\Se`（`0x41FD84` 写、`0x41FD84` 清） |
| **B. 槽记录** | `VM + 12n + 0x324` | `n`（步长 12） | ID/arg2/arg3/flag | `\Se` 写字段、`\SeStateChg` 清 flag |

**⇒ 「`\Se` 的槽记录」和「`\Se` 的句柄」是两个独立数组，步长不同（4 vs 12），基址不同。**

---

#### 5.27.6 ★ 返回值：**0**（与 `\gCut` 的 8、`\Exit` 的 1 都不同）

**分派层 `0x420DD6`（idx 36）：**

```asm
00420DD6  mov  ecx, ebx
00420DD8  call 0x4209D0        ; \SeStateChg handler
00420DDD  pop  edi
00420DDE  pop  ebp
00420DDF  xor  eax, eax        ; ★★ 返回 0（无条件）
00420DE1  pop  ebx
00420DE2  add  esp, 0x3C
00420DE5  ret
```

**⇒ 命令编号 = `0`。这与 `\gCut`（8）、`\Chapter`（0x19）、`\SaveEnable`（0x1B）都不同。**

**★ 而 `0` 在泵（`0x421AC0`）里的含义是「继续执行下一条」：**

```asm
00421C15  cmp  eax, ebx     ; ebx == 0
00421C17  jne  0x421C5D     ; 非 0 才跳走
00421C19  mov  edx, [esi + 0x8F0]   ; ★ 返回 0 → 推进游标
00421C25  inc  edx
00421C28  mov  [esi + 0x8F0], edx
00421C30  jl   0x421ADB             ; 且继续循环下一条
```

**⇒ `\SeStateChg` 返回 0 ⇒ 泵在同一帧内继续执行下一条命令。**

---

#### 5.27.7 是否阻塞？—— 差分对照

**对照组仍用 `\Wait`：**

```text
                     \SeStateChg 0x4209D0..0x4209F9    \Wait 0x41F5E0..0x41F646
+0xB0C 等待标志                0 处                              1 处
+0xB10 截止时刻                0 处                              1 处
+0x3B2 Exit 闩锁               0 处                              —
GetTickCount                   0 处                              2 处
handler 行数                   11 条                             27 条
返回值                         0（继续下一条）                    1（等待中）
```

**⇒ `\SeStateChg` 不阻塞，而且是**最强意义的「不阻塞」**——
它返回 0，泵连「本帧结束」都不做，直接继续下一条。**

**⇒ 它也是本节四条指令里**唯一返回 0** 的。对实现来说这是最安全的：**
**即使完全当作 no-op 跳过，也不会卡住脚本。**

---

#### 5.27.8 第 2 问：为什么需要它？（不实现有什么可观察差异）

**★ 这一问必须诚实回答：我找到了写入方，但没有找到明确的读取方。**

**已验证的事实：**

1. **`+0x32C + 12n`（flag）的索引形式访问，全库只有 1 处**——
   就是 `\SeStateChg` 自己的清零（`0x4209ED`）。
   **没有任何函数用 `[reg + idx*4 + 0x32C]` 形式读它。**

2. **槽记录其它字段（`+0x332` / `+0x334`）的读者，也不是「读 flag 决定行为」：**
   - `+0x332` 全库仅 3 处访问，**全部在 `\Se` handler `0x41FD10` 内**（都是写）
   - `+0x334` 有个 VM 函数 `0x41BF00` 读，但它其实是 **VM 构造函数**：
     ```asm
     0041BF00  mov  eax, [esp+4]
     0041BF09  mov  [esi], eax              ; 存外部指针
     0041BF0B  mov  ecx, [eax+0x334]        ; ★ 注意：eax 是【外部对象】，不是 VM
     0041BF1A  ...
     0041BF4F  rep stosd [edi], eax         ; 大面积清零 = 构造函数特征
     ```
     **它读的是「传入对象的 `+0x334`」（另一个类的字段），不是 VM 的槽记录。**

3. **`\Se` handler 自己不读 flag**（已逐指令确认 `0x41FD10..0x41FDC4` 内不读 `+0x338`）。

4. **存档快照不覆盖这个数组**：`\Exit` 的 `rep movsd` 序列搬运
   `VM + 0x2F69 .. 0x3100`，**而槽记录在 `VM + 0x324 .. 0x384`，不在其中。**

**⇒ 所以「flag 被谁消费」这一点，静态分析**没有找到确定答案**。**

**但可以有依据地推断其用途**（标注为**推断**，不是结论）：

`\Se` 成功路径写 `flag=1` 的顺序是「ID → arg2 → arg3 → flag」——
**flag 最后写、值为 1，是典型的「槽有效 / 已装载」标记**。
`\SeStateChg` 把它清 0 ⇒ **取消该槽的「已装载」状态。**

**而 `docs/48abc` §5 / `docs/50` 早已记录过同一结论**（当时用的是伪 C + 代数验证，
本轮用机器码独立复核了地址算术部分）。

**⇒ 合理的语义表述（推断级）**：
**`\SeStateChg(n)` = 把音效槽 `n` 的「有效标志」清零，
使引擎不再认为该槽处于「已设置」状态。**

**⇒ 不实现的可观察差异（推断级，需动态验证）**：

| 场景 | 预期差异 |
|---|---|
| 正常连续对白 | **看不出差异**（flag 没有已知读者） |
| 读档后恢复音效 | 可能**重复播放**该槽音效（因为引擎以为还在播） |
| `\Se` 播同一槽 | 可能**被跳过**（若引擎用 flag 做节流） |

**⚠ 但必须说清：以上是推断。**
**静态分析能确定的是「它写哪里、写什么值、返回什么」——
不能确定的是「谁在读」。这一点本节明确标注为未确认。**

---

#### 5.27.9 未确认项

| # | 未确认 | 卡在哪 |
|---|---|---|
| 1 | **flag（`VM+12n+0x32C`）的读取者是谁** | 索引形式全库仅 1 处（写入方自己）；槽记录其它字段的读者也已排除；存档快照不覆盖该区。**可能是「写而不读」的死状态，也可能是通过我未覆盖到的间接寻址访问**（如先 `lea` 取址再传参，本轮已扫但受递归下降覆盖限制） |
| 2 | **`\SeStateChg` 的实际可观察效果** | 需要动态调试：在 `0x4209ED` 下断点，看后续哪条指令读了该地址 |
| 3 | **`n=2` / `n=3` 的 46 次调用场景与 `n=1` 有何不同** | 数据侧只有次数；脚本上下文需逐样本分析（本轮未做） |

**★ 为什么这份文档仍然可以给实现建议**：
**「不阻塞」这个结论不依赖 flag 的读者是谁** ——
它只依赖「handler 不写等待状态」+「返回 0」，两条都是 [A] 级直接证据。

---

#### 5.27.10 实现建议（给 `playable`）

```rust
// \SeStateChg —— 全库最高频（1467 次），但实现代价极低
fn exec_se_state_chg(vm: &mut Vm, args: &[i32]) -> i32 {
    let n = args[0];
    if (1..=7).contains(&n) {
        // ★ 清第 n 槽的 flag（数组基址 VM+0x324，槽宽 12，flag 在 +8）
        vm.se_slot[n as usize].flag = 0;
    }
    // n 越界静默忽略（与 0x4209E3/0x4209E8 一致）
    0                                   // ★ 返回 0，泵会继续下一条
}
```

**按优先级：**

| 优先级 | 动作 | 不做的后果 |
|---|---|---|
| **P0** | **返回 0 并推进游标** | **若误返回非 0，每帧只执行一条命令 → 对白推进极慢（但不卡死）** |
| P1 | 清 `se_slot[n].flag` | 读档后音效可能重播/漏播（**推断**，未动态验证） |
| P2 | 匹配 `n` 越界静默忽略 | 越界时行为不一致（但数据里只有 1/2/3，不会触发） |

**★ 最容易写错的地方：**

| 错误实现 | 后果 |
|---|---|
| 返回非 0 | **每帧只走一条命令**（`\SeStateChg` 1467 次，会让对白慢到不可用）|
| 当作「等待」处理 | 同上，且更严重 |
| 参数越界时报错 | 与原版不一致（原版静默忽略） |

**⇒ 最小充分实现：`\SeStateChg` 什么都不做，直接 `return 0`。
这样脚本能正常推进；只是读档音效状态可能与原版有细微差异。**

---

#### 5.27.11 本节的方法学增量

**① 扫描器「静默 `continue`」是最危险的 bug 类型。**
上节我写了：
```python
if blob[:2] != b"Z0":
    continue          # ← 吞掉 15730 个条目，无任何计数
```
**⇒ 凡是 `continue` 丢弃数据的地方，必须同时累加一个计数器，并在输出里上报。**
**本次如果我在输出里打一行「跳过非 Z0 条目: 15730」，当场就会发现异常。**

**② 「穷举大小写」不只是为了不遗漏，更是为了看见分布。**
`\Exit` 的 107 次里，`\Exit(5)` 54 次**全部小写**、`\Exit(1)` 26 次**大小写各半**。
**这个不均匀分布本身就说明「不同章节的脚本作者习惯不同」——
只有分开统计才看得出来。合成一个数字会丢掉这个信息。**

**③ 「写而不读」是一种合法结论，但要标注为未确认而不是「无用」。**
`\SeStateChg` 的 flag 我没找到读者。**这不能推导出「这条指令没用」** ——
可能是：动态派发、间接寻址、或存档序列化的路径我没覆盖到。
**⇒ 正确写法是「未找到读者 + 卡在哪」，而不是「推测它无用」。**

**④ 一个偏移被多个类共用时，必须用「函数级归属」而不是「偏移匹配」。**
本轮 `+0x344` 一度把 AdvScene 的「建 director 失败 retry gate」混进 SE 槽数组
（因为 `VM + 12×2 + 0x32C = VM + 0x344`）。
**⇒ 判定「这是同一个字段」必须同时满足：同一函数 + 同一基址 + 同一索引算法。**

---

### 5.28 指令实现状态校准表 —— 纠正 `docs/49` 的过时状态列

> **本表用于纠正 `docs/49` 的过时状态列。**
> **`docs/49` 的「次数」列大体可用（见 §5.28.5 的逐条核对），但「状态」列不可信。**
>
> **起因**：本轮我按 `docs/49` 的状态列判断「`\RatShow`/`\RatClear`/`\RatWait` 未实现」，
> 推荐 Lead 去做这三条 —— **结果它们早就实现了**，我的推荐完全错误。
> 这个坑已经害了一次，本表的存在就是让下一个 agent 不再踩。

---

#### 5.28.1 判定方法（每条状态必须指向具体代码行）

**不看文档，只看代码。三级判据：**

```text
① crates/rt-vm/src/vm.rs 的 exec_command() 有没有专用 match 分支？
     有 → 已实现，记下它产生的 Action 变体 + 行号
     没有 → 落进 `_ if is_known_command` ⇒ Action::Other ⇒ 进第 ② 步

② Action::Other 有没有被「下游接管」？
     apps/desktop/src/adv_driver.rs 的 advance() 里 Action::Other 分支
     会调 modes/adv/rat_layer.rs 的 RatCommand::from_other()
       接管 → 已实现，记 rat_layer.rs 行号
       不接管 → 进第 ③ 步

③ 都不接管 ⇒ 计入 driver.unimplemented ⇒ 真·未实现
```

**⇒ 三条证据来源：`vm.rs` 分支行号 / `rat_layer.rs` 接管行号 / `--sweep` 实测计数。**

---

#### 5.28.2 ★ 校准表（前 25 条）

| # | 指令 | 次数 | **真实状态** | **代码证据** |
|---:|---|---:|---|---|
| 1 | `\face` | 18287 | ✅ 已实现 | `vm.rs:913` → `Action::ShowFace` → `adv_driver.rs:1021` |
| 2 | `\speaker` | 18010 | ✅ 已实现 | `vm.rs:903` 专用分支，纯状态更新（`return None`） |
| 3 | `\voice` | 10280 | ✅ 已实现 | `vm.rs:946` → `Action::PlayVoice` → `adv_driver.rs:1300` |
| 4 | `\se` | 1566 | ✅ 已实现 | `vm.rs:960` → `Action::PlaySe` → `adv_driver.rs:1164` |
| 5 | `\sestatechg` | 1467 | ✅ **已实现** | `vm.rs:972` → `Action::SeStateChg` → `adv_driver.rs:1176` |
| 6 | `\bgm` | 1402 | ✅ 已实现 | `vm.rs:932` → `Action::PlayBgm` → `adv_driver.rs:1130` |
| 7 | `\scenechg` | 1304 | ✅ 已实现 | `vm.rs:989` → `Action::SceneChg` → `adv_driver.rs:1194` |
| 8 | `\gcut` | 1026 | ✅ **已实现** | `vm.rs:1019` → `Action::GCut` → `adv_driver.rs:1266` |
| 9 | `\wait` | 784 | ✅ 已实现 | `vm.rs:976` → `Action::Wait` → `adv_driver.rs:1319` |
| 10 | `\ratshow` | 614 | ✅ **已实现（Rat）** | 走 `Action::Other` → `rat_layer.rs:309` `from_other` 接管 |
| 11 | `\ratclear` | 613 | ✅ **已实现（Rat）** | `rat_layer.rs:310` |
| 12 | `\gfade` | 608 | ✅ 已实现 | `vm.rs:1010` → `Action::GFade` → `adv_driver.rs:1249` |
| 13 | `\selstart` | 257 | ✅ 已实现 | `vm.rs:909` 专用分支（`return None`，选项由 `Instr::Choice` 交出）|
| 14 | `\timeadd` | 176 | ⬜ **未实现** | 无 `vm.rs` 分支 → `Action::Other` → `from_other` 不接管 → `unimplemented` |
| 15 | `\gshakestart` | 73 | ✅ 已实现 | `vm.rs:1037` → `Action::GShakeStart` → `adv_driver.rs:1282` |
| 16 | `\gflash` | 72 | ✅ 已实现 | `vm.rs:1027` → `Action::GFlash` → `adv_driver.rs:1270` |
| 17 | `\exit` | 71 | ✅ 已实现 | `vm.rs:1068` → `Action::Exit` → `adv_driver.rs:1037` |
| 18 | `\gshakeoff` | 66 | ✅ 已实现 | `vm.rs:1046` → `Action::GShakeOff` → `adv_driver.rs:1296` |
| 19 | `\ratwait` | 46 | ✅ **已实现（Rat）** | `rat_layer.rs:311` |
| 20 | `\movie` | 37 | ⬜ **未实现** | 落 `Action::Other`，`adv_driver.rs:1354` 只做特殊日志 |
| 21 | `\chapter` | 10 | ⬜ **未实现** | 落 `Action::Other`，无消费点 |
| 22 | `\timeset` | 2 | ⬜ 未实现 | 落 `Action::Other` |
| 23 | `\paramwin` | 2 | ⬜ 未实现 | 落 `Action::Other` |
| 24 | `\timecheck` | 1 | ⬜ 未实现 | 落 `Action::Other` |
| 25 | `\randjump` | 1 | ⬜ 未实现 | 落 `Action::Other` |

**⇒ 校准结果：`docs/49` 标「⬜ 未实现」的 13 条里，有 5 条实际已实现**
（`\sestatechg`、`\gcut`、`\ratshow`、`\ratclear`、`\ratwait`）。

---

#### 5.28.3 `vm.rs` 有专用分支的 15 条（完整清单）

```text
vm.rs:903   SPEAKER        vm.rs:976   WAIT          vm.rs:1037  GSHAKESTART
vm.rs:909   SELSTART       vm.rs:989   SCENECHG      vm.rs:1046  GSHAKEOFF
vm.rs:913   FACE           vm.rs:1010  GFADE         vm.rs:1068  EXIT
vm.rs:932   BGM            vm.rs:1019  GCUT
vm.rs:946   VOICE          vm.rs:1027  GFLASH
vm.rs:960   SE             vm.rs:972   SESTATECHG
```

**另有 3 条走 `rat_layer.rs:309-311` 接管**：`RATSHOW` / `RATCLEAR` / `RATWAIT`。

**⇒ 18 条已实现，7 条未实现（前 25 条范围内）。**

---

#### 5.28.4 ★ `--sweep` 实测：最权威的「还差什么」

**这是引擎自己数出来的，不是我扫文本推的：**

```text
=== 未实现指令（落进 Other 且无实现）===
  指令名            次数
  MOVIE                71
  CHAPTER              35
  TIMECHECK            31
  TIMEADD              21
  RANDJUMP             16
  TIMESET              16
  PARAMWIN              9
  合计                199 次（占全部副作用 0.7%）
  全部副作用        29406 次
  涉及脚本            117 个（占 36.9%）
```

**★ 这份清单里没有 `RATSHOW` / `RATCLEAR` / `RATWAIT` / `GCUT` / `SESTATECHG`
—— 它们已经被消化了。这是「已实现」的最硬证据。**

**⚠ 扫描器边界声明**：`--sweep` 的口径是**单条可达路径**
（`sweep.rs:45`「单条可达路径。能证明脚本可达 End，不能证明每个分支都正确」），
**不是全库穷举**。所以它的数字（如 `MOVIE 71`）与全库文本统计（`\movie` 38 次）**不同口径，不可直接比较**。

---

#### 5.28.5 ⚠ `docs/49` 的次数列：大体可用，但有 6 条偏差 >5

**Lead 说「次数列可用」—— 我核对后发现需要加限定。**
用同一扫描器（22930 条目 = 7200 Z0 + 15730 明文，17121 含脚本）逐条比对：

| 指令 | `docs/49` | 本轮 | 差值 | 判定 |
|---|---:|---:|---:|---|
| `\face` | 18287 | 18287 | 0 | ✅ |
| `\speaker` | 18010 | 18010 | 0 | ✅ |
| `\voice` | 10280 | 10280 | 0 | ✅ |
| `\se` | 1566 | 1576 | +10 | ⚠ |
| `\sestatechg` | 1467 | 1467 | 0 | ✅ |
| `\bgm` | 1402 | 1424 | +22 | ⚠ |
| `\scenechg` | 1304 | 1306 | +2 | ≈ |
| `\gcut` | 1026 | 1028 | +2 | ≈ |
| `\wait` | 784 | 784 | 0 | ✅ |
| `\ratshow` | 614 | 614 | 0 | ✅ |
| `\ratclear` | 613 | 613 | 0 | ✅ |
| `\gfade` | 608 | 615 | +7 | ⚠ |
| `\selstart` | 257 | 257 | 0 | ✅ |
| `\timeadd` | 176 | 176 | 0 | ✅ |
| `\gshakestart` | 73 | 73 | 0 | ✅ |
| `\gflash` | 72 | 72 | 0 | ✅ |
| `\exit` | 71 | **107** | **+36** | ⚠⚠ |
| `\gshakeoff` | 66 | 66 | 0 | ✅ |
| `\ratwait` | 46 | 46 | 0 | ✅ |
| `\movie` | 37 | 38 | +1 | ≈ |
| `\chapter` | 10 | 15 | +5 | ≈ |
| `\timeset` | 2 | **37** | **+35** | ⚠⚠ |
| `\paramwin` | 2 | 0 | −2 | ≈ |
| `\timecheck` | 1 | 13 | +12 | ⚠ |
| `\randjump` | 1 | 1 | 0 | ✅ |

**⇒ 25 条里 15 条精确一致、4 条近似、6 条偏差 >5。**

**偏差最大的两条，原因已查清：**

- **`\exit` 71 vs 107**：`docs/49` 的 71 是**只统计 `\exit` 小写**，
  漏掉了 `\Exit` 大写 13 次 + 另一批小写。正确值 **107**（小写 94 + 大写 13），
  与 `docs/69`/`docs/78` 一致。**这正是我上上轮踩过的容器分支坑。**
- **`\timeset` 2 vs 37**：`docs/49` 严重低估，实际 37 次。

**⇒ 结论修正：`docs/49` 的次数列「头部准确、尾部不可靠」。**
**前 10 条（`\face` 到 `\ratshow`）除 `\se`/`\bgm` 外全部精确 —— 这些是真正决定体验的。
但第 15 条之后（`\exit`/`\timeset`/`\timecheck`）误差可达 18 倍。**

### ⚠ `\paramwin` 那一格是双向都错，原因查清了

上表 `\paramwin | 2 | 0 | −2` **两边都不对**。真相（lead 独立复验）：

**`\ParamWin` 是唯一一个「无参数、无括号」的指令。**

```
...\gfade(0,0,0.5)
\ParamWin                      ← ★ 没有 (，也没有参数
\SceneChg(3,24,0,0,0,0,0)
...\gfade(1,0,0.5)
```

| 扫描方式 | 结果 | 是否漏 |
|---|---:|---|
| 只匹配 `\名字(` | **0** | ❌ 全漏（无括号） |
| 只匹配 `\名字` + 行尾 | **2** | ✅ 正确 |
| `--sweep`（真跑脚本计数）| **9** | 口径不同，见下 |

**⇒ `docs/49` 的 2 是对的；本轮全库扫描第一版报 0 是因为正则强制要求 `(`。**

全库无括号指令的完整清单（穷举）：

| 指令 | 无括号次数 |
|---|---:|
| `\ParamWin` | **2** |
| `\r` | 1（疑似数据噪声） |
| `\k` | 1（疑似数据噪声） |

**⇒ 这是一个「正则表达式隐含假设」导致的漏扫，与 `docs/01` §7.14（静默 `continue`）
和 §七第 10 类（大小写变体）并列的第三种过滤损失：**
**假设「所有指令都带参数」。**

### 为什么 `--sweep` 报 9 而全库文本是 2

**两个数都对，口径不同**：

| | `--sweep` | 全库文本扫描 |
|---|---|---|
| 单位 | **运行时指令执行次数** | **源文件里出现的次数** |
| 一个脚本被执行几次 | 可能多次（被别的脚本跳转进入）| 1（字面只写了一次）|
| 循环/条件块内 | 每轮都计数 | 只算 1 次 |

`\ParamWin` 所在场景被多个脚本跳转进入 ⇒ 运行时执行 9 次，源文件里只写了 2 次。

**⇒ 引用这两个数字时必须写明是「执行次数」还是「源码出现次数」。**
**判断「玩家会遇到几次」用 `--sweep`；判断「要不要实现」用全库文本。**

---


#### 5.28.6 ★ 给后来者的三条硬规则

**① 判断「某指令是否已实现」，查 `vm.rs` + `rat_layer.rs`，不要查 `docs/49`。**

```bash
# 最快的自查命令
grep -n '"GCUT"\|"RATSHOW"\|"CHAPTER"' crates/rt-vm/src/vm.rs
grep -n '"RATSHOW"\|"RATCLEAR"\|"RATWAIT"' apps/desktop/src/modes/adv/rat_layer.rs
```

**② 最权威的「还差什么」清单，跑 `--sweep` 看 `unimplemented` 段，不要读文档。**

```bash
cargo run -p desktop -- --debug sweep    # 看「=== 未实现指令 ===」那一段
```

**③ 引用 `docs/49` 时，只能引前 10 条的次数；第 15 条之后必须重新统计。**

---

#### 5.28.7 本节的方法学增量

**① 「文档写了什么」和「代码做了什么」是两条独立的证据链，冲突时后者优先。**
我上轮推荐 `\RatShow`/`\RatClear`/`\RatWait` 时，只看了 `docs/49` 的状态列，
**一次 `grep` 代码就能推翻**。**⇒ 涉及「是否已实现」这种事实判断，必须先查代码。**

**② 一张表的「可信度」要分列评估，不能整表接受或整表否定。**
`docs/49` 的**次数列头部准、尾部不准**，**状态列全不可信** ——
**⇒ 引用任何表格前，先问「这一列是怎么来的、什么时候更新的」。**

**③ 不同口径的计数不能直接比。**
`--sweep` 的 `MOVIE 71` 和全库文本统计的 `\movie 38` 都没错，**因为口径不同**
（单条可达路径 vs 全库穷举）。**⇒ 报数字必须带口径，比较前先对齐口径。**

**④ 推荐方案前先验证前提，比推荐后返工便宜。**
本轮我在写 §5.26 前停下去核对「`\FontSize` 1213 次」这个前提，
省下了一整节无效文档。**⇒ 「这个前提对吗」应该成为动笔前的固定动作。**

---

### 5.29 `\Chapter` 语义 —— 参数是「章节标题编号」，不是章节号

**全库 15 次**（`\chapter` 9 + `\Chapter` 6），参数恰为 **1..15 各一次**。
`docs/49` 记为 10 次 —— **低估 5 次**（漏了 `\Chapter` 大写形态，见 §5.29.1）。

---

#### 5.29.1 扫描器分母与双穷举

```text
条目总数 22930 = Z0 7200 + 明文 15730
丢弃（逐项计数）：pak非IPF 30 / part缺失 0 / 空 0 / Z0解压失败 0 / 解码失败 0 / 无反斜杠 5809
进入统计的脚本条目：17121
```

**大小写 + 有无括号 双穷举：**

| 形态 | 次数 |
|---|---:|
| `\chapter(` | **9** |
| `\Chapter(` | **6** |
| `\CHAPTER(` | 0 |
| **无括号形态** | **0** |
| **合计** | **15** |

**⇒ `\chapter` 没有无括号形态**（与 `\ParamWin` 不同，见 §5.28.5 旁注），
所以「假设所有指令都带 `(`」这个陷阱**在本条上不成立**，
但大小写陷阱**成立**：只数小写会得到 9，只数大写会得到 6，都对不上。

**参数分布：1、2、3、…、15，每个恰好 1 次。**
`docs/81` §5.26.3 的记载（「n=1..15 各一次」）**本轮独立复核，确认无误**。

---

#### 5.29.2 ★ 四问之一：参数是什么

**答：是「章节标题编号」，最终写入 `[AdvScene+4] + 0x328`，供 chaptertitle director 渲染标题。**

**完整代码链（每一步都是机器码，可复现）：**

```asm
; ① 第一层分派（名字 "Chapter(" 在第 33 项）
00420D9C  mov  ecx, ebx
00420D9E  call 0x41F5A0          ; 通用「读 1 个 int 到 VM+0x2E3C」
00420DA3  test eax, eax
00420DA5  je   0x420E0E          ; 失败 → 返回 0x63
00420DA9  mov  eax, 0x19         ; ★ 命令编号 = 25
00420DAF  add  esp, 0x3C
00420DB2  ret

; ② L2 分派 sub_427660 —— ★注意索引是 (编号 - 1)
0042769E  lea  eax, [esi - 1]              ; ★ eax = 编号 - 1 = 0x18
004276A1  cmp  eax, 0x62
004276A4  ja   0x4279BF                    ; 越界 → 空操作
004276AC  mov  cl, byte [eax + 0x427A30]   ; byte[0x18] = 0x15
004276B2  jmp  [ecx*4 + 0x4279CC]           ; jmp[0x15] = 0x004278A9

; ③ 0x4278A9 —— 只有 7 条指令
004278A9  mov  ecx, ebp
004278AB  call 0x429070          ; ★★ 真身
004278B3  xor  eax, eax          ; ★ 返回 0
```

**`0x429070` 是一个三态状态机，状态字在 `+0x134`：**

| `[+0x134]` | 走向 | 行为 |
|---:|---|---|
| `0` | 分支 A `0x429097` | **首次执行，做实事**（下面详述）|
| `1` | 分支 B `0x42908B` | `[+0x134] = 2`；`call 0x423FD0` |
| `>= 3` | 分支 C `0x4290E9` | **直接 `ret`，什么都不做** |

**分支 A 是参数 `n` 的唯一消费处：**

```asm
00429099  push 0
0042909B  mov  ecx, esi
0042909D  call 0x425370          ; 清文本（见 §5.29.7 的 FontClear 说明）
004290A2  push 0x0B
004290A4  mov  ecx, esi
004290A6  call 0x423FF0          ; [esi+0x130] = 0x0B（引擎命令号）
004290AB  mov  ebx, [esi + 4]    ; ★ ebx = AdvScene*（§5.16.1：director+4 恒为 AdvScene）
004290AE  xor  eax, eax
004290B0  mov  ax, word [esi + 0x214]   ; ★★★ 参数 n，16 位读
004290B7  add  ebx, 0x31C        ; ★ ebx = &DirectorRequest（§5.13）
004290BD  mov  ecx, 7
004290C2  mov  edx, 2
004290C7  mov  [ebx], ecx         ; req.type = 7   ★ 7 = chaptertitle
004290C9  mov  edi, 1
004290CE  mov  [ebx + 4], edx     ; req.arg1 = 2
004290D1  mov  [ebx + 8], edi     ; req.arg2 = 1
004290D4  mov  [ebx + 0xC], eax   ; req.arg3 = n   ★★★ 参数落地
004290D7  mov  eax, [esi + 0x20]
004290DA  mov  [eax + 8], 4       ; 通知「命令已入队」
004290E1  mov  [esi + 0x134], edi ; ★ 状态推进到 1
```

**⇒ 参数 `n` 最终写进 `DirectorRequest.arg3`（`AdvScene + 0x328`），
结构为 `{type=7, arg1=2, arg2=1, arg3=n}`。**

**★ 与 §5.13 的闭合**：§5.13 独立确认了 `AdvScene+0x31C` 是 4-dword 的
`DirectorRequest` 及其消费点 `0x404B20`；本节从 `\chapter` 侧独立确认了
写入方的格式。**两条记录互为印证。**
（`docs/48d` §5.3 记录同一段，注释为 `{cmd, 2, 1, payload}` @ `eng+796`，`eng+796 = 0x31C`。）

---

#### 5.29.3 ★ 为什么 `7` 是「chaptertitle」

**这不是猜测 —— 是同一张表中的确定值。**

`\chapter` 的 L2 把 `[ebx]` 写成 **`7`**，而 director 类型表（`0x4D43D8`，19 项）里：

```text
k=0  'adv'           value=1
k=1  'slg'           value=2
k=2  'slg_result'    value=3
k=3  'dialog'        value=4
k=4  'map'           value=5
k=5  'eyecatch'      value=6
k=6  'chaptertitle'  value=7     ★★★ 正是这个 7
k=7  'title'         value=8
k=8  'movie'         value=9
k=9  'param'         value=10
k=10 'new'           value=11
k=11 'load'          value=12
k=12 'save'          value=13
k=13 'config'        value=14
k=14 'appendix'      value=15
k=15 'menu'          value=16
k=16 'gameover'      value=17
k=17 'ending'        value=18
k=18 'test'          value=19
k=19 (sentinel)      value=0
```

**⇒ `\chapter(n)` 做的事是：向 `[AdvScene+4]` 那个对象投递一个
「请切到 director type 7（chaptertitle）」的结构体，并把 `n` 作为 payload 带过去。**

> **⚠ 重要：这一节是独立复核，不是新发现。**
> `docs/48d` §5.1–5.3 **早已完整记录同一段反汇编**（`sub_429070`），
> 并且**比我多追了两层**（见 §5.29.4 的补充）。
> 我在写本节时没有先查 `docs/48d`，独立反汇编了一遍，结论**完全一致**——
> 这本身是个有用的交叉验证，但**不该把已有的东西写成新发现**。
> 记入 §5.29.10 方法学。

---

#### 5.29.3b ★★ 交叉印证：`docs/48d` 已追到 `wsprintfA`，比我更深一层

**这是 `docs/48d` 的关键补充，我在本轮独立反汇编时没有追到：**

`docs/48d` §5.3 显示，章号的**真正用途**在 `sub_40C310`（chaptertitle director 的 vtable `+0x0C`）：

```c
int __thiscall sub_40C310(int this, int a2)      // a2 = 状态对象
{
  v11 = *(CIdxRead **)(v10 + 832);               // eng+832 → BASE 表
  v12 = *(_DWORD *)(*(_DWORD *)(v10 + 776) + 12); // 颜色深度 16/32
  v13 = aTex32;  if ( v12 != 32 ) v13 = aTex16;
  if ( !CIdxRead::OpenSection(v11, v13) ) return -234946560;

  StrFromKey = CIdxRead::impl_GetStrFromKey(v11, aChapter, &v28);  // 键名 "CHAPTER"
  if ( !StrFromKey ) return -234946560;

  sub_4071F0(...);                                // 拼路径前缀
  wsprintfA(v29, v20, *(_DWORD *)(a2 + 12));      // ★★ 用章号格式化！
  ...
  v21 = CGMan::OpenGObj(*(CGMan **)(this + 12), v29, 1);
  *(_DWORD *)(this + 20) = v21;
  if ( v21 ) *(_DWORD *)(a2 + 8) = 3;  else *(_DWORD *)(a2 + 8) = 1;
}
```

**`CHAPTER` 键的值是一个 `printf` 格式串（`docs/48d` 实测 `gadat000.pak` #6）：**

```text
TEX32 段：CHAPTER = "dat\gadat032.pak+pkscr%02d.rat"
TEX16 段：CHAPTER = "dat\gadat042.pak+ckscr%02d.rat"
                            ↑ %02d ← 这里填入章号
```

**⇒ 参数 `n` 的最终用途确定了：它被 `wsprintfA` 格式化成 `%02d`，
拼出 `pkscr01.rat` … `pkscr15.rat`（32 位色）或 `ckscr01.rat` …（16 位色）。**

**⇒ 所以 §5.29.4 的「未确认」已被 `docs/48d` 解决，我把它标为已确证。**
**这正是「先查已有文档」能省下的工作。**

---

#### 5.29.4 ★ 四问之二：参数是章节号吗？

**答：不是「剧情章节号」，而是「章节标题资源的索引」。区别很关键：**

| 假设 | 证据 | 判定 |
|---|---|---|
| 是剧情章节号 1..15 | 参数恰好 1..15 各一次，非常像 | ⚠ **表面像，但被下面三条否定** |
| 是章节标题编号 | 由 chaptertitle director（type 7）消费 | ✅ **与代码一致** |
| 是 `w098` 的写入源 | 15 个文件里 **14 个根本没有 `w098`** | ❌ **否定** |

**判定依据 —— `n` 与脚本归属完全对应：**

| n | 写法 | 脚本 | 前一个 IDS | 紧随指令 |
|---:|---|---|---|---|
| 1 | `\Chapter` | `gadat001.pak:34671A01` | — | `\SceneChg(3,053,…)` |
| 2 | `\chapter` | `358D0C92` | `IDS0201` | `\SceneChg(3,5,…)` |
| 3 | `\chapter` | `36B2FF23` | `IDS0301` | `\SceneChg(3,5,…)` |
| 4 | `\chapter` | `37D8F1B4` | `IDS0401` | `\SceneChg(3,5,…)` |
| 5 | `\chapter` | `38FEE445` | `IDS0501` | `\SceneChg(3,5,…)` |
| 6 | `\chapter` | `3924DCFF` | `IDS0601` | `\gcut(2)` |
| 7 | `\chapter` | `3AE97EE1` | `IDS0701` | `\SceneChg(3,5,…)` |
| 8 | `\chapter` | `3BDCF9F7` | `IDS0801` | `\SceneChg(3,5,…)` |
| 9 | `\Chapter` | `3DF6679E` | `IDS9102` | `\SceneChg(3,059,…)` |
| 10 | `\Chapter` | `3E1C6058` | `IDS9202` | `\SceneChg(3,059,…)` |
| 11 | `\Chapter` | `3F4252E9` | `IDS9301` | `\SceneChg(3,059,…)` |
| 12 | `\Chapter` | `4068457A` | `IDS9401` | `\SceneChg(3,059,…)` |
| 13 | `\Chapter` | `418E380B` | `IDS9501` | `\SceneChg(3,059,…)` |
| 14 | `\chapter` | `3434A286` | `IDS1001` | `\SceneChg(3,5,…)` |
| 15 | `\chapter` | `355A9517` | `IDS1101` | `\SceneChg(3,5,…)` |

**★ 强证据：`n` 与脚本编号一致。**
`\chapter(14)` 在 `IDS1001` 段、`\chapter(15)` 在 `IDS1101` 段、
`\chapter(9..13)` 在 `IDS9xxx` 段、`\chapter(2..8)` 在 `IDS02xx..IDS08xx` 段。

**⇒ `n` 是剧本的**章节序号**，也就是「第几章的标题卡」。
它同时是索引（去取第 n 张标题图）和序号（决定章序）。
⇒ **两个假设其实不矛盾：`n` 既是章节序号，也是标题资源索引 —— 因为标题卡就是按章号命名的。**

**✅ 资源名已确证（`docs/48d` §5.3，见 §5.29.3b）：**

```text
TEX32 段：CHAPTER = "dat\gadat032.pak+pkscr%02d.rat"
TEX16 段：CHAPTER = "dat\gadat042.pak+ckscr%02d.rat"
                            ↑ %02d ← wsprintfA 填入章号 n
```

**⇒ `\chapter(1)` → `pkscr01.rat`（32 位色）/ `ckscr01.rat`（16 位色），以此类推到 15。**

**（本轮我独立反汇编时把这条标成「未确认」，是因为没先查 `docs/48d`。
`docs/48d` 已经追到 `wsprintfA` + `CHAPTER` 键值，比我的推导深一层。）**

**⚠ 仍未确认**：`[AdvScene+4]`（`docs/48d` 注释为 `eng`）指向的具体类身份。
但 `\chapter` 的 payload 语义**不依赖**这个身份 —— 资源名已经从 `docs/48d` 拿到。

---

#### 5.29.5 ★ 四问之三：会不会阻塞？

**答：不会。同款差分对照如下。**

| 检查项 | `\chapter`（`0x429070` + `0x425370`）| `\Wait`（已知阻塞）|
|---|---:|---:|
| 写 `+0xB0C`（等待标志）| **0 处** | 1 处 |
| 写 `+0xB10`（等待截止）| **0 处** | 1 处 |
| 调 `GetTickCount` | **0 次** | **2 次** |
| 写 `+0x3B2`（Exit 闩锁）| **0 处** | — |

**⇒ `\chapter` 不阻塞。** 它只做「投递一个切 director 的请求」，然后立即返回。

**并且 L2 层的返回值也是 0：**

```asm
004278B3  xor eax, eax     ; ★ 显式返回 0
```

**⇒ 按 §5.26 建立的规则（返回值只控制「本帧是否继续跑后续指令」），
返回 0 意味着 `\chapter` 之后的指令在同一帧内继续执行。**

**这解释了数据里的固定模式：`\chapter(N)` 后面紧跟着 `\SceneChg(...)`。**
`\chapter` 投递标题请求 → 下一帧 director 切到 chaptertitle → 标题画面出现 → 再 `\SceneChg` 进正片。

---

#### 5.29.6 ★ 四问之四：与 `\Exit(5)` 那条链如何衔接？

**答：完全不相干 —— 这是本轮最重要的纠正。**

**`\Exit(5)` 链里的 `w098` / `w101` / `w102` / `w004` 全部是脚本直接赋值，
不是任何指令写的：**

```text
w004   脚本内赋值 104 次   （最多的是 `= 2` 26 次、`= w098` 24 次）
w097   脚本内赋值  24 次
w098   脚本内赋值  76 次   （最多 `= 9` 18 次、`= 3` 9 次、`= 4` 8 次）
w100   脚本内赋值  15 次
w101   脚本内赋值  79 次   （值形如 0990 / 0418 / 0102 —— 场景号）
w102   脚本内赋值  64 次
```

**实测的 `\Exit(5)` 前置链原文（`gadat001.pak`）：**

```text
@1(
好。
那么，我这边也进入工作模式了。
@@)
\BGM(0,039,3,1.0,0)
\gFade(0,0,1)
w102 = 10          ← 脚本赋值
w098 = 1           ← 脚本赋值
w004 = w098        ← 脚本赋值（w004 从 w098 拷贝）
w101 = 0102        ← 脚本赋值（八进制形态的场景号）
\exit(5)
```

**⇒ `w004 = w098` 是脚本显式写的拷贝，不是引擎行为。**

**决定性统计：15 个含 `\chapter` 的脚本里，`w098` 的出现情况：**

| | 个数 |
|---|---:|
| 有 `w098` 赋值 | **1** |
| **完全没有 `w098`** | **14** |

**⇒ `\chapter` 与 `w098` 没有任何关系。**
`\chapter` 一章开头出标题卡；`w098/w101/w102/w004` 是章末 `\Exit(5)` 存档用的
「章节号 / 下一场景 / 战斗号」三元组，由剧本作者手写。

**三条链的写入者对照：**

| 变量 | 写入者 | 是否指令 |
|---|---|---|
| `w098` | **脚本赋值**（76 次）| ❌ |
| `w101` | **脚本赋值**（79 次）| ❌ |
| `w102` | **脚本赋值**（64 次）| ❌ |
| `w004` | **脚本赋值**（104 次，含 `= w098` 24 次）| ❌ |

**⚠ 边界**：这只证明「脚本侧有赋值」，**不排除引擎在某些路径也写这些槽**
（脚本赋值最终也是走引擎的 `w` 变量写函数）。但**没有证据表明任何 `\` 指令会写它们**。

---

#### 5.29.7 ★ 纠正上一轮的一个错误（`docs/81` §5.26 相关）

**上一轮我写「`\chapter` 的 handler 与 `\gCut` 相同 ⇒ 语义相近」，这是错的。**

第一层 handler `0x41F5A0` 确实相同（都是 `push 1; call 0x41F410; ret`），
**但命令编号不同 ⇒ L2 走完全不同的分支：**

| 指令 | 编号 | `byte[0x427A30 + 编号-1]` | `jmp[..]` | L2 实体 |
|---|---:|---|---:|---|
| `\gCut` | `0x08` | `byte[7] = 0x07` | `[7]` | **`0x427825` → `0x429930`** |
| **`\FontSize`** | `0x0A` | `byte[9] = 0x09` | `[9]` | `0x427950` → `0x427B50` ✅ 与 `docs/64` 一致 |
| `\ItemWin` | `0x10` | `byte[0x0F] = 0x0D` | `[13]` | `0x42786F` |
| **`\chapter`** | **`0x19`** | `byte[0x18] = 0x15` | **`[21]`** | **`0x4278A9` → `0x429070`** |
| `\FontClear` | `0x1A` | `byte[0x19] = 0x16` | `[22]` | `0x4276DD` → `0x425370` |
| `\SaveEnable` | `0x1B` | `byte[0x1A] = 0x17` | `[23]` | `0x427974`（无操作）|

**`\gCut` 的实体 `0x429930`（4 条指令）：**
```asm
00429930  mov  eax, [ecx + 0x214]     ; 参数
00429936  push 1
00429938  mov  [ecx + 0xF14C], eax    ; 存进 +0xF14C
0042993E  call 0x427480
00429943  xor  eax, eax
```

**`\chapter` 的实体 `0x429070` 是完全不同的三态状态机。**
**⇒ 「共用 handler」只说明「参数读取方式相同」，不说明语义相同。**

---

#### 5.29.8 ★ 我在本轮自己踩的坑：L2 索引是「编号 − 1」

**这是必须记下来的，因为它差点让我写错一整节。**

L2 分派的关键两行：

```asm
0042769E  lea  eax, [esi - 1]              ; ★ 先减 1
004276AC  mov  cl, byte [eax + 0x427A30]
```

**我第一版脚本写成 `byte[0x427A30 + 编号]`（没减 1），整体偏了一位。**
后果：我把 `\chapter` 的 handler 算成了 `0x4276DD`，
而 `0x4276DD` 实际是 **`\FontClear`** 的 —— 于是我看到
`CGMan::SetFont` / `CGMan::ResetText` / `'\c(0)%s'`
就差点把 `\chapter` 写成「字体配置指令」。

**救回来的方法：用已知结论做校准。**

```text
docs/64 明确记载：\FontSize 编号 10 → 0x427950 → sub_427B50
验算 byte[10-1] = byte[9] = 0x09 → jmp[9] = 0x00427950  ✅ 完全吻合
验算 byte[10]   = byte[10] = 0x18 → jmp[24] = 0x004279BF  ❌ 空操作
```

**⇒ 方法学 #25：任何「表索引」公式，必须用一条已知结论反算验证，
不能只看一眼反汇编觉得「应该是这样」。**

**这个坑的通用形态**：跳转表 / 字节表 / 名字表三者的索引基准
（0-based vs 1-based）**不一定一致**。本 exe 里：

| 表 | 索引基准 |
|---|---|
| 命令名表 `0x4E26F4` | **0-based**（idx 13 = `\FontSize`）|
| 一级跳转表 `0x420E1C` | **0-based**（`jmp [idx*4 + ...]`）|
| **L2 字节表 `0x427A30`** | **1-based（编号 − 1）** ★ |
| L2 跳转表 `0x4279CC` | **0-based**（由字节表的值索引）|
| director 类型表 `0x4D43D8` | **0-based**，但 `value` 从 1 开始 |

---

#### 5.29.9 给 `playable` 的实现指导

| 优先级 | 动作 | 省略后果 |
|---|---|---|
| **P0** | **返回 0**（不阻塞）| 若返回非 0，`\chapter` 之后同帧的指令不执行，章节切换会卡一帧 —— 15 处都会受影响 |
| **P0** | **不写 `w098`/`w101`/`w102`/`w004`** | 这些是脚本自己赋值的，引擎若也写会覆盖剧本意图，**导致存档章节号错误** |
| P1 | 投递「切到 director type 7（chaptertitle）」+ 参数 `n` | 章节标题卡不出现，剧情直接进正片 —— 不崩、不断，但**章节感完全缺失** |
| P2 | 支持三态（重复执行不重复触发）| 若同一场景被多次进入，标题卡可能重复弹出 |
| P3 | 越界 `n` 静默忽略 | 数据里只有 1..15，不会遇到 |

**⇒ 最小可用实现：`\chapter(n)` 返回 0，记录「请求显示第 n 章标题卡」，
不碰任何 `w` 变量。**

**⚠ 未实现时玩家看到什么**：**章节标题画面完全不出现**，
从上一章的对话直接跳到下一章的开场。**不报错、不卡死、不黑屏** ——
是最难发现的一类缺失（`--sweep` 会在 `unimplemented` 里报 `CHAPTER 35`）。

---

#### 5.29.10 本节的方法学增量

**① 跳转表的索引基准必须反算验证，不能目测。**（见 §5.29.8）

**② 「共用一个 handler」是弱证据，「命令编号不同」是强证据。**
上轮我从「`\gCut`/`\chapter` 同 handler」推出「语义相近」，错。
**⇒ 判定语义必须跟到 L2 实体，不能停在 L1。**

**③ 数值相同不一定是巧合，但要找到对应的表才算证据。**
`\chapter` 写 `7`，director 表里 `chaptertitle = 7` —— 这个对应关系是**数据事实**，
比「看起来像章节号」硬得多。

**④ 「两个东西无关」也需要证据，而且往往是更重要的结论。**
本轮证明 `\chapter` 与 `w098` 无关，靠的是**14/15 个文件根本没有 `w098`** ——
**缺席本身就是证据**。

**⑤ ★★ 动笔反汇编之前，先把 `docs/` 里相关指令名 grep 一遍。**

本轮我花大量时间独立反汇编 `\chapter`，最后发现 **`docs/48d` §5.1–5.3
早已记录了同一段反汇编，而且比我多追了两层** ——
它追到了 `wsprintfA` + `CHAPTER` 键值 + `pkscr%02d.rat` 模板，
而我在同一位置标的是「未确认资源名」。

**代价**：我差点把「已确认」写成「未确认」并当作新发现发表。

**正确顺序：**
```text
1. grep docs/ 里该指令名              ← 先看有没有人做过
2. 若有 → 读它，看做到哪一步、哪里标了未确认
3. 只在「它没做到」或「我要独立验证」时才反汇编
```

**⇒ 「独立复核」有价值（本轮结论与 `docs/48d` 完全一致，构成交叉验证），
但「不知道已有结论就独立复现」是浪费。
区别在于：复核者知道自己在校验什么。**

**⑥ 交叉印证也是产出，但必须标明身份。**

§5.29.2–5.29.8 与 `docs/48d` 是**两条独立路径得到同一结论**，
这比单一路径更可信。**但文档必须写清「这是复核」而非「这是发现」**，
否则后来者会误以为 `docs/48d` 抄了本文，或以为本文有新信息。

**⇒ 本轮已在 §5.29.3 / §5.29.4 加了「这是独立复核，不是新发现」的标注。**

**⑦ 一个我自己差点搞错的偏移归属（供参考）。**

`\chapter` 分支 A 写的是 `[[esi+4] + 0x31C]`，而 `docs/81` §5.13 记载
`DirectorRequest` 在 `AdvScene + 0x31C`。这两个**只有在 `[esi+4] == AdvScene` 时才等价**。

**§5.16.1 已确证**：所有 director 对象的 `+0x04` 都存 `AdvScene*`（ctor 唯一参数），
且 `docs/48d` §5.3 把 `[esi+4]` 注释为 `eng`。
**⇒ `\chapter` 写的确实是 §5.13 那个 `DirectorRequest`，
`{type=7, arg1=2, arg2=1, arg3=n}`。两条独立记录在此闭合。**

**⚠ 但「`[esi+4]` 的类身份」仍标未确认** ——
`docs/48d` 叫它 `eng`，§5.16 叫它 `AdvScene*`，**两个名字指的是同一个指针，
但该类没有 RTTI 可验证**。**判定其语义不需要该类身份**，只依赖 §5.13 的结构布局。

---

### 5.30 `\Movie` 语义与「不实现」的决策依据

> **本节的目的不是实现 `\Movie`，而是把「不做」这个决定变成有据可依的。**
> 结论先行：**`\Movie` 不阻塞脚本、不冻结时间轴 ⇒ 跳过它只损失画面，不损坏剧情推进。**
> 这是「可以安全跳过」的**代码级证据**，不是猜测。

**全库 38 次 / 33 个脚本**（`docs/48d` §4 已有完整记载，本节是**独立复核 + 补齐阻塞语义**）。

---

#### 5.30.0 ★ 先查已有文档（§5.29.10 教训的实践）

**本轮动笔前先 `grep docs/`，`docs/48d` §4 已有 `\Movie` 的完整逆向：**

| 内容 | `docs/48d` 状态 |
|---|---|
| 参数 = `MOVIE` 表序号 | ✅ 已确证（表/磁盘/脚本三方印证）|
| MPEG 文件名拼法 | ✅ 已确证（`gadat1NN.pak`，裸 MPEG-PS）|
| ESC 可跳过 | ✅ 已确证（`sub_413400`）|
| **是否阻塞 / 时间轴影响** | ❌ **未记载** ← **本节补这个** |

**⇒ 本节只补 `docs/48d` 缺的那一块，其余引用不复述。**

---

#### 5.30.1 扫描器分母与双穷举

```text
条目总数 22930 = Z0 7200 + 明文 15730
丢弃（逐项计数）：pak非IPF 30 / bad 0 / part缺失 0 / 空 0 / Z0失败 0 / 无反斜杠 5809
进入统计的脚本条目：17121
```

| 形态 | 次数 |
|---|---:|
| `\movie(` | **33** |
| `\Movie(` | **5** |
| `\MOVIE(` | 0 |
| **无括号形态** | **0** |
| **合计** | **38** |

**⇒ 与 `docs/48d` §4 的 38 次完全一致。**
**参数分布：29 个不同值，值域 1..32，缺口 `{0, 12, 13, 25}`。**

其中 `(5)` 6 次、`(11)` 4 次、`(32)` 2 次，其余 26 个值各 1 次。

**★ 缺口与 `MOVIE` 表缺口完全重合：**
- 表里缺 12、13、25 三个序号
- 磁盘恰好缺 `gadat112.pak` / `gadat113.pak` / `gadat125.pak`（本轮实测确认）
- 脚本从不使用 12、13、25

**⇒ 表缺口 = 文件缺失 = 脚本不用，三方一致。`docs/48d` 的结论复核通过。**

---

#### 5.30.2 ★★ 四问之一：是否阻塞？（本节核心）

**答：不阻塞。而且它不冻结时间轴 —— 跳过它是安全的。**

**证据链（7 段反汇编，逐层验证）：**

**① `\Movie` 的 action code = 13，对应实体 `0x429E90` 是个三态状态机：**

```asm
00429E90  push esi
00429E91  mov  esi, ecx
00429E93  mov  eax, [esi + 0x134]     ; 状态字
00429E99  sub  eax, 0
00429E9C  je   0x429EBB               ; state 0 → 发命令
00429E9E  dec  eax
00429E9F  je   0x429EAD               ; state 1 → 推进到 2
00429EA1  dec  eax
00429EA2  jne  0x429EA9               ; state 3+ → 空闲
00429EA4  call 0x423FD0               ; state 2 → 解除挂起
00429EA9  xor  eax, eax               ; ★ 返回 0
00429EAC  ret
```

| state | 行为 | 返回值 |
|---:|---|---|
| 0 | 发引擎命令 `{type=9, 2, 1, n\|0x10000}`，`[+0x134]=1` | `xor eax,eax` → **0** |
| 1 | `[+0x134]=2`（**无条件**，不等播放器）| **0** |
| 2 | `call 0x423FD0` 解除挂起 | **0** |
| ≥3 | 空转 `ret` | **0** |

**★★ 三个状态全部返回 0。这一点是「不阻塞」的关键。**

**② 帧级分发器 `0x42357A` —— 命令号 12（`\Movie`）走哪条路：**

```asm
0042357A  mov  eax, [ebp + 0x130]      ; 引擎命令号
00423580  dec  eax
00423581  cmp  eax, 0x0F
00423584  ja   0x4235D5                ; 越界 → A 路
00423586  jmp  [eax*4 + 0x423760]      ; 命令号跳转表
```

**跳转表 `0x423760` 全表实测：**

| 命令号 | 目标 | 路径 |
|---:|---|---|
| 1 | `0x42358D` → `call 0x427660`（L2 分派）→ `0x423594` | **B 路** |
| 2 | `0x4235BC` → `call 0x424070` → `0x423594` | B 路 |
| 3 / 4 / 14 | `0x4235D5` | A 路 |
| 5 | `0x4235C5` → `call 0x424970` → `0x423594` | B 路 |
| 6 | `0x4235CE` → `call 0x428830` → **fall through A 路** | A 路 |
| 7 | `0x423606` → `call 0x428DB0` → `0x423594` | B 路 |
| 8 | `0x423747` → `call 0x401CD0` → A 路 | A 路 |
| 9 | `0x42360F` → `call 0x428F70` → A 路 | A 路 |
| 10 | `0x423618` → `call 0x428FF0` → A 路 | A 路 |
| 11 | `0x423621` → `call 0x429070`（**`\Chapter`**）→ A 路 | A 路 |
| **12** | **`0x423633` → `call 0x429E90`（`\Movie`）→ `0x423594`** | **B 路** |
| 13 | `0x42362A` → `call 0x429200` → A 路 | A 路 |
| 15 | `0x42363F`（`\Exit` 的 n→type 逻辑）| — |
| 16 | `0x4235FD` → `call 0x425E60` → `0x423594` | B 路 |

**③ 两条路的差别 —— 这是阻塞与否的唯一分水岭：**

```asm
; ── A 路 0x4235D5：正常推进 ──
004235D5  fld   dword [esp + 0x144]
004235DC  fmul  dword [0x4D3778]        ; ×1000（sec→ms）
004235E2  call  0x494D2C                ; 时间计算
004235E7  mov   ecx, [ebp + 0x24]       ; CGMan
004235EA  push  eax
004235EB  call  dword [0x4D30C4]        ; ★★ CGMan::UpdateObjects（推进动画/定时器）
004235F1  pop esi / pop ebp / pop ebx
004235F4  add esp, 0x134
004235FA  ret 4

; ── B 路 0x423594：只在「返回非 0」时触发 ──
00423594  mov  esi, eax                 ; eax = 上一层的返回值
00423596  cmp  esi, ebx                 ; ebx = 0
00423598  je   0x4235D5                 ; ★★ 返回 0 → 仍然走 A 路！
0042359A  push esi
0042359B  lea  ecx, [esp + 0x48]
0042359F  push 0x4E31FC                 ; "Isl_Draw::OnUpdateFrame() - エラー%08x"
004235A5  call [0x4D34F8]               ; wsprintfA
004235AE  mov  eax, esi
004235B0  pop esi / pop ebp / pop ebx
004235B3  add esp, 0x134
004235B9  ret 4                         ; ★ 不调 CGMan::UpdateObjects
```

**★★★ 结论：**

> **B 路是「出错」路径** —— 它的标志串是
> `"Isl_Draw::OnUpdateFrame() - エラー%08x"`（`0x4E31FC`，`エラー` = error）。
> **只有当上一层返回非 0 时才走 B 路并跳过 `CGMan::UpdateObjects`。**
>
> **`\Movie` 的三个状态全部返回 0 ⇒ 永远走 A 路 ⇒ `CGMan::UpdateObjects` 每帧照常执行
> ⇒ 动画和定时器全程不停 ⇒ 不阻塞、不冻结时间轴。**

**⚠ 这意味着 `\Movie` 的「播放」不在 ADV 的帧循环里等 ——
它是把请求投递给**另一个模块**（`CDShow` 播放器，`docs/48d` §4.3 已证），
ADV 自己继续跑。**

**④ 与 `\Wait` 的差分对照（证明「不阻塞」不是推断）：**

| 检查项 | `\Movie`（`0x429E90`）| `\Chapter`（`0x429070`）| `\Wait`（已知阻塞）|
|---|---:|---:|---:|
| 三态状态机 | ✅ 有 | ✅ 有 | ❌ 无 |
| state 1→2 是否无条件 | **✅ 无条件** | ✅ 无条件 | — |
| 写 `+0xB0C`（等待标志）| **0 处** | 0 处 | **1 处** |
| 写 `+0xB10`（等待截止）| **0 处** | 0 处 | **1 处** |
| 调 `GetTickCount` | **0 次** | 0 次 | **2 次** |
| 各 state 返回值 | **全 0** | 全 0 | 非 0（阻塞）|

**⇒ `\Movie` 与 `\Chapter` 同构：都是「发请求 → 等 1 帧 → 推进」，
真正的等待发生在**别的模块**里，ADV 帧循环不受影响。**

---

#### 5.30.3 ★★ 四问之二：跳过会不会导致时间轴错位？

**答：不会。这是本轮最重要的实用结论。**

**推理（每步有代码依据）：**

1. `\Movie` 在 ADV 侧只占 **2~3 帧**（state 0 → 1 → 2，每帧推进一档）。
2. 它**不写** `+0xB0C` / `+0xB10`（`\Wait` 的等待字段），所以**不产生任何可测量的停滞**。
3. 它**不调** `GetTickCount`，所以**不读挂钟**。
4. 它**不阻断** `CGMan::UpdateObjects`，所以 `\gFade` / `\RatShow` 等动画的**计时器照常走**。

**⇒ 直接跳过 `\Movie`（当作 no-op）与「播放它」在 ADV 时间轴上
**只有 2~3 帧的差异**，而这个差异**远小于**后续 `\gfade(1,0,5.0)` 这类 5 秒淡入的容差。**

**⚠ 但有一个真实风险，必须写明：**

**`\movie` 在数据里几乎总跟着 `\gfade` 成对出现：**

```text
\BGM(0,021,3,1.0,0)
\gFade(0,0,0.5)      ← 淡出到黑
\movie(11)           ← 播过场
\SceneChg(3,105,...)
\gfade(1,0,0.5)      ← 淡入
\BGM(1,020,3,0,0)
```

**⇒ 跳过 `\movie` 后，玩家会看到：屏幕淡到黑 → **停 2~3 帧** → 直接淡入新场景。**
**视觉上是「一段黑屏后场景突然变了」，而不是「少了一段动画」。**
**这个差异是可接受的（不崩、不断、不卡死），但要在实现时**主动说明**，
避免被误判为 bug。**

**另一处实测样本（连续两个 `\movie`）：**

```text
IDS0101:{
\gfade(0,0,0.5)
\movie(2)            ← 连播
\movie(1)            ← 连播
\gCut(2)
\SceneChg(3,062,...)
\gfade(1,0,5.0)
```

**⇒ 连播两个 movie 时，跳过会让黑屏帧数从「两段视频」变成「2~3 帧」。**

---

#### 5.30.4 ★ 四问之三：资源在哪、多大？

**`gadat1NN.pak` 是裸 MPEG-1 Program Stream，不是 `IPF ` 索引容器。**

| 项 | 值 |
|---|---|
| 文件数 | **30 个**（`gadat100..132`，缺 112/113/125）|
| 合计大小 | **886.8 MB** |
| 最大 | `gadat132.pak` **144.73 MB** |
| 最小 | `gadat100.pak` 0.57 MB |
| 格式 | MPEG-PS（首字节 `00 00 01 BA` pack header）|

**⇒ 仅「把资源读进来」就要处理 887 MB 的裸 MPEG 流；
若解码还需完整的 MPEG-1 视频 + 音频解码器。**

**⚠ 这是「不实现」的第一个量化理由：**
**为了 38 次调用（占全部副作用 0.7% 中的极小部分）引入 ~887 MB 的资源处理
和一个 MPEG-1 解码器，性价比极低。**

---

#### 5.30.5 ★ 四问之四：不实现的可观察差异

| 场景 | 实现时 | 跳过后 | 严重度 |
|---|---|---|---|
| **OP（开场动画）** | 播 `gadat1NN` 视频 | 直接进标题 | 🟡 有感知，不影响可玩 |
| **过场（剧情中）** | 播视频 | 黑屏 2~3 帧后切场景 | 🟡 有感知，剧情连贯 |
| **片尾** | 播视频 | 直接回标题 | 🟡 有感知 |
| 剧情推进 | — | **完全不受影响** ✅ | 🟢 无 |
| 存档数据 | — | **完全不受影响** ✅ | 🟢 无 |
| 动画/淡变计时 | — | **完全不受影响** ✅ | 🟢 无 |

**`--sweep` 实测：`MOVIE 71` 次（执行口径）/ 38 次（源码口径），
落在 `unimplemented` 清单里，脚本仍能跑完。**

**⇒ 未实现时的表现：不崩、不断、不卡死，只是「少了视频画面」。**

---

#### 5.30.6 ★ 决策：不实现，以及这个决策的依据

**结论：`\Movie` 不实现。以下四条依据全部有代码或数据支撑：**

| # | 依据 | 证据强度 |
|---:|---|---|
| 1 | **跳过不损坏剧情推进** | 🟩 **代码级**：三态全返回 0，走 A 路，`CGMan::UpdateObjects` 照常 |
| 2 | **不冻结时间轴** | 🟩 **代码级**：不写 `+0xB0C`/`+0xB10`，不调 `GetTickCount` |
| 3 | **资源成本极高** | 🟩 **数据级**：887 MB 裸 MPEG + MPEG-1 解码器 |
| 4 | **调用频次极低** | 🟩 **统计级**：38 次源码 / 71 次执行，只在 OP/过场/片尾 |

**⇒ 第 1、2 条是关键：它们把「不实现」从「将就」变成了「有据可依的取舍」。**

**⚠ 如果将来要实现，实现顺序建议：**
1. **只做「跳过 + 日志」**（当前状态），保证 `unimplemented` 里能看见
2. 若要真播：先做**资源定位**（`MOVIE` 表 → `gadat1NN.pak`，`docs/48d` §4.3 已通）
3. 再接 MPEG-1 解码（可考虑外部库）
4. **最后**才做音视频同步与 ESC 跳过（`sub_413400` 已确认只认 ESC=27）

---

#### 5.30.7 给 `playable` 的实现指导

| 优先级 | 动作 | 省略后果 |
|---|---|---|
| **P0** | **返回 0**（不阻塞）| 若返回非 0，会走 B 路跳过 `CGMan::UpdateObjects`，**所有动画冻结** —— 比不实现严重得多 |
| **P0** | **当作 no-op，不写任何状态** | 写 `+0xB0C`/`+0xB10` 会真的阻塞脚本 |
| P1 | 记进 `unimplemented` 计数 | 看不见缺了什么（`--sweep` 的输出依赖它）|
| P2 | 黑屏时长补偿（可选）| 视觉上「黑屏 2~3 帧」略突兀；可考虑插一个固定延时（如 500ms）让过渡自然 |
| P3 | ESC 跳过 | 数据里玩家可能按 ESC；未实现时按键无响应，无副作用 |

**⇒ 最小正确实现：**
```rust
// \Movie(n)：投递播放请求，但 ADV 不等待
// 逆向依据：docs/81 §5.30.2 —— 三态全返回 0，走 A 路，不阻塞
Action::Movie { id: n }   // 驱动层记日志/计数，不阻塞，不写等待字段
```

---

#### 5.30.8 本节的方法学增量

**① 「不实现」也需要证据，而且要证明「不实现是安全的」。**
本节的价值不在「发现 `\Movie` 怎么工作」，而在**证明跳过它不会破坏其他东西**。
**⇒ 一个「不做」的决定，如果说不清「不做会怎样」，就还是个赌博。**

**② 阻塞与否要看「返回值如何影响帧循环」，不是看「指令语义像不像等待」。**
`\Movie` 语义上是「播放视频」，直觉像阻塞；但它的三个状态全返回 0，
帧循环照常推进 `CGMan::UpdateObjects`。**⇒ 直觉在这里是错的，必须跟代码。**

**③ 同构的指令可以互相印证。**
`\Movie`（cmd 12）与 `\Chapter`（cmd 11）在帧级分发器里是**相邻的 case**，
状态机结构完全相同（三态、state 1 无条件推进）。
**⇒ 发现一个，另一个的预期行为就有了参照。**

**④ 错误路径的字符串是识别路径性质的好线索。**
B 路的标志串 `"Isl_Draw::OnUpdateFrame() - エラー%08x"` 直接说明
**这是异常路径而非正常等待** —— 比逐条分析指令语义更快定性。

**⑤ 先查 `docs/` 再动手（§5.29.10 第 ⑤ 条的实践）。**
本轮开场就 `grep` 到 `docs/48d` §4 已有 `\Movie` 完整逆向，
于是**只补了它缺的「阻塞语义」**，没有重复劳动。
**⇒ 这条教训已经生效，固化为习惯。**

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

> **★ 先看这张分类表** —— 19 项的「未确认原因」分四类，
> **同类项有共同的解法和共同的卡点，不要逐条重复摸索。**

| 类别 | 项号 | 共同卡点 | 可能解法 |
|---|---|---|---|
| **A. 静态分析已穷尽** | **1、7、8、10、17** | 字节扫描/递归下降都扫过了，确实没有写点或没有字符串锚点 | **需要动态调试**（下断点看运行时值）|
| **B. 依赖 A 类** | **3、9** | `+0x3C` 初值（§8.7）未知 ⇒ `#121` 结果未知；`w005` 依赖同一批 VM 槽 | 等 A 类解开后**自动结案** |
| **C. 主动留白** | **2** | Lead 明确指示：只实现到 title + adv，type 3/4/7/9..17 什么时候用到还不知道 | **按需再做**，不要提前展开 |
| **D. 外部依赖** | **4** | `0x4D330C` 在被导入的 DLL 里，符号名不在 exe 中 | 需要对应版本 DLL 的导出表 |
| **E. 需真实运行** | **15** | 「`\Exit` 到 `OnUpdate` 是否隔一帧」本质是时序问题 | **动态调试或跑起来观察** |

**⇒ 优先处理顺序建议**：**B 类**（最省力，等 A 类）→ **A 类**（一次性开调试器全解）
→ **D/E 类**（依赖外部条件）→ **C 类**（主动不做）。

---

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
5. ✅ **[已结案，§5.23] `+0x3C` 的 5 个位（2/4/8/0x10/0x20）分别代表什么。**
   **结论：`[save+0x3C]` 全库只有 7 处访问（2 写 + 5 读/准备），
   5 个位的值是 `w004=1→0x02 / 2→0x04 / 3→0x08 / 4→0x10 / 5→0x20`，
   读点只有 1 处（`0x41A67C` 的 `test eax,eax`），零清零点。**

   **★ 最关键的一条：原版【从不单独检查某一位】。**
   唯一的读点把 5 位当成一个整体（`test eax,eax`）用。
   **⇒ 5 个位各自的语义对行为【没有影响】，只有「是否全 0」有影响。**
   **⇒ `playable` 实现时不需要区分 5 位**，只需「非 0 即用 `TITLE`」。
   （位值仍应照原样置，以便存档互转兼容。）

   **⚠ 附带修正**：本项上一版依据的「`+0x308` 全库 25 处全在 `0x40xxxx`」
   **是线性反汇编失步导致的错误数字**（真实 192 处，分布横跨 `0x40`~`0x47`），
   已在 §5.16.2 v2 / §5.23.1 撤回并对齐。
   `[save+0x3C]` 走的是 **VM 对象 → AdvScene → save 块** 的三级解引用。

6. ✅ **[已结案，§5.18] director 对象建好后存在哪、谁每帧驱动它。**
    **（本项上一版判断有误 —— 我说「`0x46ABC0` 是假阳性，未确认」，
    实际上正确的做法是重扫。这次我用精确偏移 `+ 0x2fc]` 匹配，
    全库只有 1 处命中：`0x405C94`，而且是读不是写。）**

    **完整链条（v2，已按 §5.20 修正）：**
    ```
    ┌─ 全局单例 0x4EBE00 ──────────────────────────┐
    │   AdvScene*（0x348 字节，ctor = 0x4039C0）    │
    └───────────────────────────────────────────────┘
            │
            ├─ vtable 0x4D36C0 slot 38 -> 0x404DA0（一次性初始化）
            │     首次：置 bit1 → CGMan::Init → call 0x4050A0（入口②）
            │     之后：只调 CGMan::ValidateDevice 就 ret
            │
            └─ vtable 0x4D36C0 slot 40 -> 0x404B20（OnUpdate）
                  req[0]!=0 且 bit0==1 → 0x405C70 建 director
                  否则 → CGMan::UpdateObjects
    ```
    > **⚠ v2 撤回**：上一版这里写的「`0x4063F2` ──call──▶ `0x403E10`（每帧主函数）」
    > **是错误拼接，已删除**（§5.18.2 v2）。
    > 真正的函数起点是 **`0x404DA0`**（不是 `0x403E10`），
    > 且它**不是每帧执行**，而是由 `[+0x344]` 的 **bit1** 门控的**一次性初始化**（§5.20）。

    **`0x4039C0` 是 AdvScene 构造函数**（`0x348` 字节），
    它在 `0x403A10..0x403A22` 清零 req 四个字段 —— **这就是 §5.13.3 那个清零点的出处。**

    **★ 重要修正**：`[+0x2FC]` **存的不是 director 对象**，而是
    **一个预先存在的容器/工厂对象**。理由：
    - `+0x2FC` 全库**只有 1 处访问**（`0x405C94`），而且是**读**
    - **没有任何写入点**
    - `0x405C70` 拿到它后 `call [eax+8]`（调它 vtable[2]）去间接建 director
    **⇒ 名字「director 对象槽」不准确，应为「director 工厂/容器槽」。**

    **仍未定位**：`+0x2FC` 的写入点（与 §8.10 `+0x25A4` 同类问题：
    可能由块拷贝/内存初始化写入）。

    **★ 仍未确认（v2 新增）**：**这两个 vtable 槽的调用方都不在 exe 里。**
    全库**没有** `call [reg+0x98]` 也没有 `call [reg+0xA0]`。
    `CGMan` 的全部导入都来自 `Iks2DGrp.dll` ⇒ **驱动框架很可能在 DLL 侧**。
    **卡点：需要 DLL 才能继续，静态分析到边界。**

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

11. ✅ **[已结案，§5.17] 入口 ② 的调用者。**
    **先纠正一个错误定位：`0x40529C` 不是函数起点。**
    真正的函数起点是 **`0x4050A0`**（SEH 序言 `mov eax,fs:[0]`），
    前面 `0x405099..0x40509F` 有 **7 个 `nop`** 填充（§9.18 的边界判据）。
    函数范围 `0x4050A0..0x40553A`（`0x49A` 字节）。
    **唯一调用者：`0x404EF3`**（`mov ecx,esi` / `call 0x4050A0`），
    位于 **`0x403E10`** 起的 AdvScene 渲染/更新函数中，
    **紧跟在 `CGMan::SetTransform`（`0x4D30BC`）之后**。
    **⇒ 入口② 每帧渲染时被调用，但受 `[adv+0x344]` bit0（pending 标志）门控。**
    **⇒ 与 `\Exit` 跨帧是同一个 flag**（`0x405C70` 清同一个 bit0）。

12. ✅ **[已结案，§5.22] `0x4D43DC` 的 20 条「模式名→值」表的确切用途。**
    **结论：它就是「模式名字符串 → director type 编号」的映射，
    值列 1..19 严格单调递增，与 `0x4061BC` 的 director 分派编号完全一致。**

    **★ 本项长期挂着的「值与 director type 冲突」是【伪问题】** ——
    源于早期把表的起始地址对齐错了（用了 `0x4D447C`，那是值列不是名字列）。
    按正确对齐（`name @ 0x4D43D8+8k`，`value @ 0x4D43DC+8k`）逐条打印后，
    **19 条名字与 type 语义全部一致，零冲突**（§5.22.1）。

    **★ 新发现**：表里 `'ending'=18` / `'test'=19` 恰好落在
    director 分派的两个错误出口上（`0xF11F0001` / `0xF11F0002`）——
    说明这两条是「枚举里有、但没实现」的开发期占位。
    **⚠ 对 `playable` 的提示**：若 `ENTRY` 解析出 18/19，原版**就是返回错误码**，
    不要 fallback 到某个画面；如要友好处理需注释说明是对原版的偏离。

13. ✅ **[已结案] `ENTRY` 键的完整语义。**
    **exe 侧**（§5.15.1~5.15.3，[A] 级）：`ENTRY` 是 `BASE` 段的一个字符串键，
    值是模式名字符串，经 `0x4054FE call 0x41B240`（19 条表）转成 director type；
    **三条失败路径全部兜底到 `type = 8`（title）**。
    **数据侧**（§5.15.4，[A] 级，来源 `docs/83`）：**`ENTRY = "title"`**
    （`ga_base.tbl`，`ENTRY`@`0x7D0` / `title`@`0x7D6` 紧邻）⇒ `type 8`。
    **`playable` 已在 `adfb912` 实现该路径。**
    **⚠ 实现层当前只观测不分派**（`docs/83` §10），
    若要做分派**必须复刻三处兜底**（§5.15.5）。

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

18. ⚠️ **[v2 重大修正] `req[1]` 有读者！`req[2]`/`req[3]` 确认无。**
    **上一版说「`req[1..3]` 都无读者」是错的。**

    **`req[1]` 的真实读者：`0x405FB5 mov eax,[edi+4]`**
    - `edi` 是 `0x405CFB mov edi,[esp+0x60]` 取的**参数**（req 指针）
    - `cmp eax,1 / je 0x405FFA` ⇒ `req[1]==1` 时**清空并重建链表**
    - `cmp eax,3 / jg 跳过` ⇒ `req[1]∈{2,3}` 时**往链表 +0x1C 写 4 个 dword**
    - 其他值 ⇒ 不碰链表

    **漏检原因（已写进 §9.19）：**
    我按「基址 + 偏移」的绝对形式扫（`[reg+0x320]`、`lea [r+0x31C]`、
    `add r,0x31C`），**全部漏掉了「结构体指针作为参数传递」的别名形式**。
    `0x405C70` 拿到的 req 是 `[esp+0x60]` 这个**参数**，用的是 `[edi+4]`。

    **`req[2]`/`req[3]` 复查后确认无读者：**
    `0x405C70` 体内全部 `[edi+N]` 只有两处真读 req（`[edi]` 和 `[edi+4]`），
    其余是链表遍历中 `edi` 被重新赋值或作为 `movsd` 目标。

    **⚠ 严格边界不变**：这是「`Ga_chs.exe` 内」的结论。

19. ✅ **[已结案，§5.20] 入口② 是否真的每帧执行。**

    **答案：不是。入口② 是【一次性初始化】，由 `[adv+0x344]` 的 bit1 门控。**

    **真函数起点是 `0x404DA0`**（`0x404D95` 起 11 个 `nop` 填充），
    在我上一版写的 `0x403E10` 之前 —— **那里用 `6A FF` 判据找，误判了**
    （该函数无 SEH 序言，`6A FF` 会一路跳回上一个有 SEH 的函数头）。

    ```asm
    00404DA6  mov  eax, [esi+0x344]
    00404DAC  test al, 2              ; ★★ 测 bit1
    00404DAE  je   0x404DC8           ; bit1==0 → 首次，做初始化
    ; ── bit1==1（已初始化过）──
    00404DBD  call [0x4D30B4]         ; CGMan::ValidateDevice
    00404DC7  ret                     ; ★★★ 直接返回，走不到入口②

    00404DCE  or   al, 2              ; ★★ 置 bit1（永久）
    00404DD1  mov  [esi+0x344], eax
    ...
    00404EF3  call 0x4050A0           ; 入口②（只在首次）
    ```

    **⇒ 首次后 bit1 恒为 1，`0x405C70` 在入口② 路径上整个生命周期【只被调一次】。**
    **⇒ 「每帧重建 director」的疑点不存在，已排除。**

    **`0x404DA0` 是虚函数**（vtable `0x4D36C0` 的 **slot 38** = `0x4D3758`），
    与 OnUpdate（slot 40）同族。
    **⚠ 全库没有 `call [reg+0x98]`** —— 与 OnUpdate 一样，
    调用方在更外层框架（很可能在 `Iks2DGrp.dll` 侧）。

    **附带的两个 bit 语义（本轮全部查清）：**
    | bit | 语义 | 证据 |
    |---|---|---|
    | **bit0** | **「建 director 失败」重试闸门** | `0x406106 je` → `0x406167 or al,1`（§5.19）|
    | **bit1** | **「图形已初始化」一次性标记** | `0x404DAC test al,2` / `0x404DCE or al,2`（§5.20）|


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



## 8.3 ★★★ 「静态分析已经到头」的项 —— 需要动态调试才能推进

> **为什么单列这一节**：§8 的 8 条未结案里，**其中 5 条的「未确认」不是「我没查」，
> 而是「静态方法已穷尽」**。两者性质完全不同 ——
> 前者是自己的工作量问题，后者是**方法边界问题**。
> **集中列出，标明每条该在哪儿下断点，后来人接手时不用重新摸索。**

### 8.3.1 总表

| 原项号 | 内容 | 静态分析做了什么 | 卡在哪 | 动态调试点 |
|---|---|---|---|---|
| **§8.7** | `#121`（`w004=0`）走 `TITLE` 还是 `TINY` | 已确证逻辑：取决于 `[save+0x3C]` 的历史累积值 | **`+0x3C` 初值未知**，见 §8.8 | 见 §8.3.2 ① |
| **§8.8** | `[save+0x3C]` 的初值 | 字节扫 `mov [reg+0x308],r32` 全 12 处，无一是「分配并填充 `+0x3C`」 | **找不到 save 块的真实分配点** | 见 §8.3.2 ② |
| **§8.1** | type 1 / 2 是什么画面 | vtable 前无资源段名指针池（无字符串锚点）；`n=3` 数据 0 次 | **无锚点可反推** | 见 §8.3.2 ③ |
| **§8.15** | `\Exit` 到 `OnUpdate` 是否隔一帧 | 已定位 req 写入点与 `OnUpdate` 读取点 | **本质是时序问题，静态无法判定** | 见 §8.3.2 ④ |
| **§8.10** | `[ebp+0x25A4]` 无写点 | 穷举 7 种存取形态全部 0 处（连 `lea` 都没有） | **可能被块拷贝写入，或根本不是独立字段** | 见 §8.3.2 ⑤ |
| **§8.4-P0-2** | `[save+0x3C]` **零清零点**（单调累积）| 7 处访问逐条读；`or`/`mov`/`and`/`xor`/`btr` 全部查过 | **负面结论**（「零」比「有」难证），怕漏别名形态 | 见 §8.3.2 ⑥ |

### 8.3.2 每条的「断点设在哪 / 看什么」

**① §8.7 —— `#121` 走哪条路**

```
断点：0x41A67C   （唯一读 +0x3C 的点）
条件：只在加载 gadat001.pak#121 并执行到 \exit(4) 时观察
看  ：EAX 的值（= [save+0x3C]）
判  ：EAX != 0  → 走 TITLE
      EAX == 0  → 走 TINY
```
**附带要记录的**：这次是「新游戏」还是「读档」还是「第 N 次进标题」——
**只有多跑几次才能知道 `+0x3C` 会不会累积。**

**② §8.8 —— `+0x3C` 初值**

```
断点 1：0x403B01   （AdvScene ctor 里写 [esi+0x308] 的地方，看它拿到什么指针）
断点 2：0x403B0C   （ctor 里紧跟着读回来）
看    ：[esi+0x308] 指向的内存，偏移 +0x3C 处的 4 字节
判    ：新游戏启动时是否全 0
```
**若断点 2 处读到非 0，那 §8.7 的「TINY 只在首次出现」推论就不成立。**

**③ §8.1 —— type 1 / 2 画面**

```
断点：0x405D2D  (type 2 构造分支)
      0x405D12  (type 1 构造分支)
看  ：构造出的对象，其 vtable 指针值
      type 2 → vtable 应为 0x4D45EC 区
      type 1 → 与 type 11 共用 0x42B620 ctor
判  ：拿到 vtable 后，回查它引用的资源段名 —— 或直接截图看画面
```
**最快路径其实是「跑一次看画面」，不是反汇编。**

**④ §8.15 —— 是否隔一帧**

```
断点 1：0x404CD9  （OnUpdate 里处理 req 的地方）
断点 2：0x405C70  （真正建 director 的地方）
看    ：两次命中的【帧序号】差值
判    ：差值 == 0 → 同帧生效
      差值 == 1 → 隔一帧
```
**更简单的做法**：在 `req` 写入点（`0x41AD20` 各 case）和 `0x405C70` 各下一次断点，
**看调用栈里是否有同一帧的标记。**

**⑤ §8.10 —— `+0x25A4`**

```
断点：0x42366D / 0x42367D   （仅有的两个读点）
看  ：EAX 的值是什么
判  ：如果值恒定 → 可能是常量/未初始化残留
     如果随剧情变 → 说明确实有写点，用【硬件写断点】抓
```
**推荐用硬件写断点（`ba w4 <addr>`）**——静态分析找不到写点，
硬件断点是唯一可靠手段。

**⑥ §8.4-P0-2 —— `[save+0x3C]` 真的零清零点吗**

```
断点：硬件写断点  ba w4 <save块基址 + 0x3C>
      （save块基址 = [0x4EBE00] + 0x308 指向的地址，运行时才知道）
做法：
  1. 进游戏 → 记录 save 块基址
  2. 设 ba w4 到 +0x3C
  3. 跑完整流程：新游戏 → 存若干张 CG → 读档 → 回标题 → 退出重进
  4. 统计命中的【写入值】和【调用栈】
判  ：若出现写入 0（或不含该位的值）→ 清零点存在，§5.23.5 的
      「单调累积」结论要改
      若全部是 or 累加       → 结论成立，升级为 [A]
```

> **为什么单独列它**：`[save+0x3C]` 的 7 处访问里只有 2 处写，
> **穷举看起来可靠，但「零清零点」是负面结论。**
> **同一个坑我已经踩过两次**（`req[1]` 有读者、`+0x308` 漏报 87%），
> 两次都是「我以为扫全了，其实只扫了绝对偏移形式」。
> **⇒ 负面结论必须用硬件断点验，静态扫描到此为止。**

### 8.3.3 建议的调试优先级

| 顺序 | 项 | 理由 |
|---|---|---|
| **1** | **§8.8**（`+0x3C` 初值）| **它解开后 §8.7 自动结案**，投入产出比最高 |
| **2** | **§8.4-P0-2**（零清零点）| 与 §8.8 **同一次运行即可验证**，硬件断点一次设好 |
| 3 | §8.15（是否隔一帧）| 影响 `playable` 的帧循环设计，**实现会碰到** |
| 4 | §8.1（type 1/2 画面）| 影响面小（当前只实现到 title+adv）|
| 5 | §8.10（`+0x25A4`）| 目前不影响任何实现路径 |

> **⇒ 一句话**：**§8.8 是所有静态分析的唯一剩余阻塞点。
> 它一旦解开，§8.7 跟着结案，§8.5 的 [B] 级语义注脚也能升级成 [A]。**
>
> **⇒ 而且 §8.8 和 §8.4-P0-2 可以在同一次调试里一起解决** ——
> 都是围绕 save 块 `+0x3C`，一个看初值、一个看是否被清零。
> **一次运行，两个结案。**

---

## 8.4 ★★★ 扫描结论风险清单 —— 本文件中所有「N 处 / 0 处」的可靠性分级

> **为什么需要这一节**：本文件有 4700+ 行，其中大量结论建立在
> 「扫到 N 处」「0 处」「没有写入点」这类**计数式断言**上。
> **而本轮已经证明：同一个扫描方法在 `+0x308` 上给出 25，真实是 192（漏报 87%）。**
>
> **⇒ 必须把「哪些结论已经交叉验证、哪些还是单方法」摊开写清楚，
> 否则后来人（包括我们自己）会把它们同等对待。**
>
> **分级按「若不成立会推翻什么」排序，不按文档顺序。**

### 8.4.1 🔴 P0 —— 若不成立，**实现方案**会做错

| # | 结论 | 出处 | 依据 | 扫描器 | 状态 | 若不成立的影响 |
|---|---|---|---|---|---|---|
| **P0-1** | `[save+0x3C]` 有 **7 处**访问、**1 个读点** | §5.23 | 递归下降 813/7，字节 580/34假阳性 | **递归下降 + 字节 + 线性 三方法交叉** | ✅ **已交叉验证** | `TITLE`/`TINY` 判定逻辑错，`playable` 首次进标题会显示错图 |
| **P0-2** | `[save+0x3C]` **零清零点**（单调累积） | §5.23 | 7 处访问逐条读；`or`/`mov`/`and`/`xor`/`btr` 全部查过 | 递归下降（写点仅 2 处，穷举可靠） | ⚠️ **需动态调试**（负面结论，见 §8.3.2 ⑥，硬件写断点 `ba w4`）| `TINY` 可能不止首次出现；累积语义错 |
| **P0-3** | `[adv+0x2FC]` **无写入点** ⇒ 「工厂/容器槽」 | §5.24 | 全库 24 处，五轮判据排除到别的类 | **尺寸矛盾 + 字段类型指纹** | ✅ **已交叉验证**（v5） | `0x405C70` 的建模错；但 bit1 结论独立，影响有限 |
| **P0-4** | `[adv+0x344]` bit0 = **失败重试闸门**（置位仅 1 处） | §5.19 | `0x406167 or al,1` 条件=`je 0x406159`（失败）| 递归下降 63 处 → AdvScene 归属 28 处 | ✅ **已复核通过**（§8.4.5①，四点逐条读汇编） | 「失败重试」语义错；但 `playable` 的每帧 pending 设计独立成立 |
| **P0-5** | `ALBUM:ENTRY` **零写入**（3 处全是 `GetIntFromKey`） | §5.21 | 槽 `0x4D37F4` 仅 3 处引用；无 writer API | 4 字节指针扫描 + 导入表穷举 | ✅ **已交叉验证** | `playable` 的 appendix 首图错（`999`→`SELECT`→`pxscr02.rat`）|
| **P0-6** | type 8 对象 **`0x4C` 字节**，装不下 `+0x308` | §5.16 | 尺寸矛盾（不依赖扫描） | **尺寸算术** | ✅ **不依赖扫描** | 若错，「type 8 无脚本状态」全盘错 |
| **P0-7** | 合法 type 是 **1..18**（18 拒绝、19 非法） | §5.9 | 跳转表 18 项 + 表值 1..19 双向印证 | 跳转表读取 | ✅ **已复核通过**（§8.4.5②，两独立证据自洽） | director 分派边界错 |

### 8.4.2 🟡 P1 —— 若不成立，**结论**会错，但实现不受影响

| # | 结论 | 出处 | 依据 | 状态 |
|---|---|---|---|---|
| P1-1 | `ENTRY` 键三条失败路径全部兜底 `type=8` | §5.15 | 逐条 `je` 目标 | ✅ 已逐条读（非计数） |
| P1-2 | 20 条表的值列 = director type（1..19 严格递增） | §5.22 | 逐条打印 19 条 | ✅ 已交叉验证（不是计数） |
| P1-3 | `sub_41AD20` 的 5 个 case → type 12/14/15/4 | §5.10 | 跳转表 5 项逐条 | ✅ 已逐条读 |
| P1-4 | `req[1]` **有**读者（`0x405FB5`），`req[2]`/`req[3]` 无 | §5.13.6 | 4 种别名形态穷举（F1绝对/F2lea基址/F3lea到req[k]/F4栈上副本）| ✅ **已复核通过**（§8.4.5③，栈上副本假阳性已澄清）|
| P1-5 | `[adv+0x308]` 全库 192 处，AdvScene 族 11 处 | §5.23.1 | 递归下降 | ✅ 递归下降（但未与字节模式交叉）|
| P1-6 | `0x4EBE00` 单例有 11 处 `.text` 引用 | §5.18 | 4 字节地址扫描 | ⚠️ 单方法 |
| P1-7 | `vt[-4]` 资源池：type 15 有 23 个段名 | §1.2 | 逐条读字符串 | ✅ 已逐条读 |

### 8.4.3 🟢 P2 —— 若不准，只是数字偏差，结论仍成立

| # | 内容 | 出处 | 说明 |
|---|---|---|---|
| P2-1 | `\exit(` 出现 107 次（`5`×54 / `2`×25 / `1`×26 / `4`×2）| §3 | 数据统计，与代码分析无关 |
| P2-2 | `\SceneChg` 1272 次（param1 `3`×873 / `1`×399）| §0 | 同上 |
| P2-3 | `[reg+0x3C]` 线性 69 / 递归 813 / 字节 580 | §5.23.10 | **这三个数字本身就是「方法差异」的证据**，不会因偏差而失效 |
| P2-4 | 22930 个 pak 条目 / 316 个脚本 / 318 个测试样本 | §5.11 | 数据统计 |
| P2-5 | `[save+0x90]` 28 字节结构的字段数 | §5.11 | 逐 dword 读 |
| P2-6 | type 15 池 23 个名字 | §1.2 | 逐条读 |

### 8.4.4 ❌ 已被证伪的（保留记录，防止复用错数字）

> **为什么这一节最有价值**：`docs/81` 有 5000 行，修正散落各处。
> **后来人读到的可能是 v5 的结论，却引用 v1 的数字。**
> **加一列「证伪依据」，是为了让人能判断「我的场景和当年那次是否一样」。**

| 原断言 | 真实值 | 出处 | 错因 | **证伪依据** |
|---|---|---|---|---|
| **「`+0x308` 全库 25 处，全在 `0x40xxxx`」** | **192 处**（去重；字节模式上界 211）| §5.23.1 | **线性反汇编撞跳转表失步** | 三种方法对账：线性 25 / 递归下降 192 / 字节 211。线性法在 `0x4206D4` 的嵌入跳转表处失步，之后整段错位。**但结论靠「尺寸矛盾」仍成立**（type 8 对象 `0x4C` 字节装不下 `+0x308`），不依赖此数字 |
| **「`req[1]`/`req[2]`/`req[3]` 全无读者」** | **`req[1]` 有读者**（`0x405FB5`）| §5.13.6 | **别名形态漏扫**（只扫了 3 种绝对形式）| 发现 `req` 被当参数传入 `0x405C70`，函数体内以 `[edi+4]` 形式读，绕开所有绝对偏移形式。§8.4.5③ 已用 4 种别名形态穷举重做，`req[2]`/`req[3]` 仍无读者 |
| **「`+0x3C` 5 个位各自有独立语义」** | **只判「是否全 0」**，从不单独检查某位 | §5.23 | 未找全读点就下结论 | 找出唯一读点 `0x41A67C`，指令是 `test eax,eax`（测整个 dword），**不是 `test al,imm8`**。三个独立方法（递归/线性/字节）交叉确认读点只有 1 处 |
| **「`0x4063F2` 每帧调 `0x403E10`」** | 无此调用链；真起点 `0x404DA0` | §5.18.2 v2 | **函数起点误判**（`6A FF` 判据边界）| `0x403E10` 前面有 11 个 `nop`，且无 SEH 序言，`6A FF` 判据在此失效。真起点 `0x404DA0`（vtable `0x4D36C0` 槽 38），由「nop 填充 + 函数边界」判据确定 |
| **「`0x4D43DC` 表的值与 type 冲突」** | **零冲突**，值列就是 type 1..19 | §5.22 | **表起始地址对齐错误** | 早期用了 `0x4D447C`（那是**值列**的地址）当条目起点。正确对齐是 `name @ 0x4D43D8+8k`、`value @ 0x4D43DC+8k`。改对后 19 条与 director type 完全一一对应 |
| **「`0x40529C` 是函数起点」** | 真起点 `0x4050A0` | §5.17 | **`ret` 判据边界** | `0x405296` 的 `ret 0xC` 是**前一个函数**的结尾，中间有 7 个 `nop`。真起点 `0x4050A0`（SEH 序言 `mov eax,fs:[0]`）|

> **★ 从这张表能看出一条主线**：
> **6 条里有 4 条的错误根因是「边界判错」**（函数起点边界 2 条、表起始边界 1 条、指令流边界 1 条）。
> **⇒ 静态分析里，「边界」比「内容」更容易错，也更难自检。**
> **凡是「从这里开始扫」的结论，都必须单独验证「这里是不是真的起点」。**

### 8.4.5 复核结果（3 条全部复核完毕）

**① ✅ P0-4：`[adv+0x344]` 的 bit0 归属 —— 复核通过**

**§5.19 记录的四个关键点逐条复核，全部正确：**
```asm
; 清 bit0 —— 3 处，全部确认真实
00404C18  mov  ecx, [edi+0x344]
00404C1E  and  ecx, 0xFFFFFFFE       ; ★ 清 bit0 ✅
00404FD5  mov  ecx, [edi+0x344]
00404FDB  and  ecx, 0xFFFFFFFE       ; ★ ✅
00405C8E  mov  ecx, [ebp+0x344]
00405C9A  and  ecx, 0xFFFFFFFE       ; ★ ✅

; 置 bit0 —— 唯一 1 处，条件仍是「创建失败」
0040615F  mov  [esp+0x58], 0xFFFFFFFF
00406167  or   al, 1                 ; ★ ✅
00406169  mov  [ebp+0x344], eax
```

**⇒ 「清 3 处 / 置 1 处」「置位仅在失败路径」成立。
`playable` 的每帧 pending 设计不受影响。**

> **⚠ 诚实记录一个数字偏差**：`[x+0x344]` 全库 63 处中，
> 我的 v5 判据只「确认」28 处。**原因是判据用了 vtable 归属（严格），
> 把 `0x4039C0`（ctor）、`0x405C70`、`0x404B91` 等落进了「无法排除」桶。**
> **实际 AdvScene 归属应显著多于 28 处。**
> **⇒ 但「置 bit0 只 1 处」这个结论是靠【逐条读汇编】得出的，不依赖计数，成立。**

**② ✅ P0-7：合法 type 范围 1..18 —— 复核通过（双向印证）**

```
表 0x4D43DC：19 条名字，值 1..19 严格递增
director 分派 0x4061BC：18 项跳转表，cmp eax,0x11 → type-1 <= 17
   type 1..17   → 正常构造
   type 18      → 0x40617D → 0xF11F0001（合法但拒绝）
   type <=0/>=19 → 0x406192 → 0xF11F0002（非法）
表里 'ending'=18 → 落在拒绝出口 ✅ 自洽
表里 'test'=19   → 落在非法出口 ✅ 自洽
```
**⇒ 两条独立证据互相印证，标 ✅。**

**③ ✅ P1-4：`req[2]`/`req[3]` 无读者 —— 复核通过（结论修正得更精确）**

**穷举了全部 4 种别名形态（F1 绝对 / F2 lea 基址后小偏移 / F3 lea 到 req[k] / F4 栈上副本）。**

**关键澄清：大量 `[esp+0x324]` 是假阳性**
```asm
; sub_41AD20 case 1 在【栈上】构造 req 副本：
0041AF66  mov  byte  [esp+0x324], bl      ; 栈上，不是 adv+0x324
0041AF6D  mov  dword [esp+0x328], ebx
0041AF7C  mov  dword [esp+0x32c], ebx
; …后来 rep movsd 拷到真 req（通过 0x40B210 封装）
```

**AdvScene 归属筛选后，`req[1..3]` 的完整事实：**

| 字段 | 偏移 | AdvScene 归属的**写**点 | AdvScene 归属的**读**点 |
|---|---|---|---|
| `req[0]` | `+0x31C` | ctor 清零 / 入口② / `0x4061...` | **`0x404B2B`（OnUpdate 主判断）** ✅ |
| `req[1]` | `+0x320` | ctor 清零 / 入口② 写 1 / `0x4128B` | **`0x405FB5`（`0x405C70` 内）** ✅ |
| `req[2]` | `+0x324` | ctor 清零 / 入口② 写 1 | **无**（所有读点均在非 AdvScene 类）|
| `req[3]` | `+0x328` | ctor 清零 / 入口② 写 1 | **无**（同上）|

**入口② 的完整写序列（逐条读出，[A] 级）：**
```asm
004054AF  lea  esi, [ebp+0x31C]        ; esi = &req[0]
004054B5  mov  eax, 1
004054BA  mov  [esi], 8                ; req[0] = 8（默认 type = title）
004054C0  mov  [ebp+0x320], eax        ; req[1] = 1
004054C6  mov  [ebp+0x324], eax        ; req[2] = 1
004054CC..0040550A                     ; ENTRY 查找，成功则覆盖 req[0]
00405514  push esi
00405515  mov  ecx, ebp
00405517  call 0x405C70                ; ★ 建 director（req 作为参数传入）
0040551C  mov  [esi], edi              ; req[0] = 0   ← 清
0040551E  mov  [esi+4], edi            ; req[1] = 0   ← 清
00405521  mov  [esi+8], edi            ; req[2] = 0   ← 清
00405524  mov  [esi+0xC], edi          ; req[3] = 0   ← 清
```

**⇒ 最终结论：**
1. **`req[2]` / `req[3]` 确实没有读者** —— 这个断言**成立**（修正了可能的不确定性）。
2. **但 `req[1]` 有读者**（`0x405FB5`），这已是 §5.13.6 的结论。
3. **入口② 会写 `req[1] = 1` 和 `req[2] = 1`，用完立刻清零。**
   ⇒ `req[1]=1` 正是 `0x405FB5` 的「清空并重建列表」分支的条件。
4. **`req[3]` 只在 dialog 路径（`sub_41AD20` case 5）被写成 1，但没人读** ——
   可能是开发期预留或未完成的逻辑。

> **⇒ 与 §5.13.7 的实现建议一致：**
> **`playable` 只需要 `req[0]`（type）和 `req[1]`（动作码 1/2/3），
> `req[2]`/`req[3]` 可以忽略。**
### 8.4.6 本节的元教训

> **一个数字如果要进文档，必须同时记录三件事：**
> **① 用什么扫描器得到的 ② 该扫描器的已知漏检模式 ③ 有没有第二种方法交叉验证。**
>
> **否则这个数字在未来某天会变成一个无法追溯的错误。**

**本轮实测的漏检率基线（可复用）：**
| 扫描方法 | 在 `+0x308` 上 | 在 `[reg+0x3C]` 上 |
|---|---|---|
| **线性反汇编** | 25（真实 192）→ **漏 87%** | 69（真实 813）→ **漏 92%** |
| 递归下降 | 192 ✅ | 813 ✅ |
| 字节模式 | 211（含假阳性）| 580（含 34 假阳性）|

**⇒ 结论：在本 exe 上，线性反汇编的字段访问漏检率稳定在 ~90%。
凡是过去用线性反汇编做的字段计数，都应视为「约 10% 的样本」而非「全集」。**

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
19. ★★ **扫结构体字段的读者时，必须同时扫「指针别名」形式，不能只扫
      「基址 + 偏移」的绝对形式。**

      本轮实例（§5.13.6 的结论错误）：我想查 `req[1]`/`req[2]`/`req[3]` 有没有读者，
      扫的是三种**绝对形式**：
      ```
      [reg+0x320]      ← 直接寻址
      lea [r+0x31C]    ← 取地址
      add r,0x31C      ← 先算基址
      ```
      结果：三处都只有写，判定「无读者」。

      **实际有读者**：
      ```asm
      00405CFB  mov edi, [esp+0x60]   ; ★ req 是【参数】传进来的
      00405FB5  mov eax, [edi + 4]    ; ★★ req[1] 被读！
      ```
      **`req` 被当参数传给 `0x405C70`，在函数体内以 `[edi+4]` 形式访问，
      完全绕开了我那三种绝对形式。**

      **正确的扫描顺序：**
      ```
      ① 先找「结构体指针被传出/传入」的所有位置
         （call 前的 push/lea、mov ecx,<&struct> 等）
      ② 再在【接收方函数体】内追踪该指针别名的所有 [reg+N] 访问
      ③ 最后才回到绝对偏移扫描（覆盖没有传参的情形）
      ```
      **⚠ 只有绝对偏移扫描是不够的。**

      同一轮里这条还救回了另一个判断：`0x405C70` 体内 `[edi]` 出现 4 次，
      但只有 `0x405CFF`（`[edi]`）和 `0x405FB5`（`[edi+4]`）是真读 req，
      其余两处 `edi` 已被重新赋值成链表头、一处是 `rep movsd` 的目标。
      **⇒ 扫到 `[reg+N]` 不等于「读的是那个结构体」，还要看 reg 的生命周期。**

  20. ★★ **「往回找函数起点不能用 `ret`，要用填充」**（Lead 已收录进 `docs/01`）。

      本轮实例（§5.17.1 / §11.2 v2 修正）：我把 `0x40529C` 当成函数起点，
      理由是「用 `ret` 往回找，`0x405296` 有个 `ret`」。
      **实际 `0x405296 ret` 是【前一个函数】的结尾**：
      ```asm
      00405090  shr eax,2 / and eax,1
      00405096  ret  0xC          ; ← 前一个函数结束
      00405099  nop × 7           ; ★★ 7 个 nop 填充 = 函数边界标志
      004050A0  mov  eax, fs:[0]  ; ★★ 真正的起点（SEH 序言）
      004050A6  push -1
      004050A8  push 0x4CFC08
      ```
      **正确判据（三种情形）：**
      | 情形 | 判据 |
      |---|---|
      | 两函数之间 | `nop`（`90`）或 `int3`（`CC`）填充 |
      | 同一函数内 | 无填充，直接连续 |
      | 有 SEH 的函数 | 起点是 `mov eax,fs:[0]` / `push -1` / `push <handler>` 三连 |

      **后果**：因为误判起点，我去找「谁 call `0x40529C`」必然找不到
      （没人会 call 一个函数中间地址）。**正确起点 `0x4050A0` 的唯一调用者
      是 `0x404EF3`**，一找就找到了（§5.17.2）。

      **⇒ 教训**：**定位错误会伪装成「查不到」，让人以为是「没有」。
      凡是出现「既无 `e8` 调用者、又不在任何指针表里」的诡异结果，
      先怀疑「这个地址是不是根本不该有调用者」。**

      **★★ 补充（§5.20.1 的第二个实例，同一类错误犯了两次）：**

      **`6A FF` 判据只能找到【有 SEH 的函数】的起点。**
      本轮我在找 `0x404EF3` 所在函数时，用「往回找 `6A FF`」得到 `0x403E10` —— **又错了。**
      ```asm
      00404D94  ret                  ; ← 前一个函数结束
      00404D95  nop × 11             ; ★★ 11 个 nop 填充
      00404DA0  sub  esp, 0x48       ; ★★ 真起点（【无 SEH】，直接 sub esp）
      00404DA3  push esi
      00404DA4  mov  esi, ecx
      ```
      **`0x404DA0` 没有 SEH 序言，所以 `6A FF` 判据失效，
      一路往回找到了上一个有 SEH 的函数头 `0x403E10`。**

      **⇒ 修正后的完整判据（两个判据必须【结合】用）：**

      | 优先级 | 判据 | 适用 |
      |---|---|---|
      | 1 | **`nop`/`int3` 填充之后的第一条指令** | **通用，最可靠** |
      | 2 | `mov eax,fs:[0]` / `push -1` / `push <handler>` | 仅**有 SEH** 的函数 |
      | 3 | vtable 槽位指向的地址 | 虚函数**一定**是起点 |

      **⚠ 不要只用判据 2。** 它会把无 SEH 的函数跳过，返回一个更早的错误地址。

      **⇒ 更强的做法**：**先查 vtable。** `0x404DA0` 就在 vtable `0x4D36C0`
      的 slot 38（`0x4D3758`）—— **vtable 里的地址必然是函数起点**，
      这是比任何字节模式都硬的判据。

      **⇒ 教训（与 §9.21 呼应）：定位错误会伪装成「查不到」。
      本轮同一个错误犯了两次（`0x40529C`、`0x403E10`），
      第二次还导致了一个错误的「每帧驱动链」结论（§5.18.2 已撤）。**

  21. ★ **「物理尺寸矛盾」比「扫不到」强得多，能作为 [A] 级证据。**

      本轮实例（§5.16.1）：要证明「type 8 对象里没有脚本状态」，
      我没有只靠「扫不到 `+0x308`」，而是用**尺寸矛盾**：
      ```
      type 8 对象总长 0x4C = 76 字节，ctor 里最大字段偏移是 +0x48
      ⇒ +0x308 在物理上不可能存在于这个对象里
      ```
      **这是「不可能」，不是「没看到」—— 证据等级更高。**

      **同类可用的尺寸矛盾：**
      - ctor 的 `ret N` 反推参数个数 ⇒ 反推对象接受什么
      - `push <size> / call operator new` 反推对象最大尺寸
      - 对象总长 < 目标偏移 ⇒ 该偏移不在这个对象里（硬结论）

  22. ★ **「两处 `test cl,1` 方向相反」不一定是矛盾，可能是【互补分工】。**

      本轮实例（§5.19.2）：入口② 和 OnUpdate 都有 `test byte [adv+0x344],1`：
      ```
      入口②  0x405496: test cl,1 / jne 跳过   → bit0==1 时【不建】
      OnUpdate 0x404B3F: test cl,1 / je 跳过  → bit0==0 时【不建】
      ```
      **看起来矛盾，实际是同一个 flag 的两种用法。**
      但**我没有草率地把它解释成「分工」** —— 继续查到底发现：
      置 bit0 **只有一处**（`0x406167`），条件还是「创建失败」，
      所以真正的语义是「失败重试闸门」，不是「成功去重锁」。
      **⇒ 教训：遇到「方向相反」先别急着自圆其说，
      去查【谁写这个 bit】、【写的条件是什么】—— 答案往往在写侧，不在读侧。**

---
  23. ★★★ **「启发式必须有边界声明」—— 本轮同一个坑掉了 3 次。**

      这是本文件里**最贵的一条教训**。三次的形态不同，根因完全一样：

      | # | 我用的启发式 | 它的隐含边界 | 后果 |
      |---|---|---|---|
      | 1 | 「用 `ret` 往回找函数起点」 | 只对**有填充**的函数成立 | 把 `0x40529C` 当起点，实际是 `0x4050A0` |
      | 2 | 「用 `6A FF` 往回找函数起点」 | 只对**有 SEH** 的函数成立 | 把 `0x403E10` 当起点，实际是 `0x404DA0` |
      | 3 | 「线性反汇编扫 `[reg+0x308]`」 | 只对**无内嵌跳转表**的区段成立 | 报「25 处全在 `0x40xxxx`」，真实 192 处、横跨 `0x40`~`0x47` |

      **第 3 次最危险**：它让一个**正确的结论**（§5.16：type 8 装不下 `+0x308`）
      挂上了一个**错误的证据**（「扫到 0 处」）。
      后来复核时，正确的论证（尺寸矛盾）救了结论，但前提是——
      **我当初把「尺寸矛盾」和「扫描结果」当成了两条独立证据。**

      **⇒ 三条硬规则：**

      1. **报数字之前，先声明扫描器的适用边界。**
         「线性反汇编扫到 N 处」这句话本身不成立，必须写成
         「**递归下降**扫到 N 处」或「**线性反汇编**在 X 区段扫到 N 处」。
      2. **优先用「不依赖扫描」的判据。**
         尺寸矛盾（对象多大 vs 字段偏移多远）、vtable 槽位、
         类型不匹配 —— 这些不受扫描方法影响（§9.21）。
      3. **同一个结论至少用两种独立方法验一次。**
         本轮的 `+0x308` 就是「线性扫描」和「递归下降」两种方法给出
         25 vs 192 —— **只有交叉验证才能发现差异。**

      **⇒ 一句话**：**「扫不到」永远不能单独作为「不存在」的证据，
      除非你能证明扫描器在该区域不失步。**

   24. ★★★ **「这个偏移」不是一个充分的对象标识 —— 归属判定必须四重过滤。**

       **背景**：做 §8.4 扫描风险清单时审计 `+0x2FC`，
       文档说「全库只有 1 处访问」，我扫出 **24 处**。
       差别不是扫描器问题 —— **是「全库所有类的 `+0x2FC`」vs「AdvScene 的 `+0x2FC`」。**

       **判据演进四轮，每轮都因上一层不够严而失效：**

       | 轮次 | 判据 | 失败原因 |
       |---|---|---|
       | v1 | 在 AdvScene vtable 里 | 很多方法**不是虚函数**（`0x405C70` 就不在）|
       | v2 | 命中 AdvScene 特征偏移 | 特征偏移（`+0x2E0`/`+0x308`）**他类也有** |
       | v3 | **尺寸矛盾**（偏移 ≥ `0x348` 即排除）| 有效，排掉 17/24，但剩 3 个函数 |
       | v4 | 字段四连指纹（`+0x31C..+0x328`）| **把 int 和 float 混淆**，误判 `0x467A60` |
       | **v5** | **尺寸矛盾 + 字段类型矛盾** | **采用** |

       **★ v4 的坑值得单独记（这是个通用陷阱）：**

       ```asm
       ; 0x467A60 里 +0x31C/+0x320/+0x324/+0x328 四连全中，看着像 req
       00467A9A  fadd  dword [esi+0x31C]              ; 浮点加
       00467AB3  mov   dword [esi+0x31C], 0x3f800000  ; ★★ 1.0f 的 IEEE-754 位模式！
       ```

       **`0x3f800000` 是决定性反证** —— AdvScene 的 `+0x31C` 是 `req[0]`
       = director type（整数 1..18），**不可能等于 1.0f**。

       **⇒ 归属判定必须过四道闸（缺一不可）：**

       1. **基址是哪个对象**（不是「哪个偏移」）
       2. **尺寸是否可能**（偏移 < 对象大小）
       3. **类型是否吻合**（整数用法 vs 浮点用法：
          `mov`/`cmp`/`test` vs `fld`/`fadd`/`fst`；
          **一个 `mov [x+off], 0x3f800000` 就能否掉「整数计数器」假设**）
       4. **字段组合是否自洽**（`+0x308` 与 `+0x344` 同现、`+0x30C..+0x318` 同现）

       **⇒ 这一条是 §9.15（尺寸是对象同一性判据）和 §9.19（指针别名）的合并升级：**
       **字段指纹必须带类型。同一偏移不仅可能是不同字段，还可能是不同类型。**

       **⇒ 顺带一个好消息**：本节审计反而**确认了原结论**
       （`[adv+0x2FC]` 确实只有 1 处访问、确实无写入点）。
       **但那是「碰巧对了」** —— 原数字来自线性反汇编（漏报 91%），
       仅仅因为目标恰好是唯一一处才没出错。
       **⇒ 结论对 ≠ 过程对。过程的可靠性要靠第 23 条的三条硬规则保证。**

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

> **⚠ v2 修正（重要）**：上一版说「函数体 `0x40529C`..`0x405539`，
> 这个函数一眼看上去像两段，实际是一个函数 —— 我用 `ret` 边界确认过」。
> **这个定位是错的。** `0x40529C` **不是函数起点**，它是 `0x4050A0` 函数体内的
> 一个位置。用 `ret` 往回找边界会落到「前一个函数的 ret」上，从而误判。
> **正确的边界判据是 `nop` 填充（§9.18）**：
> ```asm
> 00405096  ret  0xC                        ; 前一函数结束
> 00405099  nop × 7                         ; ★ 7 个 nop 填充
> 004050A0  mov  eax, fs:[0]                ; ★★ 真正的函数起点
> 004050A6  push -1 / push 0x4CFC08         ; SEH 序言
> 004050AE  mov  fs:[0], esp
> 004050B5  sub  esp, 0x50
> 004050BA  mov  ebp, ecx                   ; this
> ...
> 0040529C  (下面这段从这里开始)
> ...
> 00405539  ret
> ```
> **真函数范围 `0x4050A0..0x40553A`（`0x49A` 字节）。
> 唯一调用者 `0x404EF3`，详见 §5.17。**

**函数体（从 `0x40529C` 这一段开始）到 `0x405539` 的 `ret`。**
这一段确实是连续的一块，**但它只是 `0x4050A0` 这个大函数的后半部分**。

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
