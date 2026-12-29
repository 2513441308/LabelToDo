<!-- readme-type: rust-module -->
# src-tauri/src/commands — Tauri IPC 命令

## 模块职责

实现前端通过 `invoke()` 调用的 Rust 命令处理函数，负责参数反序列化校验、调用领域规则/存储/窗口模块，并把结果返回前端。是前端调用 Rust 能力的唯一入口边界。

## 文件与子模块

当前仅有本 `README.md`（业务代码尚未实施）。按 `docs/proposals/01-待评审/mvp/2026-12-29-MVP开发草案.md` 第 5.3 节规划，后续拆分为：

| 规划文件 | 提供的 Tauri Commands |
|---|---|
| `mod.rs` | 模块声明与命令函数 re-export，统一在 `lib.rs` 的 `generate_handler!` 注册 |
| `tasks.rs` | `load_state`、`save_tasks` |
| `settings.rs` | `save_settings`、`set_always_on_top` |
| `window.rs` | `set_passthrough`、`get_passthrough` |

## 接口与数据流

- 入参出参使用 `serde` 序列化结构，字段 `camelCase`；复杂状态通过 `tauri::State<'_, AppState>` 注入，命令层本身保持薄封装。
- 写类命令的数据流：前端提交完整任务/设置快照 → 校验合法性 → 更新 `AppState` 内存快照 → 调用 `storage` 原子写 JSON → 成功返回；写盘失败时返回错误并保持内存与磁盘状态可解释（在响应或错误中告知未持久化）。
- 窗口类命令统一委托给 `crate::window` 模块执行，保证与快捷键、托盘菜单走同一实现。

## 错误处理与边界

- 参数不合法（如空文本超长、尺寸小于最小限制）在命令层直接返回 `Err`，不写入磁盘。
- 不使用 `unwrap()` 处理用户输入或外部状态锁；获取互斥锁失败时返回错误字符串，避免死锁或崩溃扩散。
