//! 任务标签窗口与主面板最小化 IPC 命令。

use tauri::{AppHandle, State};

use crate::window::{labels, panel, AppState};

#[tauri::command]
pub fn expand_task_label(task_id: String, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    labels::expand_label(&app, &state, &task_id)
}

#[tauri::command]
pub fn collapse_task_label(task_id: String, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    labels::collapse_label(&app, &state, &task_id)
}

#[tauri::command]
pub fn set_task_color(task_id: String, color: String, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    labels::set_task_color(&app, &state, &task_id, &color)
}

#[tauri::command]
pub fn collapse_main_panel(app: AppHandle) -> Result<(), String> {
    panel::collapse_main(&app)
}

#[tauri::command]
pub fn expand_main_panel(app: AppHandle) -> Result<(), String> {
    panel::expand_main(&app)
}
