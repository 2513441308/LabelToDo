<!-- readme-type: frontend-dir -->
# src/types — 前端类型定义

## 目录职责

存放前后端共享契约的 TypeScript 类型定义，与 Rust 端 `labeltodo-core` 的 serde 序列化结构一一对应，保证 IPC 传参字段名和类型一致。

## 内容清单

当前为预留目录。S1 实施时建立 `index.ts`，包含：

| 规划类型 | 对应后端 / 说明 |
|---|---|
| `Task` | `id: string`、`text: string`、`completed: boolean`、`createdAt: number`、`updatedAt: number`（毫秒时间戳） |
| `Settings` | `alwaysOnTop`、`opacity`、`position: {x, y}`、`size: {width, height}`、`shortcuts` 快捷键配置 |
| `LoadStateResult` | `load_state` 返回类型：`{ tasks: Task[]; settings: Settings }` |

## 依赖与约定

- 字段名严格匹配 Rust serde 的 `camelCase` 命名，不在前后端各做一套隐式改名。
- 时间戳统一使用 Unix 毫秒（`number`）；整数位置尺寸使用物理像素数值（与 Tauri `PhysicalPosition`/`PhysicalSize` 对应）。
- 本目录只放纯类型/常量定义，不放运行逻辑或副作用代码。
