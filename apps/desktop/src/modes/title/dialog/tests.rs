//! `DIALOG` 子模块的单元测试。
//!
//! 三组：6 种类型 ↔ `pdscr00..05.rat` 映射、`110/111/112` 与非法按钮号、
//! `PendingDialog` 的确认/取消闭环。

use super::*;

// ---------------------------------------------------------------------------
// 6 种类型 ↔ .rat
// ---------------------------------------------------------------------------

/// `docs/97` §5.1 的六行，逐行钉住（`type` / 键名 / `.rat` 三列同时比对）。
///
/// 只断言 `.rat` 而不查 `type` 是不够的：`save` 的 `.rat` 是 `pdscr05` 而
/// `type` 是 `6`，两列**不是**同一个数（`NN = type - 1`），
/// 任何一列抄错都必须在测试里红。
#[test]
fn six_kinds_match_documented_table() {
    let expected = [
        (DialogKind::Exit, 1u32, "exit", "pdscr00.rat"),
        (DialogKind::Load, 2, "load", "pdscr01.rat"),
        (DialogKind::Overwrite, 3, "overwrite", "pdscr02.rat"),
        (DialogKind::GoTitle, 4, "go_title", "pdscr03.rat"),
        (DialogKind::GoNext, 5, "go_next", "pdscr04.rat"),
        (DialogKind::Save, 6, "save", "pdscr05.rat"),
    ];
    assert_eq!(expected.len(), DialogKind::ALL.len(), "必须正好 6 种");
    for (kind, type_id, key, rat) in expected {
        assert_eq!(kind.type_id(), type_id, "{kind:?} 的 type 号");
        assert_eq!(kind.table_key(), key, "{kind:?} 的 dialog.tbl 键名");
        assert_eq!(kind.rat_name(), rat, "{kind:?} 的 .rat");
        // 三列的反向查询必须都指回同一行
        assert_eq!(DialogKind::from_type_id(type_id), Some(kind));
        assert_eq!(DialogKind::from_rat_name(rat), Some(kind));
        assert_eq!(
            DialogKind::ALL[type_id as usize - 1],
            kind,
            "ALL 顺序即表顺序"
        );
    }
}

/// 六条映射是**双射**：不存在两个类型共用一个 `type` 号或一个 `.rat`。
#[test]
fn kind_mapping_is_a_bijection() {
    for a in DialogKind::ALL {
        for b in DialogKind::ALL {
            if a == b {
                continue;
            }
            assert_ne!(a.type_id(), b.type_id(), "{a:?} 与 {b:?} 的 type 撞了");
            assert_ne!(a.rat_name(), b.rat_name(), "{a:?} 与 {b:?} 的 .rat 撞了");
            assert_ne!(a.table_key(), b.table_key(), "{a:?} 与 {b:?} 的键名撞了");
        }
    }
}

/// `NN = type - 1` —— 这条恒等式被单独钉住，因为 `save` 那条最容易写成 `pdscr06`。
#[test]
fn rat_number_is_type_minus_one() {
    for kind in DialogKind::ALL {
        let expected = format!("pdscr{:02}.rat", kind.type_id() - 1);
        assert_eq!(kind.rat_name(), expected, "{kind:?} 的 NN 必须 = type - 1");
    }
}

/// 未知 `type` 号一律 `None`（不兜底成 `Exit`：那会让表读错时一点「是」就退出游戏）。
#[test]
fn unknown_type_ids_are_none() {
    for id in [0u32, 7, 8, 100, u32::MAX] {
        assert_eq!(DialogKind::from_type_id(id), None, "type {id} 不该有类型");
    }
    // 边界：`0` 是旧的 0 起编号的第 1 项，真实表里没有它 —— 必须认不出。
    assert_eq!(
        DialogKind::from_type_id(0),
        None,
        "type 0 不存在（真编号是 1..=6）"
    );
}

