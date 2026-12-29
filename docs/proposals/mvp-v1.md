# LabelToDo MVP 开发草案 v1

> 文档索引：见 [docs/README.md](../README.md)；需求基准原件：见 [docs/baseline/mvp-requirements.json](../baseline/mvp-requirements.json)。

> 状态：**待实施确认**（本轮仅完成目录结构、工程骨架、Git 初始化与本草稿，未实现业务功能）。  
> 依据：`project-development` v16 `development-proposal` 与 `requirement-understanding` 规范编写。

## 1. 已确认目标、范围和验收编号

### 1.1 需求编号（原始用户要求）

| 编号 | 需求 | 来源 |
|---|---|---|
| R1 | Windows 桌面待办标签，贴在桌面上记录待会要做的事情 | 用户初始需求 |
| R2 | 用 Rust 实现；方案选 **A（Tauri 2 + Web 前端）** | 用户确认技术路线 |
| R3 | 后续会打包成 Windows 可安装/便携运行的成品 | 用户补充“之后会打包” |
| R4 | 数据保存在可执行程序单文件夹下的 **`user-data/`** 文件夹，具体用 **JSON 文件**（不用数据库） | 用户补充存储要求 |
| R5 | 无边框半透明卡片：显示待办、可拖动、可调大小、位置与尺寸记忆、置顶/取消置顶 | 前两轮复述确认 |
| R6 | 待办操作：新增、勾选完成、编辑文字、删除、拖拽排序 | 前两轮复述确认 |
| R7 | **半透明隐藏（穿透只读）功能**：背景半透明变淡但能看清待办；鼠标点击穿透给后面的软件；窗口内容只读不可编辑 | 用户补充穿透要求 |
| R8 | 系统托盘 + 全局快捷键：穿透状态下无法点击窗口，必须能通过快捷键或托盘退出穿透 | 前两轮复述确认 |
| R9 | 本次只做草案与骨架；业务功能实现需另行确认范围后开工 | 用户选择选项 1 + 本轮指令 |

### 1.2 用户已采纳的默认约定

- D1（`user-data` 路径）：正式运行时取 `std::env::current_exe()` 所在目录下的 `user-data/`；开发调试（`cfg!(debug_assertions)` 或 `tauri dev` 下 `current_exe` 位于 `target/` 内时）统一解析到项目根目录 `user-data/`。
- D2（穿透参数与重启恢复）：穿透模式下卡片背景不透明度默认约 **30%**，文字保持 **100% 不透明**并带轻微文字阴影；开启穿透时窗口 `set_ignore_cursor_events(true)` 且前端进入只读视图；**程序每次启动默认退出穿透模式**（普通可交互状态），并将 `alwaysOnTop` 恢复为用户上次非穿透状态（默认 `true`）。
- D3（快捷键）：切换穿透模式全局快捷键 **`Ctrl+Alt+G`**；新建待办全局快捷键 **`Ctrl+Alt+N`**（非穿透状态下聚焦输入框；穿透状态下按它的行为见 §7 待决定项 1，推荐自动退出穿透并聚焦输入框）。

### 1.3 排除范围（MVP 不做）

账号/云同步、Markdown 富文本/代码块、图片附件、加密、AI/MCP 接口、提醒通知、子任务、循环任务、多工作区。开机自启非用户明确要求，暂不进入 MVP（如需再加 `tauri-plugin-autostart`）。

### 1.4 验收编号

| 编号 | 对应需求 | 独立验收方式（真机操作） |
|---|---|---|
| V1 | R5, R6 | 启动后新增 3 条待办（含中文输入法打字）、编辑其中 1 条、勾选 1 条、拖拽改变顺序、删除 1 条；拖动卡片与调整大小；完全退出进程后重开，任务内容、勾选状态、顺序、位置与尺寸保持一致 |
| V2 | R7, R8 | 按 `Ctrl+Alt+G` 进入穿透模式：背景变淡、文字清晰；打开记事本放在卡片正下方，点击“卡片上的待办文字区域”，记事本获得焦点并正常响应输入，卡片内无任何编辑/勾选变化；再按 `Ctrl+Alt+G` 或点托盘菜单“退出穿透”，卡片恢复可编辑 |
| V3 | R7, R8 | 在穿透模式下用托盘菜单切换置顶、切换普通模式、退出应用；托盘各菜单项均生效；退出后重启不处于穿透态 |
| V4 | R4 | 关闭应用，检查 `user-data/todos.json` 与 `user-data/settings.json` 内容与实际一致；手动备份后强杀进程，重开数据不损坏、不丢已保存项 |
| V5 | R3, R4 | 执行 `pnpm tauri build` 产出 NSIS 安装包及 `src-tauri/target/release/LabelToDo.exe`；将 `LabelToDo.exe` 单独复制到一个干净目录运行，待办正常增删改，且该目录下自动生成 `user-data/`（而非 `%APPDATA%` 或安装目录） |

