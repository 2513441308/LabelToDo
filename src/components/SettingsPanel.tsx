import { useEffect } from "react";
import type { Settings, TaskLabelStyle } from "../types";
import { TASK_LABEL_COLORS, normalizeHexColor } from "../utils";
import { LABEL_STYLE_OPTIONS, TagShape } from "./TagShape";

export type AppearancePatch = Partial<
  Pick<Settings, "backgroundColor" | "opacity" | "passthroughOpacity" | "labelStyle">
>;

const COLOR_PRESETS = [
  { color: "#fff6c8", label: "淡黄" },
  { color: "#dbeafe", label: "浅蓝" },
  { color: "#dcfce7", label: "浅绿" },
  { color: "#fce7f3", label: "浅粉" },
  { color: "#ede9fe", label: "浅紫" },
  { color: "#1f2430", label: "深色" },
];

interface SettingsPanelProps {
  settings: Settings;
  alwaysOnTop: boolean;
  onPreviewAppearance: (patch: AppearancePatch) => void;
  onCommitAppearance: (patch: AppearancePatch) => void;
  onToggleTop: () => void;
  onReset: () => void;
  onExportTasks: () => void;
  onExportLogs: () => void;
  onClose: () => void;
}

export function SettingsPanel({
  settings,
  alwaysOnTop,
  onPreviewAppearance,
  onCommitAppearance,
  onToggleTop,
  onReset,
  onExportTasks,
  onExportLogs,
  onClose,
}: SettingsPanelProps) {
  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [onClose]);

  const color = normalizeHexColor(settings.backgroundColor);
  const opacityPercent = Math.round(settings.opacity * 100);
  const passthroughPercent = Math.round(settings.passthroughOpacity * 100);

  return (
    <div
      className="settings-overlay"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <section
        className="settings-panel"
        role="dialog"
        aria-modal="true"
        aria-label="设置"
        onMouseDown={(event) => event.stopPropagation()}
      >
        <header className="settings-header">
          <h2>设置</h2>
          <button type="button" className="icon-btn settings-close" title="关闭" aria-label="关闭设置" onClick={onClose}>
            ✕
          </button>
        </header>
        <div className="settings-body">
          <div className="settings-field">
            <span className="settings-label">界面颜色</span>
            <div className="color-presets">
              {COLOR_PRESETS.map((preset) => (
                <button
                  key={preset.color}
                  type="button"
                  className={`color-swatch${color === preset.color ? " active" : ""}`}
                  style={{ backgroundColor: preset.color }}
                  title={preset.label}
                  aria-label={`预设颜色：${preset.label}`}
                  aria-pressed={color === preset.color}
                  onClick={() => onCommitAppearance({ backgroundColor: preset.color })}
                />
              ))}
            </div>
            <label className="color-custom">
              <span>自定义颜色</span>
              <input
                type="color"
                value={color}
                aria-label="自定义界面颜色"
                onInput={(event) => onPreviewAppearance({ backgroundColor: event.currentTarget.value })}
                onChange={(event) => onCommitAppearance({ backgroundColor: event.currentTarget.value })}
              />
              <code>{color}</code>
            </label>
          </div>

          <label className="settings-field">
            <span className="settings-label">
              普通态背景不透明度 <strong>{opacityPercent}%</strong>
            </span>
            <input
              type="range"
              min={0.2}
              max={1}
              step={0.05}
              value={settings.opacity}
              aria-label="普通态背景不透明度"
              onInput={(event) => onPreviewAppearance({ opacity: Number(event.currentTarget.value) })}
              onChange={(event) => onCommitAppearance({ opacity: Number(event.currentTarget.value) })}
            />
          </label>

          <label className="settings-field">
            <span className="settings-label">
              穿透态背景不透明度 <strong>{passthroughPercent}%</strong>
            </span>
            <input
              type="range"
              min={0.05}
              max={0.9}
              step={0.05}
              value={settings.passthroughOpacity}
              aria-label="穿透态背景不透明度"
              onInput={(event) => onPreviewAppearance({ passthroughOpacity: Number(event.currentTarget.value) })}
              onChange={(event) => onCommitAppearance({ passthroughOpacity: Number(event.currentTarget.value) })}
            />
          </label>

          <div className="settings-field">
            <span className="settings-label">标签样式</span>
            <div className="style-grid">
              {LABEL_STYLE_OPTIONS.map((option, index) => {
                const active = settings.labelStyle === option.id;
                return (
                  <button
                    key={option.id}
                    type="button"
                    className={`style-option${active ? " active" : ""}`}
                    title={option.label}
                    aria-label={`标签样式：${option.label}`}
                    aria-pressed={active}
                    onClick={() => onCommitAppearance({ labelStyle: option.id as TaskLabelStyle })}
                  >
                    <TagShape
                      styleName={option.id}
                      fill={TASK_LABEL_COLORS[index % TASK_LABEL_COLORS.length]}
                      className="style-preview"
                    />
                    <span className="style-option-label">{option.label}</span>
                  </button>
                );
              })}
            </div>
          </div>

          <label className="settings-field checkbox-field">
            <input type="checkbox" checked={alwaysOnTop} onChange={onToggleTop} />
            <span>窗口置顶</span>
          </label>

          <div className="settings-field">
            <span className="settings-label">数据与日志</span>
            <div className="settings-export-row">
              <button type="button" className="settings-reset" onClick={onExportTasks}>
                待办另存为…
              </button>
              <button type="button" className="settings-reset" onClick={onExportLogs}>
                日志另存为…
              </button>
            </div>
          </div>

          <div className="settings-actions">
            <button type="button" className="settings-reset" onClick={onReset}>
              恢复默认外观
            </button>
          </div>
        </div>
      </section>
    </div>
  );
}
