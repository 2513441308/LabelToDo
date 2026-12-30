//! 前端日志写入命令。

use crate::logging;

/// 接收前端错误/事件并写入日志文件；错误不会在界面显示。
#[tauri::command]
pub fn log_message(level: Option<String>, message: String) {
    let text: String = message.chars().take(4000).collect();
    match level.as_deref().unwrap_or("info") {
        "error" => logging::error("frontend", &text),
        "warn" => logging::warn("frontend", &text),
        _ => logging::info("frontend", &text),
    }
}
