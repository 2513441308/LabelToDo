# 实际变更 · 修复 tauri dev 时 Vite 监听 locked DLL 导致的 EBUSY 崩溃

## 日期、版本、基线和原有改动

- 日期：2026-12-30；基线：`0b4dbf4`（已推送的图标与 README 修复提交）。
- 变更性质：开发模式启动故障修复（`pnpm tauri dev` 的 `beforeDevCommand` 失败），不影响业务逻辑、数据格式与窗口行为。

## 关联问题、方案与确认范围

- 用户报错：
  ```text
  Error: EBUSY: resource busy or locked, watch 'D:\WorkDir\LabelToDo\target\debug\build\labeltodo\<hash>\out\labeltodo_lib.dll'
  Error The "beforeDevCommand" terminated with a non-zero status code.
  ```
- 根因：`vite.config.ts` 的 `server.watch.ignored` 只排除了 `src-tauri/`、`third_party/`、`project-development/`，未排除项目根下的 Rust 构建目录 `target/`。Vite 开发服务器递归监听仓库根时，cargo/rustc 正在写入或占用 `target/debug/build/labeltodo/.../out/labeltodo_lib.dll`；Windows 上对这个被占用文件的 `fs.watch` 抛出 `EBUSY`，导致 Vite 进程退出、`pnpm tauri dev` 的 `beforeDevCommand` 失败。
- 修复：在 `vite.config.ts` 的 `server.watch.ignored` 增加 `**/target/**`、`**/dist/**`、`**/user-data/**`。`target/` 是 Rust 构建产物，`dist/` 是前端构建产物，`user-data/` 是运行时数据，均不需要触发前端热更新。

## 实际文件、行为前后和原因

- `vite.config.ts`：
  - 之前：`ignored: ["**/src-tauri/**", "**/third_party/**", "**/project-development/**"]`。
  - 之后：额外忽略 `**/target/**`、`**/dist/**`、`**/user-data/**`。
- 源码与界面文件（`src/` 下非上述目录）仍正常被监听，热更新不受影响。
- 未修改 `src-tauri/tauri.conf.json` 与业务代码。

## 兼容、升级及恢复

- 仅开发环境 Vite 配置变化；生产构建、发布 exe、NSIS 安装包与数据结构不受影响。

## 验收编号、环境、命令、实测与结果

环境：Windows 10.0.19045 x64、Node 26.13.1、pnpm 12.23.0、Vite 7.3.8。

| 检查 | 命令/方式 | 结果 |
|---|---|---|
| 修复前复现 | Python 以独占共享模式锁定 `target/debug/build/labeltodo/*/out/labeltodo_lib.dll`，启动 `pnpm dev --host 127.0.0.1` | 复现成功：Vite 4 秒内以 `EBUSY ... watch labeltodo_lib.dll` 退出（退出码 1），与用户报错一致 |
| 修复后对照 | 同样锁定该 DLL，启动 `pnpm dev --host 127.0.0.1` | 通过：4 秒后进程仍存活，`http://127.0.0.1:1420/` 返回 200，无 EBUSY |
| 从源码启动 | 临时隔离 `LABELTODO_DATA_DIR`，执行 `pnpm tauri dev` | 通过：日志无 EBUSY，创建 `Tauri Window` 标题 `LabelToDo`，进程为 `target/debug/labeltodo.exe`；测试后结束进程树 |
| 前端类型与构建 | `pnpm build` | 通过（`tsc && vite build`） |
| Rust 测试与静态检查 | `cargo test --workspace`、`cargo clippy --workspace --all-targets -- -D warnings` | 通过（10 个测试通过，clippy 0 warning） |
| 目录 README 与文档链接 | `python -B scripts/check_readmes.py`；现行 Markdown 相对链接扫描 | 通过（31 个目录合规；链接 0 断链） |

## 未验证项、原批失败与补跑、影响和后续动作

- 无新增未验证项；此修复针对用户本机报错原样复现并验证。
- 说明：若 cargo 自身因文件被其他进程长期占用而无法覆盖 `target/` 下产物，那是构建锁/进程占用问题，不属于 Vite 监听范围；本次仅修复开发服务器崩溃。

## 交付状态与适用的构建或发布记录

- 状态：修复完成并已本地复测；仅开发配置变化，未重新打包（发布 exe 不含 Vite 开发服务器）。变更待提交推送。
