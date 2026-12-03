# 勘误：`--ui` 全显示不是 bug

> 针对提交 `ce7d5b1` 的 commit message 里那句：
> 「已知问题（未修，记在案）：BS_WIN 与 TELOP_WIN 是 6400 优先级的全屏模态窗，
> `--ui` 模式下把它们也画了，会盖住其余 8 个窗口。这是 D2 缺口的一部分。」

**这句话是错的。我误报了。**

---

## 实际情况

`--ui` 模式的**设计目的**就是"把 10 个窗口全部画出来"，用于验证布局。
它的模块文档写得很清楚（`apps/desktop/src/modes/ui.rs` 开头）：

```text
//! 默认全可见（便于验证布局），按 docs/16 §2 的固定层次排；
//! `--hide` 里的键会被临时藏起来，便于单独看某个窗。
```

全屏模态窗盖住别的窗口，是**这个验证模式的必然结果**，不是缺陷。
要看特定窗口已经有 `--hide`：

```powershell
cargo run --offline -p desktop -- --ui --hide BS_WIN
cargo run --offline -p desktop -- --ui --hide BS_WIN --hide TELOP_WIN
```

## 真正的模式过滤在哪

`--adv` 模式才做"按模式显示对应窗口"，用 `GameMode::shows()`：

```powershell
cargo run --offline -p desktop -- --adv --mode story
#   模式: story（3 个常驻窗口）
#   常驻窗口: TALK_WIN / FACE_WIN / PLACE_WIN
```

实测确认：`--adv --mode story` **只显示 3 个**，没有 `BS_WIN` / `TELOP_WIN`。
代码在 `apps/desktop/src/modes/adv.rs:149` 的 `if !mode.shows(&w.key)` 分支。

## 为什么我会误报

我跑了一次 `--ui` 看到终端打印"当前可见 10 个"，就推断"模态窗会盖住别的窗口，
这是个问题"。**没有先读这个模式的文档注释。**

这违反了工作纪律里的一条：**先读懂现有代码的意图，再判断它是不是错的。**
一个"看起来不对"的现象，很可能是有意的设计。

## 教训

判断"这是不是 bug"之前，先看：
1. 这个模式的文档注释（`//!` 开头那几行）
2. 有没有对应的开关参数（`--hide` 就是）
3. 它的设计目的是什么（`--ui` 是验证模式，不是游玩模式）

---

## D2 缺口的真实范围

D2（模式→窗口显示表）的问题**不包括** `--ui`。它指的是：

`adv_text::ambient_windows()` 里那张表（`Story` = 3 个、`ShipWalk` = 5 个）
是根据负责人描述 + 资源观察**推测**的，不是从原版代码读出来的。

这才是需要逆向的。`--ui` 的全显示是工具行为，跟游戏逻辑无关。
