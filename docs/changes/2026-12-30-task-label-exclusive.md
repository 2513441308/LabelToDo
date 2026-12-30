# 实际变更 · 任务标签与主卡片互斥、移除主卡片贴边隐藏与拖出飞行动画

> **历史记录。** 任务互斥与主卡片不贴边的决定仍有效；下文飞入动画、源行矩形参数和旧窗口命名已被[跟手预览与贴边动画修复](2026-12-30-row-drag-smoothness.md)替代。保留原验收结果供追溯，不作为当前行为的证据。

## 日期、版本、基线和原有改动

- 日期：2026-12-30；基线：`dd611db`（独立任务标签窗口、6 种吊牌样式、日志与另存为；其中 `4f4c124` 引入了“每条任务自动建标签窗口”和“主卡片贴边最小化”）。
- 变更性质：用户贴图反馈修正：同一任务不能同时出现在主卡片和独立标签窗口；拖出主卡片后应在主卡片消失、拖回才恢复；主卡片不得隐藏/折叠到屏幕边界；拖出标签时动画不够丝滑需要优化。

## 关联问题、方案与确认范围

- 用户反馈原文：任务标签拖出后仍在主卡片里，应与主卡片互斥；主卡片不能隐藏到边界；拖出来的时候动画不够丝滑。
- 方案决定：
  1. `TaskLabel` 新增持久化字段 `detached`（默认 `false`）。主卡片只渲染 `!detached` 的任务；后端仅对 `detached=true` 的任务创建独立标签窗口。旧数据缺 `detached` 按 `false` 处理并清理残留位置/吸附/折叠字段（新版本启动后所有旧任务回到主卡片，不再自动生成重复标签窗口）。
  2. 拖出：按住主卡片任务行左侧 `⠿` 拖出窗口外松开 → 前端乐观把行从主卡片隐藏 → 异步调用 `detach_task_label`；后端通过系统光标位置计算落点（居中、夹紧工作区、与已有标签窗口自动错开防重叠），保存 `detached=true` 与位置并创建标签窗口。标签显示全局序号（按完整任务列表顺序）、正文、改色盘、`↩` 回主卡片、`−` 折叠按钮。
  3. 拖回：独立标签窗口拖动结束 `finish_label_move` 优先判断窗口中心是否落入主窗口可见区域（向外扩 8px）→ 是则 `attach_task` 清除 `detached/position/dockEdge/collapsed`、销毁标签窗口、emit `tasks-updated`，主卡片行恢复；点吊牌 `↩` 调用 `attach_task_label` 执行同样流程。主卡片与标签窗口不会同时存在同一任务。
  4. 主卡片移除贴边最小化：删除标题栏 `−` 按钮、`panel.rs`、`collapse_main_panel`/`expand_main_panel` 命令、`main-panel-collapsed` 事件、`AppState.panel_collapsed/panel_restore/panel_animating_until` 及折叠态穿透拦截；主卡片标题栏 `×` 仍只隐藏到托盘。
  5. 拖出动画优化：任务行拖出时把拖拽开始时的原始行矩形（`active.rect.current.initial`）传给后端；后端换算为屏幕物理坐标作为新标签窗口的入场起点，窗口从该行位置缓出飞至鼠标落点（230ms），同时标签页面 CSS `task-label-enter` 230ms 缩放淡入（0.55 → 1.04 → 1，opacity 0 → 1）；动画期间抑制移动事件回写，避免位置被吸附加时打断。
- 确认范围：仅修正上述交互与动画；保留吊牌颜色/6 种样式/四边吸附挂起/拖回/托盘/日志/另存为等既有功能。

## 实际文件、行为前后和原因

