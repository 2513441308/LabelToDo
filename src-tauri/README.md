<!-- readme-type: rust-module -->
# src-tauri — Tauri 桌面壳层

## 模块职责

`src-tauri` 是 LabelToDo 的 Rust 桌面应用包（包名 `labeltodo`），负责窗口生命周期、透明度与鼠标穿透、置顶、位置尺寸记忆、系统托盘、全局快捷键、本地 JSON 持久化，以及向前端暴露 IPC 命令。纯领域模型与规则来自依赖 `labeltodo-core`（`crates/core`）。

## 文件与子模块

| 路径 | 说明 |
|---|---|
| `Cargo.toml` | 包与 crate 配置；依赖 `tauri`（启用 `tray-icon`）、`tauri-plugin-global-shortcut`、`serde`、`serde_json`、`labeltodo-core` |
| `build.rs` | Tauri 构建脚本（生成上下文与权限 schema） |
| `tauri.conf.json` | 窗口（无边框/透明/置顶/隐藏任务栏）与 NSIS 打包配置（位于 `bundle.windows.nsis`） |
| `capabilities/default.json` | 主窗口权限白名单（最小权限原则，不开放前端 fs 权限） |
| `src/main.rs` | 桌面二进制入口，调用 `labeltodo_lib::run()` |
| `src/lib.rs` | Tauri Builder 组装入口（插件、托盘、命令、快捷键、状态管理） |
| `src/commands/` | IPC 命令处理模块 |
| `src/storage/` | `user-data/` 路径解析与 JSON 原子持久化模块 |
| `src/window/` | 窗口行为、穿透切换、位置记忆、托盘菜单模块 |
| `icons/` | `tauri icon` 生成的应用图标（由工具生成，豁免手写 README） |
| `gen/` | Tauri 构建生成的 schema（自动生成，豁免 README，不进 Git） |

## 接口与数据流

- 前端 → `invoke`（`src/commands/`）→ 调用领域规则（`labeltodo-core`）→ 更新内存状态 / 调用 `src/storage/` 写 JSON / 调用 `src/window/` 改窗口状态 → 返回结果或 emit 事件通知前端。
- `user-data/` 位置：正式版位于 `LabelToDo.exe` 同目录的 `user-data/`；开发调试版（`target/` 下运行）落到项目根目录 `user-data/`。
- 快捷键与托盘事件在 Rust 侧直接调用 `src/window/` 的统一入口，与前端按钮走同一条穿透切换逻辑。

## 错误处理与边界

- 文件写入失败（如目录只读、磁盘满）返回 `Result<..., String>` 给前端提示，不 panic；内存态与磁盘写入失败状态需让前端可见。
- 损坏的 JSON 文件先改名备份（`*.corrupt-<时间戳>.json`）再使用默认值启动，绝不静默覆盖唯一副本。
- 穿透状态下禁止隐藏托盘图标或注销全局快捷键，确保用户始终能退出穿透（`Ctrl+Alt+G` / 托盘菜单）。

## 验证命令

在仓库根目录执行：

```bash
cargo check --workspace
cargo clippy -p labeltodo --all-targets
```
