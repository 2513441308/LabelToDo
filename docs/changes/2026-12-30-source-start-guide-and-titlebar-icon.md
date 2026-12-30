# 实际变更 · 源码启动说明与卡片标题栏图标

## 日期、版本、基线和原有改动

- 日期：2026-12-30；基线：`69456ed`（已推送的缺陷修复提交）。
- 变更性质：用户反馈 README 缺少从源码启动程序的明确步骤、运行中的程序看不到图标。属于既有 MVP 范围内的可用性/文档修复，未新增功能，未改变窗口默认行为（仍为无边框、`skipTaskbar: true` 的贴桌面卡片，`×` 隐藏到托盘，托盘“退出”退出）。

## 关联问题、方案与确认范围

- 用户可见问题：
  1. 根 README 仅列出 `pnpm tauri dev` 等常用命令，没有把“安装依赖 → 启动桌面程序 → 退出/数据位置”写成步骤，也未提醒只运行 `pnpm dev` 只启动前端网页、没有桌面壳层与托盘。
  2. 卡片窗口 `decorations: false` 且 `skipTaskbar: true`，Windows 不显示标题栏/任务栏图标；此前卡片左上角只有 7px 的 `.brand-dot` 圆点，没有应用图标。实际 exe、安装包和托盘已带蓝底白勾图标（已验证 exe 图标资源存在）。
- 修复方案：
  - 不改变 `skipTaskbar` 或无边框设计；在卡片标题栏左上角直接展示应用图标，并保持托盘/标题栏/安装包三处同一图标。
  - README 增补“从源码启动程序（开发模式）”分步说明、`pnpm dev` 与 `pnpm tauri dev` 的区别、图标位置与 Windows 托盘溢出区说明、数据目录与退出方式。

## 实际文件、行为前后和原因

- `README.md`：快速开始拆分为“从源码启动程序（开发模式）”“打包与运行”“其他检查命令”；明确先 `pnpm install` 再 `pnpm tauri dev`，说明该命令会先启动 Vite 再编译 Rust 打开卡片窗口；提醒 `pnpm dev` 仅启动网页；说明窗口不占任务栏、图标显示在卡片左上角/托盘/exe/安装包，以及 Windows `^` 隐藏图标区。
- `src/components/TitleBar.tsx`：引入 `src-tauri/icons/64x64.png`，将 `.brand-dot` 占位圆点替换为 `<img className="brand-icon">`（`alt="" aria-hidden`、禁止拖拽）。
- `src/styles.css`：移除 `.brand-dot`，新增 `.brand-icon`（18×18、圆角 4px、不拦截标题栏拖动事件）。
- `src/vite-env.d.ts`：新增 `/// <reference types="vite/client" />`，使 TypeScript 接受 PNG 静态资源导入。
- `src/README.md`、`src/components/README.md`：同步目录清单与标题栏描述。
- 未修改 `src-tauri/tauri.conf.json`、`src-tauri/icons/` 与 `src-tauri/src/window/tray.rs`；图标资源与托盘设置沿用既有实现。

## 兼容、升级及恢复

- 仅前端界面与 README 变化；数据格式、IPC、窗口行为不变，无迁移。
- 图标通过 Vite 导入并内联进构建产物（64×64.png 1.3KB，低于默认 4KB inline 阈值），不新增运行时文件依赖。

## 验收编号、环境、命令、实测与结果

环境：Windows 10.0.19045 x64、Rust 1.100.0 MSVC 2022、WebView2 159、Node 26.13.1、pnpm 12.23.0。

| 检查 | 命令/方式 | 结果 |
|---|---|---|
| 按 README 从源码启动 | 临时隔离 `LABELTODO_DATA_DIR`，执行 `pnpm tauri dev` | 通过：窗口进程为 `target/debug/labeltodo.exe`，创建 `Tauri Window` 标题 `LabelToDo`；日志显示 `Running target/debug/labeltodo.exe`，测试后已结束进程树 |
| 标题栏图标渲染（调试构建 + 临时 CDP 配置，不写入仓库/发布版） | WebView 检查 `.brand-icon` 并截取窗口内容 | 通过：`complete=true`、`naturalWidth=64`、`naturalHeight=64`，显示区域 18×18；截图确认卡片左上角显示蓝底白勾应用图标 |
| 前端类型与构建 | `pnpm build` | 通过（`tsc && vite build`，48 modules） |
| 发布构建与打包 | `pnpm tauri build` | 通过：`target/release/labeltodo.exe` 与 `LabelToDo_0.1.0_x64-setup.exe`（2.01 MiB） |
| 发布版便携与安装包运行 | 临时脚本启动便携 exe 与 NSIS `/S /D=` 安装版，真实键盘输入并托盘退出 | 通过：便携版写入 `PortableFixedOK`、安装版写入 `InstalledFixedOK`，均写入 exe 同目录 `user-data/todos.json`；托盘退出；临时目录已清理 |
| 图标资源核验 | `ExtractIconExW` 检查 `target/release/labeltodo.exe` | 通过：icon resources = 1（图标组与颜色/掩码位图有效；安装包同样 1 个） |
| Rust 测试与静态检查 | `cargo test --workspace`、`cargo clippy --workspace --all-targets -- -D warnings` | 通过（10 个测试通过，clippy 0 warning） |
| 目录 README 与文档链接 | `python -B scripts/check_readmes.py`；现行 Markdown 相对链接扫描 | 通过（31 个目录合规；链接 0 断链） |

## 未验证项、原批失败与补跑、影响和后续动作

- 当前宿主任务栏隐藏，无法目视验证 Windows 任务栏通知区域（托盘）中的图标显示与左键点击；已验证托盘代码使用 `app.default_window_icon()`、运行窗口 `WM_GETICON` 返回有效图标句柄、exe 图标资源存在，并在 README 说明 Windows 托盘图标可能位于 `^` 隐藏区。
- 真实中文输入法、多显示器 DPI 等前次未验证项状态不变。

## 交付状态与适用的构建或发布记录

- 状态：修复完成并已本地复测；发布版 exe 与 NSIS 安装包已按当前源码重建（位于 `target/release/`，不入库）。变更待提交推送。
