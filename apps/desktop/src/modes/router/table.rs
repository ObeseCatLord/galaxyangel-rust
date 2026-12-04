//! 查表：真正打开 `.tbl`、逐层取值，最后返回一条 `.rat` 的完整路径。
//!
//! 三层链：`ga_base.tbl` 找子表 → 打开子表 → 用 (段, 键) 取值。
//! 这里也是唯一读 `Assets` 的地方，上面几个文件都是纯数据与纯逻辑。

use crate::assets_source::Assets;
use crate::resource_index::{AssetPath, ResourceIndex};

use super::error::RouteError;
use super::kind::SceneKind;
use super::request::{title_button_target, SceneRequest};
use super::rule::{rule_for, RouteRule, TableRef, TemplateArg};

/// 读一张 `.tbl` 并解析成 [`ResourceIndex`]。
///
/// `entry` 是容器内条目名（`title.tbl` / `ga_base.tbl` …）。
fn read_index(assets: &Assets, entry: &str) -> Result<ResourceIndex, RouteError> {
    let bytes = assets
        .read_path(entry)
        .map_err(|e| RouteError::Assets(format!("读不到 {entry}：{e}")))?;
    ResourceIndex::parse(&bytes).map_err(|e| RouteError::Assets(format!("{entry} 解析失败：{e}")))
}

/// 读 `ga_base.tbl` 的 `BASE:ENTRY`，得到**启动时该进哪个场景**。
///
/// 这是原版启动路径的第一跳（`docs/29` §2.2）：
///
/// ```text
/// 0x4054F3  GetStrFromKey(BASE, "ENTRY")   → "title"
/// 0x41B240  查 0x4D43D8 那张表            → 8
///           （查不到 → 默认 8 = title）
/// ```
///
/// 本函数把这两步合成一步：拿字符串直接换成 [`SceneKind`]。
///
/// # 查不到时兜底成 `Title`
///
/// 这个兜底是**原版行为**（`0x40550E` 的 `else *v29 = 8`），与本模块
/// 别处「不认识就报错」的取向不同 —— 区别在于：启动路径**必须有**一个
/// 能进的场景，否则游戏起不来；而 `from_id` 是「已经拿到编号再问它是什么」，
/// 那里编号不认识就说明数据坏了，静默变 title 会把问题藏起来。
pub(crate) fn startup_scene(base: &ResourceIndex) -> SceneKind {
    const DEFAULT_ENTRY: SceneKind = SceneKind::Title;
    let Some(raw) = base.get("BASE", "ENTRY") else {
        return DEFAULT_ENTRY;
    };
    SceneKind::from_entry_name(raw).unwrap_or(DEFAULT_ENTRY)
}

/// 打开 `ga_base.tbl`。
///
/// 每张子表都要先过它（`TEX32`/`PARAM` 段指到 `title.tbl` 等），
/// 所以 `resolve` 里只读一次、传下去。
pub(crate) fn open_base(assets: &Assets) -> Result<ResourceIndex, RouteError> {
    read_index(assets, "ga_base.tbl")
}

/// 在 `ga_base.tbl` 里找子表的条目名。
///
/// 返回**容器内条目名**（`title.tbl`），不是完整路径 —— 调用方用
/// [`Assets::read_path`] 就够（它按名字哈希在所有容器里找，
/// 而 `ga_base.tbl` 自己就在 `gadat000.pak` 里）。
fn sub_table_entry(base: &ResourceIndex, table: TableRef) -> Result<String, RouteError> {
    let path =
        base.get_path(table.base_section, table.base_key)
            .ok_or(RouteError::MissingTable {
                base_section: table.base_section,
                base_key: table.base_key,
            })?;
    path.entry()
        .map(str::to_owned)
        .ok_or(RouteError::MissingTable {
            base_section: table.base_section,
            base_key: table.base_key,
        })
}

