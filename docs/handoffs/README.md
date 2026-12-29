<!-- readme-type: docs -->
# docs/handoffs — 任务交接单

## 用途与范围

用于跨会话、换模型、阶段暂停或多人协作时的任务交接（对应 `handoff-context` 专项与 `assets/handoff.md` 模板）。

- 收录：当前目标与有效约束、已完成/未完成项、在途操作与副作用、未验证项、下一步入口与关键文件位置。
- 不收录：长期项目规范（放 `AGENTS.md`）、方案正文（放 `docs/proposals/`）。

## 写作与命名规则

- 文件命名：`YYYY-MM-DD-<主题>.md`。
- 用规范脚本生成模板：
  ```bash
  python -B project-development/scripts/document.py handoff docs/handoffs/YYYY-MM-DD-<主题>.md --topic "<主题>"
  ```
- 交接内容须基于真实现场核对（工作区差异、已发生副作用、验证状态），不能只抄上一位执行者的自述；交接后验证完成再更新状态。

## 当前索引

当前为空（尚无正式交接单；日常单轮任务进度记录在 `docs/changes/`）。
