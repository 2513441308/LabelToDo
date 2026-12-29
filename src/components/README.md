<!-- readme-type: frontend-dir -->
# src/components — UI 组件目录

## 目录职责

存放 LabelToDo 前端的展示与交互组件（React 函数组件）。组件只负责渲染和响应用户交互，复杂持久化/IPC 逻辑通过 Props 回调或上层 hooks 注入。

## 内容清单

当前为预留目录（尚无组件文件）。按 `docs/proposals/01-待评审/mvp/2026-12-29-MVP开发草案.md` 第 5.4 节规划：

| 规划文件 | 职责 |
|---|---|
| `TitleBar.tsx` | 卡片顶部拖拽区（`data-tauri-drag-region`）、置顶按钮、穿透切换按钮、隐藏到托盘按钮 |
| `TaskList.tsx` | 任务列表容器，集成 `@dnd-kit/sortable` 拖拽排序上下文 |
| `TaskItem.tsx` | 单条待办：完成勾选框、文字展示/双击编辑、删除按钮、拖拽手柄 |

## 依赖与约定

- 组件只引用 `src/types/` 中的类型和必要的纯函数工具；不在组件内部直接 `invoke` 写文件。
- 穿透/只读模式由上层传入 `passthrough: boolean` prop：为 `true` 时不渲染输入框、勾选框与删除按钮（或强制 `disabled` 且隐藏），确保只读视觉与数据一致。
- 所有自定义窗口按钮需避免继承标题栏的拖拽区域属性（按钮本身不要放 `data-tauri-drag-region`），保证点击可用。
