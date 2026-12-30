<!-- readme-type: test -->
# tests — 测试目录

## 测试范围

本目录暂无独立测试文件；当前自动化测试就近放在各模块的 `#[cfg(test)]` 中：

- `crates/core/src/rules.rs`：文本/任务/设置校验与纯函数规则（6 个用例）；
- `src-tauri/src/storage/mod.rs`：JSON 往返、损坏备份、坏 UTF-8、读取失败写保护、备份失败写保护（4 个用例，含 Windows 文件锁场景）。

验收项 V1–V5 以 Windows 真机/桌面交互脚本验证为主，证据记录在 `docs/changes/`（最新：[`2026-12-30-mvp-defect-fixes.md`](../docs/changes/2026-12-30-mvp-defect-fixes.md)）。

## 运行方式

在仓库根目录执行：

```bash
cargo test --workspace                        # 全部 Rust 单元/模块测试（当前 10 个用例）
cargo test -p labeltodo-core                  # 仅核心 crate 测试（当前 6 个用例）
cargo test -p labeltodo --lib storage::tests  # 仅存储恢复测试（当前 4 个用例）
```

## 新增约定

- 遵循 `AGENTS.md` 与 `project-development/SKILL.md` 的“只做必要测试”规则：除用户已确认的测试外，新增测试文件或额外测试基础设施前先说明缺口与成本并经用户确认。
- 测试不得访问真实 `user-data/` 目录、不得修改用户桌面配置；临时文件一律放系统临时目录并在测试结束时清理。
- 测试文件命名：`tests/<模块或场景>_test.rs` 或 `<场景>.spec.ts`（按测试对象所属技术栈）。
