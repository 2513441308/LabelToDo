//! 半透明穿透只读状态机（UI/快捷键/托盘共用唯一实现）。

use tauri::{AppHandle, Emitter, Manager};

use crate::logging;
use super::{tray, AppState};

pub const EVENT_PASSTHROUGH_CHANGED: &str = "passthrough-changed";

/// 设置穿透模式并返回最新状态。
///
/// 进入穿透：先通知前端只读 → 再禁用鼠标事件；任一步失败不回写为已穿透。
/// 退出穿透：先恢复鼠标事件 → 再通知前端可交互。
pub fn set_passthrough(app: &AppHandle, state: &AppState, enabled: bool) -> Result<bool, String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "主窗口不存在".to_string())?;

    let current = state
        .inner
        .lock()
        .map(|g| g.passthrough)
        .map_err(|_| "状态读取失败".to_string())?;

    if current == enabled {
        // 状态一致时仍主动校正一次窗口鼠标穿透属性，保证与状态同步
        window
            .set_ignore_cursor_events(enabled)
            .map_err(|e| format!("设置鼠标穿透失败：{e}"))?;
        update_tray_label(app, state, enabled);
        return Ok(enabled);
    }

    if enabled {
        if state.is_panel_collapsed() {
            logging::error("passthrough", "主面板已最小化，无法进入穿透模式");
            return Err("主面板已最小化，请先展开主面板".into());
        }
        if !tray::is_available(app) {
            logging::error("passthrough", "系统托盘不可用，无法进入穿透模式");
            return Err("系统托盘不可用，无法进入穿透模式".into());
        }
        if !window.is_visible().unwrap_or(true) {
            let _ = window.show();
        }
        let _ = window.set_focus();

        let _ = app.emit_to("main", EVENT_PASSTHROUGH_CHANGED, true);
        if let Err(e) = window.set_ignore_cursor_events(true) {
            logging::error("passthrough", format!("开启鼠标穿透失败：{e}"));
            let _ = app.emit_to("main", EVENT_PASSTHROUGH_CHANGED, false);
            return Err(format!("设置鼠标穿透失败：{e}"));
        }
        if let Ok(mut guard) = state.inner.lock() {
            guard.passthrough = true;
        }
        update_tray_label(app, state, true);
        Ok(true)
    } else {
        if let Err(e) = window.set_ignore_cursor_events(false) {
            logging::error("passthrough", format!("关闭鼠标穿透失败：{e}"));
            return Err(format!("取消鼠标穿透失败：{e}"));
        }
        let _ = app.emit_to("main", EVENT_PASSTHROUGH_CHANGED, false);
        if let Ok(mut guard) = state.inner.lock() {
            guard.passthrough = false;
        }
        update_tray_label(app, state, false);
        Ok(false)
    }
}

pub fn toggle_passthrough(app: &AppHandle, state: &AppState) -> Result<bool, String> {
    let current = state
        .inner
        .lock()
        .map(|g| g.passthrough)
        .map_err(|_| "状态读取失败".to_string())?;
    set_passthrough(app, state, !current)
}

pub fn update_tray_label(app: &AppHandle, state: &AppState, passthrough: bool) {
    let label = if passthrough {
        "退出穿透模式"
    } else {
        "进入穿透模式"
    };
    if let Ok(guard) = state.tray.lock() {
        if let Some(tray) = guard.as_ref() {
            if let Err(e) = tray.passthrough_item.set_text(label) {
                logging::error("tray", format!("更新穿透菜单文案失败：{e}"));
            }
            let _ = app;
        }
    }
}
