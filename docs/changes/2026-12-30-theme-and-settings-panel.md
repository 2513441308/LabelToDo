# 实际变更 · 淡黄色默认主题与设置面板

## 日期、版本、基线和原有改动

- 日期：2026-12-30；基线：`05281b5`（已推送的 Vite 监听修复提交）。
- 变更性质：用户确认的新增设置功能（原 MVP 范围之外），包含默认配色改为淡黄色、界面颜色/透明度设置与持久化。对应主草案：[`docs/proposals/04-已实施/settings/2026-12-30-主题与设置面板.md`](../proposals/04-已实施/settings/2026-12-30-主题与设置面板.md)。

## 关联问题、方案与确认范围

- 用户原话：把颜色改成淡黄色默认，增加设置功能，可调整各种设置，比如界面颜色，通过调色盘选择；补充确认“透明度要可以设置，其他的按照你建议的来，完成后照旧提交推送”。
- 确认方案：默认淡黄 `#fff6c8`（普通态 0.85 不透明度、深色文字，深色背景自动浅色文字）；标题栏齿轮打开卡片内设置面板；设置项为界面颜色（预设 + 系统调色盘）、普通态/穿透态不透明度滑块、置顶开关、恢复默认外观；保存到 `user-data/settings.json`；旧配置兼容；快捷键编辑与字体大小不纳入。
- 未使用 `enter_plan_mode` / 方案评审工具：项目规范为对话确认；已按建议在对话中复述并获确认后实施。

## 实际文件、行为前后和原因

- **核心模型与规则**
  - `crates/core/src/model.rs`：新增常量 `DEFAULT_BACKGROUND_COLOR = "#fff6c8"`；`Settings` 增加 `background_color`（serde `backgroundColor`，缺省默认 `#fff6c8`）。
  - `crates/core/src/rules.rs`：新增 `normalize_color`（合法 `#rrggbb` 转小写，否则回退默认）；`sanitize_settings` 规范化颜色；扩充 `settings_defaults_are_valid_and_sane` 断言。
  - `crates/core/src/lib.rs`：导出 `DEFAULT_BACKGROUND_COLOR`。
- **Rust IPC**
  - `src-tauri/src/commands/settings.rs`：新增 `save_appearance(background_color, opacity, passthrough_opacity)`，在 `AppState.inner` 锁内更新并规范化设置后调用 `position::save_settings` 写盘；写盘失败通过 `settings-save-error` 事件提示。
  - `src-tauri/src/window/position.rs`：`save_settings` 改为 `pub(crate)`，错误文案统一为“保存设置失败：…”。
  - `src-tauri/src/lib.rs`：注册 `save_appearance` 命令。
- **前端主题与设置面板**
  - `src/types/index.ts`：`Settings` 增加 `backgroundColor`。
  - `src/utils/index.ts`：新增 `DEFAULT_BACKGROUND_COLOR`、`DEFAULT_OPACITY`、`DEFAULT_PASSTHROUGH_OPACITY`、`normalizeHexColor`、`hexToRgba`、`themeForColor`。
  - `src/hooks/useTasks.ts`：恢复暴露 `applySettings` 以更新外观状态。
  - `src/hooks/useWindowSettings.ts`：新增 `saveAppearance`，调用 `save_appearance` 并复用错误条。
  - 新增 `src/components/SettingsPanel.tsx`：卡片内设置弹层（预设色块、`<input type="color">` 调色盘、普通/穿透不透明度滑块、置顶开关、恢复默认外观；`Esc`/遮罩/关闭按钮关闭）。
  - `src/components/TitleBar.tsx`：新增齿轮设置按钮（穿透态隐藏）。
  - `src/App.tsx`：按背景色/亮度生成卡片颜色与 `theme-light`/`theme-dark`；打开设置前提交活动输入；进入穿透或触发新建快捷键时关闭设置面板；接入设置面板。
  - `src/styles.css`：改为 CSS 变量主题（默认淡黄色浅色主题 + `.theme-dark` 反转文字/控件变量），重写按钮/输入框/任务/提示条/穿透只读样式，新增设置面板样式。
- **行为前后**
  - 之前：固定深色背景/浅色文字，无设置入口，`opacity`/`passthroughOpacity` 无 UI。
  - 之后：默认淡黄色背景与深色文字；可调颜色（含深色自动反转文字）、普通/穿透不透明度、置顶；设置实时预览并在提交时落盘；重启/旧配置兼容。

## 兼容、升级及恢复

- `todos.json` 格式不变；`settings.json` 仅新增可选字段 `backgroundColor`，旧文件缺该字段时读取为默认 `#fff6c8`，无需迁移。
- `opacity`/`passthroughOpacity` 沿用原有校验范围（0.2–1.0 / 0.05–0.9）；非法颜色后端会回退默认值。
- 写盘失败时运行态设置保留，并在界面显示错误；重启回退到最后成功保存的设置。

