<!-- readme-type: rust-module -->
# src-tauri/src — Tauri 应用 Rust 源码

## 模块职责

包含桌面二进制入口（`main.rs`）与 Tauri 库主体（`lib.rs`），以及命令、持久化、窗口三个子模块。负责把 UI 意图转换为桌面系统行为与本地 JSON 存储。

## 文件与子模块

| 文件/子目录 | 职责 |
|---|---|
| `main.rs` | 设置 Windows GUI 子系统属性并调用 `labeltodo_lib::run()` |
| `lib.rs` | 组装 `tauri::Builder`：注册 `tauri-plugin-global-shortcut`（回调分派 `window::shortcuts::handle_shortcut`）、在 `setup` 中 `manage(AppState)`、恢复窗口位置尺寸与置顶、强制非穿透、初始化托盘与快捷键；`on_window_event` 处理 `CloseRequested`（非退出时阻止关闭改为隐藏）、`Moved`/`Resized`（500ms 防抖写盘） |
| `commands/` | IPC 接口：`load_state`、`save_tasks`、`save_settings`、`set_always_on_top`、`set_passthrough`、`get_passthrough` |
| `storage/` | `user-data` 路径解析、原子写入、损坏文件备份恢复 |
| `window/` | 穿透状态机、置顶、位置尺寸恢复与防抖保存、托盘菜单与快捷键回调 |

## 接口与数据流

- `main.rs` → `labeltodo_lib::run()` → 构建 `tauri::Builder`（插件、setup、on_window_event、`generate_handler!`）→ 事件循环。
- 对外 IPC 接口签名见 `docs/proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md` 第 5.3 节；事件名：`passthrough-changed`、`new-task-requested`、`flush-before-exit`。

## 错误处理与边界

- 命令返回 `Result<T, String>`，字符串面向用户可读（详细内部错误 `eprintln!` 到 stderr）。
- `Mutex` 中毒时返回 `Err` 而不是 `unwrap()` 崩溃。
- 托盘“退出”先设 `exiting=true`、发 `flush-before-exit` 事件并立即写入当前窗口位置尺寸，350ms 后 `app.exit(0)`。
