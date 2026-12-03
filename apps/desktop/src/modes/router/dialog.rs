//! `dialog` 场景的 6 个变体（`0x4D4478` 那张表）。
//!
//! 同一个 dialog 场景显示哪张确认图，由请求里的一个编号决定，就是这 6 条之一。

/// `dialog` 场景的 6 个变体（`0x4D4478` 那张表）。
///
/// # 这张表到底是干什么的
///
/// 它**不是**「退出语义」，也不是另一套场景类型。链条是（`docs/29` §2.1 结论）：
///
/// ```text
/// dialog 场景构造 sub_40DA30
///   → sub_41B290(*(请求+12))   拿到一个名字（exit/load/save/go_title/…）
///   → 拿这个名字当 dialog.tbl 的键 → 取到 .rat 文件名 → 加载
/// ```
///
/// 也就是说：**同一个 dialog 场景，显示哪张确认图由请求里的一个数决定**。
/// 编号来自 `sub_41AD20` 的写出（见 [`TITLE_BUTTON_FORWARD`](super::request::TITLE_BUTTON_FORWARD)）。
///
/// # 编号必须手写
///
/// 没有用 `#[repr(u32)]` + `as u32`：那样编号就隐式绑到声明顺序上，
/// 将来有人调整变体顺序会静默改掉协议。这里用显式 `match` 写死。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum DialogVariant {
    /// 1 `exit` —— 退出确认
    Exit,
    /// 2 `load` —— 读档
    Load,
    /// 3 `overwrite` —— 覆盖确认
    Overwrite,
    /// 4 `go_title` —— 回标题确认
    GoTitle,
    /// 5 `go_next` —— 下一章确认
    GoNext,
    /// 6 `save` —— 存档
    Save,
}

impl DialogVariant {
    /// `dialog.tbl` 里的 6 条，**顺序即原表顺序**。
    pub(crate) const ALL: [(&'static str, DialogVariant, u32); 6] = [
        ("exit", DialogVariant::Exit, 1),
        ("load", DialogVariant::Load, 2),
        ("overwrite", DialogVariant::Overwrite, 3),
        ("go_title", DialogVariant::GoTitle, 4),
        ("go_next", DialogVariant::GoNext, 5),
        ("save", DialogVariant::Save, 6),
    ];

    /// 编号 → 变体。未知编号返回 `None`。
    pub(crate) fn from_id(id: u32) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(_, _, n)| *n == id)
            .map(|(_, v, _)| *v)
    }

    /// 变体 → 编号。
    pub(crate) fn id(self) -> u32 {
        Self::ALL
            .iter()
            .find(|(_, v, _)| *v == self)
            .map(|(_, _, n)| *n)
            .expect("DialogVariant::ALL 必须覆盖全部 6 个变体")
    }

    /// `dialog.tbl` 里 `[DIALOG]` 段的键名。
    pub(crate) fn key(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(_, v, _)| *v == self)
            .map(|(k, _, _)| *k)
            .expect("DialogVariant::ALL 必须覆盖全部 6 个变体")
    }
}
