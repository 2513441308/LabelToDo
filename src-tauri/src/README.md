<!-- readme-type: rust-module -->
# src-tauri/src — Tauri 应用 Rust 源码

## 模块职责

包含桌面二进制入口（`main.rs`）与 Tauri 库主体（`lib.rs`），以及命令、持久化、窗口三个子模块。负责把 UI 意图转换为桌面系统行为与本地 JSON 存储。

## 文件与子模块

| 文件/子目录 | 职责 |
|---|---|
| `main.rs` | 设置 Windows GUI 子系统属性并调用 `labeltodo_lib::run()` |
| `lib.rs` | 组装 `tauri::Builder`：注册 `tauri-plugin-global-shortcut`（回调分派 `window::shortcuts::handle_shortcut`）、在 `setup` 中加载存储并 `manage(AppState)`、恢复窗口位置尺寸与置顶、强制非穿透、初始化托盘与快捷键（托盘失败恢复任务栏）；`on_window_event` 处理 `CloseRequested`（非退出时阻止关闭并转 `hide_or_exit`）、`Moved`/`Resized`（更新内存几何并启动单个 500ms 防抖写盘） |
| `commands/` | IPC 接口：`load_state`、`save_tasks`、`toggle_always_on_top`、`set_passthrough`、`get_passthrough`、`close_card`、`finish_exit` |
| `storage/` | `user-data` 路径解析、原子写入、损坏文件备份恢复 |
| `window/` | 穿透状态机、置顶、位置尺寸恢复与防抖保存、托盘菜单与快捷键回调 |

## 接口与数据流

- `main.rs` → `labeltodo_lib::run()` → 构建 `tauri::Builder`（插件、setup、on_window_event、`generate_handler!`）→ 事件循环。
- 对外 IPC 接口签名见 `docs/proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md` 第 5.3 节；事件名：`passthrough-changed`、`new-task-requested`、`exit-requested`、`always-on-top-changed`、`settings-save-error`。

## 错误处理与边界

- 命令返回 `Result<T, String>`，字符串面向用户可读（详细内部错误 `eprintln!` 到 stderr）。
- `Mutex` 中毒时返回 `Err` 而不是 `unwrap()` 崩溃。
- 托盘“退出”发送 `exit-requested`；前端完成串行保存并调用 `finish_exit(saved)`：`saved=true` 才置 `exiting=true`、保存任务、写入几何后 `app.exit(0)`；`saved=false` 时保持运行并恢复可交互窗口。无独立 `save_settings` 命令：几何与置顶均在 `AppState.inner` 锁内写盘。
