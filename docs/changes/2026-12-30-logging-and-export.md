# 实际变更 · 错误写日志与待办/日志另存为

## 日期、版本、基线和原有改动

- 日期：2026-12-30；基线：`fdc58c7`（淡黄色主题与设置面板）。
- 变更性质：用户确认的功能扩展，对应提交 `7808590`（日志与移除界面错误条）与 `f9848fa`（rfd 另存为）。

## 关联问题、方案与确认范围

- 用户要求：错误不要在界面显示，改为写入 `user-data/logs/labeltodo.log`（按天轮转，保留最近 7 天）；启动损坏、快捷键失败、保存失败等只记日志；“另存为”支持待办（JSON/Markdown/TXT）与日志，使用系统保存对话框。
- 确认范围：`logging.rs` 按天文件名 `labeltodo-YYYY-MM-DD.log`、UTC 日期、启动/退出清理 7 天前日志；移除 `LoadState.startupNotice`、前端错误条与 `settings-save-error` 事件；`export_tasks_save_as`/`export_logs_save_as` 命令与设置面板按钮；`rfd 0.15`（`default-features=false`）使用系统保存对话框并登记 `THIRD_PARTY_NOTICES.md`。

## 实际文件、行为前后和原因

- **日志**：新增 `src-tauri/src/logging.rs`（`init`、`info`/`warn`/`error`、`export_content`、`now_day`、7 天清理）与 `commands/logging.rs`（`log_message`）；`lib.rs` 在 `setup` 首先调用 `logging::init`，所有原先 `eprintln!` 与界面错误改走日志；`crates/core` 移除 `LoadState.startupNotice`；前端新增 `src/hooks/logging.ts`，删除错误条/启动提示条渲染与 `saveError` 状态。
- **另存为**：新增 `src-tauri/src/commands/export.rs`（`export_tasks_content` 支持 `.json`/`.md`/`.txt`，文本导出把换行替换为空格并保留完成标记；`export_logs_save_as` 拼接当前保留日志，空日志写“（暂无日志）”）；`SettingsPanel` 增加“数据与日志”区“待办另存为… / 日志另存为…”按钮；`useWindowSettings.exportTasks/exportLogs`；`rfd` 写入 `THIRD_PARTY_NOTICES.md`。
- **行为前后**：之前错误在卡片顶部显示提示条，无法导出数据/日志；之后界面保持干净，错误统一落盘日志，设置面板可另存为待办三种格式与日志文本。

## 兼容、升级及恢复

- `todos.json`/`settings.json` 格式不变；旧 `settings.json` 缺 `labelStyle` 使用默认 `classic`。
- 日志目录自动创建；写入失败不会阻塞主流程；导出取消不写文件。

## 验收编号、环境、命令、实测与结果

环境：Windows 10.0.19045 x64、Rust stable MSVC、WebView2 159、Node 26.13.1、pnpm 12.23.0。

| 检查 | 命令/方式 | 结果 |
|---|---|---|
| Rust 测试（含导出 3 格式单测、边缘吸附单测） | `cargo test --workspace` | 通过：13 个测试（core 6；lib 7：storage 4、export 1、labels 2） |
| 严格静态检查 | `cargo clippy --workspace --all-targets -- -D warnings` | 通过（0 warning） |
| 前端类型与构建 | `pnpm build` | 通过（`tsc && vite build`，52 modules） |
| 另存为对话框 | 调试版隔离实例：设置面板点击“待办另存为…/日志另存为…”，枚举 PID 窗口 | 通过：两次均弹出 `#32770`“另存为”对话框；关闭后无残留对话框且应用存活 |
| 导出内容单测 | `cargo test -p labeltodo --lib commands::export` | 通过：JSON 保留文本/完成状态与换行；Markdown `# LabelToDo 待办` + `- [x]/- [ ]`；TXT `[x]/[ ]` 且换行替换为空格 |
| 日志路径与无界面错误条 | 隔离数据实例 + 旧回归脚本 `$TEMP/labeltodo-audit-smoke-f9.py fixed` | 通过（12 项）：保存失败退出保留编辑/重试退出；启动坏字节备份并写日志；界面不存在 `.notice-text/.notice-bar` |
| 设置功能回归 | `$TEMP/labeltodo-settings-e2e.py` | 13 项全部通过（颜色/调色盘/透明度/深色主题/置顶/恢复默认/穿透/重启持久化/旧配置兼容） |
| 发布构建与冒烟 | `pnpm tauri build`；`$TEMP/labeltodo-release-smoke.py` | 通过：release exe 与 `LabelToDo_0.1.0_x64-setup.exe`（2.08 MiB）生成；便携版/安装版写入同目录 `user-data/todos.json`、托盘退出成功 |

## 未验证项、原批失败与补跑、影响和后续动作

- 系统保存对话框内逐级目录选择/实际点击“保存”写入目标路径未自动化（已验证对话框弹出/取消与导出内容单测；`fs::write` 路径为 `rfd::FileDialog::save_file()` 返回值）。
- 真实中文 IME 与多显示器 DPI 未重新逐键验证。
- 日志按天轮转清理逻辑有核心函数实现，未跨真实日期边界等待 7 天验证。

## 交付状态与适用的构建或发布记录

- 状态：实现、单测与隔离实例验证通过；两个提交已完成，随后与任务标签改动一并推送 `origin/main`。
