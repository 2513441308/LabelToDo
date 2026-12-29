<!-- readme-type: frontend-dir -->
# src — 前端源码

## 目录职责

LabelToDo 的 Web 前端入口目录（React 19 + TypeScript + Vite），运行在 Tauri WebView2 中。负责卡片 UI、任务编辑交互、拖拽排序，以及通过 Tauri `invoke`/事件与 Rust 后端通信；**不直接读写磁盘文件**。

## 内容清单

| 路径 | 说明 |
|---|---|
| `main.tsx` | React 挂载入口（`StrictMode`），引入全局样式 |
| `App.tsx` | 根组件；当前为工程骨架占位卡片，业务视图按 `docs/proposals/01-待评审/mvp/2026-12-29-MVP开发草案.md` 实现 |
| `styles.css` | 全局与透明卡片样式（`html/body/#root` 保持 `transparent`，圆角背景画在 `.card` 上） |
| `components/` | 可复用 UI 组件（标题栏、任务列表、任务项、输入框） |
| `hooks/` | React Hooks（任务状态与持久化防抖、穿透模式事件订阅） |
| `types/` | 与 Rust `labeltodo-core` serde 结构对齐的 TypeScript 类型 |
| `utils/` | 纯前端工具函数（时间/文本处理、拖拽辅助等） |

## 依赖与约定

- 依赖方向：组件 → hooks → Tauri API（`@tauri-apps/api/core` 的 `invoke` 与 `@tauri-apps/api/event`）→ Rust IPC；子目录之间不反向引用 `App.tsx`。
- 穿透模式（`passthrough`）下根卡片切换为只读样式，隐藏或禁用一切可交互控件，并配合后端 `set_ignore_cursor_events(true)` 实现点击穿透。
- 修改后需通过 `pnpm build`（包含 `tsc` 严格类型检查与 `vite build`）。