## 2. 使用方、入口、运行条件和风险

- **使用方与入口**：单人 Windows 桌面用户；主要入口为桌面悬浮卡片 UI、全局快捷键（`Ctrl+Alt+G` / `Ctrl+Alt+N`）、系统托盘右键菜单。
- **运行条件**：Windows 10/11（MSVC 构建，依赖系统 WebView2；NSIS 配置 `webviewInstallMode: skip` 避免离线安装包膨胀，前提目标机器有 WebView2）。
- **关键风险与防线**：
  1. **穿透后无法切回**：穿透只设 `set_ignore_cursor_events(true)`，**绝不**隐藏托盘或注销快捷键；切换穿透的唯一状态入口放在 Rust 后端统一管理（UI、快捷键、托盘三条路径共用同一函数），保证状态一致。此外托盘菜单在穿透态下显示明确的“退出穿透模式”。
  2. **`user-data/` 写在只读目录**：若用户把 `exe` 放进 `C:\Program Files\...`（无写权限），写入会失败。防线：保存失败时不崩溃、不丢弃内存态，前端弹出可读错误提示；NSIS 默认按 `currentUser` 安装到 `%LOCALAPPDATA%\Programs\LabelToDo`（当前用户可写），并在文档说明便携使用不要放系统保护目录。
  3. **多显示器 / DPI 缩放位置漂移**：保存 Tauri 物理坐标（`PhysicalPosition`/`PhysicalSize`）并在启动时校验目标矩形是否落在当前任意显示器可视区域内；若已拔掉外接屏导致卡片落在屏幕外，自动回收到主屏居中位置。
  4. **WebView 透明渲染黑底**：`tauri.conf.json` 已设 `transparent: true, decorations: false, shadow: false`（NSIS 打包配置位于 `bundle.windows.nsis`，`webviewInstallMode` 位于 `bundle.windows`，已通过 `tauri-build` 校验），CSS `html/body/#root` 背景必须保持 `transparent`，颜色只画在卡片容器上；不在 `tauri.conf.json` 设 `backgroundColor`。

## 3. 正常、异常及适用的取消与恢复流程

### 3.1 普通模式 → 穿透模式 → 恢复

1. 触发（快捷键 `Ctrl+Alt+G` 或托盘菜单“进入穿透模式”）→ Rust `window::set_passthrough(window, true)`：
   - 先在前端标记 `passthrough=true`（发事件 `passthrough-changed` 或 `emit` 同步），前端立刻切到只读视图并把卡片容器加上 `.passthrough` 样式（背景 `rgba(20,24,32,0.30)`、文字不透明带阴影、隐藏输入框/按钮或禁止交互样式）；
   - Rust 调用 `window.set_ignore_cursor_events(true)`；
   - 记录运行时状态 `is_passthrough = true`（不持久化为下次启动状态，符合 D2）。
2. 穿透中：鼠标点击直接到达后方软件；卡片上的任何按钮、复选框、输入框均收不到鼠标事件（双击穿透也不生效）。全局快捷键与托盘图标仍可响应。
3. 恢复（再按 `Ctrl+Alt+G` 或托盘“退出穿透模式”）→ Rust 先调用 `window.set_ignore_cursor_events(false)`，再 emit `passthrough-changed(false)` 通知前端恢复普通样式与交互；顺序上**先恢复鼠标事件再恢复前端状态**，避免恢复后仍残留忽略鼠标。

### 3.2 持久化流程（写入与恢复）

