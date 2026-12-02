//! 语法统计。
//!
//! 这个模块存在的唯一目的：**诚实**。
//!
//! 验收要求「无法识别的行不能丢弃，必须进 [`Stmt::Raw`]，并统计占比」。
//! 所以这里把每一类 `Stmt`、每一类 `Raw`、每一条指令名都数出来，
//! 与 `docs/04-脚本与音频规格.md` §4.4 的实测统计逐项对照。

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::ast::{self, Arg, ChoiceItem, Expr, Scene, Script, Stmt};

/// 一份（或多份）脚本的统计结果。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stats {
    /// 参与统计的文件数。
    pub files: usize,
    /// 场景块总数。
    pub scenes: usize,
    /// 语句总数（含条件块内嵌套，递归计）。
    pub stmts: usize,

    // ---- 各变体计数 ----
    /// [`Stmt::Label`] 数量。
    pub labels: usize,
    /// [`Stmt::Goto`] 数量（`>` 与 `<` 之和）。
    pub gotos: usize,
    /// 以 `>` 开头的跳转数量。
    pub goto_forward: usize,
    /// 以 `<` 开头的跳转数量。
    pub goto_backward: usize,
    /// [`Stmt::Assign`] 数量（含 `+=` 等复合赋值）。
    pub assigns: usize,
    /// [`Stmt::Cond`] 数量。
    pub conds: usize,
    /// [`Stmt::Command`] 数量（不含选项块里的指令）。
    pub commands: usize,
    /// [`Stmt::Dialogue`] 块数量。
    pub dialogues: usize,
    /// [`Stmt::Choice`] 块数量。
    pub choices: usize,
    /// [`Stmt::Raw`] 数量 —— **本项目最重要的诚实指标**。
    pub raw: usize,

    // ---- 细节 ----
    /// 指令名（已转大写规范化）→ 次数。
    pub command_names: BTreeMap<String, usize>,
    /// 条件块里的比较运算符 → 次数。
    pub cmp_ops: BTreeMap<&'static str, usize>,
    /// 赋值右值的形状 → 次数。
    pub assign_shapes: BTreeMap<String, usize>,
    /// `Raw` 行的归一化形状 → 次数。把数字统一换成 `#`，便于看出「同一类垃圾」。
    pub raw_shapes: BTreeMap<String, usize>,
    /// 对白块数量与正文行数。
    pub dialogue_lines: usize,
    /// 选项块条目数。
    pub choice_items: usize,
    /// 未能解析成结构化表达式的 [`Expr::Raw`] 数量。
    pub raw_exprs: usize,
    /// **多行条件块**（隐式 AND）的数量。实测 50 个。
    pub multi_cond_blocks: usize,
    /// 总行数（已去空行）。
    pub non_empty_lines: usize,
}

impl Stats {
    /// 累加一份脚本。
    pub fn add(&mut self, script: &Script) {
        self.files += 1;
        self.scenes += script.scenes.len();
        for scene in &script.scenes {
            self.add_body(&scene.body);
        }
    }

    /// 累加一个场景的语句组。
    pub fn add_body(&mut self, body: &[Stmt]) {
        for stmt in body {
            self.stmts += 1;
            match stmt {
                Stmt::Label(_) => self.labels += 1,
                Stmt::Goto { forward, .. } => {
                    self.gotos += 1;
                    if *forward {
                        self.goto_forward += 1;
                    } else {
                        self.goto_backward += 1;
                    }
                }
                Stmt::Assign { value, .. } => {
                    self.assigns += 1;
                    *self.assign_shapes.entry(expr_shape(value)).or_default() += 1;
                    self.count_raw_expr(value);
                }
                Stmt::Cond { expr, body } => {
                    self.conds += 1;
                    if let Expr::Compare { op, .. } = expr {
                        *self.cmp_ops.entry(op.as_str()).or_default() += 1;
                    }
                    if let Expr::And(items) = expr {
                        self.multi_cond_blocks += 1;
                        for e in items {
                            if let Expr::Compare { op, .. } = e {
                                *self.cmp_ops.entry(op.as_str()).or_default() += 1;
                            }
                        }
                    }
                    self.count_raw_expr(expr);
                    self.add_body(body);
                }
                Stmt::Command { name, args } => {
                    self.commands += 1;
                    *self
                        .command_names
                        .entry(name.to_ascii_uppercase())
                        .or_default() += 1;
                    let _ = args;
                }
                Stmt::Dialogue(d) => {
                    self.dialogues += 1;
                    self.dialogue_lines += d.lines.len();
                }
                Stmt::Choice(c) => {
                    self.choices += 1;
                    self.choice_items += c.items.len();
                    for item in &c.items {
                        if let ChoiceItem::Command(cmd) = item {
                            *self
                                .command_names
                                .entry(cmd.name.to_ascii_uppercase())
                                .or_default() += 1;
                        }
                    }
                }
                Stmt::Raw(line) => {
                    self.raw += 1;
                    *self.raw_shapes.entry(raw_shape(line)).or_default() += 1;
                }
            }
        }
    }

