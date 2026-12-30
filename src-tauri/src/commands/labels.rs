//! 任务标签窗口 IPC 命令。

use tauri::{AppHandle, State};

use crate::window::{labels, AppState};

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
pub async fn detach_task_label(
    task_id: String,
    origin_x: Option<f64>,
    origin_y: Option<f64>,
    origin_width: Option<f64>,
    origin_height: Option<f64>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let origin = origin_x
        .zip(origin_y)
        .zip(origin_width.zip(origin_height))
        .map(|((x, y), (width, height))| (x, y, width, height));
    let tasks = labels::detach_task(&app, &state, &task_id, origin)?;
    labels::sync_label_windows(&app, &tasks);
    Ok(())
}

#[tauri::command]
pub async fn attach_task_label(
    task_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    labels::attach_task(&app, &state, &task_id)?;
    Ok(())
}
