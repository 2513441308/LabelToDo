<!-- readme-type: frontend-dir -->
# src/utils — 前端纯工具函数

## 目录职责

存放无 React 依赖、无 Tauri IPC 副作用的纯工具函数，供组件和 hooks 复用，保持函数短小而可独立验证。

## 内容清单

| 文件 | 导出函数/常量 |
|---|---|
| `index.ts` | `MAX_TEXT_LENGTH`（2000）、`DEFAULT_BACKGROUND_COLOR`（`#fff6c8`）、`DEFAULT_OPACITY`、`DEFAULT_PASSTHROUGH_OPACITY`、`TASK_LABEL_COLORS`（与 Rust `TASK_LABEL_COLORS` 同序的 12 色）、`normalizeHexColor`（校验/规范化界面颜色）、`hexToRgba`、`themeForColor`（按背景亮度选择浅/深文字主题）、`normalizeTaskText`（去空白并校验长度）、`createClientId`（优先 `crypto.randomUUID`）、`normalizeLabelColor`（非法/空颜色回退首个标签色）、`pickTaskColor`（按任务顺序/已用颜色分配互不相同的标签色）、`buildTask(text, color)`（构造带默认 `TaskLabel` 的新 `Task`，`detached: false` 初始在主卡片）、`decodeTaskIdFromWindowLabel`（从 `label-<hex>` 窗口标签解码任务 ID，供标签窗口页面判断渲染）、`reorderByIds`（按两个任务 ID 重排数组） |

## 依赖与约定

- 不 import React、不调用 Tauri `invoke`、不操作 DOM 或读取本地存储。
- 空字符串、全空白、超长文本或 ID 不存在时明确返回 `null` 或原数组，不抛未处理异常。
- 标签窗口命名编码与 Rust `labels::window_label_name`/`task_id_from_window_label` 保持一致。
