# LabelToDo MVP 开发草案 v2

> 文档索引：见 [docs/README.md](../README.md)；需求基准原件：见 [docs/baseline/mvp-requirements.json](../baseline/mvp-requirements.json)。
> 状态：**待确认**（本草稿只描述实施范围与方案，业务代码尚未编写；确认后才进入实施）。
> 替代关系：在 `mvp-v1.md` 基础上补全模块接口、窗口行为、事件契约、错误处理与逐项验收步骤，并修正 workspace 化后的产物路径。v1 保留作历史依据。
> 依据：`project-development` v16 的 `development-proposal` 与 `requirement-understanding` 规范。

## 1. 现状、证据与原流程

- 仓库基线：提交 `d13b4bf`（`main` 已推送至 `https://github.com/2513441308/LabelToDo.git`）。
- 当前已有：
  - Tauri 2 + React 19 + TS + Vite 工程骨架（透明无边框置顶窗口配置、托盘能力、全局快捷键插件已登记、图标已生成）。
  - Cargo workspace：`src-tauri`（包 `labeltodo`，依赖 `labeltodo-core`）+ `crates/core`（包 `labeltodo-core`，目前仅有 `pub mod model {}` 空内联占位）。
  - 目录 README 规范与校验脚本 `scripts/check_readmes.py`（25 个目录通过）；Apache-2.0 许可证与第三方声明。
  - 规范 Skill 副本 `project-development/`（v16，`skill_identity` 与上游 `ab97c45` 一致）。
- 当前缺口：**所有业务功能尚未实现**——卡片只有占位文本“项目骨架已就绪”，没有待办 CRUD、持久化、穿透模式、托盘菜单、全局快捷键回调、窗口位置记忆。
- 已验证的构建事实（来自此前实测）：
  - `cargo check --workspace`、`cargo check -p labeltodo` 通过；`pnpm build`（`tsc && vite build`）通过。
  - 冒烟运行调试版 `labeltodo.exe` 能创建 `LabelToDo` 窗口且不立即崩溃（6 秒观察）。
  - 环境：Windows 10.0.19045、rustc/cargo 1.100.0（MSVC）、VS BuildTools 2022、WebView2 159、Node 26.13.1、pnpm 12.23.0。

## 2. 已确认目标、范围和验收编号

### 2.1 需求（来自 `docs/baseline/mvp-requirements.json`）

| 编号 | 内容 |
|---|---|
| R1 | Windows 桌面待办标签，贴在桌面上记录待会要做的事情 |
| R2 | Rust 实现；已选 Tauri 2 + React/TS 前端（方案 A） |
| R3 | 后续可打包为 Windows 安装包/便携可执行文件 |
| R4 | 数据保存在可执行程序同目录 `user-data/` 下，使用 JSON 文件（不用数据库） |
| R5 | 无边框半透明卡片：拖动、调整大小、位置与尺寸记忆、置顶/取消置顶 |
| R6 | 非穿透状态下待办：新增（含中文输入法）、勾选完成、编辑文字、删除、拖拽排序 |
| R7 | 半透明穿透只读模式：背景变淡能看清文字，鼠标点击穿透给后面的软件，窗口内容只读 |
| R8 | 穿透状态下可通过 `Ctrl+Alt+G` 或系统托盘菜单切回普通模式；每次启动默认非穿透 |
| R9 | 文档按类型分 `docs/` 子目录；Rust 领域核心放 `crates/`；Apache-2.0；每个手写目录有分类 README |

### 2.2 已确认默认约定

- D1 `user-data/` 路径：正式版取 `std::env::current_exe()` 父目录下的 `user-data/`；开发调试（可执行文件路径位于 `target/` 内）解析到仓库根目录 `user-data/`。
- D2 穿透参数：穿透时卡片背景不透明度默认 **0.30**，文字保持 100% 不透明并加轻微 `text-shadow`；开启穿透 = `set_ignore_cursor_events(true)` + 前端只读视图；**每次启动默认非穿透**，`alwaysOnTop` 沿用上次保存值（默认 `true`）。
- D3 快捷键：`Ctrl+Alt+G` 切换穿透；`Ctrl+Alt+N` 新建待办（推荐：穿透中按它自动退出穿透并聚焦输入框）。
- D4 关闭按钮：推荐点卡片 `×` 隐藏到托盘（不退出进程）；彻底退出走托盘菜单“退出”。
- D5 普通态卡片不透明度固定 `0.85`；穿透态固定 `0.30`（`settings.json` 保留 `opacity` 字段便于后续扩展）。
- D6 许可证 Apache-2.0；`PaperTodo` 只参考抽象思路，不复制其代码/文案/资源；其他 MIT 参考项目若引用实质代码须登记到 `THIRD_PARTY_NOTICES.md`。

