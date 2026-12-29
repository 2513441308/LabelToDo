# 实际变更 · 草案目录按状态与专项归档（吸取 CADCraft 规范）

## 日期、版本、基线和原有改动

- 日期：2026-12-29
- 基于提交：`662c596`（`docs: add detailed MVP proposal v2 for review`）
- 用户要求：`docs/proposals` 下每个专项的草案要细分子文件夹；旧版本直接放入专门的旧版/废弃子文件夹；参考 `D:\WorkDir\CADPRO\cadcraft\docs`、`D:\WorkDir\CADPRO\docs`（实际有效样本为 `cadcraft/project-notes/proposals/` 与 `CADPRO/docs/maintenance/workspace-rules.md` §4），吸取精华写入规范。

## 关联问题、方案与确认范围

- 调研参考仓库后提炼的规则（写入本项目 `AGENTS.md` §4.1、`docs/README.md`、`docs/proposals/README.md`）：
  1. **状态 → 专项 → 主稿三级目录**：`docs/proposals/{01-待评审,02-部分实施,03-待验证,04-已实施}/<专项名>/YYYY-MM-DD-<中文主题>.md`；
  2. **状态变化移动原稿**（`git mv`），保留 `YYYY-MM-DD-` 首稿日期、专项名跨状态一致，同步更新总索引与引用，不复制留副本/重复跳转页；
  3. **一个专项一份主草案**：小修订原地编辑，版本号只写在标题和修订历史，文件名不带版本号、不建版本号子目录；
  4. **旧版/废弃稿专门归档**：移入 `<专项>/废弃与旧版/`，旧稿文件名带 `-v<旧版本>`、废弃方案带 `-废弃` 并在文首注明原因与替代稿链接；该目录自身有 `README.md` 列表；
  5. **总索引 `docs/proposals/README.md`**：只做导航和状态表（模块、日期、主稿链接、进展与证据），不堆正文；
  6. **草案与证据分离**：草案状态迁移必须在 `docs/changes/` 有实测证据，不能仅改状态；
  7. **主稿六项必备**：现状与证据、目标/范围/排除、流程与异常恢复、修改位置/接口/数据、难点与取舍（多路线对比）、预期效果与验收（V 编号）；
  8. 自动校验：`scripts/check_readmes.py` 新增 `docs/proposals` 四类状态固定、禁止草案平铺/放状态目录根、主稿与旧稿命名规则检查。

## 实际文件、行为前后和原因

### 目录与文件变动
- 新建状态目录：`docs/proposals/02-部分实施/`、`03-待验证/`、`04-已实施/`（各带 `README.md`）。
- 重组 `01-待评审/`：
  - `mvp-v2.md` → `docs/proposals/01-待评审/mvp/2026-12-29-MVP开发草案.md`（主稿，标题 v2；补全相对链接与状态“待评审”）；
  - `mvp-v1.md` → `docs/proposals/01-待评审/mvp/废弃与旧版/2026-12-29-MVP开发草案-v1.md`，文首添加“历史版本提示，被 v2 替代”；
  - 新增 `docs/proposals/01-待评审/README.md`、`.../mvp/README.md`、`.../mvp/废弃与旧版/README.md`。
- 重写 `docs/proposals/README.md`：完整规则（状态目录、命名、原地修订、旧版归档、六项必备内容、索引）与状态表。
- 规范更新：`AGENTS.md` 新增 §4.1 “docs/proposals 组织规范（吸取 CADCraft 文档精华）”，并在项目概况更新现行草案路径；`docs/README.md` 更新 proposals 说明与索引。
- 引用更新（活文档）：`README.md`、`crates/core/README.md`、`src-tauri/src/README.md`、`src-tauri/src/commands/README.md`、`src/README.md`、`src/components/README.md`、`src/hooks/README.md` 全部改指新主稿路径，并把章节号同步到 v2 的 §5.x（原指向 v1 §4.x）。
- `scripts/check_readmes.py`：
  - `EXPECTED_TYPES` 新增 7 个目录（四个状态目录、`mvp`、`废弃与旧版`）；
  - 新增 `docs/proposals` 组织校验：状态目录白名单、禁止 `docs/proposals/*.md` 平铺、禁止状态目录根放草案、主稿 `YYYY-MM-DD-<主题>.md` 命名、废弃稿日期/版本/废弃后缀命名；
  - `scripts/README.md` 更新说明。
- 历史记录不批量改写：`docs/changes/2026-12-29-init-skeleton.md` 中当时路径保留；本记录说明迁移。

## 兼容、升级及恢复

- 纯文档/规范/校验脚本调整，未改业务代码、依赖、数据格式与构建配置。
- 旧路径 `docs/proposals/mvp-v1.md` / `mvp-v2.md` 不再保留（当前项目无外部依赖这些旧链接）；仓库内所有活文档引用已更新并核对链接有效。

## 验收编号、环境、命令、实测与结果

- 环境：Windows 10.0.19045 x64、Python 3.15.2。
- 最后一次编辑后运行：
  - `python -B scripts/check_readmes.py` → `OK: 31 directorie(s) have type-valid README.md`，退出码 0。
  - 负向测试（临时目录模拟）：平铺 `docs/proposals/flat.md` + 命名错误的 `01-待评审/mvp/草案.md` → 退出码 1（两条错误均报出）；非法状态目录 `99-未知状态` → 退出码 1。
  - 相对链接扫描（根 README/AGENTS/docs/**/*.md/各源码 README）→ `broken links: 0`。
  - 未改代码与配置，未重跑 `cargo check`/`pnpm build`（本轮无代码/配置变动）。

## 适用时记录批次、产物摘要与数据位置

- 无构建产物变更。

## 未验证项、原批失败与补跑、影响和后续动作

- 未验证项：草案规则对历史提交中旧链接的外部兼容性（无外部书签依赖）；业务代码未开始（仍待用户确认草案 §8 四项默认）。
- 后续：草案状态变化时按新规则 `git mv` 并更新 `docs/proposals/README.md` 与引用。

## 交付状态与适用的构建或发布记录

- 状态：已实施并本地验证；待提交推送至 `https://github.com/2513441308/LabelToDo.git`。
