//! 找一份"有对白"的脚本，用于 `--adv` 实景验证。
//!
//! 运行：`cargo run -p rt-vm --offline --example find_dialogue`
//!
//! 输出前几个有对白脚本的 hash 和首句台词，供 `desktop --adv --script HASH` 使用。

use std::io::Read;

use fmt_hub::{data_dir, HubArchive};
use rt_vm::{Action, Vm};
use scn_parser::parse_bytes;

fn main() {
    let archive = HubArchive::open(&data_dir(), 1).expect("打开 gadat001 失败");
    let mut found = 0;

    for entry in archive.entries() {
        let Ok(mut reader) = archive.open_reader(entry) else {
            continue;
        };
        let mut bytes = Vec::new();
        if reader.read_to_end(&mut bytes).is_err() {
            continue;
        }
        let Ok(script) = parse_bytes(&bytes) else {
            continue;
        };
        let mut vm = Vm::new(script);
        if vm.start_first().is_err() {
            continue;
        }
        let mut lines = 0;
        let mut first: Option<Vec<String>> = None;
        let mut speaker = None;
        for _ in 0..80 {
            match vm.step() {
                Ok(Action::Dialogue {
                    speaker: sp,
                    lines: ls,
                    kind: _,
                }) => {
                    if !ls.is_empty() {
                        if first.is_none() {
                            first = Some(ls.clone());
                            speaker = sp;
                        }
                        lines += ls.len();
                    }
                    if lines >= 3 {
                        break;
                    }
                }
                // `\Exit(n)` 不终止脚本，出口是 `Finished`（`docs/78` §4）
                Ok(Action::Finished) | Err(_) => break,
                Ok(_) => {}
            }
        }
        if let Some(fl) = first {
            found += 1;
            println!(
                "hash 0x{:08X}  speaker={:?}  {} 行",
                entry.hash,
                speaker,
                fl.len()
            );
            for l in fl.iter().take(3) {
                // Latin-1 字节串原样打印（含 GBK 原始字节）
                println!("    {}", l);
            }
            if found >= 5 {
                break;
            }
        }
    }
    if found == 0 {
        println!("没找到有对白的脚本");
    }
}
