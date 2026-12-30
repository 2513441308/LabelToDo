<!-- readme-type: rust-module -->
# src-tauri/src/commands — Tauri IPC 命令

## 模块职责

实现前端通过 `invoke()` 调用的 Rust 命令处理函数，负责参数反序列化校验、调用领域规则/存储/窗口模块，并把结果返回前端。是前端调用 Rust 能力的唯一入口边界。

## 文件与子模块

| 文件 | 提供的 Tauri Commands |
|---|---|
| `mod.rs` | `pub mod` 声明 `settings`、`tasks`、`window`（`lib.rs` 中按完整路径注册到 `generate_handler!`） |
| `tasks.rs` | `load_state`（返回含 `tasksWritable`/`trayAvailable` 的 `LoadState`）、`save_tasks`（异步命令，在 `AppState.tasks` 锁内校验并先原子落盘成功再更新内存） |
| `settings.rs` | `toggle_always_on_top`（委托 `window::tray::toggle_always_on_top`，与托盘菜单共用）、`save_appearance`（校验外观颜色与普通/穿透不透明度后写入 `settings.json`） |
| `window.rs` | `set_passthrough`（委托 `window::passthrough::set_passthrough`）、`get_passthrough`、`close_card`（有托盘隐藏/无托盘请求退出）、`finish_exit`（根据保存结果退出或保持窗口） |

## 接口与数据流

- 入参出参由 Tauri 命令宏自动 camelCase 序列化（`loadState` / `settings` / `tasks` / `enabled`），复杂状态通过 `tauri::State<'_, AppState>` 注入。
- 写类命令数据流：前端提交数据 → 校验与规范化 → `storage` 原子写 JSON → 成功后更新 `AppState` 内存缓存 → 返回 `Ok`。
- 窗口类命令委托给 `crate::window` 模块执行，与快捷键、托盘菜单共用同一实现。

## 错误处理与边界

- 空白文本、超长文本、重复 ID 在命令层返回 `Err`，不写入磁盘。
- 不使用 `unwrap()` 处理用户输入或 `Mutex` 锁；获取锁失败返回中文错误字符串。
- `toggle_always_on_top` 在设置锁内切换窗口置顶并写盘；写盘失败时窗口状态已切换，通过 `settings-save-error` 事件向界面提示，下次成功写入后清除错误。
- `save_tasks` 写盘失败或 `todos.json` 受保护时返回错误，不更新内存与磁盘；前端保留未保存修改。
- `save_appearance` 在设置锁内更新内存外观并规范化颜色，调用 `position::save_settings` 写盘；写盘失败时保留运行态并通过 `settings-save-error` 提示，响应错误由前端展示。
