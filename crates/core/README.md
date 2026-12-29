<!-- readme-type: crate -->
# labeltodo-core — LabelToDo 核心 Crate

## Crate 定位

`crates/core`（Cargo 包名 `labeltodo-core`）是 LabelToDo 的核心领域 crate，定义待办与设置的数据模型、校验和纯业务规则，被桌面壳层 `src-tauri` 复用。

- 当前状态：工程骨架已建立（`src/lib.rs` 预留 `pub mod model;` 声明为空模块占位，见下方说明）；领域类型与规则按现行草案 `docs/proposals/01-待评审/mvp/2026-12-29-MVP开发草案.md` 在确认后实施。
  > 注：当前 `src/lib.rs` 仅有 `pub mod model {}` 空内联模块占位；S1 实施时拆分为 `src/model.rs` 并同步更新本 README 与 `src/README.md`。

## 职责边界

- 只包含：任务/设置结构体与字段约束、文本校验、任务排序与重排纯逻辑、JSON 序列化/反序列化结构（含版本号字段）。
- 不包含：Tauri 窗口/托盘调用、全局快捷键、文件路径解析与 `user-data/` 读写（属于 `src-tauri/src/storage/` 与 `src-tauri/src/window/` 的职责）。

## 公开模块

- `model`：领域模型模块（规划中：`Task`、`Settings`、`TasksFile`、`SettingsFile` 及其校验/排序纯函数）。
- 公开接口约定以 `docs/proposals/01-待评审/mvp/2026-12-29-MVP开发草案.md` 第 5 节为准；新增/变更公开类型时需同步更新本 README。

## 验证命令

在仓库根目录执行：

```bash
cargo check -p labeltodo-core
cargo clippy -p labeltodo-core --all-targets -- -D warnings
```

新增测试文件前先按 `AGENTS.md` 规范确认；纯函数边界（空文本、超长文本、重复 ID、损坏 JSON）在 S1 实施计划中一并验证。
