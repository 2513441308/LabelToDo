<!-- readme-type: rust-module -->
# src-tauri/src/window — 窗口行为、任务标签、穿透与托盘

## 模块职责

统一管理主窗口与任务标签窗口的桌面行为：拖出任务的标签窗口创建/销毁/拖动吸附/拖回主卡片/颜色、窗口缓出动画、鼠标穿透只读切换、置顶、位置尺寸持久化恢复（含多屏可见性回收）、系统托盘菜单与左键交互、全局快捷键注册回调，以及全局 `AppState` 定义。窗口状态的唯一权威来源在 Rust 侧。

## 文件与子模块

| 文件 | 职责 |
|---|---|
| `mod.rs` | `AppState`、`AppData`、`TrayControls`、启动恢复；Windows 窗口逐帧提交位置和尺寸 |
| `labels.rs` | 标签窗口分配、落点避让、拖回、贴边折叠与展开、颜色及持久化 |
| `drag_preview.rs` | 开始拖动时按需准备；在卡片外跟随抓取点、回到卡片内隐藏。取消或收回后最多短留一个隐藏窗口，两秒后释放 |
| `passthrough.rs` | `set_passthrough`、`toggle_passthrough`、`update_tray_label` 与事件常量 `EVENT_PASSTHROUGH_CHANGED` |
| `position.rs` | `restore_position`（含多屏可见性检测与居中回退）、`schedule_geometry_save`（500ms 防抖写当前完整设置）、`flush_geometry`、`save_settings`（写盘失败写日志，不再 emit `settings-save-error`） |
| `tray.rs` | `init_tray`、`is_available`、`toggle_window_visibility`（联动显隐所有 `label-*` 窗口）、`toggle_always_on_top`、`hide_or_exit`、`finish_exit`、菜单/事件常量（`MENU_*`、`EXIT_REQUESTED`、`ALWAYS_ON_TOP_CHANGED`） |
| `shortcuts.rs` | `register_shortcuts`、`parse_shortcut`、`handle_shortcut`（区分 `ShortcutEvent.state == Pressed`）与 `request_new_task` |

## 接口与数据流

- **任务标签互斥**：卡片内任务不占独立窗口；拖出时用松手位置保存标签，复用已准备的 `label-*` 窗口。标签拖回卡片或点击 `↩` 后，先隐藏或销毁窗口，再广播 `tasks-updated` 恢复列表行。
- **吸附与展开**：已展开标签拖动时按住鼠标不吸附，松手后优先判断是否拖回主卡片，其次判断距离工作区最近边是否 ≤24px。折叠或展开时窗口用约 230ms 过渡，页面以实际窗口宽度决定吊牌或序号头的可见比例。上/下序号头为 46×54，左/右为 54×46。
- **主卡片**：`Moved`/`Resized` 使用 500ms 防抖保存几何；不提供贴边最小化/隐藏功能，也不将主窗口吸附到屏幕边缘。
- **进入穿透**：窗口隐藏先 `show()`+`set_focus()` → emit `passthrough-changed(true)` → `set_ignore_cursor_events(true)` → 更新 `passthrough=true` 与托盘文案；失败则回发 `false` 并返回 `Err`。
- **退出穿透**：`set_ignore_cursor_events(false)` → emit `passthrough-changed(false)` → 更新状态与托盘文案。
- **托盘/快捷键**：托盘菜单含“显示 / 隐藏卡片”“进入穿透模式/退出穿透模式”“窗口置顶”“退出 LabelToDo”；`Ctrl+Alt+G` 切换穿透，`Ctrl+Alt+N` 退出穿透（如需）、显示聚焦主窗口并 emit `new-task-requested`。
- **启动恢复**：按 `settings.json` 恢复置顶、尺寸、位置和样式；以 `todos.json` 恢复已拖出的标签及其贴边状态。启动不分配预览窗口；每次启动非穿透。

## 错误处理与边界

- 快捷键注册失败、标签窗口创建/关闭失败、保存失败、托盘/日志失败等统一写入 `logging` 日志文件，不再写入 `startupNotice` 或界面错误条。
- 窗口隐藏时通过托盘“退出穿透”会自动把窗口 `show()` 出来；托盘创建失败时禁用穿透并恢复任务栏显示（写日志）。
- 设置写入（几何/置顶）在 `AppState.inner` 锁内串行；任务写入在 `AppState.tasks` 锁内串行。后台同步与回卡串行，窗口分配表的锁在调用窗口 API 前释放，避免和 `Moved` 回调互等；预览状态锁只处理槽位所有权。
- 预览、交接、取消和闲置释放按窗口和拖动编号记本地日志；预览不修改任务文件，只有窗外松手才提交拖出。`finish_exit(true)` 保存几何、记录退出请求后调用 `app.exit(0)`。
