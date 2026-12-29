<!-- readme-type: rust-module -->
# src-tauri/src/window — 窗口行为、穿透与托盘

## 模块职责

统一管理主窗口的桌面行为：鼠标穿透只读切换、置顶切换、位置与尺寸持久化恢复（含多屏可见性回收）、系统托盘菜单与左键交互、全局快捷键注册回调，以及全局 `AppState` 定义。窗口状态的唯一权威来源在 Rust 侧。

## 文件与子模块

| 文件 | 职责 |
|---|---|
| `mod.rs` | `AppState`（`storage`、`inner: Mutex<AppData>`、`tray`、`exiting`、`geometry_generation`）、`AppData`、`TrayControls`、`restore_on_startup` |
| `passthrough.rs` | `set_passthrough`、`toggle_passthrough`、`update_tray_label` 与事件常量 `EVENT_PASSTHROUGH_CHANGED` |
| `position.rs` | `restore_position`（含多屏可见性检测 `is_rect_visible_on_any_monitor` 与居中回退）、`schedule_geometry_save`（500ms 代数防抖）、`flush_geometry` |
| `tray.rs` | `init_tray`、`toggle_window_visibility`、`request_exit` 与菜单 ID 常量 |
| `shortcuts.rs` | `register_shortcuts`、`parse_shortcut`、`handle_shortcut`（区分 `ShortcutEvent.state == Pressed`）与 `request_new_task` |

## 接口与数据流

- **进入穿透**：若窗口隐藏先 `show()`+`set_focus()` → emit `passthrough-changed(true)` → `set_ignore_cursor_events(true)` → 写入 `AppState.passthrough=true` 并把托盘项文案改为“退出穿透模式”；若 `set_ignore_cursor_events` 失败则回发 `false` 并返回 `Err`。
- **退出穿透**：先 `set_ignore_cursor_events(false)` → emit `passthrough-changed(false)` → 写入 `passthrough=false` 并把托盘文案改为“进入穿透模式”。
- **托盘菜单项**：`显示 / 隐藏卡片`（左键单击托盘图标为显隐/聚焦切换）、`进入穿透模式`/`退出穿透模式`、`窗口置顶`（勾选菜单项）、`退出 LabelToDo`。
- **全局快捷键**：`Ctrl+Alt+G` 切换穿透；`Ctrl+Alt+N` 若处于穿透则先退出穿透，再 `show()`+`set_focus()` 并 emit `new-task-requested` 让前端聚焦新建输入框。
- **启动恢复**：按 `settings.json` 恢复 `alwaysOnTop`、尺寸和位置（`positionSet=false` 或位置不在任一显示器可视区域时居中），`set_ignore_cursor_events(false)` 保证每次启动非穿透。

## 错误处理与边界

- 快捷键注册失败或格式无法识别时返回提示字符串写入 `startupNotice`，托盘与 UI 按钮仍可完整切换穿透。
- 窗口隐藏时通过托盘“退出穿透”会自动把窗口 `show()` 出来（用户可知状态变化）。
- 托盘“退出”先写窗口几何、发 `flush-before-exit`、350ms 后 `exit(0)`，`CloseRequested` 在 `exiting=true` 时不拦截退出。
