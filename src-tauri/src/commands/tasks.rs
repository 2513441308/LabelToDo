//! 任务与启动状态 IPC 命令。

use labeltodo_core::model::{LoadState, Task};
use labeltodo_core::rules::{normalize_tasks, validate_task_text};
use tauri::State;

use crate::window::AppState;

#[tauri::command]
pub fn load_state(state: State<'_, AppState>) -> Result<LoadState, String> {
    let guard = state
        .inner
        .lock()
        .map_err(|_| "读取应用状态失败".to_string())?;
    Ok(LoadState {
        tasks: guard.tasks.clone(),
        settings: guard.settings.clone(),
        startup_notice: guard.startup_notice.clone(),
    })
}

#[tauri::command]
pub fn save_tasks(tasks: Vec<Task>, state: State<'_, AppState>) -> Result<(), String> {
    let normalized = normalize_tasks(tasks).map_err(|e| {
        eprintln!("save_tasks validation failed: {e}");
        format!("待办内容无效：{e}")
    })?;
    for task in &normalized {
        validate_task_text(&task.text).map_err(|e| e.to_string())?;
    }

    // 先落盘成功后再更新内存缓存，保证写盘失败时内存快照不冒充已持久化
    state
        .storage
        .save_tasks(&normalized)
        .map_err(|e| format!("保存失败：{e}"))?;

    let mut guard = state
        .inner
        .lock()
        .map_err(|_| "更新任务状态失败".to_string())?;
    guard.tasks = normalized;
    Ok(())
}
