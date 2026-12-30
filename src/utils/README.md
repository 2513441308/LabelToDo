<!-- readme-type: frontend-dir -->
# src/utils — 前端纯工具函数

## 目录职责

存放无 React 依赖、无 Tauri IPC 副作用的纯工具函数，供组件和 hooks 复用，保持函数短小而可独立验证。

## 内容清单

| 文件 | 导出函数 |
|---|---|
| `index.ts` | `MAX_TEXT_LENGTH`（2000）、`DEFAULT_BACKGROUND_COLOR`（`#fff6c8`）、`DEFAULT_OPACITY`、`DEFAULT_PASSTHROUGH_OPACITY`、`normalizeHexColor`（校验/规范化颜色）、`hexToRgba`、`themeForColor`（按背景亮度选择浅/深文字主题）、`normalizeTaskText`（去空白并校验长度）、`createClientId`（优先 `crypto.randomUUID`）、`buildTask`（构造新 `Task`）、`reorderByIds`（按两个任务 ID 重排数组，未找到 ID 返回原数组） |

## 依赖与约定

- 不 import React、不调用 Tauri `invoke`、不操作 DOM 或读取本地存储。
- 空字符串、全空白、超长文本或 ID 不存在时明确返回 `null` 或原数组，不抛未处理异常。