/// 按一条规则取值，返回 `.rat` 的完整 [`AssetPath`]。
///
/// `chapter` 只对 [`TemplateArg::Chapter`] 的规则有意义；
/// 其它规则传什么都行（会被忽略）。
///
/// # 为什么模板参数不在这里兜底成 1
///
/// 原版 `Eyecatch` 的缺省编号确实是 1（`docs/35` §5 的反编译推演），
/// 但那是**场景请求里的默认值**，不是「查不到就当 1」。
/// 在这里兜底会把「调用方忘了给章节号」变成一个看起来正常的
/// `pescr01.rat`，而真实请求可能是第 7 章的过场。所以缺参数就报错。
pub(crate) fn resolve_with_base(
    assets: &Assets,
    base: &ResourceIndex,
    request: SceneRequest,
    chapter: Option<i64>,
) -> Result<AssetPath, RouteError> {
    let rule = rule_for(request).ok_or(RouteError::NoRule(request.kind))?;
    // dialog 没有变体时 rule_for 已经返回 None，这条只是防御
    if request.kind == SceneKind::Dialog && request.dialog.is_none() {
        return Err(RouteError::MissingDialogVariant);
    }

    // 第 2 层：子表在哪
    let (index, table_name) = match rule.table {
        Some(table) => {
            let entry = sub_table_entry(base, table)?;
            let idx = read_index(assets, &entry)?;
            (idx, entry)
        }
        None => (read_index(assets, "ga_base.tbl")?, "ga_base.tbl".to_owned()),
    };

    // 第 3 层：段/键 → 路径
    //
    // # 两级间址（`second_level`）
    //
    // 有一类表的值不是资源路径，而是**指向同一张表里另一个段的编号**。
    // `Album.tbl` 就是这样（`docs/85` §7.1）：
    //
    // ```text
    // ALBUM:ENTRY        → "999"        ← 具名键的值是【编号】
    // ALBUM 段 id=999    → "SELECT"     ← ordinal 条目的值是【段名】
    // SELECT:BASE        → pxscr02.rat  ← 这一跳才是资源
    // ```
    //
    // 所以第二跳要做两件事：按编号取 ordinal 值（得到段名）、
    // 再拿那个段名当段去读 `second_level.key`。
    if let Some(second) = rule.second_level {
        // 第一跳：具名键 → 编号字符串
        let raw = index
            .get(rule.section, rule.key)
            .ok_or_else(|| RouteError::MissingKey {
                table: table_name.clone(),
                section: rule.section,
                key: rule.key,
            })?;

        let id: u32 = raw.trim().parse().map_err(|_| RouteError::TemplateMismatch {
            table: table_name.clone(),
            section: rule.section,
            key: rule.key,
        })?;

        // 第二跳 a：编号 → ordinal 条目的值（= 段名）
        let target_section =
            index
                .get_by_id(rule.section, id)
                .ok_or_else(|| RouteError::MissingKey {
                    table: table_name.clone(),
                    section: rule.section,
                    key: rule.key,
                })?;

        // 第二跳 b：那个段名 → `second_level.key` → 资源。
        //
        // # 前缀从**第一跳那一段**继承，不是从目标段
        //
        // `get_resolved(target_section, key)` 会去读 `target_section` 自己的
        // `PATH`/`Folder`/`FN_BASE`。但实测 `Album.tbl` 的 `SELECT` 段
        // **没有** `PATH` —— 前缀只写在 `ALBUM` 段里：
        //
        // ```text
        // ALBUM:PATH = "Dat\gadat032.pak+"   ← 前缀在这里（第一跳那一段）
        // SELECT:BASE = "pxscr02.rat"        ← 裸名字，没有容器前缀
        // ```
        //
        // 所以必须用 `rule.section`（`ALBUM`）的前缀去解析 `SELECT` 段的值，
        // 否则得到的是不带容器的 `pxscr02.rat`，查存在性会找不到
        // （实测就是这个现象：`--debug router appendix` 报「容器里没有」）。
        let raw = index
            .get(target_section, second.key)
            .ok_or_else(|| RouteError::MissingKey {
                table: table_name.clone(),
                section: rule.section,
                key: rule.key,
            })?;
        let prefix = index.section_prefix(rule.section);
        return Ok(AssetPath::resolve(raw, prefix.as_ref()));
    }

    let mismatch = || RouteError::TemplateMismatch {
        table: table_name.clone(),
        section: rule.section,
        key: rule.key,
    };
    match rule.template {
        TemplateArg::None => {
            index
                .get_resolved(rule.section, rule.key)
                .ok_or(RouteError::MissingKey {
                    table: table_name,
                    section: rule.section,
                    key: rule.key,
                })
        }
        TemplateArg::Chapter => {
            let n = chapter.ok_or_else(mismatch)?;
            let template = index
                .get_template(rule.section, rule.key)
                .ok_or_else(mismatch)?;
            template.render(&[n]).ok_or_else(mismatch)
        }
    }
}

/// 走完整条链：打开资源 → `ga_base.tbl` → 规则 → 子表 → `.rat` 路径。
///
/// 这是给调用方（[`crate::modes::title`] 与 `--route`）用的便捷入口。
/// 这一步会自己开一次 [`Assets`]；要连查多条路由时先用 [`open_base`]，
/// 再走 [`resolve_with_base`]，免得反复解包。
pub(crate) fn resolve(
    request: SceneRequest,
    chapter: Option<i64>,
) -> Result<AssetPath, RouteError> {
    let assets = Assets::open_default().map_err(RouteError::Assets)?;
    let base = open_base(&assets)?;
    resolve_with_base(&assets, &base, request, chapter)
}

