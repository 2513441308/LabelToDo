<!-- readme-type: frontend-dir -->
# src/types — 前端类型定义

## 目录职责

存放前后端共享契约的 TypeScript 类型定义，与 Rust 端 `labeltodo-core` 的 serde 序列化结构一一对应，保证 IPC 传参字段名和类型一致。

## 内容清单

| 文件 | 类型 |
|---|---|
| `index.ts` | `DockEdge`（`left`/`right`/`top`/`bottom`）、`TaskLabelStyle`（`classic`/`slant`/`ticket`/`ribbon`/`folded`/`pill`）、`TaskLabel`（`color`/`detached`/`position`/`dockEdge`/`collapsed`）、`Task`（`id`/`text`/`completed`/`createdAt`/`updatedAt`/`label`）、`Position`（`x`/`y`）、`Size`（`width`/`height`）、`Shortcuts`、`Settings`（`version`/`alwaysOnTop`/`backgroundColor`/`labelStyle`/`opacity`/`passthroughOpacity`/`position`/`size`/`shortcuts`/`positionSet`）、`LoadStateResult`（`tasks`/`settings`/`tasksWritable`/`trayAvailable`） |

## 依赖与约定

- 字段名严格匹配 Rust serde 的 `camelCase` 命名；若 Rust 结构新增字段，必须同步更新本目录并在对应 crate README 中登记。
- 时间戳统一使用 Unix 毫秒（`number`）；`position` 与 `size` 为物理像素（对应 Tauri `PhysicalPosition`/`PhysicalSize`）。
- `Task.label.detached` 为 `true` 时任务只显示为独立桌面吊牌、不显示在主卡片；旧数据缺省为 `false`。`Task.label`、`Settings.labelStyle` 对旧数据可缺省；`LoadStateResult` 已移除 `startupNotice`（错误只写日志）。
- 本目录只放纯类型定义，不放运行逻辑或副作用代码。
