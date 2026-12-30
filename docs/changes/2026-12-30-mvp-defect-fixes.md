# 实际变更 · MVP 缺陷修复与数据保全

## 日期、版本、基线和原有改动

- 日期：2026-12-30；基线：`main` 分支 `c3ab5fd`（工作区干净，已推送的 MVP 实现）。
- 变更性质：同范围缺陷修复与文档纠偏，不扩展 MVP 功能，不改变 `todos.json` / `settings.json` 的 `version: 1` 格式。
- 关联记录：[问题与排障 · MVP 数据保全与窗口交互缺陷复查](../incidents/2026-12-30-mvp-data-safety-and-window-state.md)、[MVP 主草案](../proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md)（本次复查对应 v3）。

## 关联问题、方案与确认范围

- 依据用户此前的 MVP 确认范围（`docs/baseline/mvp-requirements.json`）做回归审计与修复，未新增功能或改变默认参数。
- 修复原则：
  1. 无法保全的原文件不覆盖；
  2. 待办保存成功才允许退出；
  3. 模式切换/编辑路径统一收口，避免只读树丢弃输入；
  4. 设置与几何写入串行化，托盘/按钮/快捷键行为一致；
  5. 托盘不可用时降级到可退出、可看见的普通窗口，不进入无法恢复的穿透态。

## 实际文件、行为前后和原因

### 存储与恢复（`src-tauri/src/storage/mod.rs`、`src-tauri/src/commands/tasks.rs`、`crates/core/src/model.rs`）

- 之前：读取使用 `read_to_string`，非法 UTF-8 被当作读取失败；读取失败或损坏备份失败只加提示，之后仍可 `save_tasks`/`save_settings` 覆盖原文件；`load_all` 无法区分两个文件的写入状态。
- 之后：
  - `Storage::from_env()` 直接返回 `(Storage, LoadedData)`；`load_file` 以字节读取并 `serde_json::from_slice` 解析，坏 UTF-8 进入损坏备份流程，把原字节完整改名到 `<name>.corrupt-<毫秒>.json`。
  - 每个文件独立记录 `tasks_writable` / `settings_writable`：文件不存在或成功备份后为可写；读取失败或备份改名失败时锁定本次运行的该文件写入，`save_*` 返回中文错误，原文件保持不动；待办与设置互不阻塞。
  - `LoadState` 新增 `tasksWritable`、`trayAvailable` 字段；任务写盘在 `AppState.tasks` 互斥锁内完成（串行化所有任务保存）。
  - `save_tasks` 命令改为 `async`，避免磁盘 I/O 占用主线程事件循环。

### 退出与崩溃安全（`src-tauri/src/window/tray.rs`、`position.rs`、`commands/window.rs`、`src/hooks/useTasks.ts`、`src/App.tsx`）

- 之前：托盘退出设 `exiting=true`、emit `flush-before-exit`，350ms 后强制 `app.exit(0)`；前端另起 `invoke("save_tasks")` 绕过保存链且吞错；退出时几何保存重复；前端任务加载失败后仍可修改空列表。
- 之后：
  - 托盘“退出”/无托盘关闭发送 `exit-requested` 事件；前端监听后先 blur 活动输入触发编辑提交，调用 `finishExit()` 在串行保存链上 `flushSave()`，再把 `saved: boolean` 传给 `finish_exit`。
  - `finish_exit(true)` 才设置 `exiting`、flush 几何并 `app.exit(0)`；`finish_exit(false)` 保持进程运行，必要时退出穿透/显示并聚焦窗口，错误条保留待办修改并允许再次退出重试。隐藏窗口仍能收到事件并保存（已实测）。
  - `useTasks` 提供 `canEdit`（由 `tasksWritable` 控制）：未加载完成或文件受保护时禁用新建/编辑/勾选/删除/拖拽；`commitTasks` 串行保存并返回成功与否。
  - 删除了丢弃信息的 `flush-before-exit` 事件与固定 350ms 延迟。

### 穿透只读与编辑保留（`src/App.tsx`、`src/components/TaskItem.tsx`、`src-tauri/src/window/passthrough.rs`）

- 之前：进入穿透只 blur 新建输入框；`TaskItem` 在 `passthrough` 变真时直接取消编辑；没有托盘时也能进入穿透；IME 组合期间 `Escape` 会清空输入。
- 之后：
  - 所有进入穿透入口在事件回调中调用 `finishActiveInput()`（blur 当前任意 input）并 `flushSave()`；`TaskItem` 的 `onBlur`/`Enter` 用输入框当前值提交，随后只读树展示已提交文本；新建输入框草稿保存在 React 状态中，退出穿透后恢复。
  - `TaskItem` 与 `App` 的 `Escape`/`Enter` 均在 `isComposing || composingRef || keyCode===229` 时直接返回，组合输入期间不取消也不提交。
  - 托盘不存在时 `set_passthrough(true)` 返回错误，禁止进入无法恢复的穿透态。

