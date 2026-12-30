<!-- readme-type: rust-module -->
# src-tauri — Tauri 桌面壳层

## 模块职责

`src-tauri` 是 LabelToDo 的 Rust 桌面应用包（包名 `labeltodo`），负责窗口生命周期、透明度与鼠标穿透、置顶、位置尺寸记忆、系统托盘、全局快捷键、本地 JSON 持久化，以及向前端暴露 IPC 命令。纯领域模型与规则来自依赖 `labeltodo-core`（`crates/core`）。

## 文件与子模块

| 路径 | 说明 |
|---|---|
| `Cargo.toml` | 包与 crate 配置；依赖 `tauri`（`tray-icon`）、`tauri-plugin-global-shortcut`、`serde`、`serde_json`、`labeltodo-core` |
| `build.rs` | Tauri 构建脚本（生成上下文与权限 schema） |
| `tauri.conf.json` | 窗口（无边框/透明/置顶/隐藏任务栏）与 NSIS 打包配置（位于 `bundle.windows.nsis`） |
| `capabilities/default.json` | 主窗口权限白名单（含窗口拖拽/缩放/置顶/显隐/事件/全局快捷键权限） |
| `src/main.rs` | 桌面二进制入口，调用 `labeltodo_lib::run()` |
| `src/lib.rs` | Tauri Builder 组装入口（全局快捷键插件、`AppState` 管理、`setup` 初始化存储/窗口恢复/托盘/快捷键、`on_window_event` 拦截关闭隐藏与几何防抖保存） |
| `src/commands/` | IPC 命令模块：`tasks.rs`、`settings.rs`、`window.rs` |
| `src/storage/` | `user-data/` 路径解析、原子写入与损坏备份恢复模块 |
| `src/window/` | 穿透、位置、托盘、快捷键与全局 `AppState` 模块 |
| `icons/` | `tauri icon` 生成的应用图标（由工具生成，豁免手写 README） |
| `gen/` | Tauri 构建生成的 schema（自动生成，豁免 README，不进 Git） |

## 接口与数据流

- 前端 → `invoke`（`src/commands/`）→ 调用领域规则（`labeltodo-core`）→ 调用 `src/storage/` 写 JSON 并更新内存 → 或调用 `src/window/` 改窗口状态并 emit 事件通知前端。
- `user-data/` 位置：正式 release 可执行文件同目录 `user-data/`；调试构建（`target/debug` 下运行）默认落到项目根 `user-data/`；环境变量 `LABELTODO_DATA_DIR` 可覆盖目录（用于隔离测试）。
- 全局快捷键、托盘菜单与前端按钮统一调用 `src/window/` 的同一入口切换穿透/置顶/显隐。

## 错误处理与边界

- 文件写入失败（如目录只读、磁盘满）返回面向用户的中文 `Err(String)` 给前端显示提示条，不 panic；写盘失败时不更新内存已持久化快照。
- 损坏 JSON/坏 UTF-8 启动时按原字节改名备份为 `*.corrupt-<毫秒>.json` 后用默认值启动并通过 `load_state` 的 `startupNotice` 提示；若读取失败或备份改名失败，本次运行锁定该文件写入，禁止覆盖原文件，待办与设置相互独立。
- 托盘不可用时禁用穿透、恢复任务栏显示，`×`/系统关闭请求改为退出；快捷键注册失败时降级到托盘与 UI 按钮并在 `startupNotice` 提示。
- 点窗口 `×` 或系统关闭请求时：有托盘则隐藏到托盘；托盘不可用则请求退出。托盘“退出 LabelToDo”发送 `exit-requested`，前端串行保存并回传 `finish_exit(saved)`：保存成功才 flush 几何并退出；失败保持窗口可交互并显示错误供重试。

## 验证命令

在仓库根目录执行：

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
pnpm tauri build
```
