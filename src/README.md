<!-- readme-type: frontend-dir -->
# src — 前端源码

## 目录职责

LabelToDo 的 Web 前端入口目录（React 19 + TypeScript + Vite），运行在 Tauri WebView2 中。负责主卡片 UI、任务编辑/拖拽排序与拖出、独立任务标签窗口 UI（吊牌造型/颜色/折叠头/展开/拖回主卡片），以及通过 Tauri `invoke`/事件与 Rust 后端通信；**不直接读写磁盘文件**。

## 内容清单

| 路径 | 说明 |
|---|---|
| `main.tsx` | React 挂载入口（`StrictMode`）：按 `getCurrentWindow().label` 区分 `label-*` 任务标签窗口渲染 `TaskLabelWindow`，否则渲染 `App` |
| `vite-env.d.ts` | Vite 客户端类型引用（支持导入 PNG 等静态资源） |
| `App.tsx` | 主卡片根组件：组装 `useTasks` / `usePassthrough` / `useWindowSettings`，渲染标题栏、新建输入框、任务列表、状态栏、缩放把手与设置面板；标题栏计数与列表只使用未拖出任务（`!label.detached`）；透传 `changeTaskColor`、`detachTask` 与 `labelStyle`；无贴边最小化/折叠界面 |
| `styles.css` | 透明基线、CSS 变量主题（默认淡黄色浅色主题与深色主题）、穿透只读样式、设置面板（含 6 种标签样式网格）、主卡片集体序号牌、独立吊牌与折叠箭头头样式、标签内颜色/返回/折叠按钮样式、缩放把手样式 |
| `components/` | `TitleBar.tsx`、`SettingsPanel.tsx`、`TaskList.tsx`、`TaskItem.tsx`、`TagShape.tsx`、`TaskLabelWindow.tsx` |
| `hooks/` | `useTasks.ts`、`usePassthrough.ts`、`useWindowSettings.ts`、`logging.ts` |
| `types/` | `index.ts`：与 Rust `labeltodo-core` serde 结构对齐的 TypeScript 类型 |
| `utils/` | `index.ts`：任务文本校验、客户端 UUID、标签颜色分配/规范化、窗口标签解码、重排等纯函数 |

## 依赖与约定

- 依赖方向：组件 → hooks → Tauri API（`@tauri-apps/api/core` 的 `invoke` 与 `@tauri-apps/api/event`）→ Rust IPC；子目录之间不反向引用 `App.tsx`。
- 穿透模式（`passthrough`）下根卡片挂载 `.card-passthrough`，背景使用 `rgba(..., settings.passthroughOpacity)`（默认 0.30），文字带阴影高对比展示，隐藏输入框、按钮、勾选框、拖拽手柄、状态栏与缩放把手，配合后端 `set_ignore_cursor_events(true)` 实现点击穿透。
- 错误处理：前端不再渲染启动/保存错误条；`logging.ts` 的 `logError`/`invoke("log_message")` 把前端错误写入后端日志文件。
- 任务互斥：主卡片只显示 `label.detached=false` 的任务；将行拖出窗口触发 `detach_task_label`，任务从主卡片消失并出现独立吊牌窗口；拖回主卡片或点吊牌 `↩` 触发 `attach_task_label`，窗口关闭并恢复行。主卡片任务行使用紧凑彩色序号牌（集体样式）；独立任务标签窗口使用 `TagShape` 六种吊牌造型（单枚样式），折叠后使用 `DockShape` 按吸附边显示箭头挂起头。
- 中文输入法保护：新建输入框和双击编辑输入框通过 `compositionstart`/`compositionend` 跟踪组合输入，并检查 `e.nativeEvent.isComposing || keyCode === 229`。
- 修改后需通过 `pnpm build`（`tsc` 严格类型检查 + `vite build`）。
