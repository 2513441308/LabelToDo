<!-- readme-type: docs -->
# docs/proposals — 开发草案

## 用途与范围

存放功能/架构/流程的开发方案与对比草案（对应 `project-development` 的 `development-proposal` 专项与 `assets/proposal.md` 模板）。

- 收录：新功能设计、技术路线对比、范围拆分、实施顺序与验收方式。
- 不收录：已确认需求基准原件（放 `docs/baseline/`）、已实施后的变更流水（放 `docs/changes/`）。

## 写作与命名规则

- 文件命名：`<主题>-v<版本>.md`，如 `mvp-v1.md`；重大修订另存新版本并在文首写明替代关系，保留旧版。
- 用规范脚本生成骨架，不覆盖已有文件：
  ```bash
  python -B project-development/scripts/document.py proposal docs/proposals/<主题>-v<版本>.md --topic "<主题>"
  ```
- 必须写清：需求编号（对应 `docs/baseline/`）、验收方式、排除范围、风险与防线、分步实施计划；文档状态（待确认/已确认/已实施）与验收证据分开记录。

## 当前索引

| 文件 | 主题 | 状态 |
|---|---|---|
| [`mvp-v2.md`](mvp-v2.md) | LabelToDo MVP 开发草案 v2（当前待确认版本） | 待用户确认后按 S1–S4 实施 |
| [`mvp-v1.md`](mvp-v1.md) | LabelToDo MVP 开发草案 v1（历史版本，被 v2 替代） | 保留作依据，不再修改 |
