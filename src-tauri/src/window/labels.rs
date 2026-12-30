//! 每条待办对应独立桌面标签窗口：创建、删除、拖动吸附、折叠/展开与颜色。

use std::time::{Duration, Instant};

use labeltodo_core::model::{DockEdge, Position, Task, TaskLabel, TasksFile, FILE_VERSION};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

use super::{animate_window_rect, AppState};
use crate::logging;

const LABEL_WIDTH: u32 = 220;
const LABEL_HEIGHT: u32 = 64;
const COLLAPSED_SHORT: u32 = 46;
const COLLAPSED_LONG: u32 = 54;
const SNAP_DISTANCE: i32 = 24;
const SNAP_ANIMATION_MS: u64 = 170;
const MOVE_DEBOUNCE: Duration = Duration::from_millis(220);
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
}

#[derive(Clone, Debug)]
pub struct LabelMoveTracker {
    pub last_move: Instant,
    pub scheduled: bool,
    pub suppress_until: Option<Instant>,
}

fn suppress_label_moves(app: &AppHandle, task_id: &str, duration_ms: u64) {
    let state = app.state::<AppState>();
    if let Ok(mut map) = state.label_moves.lock() {
        let tracker = map
            .entry(task_id.to_string())
            .or_insert_with(|| LabelMoveTracker {
                last_move: Instant::now(),
                scheduled: false,
                suppress_until: None,
            });
        tracker.suppress_until = Some(Instant::now() + Duration::from_millis(duration_ms));
    };
}

