<!-- readme-type: docs -->
# docs 文档目录规范

## 用途与范围

按 `project-development` 规范中的文档职责分层存放项目文档，**不在 `docs/` 根目录直接堆放正文文件**（本索引与子目录 README 除外）。

| 子目录 | 收录内容 | 不收录 |
|---|---|---|
| `proposals/` | 开发草案，按 `01-待评审`/`02-部分实施`/`03-待验证`/`04-已实施` → `<专项>/` 归档，旧版入 `<专项>/废弃与旧版/`（规则见 [`proposals/README.md`](proposals/README.md)） | 已验收的变更流水（放 `changes/`） |
| `baseline/` | 已获用户确认的需求基准原件（目标、范围、验收编号与判据）各版本 | 未确认的设想（放 `proposals/`） |
| `changes/` | 已实施变更记录、里程碑记录、问题与进度记录 | 未实施方案（放 `proposals/`） |
| `incidents/` | 缺陷/问题登记、十步排障与根因分析记录 | 功能变更记录 |
| `handoffs/` | 跨会话、换模型或阶段交接单 | 长期规范（放 `AGENTS.md`） |

## 写作与命名规则

1. 每个子目录的 `README.md` 属于 `docs` 类型（顶部 `<!-- readme-type: docs -->`），必须包含本文件要求的三个必需章节：**用途与范围**、**写作与命名规则**、**当前索引**。
2. 新建文档时优先用规范脚本生成模板，不覆盖已有文件：
   - 开发草案：`python -B project-development/scripts/document.py proposal docs/proposals/<主题>-v<版本>.md --topic "<主题>"`
   - 变更记录：`python -B project-development/scripts/document.py change docs/changes/YYYY-MM-DD-<主题>.md --topic "<主题>"`
   - 问题单：`python -B project-development/scripts/document.py incident docs/incidents/YYYY-MM-DD-<主题>.md --topic "<主题>"`
   - 交接单：`python -B project-development/scripts/document.py handoff docs/handoffs/YYYY-MM-DD-<主题>.md --topic "<主题>"`
   - 需求基准：参照 `project-development/assets/baseline.json` 结构手写/更新 JSON。
3. 命名约定见各子目录 `README.md`；同一主题更新时保留历史版本或替代关系说明，不静默覆盖用户确认过的基准与验收判据。
4. 草案/基准/变更中的“状态”和“验收证据”分开写：状态变化必须有对应证据位置，不能只改状态文字。

## 目录 README 标准模板（全项目适用）

规范来源：`AGENTS.md` 第 4 节。校验命令：`python -B scripts/check_readmes.py`（退出码 0 表示全部合规）。
每个项目的自有手写目录都必须有 `README.md`，**首行写类型标记** `<!-- readme-type: <类型> -->`，并按类型包含下列固定 `##` 章节：

- **`root`（项目根目录）**：`项目简介`、`快速开始`、`目录结构`、`开发规范与文档`、`许可证`。
  面向首次访问者：讲清定位、功能、环境要求、常用命令、目录导航、规范入口和许可证。
- **`docs`（`docs/` 及子目录）**：`用途与范围`、`写作与命名规则`、`当前索引`。
  讲清收录/不收录什么、模板生成与命名规则、维护一个当前文件索引表。
- **`crate`（Rust workspace 成员目录）**：`Crate 定位`、`职责边界`、`公开模块`、`验证命令`。
  讲清 crate 名、依赖红线（如不依赖 Tauri/IO）、对外模块清单、可独立运行的 cargo 命令。
- **`rust-module`（Rust/Tauri 模块目录）**：`模块职责`、`文件与子模块`、`接口与数据流`、`错误处理与边界`。
  讲清模块归属、文件清单、对外函数/IPC 契约与状态数据流、失败与并发边界。
- **`frontend-dir`（前端源码目录）**：`目录职责`、`内容清单`、`依赖与约定`。
  讲清分层规则（组件/hooks/类型/工具）、当前导出内容与 Props/返回值、依赖方向与样式约束。
- **`asset-config`（资源、脚本、权限配置目录）**：`用途`、`清单`、`使用与维护约定`。
  讲清文件逐项用途、生成/更新命令、版权与权限最小化约定。
- **`test`（测试目录）**：`测试范围`、`运行方式`、`新增约定`。
  讲清覆盖对象、运行命令、按规范“只做必要测试”的新增/审批规则。
- **`vendor`（`third_party/` 参考仓库根目录）**：`参考项目清单`、`许可证与引用红线`、`更新方式`。
  讲清参考仓库来源/版本/许可证、禁止复制范围、重新克隆与更新命令；不修改克隆子仓库内容。