### 2.3 排除范围（MVP 不做）

账号/云同步、Markdown 富文本与代码块、图片附件、加密、AI/MCP 接口、提醒通知、子任务、循环任务、多工作区、开机自启（后续可加 `tauri-plugin-autostart`）。

### 2.4 验收编号与独立判据

| 编号 | 对应需求 | 操作步骤与独立判据 |
|---|---|---|
| V1 | R5, R6 | 启动应用，新增 3 条待办（其中用中文输入法打字）、双击编辑 1 条文字、勾选 1 条完成、拖拽改变顺序、删除 1 条；拖动卡片到屏幕另一处并调整大小；点 `×` 隐藏到托盘后从托盘恢复；托盘“退出”后重新启动：任务文本、完成状态、顺序、卡片位置与尺寸与退出前一致 |
| V2 | R7, R8 | 打开记事本放在卡片正下方；按 `Ctrl+Alt+G` 进入穿透：卡片背景变淡、文字仍清晰可读；用鼠标点击卡片文字所在位置并打字：文字进入记事本（记事本获得焦点），卡片内容无变化；再次按 `Ctrl+Alt+G` 退出穿透：卡片恢复可交互；托盘菜单“进入穿透/退出穿透”同样生效 |
| V3 | R8 | 在穿透模式下：通过托盘菜单切换置顶/取消置顶、退出穿透、退出应用均生效；穿透状态下按 `Ctrl+Alt+N`：按 D3 自动退出穿透并聚焦输入框（若用户未改默认）；退出应用后重启，卡片处于非穿透可交互状态 |
| V4 | R4 | 完全退出应用后查看 `user-data/todos.json` 与 `user-data/settings.json`，内容与界面最后状态一致；人为写入一个损坏 JSON（例如 `{bad`）后启动：旧文件被改名为 `*.corrupt-<时间戳>.json` 保留、应用以默认数据启动并提示一次，不崩溃、不静默覆盖损坏文件 |
| V5 | R3, R4 | `pnpm tauri build` 成功产出 NSIS 安装包与 release 可执行文件；将可执行文件单独复制到干净目录（例如 `D:\LabelToDoPortable\`）运行：待办可正常增删改，`D:\LabelToDoPortable\user-data\` 自动生成并写入 JSON，不写入 `%APPDATA%` 或安装目录；安装包按 `currentUser` 安装后同目录 `user-data/` 可写 |

## 3. 使用方、入口、运行条件和风险

- **使用方**：单个 Windows 桌面用户的个人待办场景，无多用户/并发写要求。
- **入口**：
  1. 卡片窗口 UI（普通态可交互；穿透态只读）；
  2. 全局快捷键 `Ctrl+Alt+G`（切换穿透）、`Ctrl+Alt+N`（新建待办）；
  3. 系统托盘图标（左键显示/隐藏窗口；右键菜单：显示卡片、进入/退出穿透模式、置顶开关、退出）。
- **运行条件**：Windows 10/11 x64，WebView2 Runtime，NSIS 产物按 `currentUser` 安装；依赖最小化（不引入前端 `fs` 权限，不引入 SQLite 插件）。
- **风险与防线**：
  1. **穿透后切不回来** → 穿透切换唯一实现在 Rust（`window::set_passthrough`），UI/快捷键/托盘都调它；穿透绝不禁用/隐藏托盘与全局快捷键；若快捷键被其他软件占用注册失败，托盘与 UI 仍可退出穿透，并在日志中记录。
  2. **`user-data` 不可写（如 exe 放在 `C:\Program Files`）** → 所有写入返回结构化错误给前端展示提示；不 panic；NSIS 默认 `currentUser` 装到 `%LOCALAPPDATA%\Programs\LabelToDo`（可写）；README 说明便携目录不要放系统保护目录。
  3. **JSON 写入中断/损坏** → 原子写（`.tmp` → 替换，replace 失败时保留 `.bak`/旧文件不被半截覆盖）；启动解析失败将坏文件改名备份后以默认值启动并提示。
  4. **多屏/DPI 变化导致窗口落在屏幕外** → 启动时按物理坐标校验矩形与所有显示器虚拟桌面交集；不可见时回主显示器居中。
  5. **穿透后误触编辑/状态不一致** → 进入穿透顺序：先通知前端只读（emit）并隐藏输入控件 → 再设置 `ignore_cursor_events(true)`；退出顺序：先 `ignore_cursor_events(false)` → 再通知前端恢复可交互；前端启动与窗口 `focus` 时调用 `get_passthrough` 校对。
  6. **普通态透明窗口黑底/圆角残影** → 保持 `html/body/#root` 全透明，颜色仅在 `.card` 容器上；窗口配置 `transparent: true, decorations: false, shadow: false`；改样式后必须真机目视验收。

