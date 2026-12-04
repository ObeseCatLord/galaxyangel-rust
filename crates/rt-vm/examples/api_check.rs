//! 最后核验：任务书要求的 API 与动作变体，实际都能按文档用起来。
//!
//! 运行：`cargo run -p rt-vm --offline --example api_check`

use rt_vm::{Action, Vm};

fn main() {
    let src = "IDS0001:{\r\n\
               w001 = 0\r\n\
               @1(\r\n第一段\r\n第二行\r\n@@)\r\n\
               \\Face(223,0,0,0)\r\n\
               \\Bgm(1,037,3,0,0)\r\n\
               \\Voice(GAE01002,3)\r\n\
               \\Se(0,0,0,12)\r\n\
               \\Wait(0.3)\r\n\
               @(ss\r\n\\SelStart(0)\r\n\"甲\"\r\n\"乙\"\r\n@)ss\r\n\
               [\r\nflg0000 == 1\r\n]{\r\nw001 = 1\r\n}\r\n\
               \\utterlyUnknown(9)\r\n\
               \\Exit(0)\r\n\
               }/\r\n";
    let script = scn_parser::parse(src).unwrap();
    let mut vm = Vm::new(script);

    // 1. start(&mut self, scene_id: &str) -> Result<()>
    vm.start("IDS0001").unwrap();

    // 2. step(&mut self) -> Result<Action>
    let mut seen: Vec<String> = Vec::new();
    loop {
        let action = vm.step().unwrap();
        seen.push(action.to_string());
        if let Action::Choice { options } = &action {
            // 3. 回填选项
            vm.choose(0, options.len());
        }
        // `\Exit(n)` 不终止脚本，出口是 `Finished`（`docs/78` §4）
        if action.is_finished() {
            break;
        }
    }

    // 4. var(&self, name) -> i64 / set_var(&mut self, name, v)
    assert_eq!(vm.var("w001"), 1, "选了甲之后 w001 应被赋成 1");
    vm.set_var("w001", 99);
    assert_eq!(vm.var("w001"), 99);

    println!("动作序列（{} 个）：", seen.len());
    for s in &seen {
        println!("  {s}");
    }
    println!("\nw001 = {}", vm.var("w001"));
    println!("统计：\n{}", vm.stats().report());
}
