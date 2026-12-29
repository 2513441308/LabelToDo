//! `user-data/` 目录路径解析。

use std::path::PathBuf;

/// 解析本地数据目录。
///
/// 优先级：
/// 1. 环境变量 `LABELTODO_DATA_DIR`（便于隔离测试）；
/// 2. 调试构建（exe 位于 `target/` 下）→ 仓库根目录 `user-data/`；
/// 3. 发布构建 → `current_exe()` 所在目录下的 `user-data/`。
pub fn resolve_data_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("LABELTODO_DATA_DIR") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }

    if cfg!(debug_assertions) {
        // src-tauri 的 CARGO_MANIFEST_DIR 的父目录即仓库根目录
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        if let Some(root) = manifest_dir.parent() {
            return root.join("user-data");
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            return parent.join("user-data");
        }
    }

    PathBuf::from("user-data")
}
