<!-- readme-type: frontend-dir -->
# src/hooks — 状态与 IPC Hooks

## 目录职责

封装 React 状态管理与 Tauri IPC/事件订阅逻辑，将 Rust 后端的数据与窗口状态同步给 UI 组件，避免状态分散在各组件里造成不一致。

## 内容清单

| 文件 | 职责 |
|---|---|
| `useTasks.ts` | 挂载时 `invoke('load_state')` 获取 `{ tasks, settings, tasksWritable, trayAvailable }`；监听 `tasks-updated`（本地存在未保存编辑时只合并各任务 `label` 防止覆盖输入）；提供 `addTask`（用 `pickTaskColor` 分配与现有标签不同的颜色，默认 `detached=false`）、`toggleTask`、`updateTaskText`、`removeTask`、`reorderTasks`、`changeTaskColor`（调用 `set_task_color`，乐观更新失败回滚）、`detachTask`（乐观标记 `label.detached=true`、从主卡片隐藏，并携带源行矩形调用异步 `detach_task_label`，失败回滚）、`flushSave`、`finishExit`；300ms 防抖在串行保存链上调用 `save_tasks`，失败保留内存数据并写日志；`exit-requested` 时 blur 输入并串行 flush 后调用 `finish_exit({ saved })` |
| `usePassthrough.ts` | 维护 `passthrough` 状态；调用 `set_passthrough` 与订阅 `passthrough-changed` 事件；进入穿透前先 blur 当前输入并保存；窗口 `focus` 时用 `get_passthrough` 校对状态 |
| `useWindowSettings.ts` | 订阅 `always-on-top-changed` 事件；提供 `run(command)`、`saveAppearance({ backgroundColor, opacity, passthroughOpacity, labelStyle })` 调用 `save_appearance`、`exportTasks`/`exportLogs`；错误写日志不再暴露界面错误条 |
| `logging.ts` | 前端日志桥：`logError`/`logMessage` 调用 `invoke("log_message")` 把错误写入 `logs/labeltodo-YYYY-MM-DD.log`，失败时降级为 console，不阻塞 UI |

## 依赖与约定

- 所有副作用（事件订阅、防抖定时器、窗口事件监听）在 `useEffect` cleanup 中清理（`unlisten`、清除 timer），防止重挂载产生重复监听。
- `useTasks` 用串行 Promise 链执行写盘并配合 `dirtyRef` 标记，避免慢写盘与后续快速编辑竞争；保存失败时保留内存任务并写日志，不静默回滚。
- 数据类型统一从 `src/types/index.ts` 导入；标签窗口状态（`detached`/位置/吸附/折叠/颜色）由后端拥有，前端通过 `tasks-updated`/`settings-updated` 同步。
