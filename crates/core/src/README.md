<!-- readme-type: rust-module -->
# crates/core/src — 核心 Crate 源码

## 模块职责

承载 `labeltodo-core` crate 的库源码与公共导出入口，实现不依赖 Tauri 与文件 I/O 的纯领域类型和业务规则。

## 文件与子模块

| 路径 | 说明 |
|---|---|
| `lib.rs` | crate 根入口，导出 `model` / `rules` 模块及常用类型与函数 |
| `model.rs` | `Task`、`Settings`（`backgroundColor` 默认 `#fff6c8`）、`Position`、`Size`、`Shortcuts`、`TasksFile`、`LoadState`（含 `tasksWritable`、`trayAvailable`）与常量默认值 |
| `rules.rs` | 文本/任务/设置校验与纯函数规则，含 `#[cfg(test)]` 单元测试（6 个用例） |

## 接口与数据流

- 输入/输出：通过公开函数接收数据或引用，返回处理后的新值或校验结果，不持有全局可变状态。
- 数据流：`src-tauri/src/storage/` 读入 JSON 字符串 → 本 crate 反序列化与 `normalize_tasks` / `sanitize_settings` 校验 → `src-tauri` 维护内存状态并驱动 UI → 写回前由 `src-tauri` 序列化为 JSON。
- 序列化字段命名统一使用 `camelCase`（serde `rename_all`），与前端 `src/types/index.ts` 一致。

## 错误处理与边界

- 业务校验失败通过返回 `Result<T, String>` 表达中文错误原因，不使用 `panic!`/`unwrap()` 处理外部输入。
- 空文本、超 2000 字符文本、重复/空 ID、重排索引越界均返回 `Err`；设置中的越界不透明度或尺寸通过 `sanitize_settings` 夹紧而非报错。
