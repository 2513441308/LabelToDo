# 实际变更 · 独立任务标签窗口、颜色、主面板贴边与标签样式

> **历史记录。** [后续互斥修复](2026-12-30-task-label-exclusive.md)取消了自动为每条任务创建标签及主卡片贴边最小化；最新[拖拽与贴边动画修复](2026-12-30-row-drag-smoothness.md)又替换了松手后的飞入动画。下文保留当时的行为与证据。

## 日期、版本、基线和原有改动

- 日期：2026-12-30；基线：`f9848fa`（日志与另存为已完成）。
- 变更性质：用户确认的新功能与交互修正：每条待办独立桌面吊牌标签、四边吸附挂起/动画、互不相同颜色与手动改色、主卡片集体标签样式、主面板贴边最小化、6 种标签样式。

## 关联问题、方案与确认范围

- 用户要求（逐轮确认）：每条任务一个独立桌面小窗口，可拖到屏幕四边自动吸附并折叠，只露序号头（`1`、`2`…，按当前列表顺序动态变化），单击序号头展开；状态持久化到 `todos.json`。标签自动分配互不相同颜色并可在主界面每条任务上手动改色。主面板可最小化为贴边大标签（如 `待办 3`），单击恢复，且不改变既有的不占任务栏行为。标签必须是吊牌造型而非普通圆角卡片，提供 6 种可选样式（默认经典吊牌）。用户贴图追加要求：主卡片内任务行也要是标签样式但需与独立拖出的吊牌区分（集体 vs 单个）；折叠时应按吸附位置竖挂/横挂并让箭头露出屏内（而非横着）；吸附与展开要有平滑小动画；拖动标签不能消失。
- 方案决定：独立标签窗口自动随任务创建/销毁；折叠头按吸附边朝向（上/下 46×54 竖挂、左/右 54×46 横挂），箭头指向屏幕内部；吸附/展开/主面板最小化使用约 170ms 缓出窗口动画；主卡片每行使用紧凑彩色切角序号牌 + 任务色淡底（集体标签），独立窗口使用带孔/绳圈/造型差异的完整吊牌 SVG（单个标签）。

## 实际文件、行为前后和原因

- **核心模型与规则**
  - `crates/core/src/model.rs`：新增 `TaskLabel { color, position, dockEdge, collapsed }`、`DockEdge`（`left/right/top/bottom`，serde lowercase）、`TASK_LABEL_COLORS`（12 色）、`TASK_LABEL_STYLES = ["classic","slant","ticket","ribbon","folded","pill"]`、`DEFAULT_LABEL_STYLE = "classic"`；`Task.label` 与 `Settings.label_style` 带 serde default。
  - `rules.rs`/`lib.rs`：`normalize_task_color`、`normalize_tasks` 补齐颜色/清理无吸附边的 collapsed；`sanitize_settings` 对未知 `label_style` 回退 `classic`；`new_task` 带 `TaskLabel::default()`；核心测试扩充到 6 个。
