//! `user-data/todos.json` 与 `user-data/settings.json` 的读写与损坏恢复。

mod atomic;
mod paths;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use labeltodo_core::model::{Settings, Task, TasksFile, FILE_VERSION};
use labeltodo_core::rules::{normalize_tasks, sanitize_settings};

use self::atomic::atomic_write_bytes;
use self::paths::resolve_data_dir;

#[derive(Debug, Clone, Default)]
pub struct LoadedData {
    pub tasks: Vec<Task>,
    pub settings: Settings,
    pub notices: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Storage {
    dir: PathBuf,
}

impl Storage {
    pub fn from_env() -> Self {
        Self {
            dir: resolve_data_dir(),
        }
    }

    pub fn todos_path(&self) -> PathBuf {
        self.dir.join("todos.json")
    }

    pub fn settings_path(&self) -> PathBuf {
        self.dir.join("settings.json")
    }

    pub fn load_all(&self) -> LoadedData {
        let mut out = LoadedData::default();

        let todos_path = self.todos_path();
        if let Some(raw) = self.read_optional(&todos_path, &mut out.notices, "待办") {
            match serde_json::from_str::<TasksFile>(&raw) {
                Ok(file) if file.version == FILE_VERSION => match normalize_tasks(file.tasks) {
                    Ok(tasks) => out.tasks = tasks,
                    Err(err) => {
                        self.backup_corrupt(&todos_path, &mut out.notices, &format!("待办数据校验失败（{err}）"));
                    }
                },
                Ok(file) => {
                    self.backup_corrupt(&todos_path, &mut out.notices, &format!("todos.json 版本 {} 不受支持", file.version));
                }
                Err(err) => {
                    self.backup_corrupt(&todos_path, &mut out.notices, &format!("todos.json 解析失败（{err}）"));
                }
            }
        }

        let settings_path = self.settings_path();
        if let Some(raw) = self.read_optional(&settings_path, &mut out.notices, "设置") {
            match serde_json::from_str::<Settings>(&raw) {
                Ok(settings) if settings.version == FILE_VERSION => {
                    out.settings = sanitize_settings(settings);
                }
                Ok(settings) => {
                    self.backup_corrupt(&settings_path, &mut out.notices, &format!("settings.json 版本 {} 不受支持", settings.version));
                }
                Err(err) => {
                    self.backup_corrupt(&settings_path, &mut out.notices, &format!("settings.json 解析失败（{err}）"));
                }
            }
        }

        out
    }

    fn read_optional(&self, path: &Path, notices: &mut Vec<String>, label: &str) -> Option<String> {
        if !path.exists() {
            return None;
        }
        match fs::read_to_string(path) {
            Ok(s) => Some(s),
            Err(err) => {
                eprintln!("read failed ({}): {err}", path.display());
                notices.push(format!("读取{label}文件失败（{err}），本次已使用默认数据启动"));
                None
            }
        }
    }

    /// 损坏文件改名为 `*.corrupt-<毫秒时间戳>.json`；若改名失败则保留原文件且不覆盖。
    fn backup_corrupt(&self, path: &Path, notices: &mut Vec<String>, reason: &str) {
        eprintln!("corrupt file ({}): {reason}", path.display());
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("data");
        let backup = self.dir.join(format!("{name}.corrupt-{stamp}.json"));
        match fs::rename(path, &backup) {
            Ok(()) => notices.push(format!("{reason}，原文件已备份为 {}，已使用默认数据启动", backup.file_name().unwrap_or_default().to_string_lossy())),
            Err(err) => {
                eprintln!("backup rename failed: {err}");
                notices.push(format!("{reason}，且备份改名失败（{err}），已暂用默认数据（未覆盖原文件）"));
            }
        }
    }

    pub fn save_tasks(&self, tasks: &[Task]) -> Result<(), String> {
        let file = TasksFile {
            version: FILE_VERSION,
            tasks: tasks.to_vec(),
        };
        let bytes = serde_json::to_vec_pretty(&file).map_err(|e| format!("序列化待办失败：{e}"))?;
        atomic_write_bytes(&self.todos_path(), &bytes)
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(settings).map_err(|e| format!("序列化设置失败：{e}"))?;
        atomic_write_bytes(&self.settings_path(), &bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use labeltodo_core::model::{Position, Size};
    use labeltodo_core::rules::new_task;

    fn unique_temp_dir(tag: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("labeltodo-test-{tag}-{}-{stamp}", std::process::id()))
    }

    #[test]
    fn roundtrip_and_missing_files_default() {
        let dir = unique_temp_dir("roundtrip");
        let storage = Storage { dir: dir.clone() };
        let initial = storage.load_all();
        assert!(initial.tasks.is_empty());
        assert_eq!(initial.settings, Settings::default());
        assert!(initial.notices.is_empty());

        let mut tasks = vec![new_task("买牛奶", 100).unwrap(), new_task("回邮件", 200).unwrap()];
        tasks[0].completed = true;
        storage.save_tasks(&tasks).unwrap();
        let settings = Settings {
            always_on_top: false,
            position: Position { x: 500, y: 300 },
            size: Size { width: 360, height: 480 },
            position_set: true,
            ..Default::default()
        };
        storage.save_settings(&settings).unwrap();

        // reload from a fresh Storage instance on the same directory
        let reloaded = Storage { dir: dir.clone() }.load_all();
        assert_eq!(reloaded.tasks, tasks);
        assert_eq!(reloaded.settings, settings);
        assert!(reloaded.notices.is_empty());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn corrupt_json_is_backed_up_and_not_overwritten() {
        let dir = unique_temp_dir("corrupt");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("todos.json"), "{bad json").unwrap();
        fs::write(dir.join("settings.json"), "not json at all").unwrap();

        let storage = Storage { dir: dir.clone() };
        let loaded = storage.load_all();
        assert!(loaded.tasks.is_empty());
        assert_eq!(loaded.settings, Settings::default());
        assert_eq!(loaded.notices.len(), 2);
        assert!(!dir.join("todos.json").exists(), "corrupt original should be renamed away");
        let entries: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert!(entries.iter().any(|n| n.starts_with("todos.corrupt-") && n.ends_with(".json")), "entries: {entries:?}");
        assert!(entries.iter().any(|n| n.starts_with("settings.corrupt-")), "entries: {entries:?}");
        assert!(!entries.iter().any(|n| n == "todos.json"));

        fs::remove_dir_all(&dir).unwrap();
    }
}
