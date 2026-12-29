//! 窗口位置/尺寸恢复、多屏可见性校验与防抖保存。

use std::sync::atomic::Ordering;
use std::time::Duration;

use labeltodo_core::model::{Position, Size};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize};

use super::AppState;

/// 启动时恢复窗口尺寸与位置：上次位置在所有显示器均不可见时回主屏居中。
pub fn restore_position(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let state = app.state::<AppState>();

    let (always_on_top, size, position, position_set) = {
        let Ok(guard) = state.inner.lock() else {
            return;
        };
        (
            guard.settings.always_on_top,
            guard.settings.size,
            guard.settings.position,
            guard.settings.position_set,
        )
    };

    if let Err(e) = window.set_always_on_top(always_on_top) {
        eprintln!("restore always_on_top failed: {e}");
    }

    let width = size.width.max(240);
    let height = size.height.max(240);
    if let Err(e) = window.set_size(PhysicalSize::new(width, height)) {
        eprintln!("restore size failed: {e}");
    }

    if position_set && is_rect_visible_on_any_monitor(app, position, width, height) {
        if let Err(e) = window.set_position(PhysicalPosition::new(position.x, position.y)) {
            eprintln!("restore position failed: {e}");
        }
    } else if let Err(e) = window.center() {
        eprintln!("center window failed: {e}");
    }
}

/// 校验目标窗口矩形是否与任一显示器有足够可见交集（至少 80×32 逻辑抓取区）。
fn is_rect_visible_on_any_monitor(app: &AppHandle, pos: Position, width: u32, height: u32) -> bool {
    let monitors = match app.available_monitors() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("available_monitors failed: {e}");
            return false;
        }
    };
    if monitors.is_empty() {
        return false;
    }
    let x1 = pos.x as i64;
    let y1 = pos.y as i64;
    let x2 = x1 + width as i64;
    let y2 = y1 + height as i64;

    for m in monitors {
        let mp = m.position();
        let ms = m.size();
        let mx1 = mp.x as i64;
        let my1 = mp.y as i64;
        let mx2 = mx1 + ms.width as i64;
        let my2 = my1 + ms.height as i64;

        let ix1 = x1.max(mx1);
        let iy1 = y1.max(my1);
        let ix2 = x2.min(mx2);
        let iy2 = y2.min(my2);
        let iw = ix2 - ix1;
        let ih = iy2 - iy1;
        if iw >= 80 && ih >= 32 {
            return true;
        }
    }
    false
}

/// 窗口移动/缩放防抖保存：每次事件递增代数，500ms 后仅最后的代数写盘。
pub fn schedule_geometry_save(app: AppHandle, position: Position, size: Size) {
    let state = app.state::<AppState>();
    let generation = {
        let Ok(mut g) = state.geometry_generation.lock() else {
            return;
        };
        *g += 1;
        *g
    };

    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        let state = app.state::<AppState>();
        let latest = state.geometry_generation.lock().map(|g| *g).unwrap_or(0);
        if latest != generation {
            return;
        }
        if state.exiting.load(Ordering::SeqCst) {
            return;
        }
        let snapshot = {
            let Ok(mut guard) = state.inner.lock() else {
                return;
            };
            guard.settings.position = position;
            guard.settings.size = size;
            guard.settings.position_set = true;
            guard.settings.clone()
        };
        if let Err(e) = state.storage.save_settings(&snapshot) {
            eprintln!("save geometry failed: {e}");
        }
    });
}

/// 立即把当前运行时的位置尺寸写入设置（退出/隐藏前使用）。
pub fn flush_geometry(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let state = app.state::<AppState>();
    let Ok(scale) = window.scale_factor() else {
        return;
    };
    let (pos, size) = match (window.outer_position(), window.inner_size()) {
        (Ok(p), Ok(s)) => (p, s),
        _ => return,
    };
    let _ = scale;
    let snapshot = {
        let Ok(mut guard) = state.inner.lock() else {
            return;
        };
        guard.settings.position = Position { x: pos.x, y: pos.y };
        guard.settings.size = Size {
            width: size.width,
            height: size.height,
        };
        guard.settings.position_set = true;
        guard.settings.clone()
    };
    if let Err(e) = state.storage.save_settings(&snapshot) {
        eprintln!("flush geometry failed: {e}");
    }
}
