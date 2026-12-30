//! 领域校验与纯业务规则（不依赖文件系统与 Tauri）。

use std::collections::HashSet;

use crate::model::{
    Settings, Task, TaskLabel, DEFAULT_BACKGROUND_COLOR, DEFAULT_HEIGHT, DEFAULT_LABEL_STYLE,
    DEFAULT_NEW_TASK_SHORTCUT, DEFAULT_TOGGLE_PASSTHROUGH_SHORTCUT, DEFAULT_WIDTH, FILE_VERSION,
    MIN_HEIGHT, MIN_WIDTH, TASK_LABEL_COLORS, TASK_LABEL_STYLES,
};

/// 待办文本最大字符数（按 Unicode 标量值计数）。
pub const MAX_TEXT_CHARS: usize = 2000;

/// 校验并返回去除首尾空白后的待办文本。
pub fn validate_task_text(text: &str) -> Result<String, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("待办内容不能为空".to_string());
    }
    if trimmed.chars().count() > MAX_TEXT_CHARS {
        return Err(format!("待办内容不能超过 {MAX_TEXT_CHARS} 个字符"));
    }
    Ok(trimmed.to_string())
}

/// 校验任务列表：ID 非空唯一，文本有效。
pub fn validate_tasks(tasks: &[Task]) -> Result<(), String> {
    let mut seen_ids = HashSet::with_capacity(tasks.len());
    for task in tasks {
        if task.id.trim().is_empty() {
            return Err("待办 ID 不能为空".to_string());
        }
        if !seen_ids.insert(task.id.as_str()) {
            return Err(format!("待办 ID 重复：{}", task.id));
        }
        validate_task_text(&task.text)?;
    }
    Ok(())
}

/// 规范化任务标签颜色：合法 `#rrggbb` 转小写，否则按列表顺序分配默认调色板颜色。
pub fn normalize_task_color(input: &str, index: usize) -> String {
    let trimmed = input.trim();
    if trimmed.len() == 7
        && trimmed.starts_with('#')
        && trimmed[1..].bytes().all(|b| b.is_ascii_hexdigit())
    {
        trimmed.to_ascii_lowercase()
    } else {
        TASK_LABEL_COLORS[index % TASK_LABEL_COLORS.len()].to_string()
    }
}

/// 校验并规范化任务列表（文本去除首尾空白，补齐标签默认颜色与折叠状态）。
pub fn normalize_tasks(mut tasks: Vec<Task>) -> Result<Vec<Task>, String> {
    validate_tasks(&tasks)?;
    for (index, task) in tasks.iter_mut().enumerate() {
        task.text = task.text.trim().to_string();
        task.label.color = normalize_task_color(&task.label.color, index);
        if !task.label.detached {
            task.label.position = None;
            task.label.dock_edge = None;
            task.label.collapsed = false;
        } else if task.label.dock_edge.is_none() {
            task.label.collapsed = false;
        }
    }
    Ok(tasks)
}

/// 新建一条待办（Rust 侧生成 UUID v4 与时间戳）。
pub fn new_task(text: &str, now_ms: i64) -> Result<Task, String> {
    let trimmed = validate_task_text(text)?;
    Ok(Task {
        id: uuid::Uuid::new_v4().to_string(),
        text: trimmed,
        completed: false,
        created_at: now_ms,
        updated_at: now_ms,
        label: TaskLabel::default(),
    })
}

/// 在内存中移动任务位置（`from`/`to` 越界返回错误，不修改列表）。
pub fn reorder_tasks(tasks: &mut Vec<Task>, from: usize, to: usize) -> Result<(), String> {
    if tasks.is_empty() {
        return Err("待办列表为空，无法调整顺序".to_string());
    }
    if from >= tasks.len() || to >= tasks.len() {
        return Err("待办排序索引越界".to_string());
    }
    if from == to {
        return Ok(());
    }
    let item = tasks.remove(from);
    tasks.insert(to, item);
    Ok(())
}

/// 规范化 `#rrggbb` 颜色；非法输入回退到默认淡黄色。
pub fn normalize_color(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.len() == 7
        && trimmed.starts_with('#')
        && trimmed[1..].bytes().all(|b| b.is_ascii_hexdigit())
    {
        trimmed.to_ascii_lowercase()
    } else {
        DEFAULT_BACKGROUND_COLOR.to_string()
    }
}