## 4. 正常、异常及适用的取消与恢复流程

### 4.1 启动流程
1. Rust `setup`：解析 `user-data/` 目录并加载 `todos.json` / `settings.json`（不存在用默认值；损坏则备份改名并记录启动提示标志）→ 放入 `AppState` 缓存。
2. 应用上次保存的窗口位置/尺寸（若不可见则回主屏默认位置），`alwaysOnTop` 按 settings（默认 true），穿透状态强制 `false`。
3. 注册托盘菜单、全局快捷键（捕获注册失败返回给前端提示）。
4. 前端挂载调用 `load_state` 获取 `{ tasks, settings, startupNotice }`；若有损坏提示则以一次性 toast 展示。

### 4.2 待办编辑与持久化
- 前端 `useTasks` 持有 `tasks` 状态；用户操作后立即更新 UI，300ms 防抖调用 `save_tasks(tasks)`；成功后无提示；失败时保留内存数据并在卡片顶部显示错误条（如“保存失败：无法写入 user-data”）。
- 新增：输入框回车/点击添加，`text.trim()` 为空不新增；新建 `id` 在 Rust 生成（UUID v4），`createdAt/updatedAt` 为 Unix 毫秒。
- 勾选/编辑/删除/拖拽排序后同样防抖保存整个 `tasks` 数组；排序即数组顺序。
- 窗口移动/缩放：监听 `tauri://move`/`tauri://resize`，500ms 防抖调用 `save_settings`（只更新位置尺寸，不覆盖 `tasks`）。
- 退出：托盘“退出”触发前同步 flush 一次当前内存态（防抖尚未写入的改动），再 `app.exit(0)`。

### 4.3 穿透模式切换
```
进入穿透（UI按钮/快捷键/托盘）:
  window::set_passthrough(app, true)
    1) 若窗口隐藏则 show() 并 set_focus()
    2) emit_to("main", "passthrough-changed", true)
    3) main_window.set_ignore_cursor_events(true)
    4) state.passthrough = true; 更新托盘菜单文案为“退出穿透模式”
退出穿透:
  window::set_passthrough(app, false)
    1) main_window.set_ignore_cursor_events(false)
    2) emit_to("main", "passthrough-changed", false)
    3) state.passthrough = false; 更新托盘菜单文案为“进入穿透模式”
```
- 任一步设置 `set_ignore_cursor_events` 失败则回滚状态并以错误返回，不置为穿透。
- 前端收到 `true`：切换 `.passthrough` 样式（背景 `rgba(18,22,30,0.30)`、文字 `#f3f5f8` 不透明带阴影、隐藏输入框/按钮/拖拽手柄，禁用交互），并停止任何正在进行的编辑态（未提交的编辑失焦取消或保留已输入文本？约定：进入穿透前若在编辑中，先以当前输入提交保存，避免输入丢失）。
- 隐藏到托盘：点卡片 `×` 仅 `window.hide()`，不退出进程；托盘左键切换显示/隐藏，显示时 `show()`、`set_focus()`。
- `Ctrl+Alt+N`：非穿透时 `show()`+`set_focus()` 并聚焦新增输入框；穿透时先调用同一 `set_passthrough(false)` 再聚焦输入框（D3 推荐；若用户要求穿透中无响应，实施前修改）。
- 托盘菜单项：`显示/隐藏卡片`、`进入穿透模式/退出穿透模式`、`置顶（勾选）`、`退出`。

### 4.4 取消、失败与恢复
- 创建/编辑任务取消：点击取消或按 `Esc` 恢复原文本，不触发保存。
- 保存失败：错误条持续显示直到下一次保存成功；重新保存成功后清除错误条；不丢弃内存中任务。
- 写入过程崩溃：`.tmp` 可能残留；下次写入覆盖残留 `.tmp`；原目标 JSON 保持上一次完整版本。`*.corrupt-*.json` 保留供用户手动恢复。
- 快捷键注册失败：记录到 `startupNotice` 并在界面提示，托盘与按钮仍可完成穿透切换。

