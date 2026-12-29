//! 穿透模式 IPC 命令。

use tauri::{AppHandle, State};

use crate::window::passthrough;
use crate::window::AppState;

#[tauri::command]
pub fn set_passthrough(enabled: bool, app: AppHandle, state: State<'_, AppState>) -> Result<bool, String> {
    passthrough::set_passthrough(&app, &state, enabled)
}

#[tauri::command]
pub fn get_passthrough(state: State<'_, AppState>) -> bool {
    state
        .inner
        .lock()
        .map(|g| g.passthrough)
        .unwrap_or(false)
}
