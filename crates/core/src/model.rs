//! 领域数据模型与 `user-data/` JSON 文件结构（serde 字段统一 camelCase）。

use serde::{Deserialize, Serialize};

/// 数据文件格式版本号（`todos.json` 与 `settings.json`）。
pub const FILE_VERSION: u32 = 1;

/// 普通态卡片默认背景颜色（淡黄色）。
pub const DEFAULT_BACKGROUND_COLOR: &str = "#fff6c8";
/// 任务标签可选样式及默认值。
pub const TASK_LABEL_STYLES: [&str; 6] = ["classic", "slant", "ticket", "ribbon", "folded", "pill"];
pub const DEFAULT_LABEL_STYLE: &str = "classic";
/// 普通态卡片默认背景不透明度。
pub const DEFAULT_OPACITY: f32 = 0.85;
/// 穿透只读态默认背景不透明度。
pub const DEFAULT_PASSTHROUGH_OPACITY: f32 = 0.30;
/// 窗口默认与最小尺寸（物理像素）。
pub const DEFAULT_WIDTH: u32 = 320;
pub const DEFAULT_HEIGHT: u32 = 420;
pub const MIN_WIDTH: u32 = 240;
pub const MIN_HEIGHT: u32 = 240;
/// 窗口默认位置（物理像素）。
pub const DEFAULT_POSITION_X: i32 = 120;
pub const DEFAULT_POSITION_Y: i32 = 120;
/// 默认全局快捷键。
pub const DEFAULT_TOGGLE_PASSTHROUGH_SHORTCUT: &str = "Ctrl+Alt+G";
pub const DEFAULT_NEW_TASK_SHORTCUT: &str = "Ctrl+Alt+N";
/// 任务标签自动分配的调色板（彼此区分度较高的颜色）。
pub const TASK_LABEL_COLORS: [&str; 12] = [
    "#f4c76b", "#8ecae6", "#a7d397", "#f4a6c0", "#c3b1e1", "#f2a65a", "#7fd1c1",
    "#d8a7ff", "#b5c95c", "#f28b82", "#9ecbff", "#d7b377",
];

fn default_version() -> u32 {
    FILE_VERSION
}

fn default_always_on_top() -> bool {
    true
}

fn default_background_color() -> String {
    DEFAULT_BACKGROUND_COLOR.to_string()
}

fn default_label_style() -> String {
    DEFAULT_LABEL_STYLE.to_string()
}

fn default_opacity() -> f32 {
    DEFAULT_OPACITY
}

fn default_passthrough_opacity() -> f32 {
    DEFAULT_PASSTHROUGH_OPACITY
}

fn default_position() -> Position {
    Position {
        x: DEFAULT_POSITION_X,
        y: DEFAULT_POSITION_Y,
    }
}

fn default_size() -> Size {
    Size {
        width: DEFAULT_WIDTH,
        height: DEFAULT_HEIGHT,
    }
}

fn default_toggle_shortcut() -> String {
    DEFAULT_TOGGLE_PASSTHROUGH_SHORTCUT.to_string()
}

fn default_new_task_shortcut() -> String {
    DEFAULT_NEW_TASK_SHORTCUT.to_string()
}

/// 任务标签吸附的屏幕边缘。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DockEdge {
    Left,
    Right,
    Top,
    Bottom,
}

/// 每条待办对应独立桌面标签的持久化状态。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskLabel {
    /// 标签背景颜色（`#rrggbb`）。
    #[serde(default)]
    pub color: String,
    /// 是否已拖出主卡片成为独立桌面标签（`true` 时主卡片列表不显示该任务）。
    #[serde(default)]
    pub detached: bool,
    /// 标签窗口左上角位置（物理像素）。
    #[serde(default)]
    pub position: Option<Position>,
    /// 吸附到的屏幕边缘；未吸附加空。
    #[serde(default)]
    pub dock_edge: Option<DockEdge>,
    /// 是否折叠为只露出的序号头。
    #[serde(default)]
    pub collapsed: bool,
}

/// 单条待办事项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub text: String,
    pub completed: bool,
    /// Unix 毫秒时间戳。
    pub created_at: i64,
    /// Unix 毫秒时间戳。
    pub updated_at: i64,
    #[serde(default)]
    pub label: TaskLabel,
}

/// 窗口左上角位置（物理像素）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

/// 窗口尺寸（物理像素）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

/// 全局快捷键配置（字符串形式，如 `Ctrl+Alt+G`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shortcuts {
    #[serde(default = "default_toggle_shortcut")]
    pub toggle_passthrough: String,
    #[serde(default = "default_new_task_shortcut")]
    pub new_task: String,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            toggle_passthrough: default_toggle_shortcut(),
            new_task: default_new_task_shortcut(),
        }
    }
}

/// 持久化设置（`user-data/settings.json`）。运行时穿透状态不写入此结构。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default = "default_always_on_top")]
    pub always_on_top: bool,
    #[serde(default = "default_background_color")]
    pub background_color: String,
    #[serde(default = "default_label_style")]
    pub label_style: String,
    #[serde(default = "default_opacity")]
    pub opacity: f32,
    #[serde(default = "default_passthrough_opacity")]
    pub passthrough_opacity: f32,
    #[serde(default = "default_position")]
    pub position: Position,
    #[serde(default = "default_size")]
    pub size: Size,
    #[serde(default)]
    pub shortcuts: Shortcuts,
    /// 为 `false` 时启动按主显示器居中定位，不直接采用 `position`。
    #[serde(default)]
    pub position_set: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: FILE_VERSION,
            always_on_top: default_always_on_top(),
            background_color: default_background_color(),
            label_style: default_label_style(),
            opacity: default_opacity(),
            passthrough_opacity: default_passthrough_opacity(),
            position: default_position(),
            size: default_size(),
            shortcuts: Shortcuts::default(),
            position_set: false,
        }
    }
}

/// `user-data/todos.json` 文件封套。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TasksFile {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub tasks: Vec<Task>,
}

impl Default for TasksFile {
    fn default() -> Self {
        Self {
            version: FILE_VERSION,
            tasks: Vec::new(),
        }
    }
}

/// `load_state` IPC 返回值。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadState {
    pub tasks: Vec<Task>,
    pub settings: Settings,
    pub tasks_writable: bool,
    pub tray_available: bool,
}
