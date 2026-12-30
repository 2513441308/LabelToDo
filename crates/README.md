<!-- readme-type: crate -->
# crates — 纯 Rust 核心 Crate 集合

## Crate 定位

本目录存放 LabelToDo 工作区（Cargo workspace）内的纯 Rust 核心 crate。核心 crate 承载不依赖桌面壳层的领域模型、校验与业务规则，供 `src-tauri`（或未来 CLI/服务端工具）通过 path 依赖复用。

- 已登记成员见根目录 `Cargo.toml` 的 `[workspace].members`（当前：`crates/core`）。

## 职责边界

- 允许：数据结构定义、纯函数逻辑、业务规则、serde 序列化/反序列化与纯内存校验。
- 不允许：在核心 crate 中直接调用 Tauri API（窗口、托盘、事件）或直接读写本地文件系统；窗口与持久化副作用留在 `src-tauri/` 模块中。
- 新增加入 `crates/` 的子 crate 需同步更新根 `Cargo.toml` workspace `members` 与 `scripts/check_readmes.py` 中的目录登记。

## 公开模块

- [`core/`](core/README.md)：包名 `labeltodo-core`，核心领域模型与规则 crate（已实现 `Task`/`Settings`/`LoadState` 等类型、校验/重排规则与单元测试，被 `src-tauri` 复用）。

## 验证命令

在项目根目录执行：

```bash
cargo check --workspace          # 检查全部 workspace 成员（含 src-tauri）
cargo check -p labeltodo-core    # 仅检查纯核心 crate（不编译 Tauri 壳层）
```
