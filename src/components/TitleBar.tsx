interface TitleBarProps {
  passthrough: boolean;
  alwaysOnTop: boolean;
  trayAvailable: boolean;
  taskCount: number;
  onToggleTop: () => void;
  onTogglePassthrough: () => void;
  onClose: () => void;
}

export function TitleBar({
  passthrough,
  alwaysOnTop,
  trayAvailable,
  taskCount,
  onToggleTop,
  onTogglePassthrough,
  onClose,
}: TitleBarProps) {
  return (
    <header
      className={`titlebar${passthrough ? " titlebar-passthrough" : ""}`}
      data-tauri-drag-region
    >
      <div className="titlebar-brand" data-tauri-drag-region>
        <span className="brand-dot" data-tauri-drag-region />
        <span data-tauri-drag-region>待办</span>
        <span className="task-badge">{taskCount}</span>
      </div>
      {!passthrough && (
        <div className="titlebar-actions">
          <button
            type="button"
            className={`icon-btn${alwaysOnTop ? " active" : ""}`}
            title={alwaysOnTop ? "取消窗口置顶" : "窗口置顶"}
            aria-label={alwaysOnTop ? "取消窗口置顶" : "窗口置顶"}
            onClick={onToggleTop}
          >
            {alwaysOnTop ? "📌" : "📍"}
          </button>
          <button
            type="button"
            className="icon-btn"
            title="进入半透明穿透只读（快捷键 Ctrl+Alt+G）"
            aria-label="进入穿透模式"
            onClick={onTogglePassthrough}
            disabled={!trayAvailable}
          >
            👁
          </button>
          <button
            type="button"
            className="icon-btn"
            title={trayAvailable ? "隐藏到系统托盘（彻底退出请右键托盘图标）" : "退出 LabelToDo"}
            aria-label={trayAvailable ? "隐藏到托盘" : "退出 LabelToDo"}
            onClick={onClose}
          >
            ✕
          </button>
        </div>
      )}
    </header>
  );
}
