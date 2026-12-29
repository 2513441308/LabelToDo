//! 窗口行为汇总模块：穿透、置顶、托盘、快捷键、位置恢复。

pub mod passthrough;
pub mod position;
pub mod shortcuts;
pub mod tray;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use labeltodo_core::model::{Settings, Task};
use tauri::menu::{CheckMenuItem, MenuItem};
use tauri::Wry;

use crate::storage::Storage;

/// 托盘菜单项句柄，用于动态更新文案与勾选状态。
#[derive(Clone)]
pub struct TrayControls {
    pub passthrough_item: MenuItem<Wry>,
    pub always_on_top_item: CheckMenuItem<Wry>,
}

/// 应用全局状态：持久化数据缓存、运行时穿透标记与退出标记。
pub struct AppState {
    pub storage: Storage,
    pub inner: Mutex<AppData>,
    pub tray: Mutex<Option<TrayControls>>,
    /// 正在退出时为 true，避免 CloseRequested 阻止退出。
    pub exiting: AtomicBool,
    /// 窗口几何变化防抖序列号。
    pub geometry_generation: Mutex<u64>,
}

pub struct AppData {
    pub tasks: Vec<Task>,
    pub settings: Settings,
    pub passthrough: bool,
    pub startup_notice: Option<String>,
}

impl AppState {
    pub fn new(storage: Storage) -> Self {
        let loaded = storage.load_all();
        let notice = if loaded.notices.is_empty() {
            None
        } else {
            Some(loaded.notices.join("；"))
        };
        Self {
            storage,
            inner: Mutex::new(AppData {
                tasks: loaded.tasks,
                settings: loaded.settings,
                passthrough: false,
                startup_notice: notice,
            }),
            tray: Mutex::new(None),
            exiting: AtomicBool::new(false),
            geometry_generation: Mutex::new(0),
        }
    }

    pub fn is_exiting(&self) -> bool {
        self.exiting.load(Ordering::SeqCst)
    }
}

/// 应用启动时恢复窗口位置尺寸与置顶状态（穿透强制为 false）。
pub fn restore_on_startup(app: &tauri::AppHandle) {
    position::restore_position(app);
}

