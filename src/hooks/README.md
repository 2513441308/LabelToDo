<!-- readme-type: frontend-dir -->
# src/hooks — 状态与 IPC Hooks

## 目录职责

封装 React 状态管理与 Tauri IPC/事件订阅逻辑，将 Rust 后端的数据与窗口状态同步给 UI 组件，避免状态分散在各组件里造成不一致。

## 内容清单

| 文件 | 职责 |
|---|---|
| `useTasks.ts` | 挂载时 `invoke('load_state')` 获取 `{ tasks, settings, startupNotice }`；提供 `addTask`、`toggleTask`、`updateTaskText`、`removeTask`、`reorderTasks`、`flushSave`；本地修改 300ms 防抖调用 `save_tasks`，失败时保留内存数据并暴露 `saveError`；监听 `flush-before-exit` 立即保存未落盘修改；暴露 `dismissStartupNotice` |
| `usePassthrough.ts` | 维护 `passthrough` 状态；调用 `set_passthrough` 与订阅 `passthrough-changed` 事件；进入穿透前（含快捷键/托盘触发）先执行回调（提交保存并 blur 输入框）；窗口 `focus` 时用 `get_passthrough` 校对状态 |
| `useWindowSettings.ts` | 调用 `set_always_on_top` 并更新本地 `settings`；调用 `getCurrentWindow().hide()` 隐藏到托盘 |

## 依赖与约定

- 所有副作用（事件订阅、防抖定时器、窗口事件监听）在 `useEffect` cleanup 中清理（`unlisten`、清除 timer），防止重挂载产生重复监听。
- `useTasks` 用串行 Promise 链执行写盘并配合 `dirtyRef` 标记，避免慢写盘与后续快速编辑竞争；保存失败时保留内存任务并展示 `saveError`，不静默回滚。
- 数据类型统一从 `src/types/index.ts` 导入。
