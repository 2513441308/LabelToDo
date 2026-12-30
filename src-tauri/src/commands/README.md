<!-- readme-type: rust-module -->
# src-tauri/src/commands — Tauri IPC 命令

## 模块职责

实现前端通过 `invoke()` 调用的 Rust 命令处理函数，负责参数反序列化校验、调用领域规则/存储/窗口模块，并把结果返回前端。是前端调用 Rust 能力的唯一入口边界。

## 文件与子模块

| 文件 | 提供的 Tauri Commands |
|---|---|
| `mod.rs` | `pub mod` 声明 `export`、`labels`、`logging`、`settings`、`tasks`、`window`（`lib.rs` 中按完整路径注册到 `generate_handler!`） |
| `tasks.rs` | `load_state`（异步；返回含 `tasksWritable`/`trayAvailable` 的 `LoadState`，并同步标签窗口）、`save_tasks`（异步；合并旧任务 `label` 保护后端标签状态、新任务规范颜色并清空拖出/位置状态，先原子落盘成功再更新内存，随后广播 `tasks-updated` 并同步标签窗口） |
| `settings.rs` | `toggle_always_on_top`、`save_appearance(background_color, opacity, passthrough_opacity, label_style)`（规范化后写盘并广播 `settings-updated`） |
| `labels.rs` | `expand_task_label`、`collapse_task_label`、`set_task_color`、`detach_task_label`（异步：标记拖出、按鼠标落点避让定位，接收可选源行矩形 `originX/Y/Width/Height` 用于入场飞行动画并创建标签窗口）、`attach_task_label`（异步：拖回主卡片、清除窗口状态并销毁标签窗口） |
| `export.rs` | `export_tasks_save_as`（系统保存对话框导出 JSON/Markdown/TXT）、`export_logs_save_as`（日志另存为）；含导出格式单元测试 |
| `logging.rs` | `log_message(level, target, message)` 供前端调用写入同一日志文件 |
| `window.rs` | `set_passthrough`、`get_passthrough`、`close_card`、`finish_exit` |

## 接口与数据流

- 入参出参由 Tauri 命令宏自动 camelCase 序列化，复杂状态通过 `tauri::State<'_, AppState>` 注入；异步命令（`load_state`/`save_tasks`/`detach_task_label`/`attach_task_label`/`export_*`）可在非主线程调用窗口 API，避免在 `run_on_main_thread` 闭包内创建 WebView 死锁。
- 写类命令数据流：前端提交数据 → 校验与规范化 → `storage` 原子写 JSON → 成功后更新 `AppState` 内存缓存 → emit `tasks-updated`/`settings-updated` → 返回 `Ok`。
- 窗口/标签类命令委托给 `crate::window` 模块执行，与快捷键、托盘菜单共用同一实现；`export_*` 使用 `rfd` 系统保存对话框，取消返回 `Ok(None)`。
- 任务标签互斥：`detach_task_label` 将 `Task.label.detached=true` 并定位（与已有标签避让），主卡片隐藏该行；`attach_task_label` 或拖动标签到主卡片将 `detached=false` 并销毁窗口，主卡片恢复该行。

## 错误处理与边界

- 空白文本、超长文本、重复 ID、非法颜色在命令层返回 `Err`，不写入磁盘；失败原因统一写入日志。
- 不使用 `unwrap()` 处理用户输入或 `Mutex` 锁；获取锁失败返回中文错误字符串。
- `toggle_always_on_top`/`save_appearance` 写盘失败时保留运行态设置并写日志，不再发射 `settings-save-error` 或界面错误条。
- `save_tasks` 写盘失败或 `todos.json` 受保护时返回错误且不更新内存；前端保留未保存修改。删除任务后 `sync_label_windows` 使用 `destroy()` 强制关闭旧标签窗口，不被 `CloseRequested` 拦截。
- 已移除 `collapse_main_panel`/`expand_main_panel`：主卡片不得隐藏或折叠到屏幕边界。
