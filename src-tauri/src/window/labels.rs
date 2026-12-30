//! 每条待办对应独立桌面标签窗口：创建、删除、拖动吸附、折叠/展开与颜色。

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use labeltodo_core::model::{DockEdge, Position, Task, TaskLabel, TasksFile, FILE_VERSION};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use super::{animate_window_rect, primary_button_down, set_window_rect, AppState};
use crate::logging;

pub(super) const LABEL_WIDTH: u32 = 220;
pub(super) const LABEL_HEIGHT: u32 = 64;
const COLLAPSED_SHORT: u32 = 46;
const COLLAPSED_LONG: u32 = 54;
const SNAP_DISTANCE: i32 = 24;
const SNAP_ANIMATION_MS: u64 = 230;
const MOVE_DEBOUNCE: Duration = Duration::from_millis(220);
static NEXT_LABEL_ID: AtomicU64 = AtomicU64::new(1);
static SYNC_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn collapsed_size(edge: DockEdge) -> (u32, u32) {
    match edge {
        DockEdge::Left | DockEdge::Right => (COLLAPSED_LONG, COLLAPSED_SHORT),
        DockEdge::Top | DockEdge::Bottom => (COLLAPSED_SHORT, COLLAPSED_LONG),
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct WorkArea {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl WorkArea {
    pub(crate) fn right(&self) -> i32 {
        self.x + self.width as i32
    }
    pub(crate) fn bottom(&self) -> i32 {
        self.y + self.height as i32
    }

    pub(super) fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
}

#[derive(Clone, Debug)]
pub struct LabelMoveTracker {
    pub last_move: Instant,
    pub scheduled: bool,
    pub suppress_until: Option<Instant>,
    pub animation: Option<Instant>,
}

impl Default for LabelMoveTracker {
    fn default() -> Self {
        Self { last_move: Instant::now(), scheduled: false, suppress_until: None, animation: None }
    }
}

fn suppress_label_moves(app: &AppHandle, task_id: &str, duration_ms: u64) {
    let state = app.state::<AppState>();
    if let Ok(mut map) = state.label_moves.lock() {
        let tracker = map.entry(task_id.to_string()).or_default();
        tracker.suppress_until = Some(Instant::now() + Duration::from_millis(duration_ms));
    };
}

pub fn allocate_label_window_label() -> String {
    format!("label-{}", NEXT_LABEL_ID.fetch_add(1, Ordering::SeqCst))
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelView {
    task: Task,
    index: usize,
    style_name: String,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelWindowState {
    pub task_id: Option<String>,
    pub view: Option<LabelView>,
}

fn label_view_with_task(state: &AppState, task: Task, index: usize) -> Option<LabelView> {
    let style_name = state.inner.lock().ok()?.settings.label_style.clone();
    Some(LabelView { task, index: index + 1, style_name })
}

pub fn label_view(state: &AppState, task_id: &str) -> Option<LabelView> {
    let (index, task) = {
        let tasks = state.tasks.lock().ok()?;
        let (index, task) = tasks.iter().enumerate().find(|(_, task)| task.id == task_id)?;
        (index, task.clone())
    };
    label_view_with_task(state, task, index)
}

pub(super) fn emit_window_state(app: &AppHandle, window_label: &str, task_id: Option<String>, view: Option<LabelView>) {
    let _ = app.emit_to(window_label, "label-window-state", LabelWindowState { task_id, view });
}

pub(crate) fn build_window(app: &AppHandle, label: &str, preview: bool) -> Result<WebviewWindow, String> {
    let browser_args = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .and_then(|window| window.additional_browser_args.clone());
    let mut builder = WebviewWindowBuilder::new(app, label.to_string(), WebviewUrl::App("index.html".into()))
        .title(if preview { "LabelToDo 拖拽预览" } else { "LabelToDo 标签" })
        .inner_size(LABEL_WIDTH as f64, LABEL_HEIGHT as f64)
        .min_inner_size(1.0, 1.0)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false);
    if preview {
        builder = builder.focusable(false);
    }
    if let Some(args) = browser_args.as_deref() {
        builder = builder.additional_browser_args(args);
    }
    let window = builder.build().map_err(|err| format!("创建标签窗口失败：{err}"))?;
    if preview {
        let _ = window.set_ignore_cursor_events(true);
        let _ = window.hide();
    }
    Ok(window)
}

pub fn task_id_for_window(app: &AppHandle, window_label: &str) -> Option<String> {
    let state = app.state::<AppState>();
    let assignments = state.label_assignments.lock().ok()?;
    assignments.get(window_label).cloned()
}

fn window_label_for_task(app: &AppHandle, task_id: &str) -> Option<String> {
    let state = app.state::<AppState>();
    let assignments = state.label_assignments.lock().ok()?;
    assignments
        .iter()
        .find(|(_, assigned)| assigned.as_str() == task_id)
        .map(|(label, _)| label.clone())
}

fn release_label_window(app: &AppHandle, window_label: &str) {
    let Some(window) = app.get_webview_window(window_label) else {
        return;
    };
    let _ = window.hide();
    let state = app.state::<AppState>();
    if let Ok(mut standby) = state.label_standby.try_lock() {
        if standby.is_none() {
            let _ = window.set_ignore_cursor_events(true);
            let _ = window.set_focusable(false);
            let _ = window.set_title("LabelToDo 拖拽预览");
            emit_window_state(app, window_label, None, None);
            *standby = Some(window_label.to_string());
            return;
        }
    }
    let _ = window.destroy();
}

fn clamp(value: i32, min: i32, max: i32) -> i32 {
    if max < min {
        min
    } else {
        value.clamp(min, max)
    }
}

pub(crate) fn work_area_for_rect(app: &AppHandle, x: i32, y: i32, width: u32, height: u32) -> WorkArea {
    let cx = x + width as i32 / 2;
    let cy = y + height as i32 / 2;
    let areas: Vec<WorkArea> = app
        .available_monitors()
        .unwrap_or_default()
        .into_iter()
        .map(|monitor| {
            let area = monitor.work_area();
            WorkArea {
                x: area.position.x,
                y: area.position.y,
                width: area.size.width,
                height: area.size.height,
            }
        })
        .filter(|area| area.width > 0 && area.height > 0)
        .collect();
    if let Some(area) = areas.iter().find(|area| {
        cx >= area.x && cx < area.right() && cy >= area.y && cy < area.bottom()
    }) {
        return *area;
    }
    if let Some(area) = areas.iter().min_by_key(|area| {
        let acx = area.x + area.width as i32 / 2;
        let acy = area.y + area.height as i32 / 2;
        (i64::from(acx) - i64::from(cx)).abs() + (i64::from(acy) - i64::from(cy)).abs()
    }) {
        return *area;
    }
    WorkArea {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    }
}

pub(crate) fn nearest_edge(area: &WorkArea, x: i32, y: i32, width: i32, height: i32) -> (DockEdge, i32) {
    let candidates = [
        (DockEdge::Left, (x - area.x).max(0)),
        (DockEdge::Right, (area.right() - (x + width)).max(0)),
        (DockEdge::Top, (y - area.y).max(0)),
        (DockEdge::Bottom, (area.bottom() - (y + height)).max(0)),
    ];
    candidates
        .into_iter()
        .min_by_key(|(_, distance)| *distance)
        .unwrap_or((DockEdge::Right, i32::MAX))
}

fn collapsed_tab_position(
    area: &WorkArea,
    edge: DockEdge,
    anchor_x: i32,
    anchor_y: i32,
) -> Position {
    let (width, height) = collapsed_size(edge);
    let max_x = area.right() - width as i32;
    let max_y = area.bottom() - height as i32;
    match edge {
        DockEdge::Left => Position {
            x: area.x,
            y: clamp(anchor_y - height as i32 / 2, area.y, max_y),
        },
        DockEdge::Right => Position {
            x: max_x,
            y: clamp(anchor_y - height as i32 / 2, area.y, max_y),
        },
        DockEdge::Top => Position {
            x: clamp(anchor_x - width as i32 / 2, area.x, max_x),
            y: area.y,
        },
        DockEdge::Bottom => Position {
            x: clamp(anchor_x - width as i32 / 2, area.x, max_x),
            y: max_y,
        },
    }
}

fn expanded_position(area: &WorkArea, edge: DockEdge, tab: Position) -> Position {
    let (tab_width, tab_height) = collapsed_size(edge);
    let center_x = tab.x + tab_width as i32 / 2;
    let center_y = tab.y + tab_height as i32 / 2;
    let max_x = area.right() - LABEL_WIDTH as i32;
    let max_y = area.bottom() - LABEL_HEIGHT as i32;
    match edge {
        DockEdge::Left => Position {
            x: area.x,
            y: clamp(center_y - LABEL_HEIGHT as i32 / 2, area.y, max_y),
        },
        DockEdge::Right => Position {
            x: max_x,
            y: clamp(center_y - LABEL_HEIGHT as i32 / 2, area.y, max_y),
        },
        DockEdge::Top => Position {
            x: clamp(center_x - LABEL_WIDTH as i32 / 2, area.x, max_x),
            y: area.y,
        },
        DockEdge::Bottom => Position {
            x: clamp(center_x - LABEL_WIDTH as i32 / 2, area.x, max_x),
            y: max_y,
        },
    }
}

pub(super) fn place_drop_position(area: &WorkArea, cursor_x: i32, cursor_y: i32, grab: (i32, i32)) -> Position {
    let x = cursor_x.saturating_sub(grab.0);
    let y = cursor_y.saturating_sub(grab.1);
    Position {
        x: clamp(x, area.x, area.right() - LABEL_WIDTH as i32),
        y: clamp(y, area.y, area.bottom() - LABEL_HEIGHT as i32),
    }
}

fn drop_position(app: &AppHandle, task_id: &str, drop: (i32, i32), fallback_index: usize) -> Position {
    let Some(origin) = app.get_webview_window("main").and_then(|window| window.inner_position().ok()) else {
        return default_label_position(app, fallback_index);
    };
    let cursor_x = origin.x.saturating_add(drop.0);
    let cursor_y = origin.y.saturating_add(drop.1);
    let area = work_area_for_rect(app, cursor_x, cursor_y, 1, 1);
    let state = app.state::<AppState>();
    let grab = super::drag_preview::grab_for_task(&state, task_id)
        .unwrap_or((LABEL_WIDTH as i32 / 2, LABEL_HEIGHT as i32 / 2));
    let occupied: Vec<(i32, i32)> = state
        .label_assignments
        .lock()
        .map(|map| {
            map.keys()
                .filter_map(|label| {
                    app.get_webview_window(label)
                        .and_then(|window| window.outer_position().ok())
                        .map(|pos| (pos.x, pos.y))
                })
                .collect()
        })
        .unwrap_or_default();
    let base = place_drop_position(&area, cursor_x, cursor_y, grab);
    let mut candidate = base;
    for _ in 0..24 {
        let overlaps = occupied.iter().any(|(x, y)| {
            (candidate.x - x).abs() < LABEL_WIDTH as i32 + 4
                && (candidate.y - y).abs() < LABEL_HEIGHT as i32 + 4
        });
        if !overlaps {
            return candidate;
        }
        let next_y = candidate.y + LABEL_HEIGHT as i32 + 8;
        if next_y + LABEL_HEIGHT as i32 <= area.bottom() {
            candidate.y = next_y;
        } else {
            let next_x = candidate.x + LABEL_WIDTH as i32 + 8;
            if next_x + LABEL_WIDTH as i32 <= area.right() {
                candidate.x = next_x;
                candidate.y = base.y;
            } else {
                break;
            }
        }
    }
    candidate
}

fn main_contains_point(app: &AppHandle, x: i32, y: i32) -> bool {
    let Some(main) = app.get_webview_window("main") else {
        return false;
    };
    if !main.is_visible().unwrap_or(true) {
        return false;
    }
    let (Ok(pos), Ok(size)) = (main.outer_position(), main.outer_size()) else {
        return false;
    };
    let margin = 8;
    x >= pos.x - margin
        && x < pos.x + size.width as i32 + margin
        && y >= pos.y - margin
        && y < pos.y + size.height as i32 + margin
}

fn default_label_position(app: &AppHandle, index: usize) -> Position {
    if let Some(main) = app.get_webview_window("main") {
        if let (Ok(pos), Ok(size)) = (main.outer_position(), main.inner_size()) {
            let area = work_area_for_rect(app, pos.x, pos.y, size.width, size.height);
            let max_x = area.right() - LABEL_WIDTH as i32;
            let max_y = area.bottom() - LABEL_HEIGHT as i32;
            let x = pos.x + size.width as i32 + 12;
            if x <= max_x {
                return Position {
                    x,
                    y: clamp(pos.y + 16 + index as i32 * (LABEL_HEIGHT as i32 + 8), area.y, max_y),
                };
            }
        }
    }
    let area = work_area_for_rect(app, 0, 0, 1, 1);
    Position {
        x: clamp(area.x + 60, area.x, area.right() - LABEL_WIDTH as i32),
        y: clamp(area.y + 60 + index as i32 * (LABEL_HEIGHT as i32 + 8), area.y, area.bottom() - LABEL_HEIGHT as i32),
    }
}

fn free_label_position(app: &AppHandle, preferred_index: usize, occupied: &[(i32, i32)]) -> Position {
    for slot in preferred_index..preferred_index + 40 {
        let candidate = default_label_position(app, slot);
        if !occupied
            .iter()
            .any(|(x, y)| (candidate.x - x).abs() < 20 && (candidate.y - y).abs() < 20)
        {
            return candidate;
        }
    }
    default_label_position(app, preferred_index)
}

fn initial_geometry(app: &AppHandle, task: &Task, index: usize) -> (i32, i32, u32, u32) {
    if task.label.collapsed {
        if let Some(edge) = task.label.dock_edge {
            let (x, y) = task
                .label
                .position
                .map(|p| (p.x, p.y))
                .unwrap_or_else(|| {
                    let pos = default_label_position(app, index);
                    (pos.x, pos.y)
                });
            let (width, height) = collapsed_size(edge);
            let area = work_area_for_rect(app, x, y, width, height);
            let tab = collapsed_tab_position(
                &area,
                edge,
                x + width as i32 / 2,
                y + height as i32 / 2,
            );
            return (tab.x, tab.y, width, height);
        }
    }
    let (x, y) = task
        .label
        .position
        .map(|p| (p.x, p.y))
        .unwrap_or_else(|| {
            let pos = default_label_position(app, index);
            (pos.x, pos.y)
        });
    let area = work_area_for_rect(app, x, y, LABEL_WIDTH, LABEL_HEIGHT);
    let x = clamp(x, area.x, area.right() - LABEL_WIDTH as i32);
    let y = clamp(y, area.y, area.bottom() - LABEL_HEIGHT as i32);
    (x, y, LABEL_WIDTH, LABEL_HEIGHT)
}

fn main_is_visible(app: &AppHandle) -> bool {
    app.get_webview_window("main")
        .map(|window| window.is_visible().unwrap_or(true))
        .unwrap_or(true)
}

/// 根据任务列表维护标签窗口：优先把空闲槽位/预览窗口直接转为正式标签。
pub fn sync_label_windows(app: &AppHandle, tasks: &[Task]) {
    let _guard = SYNC_LOCK.lock().unwrap_or_else(|err| err.into_inner());
    let state = app.state::<AppState>();
    let detached_tasks: Vec<(usize, &Task)> = tasks
        .iter()
        .enumerate()
        .filter(|(_, task)| task.label.detached)
        .collect();
    let detached_ids: HashSet<&str> = detached_tasks.iter().map(|(_, task)| task.id.as_str()).collect();
    logging::info(
        "labels",
        format!("同步任务标签窗口：{} 个拖出任务", detached_tasks.len()),
    );

    // 1. 释放不再拖出的任务窗口
    let assigned: Vec<(String, String)> = state
        .label_assignments
        .lock()
        .map(|map| map.iter().map(|(label, id)| (label.clone(), id.clone())).collect())
        .unwrap_or_default();
    for (window_label, task_id) in assigned {
        if detached_ids.contains(task_id.as_str()) {
            continue;
        }
        if let Ok(mut map) = state.label_assignments.lock() {
            map.remove(&window_label);
        }
        release_label_window(app, &window_label);
    }

    let visible = main_is_visible(app);
    let mut occupied: Vec<(i32, i32)> = state
        .label_assignments
        .lock()
        .map(|map| {
            map.keys()
                .filter_map(|label| {
                    app.get_webview_window(label)
                        .and_then(|window| window.outer_position().ok())
                        .map(|pos| (pos.x, pos.y))
                })
                .collect()
        })
        .unwrap_or_default();

    for (slot, (global_index, task)) in detached_tasks.iter().enumerate() {
        if let Some(existing) = window_label_for_task(app, &task.id) {
            if app.get_webview_window(&existing).is_some() {
                continue;
            }
            if let Ok(mut map) = state.label_assignments.lock() {
                map.remove(&existing);
            }
        }
        let preview_window = super::drag_preview::preview_window_for_task(&state, &task.id)
            .filter(|label| app.get_webview_window(label).is_some());
        let standby = state.label_standby.lock().ok().and_then(|mut slot| {
            let label = slot.as_ref()?;
            if preview_window.as_ref() == Some(label) || super::drag_preview::preview_view(&state, label).is_none() {
                slot.take()
            } else {
                None
            }
        });
        let from_preview = preview_window.is_some();
        let reused = preview_window.or(standby);
        let window_label = reused.clone().unwrap_or_else(allocate_label_window_label);

        let (mut x, mut y, width, height) = initial_geometry(app, task, *global_index);
        if task.label.position.is_none() && !task.label.collapsed {
            let pos = free_label_position(app, slot, &occupied);
            x = pos.x;
            y = pos.y;
        }
        occupied.push((x, y));

        let window = if reused.is_some() {
            super::drag_preview::take_preview(app, &window_label);
            app.get_webview_window(&window_label)
        } else {
            logging::info("labels", format!("创建标签窗口 {window_label} ({x},{y},{width}x{height})"));
            match build_window(app, &window_label, false) {
                Ok(window) => Some(window),
                Err(err) => {
                    logging::error("labels", err);
                    None
                }
            }
        };
        let Some(window) = window else {
            continue;
        };
        if let Ok(mut map) = state.label_assignments.lock() {
            map.insert(window_label.clone(), task.id.clone());
        }
        let to = (x, y, width, height);
        let from = if from_preview && window.is_visible().unwrap_or(false) {
            window.outer_position().ok().zip(window.inner_size().ok())
                .map(|(pos, size)| (pos.x, pos.y, size.width, size.height))
        } else { None };
        suppress_label_moves(app, &task.id, 40);
        emit_window_state(app, &window_label, Some(task.id.clone()), label_view_with_task(&state, (*task).clone(), *global_index));
        let _ = window.set_title("LabelToDo 标签");
        let _ = window.set_ignore_cursor_events(false);
        let _ = window.set_focusable(true);

        if visible {
            if let Some(from) = from {
                animate_window_rect(app, &window, &task.id, from, to, SNAP_ANIMATION_MS);
            } else {
                let ready_window = window.clone();
                let _ = window.run_on_main_thread(move || {
                    set_window_rect(&ready_window, to);
                    let _ = ready_window.show();
                    set_window_rect(&ready_window, to);
                });
                if task.label.collapsed {
                    // WebView2 初次建立可见宿主时，Windows 还会重设窗口最小尺寸。
                    // 仅恢复已保存的序号头，用户已展开或收回时不再改写窗口。
                    let (app, task_id) = (app.clone(), task.id.clone());
                    std::thread::spawn(move || {
                        for delay in [80, 160] {
                            std::thread::sleep(Duration::from_millis(delay));
                            let (app, task_id, window) = (app.clone(), task_id.clone(), window.clone());
                            let _ = window.clone().run_on_main_thread(move || {
                                let state = app.state::<AppState>();
                                if task_id_for_window(&app, window.label()).as_deref() == Some(&task_id)
                                    && task_label_snapshot(&state, &task_id).is_some_and(|label| label.collapsed
                                        && label.position == Some(Position { x, y }))
                                    && window.inner_size().is_ok_and(|size| (size.width, size.height) != (width, height))
                                {
                                    set_window_rect(&window, to);
                                }
                            });
                        }
                    });
                }
            }
        } else {
            let _ = window.hide();
            let hidden_window = window.clone();
            let _ = window.run_on_main_thread(move || set_window_rect(&hidden_window, to));
        }
        logging::info("labels", format!("标签窗口就绪 {window_label} -> {task_id}", task_id = task.id));
    }

    if detached_tasks.len() < tasks.len() {
        super::drag_preview::warm_standby(app, &state);
    }
}

pub fn set_labels_visible(app: &AppHandle, visible: bool) {
    let state = app.state::<AppState>();
    let assigned: HashSet<String> = state
        .label_assignments
        .lock()
        .map(|map| map.keys().cloned().collect())
        .unwrap_or_default();
    for (label, window) in app.webview_windows() {
        if !label.starts_with("label-") {
            continue;
        }
        if visible {
            if assigned.contains(&label) {
                let _ = window.show();
            }
        } else {
            let _ = window.hide();
        }
    }
}

pub fn schedule_label_move(app: &AppHandle, task_id: &str) {
    let state = app.state::<AppState>();
    let spawn = {
        let Ok(mut map) = state.label_moves.lock() else {
            return;
        };
        let tracker = map.entry(task_id.to_string()).or_default();
        if tracker.animation.is_some() {
            return;
        }
        if let Some(until) = tracker.suppress_until {
            if Instant::now() < until {
                return;
            }
            tracker.suppress_until = None;
        }
        tracker.last_move = Instant::now();
        if tracker.scheduled {
            false
        } else {
            tracker.scheduled = true;
            true
        }
    };
    if !spawn {
        return;
    }
    let app = app.clone();
    let task_id = task_id.to_string();
    std::thread::spawn(move || {
        let mut dragging = false;
        loop {
            if primary_button_down() {
                dragging = true;
                std::thread::sleep(Duration::from_millis(12));
                continue;
            }
            if dragging { break; }
            let remaining = {
                let state = app.state::<AppState>();
                let Ok(map) = state.label_moves.lock() else {
                    return;
                };
                let Some(tracker) = map.get(&task_id) else {
                    return;
                };
                let elapsed = tracker.last_move.elapsed();
                if elapsed >= MOVE_DEBOUNCE {
                    None
                } else {
                    Some(MOVE_DEBOUNCE - elapsed)
                }
            };
            match remaining {
                Some(delay) => std::thread::sleep(delay.max(Duration::from_millis(20))),
                None => break,
            }
        }
        {
            let state = app.state::<AppState>();
            let Ok(mut map) = state.label_moves.lock() else {
                return;
            };
            if let Some(tracker) = map.get_mut(&task_id) {
                tracker.scheduled = false;
                if tracker.animation.is_some() || tracker.suppress_until.is_some_and(|until| until > Instant::now()) {
                    return;
                }
            }
        }
        finish_label_move(&app, &task_id);
    });
}

fn task_label_snapshot(state: &AppState, task_id: &str) -> Option<TaskLabel> {
    let guard = state.tasks.lock().ok()?;
    guard
        .iter()
        .find(|task| task.id == task_id)
        .map(|task| task.label.clone())
}

fn persist_label(state: &AppState, task_id: &str, update: impl FnOnce(&mut TaskLabel)) -> Result<Vec<Task>, String> {
    let mut tasks = state.tasks.lock().map_err(|_| "更新任务标签状态失败".to_string())?;
    let index = tasks.iter().position(|task| task.id == task_id)
        .ok_or_else(|| "待办不存在".to_string())?;
    let previous = tasks[index].label.clone();
    update(&mut tasks[index].label);
    let file = TasksFile { version: FILE_VERSION, tasks: tasks.clone() };
    if let Err(err) = state.storage.save_tasks(&file) {
        tasks[index].label = previous;
        return Err(format!("保存任务标签状态失败：{err}"));
    }
    Ok(file.tasks)
}

fn update_label(app: &AppHandle, state: &AppState, task_id: &str, update: impl FnOnce(&mut TaskLabel)) -> Result<Vec<Task>, String> {
    let tasks = persist_label(state, task_id, update)?;
    let _ = app.emit("tasks-updated", &tasks);
    Ok(tasks)
}

fn finish_label_move(app: &AppHandle, task_id: &str) {
    let state = app.state::<AppState>();
    let Some(window_label) = window_label_for_task(app, task_id) else {
        return;
    };
    let Some(window) = app.get_webview_window(&window_label) else {
        return;
    };
    let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) else {
        return;
    };
    let Some(label) = task_label_snapshot(&state, task_id) else {
        return;
    };
    // 序号头不可拖动；系统几何消息不应覆盖已保存的吸附位置。
    if label.collapsed {
        return;
    }
    let current_pos = Position {
        x: pos.x,
        y: pos.y,
    };
    if label.position == Some(current_pos) {
        return;
    }
    let center_x = pos.x + size.width as i32 / 2;
    let center_y = pos.y + size.height as i32 / 2;
    if main_contains_point(app, center_x, center_y) {
        if let Err(err) = attach_task(app, &state, task_id) {
            logging::error("labels", err);
        }
        return;
    }
    let area = work_area_for_rect(app, pos.x, pos.y, size.width, size.height);
    let (edge, distance) = nearest_edge(&area, pos.x, pos.y, size.width as i32, size.height as i32);
    if distance <= SNAP_DISTANCE {
        let tab = collapsed_tab_position(
            &area,
            edge,
            pos.x + size.width as i32 / 2,
            pos.y + size.height as i32 / 2,
        );
        if let Err(err) = update_label(app, &state, task_id, |label| {
            label.dock_edge = Some(edge);
            label.collapsed = true;
            label.position = Some(tab);
        }) {
            logging::error("labels", err);
            return;
        }
        let (width, height) = collapsed_size(edge);
        animate_window_rect(
            app,
            &window,
            task_id,
            (pos.x, pos.y, size.width, size.height),
            (tab.x, tab.y, width, height),
            SNAP_ANIMATION_MS,
        );
    } else {
        let clamped = Position {
            x: clamp(pos.x, area.x, area.right() - size.width as i32),
            y: clamp(pos.y, area.y, area.bottom() - size.height as i32),
        };
        if clamped != current_pos {
            let _ = window.set_position(PhysicalPosition::new(clamped.x, clamped.y));
        }
        if label.dock_edge.is_some() || label.collapsed {
            if let Err(err) = update_label(app, &state, task_id, |label| {
                label.dock_edge = None;
                label.collapsed = false;
                label.position = Some(clamped);
            }) {
                logging::error("labels", err);
                return;
            }
            let _ = window.set_size(PhysicalSize::new(LABEL_WIDTH, LABEL_HEIGHT));
        } else if let Err(err) = update_label(app, &state, task_id, |label| {
            label.position = Some(clamped);
        }) {
            logging::error("labels", err);
        }
    }
}

/// 将主卡片任务拖出为独立桌面标签，位置取当前鼠标落点。
pub fn detach_task(app: &AppHandle, state: &AppState, task_id: &str, drop: (i32, i32)) -> Result<Vec<Task>, String> {
    let index = {
        let guard = state.tasks.lock().map_err(|_| "读取待办列表失败".to_string())?;
        guard
            .iter()
            .position(|task| task.id == task_id)
            .ok_or_else(|| "待办不存在".to_string())?
    };
    let landing = drop_position(app, task_id, drop, index);
    let area = work_area_for_rect(app, landing.x, landing.y, LABEL_WIDTH, LABEL_HEIGHT);
    let (edge, distance) = nearest_edge(&area, landing.x, landing.y, LABEL_WIDTH as i32, LABEL_HEIGHT as i32);
    let dock = (distance <= SNAP_DISTANCE).then_some(edge);
    let position = dock.map_or(landing, |edge| collapsed_tab_position(
        &area, edge, landing.x + LABEL_WIDTH as i32 / 2, landing.y + LABEL_HEIGHT as i32 / 2,
    ));
    let tasks = update_label(app, state, task_id, |label| {
        label.detached = true;
        label.position = Some(position);
        label.dock_edge = dock;
        label.collapsed = dock.is_some();
    })?;
    logging::info(
        "labels",
        format!(
            "任务拖出为桌面标签：{task_id} 位置({},{})",
            position.x, position.y
        ),
    );
    Ok(tasks)
}

/// 将桌面标签拖回/收回到主卡片：清除标签窗口状态并销毁窗口。
pub fn attach_task(app: &AppHandle, state: &AppState, task_id: &str) -> Result<Vec<Task>, String> {
    let tasks = persist_label(state, task_id, |label| {
        label.detached = false;
        label.position = None;
        label.dock_edge = None;
        label.collapsed = false;
    })?;
    if let Some(window_label) = window_label_for_task(app, task_id) {
        if let Ok(mut map) = state.label_assignments.lock() {
            map.remove(&window_label);
        }
        release_label_window(app, &window_label);
    }
    let _ = app.emit("tasks-updated", &tasks);
    logging::info("labels", format!("任务标签已拖回主卡片：{task_id}"));
    Ok(tasks)
}

pub fn expand_label(app: &AppHandle, state: &AppState, task_id: &str) -> Result<(), String> {
    let window_label = window_label_for_task(app, task_id)
        .ok_or_else(|| "任务标签窗口不存在".to_string())?;
    let Some(window) = app.get_webview_window(&window_label) else {
        return Err("任务标签窗口不存在".to_string());
    };
    let Some(label) = task_label_snapshot(state, task_id) else {
        return Err("待办不存在".to_string());
    };
    let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) else {
        return Err("读取标签窗口位置失败".to_string());
    };
    let area = work_area_for_rect(app, pos.x, pos.y, size.width, size.height);
    if !label.collapsed {
        return Ok(());
    }
    let new_pos = match label.dock_edge {
        Some(edge) => expanded_position(
            &area,
            edge,
            Position {
                x: pos.x,
                y: pos.y,
            },
        ),
        None => Position {
            x: clamp(pos.x, area.x, area.right() - LABEL_WIDTH as i32),
            y: clamp(pos.y, area.y, area.bottom() - LABEL_HEIGHT as i32),
        },
    };
    update_label(app, state, task_id, |label| {
        label.collapsed = false;
        label.position = Some(new_pos);
    })?;
    animate_window_rect(
        app,
        &window,
        task_id,
        (pos.x, pos.y, size.width, size.height),
        (new_pos.x, new_pos.y, LABEL_WIDTH, LABEL_HEIGHT),
        SNAP_ANIMATION_MS,
    );
    logging::info("labels", format!("展开任务标签：{task_id}"));
    Ok(())
}

pub fn collapse_label(app: &AppHandle, state: &AppState, task_id: &str) -> Result<(), String> {
    let window_label = window_label_for_task(app, task_id)
        .ok_or_else(|| "任务标签窗口不存在".to_string())?;
    let Some(window) = app.get_webview_window(&window_label) else {
        return Err("任务标签窗口不存在".to_string());
    };
    let Some(label) = task_label_snapshot(state, task_id) else {
        return Err("待办不存在".to_string());
    };
    let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) else {
        return Err("读取标签窗口位置失败".to_string());
    };
    let area = work_area_for_rect(app, pos.x, pos.y, size.width, size.height);
    if label.collapsed {
        return Ok(());
    }
    let edge = label
        .dock_edge
        .unwrap_or_else(|| nearest_edge(&area, pos.x, pos.y, size.width as i32, size.height as i32).0);
    let tab = collapsed_tab_position(
        &area,
        edge,
        pos.x + size.width as i32 / 2,
        pos.y + size.height as i32 / 2,
    );
    update_label(app, state, task_id, |label| {
        label.dock_edge = Some(edge);
        label.collapsed = true;
        label.position = Some(tab);
    })?;
    let (width, height) = collapsed_size(edge);
    animate_window_rect(
        app,
        &window,
        task_id,
        (pos.x, pos.y, size.width, size.height),
        (tab.x, tab.y, width, height),
        SNAP_ANIMATION_MS,
    );
    logging::info("labels", format!("折叠任务标签：{task_id}"));
    Ok(())
}

pub fn set_task_color(app: &AppHandle, state: &AppState, task_id: &str, color: &str) -> Result<(), String> {
    let trimmed = color.trim();
    if trimmed.len() != 7
        || !trimmed.starts_with('#')
        || !trimmed[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err("颜色格式无效".to_string());
    }
    let normalized = trimmed.to_ascii_lowercase();
    update_label(app, state, task_id, |label| {
        label.color = normalized.clone();
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapsed_tags_orient_perpendicular_to_docked_edge() {
        assert_eq!(collapsed_size(DockEdge::Top), (46, 54));
        assert_eq!(collapsed_size(DockEdge::Bottom), (46, 54));
        assert_eq!(collapsed_size(DockEdge::Left), (54, 46));
        assert_eq!(collapsed_size(DockEdge::Right), (54, 46));
    }

    #[test]
    fn detached_flag_is_required_to_keep_label_state() {
        let mut attached = Task {
            id: "a".into(),
            text: "一".into(),
            completed: false,
            created_at: 1,
            updated_at: 1,
            label: TaskLabel {
                color: "#ffffff".into(),
                detached: false,
                position: Some(Position { x: 10, y: 20 }),
                dock_edge: Some(DockEdge::Top),
                collapsed: true,
            },
        };
        let mut detached = attached.clone();
        detached.id = "b".into();
        detached.label.detached = true;
        let normalized = labeltodo_core::rules::normalize_tasks(vec![attached.clone(), detached])
            .unwrap();
        assert!(!normalized[0].label.detached);
        assert_eq!(normalized[0].label.position, None);
        assert_eq!(normalized[0].label.dock_edge, None);
        assert!(!normalized[0].label.collapsed);
        assert!(normalized[1].label.detached);
        assert_eq!(normalized[1].label.position, Some(Position { x: 10, y: 20 }));
        assert!(normalized[1].label.collapsed);
        attached.label.detached = true;
        assert!(attached.label.detached);
    }

    #[test]
    fn drop_position_clamps_into_work_area() {
        let area = WorkArea {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        assert_eq!(
            place_drop_position(&area, 500, 400, (110, 32)),
            Position { x: 390, y: 368 }
        );
        assert_eq!(
            place_drop_position(&area, -100, -100, (110, 32)),
            Position { x: 0, y: 0 }
        );
        assert_eq!(
            place_drop_position(&area, 5000, 5000, (110, 32)),
            Position { x: 1700, y: 1016 }
        );
    }

    #[test]
    fn nearest_edge_treats_overflow_as_touching_edge() {
        let area = WorkArea {
            x: 0,
            y: 1,
            width: 2560,
            height: 1079,
        };
        assert_eq!(nearest_edge(&area, -80, 400, 220, 64), (DockEdge::Left, 0));
        assert_eq!(nearest_edge(&area, 2500, 400, 220, 64), (DockEdge::Right, 0));
        assert_eq!(nearest_edge(&area, 700, -40, 220, 64), (DockEdge::Top, 0));
        assert_eq!(nearest_edge(&area, 700, 1020, 220, 64), (DockEdge::Bottom, 0));
        assert_eq!(nearest_edge(&area, 1200, 500, 220, 64).1, 499);
    }
}