    fn count_raw_expr(&mut self, e: &Expr) {
        if e.is_raw() {
            self.raw_exprs += 1;
        }
        match e {
            Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
                self.count_raw_expr(lhs);
                self.count_raw_expr(rhs);
            }
            Expr::Compound { rhs, .. } => self.count_raw_expr(rhs),
            Expr::And(items) => {
                for e in items {
                    self.count_raw_expr(e);
                }
            }
            _ => {}
        }
    }

    /// `Stmt::Raw` 占全部语句的比例。**这是本项目最重要的一个诚实指标。**
    pub fn raw_ratio(&self) -> f64 {
        if self.stmts == 0 {
            0.0
        } else {
            self.raw as f64 / self.stmts as f64
        }
    }

    /// 生成一份人读的报告。
    pub fn report(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "== .scn 解析统计 ==");
        let _ = writeln!(s, "文件数            : {}", self.files);
        let _ = writeln!(s, "场景数            : {}", self.scenes);
        let _ = writeln!(s, "语句数（递归）    : {}", self.stmts);
        let _ = writeln!(s);
        let _ = writeln!(s, "-- 各变体 --");
        let _ = writeln!(s, "Label             : {}", self.labels);
        let _ = writeln!(
            s,
            "Goto              : {}（> {} / < {}）",
            self.gotos, self.goto_forward, self.goto_backward
        );
        let _ = writeln!(s, "Assign            : {}", self.assigns);
        let _ = writeln!(s, "Cond              : {}", self.conds);
        if self.multi_cond_blocks > 0 {
            let _ = writeln!(
                s,
                "  └ 多行条件(隐式 AND): {}（docs/08 §0：不支持 && / ||）",
                self.multi_cond_blocks
            );
        }
        let _ = writeln!(s, "Command           : {}", self.commands);
        let _ = writeln!(
            s,
            "Dialogue          : {}（正文 {} 行）",
            self.dialogues, self.dialogue_lines
        );
        let _ = writeln!(
            s,
            "Choice            : {}（条目 {}）",
            self.choices, self.choice_items
        );
        let _ = writeln!(
            s,
            "Raw               : {}（占比 {:.4}%）★",
            self.raw,
            self.raw_ratio() * 100.0
        );
        let _ = writeln!(s, "  └ Expr::Raw     : {}", self.raw_exprs);
        let _ = writeln!(s);
        let _ = writeln!(s, "-- 指令名（共 {} 种）--", self.command_names.len());
        let mut names: Vec<_> = self.command_names.iter().collect();
        names.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (name, n) in names {
            let _ = writeln!(s, "  {name:<14} {n}");
        }
        if !self.cmp_ops.is_empty() {
            let _ = writeln!(s);
            let _ = writeln!(s, "-- 比较运算符 --");
            for (op, n) in &self.cmp_ops {
                let _ = writeln!(s, "  {op:<4} {n}");
            }
        }
        if !self.assign_shapes.is_empty() {
            let _ = writeln!(s);
            let _ = writeln!(s, "-- 赋值右值形状 --");
            for (shape, n) in &self.assign_shapes {
                let _ = writeln!(s, "  {shape:<20} {n}");
            }
        }
        if !self.raw_shapes.is_empty() {
            let _ = writeln!(s);
            let _ = writeln!(s, "-- Raw 行形状（数字已归一化为 #）--");
            for (shape, n) in &self.raw_shapes {
                let _ = writeln!(s, "  {shape:<40} {n}");
            }
        }
        s
    }
}

/// 赋值右值的归一化形状，例如 `Int`、`Var`、`Binary(+, Var, Int)`。
pub fn expr_shape(e: &Expr) -> String {
    match e {
        Expr::Int(_) => "Int".into(),
        Expr::Float(_) => "Float".into(),
        Expr::Var(_) => "Var".into(),
        Expr::Binary { op, lhs, rhs } => {
            format!(
                "Binary({}, {}, {})",
                op.as_str(),
                expr_shape(lhs),
                expr_shape(rhs)
            )
        }
        Expr::Compound { op, rhs } => format!("Compound({}, {})", op.as_str(), expr_shape(rhs)),
        Expr::Compare { op, lhs, rhs } => format!(
            "Compare({}, {}, {})",
            op.as_str(),
            expr_shape(lhs),
            expr_shape(rhs)
        ),
        Expr::And(items) => format!(
            "And[{}]",
            items.iter().map(expr_shape).collect::<Vec<_>>().join(", ")
        ),
        Expr::Raw(_) => "Raw".into(),
    }
}

