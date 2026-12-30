<!-- readme-type: frontend-dir -->
# src/hooks — 状态与 IPC Hooks

## 目录职责

封装 React 状态管理与 Tauri IPC/事件订阅逻辑，将 Rust 后端的数据与窗口状态同步给 UI 组件，避免状态分散在各组件里造成不一致。

## 内容清单

| 文件 | 职责 |
|---|---|
| `useTasks.ts` | 加载任务、设置和可编辑性，处理任务编辑、排序、改色及串行保存；收到 `tasks-updated` 时保护未保存编辑。`setDragPreview` 与 `detachTask` 串行调用预览与拖出命令；拖出携带释放时的客户区物理坐标，失败回滚乐观更新并清理预览。退出前提交当前输入并等待保存结果 |
| `usePassthrough.ts` | 维护 `passthrough` 状态；调用 `set_passthrough` 与订阅 `passthrough-changed` 事件；进入穿透前先 blur 当前输入并保存；窗口 `focus` 时用 `get_passthrough` 校对状态 |
| `useWindowSettings.ts` | 订阅 `always-on-top-changed` 事件；提供 `run(command)`、`saveAppearance({ backgroundColor, opacity, passthroughOpacity, labelStyle })` 调用 `save_appearance`、`exportTasks`/`exportLogs`；错误写日志不再暴露界面错误条 |
| `logging.ts` | 前端日志桥：`logError`/`logMessage` 调用 `invoke("log_message")` 把错误写入 `logs/labeltodo-YYYY-MM-DD.log`，失败时降级为 console，不阻塞 UI |

## 依赖与约定

- 所有副作用（事件订阅、防抖定时器、窗口事件监听）在 `useEffect` cleanup 中清理（`unlisten`、清除 timer），防止重挂载产生重复监听。
- `useTasks` 用串行 Promise 链执行写盘并配合 `dirtyRef` 标记，避免慢写盘与后续快速编辑竞争；保存失败时保留内存任务并写日志，不静默回滚。
- 数据类型统一从 `src/types/index.ts` 导入；标签窗口状态（`detached`/位置/吸附/折叠/颜色）由后端拥有，前端通过 `tasks-updated`/`settings-updated` 同步。
