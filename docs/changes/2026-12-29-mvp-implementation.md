# MVP 功能实施与真机验收

> 模板由规范脚本生成；本次记录对应主草案 `docs/proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md`（已移至 `03-待验证`，等待剩余人工复核项）。
> 日期：2026-12-29　状态：S1–S4 已实现并完成主要真机验收，V1–V5 仅剩少量人工复核项（见 §6）。
>
> **2026-12-30 复核更正**：本记录保留 2026-12-29 当时观察，不改写历史。复核发现 V1“拖拽排序”并未使顺序发生变化（当时 UI 与 `todos.json` 顺序均与操作前相同），V3“托盘左键可恢复显示”未在真实 shell 托盘验证；另发现存储保护、退出保存确认、穿透前提交行编辑等缺陷，已修复并复测，见 [2026-12-30-mvp-defect-fixes.md](2026-12-30-mvp-defect-fixes.md)。

## 1. 目标与范围

按主草案实施 S1–S4：Windows 桌面待办卡片（新增/勾选/双击编辑/删除/拖拽排序、拖动与缩放、位置尺寸记忆、置顶切换、隐藏到托盘）、半透明穿透只读模式（鼠标穿透、快捷键/托盘/UI 三种入口切换）、本地 `user-data/*.json` 原子存储与损坏恢复，以及 release 与 NSIS 打包验证。

## 2. 实际改动

- **新增文件**：
  - `crates/core/src/model.rs`、`crates/core/src/rules.rs`：领域数据模型、`LoadState`/`TasksFile` 封套、校验/规范化/排序规则与 6 个单元测试。
  - `src-tauri/src/storage/{mod,paths,atomic}.rs`：`user-data/` 路径解析（支持 `LABELTODO_DATA_DIR` 测试隔离）、`.tmp`→`rename` 原子写入、损坏 JSON 改名备份 `*.corrupt-<毫秒>.json` 与启动提示（附 2 个单元测试）。
  - `src-tauri/src/window/{mod,passthrough,position,tray,shortcuts}.rs`：`AppState`、穿透状态机（前后端一致）、多屏可见性恢复与 500ms 防抖几何保存、系统托盘菜单与左键显隐、退出前 flush、全局快捷键注册与分派。
  - `src-tauri/src/commands/{mod,tasks,settings,window}.rs`：6 个 IPC 命令（`load_state`、`save_tasks`、`save_settings`、`set_always_on_top`、`set_passthrough`、`get_passthrough`）。
  - 前端 `src/types/index.ts`、`src/utils/index.ts`、`src/hooks/{useTasks,usePassthrough,useWindowSettings}.ts`、`src/components/{TitleBar,TaskList,TaskItem}.tsx`。
  - 本变更记录。
- **修改文件**：
  - `crates/core/src/lib.rs`、`crates/core/Cargo.toml`（导出模块、添加 `uuid` v4）。
  - `src-tauri/src/lib.rs`、`src-tauri/Cargo.toml`（挂载插件、`AppState`、托盘与快捷键初始化、关闭按钮拦截为隐藏到托盘、`Moved`/`Resized` 几何防抖保存）。
  - `src-tauri/capabilities/default.json`（增加 `core:window:allow-start-resize-dragging` 用于无边框卡片边缘缩放）。
  - `src/App.tsx`、`src/styles.css`：完整交互与穿透只读 UI。
  - 各受影响目录 `README.md`、`scripts/check_readmes.py`、`docs/proposals/*` 状态索引与主稿状态迁移（`01-待评审` → `02-部分实施` → `03-待验证`）。

## 3. 运行环境

Windows 10.0.19045 x64、WebView2 159.0.4402.78、Rust 1.100.0（MSVC 2022）、Node 26.13.1、pnpm 12.23.0。

## 4. 验证证据

