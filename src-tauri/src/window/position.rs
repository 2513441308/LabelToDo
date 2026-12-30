//! 窗口位置/尺寸恢复、多屏可见性校验与防抖保存。

use std::time::{Duration, Instant};

use labeltodo_core::model::{Position, Settings, Size};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize};

use crate::logging;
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
        logging::error("window", format!("恢复置顶状态失败：{e}"));
    }

    let width = size.width.max(240);
    let height = size.height.max(240);
    if let Err(e) = window.set_size(PhysicalSize::new(width, height)) {
        logging::error("window", format!("恢复窗口尺寸失败：{e}"));
    }

    if position_set && is_rect_visible_on_any_monitor(app, position, width, height) {
        if let Err(e) = window.set_position(PhysicalPosition::new(position.x, position.y)) {
            logging::error("window", format!("恢复窗口位置失败：{e}"));
        }
    } else if let Err(e) = window.center() {
        logging::error("window", format!("窗口居中失败：{e}"));
    }
}

/// 校验目标窗口矩形是否与任一显示器有足够可见交集（至少 80×32 逻辑抓取区）。
fn is_rect_visible_on_any_monitor(app: &AppHandle, pos: Position, width: u32, height: u32) -> bool {
    let monitors = match app.available_monitors() {
        Ok(m) => m,
        Err(e) => {
            logging::error("window", format!("读取显示器信息失败：{e}"));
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

/// 移动/缩放共享一个防抖任务；只在持有设置锁时写入最新状态。
pub fn schedule_geometry_save(app: AppHandle, position: Position, size: Size) {
    let state = app.state::<AppState>();
    {
        let Ok(mut data) = state.inner.lock() else {
            return;
        };
        if state.is_exiting() {
            return;
        }
        data.settings.position = position;
        data.settings.size = size;
        data.settings.position_set = true;
        if data.geometry_deadline.replace(Instant::now() + Duration::from_millis(500)).is_some() {
            return;
        }
    }

    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        loop {
            let delay = {
                let Ok(mut data) = state.inner.lock() else {
                    return;
                };
                let Some(deadline) = data.geometry_deadline else {
                    return;
                };
                let delay = deadline.saturating_duration_since(Instant::now());
                if delay.is_zero() {
                    data.geometry_deadline = None;
                    if !state.is_exiting() {
                        let _ = save_settings(&app, &state, &data.settings);
                    }
                    return;
                }
                delay
            };
            std::thread::sleep(delay);
        }
    });
}

/// 退出前保存当前窗口位置和尺寸，取消尚未触发的防抖写入。
pub fn flush_geometry(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) else {
        return;
    };
    let state = app.state::<AppState>();
    if let Ok(mut data) = state.inner.lock() {
        data.geometry_deadline = None;
        data.settings.position = Position { x: pos.x, y: pos.y };
        data.settings.size = Size { width: size.width, height: size.height };
        data.settings.position_set = true;
        let _ = save_settings(app, &state, &data.settings);
    };
}

pub(crate) fn save_settings(_app: &AppHandle, state: &AppState, settings: &Settings) -> Result<(), String> {
    state.storage.save_settings(settings).map_err(|e| {
        let message = format!("保存设置失败：{e}");
        logging::error("settings", &message);
        message
    })
}
