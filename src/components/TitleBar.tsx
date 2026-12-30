import appIcon from "../../src-tauri/icons/64x64.png";

interface TitleBarProps {
  passthrough: boolean;
  alwaysOnTop: boolean;
  trayAvailable: boolean;
  taskCount: number;
  onOpenSettings: () => void;
  onToggleTop: () => void;
  onTogglePassthrough: () => void;
  onMinimize: () => void;
  onClose: () => void;
}

export function TitleBar({
  passthrough,
  alwaysOnTop,
  trayAvailable,
  taskCount,
  onOpenSettings,
  onToggleTop,
  onTogglePassthrough,
  onMinimize,
  onClose,
}: TitleBarProps) {
  return (
    <header
      className={`titlebar${passthrough ? " titlebar-passthrough" : ""}`}
      data-tauri-drag-region
    >
      <div className="titlebar-brand" data-tauri-drag-region>
        <img className="brand-icon" src={appIcon} alt="" aria-hidden="true" draggable={false} />
        <span data-tauri-drag-region>待办</span>
        <span className="task-badge">{taskCount}</span>
      </div>
      {!passthrough && (
        <div className="titlebar-actions">
          <button
            type="button"
            className="icon-btn"
            title="设置"
            aria-label="打开设置"
            onClick={onOpenSettings}
          >
            ⚙
          </button>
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
            title="最小化为贴边大标签"
            aria-label="最小化为贴边标签"
            onClick={onMinimize}
          >
            −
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
