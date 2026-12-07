//! ADV 100 行环形历史缓冲（Backlog）。
//!
//! 逐项对应 `GA_chs_window.exe` 反汇编（`GA_chs_window.c`）：
//!
//! | 原版地址 / 偏移 | 行为 | 本模块 |
//! |---|---|---|
//! | `this+9900` (`wrapped`), `this+9904` (`write`), `this+9908` (`read`) | 100 槽环形状态 | [`Backlog`] |
//! | `sub_424F40` (`:28533-28572`) | 推入对白行（`\c(0)` 前缀 + 尾随空行 + 满 100 回绕） | [`Backlog::push`] / [`Backlog::push_line`] |
//! | `sub_425BA0` (`0x425BA0`) | 打开 Backlog：判空 + 计算初始 `read` 游标 | [`Backlog::open`] |
//! | `sub_425970` (`0x425970`) | 向上翻行（PageUp）：到达最旧槽位停止 | [`Backlog::prev`] |
//! | `sub_425A70` (`0x425A70`) | 向下翻行（PageDown）：到达 `write` / `read+17` 边界停止 | [`Backlog::next`] |
//!
//! 注：本模块当前尚未接入 `modes/adv/mod.rs`，故部分方法先以 `#[allow(dead_code)]` 保留。

#![allow(dead_code, reason = "Backlog 已实现，将在后续步骤接入 modes/adv/mod.rs")]

/// 原版环形缓冲槽位数（`100 * 516 B` @ `this+9916`）。
pub(crate) const RING: usize = 100;

/// Backlog 画面一次最多显示的行数（`sub_425BA0` `v12 = 17`）。
pub(crate) const VISIBLE_LINES: usize = 17;

/// ADV 历史回顾 100 行环形缓冲。
#[derive(Debug, Clone)]
pub(crate) struct Backlog {
    slots: Vec<String>,
    wrapped: bool,
    write: usize,
    read: usize,
}

impl Default for Backlog {
    fn default() -> Self {
        Self::new()
    }
}

impl Backlog {
    pub(crate) const RING: usize = RING;

    /// 创建一个空的 100 槽环形缓冲。
    pub(crate) fn new() -> Self {
        Self {
            slots: vec![String::new(); Self::RING],
            wrapped: false,
            write: 0,
            read: 0,
        }
    }

    /// 缓冲是否为空（对应 `sub_425BA0`: `!wrapped && write == 0 && slots[0].is_empty()`）。
    pub(crate) fn is_empty(&self) -> bool {
        !self.wrapped && self.write == 0 && self.slots[0].is_empty()
    }

    /// 推入一整页对白行（`sub_424F40:28533-28572`）：
    /// 逐行加 `\c(0)` 前缀写入，并在末尾追加 1 个空行作为段落分隔。
    pub(crate) fn push(&mut self, lines: &[String]) {
        if lines.is_empty() {
            return;
        }
        for line in lines {
            self.push_line(line);
        }
        // 原版在整页推完后会额外写一个空槽分隔各页对白
        self.slots[self.write].clear();
        self.advance_write();
    }

    /// 推入单行文本（`sub_424F40`：`wsprintfA(slot, "\\c(0)%s", text)` + `write` 前进与回绕）。
    pub(crate) fn push_line(&mut self, text: &str) {
        self.slots[self.write] = if text.starts_with("\\c(") {
            text.to_owned()
        } else {
            format!("\\c(0){text}")
        };
        self.advance_write();
    }

    fn advance_write(&mut self) {
        self.write += 1;
        if self.write >= Self::RING {
            self.write = 0;
            self.wrapped = true;
        }
    }

    /// 打开 Backlog 并定位初始 `read` 游标（`sub_425BA0`）。
    ///
    /// 若缓冲为空则返回 `false`；否则计算起始阅读行并返回 `true`：
    /// - `wrapped == false` 且 `write < 18`：`read = 0`
    /// - `write >= 18`：`read = write - 18`
    /// - `wrapped == true` 且 `write < 18`：`read = (write + 82) % 100`
    ///   （统一等价于 `(write + RING - 18) % RING`）
    pub(crate) fn open(&mut self) -> bool {
        if self.is_empty() {
            return false;
        }
        self.read = if self.wrapped {
            (self.write + Self::RING - 18) % Self::RING
        } else {
            self.write.saturating_sub(18)
        };
        true
    }

    /// 向上翻一行（`sub_425970`，PageUp）。
    ///
    /// 移动成功返回 `true`；已在最旧边界（`0` 或 `(write + 1) % 100` / `write`）时保持不动并返回 `false`。
    pub(crate) fn prev(&mut self) -> bool {
        let old = self.read;
        let next = if old == 0 {
            if self.wrapped {
                Self::RING - 1
            } else {
                0
            }
        } else {
            old - 1
        };

        if self.wrapped && next == self.write {
            return false;
        }
        self.read = next;
        self.read != old
    }

    /// 向下翻一行（`sub_425A70`，PageDown）。
    ///
    /// 移动成功返回 `true`；到达 `write` 或 `read + 17` 底部边界时保持不动并返回 `false`。
    pub(crate) fn next(&mut self) -> bool {
        let old = self.read;
        let cand = (old + 1) % Self::RING;
        if cand == self.write {
            return false;
        }
        if self.wrapped {
            if self.write == (cand + VISIBLE_LINES) % Self::RING {
                return false;
            }
        } else if self.write <= cand + VISIBLE_LINES {
            return false;
        }
        self.read = cand;
        true
    }

