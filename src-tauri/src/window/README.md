<!-- readme-type: rust-module -->
# src-tauri/src/window — 窗口行为、穿透与托盘

## 模块职责

统一管理主窗口的桌面行为：鼠标穿透只读切换、置顶切换、位置与尺寸持久化恢复（含屏幕外回收）、系统托盘菜单与左键交互、全局快捷键注册回调。窗口状态的唯一权威来源在 Rust 侧。

## 文件与子模块

当前仅有本 `README.md`（业务代码尚未实施）。规划文件：

| 规划文件 | 职责 |
|---|---|
| `mod.rs` | 公开 `set_passthrough`、`get_passthrough`、`toggle_passthrough`、`set_always_on_top` 函数与运行时状态 |
| `passthrough.rs` | 穿透切换核心：`set_ignore_cursor_events(bool)` 与 `emit("passthrough-changed", bool)` 的固定顺序 |
| `position.rs` | 监听 `tauri://move` / `tauri://resize`，校验目标矩形是否在现有显示器可视区域内，防外接屏拔掉后窗口丢失 |
| `tray.rs` | `TrayIconBuilder` 创建托盘与菜单（显示卡片、进入/退出穿透、置顶开关、退出应用），图标左键点击切换窗口显隐 |
| `shortcuts.rs` | 使用 `tauri-plugin-global-shortcut` 注册 `Ctrl+Alt+G`（切换穿透）与 `Ctrl+Alt+N`（新建任务） |

## 接口与数据流

- **进入穿透**：先 emit `passthrough-changed(true)` 让前端切换为只读样式 → `window.set_ignore_cursor_events(true)` → 更新托盘菜单文案为“退出穿透模式”。
- **退出穿透**（快捷键、托盘或前端命令均走同一函数）：先 `window.set_ignore_cursor_events(false)` → emit `passthrough-changed(false)` → 恢复托盘菜单文案。
- **启动恢复**：程序启动时强制不处于穿透模式（`ignore_cursor_events = false`），位置尺寸取自 `settings.json` 并做屏幕可见性检查，越界则回主屏默认位置。

## 错误处理与边界

- 快捷键注册失败（如被其他软件占用 `Ctrl+Alt+G`）时：记录警告、在托盘提供提示，且保留托盘菜单和前端按钮可切换穿透，绝不把用户锁死在穿透状态。
- 穿透状态下严禁注销托盘或禁用退出菜单；点击卡片关闭按钮（前端拦截）只隐藏窗口不退出进程，退出统一走托盘“退出”。
- 若窗口已隐藏时触发 `Ctrl+Alt+G`：应先 `show()` 并 `set_focus()` 再切换状态，避免“穿透开启但看不见卡片”的困惑。
