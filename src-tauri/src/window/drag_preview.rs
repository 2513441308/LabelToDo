//! 单槽位拖动预览：同一窗口跟随、交接；闲置窗口到期释放。

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use labeltodo_core::model::Position;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow};

use super::labels::{self, LabelView, LabelWindowState, WorkArea, LABEL_HEIGHT, LABEL_WIDTH};
use super::{primary_button_down, set_window_rect, AppState};
use crate::logging;

const IDLE_TIMEOUT: Duration = Duration::from_secs(2);
const FRAME_TIMEOUT: Duration = Duration::from_millis(750);
static GENERATION: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct PreviewVisibility<'a> {
    task_id: &'a str,
    visible: bool,
}

pub(super) enum Slot {
    Idle { label: String, since: Instant },
    Active(Preview),
}

pub(super) struct Preview {
    label: String,
    task_id: String,
    generation: u64,
    view: LabelView,
    grab: (i32, i32),
    ready: Arc<AtomicBool>,
}

fn show_preview(window: &WebviewWindow, main: &WebviewWindow) -> tauri::Result<()> {
    #[cfg(windows)]
    {
        use super::{GetFocus, GetForegroundWindow, SetFocus, SetForegroundWindow, SetWindowPos};
        let main = main.hwnd()?.0;
        let preview = window.hwnd()?.0;
        // SAFETY: the closure runs on the window thread. Restore the focused WebView
        // child, not just the top-level card: Tao's SW_SHOW can activate the preview.
        let focused = unsafe { (GetForegroundWindow() == main).then(|| GetFocus()) };
        window.show()?;
        if let Some(focused) = focused {
            unsafe {
                if GetForegroundWindow() == preview {
                    SetForegroundWindow(main);
                    // 主卡片可能也是置顶窗口：恢复键盘焦点后把预览提回其上方，
                    // 不再激活它。否则交接重叠时鼠标会落在主卡片上。
                    const HWND_TOPMOST: *mut std::ffi::c_void = -1isize as *mut _;
                    const SWP_NOSIZE: u32 = 0x0001;
                    const SWP_NOMOVE: u32 = 0x0002;
                    const SWP_NOACTIVATE: u32 = 0x0010;
                    SetWindowPos(
                        preview,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE,
                    );
                }
                if !focused.is_null() && GetForegroundWindow() == main && GetFocus() != focused {
                    SetFocus(focused);
                }
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = main;
        window.show()
    }
}

pub(super) fn park(app: &AppHandle, window: WebviewWindow) {
    let state = app.state::<AppState>();
    let since = Instant::now();
    let label = window.label().to_string();
    let parked = state.label_preview.lock().is_ok_and(|mut slot| {
        if slot.is_some() || state.is_exiting() {
            return false;
        }
        *slot = Some(Slot::Idle {
            label: label.clone(),
            since,
        });
        true
    });
    if !parked {
        destroy(&window, "slot_in_use");
        return;
    }
    logging::label_event("INFO", "slot_parked", &label, None, "idle");
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(IDLE_TIMEOUT);
        let expired = app.state::<AppState>().label_preview.lock().is_ok_and(|mut slot| {
            if matches!(&*slot, Some(Slot::Idle { label: idle, since: parked }) if idle == &label && *parked == since) {
                slot.take();
                true
            } else {
                false
            }
        });
        if expired {
            destroy(&window, "idle_timeout");
        }
    });
}

fn destroy(window: &WebviewWindow, reason: &'static str) {
    let (level, event) = if window.destroy().is_ok() {
        ("INFO", "slot_destroyed")
    } else {
        ("ERROR", "slot_destroy_failed")
    };
    logging::label_event(level, event, window.label(), None, reason);
}

