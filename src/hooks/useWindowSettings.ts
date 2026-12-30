import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { logError } from "./logging";

export function useWindowSettings() {
  const [alwaysOnTop, setAlwaysOnTop] = useState<boolean | null>(null);

  useEffect(() => {
    const subscription = listen<boolean>("always-on-top-changed", ({ payload }) => setAlwaysOnTop(payload));
    return () => {
      void subscription.then((stop) => stop());
    };
  }, []);

  const run = useCallback(async (command: string) => {
    try {
      await invoke(command);
    } catch (err) {
      logError(command, err);
    }
  }, []);

  const saveAppearance = useCallback(
    async (appearance: {
      backgroundColor: string;
      opacity: number;
      passthroughOpacity: number;
      labelStyle: string;
    }) => {
      try {
        await invoke("save_appearance", appearance);
      } catch (err) {
        logError("save_appearance", err);
      }
    },
    [],
  );

  const exportTasks = useCallback(async () => {
    try {
      await invoke<string | null>("export_tasks_save_as");
    } catch (err) {
      logError("export_tasks_save_as", err);
    }
  }, []);

  const exportLogs = useCallback(async () => {
    try {
      await invoke<string | null>("export_logs_save_as");
    } catch (err) {
      logError("export_logs_save_as", err);
    }
  }, []);

  return { alwaysOnTop, run, saveAppearance, exportTasks, exportLogs };
}