- **核心模型（`crates/core/src/{model,rules}.rs`）**：`TaskLabel` 增加 `detached: bool`（serde default）；`normalize_tasks` 对未拖出任务清空 `position/dockEdge/collapsed`，拖出任务保留位置与折叠状态。单元测试新增拖出状态保留/清理断言。
- **Rust 标签与窗口（`src-tauri/src/window/{labels,mod}.rs`、`commands/{labels,tasks}.rs`、`lib.rs`、`tray.rs`、`shortcuts.rs`、`passthrough.rs`）**：
  - `sync_label_windows` 只收集 `label.detached=true` 的任务；`detach_task` 按光标定位、与已有标签窗口错开并登记入场动画起点（`AppState.label_entrances`）；`attach_task` 清空状态并 `destroy()` 标签窗口；`drop_position`/`place_drop_position` 夹紧工作区；`finish_label_move` 增加主窗口命中检测优先拖回；创建新标签窗口时若存在入场起点则先置于起点、show 后调用 `animate_window_rect` 飞至落点（跳过重启用的延迟尺寸重设，避免与动画冲突）；`main_contains_point` 采用主窗口 `outer_position`/`outer_size` 外扩 8px。
  - 删除 `src-tauri/src/window/panel.rs`；`commands/labels.rs` 移除 `collapse_main_panel`/`expand_main_panel`，新增 `detach_task_label`（带可选的 `originX/Y/Width/Height`）与 `attach_task_label`；`lib.rs` 移除主窗口折叠/动画期间几何跳过判断与命令注册；`commands/tasks.rs` 新任务显式 `detached=false`。
- **前端（`src/{App.tsx,styles.css,types/index.ts,utils/index.ts,hooks/useTasks.ts,components/{TitleBar,TaskList,TaskItem,TaskLabelWindow}.tsx}`）**：
  - `App` 只把未拖出任务计入标题栏计数；移除 `panelCollapsed` 界面、“`待办 N`”贴边按钮与 `onMinimize`；`TitleBar` 移除 `−` 最小化按钮；`useWindowSettings` 移除 `main-panel-collapsed` 订阅与 `panelCollapsed`。
  - `TaskList` 过滤 `label.detached` 并按全局索引显示序号；拖拽结束计算最终指针位置，若在主窗口边界外则把任务行 `active.rect.current.initial` 传给 `onDetach`；全部任务拖出时提示“任务都在桌面标签中，拖回卡片即可恢复”。
  - `useTasks.detachTask` 乐观更新 `detached=true` 并带源矩形调用后端，失败回滚；`TaskItem` 行加 `data-task-id`，手柄提示可拖出；`TaskLabelWindow` 增加 `↩` 移回主卡片与调色盘（`set_task_color`），标题提示可拖回主卡片。
  - `styles.css` 加入 `task-label-enter` 入场动画（含 `prefers-reduced-motion` 降级）、标签内调色盘/返回按钮样式与全局尺寸调整；移除 `.panel-tab-card`/`.panel-tab-button`。
- **行为前后**：修复前所有任务自动生成标签窗口且主卡片仍显示全部任务、主卡片可缩成贴边标签、拖出时标签瞬间出现；修复后拖出才创建标签并从任务行平滑飞到落点、主卡片隐藏该行，拖回/点 `↩` 才恢复主卡片行，主卡片无贴边隐藏/最小化入口。

## 兼容、升级及恢复

- 旧 `todos.json`（无 `detached`）启动后 `detached=false`，旧残留的 `position/dockEdge/collapsed` 在读取规范化时清空；原颜色保留。
- 新字段向后不兼容旧版程序读取？旧版 serde 未识别字段默认忽略（`TaskLabel` 无 deny_unknown_fields），回退到旧版仍可读取任务与颜色；旧版本的自动窗口逻辑不属于本次范围。
- 无需数据迁移脚本；`settings.json` 格式不变。删除主面板最小化不需要迁移状态，旧版可能保存的原位置/尺寸仍由 `settings.json` 正常恢复。

## 验收编号、环境、命令、实测与结果

环境：Windows 10.0.19045 x64、Rust stable MSVC、WebView2 159.0.4402.78、Node 26.13.1、pnpm 12.23.0；隔离 `LABELTODO_DATA_DIR` + 独立 `WEBVIEW2_USER_DATA_FOLDER` + 调试配置，自定义快捷键 `Ctrl+Alt+Shift+F9/F10`，不触碰用户运行实例与真实 `user-data/`。

