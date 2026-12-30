//! “另存为”导出命令：待办导出与日志另存为。

use labeltodo_core::model::{Task, TasksFile, FILE_VERSION};
use std::path::Path;
use tauri::State;

use crate::logging;
use crate::window::AppState;

fn markdown_export(tasks: &[Task]) -> String {
    let mut out = String::from("# LabelToDo 待办\n\n");
    for task in tasks {
        let mark = if task.completed { "x" } else { " " };
        let text = task.text.replace(['\r', '\n'], " ");
        out.push_str(&format!("- [{mark}] {text}\n"));
    }
    out
}

fn text_export(tasks: &[Task]) -> String {
    let mut out = String::new();
    for task in tasks {
        let mark = if task.completed { "x" } else { " " };
        let text = task.text.replace(['\r', '\n'], " ");
        out.push_str(&format!("[{mark}] {text}\n"));
    }
    out
}

fn export_tasks_content(tasks: &[Task], path: &Path) -> Result<String, String> {
    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_else(|| "json".to_string());
    match ext.as_str() {
        "md" | "markdown" => Ok(markdown_export(tasks)),
        "txt" => Ok(text_export(tasks)),
        _ => {
            let file = TasksFile {
                version: FILE_VERSION,
                tasks: tasks.to_vec(),
            };
            serde_json::to_string_pretty(&file).map_err(|e| format!("生成待办 JSON 失败：{e}"))
        }
    }
}

/// 弹出系统保存对话框，将当前待办导出为 JSON/Markdown/TXT；取消时返回 None。
#[tauri::command]
pub async fn export_tasks_save_as(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let tasks = state
        .tasks
        .lock()
        .map_err(|_| "读取待办失败".to_string())?
        .clone();
    let path = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .add_filter("Markdown", &["md"])
        .add_filter("文本", &["txt"])
        .set_file_name("labeltodo-todos.json")
        .save_file();
    let Some(path) = path else {
        logging::info("export", "待办另存为已取消");
        return Ok(None);
    };
    let content = export_tasks_content(&tasks, &path)?;
    if let Err(err) = std::fs::write(&path, content) {
        let message = format!("导出待办失败：{err}");
        logging::error("export", format!("{message}（{}）", path.display()));
        return Err(message);
    }
    let path_text = path.display().to_string();
    logging::info("export", format!("待办已另存为：{path_text}"));
    Ok(Some(path_text))
}

/// 弹出系统保存对话框，将当前保留的日志另存为文本文件；取消时返回 None。
#[tauri::command]
pub async fn export_logs_save_as() -> Result<Option<String>, String> {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("文本", &["txt"])
        .add_filter("日志", &["log"])
        .set_file_name("labeltodo-log.txt")
        .save_file()
    else {
        logging::info("export", "日志另存为已取消");
        return Ok(None);
    };
    let mut content = logging::export_content();
    if content.is_empty() {
        content.push_str("（暂无日志）\n");
    }
    if let Err(err) = std::fs::write(&path, content) {
        let message = format!("导出日志失败：{err}");
        logging::error("export", format!("{message}（{}）", path.display()));
        return Err(message);
    }
    let path_text = path.display().to_string();
    logging::info("export", format!("日志已另存为：{path_text}"));
    Ok(Some(path_text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use labeltodo_core::rules::new_task;

    #[test]
    fn exports_tasks_as_json_markdown_and_text() {
        let mut tasks = vec![
            new_task("买牛奶", 100).unwrap(),
            new_task("多行\n任务", 200).unwrap(),
        ];
        tasks[0].completed = true;

        let json = export_tasks_content(&tasks, Path::new("out.json")).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["tasks"][0]["text"], "买牛奶");
        assert_eq!(parsed["tasks"][0]["completed"], true);
        assert_eq!(parsed["tasks"][1]["text"], "多行\n任务");

        let markdown = export_tasks_content(&tasks, Path::new("out.md")).unwrap();
        assert_eq!(markdown, "# LabelToDo 待办\n\n- [x] 买牛奶\n- [ ] 多行 任务\n");

        let text = export_tasks_content(&tasks, Path::new("out.txt")).unwrap();
        assert_eq!(text, "[x] 买牛奶\n[ ] 多行 任务\n");
    }
}
