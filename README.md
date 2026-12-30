<!-- readme-type: root -->
# LabelToDo

## 项目简介

Windows 桌面待办标签工具：把待办贴在桌面上，支持半透明鼠标穿透只读模式——能看清待办，但点击直接落到后面的软件上。

- **技术栈**：Rust + Tauri 2 + React + TypeScript + Vite
- **主题与设置**：默认淡黄色卡片（`#fff6c8`），可在卡片内设置面板自定义界面颜色、普通/穿透态透明度与 6 种标签样式（经典吊牌/斜角吊牌/票券/丝带牌/折角便签/胶囊牌）
- **任务标签**：主卡片内任务使用紧凑彩色序号牌（集体样式）；将任务行拖出主卡片即成为独立桌面吊牌标签（单个样式，颜色互不相同），并从主卡片消失；将吊牌拖回主卡片（或点 `↩`）恢复列表行，两者不会同时存在。吊牌可拖到屏幕四边吸附折叠为带箭头的序号头（按吸附边垂直/水平挂起），单击展开；拖动/吸附/展开带缓出动画
- **主面板**：主卡片不提供贴边隐藏/最小化；标题栏 `×` 仅隐藏到系统托盘
- **日志与导出**：启动损坏、快捷键注册失败、保存失败等错误只写入 `user-data/logs/labeltodo-YYYY-MM-DD.log`（按天轮转，保留最近 7 天），不在界面弹错误条；设置面板提供待办（JSON/Markdown/TXT）与日志另存为
- **数据存储**：本地 JSON（便携模式，保存在可执行文件所在目录的 `user-data/` 下）
- **开发规范**：见 `AGENTS.md` 与 `project-development/SKILL.md`
- **方案草案**：见 `docs/proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md`（总索引与目录规则见 `docs/proposals/README.md`）

## 快速开始

### 从源码启动程序（开发模式）

环境要求：

- Windows 10 / 11（自带或已装 WebView2 Runtime）
- Rust stable（`x86_64-pc-windows-msvc`）+ Visual Studio Build Tools（MSVC C++）
- Node.js ≥ 20 与 pnpm

步骤：

1. 在仓库根目录安装前端依赖（首次或依赖变更后）：
   ```bash
   pnpm install
   ```
2. 启动桌面程序：
   ```bash
   pnpm tauri dev
   ```
   该命令会先启动 Vite 开发服务器（`beforeDevCommand: pnpm dev`），再编译 Rust 壳层并打开 LabelToDo 卡片窗口；首次编译需要几分钟。
3. **不要只运行 `pnpm dev`**：它只启动前端网页（浏览器访问 `http://localhost:1420`），没有桌面壳层、托盘图标、全局快捷键和本地文件读写。
4. 启动后窗口是贴在桌面上的无边框卡片，**不占任务栏**；程序图标（蓝底白勾）显示在卡片左上角与系统托盘图标上，exe 与安装包也带有同一图标。Windows 10/11 可能把新托盘图标收进任务栏右下角的 `^` 隐藏图标区，点开后可将 LabelToDo 拖到常显区域。右键托盘图标选“退出 LabelToDo”彻底退出；卡片右上角 `×` 只隐藏到托盘。
5. 开发模式默认数据写入仓库根 `user-data/`；需要隔离测试时先设置环境变量 `LABELTODO_DATA_DIR=<临时目录>` 再启动。

### 打包与运行

```bash
pnpm tauri build            # 打包 release exe 与 NSIS 安装包
```

- 可执行文件：`target/release/labeltodo.exe`（单独复制到任意非系统保护目录运行即为便携模式，同目录生成 `user-data/`，程序图标随 exe 一起保留）
- NSIS 安装包：`target/release/bundle/nsis/LabelToDo_0.1.0_x64-setup.exe`（`currentUser` 安装；请勿把程序放到 `C:\Program Files` 等需要管理员权限写入的目录，安装目录同级生成 `user-data/`）

### 其他检查命令

```bash
cargo test --workspace      # 运行领域规则与存储层单元测试
cargo check --workspace     # Rust 整个 workspace 静态编译检查
pnpm build                  # 前端类型检查 + Vite 构建
python -B scripts/check_readmes.py  # 目录 README 与草案归档规范检查
```

## 使用说明

