//! `labeltodo-core`：LabelToDo 纯 Rust 核心 crate。
//!
//! 职责边界：领域数据模型、校验与纯业务规则（不依赖 Tauri/WebView 与文件系统 I/O），
//! 供桌面壳层 `src-tauri` 与后续其他前端/CLI 复用。
//! 当前为工程结构骨架；领域类型与规则在方案草案确认后按 `docs/proposals/mvp-v1.md` S1 实现。

pub mod model {}