| 检查 | 命令/方式 | 结果 |
|---|---|---|
| Rust 单元测试 | `cargo test --workspace` | 通过：15 个测试（core 6 + labeltodo lib 9：storage 4、export 1、labels 4 含拖出状态规范化/落点夹紧/挂起尺寸/越界吸附） |
| 静态检查 | `cargo clippy --workspace --all-targets -- -D warnings` | 通过（0 warning） |
| 前端类型与构建 | `pnpm build` | 通过（`tsc && vite build`，52 modules） |
| 独占/拖回/序号/改色/吸附/重启完整 E2E（`$TEMP/labeltodo-detach-e2e.py`） | 真实鼠标拖拽行/标签窗口 + CDP 检查 DOM 与 JSON + Win32 窗口矩形 | 全部通过：旧数据 3 任务启动仅主卡片显示 3 行、无标签窗口、无最小化按钮/折叠样式；拖出第 2 行后主卡片剩 2 行、徽标 2、该行消失且标签显示全局序号 2；依次拖出 3 行后主卡片显示全拖出提示、徽标 0、3 个标签窗口互不重叠（y=460/561/633）且序号 1/2/3；标签内改色 `#ff0000` 同步 JSON/主题/填充；拖标签回主卡片后该行恢复、窗口关闭、JSON `detached=false` 且位置清空；点 `↩` 收回第 1 行；吸附顶部 46×54、单击展开 220×64、`−` 再折叠 46×54；重启后仅保留 t3 标签窗口（46×54 顶部折叠）、主卡片恢复 2 行且徽标 2、JSON 持久化 `detached/position/dockEdge/collapsed` 正确、无 `.notice-bar/.notice-text`、日志文件存在 |
| 拖出动画帧采样 | 拖出后按约 12ms 采样 Win32 窗口矩形与 CSS 计算样式 | 通过：标签窗口从原任务行位置飞到鼠标落点，采样位置平滑收敛（如 1282→1388→1436→1454→1482→1498→1506→1509→1510，y 410→415）；`task-label-enter` 动画 230ms、opacity/scale 过渡生效 |
| 旧回归脚本 | `$TEMP/labeltodo-audit-smoke-f9.py fixed`；`$TEMP/labeltodo-settings-e2e.py` | 通过：核心冒烟 12 项（保存失败退出保护、重排、托盘、隐藏/退出、损坏备份写日志等，界面无错误条）；设置面板 13 项（颜色/调色盘/透明度/深色主题/置顶/恢复默认/穿透/重启持久化/旧配置兼容） |
| 发布构建与冒烟 | `pnpm tauri build`；`$TEMP/labeltodo-release-smoke.py` | 通过：release exe 与 `LabelToDo_0.1.0_x64-setup.exe`（2.08 MiB）生成；便携版/安装版同目录 `user-data/todos.json` 写入 `PortableFixedOK`/`InstalledFixedOK`、托盘退出、NSIS 安装运行、临时目录清理全部 PASS |
| 目录 README 与文档链接 | `python -B scripts/check_readmes.py`；相对链接扫描 | 通过：32 个目录类型合规；文档相对链接 0 断链 |

## 未验证项、原批失败与补跑、影响和后续动作

- 真实多显示器不同 DPI 缩放下拖出起点换算仅在当前 2560×1080、100% 缩放验证；代码使用窗口 `inner_position` + `scale_factor` 换算。
- 系统级“按住拖出窗口”依赖 WebView2 鼠标捕获，已在当前环境实测可正常触发 `dragEnd`；其他 WebView2 版本/触控板未覆盖。
- 测试中曾发现终止测试进程后残留的测试专用 `msedgewebview2.exe` 占用 CDP 端口/同 profile 导致重启用例偶发超时；测试脚本改为 `taskkill /T` 杀进程树并等待端口释放，非产品缺陷。

## 交付状态与适用的构建或发布记录

- 状态：实现与隔离实例验证通过；变更提交并推送到 `origin/main`（提交说明见最终回复）。
- 发布构建/冒烟结果见最终交付记录（`pnpm tauri build` + `$TEMP/labeltodo-release-smoke.py`）。