/// `.rat` 名的三种形态都要认（裸名 / 大写 / `FN_BASE` 拼好的成员路径）。
#[test]
fn from_rat_name_accepts_three_shapes() {
    for kind in DialogKind::ALL {
        let rat = kind.rat_name();
        let upper = rat.to_ascii_uppercase();
        let member = format!(r"dat\gadat032.pak+{rat}");
        let member_upper = format!("dat\\gadat032.pak+{upper}");
        for name in [rat.to_owned(), upper.clone(), member, member_upper] {
            assert_eq!(
                DialogKind::from_rat_name(&name),
                Some(kind),
                "{name:?} 应当认出 {kind:?}"
            );
        }
    }
}

/// 认不出的名字一律 `None`，包括「差一个数字」「换成别的界面」和空串。
#[test]
fn from_rat_name_rejects_non_dialog_names() {
    for name in [
        "",
        "pdscr06.rat", // 不存在：只有 00..05
        "pdscr00.t32", // 扩展名不对
        "ptscr00.rat", // 标题菜单
        "poscr01.rat", // CONFIG
        "pfscr00.rat", // SAVELOAD
        "pdsc00.rat",  // 少一个字母
        "pdscr00",     // 没有扩展名
    ] {
        assert_eq!(DialogKind::from_rat_name(name), None, "{name:?} 不该命中");
    }
}

/// `rat_leaf` 只做字符串切分：`+` 与路径分隔符都切掉，其它字符原样保留。
#[test]
fn rat_leaf_splits_member_paths() {
    assert_eq!(rat_leaf("pdscr00.rat"), "pdscr00.rat");
    assert_eq!(rat_leaf(r"dat\gadat032.pak+pdscr00.rat"), "pdscr00.rat");
    assert_eq!(rat_leaf("dat/gadat032.pak+pdscr00.rat"), "pdscr00.rat");
    assert_eq!(rat_leaf(r"pdscr00.rat"), "pdscr00.rat");
    // 没有 '+' 但有目录分隔符
    assert_eq!(rat_leaf(r"dat\pdscr03.rat"), "pdscr03.rat");
    // 空串不 panic
    assert_eq!(rat_leaf(""), "");
}

// ---------------------------------------------------------------------------
// 按钮 ID（0x0040DDD0）
// ---------------------------------------------------------------------------

/// `110 / 112` → 确认，`111` → 取消（`docs/97` §5.1 的机器码逐条对照）。
#[test]
fn documented_buttons_decide_as_encoded() {
    assert_eq!(
        decide_button(110),
        Some(DialogDecision::Confirmed),
        "0x6E = 是"
    );
    assert_eq!(
        decide_button(111),
        Some(DialogDecision::Cancelled),
        "0x6F = 否"
    );
    assert_eq!(
        decide_button(112),
        Some(DialogDecision::Confirmed),
        "0x70 = 备用确认，与 110 同分支"
    );
    // 常量与 0x0040DDD0 的 sub 0x6E 一致
    assert_eq!(CONFIRM_BUTTONS, [110, 112]);
    assert_eq!(CANCEL_BUTTON, 111);
}

/// 邻号与别的界面的按钮号都不该被当成这个弹窗的按钮。
#[test]
fn neighbouring_and_foreign_buttons_are_ignored() {
    for id in [
        0,
        1,
        42,
        43,
        109,
        113,
        114,
        210,
        222,
        230,
        242,
        -1,
        i32::MIN,
        i32::MAX,
    ] {
        assert_eq!(decide_button(id), None, "按钮 {id} 不属于确认弹窗");
    }
}

// ---------------------------------------------------------------------------
// PendingDialog 闭环
// ---------------------------------------------------------------------------