### 置顶、托盘与窗口几何（`src-tauri/src/window/tray.rs`、`position.rs`、`commands/settings.rs`、`src/hooks/useWindowSettings.ts`、`src/App.tsx`、`src/components/TitleBar.tsx`）

- 之前：托盘置顶直接写快照且不通知前端；几何防抖线程释放锁后写旧快照，可能覆盖较新的 `alwaysOnTop`；`toggle_window_visibility` 仅在“可见且聚焦”时隐藏；托盘创建失败时窗口保持 `skipTaskbar` 且 `×` 仍尝试隐藏；托盘置顶/几何写盘失败不提示前端；前端按钮调用 `set_always_on_top` 并自行拼装本地 settings。
- 之后：
  - 新增统一入口 `window::tray::toggle_always_on_top`（前端 `toggle_always_on_top` 命令与托盘菜单共用）：在 `AppState.inner` 锁内切换窗口置顶、更新内存、调用 `position::save_settings` 写盘、同步托盘勾选并 emit `always-on-top-changed`；写盘错误通过 `settings-save-error` 事件展示。
  - 几何保存改为单个防抖任务：`Moved`/`Resized` 只更新受锁保护的 `settings` 与 `geometry_deadline`，到期后在同一把 `inner` 锁内写当前完整设置；`flush_geometry` 取消待触发任务后写当前几何。所有设置写入均在 `inner` 锁内完成，消除旧快照覆盖。
  - `toggle_window_visibility` 在窗口可见时隐藏、不可见时显示并聚焦；托盘创建失败时恢复任务栏显示（`set_skip_taskbar(false)`），`close_card` 与系统关闭请求直接请求退出，并在界面提示“系统托盘不可用：关闭卡片将退出应用，穿透只读暂不可用”。
  - `TitleBar` 的置顶状态改由后端 `always-on-top-changed` 事件驱动；`×` 改调 `close_card` 命令（有托盘隐藏、无托盘请求退出）。

### 文档同步

- 更新根 README、`docs/` 索引、主草案至 v3、各模块 README 与测试/类型说明，使其与当前实现一致。
- 在 2026-12-29 验收记录中标注了两处不成立的通过结论（拖拽重排、托盘左键恢复），保留原始记录不删除。

## 兼容、升级及恢复

- 数据文件格式未变（`version: 1`）；已有 `todos.json`/`settings.json` 可直接读取，无需迁移。
- 内部 IPC 契约变化（仅本应用前端使用，无外部消费者）：移除 `save_settings`/`set_always_on_top`，新增 `toggle_always_on_top`、`close_card`、`finish_exit`；`LoadState` 增加 `tasksWritable`、`trayAvailable`；`flush-before-exit` 事件由 `exit-requested` + `finish_exit(saved)` 确认替代，新增 `always-on-top-changed`、`settings-save-error` 事件。
- 恢复：损坏文件仍按原名改名为 `<name>.corrupt-<时间戳>.json` 保留原字节；若无法读取或备份，本次运行锁定该文件写入，用户修复/解除占用后重启即可；备份文件可手动改回原名恢复。

## 验收编号、环境、命令、实测与结果

环境：Windows 10.0.19045 x64（宿主任务栏隐藏）、Rust 1.100.0 MSVC 2022、WebView2 159、Node 26.13.1、pnpm 12.23.0。均为修复后代码实测。

