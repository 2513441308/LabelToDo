<!-- readme-type: frontend-dir -->
# src/hooks — 状态与 IPC Hooks

## 目录职责

封装 React 状态管理与 Tauri IPC/事件订阅逻辑，将 Rust 后端的数据与窗口状态同步给 UI 组件，避免状态分散在各组件里造成不一致。

## 内容清单

当前为预留目录（尚无 hook 文件）。按 `docs/proposals/01-待评审/mvp/2026-12-29-MVP开发草案.md` 第 5.3–5.4 节规划：

| 规划文件 | 职责 |
|---|---|
| `useTasks.ts` | 启动时调用 `load_state` 获取任务；本地增/删/改/勾选/重排后立即更新 UI 并按约 300ms 防抖调用 `save_tasks`；暴露保存错误 |
| `usePassthrough.ts` | 维护 `passthrough` 布尔状态；调用 `set_passthrough` 命令，订阅后端 `passthrough-changed` 事件，窗口聚焦时用 `get_passthrough` 校对状态 |
| `useWindowSettings.ts` | 置顶状态、位置/尺寸变化防抖保存（`save_settings`） |

## 依赖与约定

- 每个 hook 的副作用（订阅事件、防抖定时器）必须在 cleanup 中清理（`unlisten`、清除 timer），防止热更新或重挂载产生重复监听。
- 保存失败时保留当前内存中的任务内容并向调用方暴露 `error`（用于界面提示），不得静默回滚丢弃用户刚输入的内容。
- 业务数据模型类型统一从 `src/types/` 导入。
