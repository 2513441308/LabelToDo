# 问题与排障 · MVP 数据保全与窗口交互缺陷复查

## 发生情况与影响

- 时间与版本：2026-12-30，基线为已推送的 MVP 提交 `c3ab5fd`（工作区初始干净）。
- 用户反馈：此前交付的文档存在过期内容，MVP 仍有缺陷。复查确认以下用户可见问题：
  1. `todos.json` / `settings.json` 不可读（如被占用、权限异常、坏 UTF-8）或损坏后改名备份失败时，应用仍以空数据运行并允许后续自动保存覆盖原文件，违反 V4“不静默覆盖唯一副本”。
  2. 托盘“退出”仅等待固定 350ms 就退出，且前端用独立 `invoke` 绕过保存队列；写盘失败或尚有编辑时进程直接退出，未落盘修改丢失。前端任务加载失败时仍可编辑一个未初始化的空列表。
  3. 按 `Ctrl+Alt+G` 或托盘进入穿透时只 blur 新建输入框，不提交正在编辑的待办行；只读树替换编辑树后未提交文本丢失（与草案“进入穿透先提交当前编辑”约定不符）。
  4. 托盘切换置顶后前端置顶按钮不更新；几何防抖线程按旧 `settings` 快照写盘，可能与托盘/按钮的置顶切换互相覆盖。
  5. 托盘创建失败时，穿透仍可进入而没有托盘恢复入口；点击 `×` 隐藏后无法找回窗口。托盘左键在窗口可见但未聚焦时执行“显示并聚焦”而非切换隐藏。
  6. 新建输入框 `Escape` 未检查 IME 组合输入，组合期间按 `Esc` 会清空草稿。
- 正常对照：能正常读取且可写的文件、保存成功时的退出、普通态双击编辑不切换模式、托盘可用时的置顶/显隐流程均正常。
- 验收记录失真：`docs/changes/2026-12-29-mvp-implementation.md` 将“派发 pointer 事件拖拽后顺序不变”的尝试标记为 V1 拖拽通过，并把未在真实系统托盘左键验证的恢复写成已通过，现已在该记录中标注更正。

## 首个分歧与原因验证

- 复现（修复前）：
  - 新增 `#[cfg(windows)]` 单元测试用独占/共享文件锁模拟 `todos.json` 读取失败、`settings.json` 损坏且改名失败、坏 UTF-8 字节损坏文件。修复前 `cargo test -p labeltodo --lib storage::tests` 运行 4 个测试，3 个失败：坏 UTF-8 未改名备份；读取失败后 `save_tasks` 仍成功覆盖；备份失败后 `save_settings` 仍成功覆盖。修复后同一组测试 4/4 通过。
  - 桌面端到端脚本（隔离 `LABELTODO_DATA_DIR` 与 WebView 用户目录）在修复版上验证 11 项场景，见变更记录；修复前源码可确认退出无保存回执、进入穿透只读树丢弃编辑态、托盘改置顶不通知前端等。
- 首个分歧与根因：
  - 存储：`fs::read_to_string` 把非法 UTF-8 归入“读取失败”分支，且所有读取/备份失败只写提示不阻止后续写盘；`Storage` 未记录每个文件的本次运行可写性。
  - 退出：`tray::request_exit` 固定 350ms 后 `app.exit(0)`，`useTasks` 用绕过 `savingChainRef` 的一次性 `invoke` 响应 `flush-before-exit` 且吞掉错误；`saved` 结果未回传；退出流程重复写两次几何。
  - 穿透：`App` 的 `onBeforeEnter` 只 blur 新建输入框；`TaskItem` 的编辑态在 `passthrough` 变为 `true` 时直接丢弃本地草稿。
  - 置顶/几何：托盘入口直接 `set_always_on_top` 写设置不 emit 给前端；`position` 线程释放 `inner` 锁后写盘，使用旧快照。
  - 托盘异常：`init_tray` 失败仅记录提示，窗口仍 `skipTaskbar` 且允许进入穿透；`toggle_window_visibility` 仅在“可见且聚焦”时隐藏。
  - IME：两个输入框的 `Escape` 分支位于组合输入保护之前。
