//! 编号换算：19 种场景类型、6 个 dialog 变体、5 个标题按钮。

use super::*;

// ---- 场景类型：19 条 ----

/// 19 个变体一个不多一个不少，且编号↔枚举双向自洽。
#[test]
fn scene_kind_ids_round_trip() {
    assert_eq!(SCENE_KIND_TABLE.len(), 19);
    for (n, name, kind) in SCENE_KIND_TABLE {
        assert_eq!(kind.id(), n, "{name} 的编号应是 {n}");
        assert_eq!(SceneKind::from_id(n), Some(kind), "{n} 应解析成 {name}");
        assert_eq!(kind.entry_name(), name);
        assert_eq!(SceneKind::from_entry_name(name), Some(kind));
    }
    // 编号连续 1..=19，没有空洞也没有重复
    let mut ids: Vec<u32> = SCENE_KIND_TABLE.iter().map(|(n, _, _)| *n).collect();
    ids.sort_unstable();
    assert_eq!(ids, (1..=19).collect::<Vec<u32>>());
}

/// 几个关键编号必须落在原表的位置上（这几个是手抄错的常见点）。
#[test]
fn key_scene_kind_ids_match_the_table_at_4d43d8() {
    assert_eq!(SceneKind::Dialog.id(), 4);
    assert_eq!(SceneKind::Title.id(), 8);
    assert_eq!(SceneKind::New.id(), 11);
    assert_eq!(SceneKind::Load.id(), 12);
    assert_eq!(SceneKind::Save.id(), 13);
    assert_eq!(SceneKind::Config.id(), 14);
    assert_eq!(SceneKind::Appendix.id(), 15);
}

/// 未知编号返回 `None`，**不**兜底成 title。
///
/// 原版在 `ENTRY` 查不到时才兜底 8；这里是「拿到编号问它是什么」，
/// 静默变 title 会把数据错误伪装成正常启动。
#[test]
fn unknown_scene_id_is_none_not_title() {
    assert_eq!(SceneKind::from_id(0), None);
    assert_eq!(SceneKind::from_id(20), None);
    assert_eq!(SceneKind::from_id(u32::MAX), None);
    assert_eq!(SceneKind::from_entry_name("not_a_scene"), None);
    assert_eq!(SceneKind::from_entry_name(""), None);
}

/// `ENTRY` 名字大小写不敏感，且容忍两端空白（表里的值可能带）。
#[test]
fn entry_name_lookup_is_case_insensitive() {
    assert_eq!(SceneKind::from_entry_name("TITLE"), Some(SceneKind::Title));
    assert_eq!(
        SceneKind::from_entry_name("  title "),
        Some(SceneKind::Title)
    );
    // 前缀不能误命中（"title2" 不是 title）
    assert_eq!(SceneKind::from_entry_name("title2"), None);
    assert_eq!(SceneKind::from_entry_name("configx"), None);
}

// ---- dialog 变体：6 条 ----

/// 6 个变体的编号必须与 `0x4D4478` 那张表逐条一致。
#[test]
fn dialog_variant_ids_match_the_table_at_4d4478() {
    assert_eq!(DialogVariant::Exit.id(), 1);
    assert_eq!(DialogVariant::Load.id(), 2);
    assert_eq!(DialogVariant::Overwrite.id(), 3);
    assert_eq!(DialogVariant::GoTitle.id(), 4);
    assert_eq!(DialogVariant::GoNext.id(), 5);
    assert_eq!(DialogVariant::Save.id(), 6);
    for (key, variant, id) in DialogVariant::ALL {
        assert_eq!(variant.key(), key);
        assert_eq!(variant.id(), id);
        assert_eq!(DialogVariant::from_id(id), Some(variant));
    }
    // 未知编号不兜底
    assert_eq!(DialogVariant::from_id(0), None);
    assert_eq!(DialogVariant::from_id(7), None);
}

/// 6 个键名必须两两不同 —— 否则两条路由会读到同一个 `.rat`。
#[test]
fn dialog_variant_keys_are_distinct() {
    let mut keys: Vec<&str> = DialogVariant::ALL.iter().map(|(k, _, _)| *k).collect();
    keys.sort_unstable();
    let n = keys.len();
    keys.dedup();
    assert_eq!(keys.len(), n, "dialog.tbl 的 6 个键不能重名");
}

