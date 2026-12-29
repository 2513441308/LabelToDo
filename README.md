<!-- readme-type: root -->
# LabelToDo

## 项目简介

Windows 桌面待办标签工具：把待办贴在桌面上，支持半透明鼠标穿透只读模式——能看清待办，但点击直接落到后面的软件上。

- **技术栈**：Rust + Tauri 2 + React + TypeScript + Vite
- **数据存储**：本地 JSON（便携模式，保存在可执行文件所在目录的 `user-data/` 下）
- **开发规范**：见 `AGENTS.md` 与 `project-development/SKILL.md`
- **方案草案**：见 `docs/proposals/01-待评审/mvp/2026-12-29-MVP开发草案.md`（总索引与目录规则见 `docs/proposals/README.md`）

## 快速开始

开发环境要求：

- Windows 10 / 11（自带或已装 WebView2 Runtime）
- Rust stable（`x86_64-pc-windows-msvc`）+ Visual Studio Build Tools（MSVC C++）
- Node.js ≥ 20 与 pnpm

常用命令：

```bash
pnpm install                # 安装前端依赖
pnpm tauri dev              # 开发模式运行（user-data/ 写入项目根目录）
pnpm tauri build            # 打包 NSIS 安装包（配置在 bundle.windows.nsis，产物在 target/release/bundle/）
cargo check --workspace                         # Rust 整个 workspace 静态编译检查
pnpm build                  # 前端类型检查 + Vite 构建
```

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
│   │   ├── commands/       # Tauri IPC 命令（待办 CRUD、穿透切换、窗口设置）
│   │   ├── storage/        # user-data/ 路径解析与 JSON 原子读写
│   │   └── window/         # 穿透模式、置顶、位置尺寸记忆、托盘与全局快捷键
│   ├── capabilities/       # 窗口与插件权限声明
│   └── icons/              # 应用图标（tauri icon 生成）
├── tests/                  # 按需添加的测试（新增测试文件先确认）
├── project-development/    # 项目开发规范 Skill（v16）
└── third_party/            # 只读参考项目浅克隆（不进 Git，根 README 入库）
```

## 开发规范与文档

- 开发规范 Skill：`project-development/SKILL.md`（接入规则见 `AGENTS.md`，含“先复述确认再开工”与目录 README 规范）。
- 文档索引与写作约定：`docs/README.md`。
- 需求基准：`docs/baseline/mvp-requirements.json`；方案草案总索引：`docs/proposals/README.md`（现行 MVP 主稿：`docs/proposals/01-待评审/mvp/2026-12-29-MVP开发草案.md`）。
- 变更记录：`docs/changes/`。

## 许可证

本项目采用 [Apache License 2.0](LICENSE)（Copyright 2026 2513441308）。

参考项目不纳入本项目代码库，其许可证与引用红线（含 `PaperTodo` 非商业限制）见 [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)。
