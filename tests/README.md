<!-- readme-type: test -->
# tests — 测试目录

## 测试范围

存放项目跨模块或集成级测试用例（Rust 单元测试就近放在各 crate/module 的 `#[cfg(test)]` 中；核心纯逻辑测试优先放 `crates/core` 内）。

计划覆盖（待 MVP 业务功能实施后）：

- 核心领域规则与 JSON 序列化/反序列化兼容测试（对应 `crates/core`）；
- 存储层原子写入与损坏 JSON 备份恢复测试（临时目录隔离，不触碰真实 `user-data/`）；
- 前后端交互的验收项 V1–V5 以 Windows 真机操作验证为主，证据记录在 `docs/changes/`。

## 运行方式

当前无自动化测试文件，执行以下命令不会报错：

```bash
cargo test -p labeltodo-core   # 仅核心 crate 测试（当前 0 个用例）
```

后续新增测试后在此补充具体运行命令。

## 新增约定

- 遵循 `AGENTS.md` 与 `project-development/SKILL.md` 的“只做必要测试”规则：除用户已确认的测试外，新增测试文件或额外测试基础设施前先说明缺口与成本并经用户确认。
- 测试不得访问真实 `user-data/` 目录、不得修改用户桌面配置；临时文件一律放系统临时目录并在测试结束时清理。
- 测试文件命名：`tests/<模块或场景>_test.rs` 或 `<场景>.spec.ts`（按测试对象所属技术栈）。
