//! 任务标签窗口 IPC 命令。

use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::window::{drag_preview, labels, AppState};

#[tauri::command]
pub fn get_label_window_state(
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> labels::LabelWindowState {
    let window_label = window.label();
    let task_id = labels::task_id_for_window(window.app_handle(), window_label);
    let view = match &task_id {
        Some(id) => labels::label_view(&state, id),
        None => drag_preview::preview_view(&state, window_label),
    };
    labels::LabelWindowState { task_id, view }
}

#[tauri::command]
pub fn drag_preview_ready(task_id: String, window: WebviewWindow, state: State<'_, AppState>) {
    drag_preview::mark_ready(&state, window.label(), &task_id);
}

#[tauri::command]
pub fn expand_task_label(
    task_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    labels::expand_label(&app, &state, &task_id)
}

#[tauri::command]
pub fn collapse_task_label(
    task_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    labels::collapse_label(&app, &state, &task_id)
}

#[tauri::command]
pub fn set_task_color(
    task_id: String,
    color: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    labels::set_task_color(&app, &state, &task_id, &color)
}

#[tauri::command]
pub async fn detach_task_label(
    task_id: String,
    x: i32,
    y: i32,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let tasks = labels::detach_task(&app, &state, &task_id, (x, y))?;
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

#[tauri::command]
pub async fn show_drag_preview(
    task_id: String,
    grab_x: f64,
    grab_y: f64,
    app: AppHandle,
) -> Result<(), String> {
    drag_preview::show(&app, &task_id, grab_x, grab_y)
}

#[tauri::command]
pub async fn hide_drag_preview(app: AppHandle) -> Result<(), String> {
    drag_preview::hide(&app);
    Ok(())
}
