<!-- readme-type: asset-config -->
# src-tauri/capabilities — Tauri 权限能力声明

## 用途

定义 Tauri 2 中前端 WebView 可调用的原语（window 操作、core API、插件 API）的最小权限白名单。Rust 后端通过 `#[tauri::command]` 暴露的自写命令默认走 `core:default` 的命令机制，不在此处配置 `fs` 读写权限（本地 JSON 由 Rust 后端写入）。

## 清单

| 文件 | 覆盖窗口与权限 |
|---|---|
| `default.json` | `windows: ["main"]`；权限：`core:default`、`core:window:allow-start-dragging`、`set-position`/`set-size`/`inner-position`/`outer-position`/`inner-size`/`outer-size`、`set-always-on-top`、`set-ignore-cursor-events`、`show`、`hide`、`set-focus`、`start-resize-dragging`、`global-shortcut:default`（事件监听由 `core:default` 涵盖）（事件监听包含在 `core:default` 内） |

## 使用与维护约定

1. **最小权限**：前端需要什么窗口方法才加对应 `allow-*`，不用通配符放开全部权限；禁止为图省事加 `core:window:allow-*` 或 `fs:default`。
2. **鼠标穿透依赖**：穿透开关由 Rust 后端命令控制；前端已不直接调用 `set-ignore-cursor-events`，该权限保留但未扩大白名单。所有新增窗口方法调用前核对 `pnpm tauri build` / `cargo check` 生成 schema 是否认可该权限名。
3. 权限名变更后运行 `cargo check`（触发 `tauri-build` 校验 schema）与 `pnpm tauri info` 确认无权限拼写错误。
