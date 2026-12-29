<!-- readme-type: rust-module -->
# crates/core/src — 核心 Crate 源码

## 模块职责

承载 `labeltodo-core` crate 的库源码与公共导出入口，实现不依赖 Tauri 与文件 I/O 的纯领域类型和业务规则。

## 文件与子模块

| 路径 | 说明 |
|---|---|
| `lib.rs` | crate 根入口，声明并导出公开子模块；当前仅有 `pub mod model {}` 空内联占位，S1 实施时改为文件模块 |

## 接口与数据流

- 输入/输出：通过公开函数接收调用方传入的数据或引用，返回处理后的新值或校验结果，不持有全局可变状态。
- 数据流：`src-tauri/src/storage/` 读入 JSON 字符串 → 本 crate 反序列化与校验 → `src-tauri` 维护内存状态并驱动 UI → 写回前由本 crate 序列化为 JSON 字符串。
- 序列化字段命名统一使用 `camelCase`（serde `rename_all`），与前端 `src/types/` 类型保持一致。

## 错误处理与边界

- 业务校验失败通过返回 `Result<T, E>`（自定义错误类型或结构化错误枚举）表达，不使用 `panic!`/`unwrap()` 处理外部输入。
- JSON 解析失败、空任务列表、重排索引越界均属于正常可返回错误/边界情况，不得因此导致整个应用崩溃。
