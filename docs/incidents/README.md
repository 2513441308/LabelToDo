<!-- readme-type: docs -->
# docs/incidents — 问题与排障记录

## 用途与范围

登记缺陷、故障、运行异常及十步排障与根因分析记录（对应 `troubleshooting` 专项及 `assets/incident.md`、`assets/cause.md` 模板）。

- 收录：用户可见错误、复现步骤、正常对照、根因、影响范围、修复与预防方案、验收证据。
- 不收录：常规功能变更（放 `docs/changes/`）、未经确认的猜测性方案（放 `docs/proposals/`）。

## 写作与命名规则

- 文件命名：`YYYY-MM-DD-<问题简述>.md`。
- 用规范脚本生成模板：
  ```bash
  python -B project-development/scripts/document.py incident docs/incidents/YYYY-MM-DD-<问题简述>.md --topic "<问题简述>"
  ```
- 必须先记录“用户看到的错误现象 + 正常对照 + 复现步骤”，再做原因分析与修复；修复后按原操作独立复测并记录证据。

## 当前索引

| 文件 | 日期 | 问题 |
|---|---|---|
| [`2026-12-30-mvp-data-safety-and-window-state.md`](2026-12-30-mvp-data-safety-and-window-state.md) | 2026-12-30 | MVP 数据保全、退出保存、穿透编辑与托盘/几何缺陷复查 |
| [`2026-12-30-windows-drag-stability.md`](2026-12-30-windows-drag-stability.md) | 2026-12-30 | Windows 拖动取消、标签窗口无响应线索与独立复测 |