**豁免目录**（不要求 README）：`.git/`、`.github/`、`node_modules/`、`target/`、`dist/`、`user-data/`、`src-tauri/gen/`、`src-tauri/icons/`、`project-development/`（上游规范副本，保持完整性）、`third_party/*/`（第三方克隆子仓库）。新增/移动/删除目录时，同步更新 `scripts/check_readmes.py` 的 `EXPECTED_TYPES` 并跑通校验。

## 当前索引

| 路径 | 说明 |
|---|---|
| [`proposals/README.md`](proposals/README.md) | 开发草案总索引（状态 → 专项 → 主稿） |
| [`proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md`](proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md) | MVP 开发草案 v4（现行主稿，待验证） |
| [任务拖拽与贴边动画专项草案](proposals/04-已实施/task-label-motion/2026-12-30-任务拖拽与贴边动画.md) | 已实施方案补录；V9–V11 与实测证据入口 |
| [`proposals/03-待验证/mvp/废弃与旧版/`](proposals/03-待验证/mvp/废弃与旧版/README.md) | MVP 旧版草案归档（v1 历史版本） |
| [`baseline/mvp-requirements.json`](baseline/mvp-requirements.json) | MVP 需求基准原件（已确认要求、决定项、路径边界与验收条件） |
| [`changes/2026-12-29-init-skeleton.md`](changes/2026-12-29-init-skeleton.md) | 初始化骨架、规范接入、docs 分子目录与 crates 工作区变更记录 |
| [`changes/2026-12-29-dir-readmes-and-apache-license.md`](changes/2026-12-29-dir-readmes-and-apache-license.md) | 分类目录 README 标准、校验脚本与 Apache-2.0 许可 |
| [`changes/2026-12-29-proposals-status-folders.md`](changes/2026-12-29-proposals-status-folders.md) | 草案按状态/专项归档与旧版/废弃目录规则（吸取 CADCraft 规范） |
| [`changes/2026-12-29-mvp-implementation.md`](changes/2026-12-29-mvp-implementation.md) | MVP S1–S4 实现、V1–V5 真机验收证据与剩余待验证项 |
| [`changes/2026-12-30-mvp-defect-fixes.md`](changes/2026-12-30-mvp-defect-fixes.md) | 2026-12-30 缺陷修复、数据保全与窗口交互复测证据 |
| [`changes/2026-12-30-source-start-guide-and-titlebar-icon.md`](changes/2026-12-30-source-start-guide-and-titlebar-icon.md) | 2026-12-30 源码启动说明与卡片标题栏应用图标 |
| [`changes/2026-12-30-vite-watch-ignore-target.md`](changes/2026-12-30-vite-watch-ignore-target.md) | 2026-12-30 修复 Vite 监听 `target/` 导致 `pnpm tauri dev` EBUSY 崩溃 |
| [`changes/2026-12-30-theme-and-settings-panel.md`](changes/2026-12-30-theme-and-settings-panel.md) | 2026-12-30 淡黄色默认主题与设置面板 |
| [`changes/2026-12-30-logging-and-export.md`](changes/2026-12-30-logging-and-export.md) | 2026-12-30 错误只写日志（7 天轮转）与待办/日志另存为 |
| [`changes/2026-12-30-task-label-windows.md`](changes/2026-12-30-task-label-windows.md) | 历史：独立吊牌初版、样式及当时的主卡片贴边行为 |
| [`changes/2026-12-30-task-label-exclusive.md`](changes/2026-12-30-task-label-exclusive.md) | 历史：任务互斥、移除主卡片贴边隐藏、旧拖出飞入动画 |
| [`changes/2026-12-30-row-drag-smoothness.md`](changes/2026-12-30-row-drag-smoothness.md) | 2026-12-30 任务行跟随、标签交接与贴边动画验收 |
| [`proposals/04-已实施/settings/2026-12-30-主题与设置面板.md`](proposals/04-已实施/settings/2026-12-30-主题与设置面板.md) | 界面主题与设置面板草案 v1（已实施） |
| [`incidents/2026-12-30-mvp-data-safety-and-window-state.md`](incidents/2026-12-30-mvp-data-safety-and-window-state.md) | 数据保全与窗口交互缺陷的十步排障与根因记录 |
| [`proposals/README.md`](proposals/README.md) | 开发草案目录说明、状态流转与旧版归档规则 |
| [`baseline/README.md`](baseline/README.md) | 需求基准目录说明 |
| [`changes/README.md`](changes/README.md) | 变更记录目录说明 |
| [`incidents/README.md`](incidents/README.md) | 问题/排障记录目录说明 |
| [`handoffs/README.md`](handoffs/README.md) | 交接单目录说明（当前为空目录） |
