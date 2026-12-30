//! 原子 JSON 写入：写 `.tmp` → flush → 原子替换目标文件。

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use crate::logging;

pub fn atomic_write_bytes(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "保存路径无效（无父目录）".to_string())?;
    fs::create_dir_all(parent).map_err(|e| {
        logging::error("storage", format!("创建数据目录 {} 失败：{e}", parent.display()));
        format!("无法创建 user-data 目录：{e}")
    })?;

    let tmp_path = path.with_extension("json.tmp");
    let write_result = (|| -> std::io::Result<()> {
        let mut file = File::create(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        // Windows 下 Rust std::fs::rename 使用 MOVEFILE_REPLACE_EXISTING 原子替换已存在文件。
        fs::rename(&tmp_path, path)?;
        Ok(())
    })();

    if let Err(e) = write_result {
        let _ = fs::remove_file(&tmp_path);
        logging::error("storage", format!("原子写入 {} 失败：{e}", path.display()));
        return Err(format!("写入文件失败（{e}），请确认 user-data 目录可写"));
    }
    Ok(())
}
