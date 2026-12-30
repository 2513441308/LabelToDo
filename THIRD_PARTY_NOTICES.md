# Third-Party Notices

LabelToDo 本身采用 [Apache License 2.0](LICENSE)。

## 参考项目（仅参考，不包含其代码或素材）

以下项目仅作为 `third_party/` 中的只读参考克隆，当前仓库**不包含**它们的源代码、UI 文案或素材：

| 项目 | 仓库 | 许可证 | 使用边界 |
|---|---|---|---|
| PaperTodo | https://github.com/snownico0722/PaperTodo | PolyForm Noncommercial 1.0.0 + PaperTodo Individual Professional Use Additional Permission 1.0 | 仅参考抽象交互思路，禁止复制、改写、翻译代码/注释/UI 文案/资源或配置 |
| MyToDo | https://github.com/JinmyYang/MyToDo | MIT | 如复制或大段改写实质代码，须保留 MIT 版权声明与许可文本并在此登记 |
| PinSlip | https://github.com/homerious/pinslip | MIT | 同上 |
| LiteNote | https://github.com/SeaZhusp/LiteNote | MIT | 同上 |
| OpenStickies | https://github.com/ItsCetla/OpenStickies | MIT | 同上 |
| widget-rs | https://github.com/tierlabx/widget-rs | MIT | 同上 |
| project-workflow-skills | https://github.com/2513441308/project-workflow-skills | MIT | 项目开发规范 Skill（根目录 `project-development/` 副本）；版权声明见其 `LICENSE` |

## 项目直接使用的开源依赖

- Tauri 2、tauri-plugin-global-shortcut、rfd（MIT，系统文件对话框）、Serde、serde_json（Rust 依赖，许可证见 `Cargo.lock` 对应 crate）
- React、React DOM、@dnd-kit/*、Vite、TypeScript（前端依赖，许可证见 `pnpm-lock.yaml` 对应包）
- [`webview2-com`](https://github.com/wravery/webview2-rs)（MIT；复用 Tauri 已锁定的 Windows 依赖，为本地日志订阅 WebView2 进程异常通知）

若后续复制或引入第三方源码/素材，须在本文件登记来源、许可证与修改说明，并确保与 Apache-2.0 兼容。
