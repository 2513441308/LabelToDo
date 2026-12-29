# docs 文档目录规范

本项目按 `project-development` 规范中的文档职责分子文件夹存放，**不在 `docs/` 根目录直接堆放正文文件**（本索引除外）。

| 子目录 | 用途 | 对应规范模板 / 工具 | 命名约定 |
|---|---|---|---|
| `proposals/` | 开发草案、方案对比、范围与实施拆分 | `project-development/assets/proposal.md`（`scripts/document.py proposal`） | `<主题>-v<版本>.md`，如 `mvp-v1.md` |
| `baseline/` | 已获用户确认的需求基准原件（目标、范围、验收编号与判据）及变更版本 | `project-development/assets/baseline.json`、`requirement-baseline` 专项 | `<主题>-requirements.json`（或 `.md`），修订时另存新版本保留旧版 |
| `changes/` | 已实施变更记录、里程碑记录、问题与进度记录 | `project-development/assets/change.md`（`scripts/document.py change`） | `YYYY-MM-DD-<主题>.md` |
| `incidents/` | 缺陷/问题登记、十步排障与根因分析记录 | `project-development/assets/incident.md`、`cause.md` | `YYYY-MM-DD-<问题>.md` |
| `handoffs/` | 跨会话、换模型或阶段交接单 | `project-development/assets/handoff.md`（`scripts/document.py handoff`） | `YYYY-MM-DD-<主题>.md` |

## 使用规则

1. 新建上述任一类型文档时，使用 `python -B project-development/scripts/document.py <kind> docs/<子目录>/<文件名> --topic <主题>` 生成模板后填写，不覆盖已有文件。
2. 需求变化时：旧版基准/草案保留，另存新版本并在新文件中注明“替代关系”和受影响的需求/验收编号（见 `requirement-baseline`）。
3. 草案状态、实施进度、验收证据分开记录：草案中的“已实施待验”“已验证”必须有对应证据位置，不能只改状态文字。

## 当前索引

- 开发草案：[`proposals/mvp-v1.md`](proposals/mvp-v1.md)
- 需求基准：[`baseline/mvp-requirements.json`](baseline/mvp-requirements.json)
- 变更记录：[`changes/2026-12-29-init-skeleton.md`](changes/2026-12-29-init-skeleton.md)
