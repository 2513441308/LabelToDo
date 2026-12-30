import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import { useTasks } from "./hooks/useTasks";
import { usePassthrough } from "./hooks/usePassthrough";
import { useWindowSettings } from "./hooks/useWindowSettings";
import { TitleBar } from "./components/TitleBar";
import { TaskList } from "./components/TaskList";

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
    canEdit,
    trayAvailable,
    startupNotice,
    dismissStartupNotice,
    saveError,
    addTask,
    toggleTask,
    updateTaskText,
    removeTask,
    reorderTasks,
    flushSave,
    finishExit,
  } = useTasks();

  const inputRef = useRef<HTMLInputElement | null>(null);
  const composingRef = useRef(false);
  const [draft, setDraft] = useState("");

  const { passthrough, togglePassthrough, error: passthroughError } = usePassthrough(() => {
    finishActiveInput();
    void flushSave();
  });

  const { alwaysOnTop, run: runWindowCommand, error: windowError } = useWindowSettings();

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

  const banner = saveError || passthroughError || windowError || startupNotice;

  return (
    <main
      className={`card${passthrough ? " card-passthrough" : ""}`}
      style={{
        backgroundColor: passthrough
          ? `rgba(18, 22, 30, ${settings?.passthroughOpacity ?? 0.3})`
          : `rgba(28, 32, 40, ${settings?.opacity ?? 0.85})`,
      }}
    >
      <TitleBar
        passthrough={passthrough}
        alwaysOnTop={alwaysOnTop ?? settings?.alwaysOnTop ?? true}
        trayAvailable={trayAvailable}
        taskCount={tasks.length}
        onToggleTop={() => void runWindowCommand("toggle_always_on_top")}
        onTogglePassthrough={() => void togglePassthrough()}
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

      {banner && (
        <div className="notice-bar" role="status">
          <span className="notice-text">{banner}</span>
          {banner === startupNotice && (
            <button type="button" className="notice-close" onClick={dismissStartupNotice}>
              ×
            </button>
          )}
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
    </main>
  );
}
