//! 窗口行为汇总模块：穿透、置顶、托盘、快捷键、位置恢复。

pub mod labels;
pub mod passthrough;
pub mod position;
pub mod shortcuts;
pub mod tray;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use labeltodo_core::model::{Settings, Task};
use tauri::menu::{CheckMenuItem, MenuItem};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, Wry};

use crate::storage::{LoadedData, Storage};

/// 托盘菜单项句柄，用于动态更新文案与勾选状态。
#[derive(Clone)]
pub struct TrayControls {
    pub passthrough_item: MenuItem<Wry>,
    pub always_on_top_item: CheckMenuItem<Wry>,
}

/// 应用全局状态：持久化数据缓存、运行时穿透标记与退出标记。
pub struct AppState {
    pub storage: Storage,
    pub tasks: Mutex<Vec<Task>>,
    pub inner: Mutex<AppData>,
    pub tray: Mutex<Option<TrayControls>>,
    /// 正在退出时为 true，避免 CloseRequested 阻止退出。
    pub exiting: AtomicBool,
    /// 任务标签窗口拖动防抖状态。
    pub label_moves: Mutex<HashMap<String, labels::LabelMoveTracker>>,
    /// 新拖出标签窗口的入场动画起点（物理像素矩形）。
    pub label_entrances: Mutex<HashMap<String, (i32, i32, u32, u32)>>,
}

pub struct AppData {
    pub settings: Settings,
    pub geometry_deadline: Option<Instant>,
    pub passthrough: bool,
}

impl AppState {
    pub fn new(storage: Storage, loaded: LoadedData) -> Self {
        Self {
            storage,
            tasks: Mutex::new(loaded.tasks),
            inner: Mutex::new(AppData {
                settings: loaded.settings,
                geometry_deadline: None,
                passthrough: false,
            }),
            tray: Mutex::new(None),
            exiting: AtomicBool::new(false),
            label_moves: Mutex::new(HashMap::new()),
            label_entrances: Mutex::new(HashMap::new()),
        }
    }

    pub fn is_exiting(&self) -> bool {
        self.exiting.load(Ordering::SeqCst)
    }
}

/// 以约 12ms 一帧的缓出插值平滑移动/缩放窗口。
pub fn animate_window_rect(
    app: &AppHandle,
    label: &str,
    from: (i32, i32, u32, u32),
    to: (i32, i32, u32, u32),
    duration_ms: u64,
) {
    if from == to {
        return;
    }
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    std::thread::spawn(move || {
        let frames = (duration_ms / 12).max(1);
        let lerp_i = |a: i32, b: i32, t: f64| -> i32 {
            (a as f64 + (b - a) as f64 * t).round() as i32
        };
        for frame in 1..=frames {
            let t = frame as f64 / frames as f64;
            let eased = 1.0 - (1.0 - t).powi(3);
            let x = lerp_i(from.0, to.0, eased);
            let y = lerp_i(from.1, to.1, eased);
            let width = lerp_i(from.2 as i32, to.2 as i32, eased).max(1) as u32;
            let height = lerp_i(from.3 as i32, to.3 as i32, eased).max(1) as u32;
            let _ = window.set_size(PhysicalSize::new(width, height));
            let _ = window.set_position(PhysicalPosition::new(x, y));
            if frame < frames {
                std::thread::sleep(Duration::from_millis(12));
            }
        }
        let _ = window.set_size(PhysicalSize::new(to.2, to.3));
        let _ = window.set_position(PhysicalPosition::new(to.0, to.1));
    });
}

/// 应用启动时恢复窗口位置尺寸与置顶状态（穿透强制为 false）。
pub fn restore_on_startup(app: &tauri::AppHandle) {
    position::restore_position(app);
}

