<!-- readme-type: rust-module -->
# src-tauri/src/storage — 本地 JSON 持久化

## 模块职责

负责解析 `user-data/` 目录位置、创建缺失目录、以原子替换方式读写 `todos.json` 与 `settings.json`，以及启动时恢复数据和损坏文件保护。数据模型来自 `labeltodo-core`。

## 文件与子模块

| 文件 | 职责 |
|---|---|
| `mod.rs` | `Storage`（`load_all` 返回 `LoadedData`、`save_tasks`、`save_settings`、`todos_path`/`settings_path`）与 `LoadedData`（`tasks`/`settings`/`notices`）及 `#[cfg(test)]` 2 个集成测试（往返读写与损坏备份） |
| `paths.rs` | 定位 `user-data/`：优先 `LABELTODO_DATA_DIR` 环境变量；debug 构建取仓库根 `user-data/`；release 取 `current_exe()` 同目录 `user-data/` |
| `atomic.rs` | 原子写 JSON：写入 `<name>.json.tmp` → `sync_all()` → `fs::rename` 原子替换目标文件；失败清理 `.tmp` |

## 接口与数据流

- 写入流程：调用方传入数据 → 构造 `TasksFile`（含 `version: 1`）或 `Settings` → `serde_json::to_vec_pretty` → 写 `.tmp` 并 flush → 原子替换目标 JSON。
- 读取流程：启动时 `load_all` 分别读取两个文件；文件不存在时返回 `Settings::default()` 和空任务列表；文件存在则解析并做 `version == 1` 检查与 `normalize_tasks` / `sanitize_settings` 规范化。

## 错误处理与边界

- JSON 解析失败、版本不支持或任务校验失败：将原文件重命名为 `<name>.corrupt-<毫秒时间戳>.json` 保留现场，加入 `notices` 后用默认值启动；若改名失败则**保留原文件不动**，并在 `notices` 明确说明“未覆盖原文件”。
- 目录创建或写入失败返回中文 `Err(String)`（如“写入文件失败（…），请确认 user-data 目录可写”），同时 `eprintln!` 记录详细原因。