## 验收编号、环境、命令、实测与结果

环境：Windows 10.0.19045 x64、Rust 1.100.0 MSVC 2022、WebView2 159、Node 26.13.1、pnpm 12.23.0。

| 检查 | 命令/方式 | 结果 |
|---|---|---|
| Rust 核心与存储测试 | `cargo test --workspace` | 通过：10 个测试（core 6，含默认颜色/非法颜色回退断言；storage 4） |
| 严格静态检查 | `cargo clippy --workspace --all-targets -- -D warnings` | 通过（0 warning） |
| 前端类型与构建 | `pnpm build` | 通过（`tsc && vite build`，49 modules） |
| 设置功能端到端（隔离数据 + 独立 WebView 目录） | 临时脚本 `$TEMP/labeltodo-settings-e2e.py`（不写入仓库） | 13 项全部通过：① 默认淡黄 `rgba(255,246,200,0.85)` + `theme-light` 深色文字；② 齿轮打开面板（6 预设、颜色输入、2 滑块）；③ 预设浅蓝生效并写入 `settings.json`；④ 自定义颜色输入 `#fde2e4` 生效并落盘；⑤ 普通态 0.60 / 穿透态 0.45 滑块生效并落盘；⑥ 深色预设切换 `theme-dark` 浅色文字；⑦ 置顶勾选切换原生置顶标志与设置并恢复；⑧ 恢复默认外观回 `#fff6c8/0.85/0.30`；⑨ 关闭面板并保存自定义外观；⑩ 自定义快捷键进入穿透：使用所选颜色与 0.45 透明度、只读文字深色带阴影，退出后聚焦新建输入框；⑪ 托盘退出重启后外观与任务保持；⑫ 重启后穿透不透明度保持；⑬ 无 `backgroundColor` 的旧 `settings.json` 启动默认淡黄并使用旧 0.90 不透明度 |
| 系统调色盘实际点击 | 真实鼠标点击“自定义颜色”输入框，枚举可见窗口，按 `Esc` | 通过：点击后出现新的可见 `Chrome_WidgetWin_1` 调色窗口；`Esc` 关闭后应用存活且设置面板仍在 |
| 原有功能回归 | 临时脚本 `$TEMP/labeltodo-audit-smoke-f9.py fixed`（测试配置使用 Ctrl+Alt+Shift+F9/F10 避免与本机另一实例的默认快捷键冲突） | 12 项全部通过：行编辑进入穿透前保存、新建快捷键退出穿透聚焦、托盘置顶同步、托盘穿透、真实鼠标拖动/缩放、真实拖拽重排、IME `Escape` 保留草稿、保存失败退出不关闭并可重试、重启保留顺序、`×` 隐藏与托盘恢复、隐藏窗口退出保存、坏字节文件备份 |
| 发布构建与打包 | `pnpm tauri build` | 通过：`target/release/labeltodo.exe` 与 `LabelToDo_0.1.0_x64-setup.exe`（2.01 MiB） |
| 发布版便携/安装包冒烟 | `$TEMP/labeltodo-release-smoke.py` | 通过：便携版写入 `PortableFixedOK`、安装版写入 `InstalledFixedOK`，同目录 `user-data/todos.json`，托盘退出，临时目录清理 |
| 目录 README 与链接 | `python -B scripts/check_readmes.py`；现行 Markdown 相对链接扫描 | 通过：32 个目录类型/草案归档规则合规；81 个相对链接 0 断链 |

## 未验证项、原批失败与补跑、影响和后续动作

- 系统调色盘内部拖动选择颜色未通过自动化操作：已验证调色盘可打开/关闭，以及颜色输入 `input`/`change` 事件驱动预览、保存与持久化。
- 新主题下未重新用记事本复测点击穿透（穿透实现 `set_ignore_cursor_events` 未改动；已验证穿透态背景色/不透明度、只读文字对比与阴影、退出穿透聚焦）。
- 测试期间本机存在另一个运行中的 `labeltodo.exe`（占用默认 `Ctrl+Alt+G/N`），主回归脚本改用测试专用快捷键验证快捷键路径；默认快捷键常量未改动。
- 原有未验证项（真实中文 IME 逐键选词回车、系统托盘左键 shell 点击、多显示器 DPI）状态不变。

## 交付状态与适用的构建或发布记录

- 状态：实现并已本地复测；调试版、发布版 exe 与 NSIS 安装包已按当前源码重建（`target/` 不入库）；文档与代码改动待提交推送。
