<!-- readme-type: rust-module -->
# src-tauri/src — Tauri 应用 Rust 源码

## 模块职责

包含桌面二进制入口（`main.rs`）与 Tauri 库主体（`lib.rs`），以及命令、持久化、窗口、日志等子模块。负责把 UI 意图转换为桌面系统行为与本地 JSON 存储。

## 文件与子模块

| 文件/子目录 | 职责 |
|---|---|
| `main.rs` | 设置 Windows GUI 子系统属性并调用 `labeltodo_lib::run()` |
| `lib.rs` | 组装 `tauri::Builder`：先 `logging::init`，再注册 `tauri-plugin-global-shortcut`、加载存储并 `manage(AppState)`、恢复窗口位置尺寸与置顶、强制非穿透、初始化托盘与快捷键；`on_window_event` 处理主窗口与 `label-*` 标签窗口的 `CloseRequested`/`Moved`/`Resized`（标签拖动防抖吸附/拖回主卡片、主卡片 500ms 几何写盘） |
| `logging.rs` | 按天日志文件 `logs/labeltodo-YYYY-MM-DD.log`（UTC 日期）、保留最近 7 天、`info`/`warn`/`error` 写入与 `export_content()` 拼接日志；界面不再显示启动/保存错误条 |
| `commands/` | IPC 接口：`load_state`、`save_tasks`、`save_appearance`、`export_tasks_save_as`、`export_logs_save_as`、`log_message`、任务标签拖出/拖回/折叠展开/改色、穿透、置顶、退出等 |
| `storage/` | `user-data` 路径解析、原子写入、损坏文件备份恢复 |
| `window/` | 任务标签窗口（`labels`：仅对拖出任务创建、拖回销毁、四边吸附、挂起箭头与动画）、穿透状态机、置顶、位置尺寸恢复与防抖保存、托盘菜单与快捷键回调、窗口动画工具 |

## 接口与数据流

- `main.rs` → `labeltodo_lib::run()` → 构建 `tauri::Builder`（插件、setup、on_window_event、`generate_handler!`）→ 事件循环。
- 前端经过 `load_state`/`save_tasks`/`save_appearance` 等命令与后端交互；任务标签窗口按 Tauri 窗口名 `label-<task_id hex>` 创建，前端按窗口标签解码任务 ID 渲染独立标签页。
- 事件名：`passthrough-changed`、`new-task-requested`、`exit-requested`、`always-on-top-changed`、`tasks-updated`、`settings-updated`。
- 设置与任务更新通过 `tasks-updated`/`settings-updated` 推送给主卡片与所有任务标签窗口；主卡片只显示 `label.detached=false` 的任务，`save_tasks` 写盘成功后同步创建/销毁拖出任务的标签窗口。

## 错误处理与边界

- 命令返回 `Result<T, String>`；启动损坏、快捷键注册失败、保存失败、窗口创建/标签同步失败、导出失败等统一写入日志文件，不再向前端显示错误条。
- `Mutex` 中毒时返回 `Err` 而不是 `unwrap()` 崩溃；`label_*` 窗口同步使用全局互斥锁串行化，避免并发创建重复窗口。
- 托盘“退出”发送 `exit-requested`；前端完成串行保存并调用 `finish_exit(saved)`：`saved=true` 才置 `exiting=true`、保存任务、写入几何后 `app.exit(0)`；`saved=false` 时保持运行并恢复可交互窗口，失败原因写日志。
- 无独立 `save_settings` 命令：几何与置顶均在 `AppState.inner` 锁内写盘；任务标签颜色/拖出/位置/折叠由后端标签命令与拖动结束写盘，前端 `save_tasks` 合并旧 `label` 不覆盖。主卡片不支持贴边折叠/隐藏。