fn encode_window_label(task_id: &str) -> String {
    let mut out = String::from("label-");
    for byte in task_id.as_bytes() {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub fn window_label_name(task_id: &str) -> String {
    encode_window_label(task_id)
}

pub fn task_id_from_window_label(label: &str) -> Option<String> {
    let hex = label.strip_prefix("label-")?;
    if hex.is_empty() || hex.len() % 2 != 0 {
        return None;
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for index in (0..hex.len()).step_by(2) {
        bytes.push(u8::from_str_radix(&hex[index..index + 2], 16).ok()?);
    }
    String::from_utf8(bytes).ok()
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
        (acx - cx).abs() as i64 + (acy - cy).abs() as i64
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

/// 在 Tauri 主线程上根据任务列表创建/关闭标签窗口。
pub fn sync_label_windows(app: &AppHandle, tasks: &[Task]) {
    let _guard = SYNC_LOCK.lock().unwrap_or_else(|err| err.into_inner());
    logging::info("labels", format!("同步任务标签窗口：{} 个任务", tasks.len()));
    let wanted: Vec<(String, usize)> = tasks
        .iter()
        .enumerate()
        .map(|(index, task)| (encode_window_label(&task.id), index))
        .collect();
    let existing: Vec<String> = app
        .webview_windows()
        .into_keys()
        .filter(|label| label.starts_with("label-"))
        .collect();
    let wanted_labels: std::collections::HashSet<&str> =
        wanted.iter().map(|(label, _)| label.as_str()).collect();
    for label in existing {
        if !wanted_labels.contains(label.as_str()) {
            if let Some(window) = app.get_webview_window(&label) {
                let _ = window.destroy();
            }
        }
    }
    let visible = main_is_visible(app);
    let mut occupied: Vec<(i32, i32)> = app
        .webview_windows()
        .into_iter()
        .filter(|(label, _)| label.starts_with("label-"))
        .filter_map(|(_, window)| window.outer_position().ok().map(|pos| (pos.x, pos.y)))
        .collect();
    let browser_args = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .and_then(|window| window.additional_browser_args.clone());
    for (index, task) in tasks.iter().enumerate() {
        let label = encode_window_label(&task.id);
        if app.get_webview_window(&label).is_some() {
            continue;
        }
        let (mut x, mut y, width, height) = initial_geometry(app, task, index);
        if task.label.position.is_none() && !task.label.collapsed {
            let pos = free_label_position(app, index, &occupied);
            x = pos.x;
            y = pos.y;
        }
        occupied.push((x, y));
        logging::info("labels", format!("创建标签窗口 {label} ({x},{y},{width}x{height})"));
        let mut builder = WebviewWindowBuilder::new(app, label.clone(), WebviewUrl::App("index.html".into()))
            .title("LabelToDo 标签")
            .inner_size(LABEL_WIDTH as f64, LABEL_HEIGHT as f64)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .focused(false)
            .visible(false);
        if let Some(args) = browser_args.as_deref() {
            builder = builder.additional_browser_args(args);
        }
        match builder.build() {
            Ok(window) => {
                suppress_label_moves(app, &task.id, 800);
                let _ = window.set_size(PhysicalSize::new(width, height));
                let _ = window.set_position(PhysicalPosition::new(x, y));
                if visible {
                    let _ = window.show();
                    let _ = window.set_size(PhysicalSize::new(width, height));
                    let _ = window.set_position(PhysicalPosition::new(x, y));
                    let resize_window = window.clone();
                    std::thread::spawn(move || {
                        for delay in [80u64, 240u64] {
                            std::thread::sleep(Duration::from_millis(delay));
                            let _ = resize_window.set_size(PhysicalSize::new(width, height));
                            let _ = resize_window.set_position(PhysicalPosition::new(x, y));
                        }
                    });
                }
                logging::info("labels", format!("创建标签窗口成功 {label}"));
            }
            Err(err) => {
                logging::error("labels", format!("创建任务标签窗口失败：{err}"));
            }
        }
    }
}

pub fn set_labels_visible(app: &AppHandle, visible: bool) {
    for (label, window) in app.webview_windows() {
        if label.starts_with("label-") {
            if visible {
                let _ = window.show();
            } else {
                let _ = window.hide();
            }
        }
    }
}

pub fn schedule_label_move(app: &AppHandle, task_id: &str) {
    let state = app.state::<AppState>();
    let spawn = {
        let Ok(mut map) = state.label_moves.lock() else {
            return;
        };
        let tracker = map
            .entry(task_id.to_string())
            .or_insert_with(|| LabelMoveTracker {
                last_move: Instant::now(),
                scheduled: false,
                suppress_until: None,
            });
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
        loop {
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
            }
        }
        let app_for_main = app.clone();
        let id_for_main = task_id;
        let _ = app.run_on_main_thread(move || {
            finish_label_move(&app_for_main, &id_for_main);
        });
    });
}

fn task_label_snapshot(state: &AppState, task_id: &str) -> Option<TaskLabel> {
    let guard = state.tasks.lock().ok()?;
    guard
        .iter()
        .find(|task| task.id == task_id)
        .map(|task| task.label.clone())
}

fn update_label(
    app: &AppHandle,
    state: &AppState,
    task_id: &str,
    update: impl FnOnce(&mut TaskLabel),
) -> Result<Vec<Task>, String> {
    let tasks = {
        let mut guard = state
            .tasks
            .lock()
            .map_err(|_| "更新任务标签状态失败".to_string())?;
        let Some(task) = guard.iter_mut().find(|task| task.id == task_id) else {
            return Err("待办不存在".to_string());
        };
        update(&mut task.label);
        let file = TasksFile {
            version: FILE_VERSION,
            tasks: guard.clone(),
        };
        state.storage.save_tasks(&file).map_err(|err| {
            let message = format!("保存任务标签状态失败：{err}");
            logging::error("labels", &message);
            message
        })?;
        file.tasks
    };
    let _ = app.emit("tasks-updated", &tasks);
    Ok(tasks)
}

fn finish_label_move(app: &AppHandle, task_id: &str) {
    let Some(window) = app.get_webview_window(&window_label_name(task_id)) else {
        return;
    };
    let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) else {
        return;
    };
    let state = app.state::<AppState>();
    let Some(label) = task_label_snapshot(&state, task_id) else {
        return;
    };
    let current_pos = Position {
        x: pos.x,
        y: pos.y,
    };
    if label.position == Some(current_pos) {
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
        if label.collapsed && label.dock_edge == Some(edge) && label.position == Some(tab) {
            return;
        }
        if let Err(err) = update_label(app, &state, task_id, |label| {
            label.dock_edge = Some(edge);
            label.collapsed = true;
            label.position = Some(tab);
        }) {
            logging::error("labels", err);
            return;
        }
        let (width, height) = collapsed_size(edge);
        suppress_label_moves(app, task_id, SNAP_ANIMATION_MS + 180);
        animate_window_rect(
            app,
            &window_label_name(task_id),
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

pub fn expand_label(app: &AppHandle, state: &AppState, task_id: &str) -> Result<(), String> {
    let Some(window) = app.get_webview_window(&window_label_name(task_id)) else {
        return Err("任务标签窗口不存在".to_string());
    };
    let Some(label) = task_label_snapshot(state, task_id) else {
        return Err("待办不存在".to_string());
    };
    let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) else {
        return Err("读取标签窗口位置失败".to_string());
    };
    let area = work_area_for_rect(app, pos.x, pos.y, size.width, size.height);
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
    suppress_label_moves(app, task_id, SNAP_ANIMATION_MS + 180);
    animate_window_rect(
        app,
        &window_label_name(task_id),
        (pos.x, pos.y, size.width, size.height),
        (new_pos.x, new_pos.y, LABEL_WIDTH, LABEL_HEIGHT),
        SNAP_ANIMATION_MS,
    );
    logging::info("labels", format!("展开任务标签：{task_id}"));
    Ok(())
}

pub fn collapse_label(app: &AppHandle, state: &AppState, task_id: &str) -> Result<(), String> {
    let Some(window) = app.get_webview_window(&window_label_name(task_id)) else {
        return Err("任务标签窗口不存在".to_string());
    };
    let Some(label) = task_label_snapshot(state, task_id) else {
        return Err("待办不存在".to_string());
    };
    let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) else {
        return Err("读取标签窗口位置失败".to_string());
    };
    let area = work_area_for_rect(app, pos.x, pos.y, size.width, size.height);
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
    suppress_label_moves(app, task_id, SNAP_ANIMATION_MS + 180);
    animate_window_rect(
        app,
        &window_label_name(task_id),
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

