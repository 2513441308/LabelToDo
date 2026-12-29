# 实际变更 · 项目初始化、规范接入、docs 分子目录与 crates 工作区

## 日期、版本、基线和原有改动

- 日期：2026-12-29
- 版本：0.1.0（首个基线提交，之前目录非 Git 仓库，仅有空的 `AGENTS.md`/`README.md` 与 `third_party/`）

## 关联问题、方案与确认范围

- 规范：`AGENTS.md` 与根目录 `project-development/`（v16，与上游提交 `ab97c45` 核对一致）。
- 需求基准：`docs/baseline/mvp-requirements.json`（R1–R9）。
- 方案草案：`docs/proposals/mvp-v1.md`。
- 本轮用户指令：推送到 `https://github.com/2513441308/LabelToDo.git`；修正 `docs/` 未分子文件夹的问题（按规范分类存放）；补充缺失的 `crates/` 目录。

## 实际文件、行为前后和原因

- 克隆 6 个参考项目浅克隆到 `third_party/`（不纳入主 Git），另克隆规范仓库并复制 `project-development/` 到根目录。
- 初始化 Tauri 2 + React 19 + TS 骨架（`src/`、`src-tauri/`），配置透明无边框置顶窗口与托盘特性、全局快捷键插件。
- 建立 Cargo workspace（根 `Cargo.toml`），包含 `src-tauri` 与 `crates/core`（`labeltodo-core` 纯 Rust 核心 crate），`src-tauri` 通过 path 依赖引用 `labeltodo-core`；`src-tauri` 依赖 `labeltodo-core` 保证 workspace 接线有效。
- `docs/` 按规范模板类型分子目录：`proposals/`、`baseline/`、`changes/`、`incidents/`、`handoffs/`，规则见 `docs/README.md`；草案移至 `docs/proposals/mvp-v1.md`。
- `.gitignore` 忽略 `third_party/`、`/target/`、`src-tauri/target/`、`node_modules/`、`dist/`、`user-data/`。

## 兼容、升级及恢复

- 纯新增基线，无历史用户数据需要迁移；规范副本保留 `project-development/VERSION` 与相对路径结构。

## 验收编号、环境、命令、实测与结果

- 环境：Windows 10 (10.0.19045) x64、rustc/cargo 1.100.0（MSVC）、VS BuildTools 2022、WebView2 159、Node 26.13.1、pnpm 12.23.0。
- 已执行并通过：
  - `python -B project-development/scripts/skill_identity.py project-development --reference third_party/project-workflow-skills --revision ab97c4515ac95932a090366c6b0947297e60d214` → `matches: true`，退出码 0。
  - `pnpm build`（`tsc && vite build`）→ 成功产出 `dist/`。
  - `cargo check`（src-tauri 包）与 `cargo build`（src-tauri）→ 编译并链接成功。
  - 冒烟运行 `labeltodo.exe` → 窗口 `LabelToDo` 正常创建，6 秒未退出，随后手动关闭。

## 适用时记录批次、产物摘要与数据位置

- 调试二进制：`src-tauri/target/debug/labeltodo.exe`（迁移到 workspace 后重新构建的路径以根目录 `target/debug/labeltodo.exe` 为准）。

## 未验证项、原批失败与补跑、影响和后续动作

- 未验证项：业务功能 V1–V5 均未实现、未验证；NSIS 正式打包（`pnpm tauri build`）尚未运行（属于后续交付步骤）。
- 补跑说明：本轮补齐 `crates/core` 与 docs 重组后，重新运行 `cargo check --workspace` 与 `pnpm build` 验证工程结构有效。

## 交付状态与适用的构建或发布记录

- 状态：骨架已验证，业务逻辑未开始；代码推送至 GitHub `2513441308/LabelToDo` 的 `main` 分支。
