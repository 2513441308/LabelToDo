<!-- readme-type: docs -->
# docs/changes — 变更记录

## 用途与范围

记录已实施的工程变更、里程碑与交付证据（对应 `change-record` 专项与 `project-development/assets/change.md` 模板）。

- 收录：实际改了什么、行为/结构前后差异、验证命令与实测结果、未验证项和后续动作。
- 不收录：未获确认的方案设想（放 `docs/proposals/`）、缺陷排障过程（放 `docs/incidents/`）。

## 写作与命名规则

- 文件命名：`YYYY-MM-DD-<主题>.md`。
- 用规范脚本生成模板，不覆盖已有文件：
  ```bash
  python -B project-development/scripts/document.py change docs/changes/YYYY-MM-DD-<主题>.md --topic "<主题>"
  ```
- 必须如实记录验证证据（命令、结果、环境）和未验证项；只改状态不写证据的变更不算完成。

## 当前索引

| 文件 | 日期 | 范围 |
|---|---|---|
| [`2026-12-29-init-skeleton.md`](2026-12-29-init-skeleton.md) | 2026-12-29 | 项目初始化、规范接入、docs 分子目录、crates 工作区 |
| [`2026-12-29-dir-readmes-and-apache-license.md`](2026-12-29-dir-readmes-and-apache-license.md) | 2026-12-29 | 分类目录 README 标准、校验脚本、Apache-2.0 许可 |
| [`2026-12-29-proposals-status-folders.md`](2026-12-29-proposals-status-folders.md) | 2026-12-29 | 草案按状态/专项归档与废弃旧版目录规则、校验更新 |
| [`2026-12-29-mvp-implementation.md`](2026-12-29-mvp-implementation.md) | 2026-12-29 | MVP S1–S4 实现、V1–V5 真机验证证据与待人工复核项 |
| [`2026-12-30-mvp-defect-fixes.md`](2026-12-30-mvp-defect-fixes.md) | 2026-12-30 | 存储恢复保护、退出确认、穿透编辑保留、托盘/几何一致性修复与复测证据 |
| [`2026-12-30-source-start-guide-and-titlebar-icon.md`](2026-12-30-source-start-guide-and-titlebar-icon.md) | 2026-12-30 | README 源码启动步骤、卡片标题栏应用图标与发布版复验 |
| [`2026-12-30-vite-watch-ignore-target.md`](2026-12-30-vite-watch-ignore-target.md) | 2026-12-30 | 修复 `pnpm tauri dev` 因 Vite 监听被占用 DLL 报 EBUSY 退出 |
| [`2026-12-30-theme-and-settings-panel.md`](2026-12-30-theme-and-settings-panel.md) | 2026-12-30 | 淡黄色默认主题、设置面板（颜色/调色盘/透明度/置顶/恢复默认）与持久化 |
| [`2026-12-30-logging-and-export.md`](2026-12-30-logging-and-export.md) | 2026-12-30 | 错误只写按天日志（保留 7 天）、移除界面错误条、待办/日志系统另存为 |
| [`2026-12-30-task-label-windows.md`](2026-12-30-task-label-windows.md) | 2026-12-30 | 历史：独立吊牌初版、样式及当时的主卡片贴边行为 |
| [`2026-12-30-task-label-exclusive.md`](2026-12-30-task-label-exclusive.md) | 2026-12-30 | 历史：任务互斥、移除主卡片贴边隐藏、旧拖出飞入动画 |
| [`2026-12-30-row-drag-smoothness.md`](2026-12-30-row-drag-smoothness.md) | 2026-12-30 | 现行任务行跟随、标签交接与贴边动画；[方案与 V9–V11](../proposals/04-已实施/task-label-motion/2026-12-30-任务拖拽与贴边动画.md) |
| [`2026-12-30-windows-drag-stability.md`](2026-12-30-windows-drag-stability.md) | 2026-12-30 | 预览取消、温备释放、并发拖动与本地诊断真机复测 |
