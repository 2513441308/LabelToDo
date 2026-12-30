<!-- readme-type: docs -->
# docs/baseline — 需求基准

## 用途与范围

存放经用户确认的目标、范围、验收编号与判据原件（对应 `requirement-baseline` 专项与 `project-development/assets/baseline.json` 结构），作为后续实现和验收的对照基准。

- 收录：已确认需求（R 编号）、已确认默认决定、允许修改路径与受保护对象、验收方式（V 编号）。
- 不收录：未确认的推测或方案对比（放 `docs/proposals/`）、实现过程记录（放 `docs/changes/`）。

## 写作与命名规则

- 文件命名：`<主题>-requirements.json`（或同时提供可读的 `.md` 说明，但以 JSON 为准）。结构参照 `project-development/assets/baseline.json`。
- 每条需求写清原始要求与出处；每条验收写清对应需求编号、操作步骤与独立判据；范围变化时保留旧版并另存新版本，标注替代关系与受影响编号，不静默覆盖用户确认过的内容。

## 当前索引

| 文件 | 主题 | 说明 |
|---|---|---|
| [`mvp-requirements.json`](mvp-requirements.json) | LabelToDo MVP v1 | R1–R9 已确认要求、D1–D3 约定、路径边界、V1–V5 验收条件。该 JSON 是 2026-12-29 用户确认时的基准原件，`status` 字段保留确认时状态（骨架已验证，业务逻辑未实现）；实现与验收进展以主草案和 `docs/changes/` 为准 |
