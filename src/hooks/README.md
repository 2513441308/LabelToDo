<!-- readme-type: frontend-dir -->
# src/hooks — 状态与 IPC Hooks

## 目录职责

封装 React 状态管理与 Tauri IPC/事件订阅逻辑，将 Rust 后端的数据与窗口状态同步给 UI 组件，避免状态分散在各组件里造成不一致。

## 内容清单

| 文件 | 职责 |
|---|---|
| `useTasks.ts` | 挂载时 `invoke('load_state')` 获取 `{ tasks, settings, startupNotice, tasksWritable, trayAvailable }`；暴露 `canEdit` 控制待办可编辑性、`applySettings` 更新外观状态；提供 `addTask`、`toggleTask`、`updateTaskText`、`removeTask`、`reorderTasks`、`flushSave`、`finishExit`；300ms 防抖在串行保存链上调用 `save_tasks`，失败保留内存数据并暴露 `saveError`；监听 `exit-requested` 后 blur 活动输入、串行 flush 并调用 `finish_exit({ saved })` 退出或保持窗口；暴露 `dismissStartupNotice` |
| `usePassthrough.ts` | 维护 `passthrough` 状态；调用 `set_passthrough` 与订阅 `passthrough-changed` 事件；进入穿透前（含快捷键/托盘触发）先执行回调（blur 当前输入并保存）；窗口 `focus` 时用 `get_passthrough` 校对状态 |
| `useWindowSettings.ts` | 订阅 `always-on-top-changed` 与 `settings-save-error` 事件；提供通用 `run(command)` 供 `toggle_always_on_top`/`close_card` 调用，以及 `saveAppearance` 调用 `save_appearance` 保存颜色/透明度，并暴露操作/设置错误 |

## 依赖与约定

- 所有副作用（事件订阅、防抖定时器、窗口事件监听）在 `useEffect` cleanup 中清理（`unlisten`、清除 timer），防止重挂载产生重复监听。
- `useTasks` 用串行 Promise 链执行写盘并配合 `dirtyRef` 标记，避免慢写盘与后续快速编辑竞争；保存失败时保留内存任务并展示 `saveError`，不静默回滚。
- 数据类型统一从 `src/types/index.ts` 导入。