## 5. 修改位置、复用能力和责任边界

### 5.1 Cargo workspace 与 Rust 模块

```
Cargo.toml                         # workspace: src-tauri + crates/core
crates/core/Cargo.toml             # labeltodo-core：serde、serde_json、uuid(v4)
crates/core/src/
  lib.rs                           # pub mod model; pub mod rules;
  model.rs                         # Task, Settings, Position, Size, Shortcuts, 文件封套
  rules.rs                         # 校验：空白文本、最大长度(2000 字符)、重排索引、默认值
src-tauri/Cargo.toml               # + uuid = { version = "1", features = ["v4"] }（或在 core 生成 id）
src-tauri/src/
  main.rs                          # 不变
  lib.rs                           # Builder：manage(AppState)、invoke_handler、setup(init storage/window/shortcut/tray)、on_window_event(CloseRequested -> hide)
  commands/mod.rs                  # 注册 8 个 command
  commands/tasks.rs                # load_state, save_tasks
  commands/settings.rs             # save_settings, set_always_on_top, get_passthrough? (放 window.rs)
  commands/window.rs               # set_passthrough, get_passthrough
  storage/mod.rs                   # Storage struct: dir(), load_tasks(), load_settings(), save_tasks(), save_settings(), atomic_write()
  window/mod.rs                    # AppState{ tasks, settings, passthrough }, set_passthrough(), toggle_passthrough(), set_always_on_top(), init_tray(), init_shortcuts(), restore_position(), validate_rect_on_screens()
```

- 数据模型放 `labeltodo-core`（纯类型、serde、校验/默认值），`src-tauri/src` 仅负责 Tauri/文件 I/O/窗口系统调用；`src-tauri` 以 path 依赖使用 `labeltodo-core`。
- 目录职责更新对应各目录 README（实施 S1–S4 时同步更新 `crates/core/README.md`、`src-tauri/src/*/README.md`、`src/*/README.md`）。

### 5.2 数据文件格式（`user-data/`，UTF-8 JSON，`version: 1`）

`user-data/todos.json`：
```json
{
  "version": 1,
  "tasks": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "text": "下午三点发周报",
      "completed": false,
      "createdAt": 1767000000000,
      "updatedAt": 1767000000000
    }
  ]
}
```
- 字段约束：`id` 非空唯一字符串；`text` 去除首尾空白后长度 1..=2000；`completed` 布尔；时间戳 `i64` Unix 毫秒。
- 读取容错：`tasks` 按文件顺序加载；若 `version` 非 1 或 JSON 解析失败 → 按损坏流程备份原文件后使用空列表默认值并提示。

`user-data/settings.json`：
```json
{
  "version": 1,
  "alwaysOnTop": true,
  "opacity": 0.85,
  "passthroughOpacity": 0.3,
  "position": { "x": 120, "y": 120 },
  "size": { "width": 320, "height": 420 },
  "shortcuts": { "togglePassthrough": "Ctrl+Alt+G", "newTask": "Ctrl+Alt+N" },
  "positionSet": true
}
```
- `position` 为物理像素坐标，`size` 为物理像素；`positionSet: false` 表示首次启动由窗口默认/居中定位，不回写显式坐标前不视为有效位置。
- 运行时状态 `passthrough` **不写入** `settings.json`（每次启动为 `false`）。

### 5.3 IPC 接口契约（`invoke`，参数/返回值字段均为 camelCase）

| Command | 入参 | 返回 | 职责 |
|---|---|---|---|
| `load_state` | 无 | `{ tasks: Task[], settings: Settings, startupNotice: string \| null }` | 返回启动缓存；`startupNotice` 用于损坏文件/快捷键失败提示 |
| `save_tasks` | `{ tasks: Task[] }` | `Result<(), string>` | `labeltodo-core` 校验每条任务；更新 `AppState.tasks`；原子写 `todos.json`（写失败不更新内存成功状态并向返回错误） |
| `save_settings` | `{ settings: Settings }` | `Result<(), string>` | 校验并原子写 `settings.json`；同步更新 `AppState.settings` |
| `set_passthrough` | `{ enabled: boolean }` | `Result<boolean, string>` | 调用 `window::set_passthrough`，返回最新穿透状态 |
| `get_passthrough` | 无 | `boolean` | 返回运行时 `AppState.passthrough` |
| `set_always_on_top` | `{ enabled: boolean }` | `Result<(), string>` | 设置窗口置顶、更新 `settings.alwaysOnTop` 并写盘 |

