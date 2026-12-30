//! 文件日志：写入 `user-data/logs/labeltodo-YYYY-MM-DD.log`，按天保留最近 7 份。

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

const KEEP_DAYS: usize = 7;

static LOG_DIR: OnceLock<PathBuf> = OnceLock::new();

/// 初始化日志目录（应在加载存储数据前调用）。
pub fn init(dir: PathBuf) {
    let _ = fs::create_dir_all(&dir);
    let _ = LOG_DIR.set(dir);
    prune_old_logs();
    info("app", "日志系统已启动");
}

pub fn directory() -> Option<&'static Path> {
    LOG_DIR.get().map(PathBuf::as_path)
}

fn day_and_date(secs: u64) -> (i64, String) {
    let days = (secs / 86_400) as i64;
    let (year, month, day) = civil_from_days(days);
    (days, format!("{year:04}-{month:02}-{day:02}"))
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

fn timestamp_utc() -> (i64, String) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (days, date) = day_and_date(secs);
    let rem = secs % 86_400;
    (
        days,
        format!(
            "{date}T{:02}:{:02}:{:02}Z",
            rem / 3600,
            (rem % 3600) / 60,
            rem % 60
        ),
    )
}

fn log_path_for_today() -> Option<PathBuf> {
    let (_, date) = day_and_date(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    );
    directory().map(|dir| dir.join(format!("labeltodo-{date}.log")))
}

pub fn write(level: &str, module: &str, message: &str) {
    let Some(path) = log_path_for_today() else {
        return;
    };
    let (_, stamp) = timestamp_utc();
    let clean = message.replace('\r', "").replace('\n', "\\n");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "[{stamp}] [{level}] [{module}] {clean}");
    }
}

pub fn info(module: &str, message: impl AsRef<str>) {
    write("INFO", module, message.as_ref());
}

pub fn warn(module: &str, message: impl AsRef<str>) {
    write("WARN", module, message.as_ref());
}

pub fn error(module: &str, message: impl AsRef<str>) {
    write("ERROR", module, message.as_ref());
}

fn log_files() -> Vec<PathBuf> {
    let Some(dir) = directory() else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("labeltodo-") && name.ends_with(".log"))
        })
        .collect();
    files.sort();
    files
}

fn prune_old_logs() {
    let files = log_files();
    if files.len() > KEEP_DAYS {
        for path in &files[..files.len() - KEEP_DAYS] {
            let _ = fs::remove_file(path);
        }
    }
}

/// 读取当前保留的全部日志内容（按日期升序拼接），供“日志另存为”使用。
pub fn export_content() -> String {
    let mut out = String::new();
    for path in log_files() {
        if let Ok(content) = fs::read_to_string(&path) {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(&content);
        }
    }
    out
}

