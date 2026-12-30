import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { LoadStateResult, Settings, Task } from "../types";
import { buildTask, normalizeTaskText, pickTaskColor, reorderByIds } from "../utils";
import { logError } from "./logging";

const SAVE_DEBOUNCE_MS = 300;

export function useTasks() {
  const [tasks, setTasks] = useState<Task[]>([]);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [canEdit, setCanEdit] = useState(false);
  const [trayAvailable, setTrayAvailable] = useState(true);

  const tasksRef = useRef<Task[]>([]);
  const dirtyRef = useRef(false);
  const timerRef = useRef<number | null>(null);
  const savingChainRef = useRef(Promise.resolve(true));
  const exitingRef = useRef(false);

  const flushSave = useCallback(() => {
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
    const run = async () => {
      if (!dirtyRef.current) return true;
      dirtyRef.current = false;
      try {
        await invoke("save_tasks", { tasks: tasksRef.current });
        return true;
      } catch (err) {
        dirtyRef.current = true;
        logError("save_tasks", err);
        return false;
      }
    };
    savingChainRef.current = savingChainRef.current.then(run);
    return savingChainRef.current;
  }, []);

  const finishExit = useCallback(async () => {
    if (exitingRef.current) return;
    exitingRef.current = true;
    const saved = await flushSave();
    try {
      await invoke("finish_exit", { saved });
      if (saved) return;
    } catch (err) {
      logError("finish_exit", err);
    }
    exitingRef.current = false;
  }, [flushSave]);

  const scheduleSave = useCallback(() => {
    dirtyRef.current = true;
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
    }
    timerRef.current = window.setTimeout(() => {
      timerRef.current = null;
      void flushSave();
    }, SAVE_DEBOUNCE_MS);
  }, [flushSave]);

  const commitTasks = useCallback(
    (next: Task[]) => {
      if (!canEdit || exitingRef.current) return false;
      if (next !== tasksRef.current) {
        tasksRef.current = next;
        setTasks(next);
        scheduleSave();
      }
      return true;
    },
    [canEdit, scheduleSave],
  );

  useEffect(() => {
    let cancelled = false;
    invoke<LoadStateResult>("load_state")
      .then((res) => {
        if (cancelled) return;
        tasksRef.current = res.tasks;
        setTasks(res.tasks);
        setSettings(res.settings);
        setCanEdit(res.tasksWritable);
        setTrayAvailable(res.trayAvailable);
      })
      .catch((err) => {
        if (cancelled) return;
        logError("load_state", err);
      });

    const unlistenTasks = listen<Task[]>("tasks-updated", (event) => {
      if (cancelled) return;
      const incoming = event.payload;
      if (dirtyRef.current) {
        // 本地有未保存修改时，只合并后端管理的标签状态，避免覆盖文本/顺序
        const labels = new Map(incoming.map((task) => [task.id, task.label]));
        const merged = tasksRef.current.map((task) => ({
          ...task,
          label: labels.get(task.id) ?? task.label,
        }));
        tasksRef.current = merged;
        setTasks(merged);
      } else {
        tasksRef.current = incoming;
        setTasks(incoming);
      }
    });

    return () => {
      cancelled = true;
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
        timerRef.current = null;
      }
      void unlistenTasks.then((unlisten) => unlisten());
    };
  }, []);

  const addTask = useCallback(
    (raw: string): boolean => {
      const task = buildTask(raw, pickTaskColor(tasksRef.current));
      if (!task) return false;
      return commitTasks([task, ...tasksRef.current]);
    },
    [commitTasks],
  );

  const toggleTask = useCallback(
    (id: string) => {
      const now = Date.now();
      commitTasks(
        tasksRef.current.map((t) =>
          t.id === id ? { ...t, completed: !t.completed, updatedAt: now } : t,
        ),
      );
    },
    [commitTasks],
  );

  const updateTaskText = useCallback(
    (id: string, raw: string): boolean => {
      const normalized = normalizeTaskText(raw);
      if (!normalized) return false;
      const now = Date.now();
      if (tasksRef.current.find((t) => t.id === id)?.text === normalized) return true;
      return commitTasks(
        tasksRef.current.map((t) =>
          t.id === id ? { ...t, text: normalized, updatedAt: now } : t,
        ),
      );
    },
    [commitTasks],
  );

  const removeTask = useCallback(
    (id: string) => {
      commitTasks(tasksRef.current.filter((t) => t.id !== id));
    },
    [commitTasks],
  );

  const reorderTasks = useCallback(
    (activeId: string, overId: string) => {
      commitTasks(reorderByIds(tasksRef.current, activeId, overId));
    },
    [commitTasks],
  );

  const detachTask = useCallback(
    (id: string, origin?: { x: number; y: number; width: number; height: number }) => {
      const previous = tasksRef.current;
      const next = previous.map((task) =>
        task.id === id
          ? {
              ...task,
              label: { ...task.label, detached: true, position: null, dockEdge: null, collapsed: false },
            }
          : task,
      );
      tasksRef.current = next;
      setTasks(next);
      void invoke("detach_task_label", {
        taskId: id,
        originX: origin?.x ?? null,
        originY: origin?.y ?? null,
        originWidth: origin?.width ?? null,
        originHeight: origin?.height ?? null,
      })
        .then(() => {
          // 后端会持久化位置并创建独立标签窗口，随后以 tasks-updated 同步真实位置
        })
        .catch((err) => {
          logError("detach_task_label", err);
          tasksRef.current = previous;
          setTasks(previous);
        });
    },
    [],
  );

  const changeTaskColor = useCallback((id: string, color: string) => {
    const previous = tasksRef.current;
    const next = previous.map((task) =>
      task.id === id ? { ...task, label: { ...task.label, color } } : task,
    );
    tasksRef.current = next;
    setTasks(next);
    void invoke("set_task_color", { taskId: id, color }).catch((err) => {
      logError("set_task_color", err);
      tasksRef.current = previous;
      setTasks(previous);
    });
  }, []);

  const applySettings = useCallback((next: Settings) => {
    setSettings(next);
  }, []);

  return {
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
    detachTask,
    flushSave,
    finishExit,
  };
}