    /// 从当前 `read` 游标起取最多 17 行，用于 Backlog 画面渲染。
    pub(crate) fn visible_lines(&self) -> Vec<String> {
        if self.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(VISIBLE_LINES);
        for offset in 0..VISIBLE_LINES {
            let idx = if self.wrapped {
                (self.read + offset) % Self::RING
            } else {
                let i = self.read + offset;
                if i >= Self::RING {
                    break;
                }
                i
            };
            if idx == self.write {
                break;
            }
            out.push(self.slots[idx].clone());
        }
        out
    }

    /// 当前读写游标与回绕标志（供测试与调试观测）。
    pub(crate) fn cursors(&self) -> (usize, usize, bool) {
        (self.write, self.read, self.wrapped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_backlog_open_returns_false() {
        let mut bl = Backlog::new();
        assert!(bl.is_empty());
        assert!(!bl.open());
        assert!(bl.visible_lines().is_empty());
    }

    #[test]
    fn push_100_lines_wraps_and_sets_wrapped() {
        let mut bl = Backlog::new();
        for i in 0..99 {
            bl.push_line(&format!("line {i}"));
        }
        assert_eq!(bl.cursors(), (99, 0, false));

        bl.push_line("line 99");
        assert_eq!(bl.cursors(), (0, 0, true));

        bl.push_line("line 100");
        assert_eq!(bl.cursors(), (1, 0, true));
        assert_eq!(bl.slots[0], "\\c(0)line 100");
    }

    #[test]
    fn open_cursor_math_matches_sub_425ba0() {
        // 未满 18 行且未回绕：read = 0
        let mut short = Backlog::new();
        for i in 0..5 {
            short.push_line(&format!("L{i}"));
        }
        assert!(short.open());
        assert_eq!(short.cursors(), (5, 0, false));
        assert_eq!(short.visible_lines().len(), 5);

        // write = 20 且未回绕：read = 20 - 18 = 2
        let mut bl = Backlog::new();
        for i in 0..20 {
            bl.push_line(&format!("L{i}"));
        }
        assert!(bl.open());
        assert_eq!(bl.cursors(), (20, 2, false));
        let vis = bl.visible_lines();
        assert_eq!(vis.len(), VISIBLE_LINES);
        assert_eq!(vis[0], "\\c(0)L2");
        assert_eq!(vis[16], "\\c(0)L18");

        // 已回绕且 write = 5：read = (5 + 82) % 100 = 87
        let mut wrapped = Backlog::new();
        for i in 0..105 {
            wrapped.push_line(&format!("W{i}"));
        }
        assert!(wrapped.open());
        assert_eq!(wrapped.cursors(), (5, 87, true));
        let vis_w = wrapped.visible_lines();
        assert_eq!(vis_w.len(), VISIBLE_LINES);
        assert_eq!(vis_w[0], "\\c(0)W87");
        assert_eq!(vis_w[16], "\\c(0)W103");
    }

    #[test]
    fn prev_at_head_is_noop() {
        // 未回绕：头部在 0
        let mut bl = Backlog::new();
        for i in 0..25 {
            bl.push_line(&format!("L{i}"));
        }
        assert!(bl.open());
        assert_eq!(bl.cursors().1, 7);
        while bl.prev() {}
        assert_eq!(bl.cursors().1, 0);
        assert!(!bl.prev(), "未回绕到达 0 后 prev 应为 no-op");
        assert_eq!(bl.cursors().1, 0);

        // 已回绕：头部在 (write + 1) % 100
        let mut wrapped = Backlog::new();
        for i in 0..105 {
            wrapped.push_line(&format!("W{i}"));
        }
        assert!(wrapped.open());
        while wrapped.prev() {}
        assert_eq!(wrapped.cursors().1, 6, "最旧槽位应停在 (write + 1) % 100");
        assert!(!wrapped.prev(), "已回绕到达 write+1 后 prev 应为 no-op");
        assert_eq!(wrapped.cursors().1, 6);
    }

    #[test]
    fn next_at_tail_is_noop() {
        // 未回绕：open() 后即在尾部（write - 18），next 应为 no-op
        let mut bl = Backlog::new();
        for i in 0..25 {
            bl.push_line(&format!("L{i}"));
        }
        assert!(bl.open());
        let tail = bl.cursors().1;
        assert!(!bl.next(), "刚打开即在尾部，next 应返回 false");
        assert_eq!(bl.cursors().1, tail);

        // 先 prev 再 next，应能回到 tail 然后停止
        assert!(bl.prev());
        assert_eq!(bl.cursors().1, tail - 1);
        assert!(bl.next());
        assert_eq!(bl.cursors().1, tail);
        assert!(!bl.next());

        // 已回绕：同样在尾部停止
        let mut wrapped = Backlog::new();
        for i in 0..105 {
            wrapped.push_line(&format!("W{i}"));
        }
        assert!(wrapped.open());
        let w_tail = wrapped.cursors().1;
        assert!(!wrapped.next(), "回绕状态下刚打开即在尾部，next 应返回 false");
        assert!(wrapped.prev());
        assert!(wrapped.next());
        assert_eq!(wrapped.cursors().1, w_tail);
        assert!(!wrapped.next());
    }

    #[test]
    fn push_page_appends_trailing_separator_and_c0_prefix() {
        let mut bl = Backlog::new();
        bl.push(&["第一句".to_owned(), "\\c(3)第二句".to_owned()]);
        assert_eq!(bl.cursors(), (3, 0, false));
        assert!(bl.open());
        assert_eq!(
            bl.visible_lines(),
            vec!["\\c(0)第一句", "\\c(3)第二句", ""]
        );
    }
}
