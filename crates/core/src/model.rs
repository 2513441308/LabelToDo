//! 领域数据模型与 `user-data/` JSON 文件结构（serde 字段统一 camelCase）。

use serde::{Deserialize, Serialize};

/// 数据文件格式版本号（`todos.json` 与 `settings.json`）。
pub const FILE_VERSION: u32 = 1;

/// 普通态卡片默认背景颜色（淡黄色）。
pub const DEFAULT_BACKGROUND_COLOR: &str = "#fff6c8";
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

fn default_version() -> u32 {
    FILE_VERSION
}

fn default_always_on_top() -> bool {
    true
}

fn default_background_color() -> String {
    DEFAULT_BACKGROUND_COLOR.to_string()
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
    /// 启动阶段的一次性提示（损坏文件备份、快捷键注册失败等）。
    pub startup_notice: Option<String>,
    pub tasks_writable: bool,
    pub tray_available: bool,
}
