<!-- readme-type: root -->
<p align="center">
  <img src="src-tauri/icons/128x128.png" width="80" height="80" alt="LabelToDo 应用图标">
</p>

<h1 align="center">LabelToDo</h1>

<p align="center"><strong>把接下来要做的事，贴在桌面上。</strong></p>

<p align="center">
  <a href="#快速开始"><img src="https://img.shields.io/badge/Windows-10%20%2F%2011-2563eb" alt="支持 Windows 10 和 11"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-475569" alt="Apache-2.0 许可证"></a>
</p>

<p align="center">
  <a href="#快速开始">快速开始</a> · <a href="#使用说明">使用说明</a> · <a href="#反馈与贡献">反馈与贡献</a>
</p>

## 项目简介

LabelToDo 是一款 Windows 桌面待办工具。日常任务集中在一张置顶卡片里，想单独提醒自己的任务可以拖成桌面标签。需要操作卡片后面的软件时，切换到半透明穿透模式：待办仍然可见，鼠标点击会落到后面的窗口。

<p align="center">
  <img src="assets/readme-task-card.png" width="272" alt="LabelToDo 主卡片，显示待办列表和全局快捷键">
  <img src="assets/readme-desktop-label.png" width="187" alt="从主卡片拖出的独立桌面任务标签">
</p>

- **任务随手整理**：新建、编辑、勾选、拖动排序；每条任务可单独改色。
- **标签拖出、贴边、拖回**：标签靠近屏幕边缘松手后收成编号头，点击展开；拖回主卡片即恢复成列表行。
- **外观可调**：支持置顶、颜色、普通态与穿透态透明度，以及六种吊牌样式。
- **数据保存在本机**：待办和设置使用本地 JSON 保存，待办可另存为 JSON、Markdown 或 TXT。

## 快速开始

### Windows 运行要求

- Windows 10 / 11（x64）。
- 已安装 [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。当前安装包配置不会自动安装它。

[GitHub Releases](https://github.com/2513441308/LabelToDo/releases) 暂无预编译安装包。目前可以直接从源码启动，或自行构建 NSIS 安装包和便携版。

### 从源码启动

除上述运行要求外，需要 Git、Node.js 22.12+（建议使用当前 LTS）、pnpm，以及 [Tauri 的 Windows 开发依赖](https://v2.tauri.app/start/prerequisites/#windows)：Visual Studio Build Tools 的「使用 C++ 的桌面开发」工作负载和 Rust stable（`x86_64-pc-windows-msvc`）。

```powershell
git clone https://github.com/2513441308/LabelToDo.git
cd LabelToDo
pnpm install --frozen-lockfile
pnpm tauri dev
```

`pnpm tauri dev` 会启动 Vite 并编译桌面程序，首次编译需要一些时间。不要用 `pnpm dev` 代替：它只启动前端网页，没有托盘、全局快捷键或本地数据读写。

### 构建安装包或便携版

在安装依赖后，从仓库根目录运行：

```powershell
pnpm tauri build
```

| 产物 | 默认路径 | 使用方式 |
| --- | --- | --- |
| NSIS 安装包 | `target/release/bundle/nsis/` 下的 `*-setup.exe` | 双击安装到当前用户可写目录 |
| 便携版 | `target/release/labeltodo.exe` | 将可执行文件复制到可写目录后直接运行 |

安装版和便携版默认把数据写入可执行文件同目录的 `user-data/`，不要放在 `C:\Program Files` 等需要提权才能写入的位置。开发模式默认使用仓库根目录的 `user-data/`；如需隔离测试，可在启动前设置 `LABELTODO_DATA_DIR` 指向另一个目录。

## 使用说明

| 操作 | 方法 |
| --- | --- |
| 新建待办 | 在卡片输入内容后按 `Enter`；也可用 `Ctrl+Alt+N` 显示卡片并聚焦输入框 |
| 编辑、完成、删除 | 双击文字编辑，`Enter` 保存、`Esc` 取消；勾选标记完成，点任务右侧 `×` 删除 |
| 排序或拖出标签 | 拖动文字、序号牌或手柄；卡片内松手排序，卡片外松手变为独立标签 |
| 收回标签 | 将标签拖回卡片，或点标签上的 `↩` |
| 切换穿透只读 | `Ctrl+Alt+G`，或使用标题栏眼睛按钮开启；穿透后可用快捷键或托盘菜单退出 |
| 隐藏或退出 | 有托盘时，卡片右上角 `×` 仅隐藏；彻底退出请右键托盘图标，选「退出 LabelToDo」 |

卡片不占任务栏。找不到托盘图标时，检查 Windows 通知区域的 `^` 折叠区。窗口可从标题栏拖动、从卡片边缘缩放；外观设置和窗口位置会在重启后恢复。

**备份与排障：**设置面板的「数据与日志」可以导出待办和日志。需要备份全部本地状态时，先退出应用，再复制整个 `user-data/`。保存、导出等错误可在 `user-data/logs/labeltodo-YYYY-MM-DD.log` 查看；分享日志或截图前，请移除私密任务内容和个人路径。

## 反馈与贡献

- **报告问题**：在 [GitHub Issues](https://github.com/2513441308/LabelToDo/issues) 搜索是否已有记录。新问题请注明 Windows 版本、对应的应用版本或提交号、复现步骤、预期结果与实际结果。
- **建议功能**：说明使用场景和期望操作；涉及交互或数据格式的较大变更，建议先开 Issue 讨论。
- **提交改动**：Fork 仓库，在分支上完成改动并向 `main` 提交 Pull Request。说明变更目的、验证命令和结果；修改桌面交互时，附上原操作复测结果。

## 目录结构

| 路径 | 职责 |
| --- | --- |
| [`src/`](src/README.md) | React + TypeScript 前端：主卡片、桌面标签和设置界面 |
| [`src-tauri/`](src-tauri/README.md) | Tauri 2 桌面壳层：窗口、托盘、快捷键与本地存储 |
| [`crates/core/`](crates/core/README.md) | 不依赖 Tauri / WebView 的 Rust 核心领域类型与规则 |
| [`docs/`](docs/README.md) | 需求基准、开发草案、变更记录和排障资料 |
| [`assets/`](assets/README.md) | 项目源图标与本 README 所用界面截图 |

## 开发规范与文档

开发前请阅读 [AGENTS.md](AGENTS.md) 和[项目开发规范](project-development/SKILL.md)。按改动范围运行相应检查：

| 命令 | 用途 |
| --- | --- |
| `pnpm build` | TypeScript 类型检查与 Vite 构建 |
| `cargo check --workspace` | 检查 Rust 工作区能否编译 |
| `cargo test --workspace` | 运行 Rust 工作区测试 |
| `python -B scripts/check_readmes.py` | 检查各目录 README 与方案归档结构 |

[需求基准](docs/baseline/mvp-requirements.json) · [方案索引](docs/proposals/README.md) · [变更记录](docs/changes/README.md) · [任务标签动画与 Windows 实测](docs/changes/2026-12-30-row-drag-smoothness.md)

## 许可证

LabelToDo 使用 **[Apache License 2.0](LICENSE)**（SPDX：`Apache-2.0`）。Copyright 2026 2513441308。

第三方依赖、参考项目及引用边界见[第三方声明](THIRD_PARTY_NOTICES.md)。
