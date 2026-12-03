//! 路由失败的原因，以及给人看的 `Display` 文案。
//!
//! 「路由未确定」(`NoRule`) 是**已知的空缺**，不是坏数据；
//! 「表里查不到」(`MissingKey` / `MissingTable`) 才是数据/代码不一致。

use super::kind::SceneKind;

/// 路由失败的原因。手写 enum + `Display`，与工程里其它错误类型一致。
#[derive(Debug)]
pub(crate) enum RouteError {
    /// 这条路由尚未确定（场景类型已知，但资源查找方式没有证据）
    NoRule(SceneKind),
    /// 引擎给的场景类型号不在那 19 条里
    UnknownSceneId(u32),
    /// 引擎给的 dialog 变体号不在那 6 条里
    UnknownDialogVariant(u32),
    /// `dialog` 请求没带变体
    MissingDialogVariant,
    /// 资源层报错（`Assets` 给的字符串）
    Assets(String),
    /// `ga_base.tbl` 里找不到子表路径
    MissingTable {
        /// `ga_base.tbl` 里的段
        base_section: &'static str,
        /// `ga_base.tbl` 里的键
        base_key: &'static str,
    },
    /// 子表里找不到那个 (段, 键)
    MissingKey {
        /// 表名（给人看的）
        table: String,
        /// 段名
        section: &'static str,
        /// 键名
        key: &'static str,
    },
    /// 值是模板但要填的参数没给（或有参数但值不是模板）
    TemplateMismatch {
        /// 表名
        table: String,
        /// 段名
        section: &'static str,
        /// 键名
        key: &'static str,
    },
}

impl std::fmt::Display for RouteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoRule(k) => write!(
                f,
                "场景 {}（{}）的 .rat 路由未确定 —— 它不走「一张按名字查的 .rat」",
                k.entry_name(),
                k.id()
            ),
            Self::MissingDialogVariant => {
                write!(
                    f,
                    "dialog 请求没带变体；6 个变体各自对应不同的确认框，不能猜"
                )
            }
            Self::UnknownSceneId(id) => {
                write!(f, "场景类型号 {id} 不在那 19 条里（0x4D43D8 那张表没有它）")
            }
            Self::UnknownDialogVariant(id) => write!(
                f,
                "dialog 变体号 {id} 不在那 6 条里（0x4D4478 那张表没有它）"
            ),
            Self::Assets(m) => f.write_str(m),
            Self::MissingTable {
                base_section,
                base_key,
            } => write!(
                f,
                "ga_base.tbl 的 [{base_section}] 段里没有 {base_key}，拿不到子表路径"
            ),
            Self::MissingKey {
                table,
                section,
                key,
            } => {
                write!(f, "{table} 的 [{section}] 段里没有 {key}")
            }
            Self::TemplateMismatch {
                table,
                section,
                key,
            } => write!(
                f,
                "{table} 的 [{section}]:{key} 与模板参数不匹配（值是模板却没给参数，或反之）"
            ),
        }
    }
}

impl std::error::Error for RouteError {}
