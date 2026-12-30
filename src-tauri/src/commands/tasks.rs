//! 任务与启动状态 IPC 命令。

use labeltodo_core::model::{LoadState, Task, TasksFile, FILE_VERSION};
use labeltodo_core::rules::{normalize_task_color, normalize_tasks};
use tauri::{AppHandle, Emitter, State};

use crate::logging;
use crate::window::{labels, tray, AppState};

#[tauri::command]
pub async fn load_state(app: AppHandle, state: State<'_, AppState>) -> Result<LoadState, String> {
    let tasks = state.tasks.lock().map_err(|_| "读取待办列表失败".to_string())?.clone();
    let settings = state
        .inner
        .lock()
        .map_err(|_| "读取应用状态失败".to_string())?
        .settings
        .clone();
    let tasks_writable = state.storage.tasks_writable();
    let tray_available = tray::is_available(&app);
    labels::sync_label_windows(&app, &tasks);
    Ok(LoadState {
        tasks,
        settings,
        tasks_writable,
        tray_available,
    })
}

#[tauri::command]
pub async fn save_tasks(tasks: Vec<Task>, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let normalized = normalize_tasks(tasks).map_err(|e| {
        logging::error("tasks", format!("待办校验失败：{e}"));
        format!("待办内容无效：{e}")
    })?;
    let merged = {
        let mut guard = state
            .tasks
            .lock()
            .map_err(|_| "更新任务状态失败".to_string())?;
        let mut next = normalized;
        for (index, task) in next.iter_mut().enumerate() {
            if let Some(old) = guard.iter().find(|old| old.id == task.id) {
                // 标签颜色/拖出状态/位置/折叠由后端标签窗口与颜色命令管理，避免主界面旧快照覆盖
                task.label = old.label.clone();
            } else {
                task.label.color = normalize_task_color(&task.label.color, index);
                task.label.detached = false;
                task.label.position = None;
                task.label.dock_edge = None;
                task.label.collapsed = false;
            }
        }
        let file = TasksFile { version: FILE_VERSION, tasks: next };
        state.storage.save_tasks(&file).map_err(|e| {
            logging::error("tasks", format!("保存待办失败：{e}"));
            format!("保存失败：{e}")
        })?;
        *guard = file.tasks.clone();
        file.tasks
    };
    let _ = app.emit("tasks-updated", &merged);
    labels::sync_label_windows(&app, &merged);
    Ok(())
}