- 事件：`passthrough-changed` payload `boolean`，仅在状态实际变化时 emit 给 `main` 窗口。
- 所有字符串错误为面向用户的中文短句，不包含内部路径/堆栈细节（详细错误 `eprintln!` 到 stderr）。

### 5.4 前端结构

```
src/
  main.tsx                         # 入口（已存在）
  App.tsx                          # 组装 hooks 与 components；根据 passthrough 渲染只读/编辑视图
  styles.css                       # 透明基线 + 卡片普通/穿透样式 + 错误条/toast
  types/index.ts                   # Task, Settings, LoadStateResult, Position, Size, Shortcuts
  hooks/useTasks.ts                # load_state、CRUD、拖拽重排、300ms 防抖 save_tasks、error 状态
  hooks/usePassthrough.ts          # passthrough 状态、事件订阅、set_passthrough/get_passthrough、readonly 切换
  hooks/useWindowSettings.ts       # 监听 move/resize 防抖保存、alwaysOnTop 切换
  components/TitleBar.tsx          # 拖拽区 + 置顶按钮 + 穿透按钮 + 关闭(隐藏)按钮
  components/TaskList.tsx          # @dnd-kit SortableContext 列表
  components/TaskItem.tsx          # 复选框、文本/双击编辑(Esc 取消, Enter/失焦提交)、删除、拖拽手柄
  utils/index.ts                   # 纯函数（去空白、按 id 重排、判断顺序变化等）
```

### 5.5 前端 → Tauri 权限

- 沿用 `src-tauri/capabilities/default.json`；不新增 `fs` 权限（所有文件读写经 Rust commands）。
- 补充/核对所需 `core:event:default`（或 `core:default` 已含事件监听权限）；若前端监听 `tauri://move`/`tauri://resize` 需要 `core:window:allow-on-moved` 等，优先改为 Rust 侧监听 `on_window_event` 再由 Rust 直接保存设置，减少前端权限（优选 Rust 监听 + 仅前端发 `save_settings`，若前端不直接监听窗口事件则无需加权限）。

### 5.6 复用与参照（不复制代码）

- 参考 `third_party/LiteNote` 的 Tauri 2 窗口透明/无边框配置、`tauri-plugin-global-shortcut` 注册方式与托盘构建思路；
- 参考 `third_party/widget-rs` 的置顶/点击穿透/多屏位置逻辑的产品行为；
- 不复制 `PaperTodo`（PolyForm Noncommercial）任何代码/文案/资源。

## 6. 可行路线、取舍、风险与回退

- 路线已定：Tauri 2 + React/TS；持久化用 Rust `serde_json` 原子写；IPC 用 Tauri commands；不使用 `tauri-plugin-fs` / `tauri-plugin-store` / SQLite。
- 取舍：
  1. 不引入前端 fs 插件 → 减少能力面和路径白名单复杂度，代价是所有读写要经 IPC（本应用频率低，可接受）。
  2. 领域模型放 `crates/core` → 可脱离 Tauri 单测与未来复用，代价是多维护一层 crate（规模小）。
  3. 拖动排序用 `@dnd-kit`（已在 package.json）→ 交互成熟、支持键盘/指针，代价是 bundle 稍大（可接受）。
  4. 退出走托盘 + 关闭按钮隐藏 → 符合桌面便签常驻习惯；写清用户如何真正退出，避免“关不掉”的困惑。
- 回退：每次实施按 S1–S4 各自独立可编译/可回退；所有改动在 Git 历史中；数据格式带 `version` 字段，后续升级按版本迁移，不直接覆盖旧文件；破坏性修复/格式不兼容改变须重新确认。

## 7. 实施顺序、预期结果和验收场景（确认后按此执行）