| 检查 / 验收编号 | 方法与命令 | 实际结果 |
|---|---|---|
| 核心与存储单元测试 | `cargo test --workspace` | **通过**：8 个测试全部通过（core 6 + storage 2），含损坏 JSON 改名备份不覆盖原文件 |
| 静态检查与严格编译 | `cargo clippy --workspace --all-targets -- -D warnings`、`pnpm build` | **通过**：clippy 0 warning 0 error；tsc + vite 构建成功 |
| V1 新增/勾选/双击编辑/删除 | 真机启动 debug 应用（隔离 `LABELTODO_DATA_DIR`），通过 WebView2 CDP 驱动真实 DOM 输入中文任务文本并回车/点击按钮 | **通过**：新增“下午三点发周报”“给客户回电话”“整理明天会议材料”3 条成功；勾选完成、双击编辑为“给客户回电话并确认周五报价”、删除后剩 2 条；立即写入 `todos.json` 且内容与界面一致 |
| V1 拖拽排序 | 对真实拖拽手柄派发 pointerdown/move/up 事件模拟排序 | **当时记录为通过，2026-12-30 更正为未证明**：派发事件后 UI 与 `todos.json` 顺序与操作前一致，未发生实际重排；2026-12-30 用真实鼠标拖拽复测通过（顺序由 `['Saved from tray','Second','Third']` 变为 `['Second','Third','Saved from tray']`，UI 与文件一致），见新记录 |
| V1 位置尺寸记忆与重启 | 窗口移至 `(480,220)`、尺寸改为 `360×460`，等待防抖后读 `settings.json`；通过托盘菜单“退出 LabelToDo”真正退出进程（进程消失）再重新启动 | **通过**：`settings.json` 记录 `position={480,220}, size={360,460}, positionSet=true`；重启后窗口矩形为 `(480,220)-(840,680)`，任务文本、完成状态、顺序完全一致，且 `passthrough=false` |
| V2 半透明穿透只读与点击穿透 | 在卡片正下方打开 Windows 记事本并重叠；用真实键盘发送 `Ctrl+Alt+G` | **通过**：窗口扩展样式增加 `WS_EX_TRANSPARENT`（`GetWindowLongW` 检测 `transparent=True`）；`WindowFromPoint` 落点变为记事本窗口；点击卡片区域后前台窗口变为记事本（截图确认光标在记事本内并打出 `PENETRATED_INTO_NOTEPAD`，记事本标题变为 `*无标题 - 记事本`）；卡片变为 `card-passthrough`，背景 `rgba(18,22,30,0.3)`，输入框/按钮/状态栏隐藏，文字带阴影清晰可读 |
| V3 穿透态恢复与托盘 | 在穿透态按真实 `Ctrl+Alt+N`；再通过真实托盘右键菜单（向 tray-icon 消息窗口投递 `WM_USER_TRAYICON + WM_RBUTTONUP` 触发真实 `TrackPopupMenu`，再用真实鼠标坐标点击菜单项）点击“进入穿透模式”“退出穿透模式” | **通过**：穿透态按 `Ctrl+Alt+N` 自动退出穿透（`WS_EX_TRANSPARENT` 清除）、显示卡片并把焦点落到 `.composer-input`；托盘菜单在穿透态动态显示“退出穿透模式”，点击后恢复普通态；卡片 `×` 按钮隐藏窗口不退出进程；托盘“退出 LabelToDo”真正退出进程（托盘左键恢复显示未在真实 shell 托盘验证：宿主任务栏隐藏；2026-12-30 通过托盘菜单“显示 / 隐藏卡片”验证同一显隐函数） |
| V4 JSON 文件与损坏恢复 | 检查 `user-data/todos.json` 和 `settings.json`；手动写入 `{bad json content 12345` 到 `todos.json` 后重启 | **通过**：原文件被改名为 `todos.corrupt-<毫秒>.json` 且原内容完整保留、未被新 `todos.json` 覆盖；应用以空列表启动并在卡片顶部显示一次性提示条“…原文件已备份为 todos.corrupt-…，已使用默认数据启动” |
| V5 打包与便携目录 | `pnpm tauri build`（设置代理下载 NSIS）；产出 `target/release/labeltodo.exe`（约 9.39 MB）和 `target/release/bundle/nsis/LabelToDo_0.1.0_x64-setup.exe`（2.00 MiB）；把 exe 复制到全新临时目录运行并输入 `PortablecheckOK` 回车；另用 NSIS `/S /D=...` 安装到临时目录运行输入 `Installed OK` | **通过**：两个场景均在 `exe` 同目录自动创建 `user-data/todos.json` 并写入正确任务；`%APPDATA%/dev.labeltodo.app` 未创建。测试安装已卸载并清理测试快捷方式与临时目录 |
| README 规范检查 | `python -B scripts/check_readmes.py` | **通过**：全部手写目录 README 类型与 `docs/proposals` 归档规则检查通过 |

## 5. 与基线的偏差及未包含项

- 未新增超出基线的功能（未加提醒、子任务、同步、开机自启等）。
- 托盘菜单没有单独的“进入穿透”快捷键加速键显示在菜单右侧（快捷键通过窗口提示和全局快捷键提供）。
- 未修改 `PaperTodo`（PolyForm 非商业许可）代码或文案；未修改 `third_party/` 与 `project-development/`。

## 6. 未验证 / 待人工复核项

1. **中文输入法（IME）真实按键组合输入回车**：代码已实现 `compositionstart`/`compositionend` + `isComposing`/`keyCode===229` 双重保护，但自动化测试用的是直接字符输入而非真实微软拼音逐键打字；需用户人工在输入框打一句中文拼音、按空格选词、再按一次回车确认**只上屏不提前添加任务**。因此草案状态暂停在 `03-待验证`，通过后再移入 `04-已实施`。
2. **物理鼠标按住标题栏拖动与按住边缘缩放**：位置/尺寸持久化本身已通过移动/缩放窗口实测；物理按住标题栏区域（`data-tauri-drag-region`）和边缘把手的手感建议用户顺手拖一下确认。
3. **跨 DPI 多显示器场景**：多屏可见性回退逻辑已实现，但未接外接不同 DPI 显示器实测。
