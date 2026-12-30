<!-- readme-type: frontend-dir -->
# src/components — UI 组件目录

## 目录职责

存放 LabelToDo 前端的展示与交互组件（React 函数组件）。组件只负责渲染和响应用户交互，持久化/IPC 逻辑由上层 hooks 注入。

## 内容清单

| 文件 | 职责 |
|---|---|
| `TitleBar.tsx` | 主卡片标题栏（`data-tauri-drag-region`）、应用图标、待办计数徽标、设置齿轮（`aria-label="打开设置"`）、置顶、穿透切换、关闭/隐藏按钮（不含贴边最小化按钮） |
| `SettingsPanel.tsx` | 卡片内设置弹层：颜色预设（6 个）、系统调色盘、普通/穿透背景不透明度滑块、6 种标签样式网格（`TagShape` 预览 + 中文名）、窗口置顶开关、数据与日志导出按钮（`待办另存为…`/`日志另存为…`）、恢复默认；`Esc`/遮罩/关闭按钮关闭 |
| `TaskList.tsx` | 集成 `@dnd-kit/core` 与 `@dnd-kit/sortable` 的任务列表容器；只渲染 `!label.detached` 的任务并按全局任务顺序传入序号；按住行左侧拖出窗口外松开时取拖拽开始时的原始行矩形（`active.rect.current.initial`）并调用 `onDetach(taskId, origin)`（触发主卡片隐藏、标签飞入动画并创建吊牌），在列表内拖拽调用 `onReorder`；空列表/全部拖出时给出提示；穿透态渲染只读列表 |
| `TaskItem.tsx` | 单条待办：拖拽手柄（标题提示可拖出为桌面标签）、主卡片集体标签序号牌（彩色切角序号 `task-tag-index`，带小孔点）、勾选框、双击编辑输入框（IME 保护、`Esc` 取消、`Enter`/失焦提交）、调色盘（`input.task-color-input`，`aria-label="修改标签颜色"`）、删除按钮；穿透/不可编辑时仅渲染序号牌与只读文本 |
| `TagShape.tsx` | 6 种独立吊牌 SVG 造型：`classic`（经典吊牌）、`slant`（斜角吊牌）、`ticket`（票券）、`ribbon`（丝带牌）、`folded`（折角便签）、`pill`（胶囊牌）；含圆孔（evenodd 挖孔）、绳圈保留与样式专属装饰；导出 `LABEL_STYLE_OPTIONS` 供设置面板预览 |
| `TaskLabelWindow.tsx` | 独立任务标签窗口页面：按 `data-task-id` 加载 `load_state`、订阅 `tasks-updated`/`settings-updated`；展开态使用 `TagShape` 吊牌并支持真实鼠标按住拖动（`startDragging`）、标签内改色（`set_task_color`）、`↩` 移回主卡片（`attach_task_label`）、折叠按钮（`collapse_task_label`）；折叠态按 `dockEdge` 渲染 `DockShape` 箭头挂起头（上/下竖挂、左/右横挂）显示动态序号，单击调用 `expand_task_label` 展开 |

## 依赖与约定

- 组件只引用 `src/types/`、`src/utils/` 与 `src/hooks/logging.ts`，写操作通过 `invoke` 命令或上层回调（`onToggle`、`onSaveText`、`onRemove`、`onChangeColor`、`onReorder`、`onDetach` 等）完成。
- 穿透/只读模式由 `passthrough: boolean` prop 控制：为 `true` 时不渲染编辑与操作控件，只读列表仍显示彩色集体序号牌与文本。
- 主卡片集体标签与独立吊牌必须保持视觉区分：主卡片为紧凑彩色序号牌（切角+小孔点、整行任务色淡底），独立窗口为完整吊牌轮廓（大圆孔+绳圈/票券虚线/折角等）；独立标签折叠后为贴边箭头挂起头。
- 同一任务不会同时出现在主卡片和独立标签窗口：`TaskList` 过滤 `label.detached`，拖出标记后主卡片立即隐藏，拖回/点 `↩` 后窗口关闭并恢复行。
- 自定义窗口按钮不继承标题栏 `data-tauri-drag-region`，保证按钮点击可用；标签窗口拖动区域排除 `button,input`。
