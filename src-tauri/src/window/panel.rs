//! 主面板贴边最小化：缩成大标签头并保留恢复位置。

use std::sync::atomic::Ordering;

use labeltodo_core::model::{Position, Size};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize};

use super::labels::{nearest_edge, work_area_for_rect};
use super::{animate_window_rect, AppState};
use crate::logging;

const TAB_WIDTH: u32 = 96;
const TAB_HEIGHT: u32 = 40;

fn clamp(value: i32, min: i32, max: i32) -> i32 {
    if max < min {
        min
    } else {
        value.clamp(min, max)
    }
}

pub fn collapse_main(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    if state.panel_collapsed.load(Ordering::SeqCst) {
        return Ok(());
    }
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "主窗口不存在".to_string())?;
    let pos = window
        .outer_position()
        .map_err(|e| format!("读取主窗口位置失败：{e}"))?;
    let size = window
        .inner_size()
        .map_err(|e| format!("读取主窗口尺寸失败：{e}"))?;
    let area = work_area_for_rect(app, pos.x, pos.y, size.width, size.height);
    let (edge, _) = nearest_edge(&area, pos.x, pos.y, size.width as i32, size.height as i32);
    let max_x = area.right() - TAB_WIDTH as i32;
    let max_y = area.bottom() - TAB_HEIGHT as i32;
    let anchor_x = pos.x + size.width as i32 / 2;
    let anchor_y = pos.y + size.height as i32 / 2;
    let tab = match edge {
        labeltodo_core::model::DockEdge::Left => Position {
            x: area.x,
            y: clamp(anchor_y - TAB_HEIGHT as i32 / 2, area.y, max_y),
        },
        labeltodo_core::model::DockEdge::Right => Position {
            x: max_x,
            y: clamp(anchor_y - TAB_HEIGHT as i32 / 2, area.y, max_y),
        },
        labeltodo_core::model::DockEdge::Top => Position {
            x: clamp(anchor_x - TAB_WIDTH as i32 / 2, area.x, max_x),
            y: area.y,
        },
        labeltodo_core::model::DockEdge::Bottom => Position {
            x: clamp(anchor_x - TAB_WIDTH as i32 / 2, area.x, max_x),
            y: max_y,
        },
    };
    if let Ok(mut restore) = state.panel_restore.lock() {
        *restore = Some((
            Position {
                x: pos.x,
                y: pos.y,
            },
            Size {
                width: size.width,
                height: size.height,
            },
        ));
    }
    state.panel_collapsed.store(true, Ordering::SeqCst);
    state.suppress_main_geometry(350);
    animate_window_rect(
        app,
        "main",
        (pos.x, pos.y, size.width, size.height),
        (tab.x, tab.y, TAB_WIDTH, TAB_HEIGHT),
        170,
    );
    let _ = app.emit_to("main", "main-panel-collapsed", true);
    logging::info("panel", "主面板已最小化为贴边标签");
    Ok(())
}

pub fn expand_main(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    if !state.panel_collapsed.load(Ordering::SeqCst) {
        return Ok(());
    }
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "主窗口不存在".to_string())?;
    let restore = state
        .panel_restore
        .lock()
        .ok()
        .and_then(|guard| *guard);
    let current = window
        .outer_position()
        .ok()
        .zip(window.inner_size().ok())
        .map(|(pos, size)| (pos.x, pos.y, size.width, size.height));
    if let Some((pos, size)) = restore {
        let area = work_area_for_rect(app, pos.x, pos.y, size.width, size.height);
        let x = clamp(pos.x, area.x, area.right() - size.width as i32);
        let y = clamp(pos.y, area.y, area.bottom() - size.height as i32);
        state.panel_collapsed.store(false, Ordering::SeqCst);
        state.suppress_main_geometry(350);
        if let Some(from) = current {
            animate_window_rect(app, "main", from, (x, y, size.width, size.height), 170);
        } else {
            let _ = window.set_size(PhysicalSize::new(size.width, size.height));
            let _ = window.set_position(PhysicalPosition::new(x, y));
        }
    } else {
        state.panel_collapsed.store(false, Ordering::SeqCst);
    }
    let _ = window.show();
    let _ = window.set_focus();
    let _ = app.emit_to("main", "main-panel-collapsed", false);
    logging::info("panel", "主面板已恢复");
    Ok(())
}

pub fn expand_if_collapsed(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.panel_collapsed.load(Ordering::SeqCst) {
        if let Err(err) = expand_main(app) {
            logging::error("panel", format!("恢复主面板失败：{err}"));
        }
    }
}
