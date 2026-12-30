mod commands;
mod storage;
mod window;

use tauri::{Manager, WindowEvent};

use crate::window::shortcuts::handle_shortcut;
use crate::window::AppState;

/// 合并启动阶段存储提示与快捷键注册提示。
fn merge_notice(target: &mut Option<String>, extra: Option<String>) {
    let Some(extra) = extra else {
        return;
    };
    match target {
        Some(existing) if !existing.is_empty() => existing.push_str(&format!("；{extra}")),
        _ => *target = Some(extra),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, state| {
                    handle_shortcut(app, *shortcut, state.state);
                })
                .build(),
        )
        .setup(|app| {
            let (storage, loaded) = storage::Storage::from_env();
            let state = AppState::new(storage, loaded);
            app.manage(state);

            let app_handle = app.handle().clone();
            let state_ref = app_handle.state::<AppState>();
            window::restore_on_startup(&app_handle);

            if let Some(window) = app.get_webview_window("main") {
                if let Err(e) = window.set_ignore_cursor_events(false) {
                    eprintln!("startup reset ignore_cursor_events failed: {e}");
                }
            }

            if let Err(e) = window::tray::init_tray(&app_handle) {
                eprintln!("init tray failed: {e}");
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.set_skip_taskbar(false);
                }
                if let Ok(mut guard) = state_ref.inner.lock() {
                    merge_notice(
                        &mut guard.startup_notice,
                        Some("系统托盘不可用：关闭卡片将退出应用，穿透只读暂不可用".into()),
                    );
                }
            }

            if let Some(shortcut_notice) = window::shortcuts::register_shortcuts(&app_handle, &state_ref) {
                if let Ok(mut guard) = state_ref.inner.lock() {
                    merge_notice(&mut guard.startup_notice, Some(shortcut_notice));
                }
            }

            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                let app = window.app_handle();
                let state = app.state::<AppState>();
                if !state.is_exiting() {
                    api.prevent_close();
                    if let Err(e) = window::tray::hide_or_exit(app) {
                        eprintln!("close card failed: {e}");
                    }
                }
            }
            WindowEvent::Moved(pos) => {
                let app = window.app_handle();
                let size = window
                    .inner_size()
                    .unwrap_or(tauri::PhysicalSize::new(320, 420));
                window::position::schedule_geometry_save(
                    app.clone(),
                    labeltodo_core::model::Position { x: pos.x, y: pos.y },
                    labeltodo_core::model::Size {
                        width: size.width,
                        height: size.height,
                    },
                );
            }
            WindowEvent::Resized(size) => {
                let app = window.app_handle();
                let pos = window
                    .outer_position()
                    .unwrap_or(tauri::PhysicalPosition::new(120, 120));
                window::position::schedule_geometry_save(
                    app.clone(),
                    labeltodo_core::model::Position { x: pos.x, y: pos.y },
                    labeltodo_core::model::Size {
                        width: size.width,
                        height: size.height,
                    },
                );
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::tasks::load_state,
            commands::tasks::save_tasks,
            commands::settings::toggle_always_on_top,
            commands::settings::save_appearance,
            commands::window::set_passthrough,
            commands::window::get_passthrough,
            commands::window::close_card,
            commands::window::finish_exit,
        ])
        .run(tauri::generate_context!())
        .expect("error while running LabelToDo");
}