- 触发时机：任务增/删/改/勾选/排序后做 **300ms 防抖**写入；窗口移动/缩放结束（debounce 500ms，监听 `tauri://move`、`tauri://resize`）保存位置尺寸；应用退出前同步 flush 一次。
- 原子写入（Rust 后端，前端不直接读写文件，**不引入 `tauri-plugin-fs`**，缩小权限面）：
  1. 序列化为格式化 JSON（UTF-8）；
  2. 写入 `user-data/todos.json.tmp`（或 `settings.json.tmp`）并 flush；
  3. Windows 下用 `std::fs::rename` 替换（若目标存在导致 `rename` 失败，则先写备份 `.bak` 再删除旧文件重命名，避免半截文件；若写入或替换失败，保留原 `todos.json` 不动并返回错误给前端 toast 提示）。
- 启动恢复：文件不存在时用默认值并创建 `user-data/`；JSON 解析失败时把坏文件改名为 `*.corrupt-YYYYMMDD-HHMMSS.json` 保留现场，以默认数据启动并在界面提示一次，绝不静默覆盖唯一副本。

## 4. 修改位置、复用能力和责任边界

### 4.1 存储文件格式（`user-data/`）

`user-data/todos.json`：
```json
{
  "version": 1,
  "tasks": [
    { "id": "019b...", "text": "下午三点发周报", "completed": false, "createdAt": 1767000000000, "updatedAt": 1767000000000 }
  ]
}
```
- `id`：字符串唯一 ID（Rust 生成 UUID v4 或基于时间戳+随机数，不额外引重依赖可用 `uuid` crate features `v4`）。
- 排序即数组顺序，前端 `@dnd-kit/sortable` 重排数组后整体提交新顺序给后端保存。

`user-data/settings.json`：
```json
{
  "version": 1,
  "alwaysOnTop": true,
  "opacity": 0.85,
  "position": { "x": 120, "y": 120 },
  "size": { "width": 320, "height": 420 },
  "shortcuts": { "togglePassthrough": "Ctrl+Alt+G", "newTask": "Ctrl+Alt+N" }
}
```

### 4.2 Rust IPC 接口契约（草案，实施时冻结）

| Command | 入参 | 返回 | 说明 |
|---|---|---|---|
| `load_state` | 无 | `{ tasks: Task[], settings: Settings }` | 启动时前端一次性拉取；Rust 启动初始化时已预读缓存 |
| `save_tasks` | `{ tasks: Task[] }` | `Result<(), String>` | 校验 task 字段、原子写入 `todos.json`、更新内存态 |
| `save_settings` | `{ settings: Settings }` | `Result<(), String>` | 原子写入 `settings.json`（过滤掉非持久化的运行时字段） |
| `set_passthrough` | `{ enabled: bool }` | `Result<bool, String>` | 后端统一执行穿透切换并广播 `passthrough-changed`，返回最新状态 |
| `get_passthrough` | 无 | `bool` | 查询当前穿透状态（前端挂载与窗口聚焦时校对，防状态漂移） |
| `set_always_on_top` | `{ enabled: bool }` | `Result<(), String>` | 切换置顶并保存设置 |

### 4.3 目录与文件责任分工（后续实施时填充）

- `crates/core/`（`labeltodo-core` crate）：纯 Rust 领域类型与纯逻辑（`Task` / `Settings` 数据结构、校验、排序规则、JSON 序列化结构版本），不依赖 Tauri/WebView，可独立编译测试。桌面壳层 `src-tauri` 通过 path 依赖引用它，避免领域逻辑绑死在窗口进程里。
- `src-tauri/src/storage/mod.rs`：解析 `user-data` 目录、原子写 JSON、损坏备份恢复（数据模型来自 `labeltodo-core`）。
- `src-tauri/src/window/mod.rs`：穿透模式切换、置顶、位置尺寸记忆、托盘菜单（显示/隐藏、进入/退出穿透、置顶、退出）。
- `src-tauri/src/commands/mod.rs`：上表 6 个 Tauri commands，供前端 `invoke` 调用。
- `src-tauri/src/lib.rs`：组装插件（`tauri-plugin-global-shortcut`）、注册 commands、启动时读缓存、注册全局快捷键与托盘、拦截关闭按钮改为隐藏到托盘（退出走托盘“退出”，确保数据 flush）。
- `src/types/index.ts`：与 Rust `Task` / `Settings` 一一对应的 TypeScript 类型（serde 用 `camelCase` 重命名对齐前端）。
- `src/App.tsx` + `src/components/`（`TaskList.tsx`、`TaskItem.tsx`、`TitleBar.tsx`）：卡片标题栏（拖拽区 `data-tauri-drag-region`、置顶按钮、穿透按钮、关闭到托盘按钮）、新增输入框、任务列表（`@dnd-kit/sortable` 拖拽、双击编辑、复选框、删除）。
- `src/hooks/useTasks.ts`、`src/hooks/usePassthrough.ts`：封装 `invoke` 调用、防抖保存、监听 `passthrough-changed`。

