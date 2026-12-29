<!-- readme-type: rust-module -->
# src-tauri/src/storage — 本地 JSON 持久化

## 模块职责

负责解析 `user-data/` 目录位置、创建缺失目录、以原子替换方式读写 `todos.json` 与 `settings.json`，以及启动时恢复数据和损坏文件保护。本模块只做 I/O 与持久化封装，数据模型来自 `labeltodo-core`。

## 文件与子模块

当前仅有本 `README.md`（业务代码尚未实施）。规划文件：

| 规划文件 | 职责 |
|---|---|
| `mod.rs` | 公开 `Storage` 类型与 `load_all` / `save_tasks` / `save_settings` 接口 |
| `paths.rs` | 定位 `user-data/`：release 取 `current_exe()` 父目录，debug（位于 `target/` 内）取项目根目录 |
| `atomic.rs` | 原子写 JSON：写 `.tmp` 文件并 flush → rename 替换目标文件；失败清理临时文件 |

## 接口与数据流

- 写入流程：调用方传入已校验的数据快照 → `serde_json::to_string_pretty` → 写入 `user-data/<name>.json.tmp` → 原子替换 `user-data/<name>.json`。
- 读取流程：启动时 `todos.json` / `settings.json` 不存在则返回默认初始值（不强行覆盖用户未来要迁移的备份）；存在则读取并反序列化、按版本号处理。

## 错误处理与边界

- 若目标 JSON 解析失败或损坏：先将原文件重命名为 `<原文件名>.corrupt-YYYYMMDD-HHMMSS.json` 保留现场，再使用默认数据继续启动，并通过返回标记让前端弹出一次性提示。
- 若 `user-data` 目录不可写（例如 `exe` 被放在 `C:\Program Files\...`）：返回清晰中文错误（“无法写入 user-data 目录，请将程序移到可写目录”），不 panic、不静默丢失错误。
- 原子替换在 Windows 上注意目标文件已存在时的 `rename` 行为（必要时先删/替换语义处理并保留 `.bak` 以防极端情况丢失唯一文件）。