/// 一条路由的**完整答案**：规则 + 解析出的路径 + 该路径在容器里是否真的存在。
///
/// # 为什么要带上「存在性」，而不是只给路径
///
/// `resolve` 只能回答「按表查出来应该是哪个文件」，它**不验证文件真的在**。
/// 于是「规则写错了」和「规则写对了但资源缺失」在输出上完全一样 ——
/// 都只是打印一个路径字符串。
///
/// `docs/85` 的教训：`rule.rs` 里 `Load` 那条空缺被标成「证据不足」，
/// 而实际上 `SaveLoad.tbl:TEX32:LOAD` 一直是对的。如果当时有一个命令能
/// 同时打印「路径」和「文件在不在」，这个缺口会早几天被发现。
///
/// 所以本结构体存在的唯一理由就是：**让「规则对不对」可判定**。
#[derive(Debug)]
pub(crate) struct RouteProbe {
    /// 命中的规则（`None` = 该场景的路由尚未确定）。
    pub rule: Option<RouteRule>,
    /// 解析结果（可能是 [`RouteError`]）。
    pub path: Result<AssetPath, RouteError>,
}

impl RouteProbe {
    /// 路径在资源层里是否存在，以及（如果存在）解压后大小。
    ///
    /// 返回 `None` = 没有路径可查（路由未确定 / 解析失败）。
    ///
    /// # 为什么单独开一次 [`Assets`]
    ///
    /// 这是调试命令，一次进程只跑一遍，多开一次的代价（本轮已优化到 ~3ms）
    /// 换来的好处是 [`resolve`] 那条生产路径一行都不用改。
    #[allow(
        dead_code,
        reason = "只有 --debug router 用；生产路径不该为了诊断多开一次 Assets"
    )]
    pub fn existence(&self) -> Option<Existence> {
        let path = self.path.as_ref().ok()?;
        let assets = Assets::open_default().ok()?;
        Some(Existence::of(&assets, path))
    }
}

/// 一个 [`AssetPath`] 在资源层里的实际状态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Existence {
    /// 找到了：容器名 + 解压后字节数。
    Present {
        /// 所在容器（`gadat032.pak`）；磁盘直读时为 `None`。
        pak: Option<String>,
        /// 解压后大小。
        size: u64,
    },
    /// 表里写了，但容器里没有这个条目。
    Missing,
}

impl Existence {
    /// 查一个路径的状态。
    fn of(assets: &Assets, path: &AssetPath) -> Self {
        // `Assets` 按「表里那种原始字符串」查（它自己的 `read_path` 就是这么收的），
        // 所以这里把 `AssetPath` 拼回同一个形态，而不是按字段自己拼 ——
        // 免得两处拼接规则不一致，出现「路由查得到、读取却找不到」的假象。
        let (Some(pak), Some(entry)) = (path.pak(), path.entry()) else {
            // `PakRoot` / `Plain` 不是「一个具体资源」，
            // 查存在性没有意义（整卷当然在，「值」也可能是个数字）。
            return Self::Missing;
        };
        let key = asset_source::AssetKey::path(entry);
        match assets.size(&key) {
            Some(size) => Self::Present {
                pak: Some(pak.to_owned()),
                size,
            },
            None => Self::Missing,
        }
    }
}

/// 查一个场景请求的完整路由，**不**验证文件存在性。
///
/// 与 [`resolve`] 的区别只在于把 `rule` 也带回来 —— 诊断命令要打印
/// 「走的是哪条规则」，而 [`resolve`] 的调用方只关心最终路径。
#[allow(
    dead_code,
    reason = "只有 --debug router 用；生产路径走 resolve"
)]
pub(crate) fn probe(request: SceneRequest, chapter: Option<i64>) -> RouteProbe {
    let rule = rule_for(request);
    RouteProbe {
        rule,
        path: resolve(request, chapter),
    }
}

/// 读 `BASE:ENTRY`，返回启动场景（自己开一次 [`Assets`]）。
pub(crate) fn resolve_startup() -> Result<SceneKind, RouteError> {
    let assets = Assets::open_default().map_err(RouteError::Assets)?;
    let base = open_base(&assets)?;
    Ok(startup_scene(&base))
}

/// 标题菜单按钮 → 目标 `.rat` 的完整路径。
///
/// 把「按钮 → 场景请求 → 路由规则 → 表 → 路径」四步收成一步，
/// 供 `--route N` 与画面上的回车共用**同一条**代码路径。
pub(crate) fn title_button_rat(button_id: i32) -> Result<AssetPath, RouteError> {
    let request = title_button_target(button_id).ok_or(RouteError::Assets(format!(
        "标题菜单没有 buttonID {button_id}（实测只有 1..5）"
    )))?;
    resolve(request, None)
}
