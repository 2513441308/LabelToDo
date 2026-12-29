# 实际变更 · 目录 README 分类标准、校验脚本与 Apache-2.0 许可

## 日期、版本、基线和原有改动

- 日期：2026-12-29
- 基于提交：`b72848a`（初始骨架、规范接入、docs 分子目录与 crates 工作区）
- 本次新增要求：每个项目目录都必须有 README；规范中补齐此规则且不同类型目录的 README 标准格式应有所不同；许可证确定为 Apache-2.0。

## 关联问题、方案与确认范围

- 核查结果：`project-development/`（v16）与旧 `AGENTS.md` 均**未规定**目录 README 规则，仅在 `inspect_project.py` 的探测文件名列表中提及 `README.md`。
- 方案：
  1. 作为**项目级扩展规范**写入 `AGENTS.md` 第 4 节（不修改 `project-development/` 上游副本，保持 `skill_identity` 与上游 `ab97c45` 一致）；
  2. 在 `docs/README.md` 写出 8 种目录类型的 README 标准模板与必需章节；
  3. 新增确定性检查脚本 `scripts/check_readmes.py`（读取首行 `<!-- readme-type: ... -->` 标记并校验对应类型的必需 `##` 标题）；
  4. 目录类型：`root`、`docs`、`crate`、`rust-module`、`frontend-dir`、`asset-config`、`test`、`vendor`；
  5. 豁免目录写入规则与脚本：构建产物/缓存（`.git`、`node_modules`、`target`、`dist`、`src-tauri/gen`、`src-tauri/icons`、`user-data`）、上游规范副本 `project-development/`、第三方克隆子仓库 `third_party/*/`；
  6. 许可证采用 Apache License 2.0（用户确认“许可证使用Apache-2”）。

## 实际文件、行为前后和原因

- **新增**：
  - `LICENSE`：Apache License 2.0 标准全文（202 行，从 apache.org 获取）。
  - `THIRD_PARTY_NOTICES.md`：第三方参考项目许可证清单与引用红线（PaperTodo 非商业，其余 MIT）。
  - `scripts/check_readmes.py` 与 `scripts/README.md`：目录 README 规范自动校验脚本（剪枝遍历豁免目录；退出码 0/1/2）。
  - 各目录 `README.md`（共 25 个检查目录）：根目录升级为 `root` 格式；`docs/` 及 5 个子目录为 `docs` 格式；`crates/`、`crates/core/` 为 `crate` 格式；`src-tauri/`、`src-tauri/src/`、`src-tauri/src/{commands,storage,window}/`、`crates/core/src/` 为 `rust-module` 格式；`src/` 及 `components/hooks/types/utils` 为 `frontend-dir` 格式；`assets/`、`scripts/`、`src-tauri/capabilities/` 为 `asset-config` 格式；`tests/` 为 `test` 格式；`third_party/` 根为 `vendor` 格式。
  - `docs` 下的 `proposals/baseline/changes/incidents/handoffs` 各子目录 README（补齐此前空目录在 Git 中无法跟踪的问题）。
- **更新**：
  - `AGENTS.md`：新增“4. 目录 README 规范（项目级扩展规范）”（8 类模板、类型标记、校验脚本、豁免目录、空目录用 README 替代 `.gitkeep`）；许可证节更新为 Apache-2.0。
  - `docs/README.md`：新增目录 README 标准模板说明与各子目录索引。
  - `README.md`：按 `root` 标准重排章节，新增“开发规范与文档”“许可证”节。
  - `.gitignore`：`third_party/` 改为 `third_party/*` + `!third_party/README.md`，使 `third_party/README.md` 入库同时仍忽略参考克隆子仓库。
  - 根 `Cargo.toml` 增加 `[workspace.package]`（`version`/`edition`/`license = "Apache-2.0"`/`rust-version`），`src-tauri/Cargo.toml` 与 `crates/core/Cargo.toml` 继承 `edition.workspace`/`license.workspace`/`rust-version.workspace`。
  - `package.json` 增加 `"license": "Apache-2.0"`；`src-tauri/tauri.conf.json` 的 `bundle` 增加 `"licenseFile": "../LICENSE"`。
  - `docs/baseline/mvp-requirements.json`：`decisions` 补充 `license` 与 `directoryReadmes` 条目。
- **删除**：`tests/.gitkeep`、`src-tauri/src/{commands,storage,window}/.gitkeep`（由各目录 README 取代占位作用）。

## 兼容、升级及恢复

- 纯增量文档与配置变更，无业务代码逻辑修改；原有构建命令与环境不变。
- 若后续上游 `project-workflow-skills` 需要同步此目录 README 规则，需单独修改上游仓库并发布版本，再更新 `project-development/` 副本与 `skill_identity` 参考提交。

## 验收编号、环境、命令、实测与结果

- 环境：Windows 10.0.19045 x64、Python 3.15.2、rustc/cargo 1.100.0、Node 26.13.1、pnpm 12.23.0。
- 已执行并通过（在最后一次编辑后）：
  - `python -B scripts/check_readmes.py` → `OK: 25 directorie(s) have type-valid README.md`，退出码 0。
  - 负向测试（临时目录构造文档树）：合法树返回 0；删除 `docs/proposals/README.md` 返回 1；类型标记改成 `crate` 返回 1。
  - `cargo check --workspace` → 成功（含 `labeltodo-core` 与 `src-tauri`，继承 `[workspace.package]` 后配置解析通过）。
  - `pnpm build`（`tsc && vite build`）→ 成功。
- 先前验证仍有效：`skill_identity.py` 对 `project-development/` 与上游 `ab97c45` 比对 `matches: true`（本次未改动该目录）。

## 适用时记录批次、产物摘要与数据位置

- 无新增构建产物；`dist/` 为前端构建输出（已忽略）。

## 未验证项、原批失败与补跑、影响和后续动作

- 未运行 NSIS 实际打包（`pnpm tauri build`），`bundle.licenseFile` 配置已通过 `cargo check` 的 `tauri-build` schema 校验，但安装包内许可页展示待正式打包步骤（V5）时验证。
- 未改 `project-development/` 上游规范副本：目录 README 规则目前属于本项目 `AGENTS.md` 扩展规范；是否同步到用户的 `project-workflow-skills` 上游仓库需另行确认。

## 交付状态与适用的构建或发布记录

- 状态：已实施并本地验证；待提交并推送到 `https://github.com/2513441308/LabelToDo.git`。
- 业务功能 V1–V5 仍未实施（与上一提交一致）。
