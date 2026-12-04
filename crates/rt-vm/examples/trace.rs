//! 调试：单个脚本的执行轨迹。
//!
//! 运行：
//! `cargo run -p rt-vm --offline --example trace -- [hash16进制] [最多打印步数]`

use std::io::Read;

use fmt_hub::{data_dir, HubArchive};
use rt_vm::{Action, Limits, Vm};
use scn_parser::parse_bytes;

/// 安全截断（不按字节切，避免切在 Latin-1 映射的多字节字符中间）。
fn trunc(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars).collect();
    out.push('\u{2026}');
    out
}

fn main() {
    let mut args = std::env::args().skip(1);
    let want: u32 = args
        .next()
        .and_then(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).ok())
        .unwrap_or(0x3218_027A);
    let max: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(60);

    let archive = HubArchive::open(&data_dir(), 1).expect("打开 gadat001 失败");
    let mut bytes = None;
    for entry in archive.entries() {
        if entry.hash == want {
            let mut r = archive.open_reader(entry).expect("open_reader 失败");
            let mut b = Vec::new();
            r.read_to_end(&mut b).expect("读取失败");
            bytes = Some(b);
            break;
        }
    }
    let Some(bytes) = bytes else {
        println!("找不到 hash {want:08X}");
        return;
    };

    let script = parse_bytes(&bytes).expect("解析失败");
    println!("=== 场景 ===");
    for sc in &script.scenes {
        println!("  {}（第 {} 行）{} 条语句", sc.id, sc.line, sc.body.len());
    }

    // 打印第一个场景的完整语句
    if let Some(sc) = script.scenes.first() {
        println!("\n=== {} 的全部语句 ===", sc.id);
        for (i, s) in sc.body.iter().enumerate() {
            let d = trunc(&format!("{s:?}"), 150);
            println!("  {i:>4} {d}");
        }
    }

    // 也打印 `IDS3000` / `IDS3001` 与调用方指定的场景体（共享子程序块，常是卡死点）
    let mut wanted: Vec<String> = vec!["IDS3000".into(), "IDS3001".into()];
    if let Some(extra) = std::env::args().nth(3) {
        wanted.push(extra);
    }
    for want_id in &wanted {
        if let Some(sc) = script.scenes.iter().find(|s| &s.id == want_id) {
            println!("\n=== {} 的全部语句 ===", sc.id);
            for (i, s) in sc.body.iter().enumerate() {
                let d = trunc(&format!("{s:?}"), 160);
                println!("  {i:>4} {d}");
            }
        }
    }

    let mut vm = Vm::new(script).with_limits(Limits {
        max_instr_per_step: 100_000,
        max_call_depth: 256,
        max_actions: 100_000,
    });
    // 允许 `name=value` 形式预置变量，用来验证「状态门控导致停转」的假设
    for a in std::env::args().skip(1) {
        if let Some((k, v)) = a.split_once('=') {
            if let Ok(n) = v.parse::<i64>() {
                println!("预置变量 {k} = {n}");
                vm.set_var(k, n);
            }
        }
    }
    vm.start_first().expect("start 失败");

    println!("\n=== 执行轨迹（前 {max} 个动作）===");
    for i in 0..max {
        let scene = vm.current_scene().map(str::to_string);
        let pc = vm.pc();
        match vm.step() {
            Ok(a) => match &a {
                Action::Dialogue {
                    speaker,
                    lines,
                    kind,
                } => {
                    let joined: Vec<String> = lines.iter().map(|l| l.trim().to_string()).collect();
                    println!("{i:>5} [{scene:?}@{pc}] Dialogue(@{kind} speaker={speaker:?}) {joined:?}");
                }
                Action::Choice { options } => {
                    println!(
                        "{i:>5} [{scene:?}@{pc}] Choice({}) {options:?}",
                        options.len()
                    );
                    let n = options.len();
                    vm.choose(0, n);
                }
                other => println!("{i:>5} [{scene:?}@{pc}] {other}"),
            },
            Err(e) => {
                println!("{i:>5} 错误：{e}");
                break;
            }
        }
        if vm.is_finished() && i > 3 {
            println!("（已结束）");
            break;
        }
        if matches!(&vm.call_depth(), 0) && false {
            // 占位，保持结构清晰
        }
    }

    println!("\n=== 统计 ===");
    print!("{}", vm.stats().report());
    println!("调用栈深度 {}", vm.call_depth());
    let mut kv: Vec<_> = vm.vars().iter().collect();
    kv.sort();
    println!("变量 {} 个，前 20：", kv.len());
    for (k, v) in kv.iter().take(20) {
        println!("  {k} = {v}");
    }
}
