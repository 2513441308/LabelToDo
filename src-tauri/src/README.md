<!-- readme-type: rust-module -->
# src-tauri/src — Tauri 应用 Rust 源码

## 模块职责

包含桌面二进制入口（`main.rs`）与 Tauri 库主体（`lib.rs`），以及命令、持久化、窗口三个子模块的目录根。负责把 UI 意图转换为桌面系统行为与本地 JSON 存储。

## 文件与子模块

| 文件/子目录 | 当前状态与规划职责 |
|---|---|
| `main.rs` | 已存在：设置 Windows GUI 子系统属性并调用 `labeltodo_lib::run()` |
| `lib.rs` | 已存在（骨架）：注册 `tauri-plugin-global-shortcut` 并启动 Tauri；后续挂载 commands、托盘与状态 |
| `commands/` | 预留模块目录：Tauri `#[tauri::command]` IPC 接口 |
| `storage/` | 预留模块目录：`user-data` 路径解析、原子写入、损坏文件备份恢复 |
| `window/` | 预留模块目录：穿透模式、置顶、位置尺寸记忆、托盘菜单与快捷键回调 |

## 接口与数据流

- `main.rs` → `labeltodo_lib::run()` → 构建 `tauri::Builder`（注册插件、`manage` 应用状态、`invoke_handler`、`setup` 创建托盘/注册快捷键）→ `.run()` 事件循环。
- 对外 IPC 接口签名以 `docs/proposals/01-待评审/mvp/2026-12-29-MVP开发草案.md` 第 5.3 节契约为准；事件名（如 `passthrough-changed`）在前后端保持一致。

## 错误处理与边界

- `setup` 阶段初始化持久化目录失败不得导致静默白屏：应记录错误并降级为可启动但提示“无法写入本地数据”的状态。
- 命令处理器返回 `Result<T, String>`（字符串面向用户可读、不含敏感堆栈路径），前端统一 toast 展示。
- 应用退出（托盘“退出”）与隐藏到托盘（点 `×`）分开处理；退出前先 flush 未落盘的防抖保存内容。
