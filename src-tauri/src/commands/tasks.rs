//! 任务与启动状态 IPC 命令。

use labeltodo_core::model::{LoadState, Task, TasksFile, FILE_VERSION};
use labeltodo_core::rules::normalize_tasks;
use tauri::{AppHandle, State};

use crate::logging;
use crate::window::{tray, AppState};

#[tauri::command]
pub fn load_state(app: AppHandle, state: State<'_, AppState>) -> Result<LoadState, String> {
    let tasks = state.tasks.lock().map_err(|_| "读取待办列表失败".to_string())?.clone();
    let guard = state
        .inner
        .lock()
        .map_err(|_| "读取应用状态失败".to_string())?;
    Ok(LoadState {
        tasks,
        settings: guard.settings.clone(),
        tasks_writable: state.storage.tasks_writable(),
        tray_available: tray::is_available(&app),
    })
}

#[tauri::command]
pub async fn save_tasks(tasks: Vec<Task>, state: State<'_, AppState>) -> Result<(), String> {
    let normalized = normalize_tasks(tasks).map_err(|e| {
        logging::error("tasks", format!("待办校验失败：{e}"));
        format!("待办内容无效：{e}")
    })?;
    let file = TasksFile { version: FILE_VERSION, tasks: normalized };
    let mut guard = state
        .tasks
        .lock()
        .map_err(|_| "更新任务状态失败".to_string())?;
    state.storage.save_tasks(&file).map_err(|e| {
        logging::error("tasks", format!("保存待办失败：{e}"));
        format!("保存失败：{e}")
    })?;
    *guard = file.tasks;
    Ok(())
}
