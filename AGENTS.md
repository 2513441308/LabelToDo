# LabelToDo 项目规则

## 1. 项目开发规范 Skill（必须遵守）

本项目已安装 `project-development` 规范 Skill（来源：`2513441308/project-workflow-skills`，当前版本 v16）。

- **唯一主入口**：`project-development/SKILL.md`（版本标记：`project-development/VERSION`）。
- 接到新任务、补充要求或范围变化时，**必须先读取并执行 `project-development/SKILL.md`**：
  1. **先确认，再开工**：只用已提供的信息复述用户目标、明确要求、推测、范围、交付物与验收方式，指出关键分歧；然后结束本轮，等待用户明确确认。确认前不调查项目代码、不运行脚本、不修改或委派（只读咨询、纯解释除外）。
  2. **同范围继续**：用户已明确确认的同一任务接着执行；重大改变、越界或默认行为/接口/交付范围变化时暂停并重新确认。
  3. **写入前后核对**：每次写入前核对需求编号、允许修改路径、当前阶段与受保护对象；缺陷按十步排障（正查输入、反查产物、横查共用入口）执行。写入后对照实际差异与验收判据，出现跳步、越界、反复失败或证据冲突时暂停并纠偏。
  4. **证据与交付**：按原操作独立验证用户结果；仅编译或局部测试通过时不得宣称用户场景已验收，缺证项必须明确标为“待验”并说明原因。新增测试文件、全量回归或额外基础设施按 `SKILL.md`“只做必要测试”执行。
  5. **副本完整性**：升级或怀疑规范被改动时，运行以下命令核对（已实测退出码 0、`matches: true`）：
     `python -B project-development/scripts/skill_identity.py project-development --reference third_party/project-workflow-skills --revision ab97c4515ac95932a090366c6b0947297e60d214`
- `AGENTS.md` 与 `project-development/SKILL.md` 冲突时，在遵守当前会话系统/用户直接指令的前提下，以更严格的安全与确认约束为准；子 Agent 任务同样受本规则约束。

## 2. 项目概况

- **项目名**：LabelToDo
- **定位**：Windows 桌面便签 / 待办标签工具（贴在桌面上记录待办事项），已确认使用 **Tauri 2（Rust 后端 + React/TS 前端）** 实现，方案草案见 `docs/proposals/mvp-v1.md`。
- **工程结构**：
  - Cargo workspace（根 `Cargo.toml`）：`src-tauri`（Tauri 桌面壳层）+ `crates/core`（`labeltodo-core` 纯 Rust 核心领域类型/规则 crate，不依赖 Tauri/WebView；后续新增纯 Rust 子 crate 放 `crates/<名称>`）。
  - `docs/` 必须按类型分子文件夹存放，不得直接堆在 `docs/` 根目录：`proposals/`（草案）、`baseline/`（需求基准）、`changes/`（变更记录）、`incidents/`（问题/排障）、`handoffs/`（交接单），详见 `docs/README.md`。
- **参考源码与规范仓库**：统一放在 `third_party/`（均为 `git clone --depth 1` 浅克隆，仅作参考，不并入主工程构建）：
  - `third_party/PaperTodo`：C# / WPF 卡片式便签与交互参考。
  - `third_party/MyToDo`：Python 桌面任务便签、子任务与交互参考。
  - `third_party/pinslip`：桌面钉住便签、Markdown、MCP/AI 接入参考（pnpm monorepo）。
  - `third_party/LiteNote`：**Rust Tauri + React** 桌面便签/待办参考（托盘、全局快捷键、SQLite、透明窗口）。
  - `third_party/OpenStickies`：桌面悬浮窗、清单、标签与工作区交互参考（Electron）。
  - `third_party/widget-rs`：**Rust + GPUI** 桌面 Widget 参考（置顶、点击穿透、边缘吸附、多屏、托盘）。
  - `third_party/project-workflow-skills`：规范 Skill 上游可信副本，本地生效副本为根目录 `project-development/`。

## 3. 许可证与代码引用红线

- `PaperTodo` 使用 **PolyForm Noncommercial 1.0.0 + 个人职业使用附加许可**，**不是宽松开源许可**：
  - 严禁直接复制、改写或翻译其代码、注释、UI 文案、资源或配置到本项目；
  - 仅可参考抽象交互思路，自行独立实现。
- MIT 许可项目（`MyToDo`、`pinslip`、`LiteNote`、`OpenStickies`、`widget-rs`、`project-workflow-skills`）：
  - 允许参考和借鉴实现；若复制或大段改写实质性代码/素材，必须保留对应版权声明与 MIT 许可文本，并在 `THIRD_PARTY_NOTICES` 或对应文件头注明来源。
- `third_party/` 只读参考，禁止直接修改第三方仓库源码；如需修改上游，单独提出并经确认。

## 4. 网络与 Git 约定

- 当前环境直连 `github.com:443` 超时，访问 GitHub 需走系统代理 `http://127.0.0.1:12450`（例如 `git -c http.proxy=http://127.0.0.1:12450 ...`）；不要把该临时代理硬编码进项目运行代码。
- 更新 `third_party/` 参考仓库时使用 `pull --ff-only` 保持干净，不合并进本项目业务分支。
