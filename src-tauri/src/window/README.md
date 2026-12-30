<!-- readme-type: rust-module -->
# src-tauri/src/window — 窗口行为、任务标签、穿透与托盘

## 模块职责

统一管理主窗口与任务标签窗口的桌面行为：任务标签窗口创建/销毁/拖动吸附/折叠展开/颜色、主面板贴边最小化、窗口缓出动画、鼠标穿透只读切换、置顶、位置尺寸持久化恢复（含多屏可见性回收）、系统托盘菜单与左键交互、全局快捷键注册回调，以及全局 `AppState` 定义。窗口状态的唯一权威来源在 Rust 侧。

## 文件与子模块

| 文件 | 职责 |
|---|---|
| `mod.rs` | `AppState`（`storage`、`tasks`、`inner`、`tray`、`exiting`、`label_moves`、`panel_collapsed`、`panel_restore`、`panel_animating_until`）、`AppData`（`settings`、`geometry_deadline`、`passthrough`）、`TrayControls`、`restore_on_startup`、`animate_window_rect`（约 12ms/帧缓出插值移动缩放） |
| `labels.rs` | 任务标签窗口：`label-<hex(task_id)>` 命名与解码、`sync_label_windows`（全局互斥锁串行、新窗口避让已有标签、删除时 `destroy()`）、默认右侧堆叠与自由槽位、拖动防抖 220ms、四边吸附（含越界拖动按距离 0 处理）、折叠尺寸按边朝向（上/下 46×54 竖挂、左/右 54×46 横挂）、折叠/展开/吸附动画 170ms 与移动事件抑制、`set_task_color`、`set_labels_visible`、`expand_label`/`collapse_label` |
| `panel.rs` | `collapse_main`（保存原位置/尺寸到 `panel_restore`，缩成 96×40 贴边“待办 N”大标签，带动画并抑制几何写盘）、`expand_main`（动画恢复）、`expand_if_collapsed` |
| `passthrough.rs` | `set_passthrough`、`toggle_passthrough`、`update_tray_label` 与事件常量 `EVENT_PASSTHROUGH_CHANGED`；主面板折叠时禁止进入穿透并写日志 |
| `position.rs` | `restore_position`（含多屏可见性检测与居中回退）、`schedule_geometry_save`（500ms 防抖写当前完整设置）、`flush_geometry`、`save_settings`（写盘失败写日志，不再 emit `settings-save-error`） |
| `tray.rs` | `init_tray`、`is_available`、`toggle_window_visibility`（联动显隐所有 `label-*` 窗口，显示时展开已折叠主面板）、`toggle_always_on_top`、`hide_or_exit`、`finish_exit`、菜单/事件常量（`MENU_*`、`EXIT_REQUESTED`、`ALWAYS_ON_TOP_CHANGED`） |
| `shortcuts.rs` | `register_shortcuts`、`parse_shortcut`、`handle_shortcut`（区分 `ShortcutEvent.state == Pressed`）与 `request_new_task`（先 `expand_if_collapsed`） |

## 接口与数据流

- **任务标签**：`load_state`/`save_tasks` 调用 `sync_label_windows` 根据任务列表创建/销毁无边框、透明、置顶、跳过任务栏的小窗口（`label-*`）；标签窗口继承主窗口 `additionalBrowserArgs`（含调试配置）。标签位置/颜色/吸附边/折叠状态保存在 `Task.label`，后端 `update_label` 写 `todos.json` 并 emit `tasks-updated`；拖动结束 `finish_label_move` 更新位置，距最近工作区边缘 ≤24px 则吸附折叠并动画，否则夹紧回工作区并清除吸附边。单击折叠头调用 `expand_task_label` 展开；`set_task_color` 校验 `#rrggbb` 后写盘广播。`CloseRequested` 对 `label-*` 阻止关闭并折叠；主窗口隐藏/托盘切换联动标签显隐。
- **主面板最小化**：`collapse_main` 按最近屏幕边缘缩为 96×40 贴边大标签并 emit `main-panel-collapsed(true)`；`Moved`/`Resized` 在 `panel_collapsed` 或动画抑制期间不写几何；`expand_main` 动画恢复原位置/尺寸并 emit `false`。
- **进入穿透**：窗口隐藏先 `show()`+`set_focus()` → emit `passthrough-changed(true)` → `set_ignore_cursor_events(true)` → 更新 `passthrough=true` 与托盘文案；失败则回发 `false` 并返回 `Err`。主面板已折叠时禁止穿透并写日志。
- **退出穿透**：`set_ignore_cursor_events(false)` → emit `passthrough-changed(false)` → 更新状态与托盘文案。
- **托盘/快捷键**：托盘菜单含“显示 / 隐藏卡片”“进入穿透模式/退出穿透模式”“窗口置顶”“退出 LabelToDo”；`Ctrl+Alt+G` 切换穿透，`Ctrl+Alt+N` 退出穿透（如需）、展开已折叠主面板、显示聚焦主窗口并 emit `new-task-requested`。
- **启动恢复**：按 `settings.json` 恢复置顶、尺寸、位置与 `labelStyle`，恢复 `todos.json` 中任务标签位置/吸附/折叠状态（启动创建后延迟 80/240ms 重设折叠尺寸并抑制移动事件）；每次启动非穿透。

## 错误处理与边界

- 快捷键注册失败、标签窗口创建/关闭失败、保存失败、托盘/日志失败等统一写入 `logging` 日志文件，不再写入 `startupNotice` 或界面错误条。
- 窗口隐藏时通过托盘“退出穿透”会自动把窗口 `show()` 出来；托盘创建失败时禁用穿透并恢复任务栏显示（写日志）。
- 所有设置写入（几何/置顶）均在 `AppState.inner` 锁内串行；任务写入在 `AppState.tasks` 锁内串行；标签窗口创建/销毁由 `SYNC_LOCK` 串行避免并发产生重复/孤儿窗口。`finish_exit(true)` 保存几何后调用 `app.exit(0)`；`CloseRequested` 在 `exiting=true` 时不拦截退出。