- **新增待办**：在顶部输入框输入内容按 `Enter`（中文输入法候选词确认阶段的回车不会误提交）或点“添加”。新待办先出现在主卡片列表中，自动分配与现有标签不同的颜色。
- **编辑 / 完成 / 删除 / 排序**：双击文字编辑（`Enter` 提交、`Esc` 取消、失焦自动保存）；勾选左侧方框标记完成；点右侧 `×` 删除（同时关闭对应桌面标签窗口）；按住左侧 `⠿` 拖拽排序。主卡片每行左侧的彩色序号牌（带小孔与切角）为“集体标签”，随全局列表顺序动态显示 `1`、`2`…；右侧调色盘可单独修改该任务标签颜色。
- **拖出 / 拖回任务标签（互斥，不重复显示）**：按住任务行左侧 `⠿` 把该行拖出主卡片窗口后松开，任务从主卡片列表消失并成为独立桌面吊牌窗口（显示全局序号、正文、颜色调色盘、`↩` 回主卡片与 `−` 折叠按钮）；新标签会从原任务行位置平滑飞到鼠标落点并缩放淡入（230ms 缓出动画），落点相邻时自动避让不重叠。把独立吊牌拖回主卡片区域（或点吊牌上的 `↩`）后，吊牌窗口关闭、任务行恢复主卡片列表；同一任务只会在主卡片或桌面标签其中一个位置出现，拖出状态持久化到 `todos.json`。
- **独立任务标签**：拖出的任务对应无边框透明小窗口（不占任务栏、默认置顶），使用吊牌造型与不同颜色；按住标签拖动，靠近屏幕四边（≤24px，含越界拖动）自动吸附并折叠为露出屏内的箭头序号头（上/下边竖挂、左/右边横挂）；单击序号头展开回 220×64。拖动、吸附、展开均有平滑缓出动画，卡片收起后位置/边/折叠状态/颜色写入 `todos.json`，重启恢复；标签窗口内也可直接改色。
- **移动 / 缩放**：按住顶部标题栏拖动；鼠标按住卡片右/下/左边缘或右下角调整大小；位置尺寸自动记忆。主卡片不能隐藏或折叠到屏幕边界。
- **设置与外观**：点标题栏齿轮按钮打开设置面板（`Esc`、关闭按钮或点击遮罩关闭）。可调整界面颜色（6 个预设色块或“自定义颜色”调色盘，深色背景自动切换浅色文字）、普通态背景不透明度（20%–100%）、穿透态背景不透明度（5%–90%）、标签样式（经典吊牌、斜角吊牌、票券、丝带牌、折角便签、胶囊牌）、窗口置顶，或点“恢复默认外观”（淡黄色 `#fff6c8`、普通态 85%、穿透态 30%、经典吊牌）。设置实时生效并保存到 `user-data/settings.json`，重启后保留；标签窗口通过 `settings-updated` 实时同步样式与颜色。
- **另存为**：设置面板“数据与日志”区提供“待办另存为…”（JSON/Markdown/TXT）与“日志另存为…”，均弹出系统保存对话框，取消不写文件。
- **半透明穿透只读模式**：
  - 开启：按 `Ctrl+Alt+G`、点右上角 `👁` 按钮或右键托盘图标选“进入穿透模式”。开启后背景变淡（默认 30% 不透明度）、文字清晰可读，鼠标点击直接落到卡片后面的软件上（只读）。
  - 退出穿透：再按一次 `Ctrl+Alt+G`、右键托盘选“退出穿透模式”，或在穿透态按 `Ctrl+Alt+N`（自动退出穿透并聚焦新建输入框）。
  - 每次启动默认处于普通可交互模式（不穿透）。
- **隐藏与退出**：点右上角 `×` 只是隐藏到系统托盘，不退出进程（系统托盘不可用时则退出程序），任务标签窗口随之隐藏/显示；左键单击托盘图标显示/隐藏，右键托盘图标点“退出 LabelToDo”彻底退出并保存数据。若退出时待办保存失败，卡片不会关闭并保留修改，错误只写入日志，处理后可再次退出。
- **错误日志**：启动损坏文件备份、全局快捷键注册失败、保存/导出失败等只写 `user-data/logs/labeltodo-YYYY-MM-DD.log`，界面不再显示启动/保存错误条；日志按天生成并自动清理 7 天前文件。

## 目录结构

每个项目自有目录均有符合类型标准的 `README.md`，可用 `python -B scripts/check_readmes.py` 校验。

```text
├── Cargo.toml              # Cargo workspace（成员：src-tauri、crates/core）
├── crates/                 # 纯 Rust 核心库 crate（不依赖 Tauri/WebView）
│   └── core/               # labeltodo-core：领域模型、校验与纯业务规则
├── docs/                   # 项目文档（按类型分子文件夹，规则见 docs/README.md）
│   ├── proposals/          # 开发草案
│   ├── baseline/           # 需求基准原件
│   ├── changes/            # 变更记录
│   ├── incidents/          # 问题/排障记录
│   └── handoffs/           # 交接单
├── src/                    # 前端源码（React + TS）
│   ├── components/         # 卡片、任务项、工具栏等 UI 组件
│   ├── hooks/              # 状态与后端 IPC 封装
│   ├── types/              # 与 Rust serde 结构对应的 TS 类型
│   └── utils/              # 纯函数工具
├── src-tauri/              # Rust / Tauri 后端
│   ├── src/
│   │   ├── commands/       # Tauri IPC 命令（待办 CRUD、导出、标签窗口、日志、设置）
│   │   ├── storage/        # user-data/ 路径解析、JSON 原子读写与日志目录
│   │   └── window/         # 任务标签窗口（拖出/拖回、吸附折叠）、穿透、置顶、位置记忆、托盘与快捷键
│   ├── capabilities/       # 窗口与插件权限声明
│   └── icons/              # 应用图标（tauri icon 生成）
├── tests/                  # 按需添加的测试（新增测试文件先确认）
├── project-development/    # 项目开发规范 Skill（v16）
└── third_party/            # 只读参考项目浅克隆（不进 Git，根 README 入库）
```

## 开发规范与文档

- 开发规范 Skill：`project-development/SKILL.md`（接入规则见 `AGENTS.md`，含“先复述确认再开工”与目录 README 规范）。
- 文档索引与写作约定：`docs/README.md`。
- 需求基准：`docs/baseline/mvp-requirements.json`；方案草案总索引：`docs/proposals/README.md`（现行 MVP 主稿：`docs/proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md`）。
- 变更记录：`docs/changes/`（本日新增 `2026-12-30-logging-and-export.md`、`2026-12-30-task-label-windows.md`、`2026-12-30-task-label-exclusive.md`）。
- 运行日志：`<数据目录>/logs/labeltodo-YYYY-MM-DD.log`（按天轮转，保留最近 7 天；设置面板可另存为）。

## 许可证

本项目采用 [Apache License 2.0](LICENSE)（Copyright 2026 2513441308）。

参考项目不纳入本项目代码库，其许可证与引用红线（含 `PaperTodo` 非商业限制）见 [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)。