/// **`dialog.tbl` 的 `save`/`overwrite` 与任务描述相反**（见模块报告）。
///
/// 表里 `save` = `pdscr05.rat`、`overwrite` = `pdscr02.rat`。
/// 这条测试把表的事实钉住，免得有人照着任务描述把两者调换。
#[test]
fn dialog_keys_are_ordered_as_the_real_table_not_as_the_task_text() {
    assert_eq!(DialogVariant::Save.key(), "save");
    assert_eq!(DialogVariant::Overwrite.key(), "overwrite");
    // 编号上 overwrite(3) 在 save(6) 之前 —— 这两者在表里本来就不相邻
    assert!(DialogVariant::Overwrite.id() < DialogVariant::Save.id());
}

// ---- 按钮 → 场景 ----

/// 五个按钮的目标必须与 `sub_41AD20` 的 `switch` 分支一致。
#[test]
fn title_buttons_forward_to_the_scenes_sub_41ad20_writes() {
    assert_eq!(title_button_target(1).map(|r| r.kind), Some(SceneKind::New));
    assert_eq!(
        title_button_target(2).map(|r| r.kind),
        Some(SceneKind::Load)
    );
    assert_eq!(
        title_button_target(3).map(|r| r.kind),
        Some(SceneKind::Config)
    );
    assert_eq!(
        title_button_target(4).map(|r| r.kind),
        Some(SceneKind::Appendix)
    );
    assert_eq!(
        title_button_target(5).map(|r| r.kind),
        Some(SceneKind::Dialog)
    );
}

/// **按钮 5「退出」是弹确认框，不是退出程序。**
///
/// `sub_41AD20` 的 `case 5` 写 `类型 = 4`（dialog）、`请求[+12] = 1`；
/// `1` 经 `sub_41B290` → `"exit"` → `dialog.tbl:exit` → `pdscr00.rat`。
#[test]
fn button_five_is_the_exit_confirm_dialog_not_a_quit() {
    let t = title_button_target(5).expect("按钮 5 必须有目标");
    assert_eq!(t.kind, SceneKind::Dialog);
    assert_eq!(
        t.dialog,
        Some(DialogVariant::Exit),
        "按钮 5 必须落到 dialog 的 exit 变体（请求[+12] = 1）"
    );
    // 而且不是别的变体（防止有人把 Exit 和 GoTitle 弄混）
    assert_ne!(t.dialog, Some(DialogVariant::GoTitle));
}

/// 只有按钮 5 带 dialog 变体；其余四个都不带。
#[test]
fn only_button_five_carries_a_dialog_variant() {
    for id in 1..=5 {
        let r = title_button_target(id).expect("1..5 都要有目标");
        if id == 5 {
            assert!(r.dialog.is_some());
        } else {
            assert!(r.dialog.is_none(), "按钮 {id} 不该带 dialog 变体");
        }
    }
}

/// 越界 / 非法 `buttonID` 返回 `None`，不 panic、不兜底。
#[test]
fn unknown_button_has_no_target() {
    for id in [0i32, 6, 7, -1, i32::MIN, i32::MAX] {
        assert!(title_button_target(id).is_none(), "buttonID {id} 应无目标");
    }
}

/// `SAVELOAD`（`pfscr00.rat` / `pfscr10.rat`）按钮分发表逐条对照 `sub_415F70`：
/// `210..=220` LOAD 槽位、`222` 返回、`230..=240` SAVE 槽位、`242` 返回，空隙 `221/223..=229/241` 为 `None`。
#[test]
fn saveload_buttons_match_sub_415f70_dispatch_table() {
    assert!(is_saveload_scene("pfscr00.rat"));
    assert!(is_saveload_scene("PFSCR10.RAT"));
    assert!(!is_saveload_scene("ptscr00.rat"));

    for id in 210..=220 {
        let slot = (id - 210) as u8;
        assert_eq!(
            saveload_button_target(id),
            Some(SaveLoadAction::LoadSlot { slot })
        );
        assert_eq!(
            SaveLoadAction::save_filename(slot),
            format!("ga{:02}.sav", slot + 1)
        );
    }
    // 实测样本：218 (0xDA) = slot 8 = ga09.sav
    assert_eq!(
        saveload_button_target(218),
        Some(SaveLoadAction::LoadSlot { slot: 8 })
    );
    assert_eq!(SaveLoadAction::save_filename(8), "ga09.sav");

    for id in 230..=240 {
        let slot = (id - 230) as u8;
        assert_eq!(
            saveload_button_target(id),
            Some(SaveLoadAction::SaveSlot { slot })
        );
    }

    assert_eq!(saveload_button_target(222), Some(SaveLoadAction::Return));
    assert_eq!(saveload_button_target(242), Some(SaveLoadAction::Return));

    for unused in [1, 5, 95, 209, 221, 223, 229, 241, 243] {
        assert_eq!(
            saveload_button_target(unused),
            None,
            "buttonID {unused} 应走空返回"
        );
    }
}
