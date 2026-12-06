# 仓库维护与协作规范（面向后续开发与 AI 模型）

本文档说明 `galaxyangel-rust` 的日常维护、提交规范、验收台账同步与安全边界，供人类开发者与后续接手的 AI 模型直接遵循。

---

## 1. 提交规范与 AI 模型署名（`Co-Authored-By`）

- 提交信息采用 Conventional Commits：`feat(...)` / `fix(...)` / `docs(...)` / `test(...)` / `chore(...)`。
- **按实际参与的模型署名**：不要把历史提交统一改成某个模型；每次由 AI 协助完成的新提交，在提交信息末尾空一行附上**本次实际使用的模型** `Co-Authored-By`：
  - 示例（Gemini）：
    ```text
    Co-Authored-By: Gemini 4 Hydrogen <176961590+gemini-code-assist[bot]@users.noreply.github.com>
    ```
  - 示例（Claude）：
    ```text
    Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
    ```
- **GitHub 协同头像原理**：GitHub 仅通过 `Co-Authored-By` 尖括号内的**邮箱**匹配已注册的 GitHub 账号并显示头像（如 `noreply@anthropic.com` 绑定了 `@claude` 账号；`176961590+gemini-code-assist[bot]@users.noreply.github.com` 对应 `gemini-code-assist[bot]`）。若使用未绑定 GitHub 账号的虚构邮箱，提交详情里只会显示纯文本名字而不会出现头像。
- **禁止本地临时作者名**：提交前确认 `git config user.name` / `user.email` 为仓库维护者本人（如 `icey9527`），不要出现 `impl-m2@local` 等临时占位身份。

---

## 2. 行为证据台账同步（`behavior_evidence.rs`）

本项目通过 [apps/desktop/tests/behavior_evidence.rs](apps/desktop/tests/behavior_evidence.rs) 强制校验逆向证据、输入映射与代码行号一致：

1. **先提交代码与逆向文档**（新引用的 `sub_*` 符号必须先写入 `docs/`，否则 `doc_references_are_traceable` 会拦截）。
2. 若改动导致 `state.rs`、`window.rs`、`adv_driver.rs` 等被登记行号偏移，同步更新 `BEHAVIORS` 中的 `location` 行号。
3. 取当前 `HEAD` 的 7 位短哈希（`git rev-parse --short=7 HEAD`），更新 `behavior_evidence.rs` 中的 `LEDGER_BASELINE_COMMIT` 并单独提交。
4. 每次改动后必须离线实跑通过：
   ```powershell
   . .\tools\env.ps1
   cargo test --offline -p desktop --bins --quiet
   cargo test --offline -p desktop --test behavior_evidence --quiet
   cargo build --release --offline -p desktop
   ```

---

## 3. 仓库清洁与安全边界

- **严禁入库的内容**（已在 `.gitignore` 中屏蔽）：
  - 游戏原版资源与分卷容器（`assets/`、`*.pak`、`*.p00..pNN`、`*.exe`、`*.dll`）
  - 构建产物与本地缓存（`target/`、`vendor/`、`reverse/rev.db*`）
  - 临时录屏与截图（`*.mp4`、临时 `shots*` 目录）
- **反编译伪代码分离**：IDA 反编译伪代码（`target/ida_pseudo/`）存放在独立的私有仓库 `icey9527/galaxyangel-re-dump`，主仓库只保留 Rust 源码、`docs/`、`reverse/symbols.toml`、`tools/` 与 `.agents/skills/iks-re-porting/SKILL.md`。
- **技能同步**：`.agents/skills/iks-re-porting/SKILL.md` 随主仓库一起维护；每次通过无头逆向解决新问题或修掉系统性漏项后，应把经验总结写入该技能，避免后续模型重犯。