- **Rust 多窗口与主面板**
  - 新增 `src-tauri/src/window/labels.rs`：窗口名 `label-<任务ID字节hex>` 与解码、`sync_label_windows`（全局 `SYNC_LOCK` 串行防并发重复窗口；新任务窗口用空闲槽位避让已有标签；删除任务用 `destroy()` 强制关闭）、默认在卡片右侧纵向排列、`schedule_label_move` 220ms 防抖、`finish_label_move`（吸附阈值 24px，且越界拖动按距离 0 处理；否则夹紧回工作区并清吸附边）、`collapsed_tab_position`/`expanded_position` 按边计算尺寸、`collapse_label`/`expand_label`/`set_task_color`/`set_labels_visible`、`suppress_label_moves` 防动画移动事件回写；启动显示后延迟 80/240ms 重设折叠尺寸并抑制启动移动事件。
  - 新增 `src-tauri/src/commands/labels.rs`：`expand_task_label`、`collapse_task_label`、`set_task_color`、`collapse_main_panel`、`expand_main_panel`，注册到 `lib.rs`。
  - 新增 `src-tauri/src/window/panel.rs`：`collapse_main` 保存原位置/尺寸到 `AppState.panel_restore`，最近边缘缩为 96×40 贴边大标签并 emit `main-panel-collapsed(true)`；`expand_main` 动画恢复原位置/尺寸并 emit `false`；`expand_if_collapsed` 供新建快捷键先恢复主面板。
  - `window/mod.rs`：`AppState` 增加 `label_moves`、`panel_collapsed`、`panel_restore`、`panel_animating_until`，新增 `animate_window_rect`（12ms/帧缓出插值）与主窗口几何抑制方法；`lib.rs` 路由 `label-*` 的 `Moved`/`CloseRequested`，主窗口 `Moved`/`Resized` 在折叠或动画期间跳过保存。
  - `commands/tasks.rs`：`load_state`/`save_tasks` 改为 `async`（避免在 `run_on_main_thread` 闭包内创建 WebView 死锁），`save_tasks` 合并旧任务 `label` 保护后端标签状态，写盘后 emit `tasks-updated` 并同步标签窗口；`commands/settings.rs`：`save_appearance` 增加 `label_style` 参数并 emit `settings-updated`；`tray.rs`/`shortcuts.rs`/`passthrough.rs` 联动标签显隐、主面板展开与折叠态禁用穿透；`capabilities/default.json` 窗口权限扩大为 `["main", "label-*"]`。
- **前端**
  - 新增 `src/components/TagShape.tsx`（6 种吊牌 SVG：圆孔 evenodd 挖孔、绳圈、票券虚线、折角、丝带/胶囊/斜角轮廓）与 `TaskLabelWindow.tsx`（按窗口标签解码任务 ID；加载状态并订阅 `tasks-updated`/`settings-updated`；展开态拖动/折叠；折叠态 `DockShape` 上/下/左/右箭头挂起头并动态显示序号）。
  - 新增 `src/hooks/logging.ts`（前端错误写日志）。
  - `src/main.tsx` 按窗口标签路由主卡片/标签窗口；`src/App.tsx` 接入主面板折叠大标签（`待办 N`，点击 `expand_main_panel` 恢复）、标签样式与 `changeTaskColor`；`TitleBar.tsx` 新增最小化按钮；`SettingsPanel.tsx` 增加 6 种标签样式网格与另存为按钮；`TaskList.tsx`/`TaskItem.tsx` 增加动态序号、主卡片集体标签序号牌与任务颜色调色盘；`useTasks.ts` 监听 `tasks-updated`（编辑中只合并 label）、`addTask` 用 `pickTaskColor`、新增 `changeTaskColor`；`useWindowSettings.ts` 增加 `panelCollapsed` 与 `labelStyle`；`styles.css` 调整吊牌、挂起箭头、集体序号牌、样式网格与主面板折叠样式；`styles.css` 用 `color-mix` 按任务色给主卡片行淡底与边框。
- **行为前后**：之前只有单个卡片列表与普通圆角标签（旧版标签）；之后每条任务独立彩色吊牌窗口、可按边挂起/动画展开、主卡片行以集体序号牌区分，主卡片可缩成贴边大标签。

## 兼容、升级及恢复

- `todos.json` 仅新增可选 `task.label`；旧 `settings.json` 缺 `labelStyle` 使用默认 `classic`；无需迁移。
- 旧任务无颜色时按 `TASK_LABEL_COLORS` 顺序补齐；`collapsed=true` 但无 `dockEdge` 的非法状态被清理。
- 删除任务会销毁对应标签窗口；隐藏主窗口同时隐藏所有标签；重启按 `todos.json` 恢复标签位置/吸附/折叠/颜色与 `settings.json` 的样式。

## 验收编号、环境、命令、实测与结果

环境：Windows 10.0.19045 x64、Rust stable MSVC、WebView2 159、Node 26.13.1、pnpm 12.23.0。

