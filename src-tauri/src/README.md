<!-- readme-type: rust-module -->
# src-tauri/src — Tauri 应用 Rust 源码

## 模块职责

包含桌面二进制入口（`main.rs`）与 Tauri 库主体（`lib.rs`），以及命令、持久化、窗口、日志等子模块。负责把 UI 意图转换为桌面系统行为与本地 JSON 存储。

## 文件与子模块

| 文件/子目录 | 职责 |
|---|---|
| `main.rs` | 设置 Windows GUI 子系统属性并调用 `labeltodo_lib::run()` |
| `lib.rs` | 组装 `tauri::Builder`：先 `logging::init`，再注册 `tauri-plugin-global-shortcut`、加载存储并 `manage(AppState)`、恢复窗口位置尺寸与置顶、强制非穿透、初始化托盘与快捷键；`on_window_event` 处理主窗口与 `label-*` 标签窗口的 `CloseRequested`/`Moved`/`Resized`（标签拖动防抖吸附/拖回主卡片、主卡片 500ms 几何写盘） |
| `logging.rs` | 按天日志文件 `logs/labeltodo-YYYY-MM-DD.log`（UTC 毫秒时间戳，启动时清理旧日志、保留最近 7 份）；支持日志导出、拖动生命周期、应用启动/退出请求、Rust panic 与 Windows WebView2 进程异常诊断 |
| `commands/` | IPC 接口：`load_state`、`save_tasks`、`save_appearance`、`export_tasks_save_as`、`export_logs_save_as`、`log_message`、任务标签拖出/拖回/折叠展开/改色、穿透、置顶、退出等 |
| `storage/` | `user-data` 路径解析、原子写入、损坏文件备份恢复 |
| `window/` | 管理跟手预览与正式标签窗口分配、贴边动画、拖回和恢复；另负责穿透、置顶、主窗口几何、托盘和快捷键 |

## 接口与数据流

- `main.rs` → `labeltodo_lib::run()` → 构建 `tauri::Builder`（插件、setup、on_window_event、`generate_handler!`）→ 事件循环。
- 前端通过 IPC 调用 Rust；标签窗口名形如 `label-<序号>`，由 Rust 保存窗口与任务的分配关系。标签窗口用 `get_label_window_state` 获取自身视图，并接收定向的 `label-window-state` 更新；主卡片用 `drag-preview-visibility` 协调拖动源行的显隐。
- 共用事件：`passthrough-changed`、`new-task-requested`、`exit-requested`、`always-on-top-changed`、`tasks-updated`、`settings-updated`。
- 任务和设置变更使用 `tasks-updated`/`settings-updated`。`save_tasks` 写盘后同步窗口分配；预览窗口可沿用为正式标签，拖回时窗口先隐藏，再通知卡片恢复任务行。Windows 标签在松手后判定拖回或贴边，几何动画的中间位置不作为用户落点写盘。

## 错误处理与边界

- 命令返回 `Result<T, String>`；启动损坏、快捷键注册失败、保存失败、窗口创建/标签同步失败、导出失败等统一写入日志文件，不再向前端显示错误条。
- `Mutex` 中毒时返回 `Err` 而不是 `unwrap()` 崩溃；`label_*` 窗口同步使用全局互斥锁串行化，避免并发创建重复窗口。
- 托盘“退出”发送 `exit-requested`；前端完成串行保存并调用 `finish_exit(saved)`：`saved=true` 才置 `exiting=true`、保存任务、写入几何后 `app.exit(0)`；`saved=false` 时保持运行并恢复可交互窗口，失败原因写日志。
- 无独立 `save_settings` 命令：几何与置顶均在 `AppState.inner` 锁内写盘；任务标签颜色/拖出/位置/折叠由后端标签命令与拖动结束写盘，前端 `save_tasks` 合并旧 `label` 不覆盖。主卡片不支持贴边折叠/隐藏。