- 漏检原因：现有存储测试只覆盖成功恢复，没有覆盖读取失败、备份失败与非法 UTF-8；退出与行编辑场景无自动化断言；旧验收把“事件派发未崩溃”当成“顺序已改变”的证据；托盘环境受限时用菜单路径替代了左键路径却未写明。

## 同类入口和成功样本核查

- 退出入口：托盘菜单“退出 LabelToDo”与无托盘时 `×` 统一走 `close_card`/`exit-requested` → 前端 `finishExit` → `finish_exit(saved)`；窗口隐藏、编辑中、文件被锁、保存失败重试、正常退出均已用真实进程验证。
- 穿透入口：全局快捷键 `Ctrl+Alt+G`、托盘“进入/退出穿透模式”、卡片 `👁` 按钮均调用 `window::passthrough::set_passthrough`；进入前前端执行 `finishActiveInput()` + `flushSave()`，只读树切换前提交当前行编辑。
- 置顶入口：前端按钮与托盘“窗口置顶”统一调用 `window::tray::toggle_always_on_top`，在 `AppState.inner` 锁内更新状态并调用 `position::save_settings` 写盘、更新托盘勾选并 emit `always-on-top-changed`；`schedule_geometry_save`/`flush_geometry` 也在同一锁内写盘。
- 文件写入：`todos.json` 通过 `AppState.tasks` 互斥锁串行写盘；`settings.json` 所有写入均持有 `AppState.inner` 锁；单写者保证 `.json.tmp` 不并发冲突。每个文件独立记录 `tasks_writable` / `settings_writable`，互不拖累。
- 正常样本：正常 JSON 往返、损坏文件改名备份、便携 exe 与 NSIS 安装版写入、托盘菜单真实弹出菜单项点击。

## 历史追溯

- 最早可证异常：2026-12-29 MVP 提交 `c3ab5fd` 即包含上述实现；同轮验收记录存在两处无充分证据的“通过”结论。
- 上一轮已独立观察到的行为仍保留为历史证据：记事本上覆盖卡片点击穿透并输出 `PENETRATED_INTO_NOTEPAD`、真实 `Ctrl+Alt+N` 退出穿透聚焦输入框、NSIS 安装到隔离路径后同目录写入任务 JSON。本条不把历史观察扩写为本轮未复测的路径。

## 应对方案与验收

- 立即止损（已实施）：存储加载发现不可读/备份失败时锁定对应文件在本次运行的写入；退出改为前端保存确认后由后端退出，保存失败保持窗口可交互并显示错误；进入穿透前提交活动编辑。
- 根因修复（已实施）：见 `docs/changes/2026-12-30-mvp-defect-fixes.md`；数据格式保持 `version: 1` 不变，无迁移。
- 预防（已实施）：保留并扩充 Rust 回归测试（含 Windows 文件锁与坏 UTF-8 字节）；用一次性隔离脚本验证 11 个桌面场景，覆盖退出失败重试、隐藏窗口退出、真实鼠标拖拽重排与标题栏拖动/缩放、托盘置顶与穿透。
- 自动化缺口与待验：真实中文输入法候选/上屏回车、系统托盘图标左键 shell 交互（当前宿主任务栏隐藏）、多显示器不同 DPI 仍待真机人工验证；`crates/core`/`src-tauri/src` 继续使用内联 Rust 测试，`tests/` 目录尚无独立测试文件。

## 实际变更与状态

- 主草案：[`docs/proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md`](../proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md)（v3，仍处待验证）。
- 变更与实测记录：[`docs/changes/2026-12-30-mvp-defect-fixes.md`](../changes/2026-12-30-mvp-defect-fixes.md)。
- 历史记录更正：[`docs/changes/2026-12-29-mvp-implementation.md`](../changes/2026-12-29-mvp-implementation.md)。
- 当前状态：缺陷已修复并在本机复测；代码改动未提交、未推送。
