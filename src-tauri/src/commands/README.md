<!-- readme-type: rust-module -->
# src-tauri/src/commands — Tauri IPC 命令

## 模块职责

实现前端通过 `invoke()` 调用的 Rust 命令处理函数，负责参数反序列化校验、调用领域规则/存储/窗口模块，并把结果返回前端。是前端调用 Rust 能力的唯一入口边界。

## 文件与子模块

| 文件 | 提供的 Tauri Commands |
|---|---|
| `mod.rs` | `pub mod` 声明 `settings`、`tasks`、`window`（`lib.rs` 中按完整路径注册到 `generate_handler!`） |
| `tasks.rs` | `load_state`（返回 `LoadState`）、`save_tasks`（校验后先原子落盘成功再更新内存） |
| `settings.rs` | `save_settings`（`sanitize_settings` 后原子写盘）、`set_always_on_top`（改窗口置顶+保存设置+同步托盘勾选项） |
| `window.rs` | `set_passthrough`（调用 `window::passthrough::set_passthrough`）、`get_passthrough`（读取运行时布尔状态） |

## 接口与数据流

- 入参出参由 Tauri 命令宏自动 camelCase 序列化（`loadState` / `settings` / `tasks` / `enabled`），复杂状态通过 `tauri::State<'_, AppState>` 注入。
- 写类命令数据流：前端提交数据 → 校验与规范化 → `storage` 原子写 JSON → 成功后更新 `AppState` 内存缓存 → 返回 `Ok`。
- 窗口类命令委托给 `crate::window` 模块执行，与快捷键、托盘菜单共用同一实现。

## 错误处理与边界

- 空白文本、超长文本、重复 ID 在命令层返回 `Err`，不写入磁盘。
- 不使用 `unwrap()` 处理用户输入或 `Mutex` 锁；获取锁失败返回中文错误字符串。
- `set_always_on_top` 即使写盘失败窗口置顶也已切换，错误信息明确提示“保存置顶设置失败”供前端提示。
