//! 设置与置顶状态 IPC 命令。

use labeltodo_core::model::Settings;
use labeltodo_core::rules::sanitize_settings;
use tauri::State;

use crate::window::AppState;

#[tauri::command]
pub fn save_settings(settings: Settings, state: State<'_, AppState>) -> Result<(), String> {
    let clean = sanitize_settings(settings);
    state
        .storage
        .save_settings(&clean)
        .map_err(|e| format!("保存设置失败：{e}"))?;

    let mut guard = state
        .inner
        .lock()
        .map_err(|_| "更新设置状态失败".to_string())?;
    guard.settings = clean;
    Ok(())
}

#[tauri::command]
pub fn set_always_on_top(enabled: bool, app: tauri::AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    use tauri::Manager;
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "主窗口不存在".to_string())?;
    window
        .set_always_on_top(enabled)
        .map_err(|e| format!("切换窗口置顶失败：{e}"))?;

    let snapshot = {
        let mut guard = state
            .inner
            .lock()
            .map_err(|_| "更新设置状态失败".to_string())?;
        guard.settings.always_on_top = enabled;
        guard.settings.clone()
    };
    state
        .storage
        .save_settings(&snapshot)
        .map_err(|e| format!("保存置顶设置失败：{e}"))?;

    if let Ok(tray) = state.tray.lock() {
        if let Some(controls) = tray.as_ref() {
            let _ = controls.always_on_top_item.set_checked(enabled);
        }
    }
    Ok(())
}