| 检查 | 命令/方式 | 结果 |
|---|---|---|
| Rust 核心/存储/导出/标签几何测试 | `cargo test --workspace` | 通过：13 个测试（core 6；lib 7：storage 4、export 1、labels 2——含折叠尺寸朝向与越界吸附距离 0 断言） |
| 严格静态检查 | `cargo clippy --workspace --all-targets -- -D warnings` | 通过（0 warning） |
| 前端类型与构建 | `pnpm build` | 通过（`tsc && vite build`，52 modules） |
| 多标签 E2E（隔离数据 + 独立 WebView profile + 临时调试配置） | 临时脚本（不写入仓库），CDP 按页面角色定位主窗口/各标签 | 通过：2 任务启动生成 2 个 `label-t*` 窗口（1452,346/418，220×64），颜色 `#f4c76b`/`#8ecae6` 不同；手动调色 `#ff0000` 后标签填充 `rgba(255,0,0,0.95)` 且切 `theme-dark`；新增“丙任务”采 3 色、窗口自动避让到 (1452,490) 无重叠、序号 1/2/3；删除中间项后对应窗口关闭、序号动态变 1/2；选择丝带牌后标签 class 为 `style-ribbon` 并持久化 |
| 吸附/挂起/展开/动画/越界拖动 E2E | 真实鼠标拖动标签窗口到上/下/左/右边缘并采样窗口矩形帧 | 通过：越界拖动左侧得到 54×46 `dock-left`、右侧 54×46 `dock-right`、顶部 46×54 `dock-top`、底部 46×54 `dock-bottom`；折叠动画采样可见中间尺寸/位置过渡（如 220×64→185×62→92×57→46×54），展开动画反向平滑；顶部折叠标签重启后保持 (677,1) 46×54 与 `dockEdge=top/collapsed=true`；拖离边缘恢复 220×64 `dockEdge=null`；单击序号头展开回 220×64 |
| 主面板最小化/恢复 E2E | 点击 `最小化为贴边标签`，采样动画帧与 `settings.json` | 通过：主面板 (1120,330,320,420) 动画缩为 (1232,1,96,40)，DOM 显示 `.panel-tab-button` 文本“待办 1”；点击展开恢复原位；`settings.json` 的 position/size 未被覆盖 |
| 主卡片集体标签/样式网格视觉检查 | CDP `Page.captureScreenshot` 检查主卡片、设置面板 6 样式、独立吊牌、4 个方向挂起箭头、主面板折叠大标签 | 通过：主卡片每行为带小孔点/切角的彩色序号牌+任务色淡底；独立标签为带孔/绳圈吊牌；折叠头按边竖挂/横挂且箭头朝屏内；设置面板 6 种造型预览可见 |
| 旧功能回归 | `$TEMP/labeltodo-settings-e2e.py` 与 `$TEMP/labeltodo-audit-smoke-f9.py fixed` | 通过：设置 13 项全部通过；旧核心回归 12 项全部通过 |
| 另存为对话框 | 调试版隔离实例点击两个导出按钮 | 通过：均弹出系统“另存为”对话框并可关闭返回 |

## 未验证项、原批失败与补跑、影响和后续动作

- 真实多显示器 DPI 与不同缩放比下的标签默认位置/吸附未逐一验证（仅在当前 2560×1080、工作区 0,1–2560,1080 环境验证）。
- 动画手感为客观采样帧过渡，未进行人工主观体验复核。
- 期间修复的实测问题：并发 `load_state` 创建重复标签（加 `SYNC_LOCK`）；新任务标签位置重叠（空闲槽位避让）；删除任务标签窗口被 `CloseRequested` 拦截（改 `destroy()`）；越界拖到边缘距离计算错误（负值/越界按 0）；重启折叠标签初始尺寸被 WebView2 首次调整拉宽（显示后延迟重设并抑制移动事件）；`nearest_edge` 单测期望值错写 489 改为 499。

## 交付状态与适用的构建或发布记录

- 状态：实现并隔离实例验证通过；变更提交后与日志/另存为提交一并推送 `origin/main`。
- 发布版构建与便携/安装包冒烟：`pnpm tauri build` 通过（`target/release/labeltodo.exe` 与 `LabelToDo_0.1.0_x64-setup.exe` 2.08 MiB）；`$TEMP/labeltodo-release-smoke.py` 通过：便携版/安装版同目录 `user-data/todos.json` 写入 `PortableFixedOK`/`InstalledFixedOK`、托盘退出、NSIS 安装运行与临时目录清理。
- 目录 README 与相对链接：`python -B scripts/check_readmes.py` 通过（32 个目录类型合规）；文档相对链接扫描 0 断链。
