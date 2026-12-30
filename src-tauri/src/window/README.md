<!-- readme-type: rust-module -->
# src-tauri/src/window — 窗口行为、任务标签、穿透与托盘

## 模块职责

统一管理主窗口与任务标签窗口的桌面行为：拖出任务的标签窗口创建/销毁/拖动吸附/拖回主卡片/颜色、窗口缓出动画、鼠标穿透只读切换、置顶、位置尺寸持久化恢复（含多屏可见性回收）、系统托盘菜单与左键交互、全局快捷键注册回调，以及全局 `AppState` 定义。窗口状态的唯一权威来源在 Rust 侧。

## 文件与子模块

| 文件 | 职责 |
|---|---|
| `mod.rs` | `AppState`（`storage`、`tasks`、`inner`、`tray`、`exiting`、`label_moves`、`label_entrances`）、`AppData`（`settings`、`geometry_deadline`、`passthrough`）、`TrayControls`、`restore_on_startup`、`animate_window_rect`（约 12ms/帧缓出插值移动缩放） |
| `labels.rs` | 任务标签窗口：仅对 `Task.label.detached=true` 的任务维护窗口；`label-<hex(task_id)>` 命名与解码；`sync_label_windows`（全局互斥锁串行、新窗口避让已有标签、删除/拖回时 `destroy()`）；`detach_task`（按系统鼠标位置落点并避让已有标签、写入 `detached/position`）；`attach_task`（清空 `detached/position/dockEdge/collapsed` 并销毁窗口）；拖动防抖 220ms；`finish_label_move` 优先判断标签中心是否落入主窗口（是则拖回主卡片），否则四边吸附（含越界拖动按距离 0 处理）或夹紧回工作区；折叠尺寸按边朝向（上/下 46×54 竖挂、左/右 54×46 横挂）、折叠/展开/吸附动画 170ms 与移动事件抑制、`set_task_color`、`set_labels_visible`、`expand_label`/`collapse_label` |
| `passthrough.rs` | `set_passthrough`、`toggle_passthrough`、`update_tray_label` 与事件常量 `EVENT_PASSTHROUGH_CHANGED` |
| `position.rs` | `restore_position`（含多屏可见性检测与居中回退）、`schedule_geometry_save`（500ms 防抖写当前完整设置）、`flush_geometry`、`save_settings`（写盘失败写日志，不再 emit `settings-save-error`） |
| `tray.rs` | `init_tray`、`is_available`、`toggle_window_visibility`（联动显隐所有 `label-*` 窗口）、`toggle_always_on_top`、`hide_or_exit`、`finish_exit`、菜单/事件常量（`MENU_*`、`EXIT_REQUESTED`、`ALWAYS_ON_TOP_CHANGED`） |
| `shortcuts.rs` | `register_shortcuts`、`parse_shortcut`、`handle_shortcut`（区分 `ShortcutEvent.state == Pressed`）与 `request_new_task` |

## 接口与数据流

- **任务标签互斥**：新任务在主卡片创建（`detached=false`，无标签窗口）。主卡片拖出行调用 `detach_task_label`：设置 `detached=true`，按 `AppHandle::cursor_position()` 落点（居中于光标、夹紧工作区，并与已有标签窗口错开避免重叠），写盘并 emit `tasks-updated`，再由 `sync_label_windows` 创建无边框透明置顶跳过任务栏窗口（继承主窗口 `additionalBrowserArgs`）。拖出时前端传入拖拽起始行矩形（`active.rect.current.initial`），后端换算为屏幕物理坐标存入 `AppState.label_entrances`；创建窗口时先置于该起点，show 后用 `animate_window_rect` 以 230ms 缓出飞到落点（跳过重启用的延迟尺寸修正避免冲突），页面 CSS `task-label-enter` 同时缩放淡入。标签窗口拖动结束 `finish_label_move`：中心落入主窗口（主窗口可见，向外扩 8px）时调用 `attach_task` 拖回主卡片；否则距最近工作区边缘 ≤24px 吸附折叠并动画，否则夹紧回工作区并清吸附边。拖回会清空位置/吸附/折叠、`destroy()` 标签窗口、emit `tasks-updated`，主卡片立即恢复该任务行。`TaskLabelWindow` 内 `↩` 按钮调用 `attach_task_label`；改色调用 `set_task_color`（校验 `#rrggbb`）；`CloseRequested` 对 `label-*` 阻止关闭并折叠；主窗口隐藏/托盘切换联动标签显隐。
- **主卡片**：`Moved`/`Resized` 使用 500ms 防抖保存几何；不提供贴边最小化/隐藏功能，也不将主窗口吸附到屏幕边缘。
- **进入穿透**：窗口隐藏先 `show()`+`set_focus()` → emit `passthrough-changed(true)` → `set_ignore_cursor_events(true)` → 更新 `passthrough=true` 与托盘文案；失败则回发 `false` 并返回 `Err`。
- **退出穿透**：`set_ignore_cursor_events(false)` → emit `passthrough-changed(false)` → 更新状态与托盘文案。
- **托盘/快捷键**：托盘菜单含“显示 / 隐藏卡片”“进入穿透模式/退出穿透模式”“窗口置顶”“退出 LabelToDo”；`Ctrl+Alt+G` 切换穿透，`Ctrl+Alt+N` 退出穿透（如需）、显示聚焦主窗口并 emit `new-task-requested`。
- **启动恢复**：按 `settings.json` 恢复置顶、尺寸、位置与 `labelStyle`，仅为 `todos.json` 中 `detached=true` 的任务创建标签窗口并恢复位置/吸附/折叠状态（启动创建后延迟 80/240ms 重设折叠尺寸并抑制移动事件，避免 WebView2 首帧拉宽）；每次启动非穿透。

## 错误处理与边界

- 快捷键注册失败、标签窗口创建/关闭失败、保存失败、托盘/日志失败等统一写入 `logging` 日志文件，不再写入 `startupNotice` 或界面错误条。
- 窗口隐藏时通过托盘“退出穿透”会自动把窗口 `show()` 出来；托盘创建失败时禁用穿透并恢复任务栏显示（写日志）。
- 所有设置写入（几何/置顶）均在 `AppState.inner` 锁内串行；任务写入在 `AppState.tasks` 锁内串行；标签窗口创建/销毁由 `SYNC_LOCK` 串行避免并发产生重复/孤儿窗口。`finish_exit(true)` 保存几何后调用 `app.exit(0)`；`CloseRequested` 在 `exiting=true` 时不拦截退出。
