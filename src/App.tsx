import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import { useTasks } from "./hooks/useTasks";
import { usePassthrough } from "./hooks/usePassthrough";
import { useWindowSettings } from "./hooks/useWindowSettings";
import { TitleBar } from "./components/TitleBar";
import { TaskList } from "./components/TaskList";
import { SettingsPanel } from "./components/SettingsPanel";
import type { AppearancePatch } from "./components/SettingsPanel";
import type { Settings } from "./types";
import {
  DEFAULT_BACKGROUND_COLOR,
  DEFAULT_OPACITY,
  DEFAULT_PASSTHROUGH_OPACITY,
  hexToRgba,
  normalizeHexColor,
  themeForColor,
} from "./utils";

type Direction = "East" | "North" | "NorthEast" | "NorthWest" | "South" | "SouthEast" | "SouthWest" | "West";

function finishActiveInput() {
  if (document.activeElement instanceof HTMLInputElement) document.activeElement.blur();
}

const RESIZE_HANDLES: Array<{ dir: Direction; cls: string }> = [
  { dir: "East", cls: "resize-e" },
  { dir: "South", cls: "resize-s" },
  { dir: "West", cls: "resize-w" },
  { dir: "SouthEast", cls: "resize-se" },
];

export default function App() {
  const {
    tasks,
    settings,
    applySettings,
    canEdit,
    trayAvailable,
    addTask,
    toggleTask,
    updateTaskText,
    removeTask,
    reorderTasks,
    changeTaskColor,
    flushSave,
    finishExit,
  } = useTasks();

  const inputRef = useRef<HTMLInputElement | null>(null);
  const composingRef = useRef(false);
  const settingsRef = useRef<Settings | null>(null);
  settingsRef.current = settings;
  const [draft, setDraft] = useState("");
  const [settingsOpen, setSettingsOpen] = useState(false);

  const { passthrough, togglePassthrough } = usePassthrough(() => {
    finishActiveInput();
    void flushSave();
  });

  const { alwaysOnTop, panelCollapsed, run: runWindowCommand, saveAppearance, exportTasks, exportLogs } =
    useWindowSettings();

  useEffect(() => {
    if (passthrough) setSettingsOpen(false);
  }, [passthrough]);

  const previewAppearance = useCallback(
    (patch: AppearancePatch) => {
      const current = settingsRef.current;
      if (current) applySettings({ ...current, ...patch });
    },
    [applySettings],
  );

  const commitAppearance = useCallback(
    (patch: AppearancePatch) => {
      const current = settingsRef.current;
      if (!current) return;
      const next = { ...current, ...patch };
      applySettings(next);
      void saveAppearance({
        backgroundColor: next.backgroundColor,
        opacity: next.opacity,
        passthroughOpacity: next.passthroughOpacity,
        labelStyle: next.labelStyle,
      });
    },
    [applySettings, saveAppearance],
  );

  const resetAppearance = useCallback(() => {
    commitAppearance({
      backgroundColor: DEFAULT_BACKGROUND_COLOR,
      opacity: DEFAULT_OPACITY,
      passthroughOpacity: DEFAULT_PASSTHROUGH_OPACITY,
      labelStyle: "classic",
    });
  }, [commitAppearance]);

  useEffect(() => {
    const subscription = listen("exit-requested", () => {
      finishActiveInput();
      void finishExit();
    });
    return () => {
      void subscription.then((stop) => stop());
    };
  }, [finishExit]);

  // Ctrl+Alt+N（含穿透态自动退出穿透后聚焦输入框）由后端 emit 触发
  useEffect(() => {
    const unlistenPromise = listen("new-task-requested", () => {
      setSettingsOpen(false);
      window.setTimeout(() => inputRef.current?.focus(), 80);
    });
    return () => {
      void unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  const submitNew = useCallback(() => {
    if (composingRef.current) return;
    if (addTask(draft)) {
      setDraft("");
    }
  }, [addTask, draft]);

  const handleNewKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.nativeEvent.isComposing || composingRef.current || e.keyCode === 229) return;
    if (e.key === "Enter") {
      e.preventDefault();
      submitNew();
    } else if (e.key === "Escape") {
      setDraft("");
      e.currentTarget.blur();
    }
  };

  const startResize = (dir: Direction) => (e: React.MouseEvent) => {
    e.preventDefault();
    e.stopPropagation();
    void getCurrentWindow().startResizeDragging(dir).catch(() => undefined);
  };

  const handleClose = () => {
    finishActiveInput();
    if (trayAvailable) void flushSave();
    void runWindowCommand("close_card");
  };

  const handleMinimize = () => {
    finishActiveInput();
    setSettingsOpen(false);
    void runWindowCommand("collapse_main_panel");
  };

  const backgroundColor = normalizeHexColor(settings?.backgroundColor ?? DEFAULT_BACKGROUND_COLOR);
  const opacity = passthrough
    ? settings?.passthroughOpacity ?? DEFAULT_PASSTHROUGH_OPACITY
    : settings?.opacity ?? DEFAULT_OPACITY;
  const theme = themeForColor(backgroundColor);

  if (panelCollapsed) {
    return (
      <main
        className={`card theme-${theme} panel-tab-card`}
        style={{ backgroundColor: hexToRgba(backgroundColor, Math.max(opacity, 0.9)) }}
      >
        <button
          type="button"
          className="panel-tab-button"
          title="点击展开待办面板"
          aria-label="展开待办面板"
          onClick={() => void runWindowCommand("expand_main_panel")}
        >
          待办 {tasks.length}
        </button>
      </main>
    );
  }

  return (
    <main
      className={`card theme-${theme}${passthrough ? " card-passthrough" : ""}`}
      style={{ backgroundColor: hexToRgba(backgroundColor, opacity) }}
    >
      <TitleBar
        passthrough={passthrough}
        alwaysOnTop={alwaysOnTop ?? settings?.alwaysOnTop ?? true}
        trayAvailable={trayAvailable}
        taskCount={tasks.length}
        onOpenSettings={() => {
          finishActiveInput();
          setSettingsOpen(true);
        }}
        onToggleTop={() => void runWindowCommand("toggle_always_on_top")}
        onTogglePassthrough={() => void togglePassthrough()}
        onMinimize={handleMinimize}
        onClose={handleClose}
      />

      {!passthrough && (
        <div className="composer">
          <input
            ref={inputRef}
            className="composer-input"
            placeholder="接下来要做什么？回车添加"
            value={draft}
            maxLength={2000}
            disabled={!canEdit}
            onChange={(e) => setDraft(e.target.value)}
            onCompositionStart={() => {
              composingRef.current = true;
            }}
            onCompositionEnd={() => {
              window.setTimeout(() => {
                composingRef.current = false;
              }, 0);
            }}
            onKeyDown={handleNewKeyDown}
          />
          <button type="button" className="add-btn" disabled={!canEdit || !draft.trim()} onClick={submitNew}>
            添加
          </button>
        </div>
      )}

      <div className="list-container">
        <TaskList
          tasks={tasks}
          passthrough={passthrough || !canEdit}
          onToggle={toggleTask}
          onSaveText={updateTaskText}
          onRemove={removeTask}
          onReorder={reorderTasks}
          onChangeColor={changeTaskColor}
        />
      </div>

      {!passthrough && (
        <footer className="statusbar">
          <span>Ctrl+Alt+G 穿透只读</span>
          <span>Ctrl+Alt+N 新建</span>
        </footer>
      )}

      {!passthrough &&
        RESIZE_HANDLES.map(({ dir, cls }) => (
          <div key={dir} className={`resize-handle ${cls}`} onMouseDown={startResize(dir)} />
        ))}

      {settingsOpen && !passthrough && settings && (
        <SettingsPanel
          settings={settings}
          alwaysOnTop={alwaysOnTop ?? settings.alwaysOnTop}
          onPreviewAppearance={previewAppearance}
          onCommitAppearance={commitAppearance}
          onToggleTop={() => void runWindowCommand("toggle_always_on_top")}
          onReset={resetAppearance}
          onExportTasks={() => void exportTasks()}
          onExportLogs={() => void exportLogs()}
          onClose={() => setSettingsOpen(false)}
        />
      )}
    </main>
  );
}
