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
    async (appearance: { backgroundColor: string; opacity: number; passthroughOpacity: number }) => {
      try {
        await invoke("save_appearance", appearance);
      } catch (err) {
        logError("save_appearance", err);
      }
    },
    [],
  );

  return { alwaysOnTop, run, saveAppearance };
}