### 4.4 前端权限（`src-tauri/capabilities/default.json`）

已包含窗口拖动、位置尺寸读写、置顶、忽略鼠标事件、显示隐藏聚焦、`global-shortcut:default`。不开放 `fs` 权限，前端所有文件写入走 Rust IPC。

## 5. 可行路线、取舍、风险与回退

- 技术路线已由用户拍板：**Tauri 2 + React + TS**（参考 `third_party/LiteNote` 的 Tauri 2 配置与 `tauri-plugin-global-shortcut` 用法；参考 `third_party/widget-rs` 的置顶/穿透/多屏产品逻辑，不跨框架搬代码）。
- 持久化选纯 Rust `serde_json` 原子写而非 SQLite/前端 `plugin-fs`：零数据库迁移负担、文件用户可直接查看备份、权限最小。
- 回退：所有代码在 Git 版本控制下按增量提交；`user-data/` 格式带 `"version": 1`，后续变更格式时按版本迁移而非直接覆盖。

## 6. 实施顺序、预期结果和验收场景（待你确认后分步执行）

| 步骤 | 内容 | 涉及文件 | 完成判据 |
|---|---|---|---|
| S1 | `crates/core` 数据模型与校验 + 存储层 + `load_state`/`save_tasks`/`save_settings` IPC | `crates/core/src/`、`src-tauri/src/storage/`、`src-tauri/src/commands/`、`src-tauri/src/lib.rs` | `cargo check` 通过；调用 IPC 在项目根 `user-data/` 生成合法 JSON，损坏 JSON 能被备份恢复 |
| S2 | 窗口控制层：穿透切换、置顶、位置尺寸记忆、托盘菜单、全局快捷键 | `src-tauri/src/window/`、`src-tauri/src/lib.rs`、`tauri.conf.json` | 后端命令与快捷键/托盘均能切换 `ignore_cursor_events`；V3 相关后端路径可验 |
| S3 | 前端待办 UI：卡片标题栏、增删改勾选、拖拽排序、透明样式、防抖持久化 | `src/components/*`、`src/hooks/*`、`src/types/index.ts`、`src/styles.css` | `pnpm build` 类型检查通过；V1 完整通过（含中文输入、重启保留） |
| S4 | 前端穿透视图与全局联动、错误提示；整体联调与打包验证 | `src/App.tsx`、样式、NSIS 配置 | V2、V4、V5 真机操作逐项通过 |

## 7. 待决定项（不阻塞草案确认，实施到对应步骤前可沿用推荐默认值）

1. 穿透模式下按 `Ctrl+Alt+N`（新建任务）：推荐**自动退出穿透并聚焦输入框**，让用户直接打字；若你希望穿透时 `Ctrl+Alt+N` 完全无响应，可实施时说明。
2. 关闭按钮行为：推荐点击卡片右上角 `×` **隐藏到系统托盘**（不退出进程，快捷键和托盘仍可唤起），彻底退出走托盘菜单“退出”。
3. 卡片透明度普通态是否允许用户调：推荐 MVP 先固定普通态 `opacity = 0.85`（已留在 settings 字段中），穿透态固定背景 `0.30`，后续再加滑块。

## 8. 修订历史与状态

- v1（本轮）：完成目录结构、Tauri 2 工程骨架与 Git 初始化；完成草案编写。**业务代码未实施，V1–V5 均处于“未开始”状态。**