/// 把 `Raw` 行归一化成形状：数字 → `#`，连续空白 → 单空格，
/// 非 ASCII 字节 → `<XX>`（便于人眼看出到底是哪些字节）。
///
/// 目的是让「同一类无法识别的行」聚到一起，看看到底是什么。
pub fn raw_shape(line: &str) -> String {
    let mut out = String::new();
    let mut prev_digit = false;
    let mut prev_space = false;
    for ch in line.trim().chars() {
        let cp = ch as u32;
        // `U+0080..=U+00FF` 正是 [`crate::text`] 的 Latin-1 映射区间，
        // 也就是 GBK 原始字节。打成十六进制才看得懂。
        // 更高的码位说明调用方传的是真 UTF-8 文本，原样显示即可。
        if (0x80..=0xFF).contains(&cp) {
            out.push_str(&format!("<{cp:02X}>"));
            prev_digit = false;
            prev_space = false;
            continue;
        }
        if ch.is_ascii_digit() {
            if !prev_digit {
                out.push('#');
            }
            prev_digit = true;
            prev_space = false;
            continue;
        }
        prev_digit = false;
        if ch == ' ' || ch == '\t' {
            if !prev_space && !out.is_empty() {
                out.push(' ');
            }
            prev_space = true;
            continue;
        }
        prev_space = false;
        out.push(ch);
    }
    if out.is_empty() {
        "<空行>".into()
    } else {
        out
    }
}

/// 统计一组脚本。
pub fn collect<'a>(scripts: impl IntoIterator<Item = &'a Script>) -> Stats {
    let mut s = Stats::default();
    for script in scripts {
        s.add(script);
    }
    s
}

/// 统计全部场景里的语句（含文件数）。
pub fn collect_scenes(scenes: &[Scene]) -> Stats {
    let mut s = Stats::default();
    s.scenes = scenes.len();
    for scene in scenes {
        s.add_body(&scene.body);
    }
    s
}

/// 某个场景里所有指令名（便于排查）。
pub fn command_names(body: &[Stmt]) -> Vec<String> {
    let mut out = Vec::new();
    ast::visit(body, &mut |stmt| {
        if let Stmt::Command { name, .. } = stmt {
            out.push(name.to_ascii_uppercase());
        }
    });
    out.sort();
    out.dedup();
    out
}

/// 取指令的第一个实参原文（便于人工核对 `\Voice` 之类的第一个参数是不是文件名）。
pub fn first_arg_text(args: &[Arg]) -> Option<String> {
    args.first().map(|a| match a {
        Arg::Int { text, .. } | Arg::Float { text, .. } => text.clone(),
        Arg::Time(t) | Arg::Word(t) | Arg::Raw(t) => t.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn crlf(s: &str) -> String {
        s.replace('\n', "\r\n")
    }

    #[test]
    fn counts_every_variant() {
        let src = crlf(
            "IDS0001:{\n\
             :L1\n\
             >L2\n\
             <L3\n\
             w001 = 0\n\
             [\nflg0001 == 1\n]{\nw002 = 1\n}\n\
             \\Voice(GAE01002,3)\n\
             @1(\n台词\n@@)\n\
             @(ss\n\\SelStart(0)\nA\nB\n@)ss\n\
             垃圾行 ???\n\
             }/",
        );
        let script = parse(&src).unwrap();
        let st = collect([&script]);
        assert_eq!(st.files, 1);
        assert_eq!(st.scenes, 1);
        assert_eq!(st.labels, 1);
        assert_eq!(st.gotos, 2);
        assert_eq!(st.goto_forward, 1);
        assert_eq!(st.goto_backward, 1);
        assert_eq!(st.assigns, 2);
        assert_eq!(st.conds, 1);
        assert_eq!(st.commands, 1);
        assert_eq!(st.dialogues, 1);
        assert_eq!(st.choices, 1);
        assert_eq!(st.raw, 1);
        // 1 label + 2 goto + 2 assign（其中一条在条件块内）+ 1 cond
        // + 1 cmd + 1 dlg + 1 choice + 1 raw = 10
        assert_eq!(st.stmts, 10);
        assert_eq!(st.cmp_ops.get("=="), Some(&1));
    }

    #[test]
    fn raw_ratio_is_reported() {
        let src = crlf("IDS0001:{\n垃圾\n更多垃圾\n}/");
        let script = parse(&src).unwrap();
        let st = collect([&script]);
        assert_eq!(st.raw, 2);
        assert_eq!(st.stmts, 2);
        assert!((st.raw_ratio() - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn raw_shape_normalizes_digits() {
        assert_eq!(raw_shape("w033 += w012"), "w# += w#");
        assert_eq!(raw_shape(">10A0->IDS1032"), ">#A#->IDS#");
        assert_eq!(raw_shape("   垃圾  行  "), "垃圾 行");
        assert_eq!(raw_shape(""), "<空行>");
    }

    #[test]
    fn expr_shape_reads_well() {
        use crate::ast::{BinOp, Expr};
        let e = Expr::Binary {
            op: BinOp::Add,
            lhs: Box::new(Expr::Var("w1".into())),
            rhs: Box::new(Expr::Int(2)),
        };
        assert_eq!(expr_shape(&e), "Binary(+, Var, Int)");
    }

    #[test]
    fn report_contains_raw_ratio() {
        let src = crlf("IDS0001:{\n垃圾\n}/");
        let script = parse(&src).unwrap();
        let report = collect([&script]).report();
        assert!(report.contains("Raw"));
        assert!(report.contains("占比"));
    }
}
