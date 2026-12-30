<!-- readme-type: frontend-dir -->
# src/components — UI 组件目录

## 目录职责

存放 LabelToDo 前端的展示与交互组件（React 函数组件）。组件只负责渲染和响应用户交互，持久化/IPC 逻辑由上层 hooks 注入。

## 内容清单

| 文件 | 职责 |
|---|---|
| `TitleBar.tsx` | 主卡片标题栏（`data-tauri-drag-region`）、应用图标、待办计数徽标、设置齿轮（`aria-label="打开设置"`）、置顶、穿透切换、关闭/隐藏按钮（不含贴边最小化按钮） |
| `SettingsPanel.tsx` | 卡片内设置弹层：颜色预设（6 个）、系统调色盘、普通/穿透背景不透明度滑块、6 种标签样式网格（`TagShape` 预览 + 中文名）、窗口置顶开关、数据与日志导出按钮（`待办另存为…`/`日志另存为…`）、恢复默认；`Esc`/遮罩/关闭按钮关闭 |
| `TaskList.tsx` | 任务列表、全局序号与拖拽排序；捕获拖动指针，接近卡片边缘时按抓取点准备桌面预览；指针出界时隐藏原行，预览退回隐藏后恢复原行；窗外松手用释放位置提交拖出。穿透态渲染只读列表 |
| `TaskItem.tsx` | 单条待办：整行可按住拖动（文本/序号牌/手柄均可拖动，按钮/勾选框/输入框除外；拖动时 `opacity: 0.9`、`z-index` 提升并加阴影避免闪烁；标题提示可拖出为桌面标签）、主卡片集体标签序号牌（彩色切角序号 `task-tag-index`，带小孔点）、勾选框、双击编辑输入框（IME 保护、`Esc` 取消、`Enter`/失焦提交）、调色盘（`input.task-color-input`，`aria-label="修改标签颜色"`）、删除按钮；穿透/不可编辑时仅渲染序号牌与只读文本 |
| `TagShape.tsx` | 6 种独立吊牌 SVG 造型：`classic`（经典吊牌）、`slant`（斜角吊牌）、`ticket`（票券）、`ribbon`（丝带牌）、`folded`（折角便签）、`pill`（胶囊牌）；含圆孔（evenodd 挖孔）、绳圈保留与样式专属装饰；导出 `LABEL_STYLE_OPTIONS` 供设置面板预览 |
| `LabelSlotWindow.tsx` | 独立窗口入口；订阅自身分配事件并读取启动快照，预览渲染就绪后通知 Rust；任务或样式更新时保持同一标签组件 |
| `TaskLabelWindow.tsx` | 预览和正式吊牌共用正文与轮廓；正式吊牌支持拖动、改色、收回和折叠，贴边头可点击展开。标签外观随实际窗口宽度切换，不重播入场动画 |

## 依赖与约定

- 组件只引用 `src/types/`、`src/utils/` 与 `src/hooks/logging.ts`，写操作通过 `invoke` 命令或上层回调（`onToggle`、`onSaveText`、`onRemove`、`onChangeColor`、`onReorder`、`onDetach` 等）完成。
- 穿透/只读模式由 `passthrough: boolean` prop 控制：为 `true` 时不渲染编辑与操作控件，只读列表仍显示彩色集体序号牌与文本。
- 主卡片集体标签与独立吊牌必须保持视觉区分：主卡片为紧凑彩色序号牌（切角+小孔点、整行任务色淡底），独立窗口为完整吊牌轮廓（大圆孔+绳圈/票券虚线/折角等）；独立标签折叠后为贴边箭头挂起头。
- 同一任务不会同时出现在主卡片和独立标签窗口：`TaskList` 过滤 `label.detached`，拖出标记后主卡片立即隐藏，拖回/点 `↩` 后窗口关闭并恢复行。
- 自定义窗口按钮不继承标题栏 `data-tauri-drag-region`，保证按钮点击可用；标签窗口拖动区域排除 `button,input`。
