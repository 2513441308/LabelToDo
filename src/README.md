<!-- readme-type: frontend-dir -->
# src — 前端源码

## 目录职责

LabelToDo 的 Web 前端入口目录（React 19 + TypeScript + Vite），运行在 Tauri WebView2 中。负责卡片 UI、任务编辑交互、拖拽排序，以及通过 Tauri `invoke`/事件与 Rust 后端通信；**不直接读写磁盘文件**。

## 内容清单

| 路径 | 说明 |
|---|---|
| `main.tsx` | React 挂载入口（`StrictMode`），引入全局样式 |
| `vite-env.d.ts` | Vite 客户端类型引用（支持导入 PNG 等静态资源） |
| `App.tsx` | 根组件：组装 `useTasks` / `usePassthrough` / `useWindowSettings`，渲染标题栏、新建输入框、错误/启动提示条、任务列表、状态栏、无边框缩放把手与设置面板；按背景颜色/透明度生成卡片样式与浅色/深色文字主题 |
| `styles.css` | 透明基线、CSS 变量主题（默认淡黄色浅色主题与深色主题）、穿透只读样式、设置面板及缩放把手样式 |
| `components/` | `TitleBar.tsx`、`SettingsPanel.tsx`、`TaskList.tsx`、`TaskItem.tsx` |
| `hooks/` | `useTasks.ts`、`usePassthrough.ts`、`useWindowSettings.ts` |
| `types/` | `index.ts`：与 Rust `labeltodo-core` serde 结构对齐的 TypeScript 类型 |
| `utils/` | `index.ts`：任务文本校验、客户端 UUID、按 ID 重排等纯函数 |

## 依赖与约定

- 依赖方向：组件 → hooks → Tauri API（`@tauri-apps/api/core` 的 `invoke` 与 `@tauri-apps/api/event`）→ Rust IPC；子目录之间不反向引用 `App.tsx`。
- 穿透模式（`passthrough`）下根卡片挂载 `.card-passthrough`，背景使用 `rgba(18,22,30,settings.passthroughOpacity)`（默认 0.30），文字带阴影高对比展示，隐藏输入框、按钮、勾选框、拖拽手柄、状态栏与缩放把手，配合后端 `set_ignore_cursor_events(true)` 实现点击穿透；进入前通过 `finishActiveInput()` blur 当前输入并触发 `flushSave()`，`tasksWritable=false` 时列表渲染为只读。
- 中文输入法保护：新建输入框和双击编辑输入框均通过 `compositionstart`/`compositionend` 跟踪组合输入状态，并检查 `e.nativeEvent.isComposing || keyCode === 229`，防止拼音选词回车提前提交任务。
- 修改后需通过 `pnpm build`（`tsc` 严格类型检查 + `vite build`）。
