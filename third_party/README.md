<!-- readme-type: vendor -->
# third_party — 只读参考项目

## 参考项目清单

本目录存放用于参考的开源项目浅克隆（`git clone --depth 1 --single-branch`），**不参与本项目构建，不纳入主仓库 Git**。克隆时间：2026-12-29。

| 目录 | 上游仓库 | 最新提交 | 技术栈 | 许可证 |
|---|---|---|---|---|
| `PaperTodo/` | https://github.com/snownico0722/PaperTodo | `c9d3469` (2026-12-27) | C# / WPF | PolyForm Noncommercial 1.0 + 个人职业使用附加许可 |
| `MyToDo/` | https://github.com/JinmyYang/MyToDo | `815c9d3` (2026-12-15) | Python（PyInstaller/Inno Setup） | MIT |
| `pinslip/` | https://github.com/homerious/pinslip | `be35789` (2026-12-24) | pnpm monorepo | MIT |
| `LiteNote/` | https://github.com/SeaZhusp/LiteNote | `0f896f8` (2026-12-21) | Tauri 2 + React/TS | MIT |
| `OpenStickies/` | https://github.com/ItsCetla/OpenStickies | `fef03a2` (2026-10-15) | Electron / HTML | MIT |
| `widget-rs/` | https://github.com/tierlabx/widget-rs | `d5c233e` (2026-12-25) | Rust + GPUI | MIT |
| `project-workflow-skills/` | https://github.com/2513441308/project-workflow-skills | `ab97c45` (2026-12-18, v16) | 项目开发规范 Skill | MIT |

说明：`Sigilpad` 未找到公开源码仓库，未克隆。

## 许可证与引用红线

- **`PaperTodo` 不是宽松开源许可**（PolyForm Noncommercial 1.0）：**严禁**复制、改写、翻译其代码、注释、UI 文案、配置或资源；只可参考抽象交互思路并自行独立实现。
- 其余 MIT 项目可参考实现；若复制或大段改写其实质代码/素材，必须保留原版权声明与 MIT 许可文本，并登记到根目录 `THIRD_PARTY_NOTICES.md`。
- 本项目自身代码采用 Apache License 2.0，不吸收不兼容许可证的代码。
- **禁止修改**本目录下任何克隆子仓库的内容（它们各自是独立 Git 仓库）；需要定制时通过 fork 或向上游提建议处理。

## 更新方式

- 本目录整体已被根目录 `.gitignore` 忽略（仅本 `README.md` 入库），新克隆/更新参考项目不污染主仓库。GitHub 访问在本机需走代理：
  ```bash
  git -C third_party/<目录名> -c http.proxy=http://127.0.0.1:12450 pull --ff-only
  ```
- 新增参考项目：
  ```bash
  git -c http.proxy=http://127.0.0.1:12450 clone --depth 1 --single-branch <上游 URL> third_party/<目录名>
  ```
  并在上表登记来源、提交、许可证，同时核对是否允许参考/复制（同 `PaperTodo` 的非宽松许可须在“引用红线”中注明）。