| 步骤 | 范围与文件 | 交付后的可观察结果 | 验证命令/方式 |
|---|---|---|---|
| S1 | `crates/core/src/{lib,model,rules}.rs`；`src-tauri/src/storage/{mod,paths,atomic}.rs`；`src-tauri/src/commands/{mod,tasks,settings}.rs`；`src-tauri/src/lib.rs` 接线 | Rust 侧可加载/校验/原子保存 `todos.json`、`settings.json`；损坏 JSON 被备份改名并以默认值启动；`startupNotice` 可见 | `cargo test -p labeltodo-core`（如有核心校验用例）、`cargo check --workspace`、临时目录验证损坏/保存路径（测试脚本放 `/tmp` 不残留仓库） |
| S2 | `src-tauri/src/window/{mod,passthrough,position,tray,shortcuts}.rs`；`src-tauri/src/commands/window.rs`；`src-tauri/src/lib.rs` 的 `setup` 与 `on_window_event`；`capabilities` 补权限（如有） | 应用启动创建托盘菜单、注册 `Ctrl+Alt+G`/`Ctrl+Alt+N`；`set_passthrough` 正确切换 `ignore_cursor_events` 并 emit 事件；窗口位置/尺寸恢复；`×` 隐藏到托盘不退出 | `cargo check --workspace`；真机按 V2/V3 拖动/托盘/快捷键路径检查；穿透时用记事本确认点击穿透 |
| S3 | `src/types/index.ts`、`src/hooks/useTasks.ts`、`src/hooks/useWindowSettings.ts`、`src/components/{TitleBar,TaskList,TaskItem}.tsx`、`src/utils/index.ts`、`src/styles.css`、`src/App.tsx`（非穿透视图） | 可新增/编辑/勾选/删除/拖拽排序任务，防抖保存；卡片可拖动、调整大小并记住位置尺寸；重启数据一致 | `pnpm build`（tsc 严格模式 + vite）；按 V1 真机操作验收并重启核对 |
| S4 | `src/hooks/usePassthrough.ts`、`src/App.tsx`（穿透只读视图/错误条/启动提示 toast）、`src/styles.css`（穿透样式）、`src/components` 只读适配；NSIS 配置与 `LICENSE` 打包验证 | 穿透模式只读、点击穿透、快捷键/托盘切回；保存失败提示；`pnpm tauri build` 产出安装包与 release 可执行文件，便携复制运行写入同级 `user-data/` | `pnpm build`、`pnpm tauri build`、`python -B scripts/check_readmes.py`；按 V2–V5 真机逐项验收并记录到 `docs/changes/` |

- 实施每一步完成后同步更新对应目录 `README.md`（实际文件/接口/命令变化）与 `docs/changes/YYYY-MM-DD-mvp-implementation.md` 的实测证据，再进入下一步。
- 每步结束向用户汇报：改动文件、实际运行命令与输出、已通过验收编号、未验证/受阻项；不提前宣称完成。

## 8. 修订历史、待决定项与逐项状态

- **待决定项（请确认，未回复则按推荐默认实施）**：
  1. D3 穿透中按 `Ctrl+Alt+N`：推荐**自动退出穿透并聚焦输入框**（另一选择：穿透中完全无响应）。
  2. D4 卡片 `×` 按钮：推荐**隐藏到托盘**（不退出进程）；退出仅走托盘“退出”。
  3. D5 普通态透明度固定 0.85、穿透态固定 0.30（不做设置界面滑块）；若需可调滑块，MVP 增加工作量。
  4. S4 打包验证是否在本次 MVP 内完成 `pnpm tauri build` 实跑（推荐：是，对应 V5）。
- **修订历史**：
  - v1：初版草案（需求/范围/粗略接口/S1–S4 概述）。
  - v2（本版）：补齐 `crates/core` 与 Rust 模块划分、数据文件格式与 IPC 契约、托盘/快捷键/穿透/关闭显隐流程、错误与损坏恢复、逐项验收步骤；修正 workspace 化后构建产物路径；补充待决定项确认清单。**业务代码仍未实施。**
- **逐项状态**：V1–V5 = 未开始（待本草稿确认）；文档结构（R9）已完成。

## 9. 后续实施和数据证据定位

- 确认本草稿后：按 §7 的 S1 → S4 顺序实施，业务代码改动限定在 `docs/baseline/mvp-requirements.json` 的 `paths.allowedInMvpImplementation` 范围内；不修改 `project-development/` 与 `third_party/`。
- 实施证据：每次验证的命令、输出摘要与真机操作结果写入 `docs/changes/YYYY-MM-DD-mvp-implementation.md`；验收编号对照 §2.4。
- 数据证据：开发调试运行的 `user-data/todos.json`、`user-data/settings.json` 位于仓库根 `user-data/`（已 `.gitignore`）；正式便携运行位于可执行文件同目录 `user-data/`。
