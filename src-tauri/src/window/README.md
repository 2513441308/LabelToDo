<!-- readme-type: rust-module -->
# src-tauri/src/window — 窗口行为、穿透与托盘

## 模块职责

统一管理主窗口的桌面行为：鼠标穿透只读切换、置顶切换、位置与尺寸持久化恢复（含多屏可见性回收）、系统托盘菜单与左键交互、全局快捷键注册回调，以及全局 `AppState` 定义。窗口状态的唯一权威来源在 Rust 侧。

## 文件与子模块

| 文件 | 职责 |
|---|---|
| `mod.rs` | `AppState`（`storage`、`tasks: Mutex<Vec<Task>>`、`inner: Mutex<AppData>`、`tray`、`exiting`）、`AppData`（`settings`、`geometry_deadline`、`passthrough`、`startup_notice`）、`TrayControls`、`restore_on_startup` |
| `passthrough.rs` | `set_passthrough`、`toggle_passthrough`、`update_tray_label` 与事件常量 `EVENT_PASSTHROUGH_CHANGED` |
| `position.rs` | `restore_position`（含多屏可见性检测 `is_rect_visible_on_any_monitor` 与居中回退）、`schedule_geometry_save`（单个 500ms 防抖任务，锁内写当前完整设置）、`flush_geometry`、`save_settings`（`pub(crate)`，写盘并 emit `settings-save-error`，供窗口与外观命令复用） |
| `tray.rs` | `init_tray`、`is_available`、`toggle_window_visibility`、`toggle_always_on_top`（置顶统一入口）、`hide_or_exit`、`finish_exit`、菜单/事件常量（`MENU_*`、`EXIT_REQUESTED`、`ALWAYS_ON_TOP_CHANGED`） |
| `shortcuts.rs` | `register_shortcuts`、`parse_shortcut`、`handle_shortcut`（区分 `ShortcutEvent.state == Pressed`）与 `request_new_task` |

## 接口与数据流

- **进入穿透**：托盘不可用直接返回 `Err`；窗口隐藏先 `show()`+`set_focus()` → emit `passthrough-changed(true)` → `set_ignore_cursor_events(true)` → 写入 `AppState.passthrough=true` 并改托盘文案“退出穿透模式”；若 `set_ignore_cursor_events` 失败则回发 `false` 并返回 `Err`。前端在收到 `true` 时先 blur 活动输入（提交行编辑）并保存。
- **退出穿透**：先 `set_ignore_cursor_events(false)` → emit `passthrough-changed(false)` → 写入 `passthrough=false` 并改托盘文案“进入穿透模式”。
- **托盘菜单项**：`显示 / 隐藏卡片`（左键单击托盘图标执行同一显隐函数：可见时隐藏，不可见时显示并聚焦）、`进入穿透模式`/`退出穿透模式`、`窗口置顶`（勾选菜单项，与按钮统一入口同步）、`退出 LabelToDo`。
- **全局快捷键**：`Ctrl+Alt+G` 切换穿透；`Ctrl+Alt+N` 若处于穿透则先退出穿透，再 `show()`+`set_focus()` 并 emit `new-task-requested` 让前端聚焦新建输入框。
- **启动恢复**：按 `settings.json` 恢复 `alwaysOnTop`、尺寸和位置（`positionSet=false` 或位置不在任一显示器可视区域时居中），`set_ignore_cursor_events(false)` 保证每次启动非穿透。
- **置顶统一入口**：`toggle_always_on_top` 在 `inner` 锁内切换窗口置顶、写当前完整设置、同步托盘勾选并 emit `always-on-top-changed`；写盘失败通过 `settings-save-error` 通知界面。
- **显隐与退出**：`toggle_window_visibility` 在窗口可见时隐藏、不可见时显示并聚焦；`hide_or_exit` 在有托盘时隐藏、无托盘时请求退出（`init_tray` 失败会恢复任务栏显示）；退出用 `exit-requested` → 前端保存确认 → `finish_exit(saved)`，`saved=false` 时保持窗口并恢复可交互。

## 错误处理与边界

- 快捷键注册失败或格式无法识别时返回提示字符串写入 `startupNotice`，托盘与 UI 按钮仍可完整切换穿透。
- 窗口隐藏时通过托盘“退出穿透”会自动把窗口 `show()` 出来（用户可知状态变化）。
- 托盘创建失败时禁用穿透（`set_passthrough(true)` 返回错误），恢复任务栏显示并在界面提示“关闭卡片将退出应用，穿透只读暂不可用”。
- 所有设置写入（几何/置顶）均在 `AppState.inner` 锁内串行，避免旧几何快照覆盖新置顶设置；任务写入在 `AppState.tasks` 锁内串行。`finish_exit(true)` 保存几何后调用 `app.exit(0)`；`CloseRequested` 在 `exiting=true` 时不拦截退出。
