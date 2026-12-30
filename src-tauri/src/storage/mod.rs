//! `user-data/todos.json` 与 `user-data/settings.json` 的读写与损坏恢复。

mod atomic;
mod paths;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use labeltodo_core::model::{Settings, Task, TasksFile, FILE_VERSION};
use labeltodo_core::rules::{normalize_tasks, sanitize_settings};

use crate::logging;
use self::atomic::atomic_write_bytes;

pub fn resolve_data_dir() -> PathBuf {
    paths::resolve_data_dir()
}

pub struct LoadedData {
    pub tasks: Vec<Task>,
    pub settings: Settings,
    pub notices: Vec<String>,
}

pub struct Storage {
    dir: PathBuf,
    tasks_writable: bool,
    settings_writable: bool,
}

impl Storage {
    pub fn from_env() -> (Self, LoadedData) {
        Self::open(resolve_data_dir())
    }

    fn open(dir: PathBuf) -> (Self, LoadedData) {
        let mut notices = Vec::new();
        let (tasks, tasks_writable) = load_file(&dir, "todos", &mut notices, |raw| {
            let file: TasksFile = decode(raw)?;
            check_version(file.version)?;
            normalize_tasks(file.tasks)
        });
        let (settings, settings_writable) = load_file(&dir, "settings", &mut notices, |raw| {
            let settings: Settings = decode(raw)?;
            check_version(settings.version)?;
            Ok(sanitize_settings(settings))
        });
        (
            Self { dir, tasks_writable, settings_writable },
            LoadedData { tasks, settings, notices },
        )
    }

    pub fn tasks_writable(&self) -> bool {
        self.tasks_writable
    }

    pub fn save_tasks(&self, file: &TasksFile) -> Result<(), String> {
        if !self.tasks_writable {
            return Err("待办文件受保护，请处理原文件后重启".into());
        }
        let bytes = serde_json::to_vec_pretty(file).map_err(|e| format!("序列化待办失败：{e}"))?;
        atomic_write_bytes(&self.dir.join("todos.json"), &bytes)
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        if !self.settings_writable {
            return Err("设置文件受保护，请处理原文件后重启".into());
        }
        let bytes = serde_json::to_vec_pretty(settings).map_err(|e| format!("序列化设置失败：{e}"))?;
        atomic_write_bytes(&self.dir.join("settings.json"), &bytes)
    }
}

fn decode<T: serde::de::DeserializeOwned>(raw: &[u8]) -> Result<T, String> {
    serde_json::from_slice(raw).map_err(|e| format!("解析失败（{e}）"))
}

fn check_version(version: u32) -> Result<(), String> {
    if version == FILE_VERSION {
        Ok(())
    } else {
        Err(format!("版本 {version} 不受支持"))
    }
}

fn load_file<T: Default>(
    dir: &Path,
    name: &str,
    notices: &mut Vec<String>,
    decode: impl FnOnce(&[u8]) -> Result<T, String>,
) -> (T, bool) {
    let filename = format!("{name}.json");
    let path = dir.join(&filename);
    let raw = match fs::read(&path) {
        Ok(raw) => raw,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return (T::default(), true),
        Err(err) => {
            logging::error("storage", format!("读取 {} 失败：{err}", path.display()));
            notices.push(format!("无法读取 {filename}，本次运行不会覆盖原文件；请检查文件后重启"));
            return (T::default(), false);
        }
    };
    let reason = match decode(&raw) {
        Ok(value) => return (value, true),
        Err(reason) => reason,
    };
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default();
    let backup = format!("{name}.corrupt-{stamp}.json");
    logging::warn("storage", format!("{filename} {reason}"));
    match fs::rename(&path, dir.join(&backup)) {
        Ok(()) => {
            notices.push(format!("{filename} {reason}，原文件已备份为 {backup}，已使用默认数据启动"));
            (T::default(), true)
        }
        Err(err) => {
            logging::error("storage", format!("备份 {} 失败：{err}", path.display()));
            notices.push(format!("{filename} {reason}且无法备份，本次运行不会覆盖原文件；请检查文件后重启"));
            (T::default(), false)
        }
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
        let (storage, initial) = Storage::open(dir.clone());
        assert!(initial.tasks.is_empty());
        assert_eq!(initial.settings, Settings::default());
        assert!(initial.notices.is_empty());

        let mut tasks = vec![new_task("买牛奶", 100).unwrap(), new_task("回邮件", 200).unwrap()];
        tasks[0].completed = true;
        let tasks = normalize_tasks(tasks).unwrap();
        let file = TasksFile { version: FILE_VERSION, tasks };
        storage.save_tasks(&file).unwrap();
        let settings = Settings {
            always_on_top: false,
            position: Position { x: 500, y: 300 },
            size: Size { width: 360, height: 480 },
            position_set: true,
            ..Default::default()
        };
        storage.save_settings(&settings).unwrap();

        // reload from a fresh Storage instance on the same directory
        let (_, reloaded) = Storage::open(dir.clone());
        assert_eq!(reloaded.tasks, file.tasks);
        assert_eq!(reloaded.settings, settings);
        assert!(reloaded.notices.is_empty());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn unreadable_tasks_cannot_be_overwritten_after_startup() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = unique_temp_dir("unreadable");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("todos.json");
        let original = br#"{"version":1,"tasks":[]}"#;
        fs::write(&path, original).unwrap();
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        let (storage, loaded) = Storage::open(dir.clone());
        assert!(!loaded.notices.is_empty());
        drop(lock);
        let file = TasksFile { tasks: vec![new_task("新任务", 100).unwrap()], ..Default::default() };
        assert!(storage.save_tasks(&file).is_err());
        assert_eq!(fs::read(&path).unwrap(), original);
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn backup_failure_does_not_authorize_overwriting_the_original() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = unique_temp_dir("backup-failed");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        let original = b"{broken settings";
        fs::write(&path, original).unwrap();
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&path)
            .unwrap();
        let (storage, loaded) = Storage::open(dir.clone());
        assert!(!loaded.notices.is_empty());
        drop(lock);
        assert!(storage.save_settings(&Settings::default()).is_err());
        assert_eq!(fs::read(&path).unwrap(), original);
        let file = TasksFile { tasks: vec![new_task("独立的任务文件", 100).unwrap()], ..Default::default() };
        storage.save_tasks(&file).unwrap();
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn corrupt_json_is_backed_up_and_not_overwritten() {
        let dir = unique_temp_dir("corrupt");
        fs::create_dir_all(&dir).unwrap();
        let original = b"{bad json\xff";
        fs::write(dir.join("todos.json"), original).unwrap();
        fs::write(dir.join("settings.json"), "not json at all").unwrap();

        let (_, loaded) = Storage::open(dir.clone());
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
        let backup = entries.iter().find(|n| n.starts_with("todos.corrupt-")).unwrap();
        assert_eq!(fs::read(dir.join(backup)).unwrap(), original);

        fs::remove_dir_all(&dir).unwrap();
    }
}
