//! 系统托盘：菜单、左键显隐窗口与退出流程。

use std::sync::atomic::Ordering;

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

use crate::logging;
use super::{labels, passthrough, panel, position, AppState};

const TRAY_ID: &str = "main-tray";
pub const EXIT_REQUESTED: &str = "exit-requested";
pub const ALWAYS_ON_TOP_CHANGED: &str = "always-on-top-changed";

pub const MENU_TOGGLE_VISIBLE: &str = "tray-toggle-visible";
pub const MENU_TOGGLE_PASSTHROUGH: &str = "tray-toggle-passthrough";
pub const MENU_TOGGLE_TOP: &str = "tray-toggle-top";
pub const MENU_QUIT: &str = "tray-quit";

pub fn init_tray(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    let always_on_top = state
        .inner
        .lock()
        .map(|g| g.settings.always_on_top)
        .unwrap_or(true);

    let toggle_visible = MenuItem::with_id(app, MENU_TOGGLE_VISIBLE, "显示 / 隐藏卡片", true, None::<&str>)?;
    let toggle_passthrough = MenuItem::with_id(app, MENU_TOGGLE_PASSTHROUGH, "进入穿透模式", true, None::<&str>)?;
    let toggle_top = CheckMenuItem::with_id(app, MENU_TOGGLE_TOP, "窗口置顶", true, always_on_top, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, MENU_QUIT, "退出 LabelToDo", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&toggle_visible, &toggle_passthrough, &toggle_top, &separator, &quit])?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("LabelToDo（Ctrl+Alt+G 切换穿透）")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(handle_menu_event)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                toggle_window_visibility(app);
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }
    builder.build(app)?;
    if let Ok(mut guard) = state.tray.lock() {
        *guard = Some(super::TrayControls {
            passthrough_item: toggle_passthrough,
            always_on_top_item: toggle_top,
        });
    }
    Ok(())
}

pub fn is_available(app: &AppHandle) -> bool {
    app.tray_by_id(TRAY_ID).is_some()
}

fn handle_menu_event(app: &AppHandle, event: tauri::menu::MenuEvent) {
    let id = event.id().as_ref().to_string();
    match id.as_str() {
        MENU_TOGGLE_VISIBLE => toggle_window_visibility(app),
        MENU_TOGGLE_PASSTHROUGH => toggle_passthrough_from_tray(app),
        MENU_TOGGLE_TOP => {
            if let Err(e) = toggle_always_on_top(app) {
                logging::error("tray", format!("托盘切换置顶失败：{e}"));
            }
        }
        MENU_QUIT => request_exit(app),
        _ => {}
    }
}

pub fn toggle_window_visibility(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let visible = window.is_visible().unwrap_or(false);
    if visible {
        let _ = window.hide();
        labels::set_labels_visible(app, false);
    } else {
        if state_is_panel_collapsed(app) {
            let _ = panel::expand_main(app);
        }
        let _ = window.show();
        let _ = window.set_focus();
        labels::set_labels_visible(app, true);
    }
}

fn toggle_passthrough_from_tray(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Err(e) = passthrough::toggle_passthrough(app, &state) {
        logging::error("tray", format!("托盘切换穿透失败：{e}"));
    }
}

fn state_is_panel_collapsed(app: &AppHandle) -> bool {
    app.state::<AppState>().is_panel_collapsed()
}

pub fn toggle_always_on_top(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let window = app.get_webview_window("main").ok_or("主窗口不存在")?;
    let enabled = !state.inner.lock().map_err(|_| "读取置顶状态失败")?.settings.always_on_top;
    window.set_always_on_top(enabled).map_err(|e| format!("切换窗口置顶失败：{e}"))?;
    let saved = {
        let mut data = state.inner.lock().map_err(|_| "更新设置状态失败")?;
        data.settings.always_on_top = enabled;
        position::save_settings(app, &state, &data.settings)
    };
    if let Ok(guard) = state.tray.lock() {
        if let Some(tray) = guard.as_ref() {
            let _ = tray.always_on_top_item.set_checked(enabled);
        }
    }
    let _ = app.emit_to("main", ALWAYS_ON_TOP_CHANGED, enabled);
    saved
}

pub fn hide_or_exit(app: &AppHandle) -> Result<(), String> {
    if is_available(app) {
        let window = app.get_webview_window("main").ok_or("主窗口不存在")?;
        window.hide().map_err(|e| format!("隐藏卡片失败：{e}"))?;
        labels::set_labels_visible(app, false);
        Ok(())
    } else {
        request_exit(app);
        Ok(())
    }
}

fn request_exit(app: &AppHandle) {
    if let Err(e) = app.emit_to("main", EXIT_REQUESTED, ()) {
        logging::error("tray", format!("发送退出请求失败：{e}"));
    }
}

pub fn finish_exit(app: &AppHandle, saved: bool) {
    let state = app.state::<AppState>();
    if !saved {
        if let Err(e) = passthrough::set_passthrough(app, &state, false) {
            logging::error("exit", format!("保存失败后恢复可交互窗口失败：{e}"));
        }
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.show();
            let _ = window.set_focus();
        }
        labels::set_labels_visible(app, true);
        return;
    }
    state.exiting.store(true, Ordering::SeqCst);
    position::flush_geometry(app);
    app.exit(0);
}