| 检查 | 命令/方式 | 结果 |
|---|---|---|
| 恢复失败回归（修复前红、修复后绿） | `cargo test -p labeltodo --lib storage::tests` | 修复前 3 失败（坏 UTF-8 未备份、读取失败后仍可覆盖、备份失败后仍可覆盖）；修复后通过 |
| 全部 Rust 单元测试 | `cargo test --workspace` | 通过：10 个测试（`labeltodo-core` 6 + `labeltodo` 存储 4） |
| 严格静态检查 | `cargo clippy --workspace --all-targets -- -D warnings` | 通过（0 warning） |
| 前端类型与构建 | `pnpm build` | 通过（`tsc && vite build`） |
| 发布构建与打包 | `pnpm tauri build` | 通过：`target/release/labeltodo.exe`（9,456,640 字节）、`target/release/bundle/nsis/LabelToDo_0.1.0_x64-setup.exe`（2,101,861 字节，2.00 MiB），构建警告仅 bundle identifier 以 `.app` 结尾 |
| 发布版便携运行与安装包复查 | 复制 release exe 到临时目录；NSIS `/S /D=` 安装到临时目录；真实键盘输入 + 托盘菜单退出 | 通过：便携版写入 `['PortableFixedOK']`、安装版写入 `['InstalledFixedOK']`，均在 exe 同目录创建 `user-data/todos.json`；托盘菜单退出进程；`%APPDATA%/dev.labeltodo.app/user-data` 未创建；临时目录已清理 |
| 桌面端到端交互（隔离 `LABELTODO_DATA_DIR` 与 WebView 目录，真实键盘/鼠标/托盘原生菜单） | 临时脚本 `$TEMP/labeltodo-audit-smoke.py fixed`（不写入仓库），配合临时 `--config` 为调试版 WebView 打开 CDP 端口（未写入 `tauri.conf.json` 与发布版） | 11 项全部通过：① `Ctrl+Alt+G` 提交当前行编辑并进入原生 `WS_EX_TRANSPARENT`，文本已保存；② `Ctrl+Alt+N` 退出穿透并聚焦新建输入框；③ 托盘“窗口置顶”切换原生置顶标志与标题按钮状态；④ 托盘进入穿透提交编辑，托盘“退出穿透模式”恢复；⑤ 真实鼠标按住标题栏拖动、拖动 `.resize-se` 调整尺寸，`settings.json` 位置/尺寸/置顶状态一致；⑥ 真实鼠标拖动排序：`['Saved from tray','Second','Third'] -> ['Second','Third','Saved from tray']`，UI 与 `todos.json` 一致；⑦ 新建框组合输入期间 `Escape` 保留草稿；⑧ 锁定 `todos.json` 后退出保持进程打开并显示错误，解除锁定后重试编辑并退出，最新文本落盘；⑨ 重启后顺序保留且默认非穿透；⑩ `×` 隐藏窗口后托盘“显示 / 隐藏卡片”恢复，隐藏状态下新增任务并由托盘退出成功落盘；⑪ 坏字节 `todos.json` 启动时原字节完整备份为 `todos.corrupt-*.json`、界面显示提示。 |
| 目录 README 与文档链接 | `python -B scripts/check_readmes.py`；现行 Markdown 相对链接扫描（跳过代码块、`third_party/`、`project-development/` 与历史归档） | 通过：31 个目录的类型 README 与草案归档规则合规；63 个相对链接 0 断链 |

## 适用时记录批次、产物摘要与数据位置

- 产物位于 `target/release/`（已 gitignore）；本次未提交、未推送。
- 测试数据全部位于系统临时目录并已清理，未触碰真实 `user-data/`。

## 未验证项、原批失败与补跑、影响和后续动作

- 未验证（主草案保持 `03-待验证` 的原因）：
  1. **真实中文输入法**逐键拼音、空格选词、回车确认上屏不提前提交（本轮仅用 DOM/合成事件覆盖组合输入守卫）。
  2. **系统托盘图标左键单击**：宿主任务栏隐藏，无法用真实 shell 左键点击验证；已验证同一函数路径的托盘菜单“显示 / 隐藏卡片”与 `×` 隐藏。该限制与 2026-12-29 一致。
  3. **多显示器不同 DPI** 下的恢复/回退（未接第二显示器）。
  4. **真实点击穿透到记事本**：2026-12-29 已用记事本观察到点击穿透；本轮验证了 `WS_EX_TRANSPARENT` 的进入/退出与只读树，未重新打开记事本复测点击穿透。
- 原验收记录更正：`docs/changes/2026-12-29-mvp-implementation.md` 中“拖拽排序通过”被本轮真实鼠标拖拽重排结果替代；“托盘左键可恢复显示”标注为未独立验证。历史原始观察保留在该记录中。
- 后续：补完上述人工项后可将主草案移至 `04-已实施`；本次修复提交与推送需另行授权（未执行）。

## 交付状态与适用的构建或发布记录

- 状态：修复完成并已本地复测；代码与文档改动停留在工作区（未提交、未推送）；调试版与发布版均已按当前源码重新构建。发布/升级仅在后续获得提交推送授权后决定。
- 提交清单（获授权后建议）：`src-tauri/src/*`、`src/*`、`crates/core/src/model.rs`、`docs/*`、`README.md`、`crates/README.md`、`crates/core/{README.md,src/README.md}`、`src/README.md` 及其子目录 README、`tests/README.md`。
