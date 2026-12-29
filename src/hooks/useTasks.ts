import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { LoadStateResult, Settings, Task } from "../types";
import { buildTask, normalizeTaskText, reorderByIds } from "../utils";

const SAVE_DEBOUNCE_MS = 300;

export function useTasks() {
  const [tasks, setTasks] = useState<Task[]>([]);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [startupNotice, setStartupNotice] = useState<string | null>(null);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [loaded, setLoaded] = useState(false);

  const tasksRef = useRef<Task[]>([]);
  const dirtyRef = useRef(false);
  const timerRef = useRef<number | null>(null);
  const savingChainRef = useRef<Promise<void>>(Promise.resolve());

  tasksRef.current = tasks;

  const persistNow = useCallback(async (snapshot: Task[]) => {
    try {
      await invoke("save_tasks", { tasks: snapshot });
      // 若保存期间又有新修改（dirty 仍为 true），由后续定时器继续保存
      setSaveError(null);
    } catch (err) {
      dirtyRef.current = true;
      setSaveError(String(err));
      throw err;
    }
  }, []);

  const flushSave = useCallback(async (): Promise<void> => {
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
    const run = async () => {
      if (!dirtyRef.current) return;
      dirtyRef.current = false;
      try {
        await persistNow(tasksRef.current);
      } catch {
        // saveError 已在 persistNow 中更新，保留内存数据
      }
    };
    savingChainRef.current = savingChainRef.current.then(run, run);
    return savingChainRef.current;
  }, [persistNow]);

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
      tasksRef.current = next;
      setTasks(next);
      scheduleSave();
    },
    [scheduleSave],
  );

  useEffect(() => {
    let cancelled = false;
    invoke<LoadStateResult>("load_state")
      .then((res) => {
        if (cancelled) return;
        tasksRef.current = res.tasks;
        setTasks(res.tasks);
        setSettings(res.settings);
        setStartupNotice(res.startupNotice);
        setLoaded(true);
      })
      .catch((err) => {
        if (cancelled) return;
        setSaveError(`初始化加载失败：${String(err)}`);
        setLoaded(true);
      });

    const unlistenPromise = listen("flush-before-exit", () => {
      if (dirtyRef.current) {
        void invoke("save_tasks", { tasks: tasksRef.current }).catch(() => undefined);
      }
    });

    return () => {
      cancelled = true;
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
        timerRef.current = null;
      }
      void unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  const addTask = useCallback(
    (raw: string): boolean => {
      const task = buildTask(raw);
      if (!task) return false;
      commitTasks([task, ...tasksRef.current]);
      return true;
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
      commitTasks(
        tasksRef.current.map((t) =>
          t.id === id && t.text !== normalized ? { ...t, text: normalized, updatedAt: now } : t,
        ),
      );
      return true;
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

  const applySettings = useCallback((next: Settings) => {
    setSettings(next);
  }, []);

  return {
    tasks,
    settings,
    applySettings,
    startupNotice,
    dismissStartupNotice: () => setStartupNotice(null),
    saveError,
    loaded,
    addTask,
    toggleTask,
    updateTaskText,
    removeTask,
    reorderTasks,
    flushSave,
  };
}