pub fn show(app: &AppHandle, task_id: &str, grab_x: f64, grab_y: f64) -> Result<(), String> {
    let state = app.state::<AppState>();
    let view = labels::label_view(&state, task_id).ok_or("待办不存在")?;
    let main = app.get_webview_window("main").ok_or("主卡片不存在")?;
    let pos = main.inner_position().map_err(|err| err.to_string())?;
    let size = main.inner_size().map_err(|err| err.to_string())?;
    let card = WorkArea {
        x: pos.x,
        y: pos.y,
        width: size.width,
        height: size.height,
    };
    let grab = (
        (grab_x.clamp(0.0, 1.0) * LABEL_WIDTH as f64).round() as i32,
        (grab_y.clamp(0.0, 1.0) * LABEL_HEIGHT as f64).round() as i32,
    );
    let (idle, generation) = {
        let mut slot = state.label_preview.lock().map_err(|_| "准备拖拽预览失败")?;
        if matches!(&*slot, Some(Slot::Active(_))) {
            return Err("上次拖拽预览尚未清理".into());
        }
        (slot.take(), GENERATION.fetch_add(1, Ordering::AcqRel) + 1)
    };
    logging::label_event(
        "INFO",
        "preview_requested",
        "main",
        Some(generation),
        "start",
    );
    let reused = match idle {
        Some(Slot::Idle { label, .. }) => app.get_webview_window(&label),
        _ => None,
    };
    let (window, source) = match reused {
        Some(window) => (window, "reused"),
        None => {
            let label = labels::allocate_label_window_label();
            match labels::build_window(app, &label, true) {
                Ok(window) => (window, "created"),
                Err(err) => {
                    logging::label_event(
                        "ERROR",
                        "preview_create_failed",
                        &label,
                        Some(generation),
                        "build",
                    );
                    return Err(err);
                }
            }
        }
    };
    let ready = Arc::new(AtomicBool::new(false));
    let previous = {
        let mut slot = state.label_preview.lock().map_err(|_| "准备拖拽预览失败")?;
        if GENERATION.load(Ordering::Acquire) != generation {
            drop(slot);
            logging::label_event(
                "INFO",
                "preview_cleared",
                window.label(),
                Some(generation),
                "cancelled_during_creation",
            );
            destroy(&window, "cancelled_during_creation");
            return Ok(());
        }
        slot.replace(Slot::Active(Preview {
            label: window.label().to_string(),
            task_id: task_id.to_string(),
            generation,
            view: view.clone(),
            grab,
            ready: ready.clone(),
        }))
    };
    if let Some(Slot::Idle { label, .. }) = previous {
        if let Some(idle) = app.get_webview_window(&label) {
            destroy(&idle, "slot_replaced");
        }
    }
    logging::label_event(
        "INFO",
        "preview_prepared",
        window.label(),
        Some(generation),
        source,
    );
    labels::emit_window_state(
        app,
        window.label(),
        LabelWindowState {
            task_id: None,
            view: Some(view),
            preview_generation: Some(generation),
        },
    );
    let app = app.clone();
    let task_id: Arc<str> = task_id.into();
    std::thread::spawn(move || {
        let mut area = None;
        let mut last = None;
        let mut shown = false;
        let mut ever_shown = false;
        while GENERATION.load(Ordering::Acquire) == generation && primary_button_down() {
            let next = app.cursor_position().ok().and_then(|cursor| {
                let (x, y) = (cursor.x.round() as i32, cursor.y.round() as i32);
                if card.contains(x, y) || !ready.load(Ordering::Acquire) {
                    return None;
                }
                let area = area.get_or_insert_with(|| labels::work_area_for_rect(&app, x, y, 1, 1));
                if !area.contains(x, y) {
                    *area = labels::work_area_for_rect(&app, x, y, 1, 1);
                }
                Some(labels::place_drop_position(area, x, y, grab))
            });
            if next != last || next.is_some() != shown {
                let (done, finished) = mpsc::sync_channel(1);
                let (app_for_frame, window_for_frame, task_id, main) =
                    (app.clone(), window.clone(), task_id.clone(), main.clone());
                let queued_at = Instant::now();
                // 不在 UI 线程堆积过期帧；一次只有一帧待处理。
                if app
                    .run_on_main_thread(move || {
                        if GENERATION.load(Ordering::Acquire) != generation
                            || !primary_button_down()
                            || queued_at.elapsed() >= FRAME_TIMEOUT
                        {
                            return;
                        }
                        let mut visible = shown;
                        if let Some(Position { x, y }) = next {
                            if shown {
                                let _ = window_for_frame.set_position(PhysicalPosition::new(x, y));
                            } else if app_for_frame
                                .cursor_position()
                                .is_ok_and(|point| !card.contains(point.x as i32, point.y as i32))
                            {
                                set_window_rect(
                                    &window_for_frame,
                                    (x, y, LABEL_WIDTH, LABEL_HEIGHT),
                                );
                                visible = show_preview(&window_for_frame, &main).is_ok();
                            }
                        } else if shown {
                            visible = window_for_frame.hide().is_err();
                        }
                        if visible != shown {
                            let _ = app_for_frame.emit_to(
                                "main",
                                "drag-preview-visibility",
                                PreviewVisibility {
                                    task_id: &task_id,
                                    visible,
                                },
                            );
                        }
                        let _ = done.send(visible);
                    })
                    .is_err()
                {
                    logging::label_event(
                        "WARN",
                        "preview_frame_failed",
                        window.label(),
                        Some(generation),
                        "dispatch",
                    );
                    break;
                }
                match finished.recv_timeout(FRAME_TIMEOUT) {
                    Ok(visible) => shown = visible,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        logging::label_event(
                            "WARN",
                            "preview_frame_failed",
                            window.label(),
                            Some(generation),
                            "ui_timeout",
                        );
                        break;
                    }
                }
                if shown && !ever_shown {
                    logging::label_event(
                        "INFO",
                        "preview_visible",
                        window.label(),
                        Some(generation),
                        "first_show",
                    );
                    ever_shown = true;
                }
                last = next;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    Ok(())
}

pub fn mark_ready(state: &AppState, window_label: &str, generation: u64) {
    let first = state.label_preview.lock().is_ok_and(|slot| {
        matches!(&*slot, Some(Slot::Active(preview)) if preview.label == window_label
            && preview.generation == generation && !preview.ready.swap(true, Ordering::AcqRel))
    });
    if first {
        logging::label_event(
            "INFO",
            "preview_ready",
            window_label,
            Some(generation),
            "rendered",
        );
    }
}

pub fn hide(app: &AppHandle, reason: &'static str) {
    let state = app.state::<AppState>();
    let preview = state.label_preview.lock().ok().and_then(|mut slot| {
        GENERATION.fetch_add(1, Ordering::AcqRel);
        if matches!(&*slot, Some(Slot::Active(_))) {
            slot.take()
        } else {
            None
        }
    });
    if let Some(Slot::Active(preview)) = preview {
        logging::label_event(
            "INFO",
            "preview_cleared",
            &preview.label,
            Some(preview.generation),
            reason,
        );
        let app_for_frame = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some(window) = app_for_frame.get_webview_window(&preview.label) {
                let _ = window.hide();
                let _ = app_for_frame.emit_to(
                    "main",
                    "drag-preview-visibility",
                    PreviewVisibility {
                        task_id: &preview.task_id,
                        visible: false,
                    },
                );
                labels::emit_window_state(
                    &app_for_frame,
                    &preview.label,
                    LabelWindowState::default(),
                );
                park(&app_for_frame, window);
            }
        });
    }
}

pub(super) fn take_preview(state: &AppState, task_id: &str) -> Option<(String, u64)> {
    let mut slot = state.label_preview.lock().ok()?;
    if !matches!(&*slot, Some(Slot::Active(preview)) if preview.task_id == task_id) {
        return None;
    }
    GENERATION.fetch_add(1, Ordering::AcqRel);
    match slot.take()? {
        Slot::Active(preview) => Some((preview.label, preview.generation)),
        Slot::Idle { .. } => unreachable!(),
    }
}

pub(super) fn grab_for_task(state: &AppState, task_id: &str) -> Option<(i32, i32)> {
    match &*state.label_preview.lock().ok()? {
        Some(Slot::Active(preview)) if preview.task_id == task_id => Some(preview.grab),
        _ => None,
    }
}

pub fn preview_state(state: &AppState, window_label: &str) -> LabelWindowState {
    if let Ok(slot) = state.label_preview.lock() {
        if let Some(Slot::Active(preview)) = &*slot {
            if preview.label == window_label {
                return LabelWindowState {
                    task_id: None,
                    view: Some(preview.view.clone()),
                    preview_generation: Some(preview.generation),
                };
            }
        }
    }
    LabelWindowState::default()
}
