<!-- readme-type: rust-module -->
# src-tauri/src/storage — 本地 JSON 持久化

## 模块职责

负责解析 `user-data/` 目录位置、创建缺失目录、以原子替换方式读写 `todos.json` 与 `settings.json`，以及启动时恢复数据和损坏文件保护。数据模型来自 `labeltodo-core`；运行日志由 `logging` 模块写入同级 `logs/` 目录。

## 文件与子模块

| 文件 | 职责 |
|---|---|
| `mod.rs` | `Storage::from_env()`/`Storage::open()` 返回 `(Storage, LoadedData)`；`load_file` 按字节读取、解析、损坏备份与写保护；`save_tasks`/`save_settings`；`LoadedData`（`tasks`/`settings`/`notices`）及 `#[cfg(test)]` storage 测试 |
| `paths.rs` | 定位 `user-data/`：优先 `LABELTODO_DATA_DIR` 环境变量；debug 构建取仓库根 `user-data/`；release 取 `current_exe()` 同目录 `user-data/` |
| `atomic.rs` | 原子写 JSON：写入 `<name>.json.tmp` → `sync_all()` → `fs::rename` 原子替换目标文件；失败清理 `.tmp` |

## 接口与数据流

- 写入流程：调用方传入数据 → 构造 `TasksFile`（含 `version: 1`，每个 `Task.label` 保存颜色/拖出状态/位置/吸附边/折叠状态）或 `Settings`（含 `labelStyle`）→ `serde_json::to_vec_pretty` → 写 `.tmp` 并 flush → 原子替换目标 JSON。
- 读取流程：启动时对两个文件分别 `fs::read` 字节 → `serde_json::from_slice` 解析并检查 `version == 1` → `normalize_tasks`（补齐/规范化颜色、未拖出任务清空窗口状态、清理无吸附边的 collapsed）/ `sanitize_settings`（含 `label_style` 回退 `classic`）；文件不存在时返回默认值并允许写入；读取失败锁定该文件写入；解析失败（含坏 UTF-8）改名备份原字节后允许写入新文件。旧版 `todos.json` 没有 `detached` 字段时按 `false` 处理（主卡片展示、不启动标签窗口）。
- 损坏/读取失败原因通过 `logging` 写入 `logs/labeltodo-YYYY-MM-DD.log`（原 `notices` 字段保留给内部/测试，但不再在界面展示）。

## 错误处理与边界

- JSON 解析失败（含非法 UTF-8）、版本不支持或任务校验失败：将原文件重命名为 `<name>.corrupt-<毫秒时间戳>.json` 保留原字节后用默认值启动；若读取失败或改名失败则**保留原文件不动**，本次运行对应 `save_*` 直接返回“文件受保护”错误，绝不覆盖唯一原件；待办与设置状态独立。
- 目录创建或写入失败返回中文 `Err(String)`（如“写入文件失败（…），请确认 user-data 目录可写”），同时写入日志文件记录详细原因；任务写入在 `AppState.tasks` 锁内串行，设置写入在 `AppState.inner` 锁内串行。
