//! 执行统计。
//!
//! 存在的理由：这个项目的核心诚实指标是「有多少东西是**认出来的**、
//! 有多少是**记账不猜**的」。VM 每执行一步都把计数写到这里，
//! 上层与测试据此核对 `docs/08` 的结论。
//!
//! 全部字段都是**累计值**（从建 VM 起），不会自动清零；
//! 需要分段统计时用 [`crate::Vm::stats_mut`] 手工 `reset()`。

use std::collections::BTreeMap;

/// 累计执行统计。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VmStats {
    /// 执行过的指令总数（含标签、条件跳转等所有 `Instr`）。
    pub instr: usize,
    /// 赋值语句。
    pub assigns: usize,
    /// 其中复合赋值（`+=` `-=` `*=` `/=`）。
    pub compound_assigns: usize,
    /// 条件块求值次数（= `JumpIfFalse` 执行次数）。
    pub conds: usize,
    /// 其中条件为假（整块被跳过）的次数。
    pub conds_false: usize,
    /// `>` 跳转次数。
    pub gotos: usize,
    /// `<` 调用次数。
    pub calls: usize,
    /// 裸 `/` 返回次数。
    pub returns: usize,
    /// 其中**栈空**的返回（= 场景结束）次数。
    pub returns_empty_stack: usize,
    /// 对白块数。
    pub dialogues: usize,
    /// 对白正文总行数。
    pub dialogue_lines: usize,
    /// 按**块头类型码**分的对白块数（`@` 与 `(` 之间的原文）。
    ///
    /// 实测全库只有三种形态（`docs/73`）：
    /// `"1"`（普通台词 17717）/ `"0"`（旁白 29）/ `"ss"`（选项，走 `ChoiceBlock`
    /// 不经 `Dialogue`，故这里通常为 0）。
    ///
    /// # 为什么单独计数
    ///
    /// `Action::Dialogue` 之前把块类型码丢掉了，渲染层一律按普通台词排版。
    /// 有了这张表，任何一次全库跑都能**直接看出** `"0"` 出现了多少次 ——
    /// 如果它是 0 而全库有 29 次 `@0`，说明解析链路断了；
    /// 如果它是 29，说明我们**看见了**这些块，只是渲染层还没区别对待。
    ///
    /// 这个区分很重要：前者是 bug，后者是已知缺口。
    pub dialogue_by_kind: BTreeMap<String, usize>,
    /// 选项块数。
    pub choices: usize,
    /// 选项文本总条数。
    pub choice_options: usize,
    /// 装载时被跳过的重名场景数。
    pub duplicate_scenes: usize,
    /// 装载时被跳过的重名标签数。
    pub duplicate_labels: usize,
    /// `\` 指令总数。
    pub commands: usize,
    /// 各指令出现次数（规范化为大写）。
    pub command_names: BTreeMap<String, usize>,
    /// `Action::Other` 次数（已知指令，但无专用动作）。
    pub others: usize,
    /// `Action::Unknown` 次数。
    pub unknowns: usize,
    /// 表达式落 `Expr::Raw` 的次数（求值时遇到）。
    pub raw_exprs: usize,
    /// 跨文件跳转（交出控制权）次数。
    pub scene_changes: usize,
    /// 场景/程序自然走到末尾的次数。
    pub program_end: usize,
    /// 由 `}/` 或栈空 `/` 推进到**同一脚本的下一个场景**的次数
    /// （引擎 `sub_41EF20` 的「读到下一行以 `ID` 开头」）。
    pub scene_advances: usize,
    /// 跳转目标解析失败次数（会让 `step` 报错）。
    pub unresolved_targets: usize,
    /// `step` 报错次数。
    pub errors: usize,
    /// 最后一个错误信息。
    pub last_error: Option<String>,
}

impl VmStats {
    /// 清零（保留分配）。
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// 合并另一份统计。
    pub fn merge(&mut self, other: &Self) {
        self.instr += other.instr;
        self.assigns += other.assigns;
        self.compound_assigns += other.compound_assigns;
        self.conds += other.conds;
        self.conds_false += other.conds_false;
        self.gotos += other.gotos;
        self.calls += other.calls;
        self.returns += other.returns;
        self.returns_empty_stack += other.returns_empty_stack;
        self.dialogues += other.dialogues;
        self.dialogue_lines += other.dialogue_lines;
        for (k, v) in &other.dialogue_by_kind {
            *self.dialogue_by_kind.entry(k.clone()).or_default() += v;
        }
        self.choices += other.choices;
        self.choice_options += other.choice_options;
        self.duplicate_scenes += other.duplicate_scenes;
        self.duplicate_labels += other.duplicate_labels;
        self.commands += other.commands;
        for (k, v) in &other.command_names {
            *self.command_names.entry(k.clone()).or_default() += v;
        }
        self.others += other.others;
        self.unknowns += other.unknowns;
        self.raw_exprs += other.raw_exprs;
        self.scene_changes += other.scene_changes;
        self.program_end += other.program_end;
        self.scene_advances += other.scene_advances;
        self.unresolved_targets += other.unresolved_targets;
        self.errors += other.errors;
        if other.last_error.is_some() {
            self.last_error = other.last_error.clone();
        }
    }

    /// 这份统计是否「干净」：没有 Unknown、没有错误、没有解析不到的跳转。
    ///
    /// 给上层做自检用：真实数据跑一遍后应当为 `true`（除 Unknown 那 32 处）。
    pub const fn is_clean(&self) -> bool {
        self.unknowns == 0 && self.errors == 0 && self.unresolved_targets == 0
    }

    /// 人读报告。
    pub fn report(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("执行指令 {}\n", self.instr));
        s.push_str(&format!(
            "  赋值 {}（复合 {}）/ 条件 {}（假 {}）\n",
            self.assigns, self.compound_assigns, self.conds, self.conds_false
        ));
        s.push_str(&format!(
            "  goto {} / call {} / return {}（栈空 {}）\n",
            self.gotos, self.calls, self.returns, self.returns_empty_stack
        ));
        s.push_str(&format!(
            "  对白 {} 块（{} 行）/ 选项 {} 块（{} 项）/ 指令 {} / Other {} / Unknown {}\n",
            self.dialogues,
            self.dialogue_lines,
            self.choices,
            self.choice_options,
            self.commands,
            self.others,
            self.unknowns
        ));
        s.push_str(&format!(
            "  跨文件 {} / 场景推进 {} / 走到末尾 {} / 目标解析失败 {} / 错误 {}\n",
            self.scene_changes,
            self.scene_advances,
            self.program_end,
            self.unresolved_targets,
            self.errors
        ));
        if !self.dialogue_by_kind.is_empty() {
            s.push_str("  对白块按类型：");
            let mut v: Vec<_> = self.dialogue_by_kind.iter().collect();
            v.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
            for (kind, n) in v {
                s.push_str(&format!("@{kind}={n} "));
            }
            s.push('\n');
        }
        if !self.command_names.is_empty() {
            s.push_str("  指令分布：");
            let mut v: Vec<_> = self.command_names.iter().collect();
            v.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
            for (name, n) in v {
                s.push_str(&format!("{name}={n} "));
            }
            s.push('\n');
        }
        if let Some(e) = &self.last_error {
            s.push_str(&format!("  最后的错误：{e}\n"));
        }
        s
    }
}
