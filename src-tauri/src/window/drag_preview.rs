//! 预览在接近卡片边缘时准备，拖动期间复用同一个窗口，松手后可直接接成正式标签。

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use labeltodo_core::model::Position;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition};

use super::labels::{self, LabelView, WorkArea, LABEL_HEIGHT, LABEL_WIDTH};
use super::{primary_button_down, set_window_rect, AppState};

static GENERATION: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct PreviewVisibility<'a> {
    task_id: &'a str,
    visible: bool,
}

pub struct PreviewState {
    task_id: String,
    view: LabelView,
    grab: (i32, i32),
    ready: Arc<AtomicBool>,
}

pub fn create_window(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut standby = state.label_standby.lock().map_err(|_| "准备拖拽预览失败")?;
    if standby.is_none() {
        let label = labels::allocate_label_window_label();
        labels::build_window(app, &label, true)?;
        *standby = Some(label);
    }
    Ok(())
}

pub(super) fn warm_standby(app: &AppHandle, state: &AppState) {
    if state.label_standby.try_lock().is_ok_and(|slot| slot.is_none())
        && state.label_moves.lock().is_ok_and(|moves| moves.values().all(|tracker| tracker.animation.is_none()))
        && state.tasks.lock().is_ok_and(|tasks| tasks.iter().any(|task| !task.label.detached))
    {
        let app = app.clone();
        std::thread::spawn(move || {
            if let Err(err) = create_window(&app) {
                crate::logging::error("labels", err);
            }
        });
    }
}

pub fn show(app: &AppHandle, task_id: &str, grab_x: f64, grab_y: f64) -> Result<(), String> {
    let state = app.state::<AppState>();
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let view = labels::label_view(&state, task_id).ok_or_else(|| "待办不存在".to_string())?;
    let main = app
        .get_webview_window("main")
        .ok_or_else(|| "主卡片不存在".to_string())?;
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
    let ready = Arc::new(AtomicBool::new(false));
    create_window(app)?;
    let standby = state.label_standby.lock().map_err(|_| "准备拖拽预览失败")?;
    let target = standby.clone().ok_or_else(|| "预览槽位不存在".to_string())?;
    let window = app.get_webview_window(&target).ok_or_else(|| "预览槽位不存在".to_string())?;
    state
        .label_previews
        .lock()
        .map_err(|_| "准备拖拽预览失败")?
        .insert(
            target.clone(),
            PreviewState {
                task_id: task_id.to_string(),
                view: view.clone(),
                grab,
                ready: ready.clone(),
            },
        );
    drop(standby);
    labels::emit_window_state(app, &target, None, Some(view));

    let handle = app.clone();
    let task_id: Arc<str> = task_id.into();
    std::thread::spawn(move || {
        let mut area = None;
        let mut last = None;
        let visible = Arc::new(AtomicBool::new(false));
        let mut held = false;
        while GENERATION.load(Ordering::SeqCst) == generation {
            let pressed = primary_button_down();
            if held && !pressed {
                break;
            }
            held |= pressed;
            let next = handle.cursor_position().ok().and_then(|cursor| {
                let (x, y) = (cursor.x.round() as i32, cursor.y.round() as i32);
                if card.contains(x, y) || !ready.load(Ordering::Acquire) {
                    return None;
                }
                let area =
                    area.get_or_insert_with(|| labels::work_area_for_rect(&handle, x, y, 1, 1));
                if !area.contains(x, y) {
                    *area = labels::work_area_for_rect(&handle, x, y, 1, 1);
                }
                Some(labels::place_drop_position(area, x, y, grab))
            });
            if next != last || next.is_some() != visible.load(Ordering::Acquire) {
                last = next;
                let window = window.clone();
                let (app, task_id, visible) = (handle.clone(), task_id.clone(), visible.clone());
                let _ = handle.run_on_main_thread(move || {
                    if GENERATION.load(Ordering::SeqCst) != generation {
                        return;
                    }
                    if let Some(Position { x, y }) = next {
                        if !visible.load(Ordering::Acquire) {
                            if app
                                .cursor_position()
                                .is_ok_and(|point| card.contains(point.x as i32, point.y as i32))
                            {
                                return;
                            }
                            set_window_rect(&window, (x, y, LABEL_WIDTH, LABEL_HEIGHT));
                            let _ = app.emit_to(
                                "main",
                                "drag-preview-visibility",
                                PreviewVisibility {
                                    task_id: &task_id,
                                    visible: true,
                                },
                            );
                            let _ = window.show();
                            visible.store(true, Ordering::Release);
                        } else {
                            let _ = window.set_position(PhysicalPosition::new(x, y));
                        }
                    } else if visible.swap(false, Ordering::AcqRel) {
                        let _ = window.hide();
                        let _ = app.emit_to(
                            "main",
                            "drag-preview-visibility",
                            PreviewVisibility {
                                task_id: &task_id,
                                visible: false,
                            },
                        );
                    }
                });
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    Ok(())
}

pub fn mark_ready(state: &AppState, window_label: &str, task_id: &str) {
    if let Some(preview) = state.label_previews.lock().ok().and_then(|map| {
        map.get(window_label)
            .filter(|preview| preview.task_id == task_id)
            .map(|preview| preview.ready.clone())
    }) {
        preview.store(true, Ordering::Release);
    }
}

pub fn hide(app: &AppHandle) {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    let state = app.state::<AppState>();
    let previews = std::mem::take(
        &mut *state
            .label_previews
            .lock()
            .unwrap_or_else(|err| err.into_inner()),
    );
    for (label, _) in previews {
        if let Some(window) = app.get_webview_window(&label) {
            let _ = window.hide();
            labels::emit_window_state(app, &label, None, None);
        }
    }
}

pub fn take_preview(app: &AppHandle, window_label: &str) {
    let state = app.state::<AppState>();
    if state
        .label_previews
        .lock()
        .is_ok_and(|mut previews| previews.remove(window_label).is_some())
    {
        GENERATION.fetch_add(1, Ordering::SeqCst);
    }
}

pub fn preview_window_for_task(state: &AppState, task_id: &str) -> Option<String> {
    state
        .label_previews
        .lock()
        .ok()?
        .iter()
        .find(|(_, preview)| preview.task_id == task_id)
        .map(|(label, _)| label.clone())
}

pub fn grab_for_task(state: &AppState, task_id: &str) -> Option<(i32, i32)> {
    state
        .label_previews
        .lock()
        .ok()?
        .values()
        .find(|preview| preview.task_id == task_id)
        .map(|preview| preview.grab)
}

pub fn preview_view(state: &AppState, window_label: &str) -> Option<LabelView> {
    state
        .label_previews
        .lock()
        .ok()?
        .get(window_label)
        .map(|preview| preview.view.clone())
}