/// 规范化设置值：夹紧不透明度、最小尺寸，补齐空白快捷键与无效颜色默认值。
pub fn sanitize_settings(mut settings: Settings) -> Settings {
    settings.version = FILE_VERSION;
    settings.background_color = normalize_color(&settings.background_color);
    let style = settings.label_style.trim().to_ascii_lowercase();
    settings.label_style = if TASK_LABEL_STYLES.contains(&style.as_str()) {
        style
    } else {
        DEFAULT_LABEL_STYLE.to_string()
    };
    settings.opacity = settings.opacity.clamp(0.2, 1.0);
    settings.passthrough_opacity = settings.passthrough_opacity.clamp(0.05, 0.9);
    settings.size.width = settings.size.width.clamp(MIN_WIDTH, 4000);
    settings.size.height = settings.size.height.clamp(MIN_HEIGHT, 4000);
    if settings.size.width == 0 && settings.size.height == 0 {
        settings.size.width = DEFAULT_WIDTH;
        settings.size.height = DEFAULT_HEIGHT;
    }
    let toggle = settings.shortcuts.toggle_passthrough.trim();
    if toggle.is_empty() {
        settings.shortcuts.toggle_passthrough = DEFAULT_TOGGLE_PASSTHROUGH_SHORTCUT.to_string();
    } else if toggle != settings.shortcuts.toggle_passthrough {
        settings.shortcuts.toggle_passthrough = toggle.to_string();
    }
    let new_task = settings.shortcuts.new_task.trim();
    if new_task.is_empty() {
        settings.shortcuts.new_task = DEFAULT_NEW_TASK_SHORTCUT.to_string();
    } else if new_task != settings.shortcuts.new_task {
        settings.shortcuts.new_task = new_task.to_string();
    }
    settings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Position;

    fn task(id: &str, text: &str) -> Task {
        Task {
            id: id.to_string(),
            text: text.to_string(),
            completed: false,
            created_at: 1,
            updated_at: 1,
            label: TaskLabel::default(),
        }
    }

    #[test]
    fn task_text_is_trimmed_and_rejects_blank() {
        assert_eq!(validate_task_text("  买菜  ").unwrap(), "买菜");
        assert!(validate_task_text("   ").is_err());
        assert!(validate_task_text(&"字".repeat(MAX_TEXT_CHARS + 1)).is_err());
        assert!(validate_task_text(&"字".repeat(MAX_TEXT_CHARS)).is_ok());
    }

    #[test]
    fn tasks_reject_duplicate_and_empty_ids() {
        let dup = vec![task("a", "一"), task("a", "二")];
        assert!(validate_tasks(&dup).is_err());
        let empty_id = vec![task("  ", "一")];
        assert!(validate_tasks(&empty_id).is_err());
    }

    #[test]
    fn normalize_tasks_trims_each_text() {
        let mut second = task("b", "第二条");
        second.label.color = "#AABBCC".to_string();
        let list = vec![task("a", "  第一条 \n"), second];
        let out = normalize_tasks(list).unwrap();
        assert_eq!(out[0].text, "第一条");
        assert_eq!(out[1].text, "第二条");
        assert_eq!(out[0].label.color, TASK_LABEL_COLORS[0]);
        assert_eq!(out[1].label.color, "#aabbcc");
        assert!(!out[0].label.collapsed);
        assert!(!out[0].label.detached);
        assert_eq!(out[0].label.position, None);
    }

    #[test]
    fn new_task_generates_unique_ids() {
        let a = new_task(" 下午三点发周报 ", 1000).unwrap();
        let b = new_task("另一件事", 1000).unwrap();
        assert_eq!(a.text, "下午三点发周报");
        assert_ne!(a.id, b.id);
        assert!(!a.completed);
        assert_eq!(a.created_at, 1000);
        assert_eq!(a.label.color, "");
        assert!(new_task("  ", 1000).is_err());
        assert_eq!(normalize_task_color("not-a-color", 3), TASK_LABEL_COLORS[3]);
    }

    #[test]
    fn reorder_moves_item_and_rejects_out_of_bounds() {
        let mut list = vec![task("a", "一"), task("b", "二"), task("c", "三")];
        reorder_tasks(&mut list, 2, 0).unwrap();
        let ids: Vec<_> = list.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, vec!["c", "a", "b"]);
        assert!(reorder_tasks(&mut list, 0, 9).is_err());
        assert!(reorder_tasks(&mut list, 9, 0).is_err());
    }

    #[test]
    fn settings_defaults_are_valid_and_sane() {
        let s = Settings::default();
        assert!(s.always_on_top);
        assert_eq!(s.background_color, "#fff6c8");
        assert_eq!(s.label_style, "classic");
        assert_eq!(s.opacity, 0.85);
        assert_eq!(s.passthrough_opacity, 0.30);
        assert_eq!(s.size.width, DEFAULT_WIDTH);
        assert_eq!(s.size.height, DEFAULT_HEIGHT);
        assert_eq!(s.shortcuts.toggle_passthrough, "Ctrl+Alt+G");
        assert!(!s.position_set);

        let bad = Settings {
            background_color: "not-a-color".to_string(),
            label_style: "unknown-style".to_string(),
            opacity: 9.0,
            passthrough_opacity: -1.0,
            size: crate::model::Size { width: 10, height: 10 },
            position: Position { x: 1, y: 2 },
            shortcuts: crate::model::Shortcuts {
                toggle_passthrough: "   ".to_string(),
                ..Default::default()
            },
            ..Default::default()
        };
        let clean = sanitize_settings(bad);
        assert_eq!(clean.background_color, "#fff6c8");
        assert_eq!(clean.label_style, "classic");
        assert_eq!(clean.opacity, 1.0);
        assert_eq!(clean.passthrough_opacity, 0.05);
        assert_eq!(clean.size.width, MIN_WIDTH);
        assert_eq!(clean.size.height, MIN_HEIGHT);
        assert_eq!(clean.shortcuts.toggle_passthrough, "Ctrl+Alt+G");
        assert_eq!(clean.position, Position { x: 1, y: 2 });
        assert_eq!(normalize_color(" #A1B2C3 "), "#a1b2c3");
        assert_eq!(normalize_color("#12345"), "#fff6c8");
    }
}
