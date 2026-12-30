//! 设置与置顶状态 IPC 命令。

use labeltodo_core::rules::sanitize_settings;
use tauri::{AppHandle, Emitter, State};

use crate::window::{position, tray, AppState};

#[tauri::command]
pub fn toggle_always_on_top(app: AppHandle) -> Result<(), String> {
    tray::toggle_always_on_top(&app)
}

/// 保存界面颜色与普通/穿透背景不透明度；运行态立即生效，写盘失败时保留运行态并通过事件提示。
#[tauri::command]
pub fn save_appearance(
    background_color: String,
    opacity: f32,
    passthrough_opacity: f32,
    label_style: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let clean = {
        let mut guard = state
            .inner
            .lock()
            .map_err(|_| "更新外观设置失败".to_string())?;
        guard.settings.background_color = background_color;
        guard.settings.opacity = opacity;
        guard.settings.passthrough_opacity = passthrough_opacity;
        guard.settings.label_style = label_style;
        let clean = sanitize_settings(guard.settings.clone());
        guard.settings = clean.clone();
        clean
    };
    let saved = position::save_settings(&app, &state, &clean);
    let _ = app.emit("settings-updated", &clean);
    saved
}