/// 六种弹窗 × 三个按钮的完整闭环。
#[test]
fn resolve_closes_the_loop_for_every_kind() {
    let actions = [
        (DialogKind::Exit, DialogAction::ExitGame),
        (DialogKind::Load, DialogAction::LoadSlot { slot: 3 }),
        (
            DialogKind::Overwrite,
            DialogAction::SaveSlot {
                slot: 5,
                overwrite: true,
            },
        ),
        (DialogKind::GoTitle, DialogAction::ReturnToTitle),
        (DialogKind::GoNext, DialogAction::GoNext),
        (
            DialogKind::Save,
            DialogAction::SaveSlot {
                slot: 7,
                overwrite: false,
            },
        ),
    ];
    assert_eq!(actions.len(), DialogKind::ALL.len(), "六种都要覆盖");
    for (kind, action) in actions {
        let pending = PendingDialog::new(kind, action, "poscr01.rat");

        // 110 / 112 → 确认，动作原样交回
        for button in CONFIRM_BUTTONS {
            let r = pending.resolve(button).expect("110/112 必须有结论");
            assert_eq!(r.decision(), DialogDecision::Confirmed);
            assert_eq!(r.confirmed_action(), Some(action), "{kind:?} 的动作不能丢");
            assert_eq!(r.cancelled_scene(), None);
        }

        // 111 → 取消，回原场景
        let r = pending.resolve(CANCEL_BUTTON).expect("111 必须有结论");
        assert_eq!(r.decision(), DialogDecision::Cancelled);
        assert_eq!(r.confirmed_action(), None);
        assert_eq!(r.cancelled_scene(), Some("poscr01.rat"));
        assert_eq!(
            r,
            DialogResolution::Cancelled {
                return_scene: "poscr01.rat".to_owned()
            }
        );

        // 非法按钮 → None（消息没人处理，不是「当成取消」）
        assert_eq!(pending.resolve(999), None);
    }
}

/// `PendingDialog::resolve` 与 `decide_button` 是同一份判据（不是两处各写一遍）。
#[test]
fn resolve_delegates_to_decide_button() {
    let pending = PendingDialog::new(DialogKind::Exit, DialogAction::ExitGame, "ptscr00.rat");
    for id in -5..300 {
        let expected = decide_button(id).map(|d| d == DialogDecision::Confirmed);
        assert_eq!(
            pending.resolve(id).is_some(),
            expected.is_some(),
            "按钮 {id} 的两条路径结论必须一致"
        );
    }
}

/// 确认的动作是**结构相等**的：槽号不同的两个 `PendingDialog` 不会互相顶替。
#[test]
fn actions_compare_by_slot_not_by_kind() {
    let a = PendingDialog::new(
        DialogKind::Load,
        DialogAction::LoadSlot { slot: 1 },
        "pfscr00.rat",
    );
    let b = PendingDialog::new(
        DialogKind::Load,
        DialogAction::LoadSlot { slot: 2 },
        "pfscr00.rat",
    );
    assert_ne!(a, b, "槽号不同就是不同的待确认请求");
    assert_ne!(
        a.resolve(110).unwrap().confirmed_action(),
        b.resolve(110).unwrap().confirmed_action()
    );
}

/// `return_scene` 是原样搬运（含中文/路径都不做加工）。
#[test]
fn return_scene_is_passed_through_verbatim() {
    let odd = r"dat\gadat032.pak+poscr01.rat";
    let pending = PendingDialog::new(DialogKind::GoTitle, DialogAction::ReturnToTitle, odd);
    assert_eq!(pending.return_scene, odd);
    assert_eq!(pending.resolve(111).unwrap().cancelled_scene(), Some(odd));
}

/// `DialogResolution::decision` 与两个取值函数互斥（不会同时给动作和场景）。
#[test]
fn resolution_accessors_are_mutually_exclusive() {
    let confirmed = DialogResolution::Confirmed(DialogAction::GoNext);
    assert!(confirmed.confirmed_action().is_some());
    assert!(confirmed.cancelled_scene().is_none());

    let cancelled = DialogResolution::Cancelled {
        return_scene: "ptscr00.rat".to_owned(),
    };
    assert!(cancelled.confirmed_action().is_none());
    assert!(cancelled.cancelled_scene().is_some());
}
