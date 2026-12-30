<!-- readme-type: frontend-dir -->
# src/components — UI 组件目录

## 目录职责

存放 LabelToDo 前端的展示与交互组件（React 函数组件）。组件只负责渲染和响应用户交互，持久化/IPC 逻辑由上层 hooks 注入。

## 内容清单

| 文件 | 职责 |
|---|---|
| `TitleBar.tsx` | 卡片标题栏（`data-tauri-drag-region`）、应用图标（`src-tauri/icons/64x64.png`）、待办计数徽标、设置按钮（齿轮）、置顶按钮（状态由后端事件驱动）、穿透切换按钮（仅普通态显示，无托盘禁用）与关闭按钮（`×`，有托盘隐藏到托盘、无托盘退出） |
| `SettingsPanel.tsx` | 卡片内设置弹层：颜色预设、系统调色盘、普通/穿透背景不透明度滑块、窗口置顶开关、恢复默认外观；`Esc`/遮罩/关闭按钮关闭 |
| `TaskList.tsx` | 集成 `@dnd-kit/core` `DndContext` 与 `@dnd-kit/sortable` `SortableContext` 的任务列表容器；空列表显示提示文案；穿透态直接渲染只读列表 |
| `TaskItem.tsx` | 单条待办：拖拽手柄、勾选框、双击编辑输入框（支持 `Esc` 取消、`Enter`/失焦按输入框当前值提交，带 IME 组合输入保护）、删除按钮；穿透或不可编辑时仅渲染 `readonly-text` 纯文本 |

## 依赖与约定

- 组件只引用 `src/types/` 类型，不直接 `invoke` 写文件；回调（`onToggle`、`onSaveText`、`onRemove`、`onReorder`）由 `App.tsx` 从 `useTasks` 传入。
- 穿透/只读模式由 `passthrough: boolean` prop 控制：为 `true` 时渲染 `readonly-text`（带 `✓` / `·` 前缀，已完成项加删除线），彻底不渲染编辑与操作控件。
- 自定义窗口按钮不继承标题栏 `data-tauri-drag-region`，保证按钮点击可用。
