//! 窗口行为汇总模块：穿透、置顶、托盘、快捷键、位置恢复。

pub mod drag_preview;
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
use tauri::{AppHandle, Manager, WebviewWindow, Wry};
#[cfg(not(windows))]
use tauri::{PhysicalPosition, PhysicalSize};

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
    /// 标签窗口标签 -> 任务 ID 映射（复用槽位与动态窗口都通过此表识别）。
    pub label_assignments: Mutex<HashMap<String, String>>,
    /// 唯一尚未分配的标签窗口，拖动中或短暂闲置。
    label_preview: Mutex<Option<drag_preview::Slot>>,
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
            label_assignments: Mutex::new(HashMap::new()),
            label_preview: Mutex::new(None),
        }
    }

    pub fn is_exiting(&self) -> bool {
        self.exiting.load(Ordering::SeqCst)
    }
}

type WindowRect = (i32, i32, u32, u32);

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn SetWindowPos(
        hwnd: *mut std::ffi::c_void,
        after: *mut std::ffi::c_void,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> i32;
    fn GetFocus() -> *mut std::ffi::c_void;
    fn GetForegroundWindow() -> *mut std::ffi::c_void;
    fn SetFocus(hwnd: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    fn SetForegroundWindow(hwnd: *mut std::ffi::c_void) -> i32;
    fn GetAsyncKeyState(key: i32) -> i16;
    fn GetSystemMetrics(index: i32) -> i32;
}

fn primary_button_down() -> bool {
    #[cfg(windows)]
    {
        const SM_SWAPBUTTON: i32 = 23;
        const VK_LBUTTON: i32 = 1;
        const VK_RBUTTON: i32 = 2;
        // 查询主按键；GetAsyncKeyState 返回负数表示此刻仍按住。
        unsafe {
            GetAsyncKeyState(if GetSystemMetrics(SM_SWAPBUTTON) == 0 {
                VK_LBUTTON
            } else {
                VK_RBUTTON
            }) < 0
        }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn set_window_rect(window: &WebviewWindow, (x, y, width, height): WindowRect) {
    #[cfg(windows)]
    if let Ok(hwnd) = window.hwnd() {
        const SWP_NOZORDER: u32 = 0x0004;
        const SWP_NOACTIVATE: u32 = 0x0010;
        const SWP_NOSENDCHANGING: u32 = 0x0400;
        // 同一原生调用提交位置和尺寸，避免右/下贴边出现两个中间状态。
        unsafe {
            SetWindowPos(
                hwnd.0,
                std::ptr::null_mut(),
                x,
                y,
                width as i32,
                height as i32,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOSENDCHANGING,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = window.set_size(PhysicalSize::new(width, height));
        let _ = window.set_position(PhysicalPosition::new(x, y));
    }
}

fn animate_window_rect(
    app: &AppHandle,
    window: &WebviewWindow,
    task_id: &str,
    from: WindowRect,
    to: WindowRect,
    duration_ms: u64,
) {
    let state = app.state::<AppState>();
    let animation = Instant::now();
    {
        let Ok(mut moves) = state.label_moves.lock() else { return };
        moves.entry(task_id.to_string()).or_default().animation = (from != to).then_some(animation);
    }
    if from == to {
        return;
    }
    let app = app.clone();
    let window = window.clone();
    let task_id: std::sync::Arc<str> = task_id.into();
    std::thread::spawn(move || {
        let interval = Duration::from_millis(12);
        let mut start = None;
        let duration = Duration::from_millis(duration_ms);
        let lerp = |a: f64, b: f64, t: f64| (a + (b - a) * t).round();
        let mut previous = from;
        let (done, frame_done) = std::sync::mpsc::sync_channel(1);
        loop {
            std::thread::sleep(interval);
            let elapsed = start.map_or(interval, |start: Instant| start.elapsed());
            let progress = (elapsed.as_secs_f64() / duration.as_secs_f64()).min(1.0);
            let t = progress * progress * (3.0 - 2.0 * progress);
            let rect = (
                lerp(from.0 as f64, to.0 as f64, t) as i32,
                lerp(from.1 as f64, to.1 as f64, t) as i32,
                lerp(from.2 as f64, to.2 as f64, t) as u32,
                lerp(from.3 as f64, to.3 as f64, t) as u32,
            );
            if rect != previous {
                let (app, window, task_id, done) =
                    (app.clone(), window.clone(), task_id.clone(), done.clone());
                if window
                    .clone()
                    .run_on_main_thread(move || {
                        let state = app.state::<AppState>();
                        let assigned = state.label_assignments.lock().is_ok_and(|map| {
                            map.get(window.label())
                                .is_some_and(|id| id == task_id.as_ref())
                        });
                        let current = assigned
                            && state.label_moves.lock().is_ok_and(|moves| {
                                moves
                                    .get(task_id.as_ref())
                                    .is_some_and(|tracker| tracker.animation == Some(animation))
                            });
                        if current {
                            set_window_rect(&window, rect);
                        }
                        let _ = done.send(current);
                    })
                    .is_err()
                    || frame_done.recv() != Ok(true)
                {
                    break;
                }
                previous = rect;
            }
            start.get_or_insert_with(|| Instant::now() - interval);
            if progress >= 1.0 {
                break;
            }
        }
        let state = app.state::<AppState>();
        if let Ok(mut moves) = state.label_moves.lock() {
            if let Some(tracker) = moves.get_mut(task_id.as_ref()).filter(|tracker| tracker.animation == Some(animation)) {
                tracker.animation = None;
                tracker.suppress_until = Some(Instant::now() + Duration::from_millis(40));
            }
        };
    });
}

/// 应用启动时恢复窗口位置尺寸与置顶状态（穿透强制为 false）。
pub fn restore_on_startup(app: &tauri::AppHandle) {
    position::restore_position(app);
}
