//! 设置与置顶状态 IPC 命令。

use tauri::AppHandle;

use crate::window::tray;

#[tauri::command]
pub fn toggle_always_on_top(app: AppHandle) -> Result<(), String> {
    tray::toggle_always_on_top(&app)
}
