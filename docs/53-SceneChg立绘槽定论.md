# `\SceneChg` 立绘三槽：机器码定论

> 2026-12-04。用 `tools/disasm.py`（capstone）逐条核实，
> 推翻 `docs/33` §2.4 的 `slots=/*NULL*/` 注释。

---

## 一、结论（先说结果）

| 问题 | 答案 | 证据 |
|---|---|---|
| `\SceneChg` 传给 `Adv_SceneChg_DrawFace` 的 `a2` 是不是 NULL | **不是**。是 `adv + 0x224` = `adv+548` | `0x424367` `lea ecx,[ebx+0x224]` |
| 三槽全 0 的语义 | **清空三槽**（不是沿用） | 循环体第一步无条件 `CloseGObj` |
| 槽 x 偏移常量在哪 | `0x426733`：`-160 / 0 / +160` | 见 §三 |
| priority 偏移常量在哪 | `0x42671B`：`3 / 1 / 5` | 见 §三 |

---

## 二、`a2` 的真实来源（决定性证据）

`sub_424070`（`\SceneChg` 的 handler）尾部，`0x424358`–`0x424377`：

```asm
00424361  74 04               je       0x424367
00424363  89 44 24 14         mov      dword ptr [esp+0x14], eax
00424367  8D 8B 24 02 00 00   lea      ecx, [ebx + 0x224]   ; ★ ecx = adv + 548
0042436D  57                  push     edi                  ; edi = 0 → a3（fade）
0042436E  51                  push     ecx                  ; ★★ a2 = adv+548，不是 0
0042436F  8B CB               mov      ecx, ebx             ; this
00424371  89 B3 88 F0 00 00   mov      dword ptr [ebx+0xf088], esi
00424377  E8 74 23 00 00      call     0x4266f0
```

**`push ecx` 这条被 IDA 的伪 C 完全渲染丢了**，于是变成 `sub_4266F0(this+36, 0)` ——
看起来像传 NULL，实际是传三槽数组的地址。

`docs/33` L339 自己写着「`this+548` 起 3 个 dword 传给 `Adv_SceneChg_DrawFace`
（`0x42436D` 的 `lea ecx,[ebx+224h]`）」—— **那句是对的，L196 的注释是错的**。
同一个文档自相矛盾，当时没发现。

### 反证（先于机器码得出的推理）

- `sub_4266F0` 的签名是 `(this, a2, a3)` 三个参数
- 伪 C 里的调用只给两个实参 `sub_4266F0(this + 36, 0)`
- 若 `a2` 真是 NULL，循环体第一轮 `*(a2 + 0)` 就读地址 `0x0` → **必然 ACCESS_VIOLATION**
- 而 `\SceneChg` 全库跑了 **1306 次**，原版**没崩**

三条合起来指向「伪 C 丢了一条 `push`」。机器码证实了这一点。

---

## 三、两张常量表（`sub_4266F0` 开头）

```asm
0042671B  mov dword ptr [esp+0x30], 3            ; priority[0]
00426723  mov dword ptr [esp+0x34], 1            ; priority[1]
0042672B  mov dword ptr [esp+0x38], 5            ; priority[2]

00426733  mov dword ptr [esp+0x24], 0xffffff60   ; x[0] = -160
0042673B  mov dword ptr [esp+0x28], ebx          ; x[1] =    0   (ebx 此时为 0，见 0x426707 xor ebx,ebx)
0042673F  mov dword ptr [esp+0x2c], 0xa0         ; x[2] = +160
```

与 `rev-flow2` 的结论一致：**`0x42671B` 是 priority，`0x426733` 是 x 偏移**。
`docs/33` §0 早期写的「x 偏移 0x42671B」是错的。

### 槽位顺序

```
slot 0 → x = -160, priority +3
slot 1 → x =    0, priority +1      ← 居中，priority 最小（最先画 = 最下层）
slot 2 → x = +160, priority +5
```

**priority 不按左右递增**（是 3/1/5 而不是 3/5/7）。
所以要按 priority 升序 push，顺序是 **slot1 → slot0 → slot2**。

---

## 四、三槽全 0 为什么是「清空」

`sub_4266F0` 的循环体（一次处理一个槽）：

```asm
00426761  mov eax, dword ptr [ebp+0xf09c]     ; 「当前缓冲槽」索引
00426767  xor eax, 1                          ; 取反 → 另一个缓冲槽
...
0042676F  mov eax, dword ptr [ebp+eax*4+0xf0f4]   ; 该槽里旧对象的句柄
00426776  test eax, eax
00426778  je 0x42679d                         ; 没有就不关
0042677A  mov ecx, dword ptr [ebp+0x24]       ; CGMan
0042677D  push eax
0042677E  call dword ptr [0x4d30d0]           ; ★ CloseGObj —— 无条件先关
00426792  mov dword ptr [ebp+eax*4+0xf0f4], 0 ; 句柄清零
0042679D  mov esi, dword ptr [esp+0x36c]      ; ★ esi = a2（三槽数组）
004267A4  mov eax, dword ptr [esi+ebx*4]      ; 读 a2[slot]
004267A7  test eax, eax
004267A9  je 0x426ad6                         ; 为 0 → 跳走，不重画
```

也就是说：

1. **旧对象先被无条件 `CloseGObj`**（`0x42677E`）
2. 然后读 `a2[slot]`：**为 0 就跳到 `0x426AD6`，不重画**

结果是：三槽全 0 → 三张旧立绘全部关闭、且没有新的 → **画面干净**。

如果是「沿用」，就不会先 `CloseGObj`。**这一步的存在排除了「沿用」解读。**

### 影响面

`\SceneChg` 全库 **1283/1306 次三槽全 0**。

- 按「清空」实现 → 换背景时人物消失
- 按「沿用」实现 → 换背景时人物保留

**这几乎是每一次换背景的行为。** 实现必须按「清空」。

---

## 五、另外两条顺手确认的

### `0x426AD6` 是什么

`a2[slot] == 0` 时的跳转目标。伪 C 里对应 `if (v7)` 的 else 路径，
结尾是 `*v29 = 0`（把「当前请求」记为 0）后 `++v4` 继续下一个槽。

### `esi = [esp+0x36c]` 是怎么来的

`__thiscall` 下 `this` 走 `ecx`，参数走栈。
`0x42679D` 读的 `[esp+0x36c]` 就是压栈进来的 `a2`。
它与 `0x42436E` 的 `push ecx`（`ecx = adv+548`）对应 —— **首尾吻合**。

---

## 六、这个案例的方法论价值

1. **伪 C 的注释不是证据**，`/*slots=*/NULL` 是二次加工
2. **一致性推理能先于工具发现问题**：「传 NULL 会崩，但它没崩」
3. **同一份文档可能自相矛盾**：`docs/33` L196 vs L339
4. **两条证据冲突时去找第三条**，不要选「看起来更合理」的

工具：`python tools\disasm.py <addr> -n <count> --raw`
读 `D:\ga\GA_chs.exe` 的 `.text`，capstone 32 位。
**伪 C 与机器码冲突时，一律以机器码为准。**
