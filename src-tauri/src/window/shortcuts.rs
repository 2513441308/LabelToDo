//! 全局快捷键注册与回调（Ctrl+Alt+G 切换穿透；Ctrl+Alt+N 新建待办）。

use std::str::FromStr;

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::logging;
use super::{panel, passthrough, AppState};

/// 根据设置注册快捷键；返回可能出现的启动提示（注册失败时降级为托盘/UI 操作）。
pub fn register_shortcuts(app: &AppHandle, state: &AppState) -> Option<String> {
    let (toggle_cfg, new_task_cfg) = {
        let guard = state.inner.lock().ok()?;
        (
            guard.settings.shortcuts.toggle_passthrough.clone(),
            guard.settings.shortcuts.new_task.clone(),
        )
    };

    let mut notices = Vec::new();

    match parse_shortcut(&toggle_cfg) {
        Ok(sc) => {
            let gs = app.global_shortcut();
            if let Err(e) = gs.register(sc) {
                logging::error("shortcuts", format!("注册切换穿透快捷键 {toggle_cfg} 失败：{e}"));
                notices.push(format!("全局快捷键 {toggle_cfg} 注册失败（可能被其他程序占用），可用托盘菜单切换穿透"));
            }
        }
        Err(e) => {
            logging::error("shortcuts", format!("解析切换穿透快捷键 {toggle_cfg} 失败：{e}"));
            notices.push(format!("切换穿透快捷键 {toggle_cfg} 格式无法识别，请使用托盘菜单"));
        }
    }

    match parse_shortcut(&new_task_cfg) {
        Ok(sc) => {
            let gs = app.global_shortcut();
            if let Err(e) = gs.register(sc) {
                logging::error("shortcuts", format!("注册新建待办快捷键 {new_task_cfg} 失败：{e}"));
                notices.push(format!("全局快捷键 {new_task_cfg} 注册失败（可能被其他程序占用）"));
            }
        }
        Err(e) => {
            logging::error("shortcuts", format!("解析新建待办快捷键 {new_task_cfg} 失败：{e}"));
            notices.push(format!("新建待办快捷键 {new_task_cfg} 格式无法识别"));
        }
    }

    if notices.is_empty() {
        None
    } else {
        Some(notices.join("；"))
    }
}

pub fn parse_shortcut(input: &str) -> Result<Shortcut, String> {
    Shortcut::from_str(input.trim()).map_err(|e| format!("{e}"))
}

/// 在全局快捷键插件回调里分派动作。
pub fn handle_shortcut(app: &AppHandle, shortcut: Shortcut, state: ShortcutState) {
    if state != ShortcutState::Pressed {
        return;
    }
    let Some(app_state) = app.try_state::<AppState>() else {
        return;
    };
    let (toggle_cfg, new_task_cfg) = {
        let Ok(guard) = app_state.inner.lock() else {
            return;
        };
        (
            guard.settings.shortcuts.toggle_passthrough.clone(),
            guard.settings.shortcuts.new_task.clone(),
        )
    };

    if let Ok(sc) = parse_shortcut(&toggle_cfg) {
        if sc == shortcut {
            if let Err(e) = passthrough::toggle_passthrough(app, &app_state) {
                logging::error("shortcuts", format!("快捷键切换穿透失败：{e}"));
            }
            return;
        }
    }

    if let Ok(sc) = parse_shortcut(&new_task_cfg) {
        if sc == shortcut {
            request_new_task(app, &app_state);
        }
    }
}

/// Ctrl+Alt+N：退出穿透（如处于穿透）、显示并聚焦窗口，请求前端聚焦新建输入框。
pub fn request_new_task(app: &AppHandle, state: &AppState) {
    panel::expand_if_collapsed(app);
    let in_passthrough = state
        .inner
        .lock()
        .map(|g| g.passthrough)
        .unwrap_or(false);
    if in_passthrough {
        if let Err(e) = passthrough::set_passthrough(app, state, false) {
            logging::error("shortcuts", format!("新建待办前退出穿透失败：{e}"));
        }
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
    let _ = tauri::Emitter::emit_to(app, "main", "new-task-requested", ());
}
