//! 系统托盘：菜单、左键显隐窗口与退出流程。

use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

use super::passthrough;
use super::position;
use super::AppState;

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

    if let Ok(mut guard) = state.tray.lock() {
        *guard = Some(super::TrayControls {
            passthrough_item: toggle_passthrough.clone(),
            always_on_top_item: toggle_top.clone(),
        });
    }

    let mut builder = TrayIconBuilder::with_id("main-tray")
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
    let _tray = builder.build(app)?;
    Ok(())
}

fn handle_menu_event(app: &AppHandle, event: tauri::menu::MenuEvent) {
    let id = event.id().as_ref().to_string();
    match id.as_str() {
        MENU_TOGGLE_VISIBLE => toggle_window_visibility(app),
        MENU_TOGGLE_PASSTHROUGH => toggle_passthrough_from_tray(app),
        MENU_TOGGLE_TOP => toggle_top_from_tray(app),
        MENU_QUIT => request_exit(app),
        _ => {}
    }
}

pub fn toggle_window_visibility(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let visible = window.is_visible().unwrap_or(false);
    let focused = window.is_focused().unwrap_or(false);
    if visible && focused {
        let _ = window.hide();
    } else {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn toggle_passthrough_from_tray(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Err(e) = passthrough::toggle_passthrough(app, &state) {
        eprintln!("tray toggle passthrough failed: {e}");
    }
}

fn toggle_top_from_tray(app: &AppHandle) {
    let state = app.state::<AppState>();
    let current = state
        .inner
        .lock()
        .map(|g| g.settings.always_on_top)
        .unwrap_or(true);
    let enabled = !current;
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if let Err(e) = window.set_always_on_top(enabled) {
        eprintln!("tray set_always_on_top failed: {e}");
        return;
    }
    let snapshot = {
        let Ok(mut guard) = state.inner.lock() else {
            return;
        };
        guard.settings.always_on_top = enabled;
        guard.settings.clone()
    };
    if let Err(e) = state.storage.save_settings(&snapshot) {
        eprintln!("tray save settings failed: {e}");
    }
    if let Ok(guard) = state.tray.lock() {
        if let Some(tray) = guard.as_ref() {
            let _ = tray.always_on_top_item.set_checked(enabled);
        }
    };
}

/// 托盘“退出”：先 flush 待保存数据，再真正退出进程。
pub fn request_exit(app: &AppHandle) {
    let state = app.state::<AppState>();
    state.exiting.store(true, Ordering::SeqCst);

    // 通知前端立即同步保存尚未落盘的防抖任务
    let _ = app.emit_to("main", "flush-before-exit", ());
    // 立即写入当前窗口几何
    if let Some(window) = app.get_webview_window("main") {
        if let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) {
            let snapshot = {
                let Ok(mut guard) = state.inner.lock() else {
                    return;
                };
                guard.settings.position = labeltodo_core::model::Position { x: pos.x, y: pos.y };
                guard.settings.size = labeltodo_core::model::Size {
                    width: size.width,
                    height: size.height,
                };
                guard.settings.position_set = true;
                guard.settings.clone()
            };
            if let Err(e) = state.storage.save_settings(&snapshot) {
                eprintln!("exit flush settings failed: {e}");
            }
        }
    }

    position::flush_geometry(app);
    let handle = app.clone();
    std::thread::spawn(move || {
        // 给前端 350ms 响应 flush-before-exit 并完成 save_tasks
        std::thread::sleep(Duration::from_millis(350));
        handle.exit(0);
    });
}
