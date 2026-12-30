<!-- readme-type: crate -->
# labeltodo-core — LabelToDo 核心 Crate

## Crate 定位

`crates/core`（Cargo 包名 `labeltodo-core`）是 LabelToDo 的核心领域 crate，定义待办与设置的数据模型、校验和纯业务规则，被桌面壳层 `src-tauri` 复用。

- 方案依据：[`docs/proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md`](../../docs/proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md)（S1 已实现并通过测试）。

## 职责边界

- 只包含：任务/设置结构体与字段约束（`version`、尺寸、不透明度夹紧）、文本非空与长度（≤2000 字符）校验、任务重排纯函数、UUID v4 生成、JSON 序列化结构。
- 不包含：Tauri 窗口/托盘调用、全局快捷键、文件路径解析与 `user-data/` 读写（属于 `src-tauri/src/storage/` 与 `src-tauri/src/window/`）。

## 公开模块

- `model`：`Task`、`Settings`（含 `background_color`，默认 `#fff6c8`）、`Position`、`Size`、`Shortcuts`、`TasksFile`（`todos.json` 封套）、`LoadState`（`load_state` 返回结构：`tasks`/`settings`/`startupNotice`/`tasksWritable`/`trayAvailable`）及常量 `FILE_VERSION` / `DEFAULT_BACKGROUND_COLOR` / 尺寸与不透明度默认值。
- `rules`：`validate_task_text`、`validate_tasks`、`normalize_tasks`、`new_task`、`reorder_tasks`、`normalize_color`（`#rrggbb` 规范化并回退默认色）、`sanitize_settings`（含颜色与不透明度规范化）。
- 单元测试位于 `rules.rs`（6 个用例：文本校验、ID 唯一性、规范化、新建任务、重排、设置夹紧与颜色默认/回退）。

## 验证命令

在仓库根目录执行：

```bash
cargo test -p labeltodo-core
cargo clippy -p labeltodo-core --all-targets -- -D warnings
```
