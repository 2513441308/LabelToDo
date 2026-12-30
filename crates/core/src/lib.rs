//! `labeltodo-core`：LabelToDo 纯 Rust 核心 crate。
//!
//! 职责边界：领域数据模型、校验与纯业务规则（不依赖 Tauri/WebView 与文件系统 I/O），
//! 供桌面壳层 `src-tauri` 复用。数据格式与接口契约见
//! `docs/proposals/03-待验证/mvp/2026-12-29-MVP开发草案.md`。

pub mod model;
pub mod rules;

pub use model::{
    DockEdge, LoadState, Position, Settings, Shortcuts, Size, Task, TaskLabel, TasksFile,
    DEFAULT_BACKGROUND_COLOR, DEFAULT_LABEL_STYLE, FILE_VERSION, DEFAULT_HEIGHT, DEFAULT_WIDTH,
    MIN_HEIGHT, MIN_WIDTH, TASK_LABEL_COLORS, TASK_LABEL_STYLES,
};
pub use rules::{
    new_task, normalize_task_color, normalize_tasks, reorder_tasks, sanitize_settings,
    validate_tasks,
};
