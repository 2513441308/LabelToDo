mod commands;
mod logging;
mod storage;
mod window;

use tauri::{Manager, WindowEvent};

use crate::window::shortcuts::handle_shortcut;
use crate::window::AppState;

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
            let data_dir = storage::resolve_data_dir();
            logging::init(data_dir.join("logs"));
            logging::info("app", format!("启动 LabelToDo，数据目录：{}", data_dir.display()));

            let (storage, loaded) = storage::Storage::from_env();
            for notice in &loaded.notices {
                logging::warn("storage", notice);
            }
            let state = AppState::new(storage, loaded);
            app.manage(state);

            let app_handle = app.handle().clone();
            let state_ref = app_handle.state::<AppState>();
            window::restore_on_startup(&app_handle);

            if let Some(window) = app.get_webview_window("main") {
                if let Err(e) = window.set_ignore_cursor_events(false) {
                    logging::error("window", format!("启动重置忽略鼠标事件失败：{e}"));
                }
            }

            if let Err(e) = window::tray::init_tray(&app_handle) {
                logging::error("tray", format!("初始化系统托盘失败：{e}；关闭卡片将退出应用，穿透只读暂不可用"));
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.set_skip_taskbar(false);
                }
            }

            if let Some(shortcut_notice) = window::shortcuts::register_shortcuts(&app_handle, &state_ref) {
                logging::warn("shortcuts", shortcut_notice);
            }

            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                let app = window.app_handle();
                let state = app.state::<AppState>();
                if window.label() != "main" {
                    api.prevent_close();
                    if let Some(task_id) = window::labels::task_id_from_window_label(window.label()) {
                        if let Err(e) = window::labels::collapse_label(app, &state, &task_id) {
                            logging::error("labels", format!("关闭任务标签时折叠失败：{e}"));
                        }
                    }
                    return;
                }
                if !state.is_exiting() {
                    api.prevent_close();
                    if let Err(e) = window::tray::hide_or_exit(app) {
                        logging::error("window", format!("隐藏或退出卡片失败：{e}"));
                    }
                }
            }
            WindowEvent::Moved(pos) => {
                let app = window.app_handle();
                if window.label() != "main" {
                    if let Some(task_id) = window::labels::task_id_from_window_label(window.label()) {
                        window::labels::schedule_label_move(app, &task_id);
                    }
                    return;
                }
                let state = app.state::<AppState>();
                if state.is_panel_collapsed() || state.is_main_geometry_suppressed() {
                    return;
                }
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
                if window.label() != "main" {
                    return;
                }
                let state = app.state::<AppState>();
                if state.is_panel_collapsed() || state.is_main_geometry_suppressed() {
                    return;
                }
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
            commands::logging::log_message,
            commands::export::export_tasks_save_as,
            commands::export::export_logs_save_as,
            commands::labels::expand_task_label,
            commands::labels::collapse_task_label,
            commands::labels::set_task_color,
            commands::labels::collapse_main_panel,
            commands::labels::expand_main_panel,
            commands::window::set_passthrough,
            commands::window::get_passthrough,
            commands::window::close_card,
            commands::window::finish_exit,
        ])
        .run(tauri::generate_context!())
        .expect("error while running LabelToDo");
}
