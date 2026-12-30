import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export function useWindowSettings() {
  const [alwaysOnTop, setAlwaysOnTop] = useState<boolean | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);
  const [settingsError, setSettingsError] = useState<string | null>(null);

  useEffect(() => {
    const subscriptions = [
      listen<boolean>("always-on-top-changed", ({ payload }) => setAlwaysOnTop(payload)),
      listen<string | null>("settings-save-error", ({ payload }) => setSettingsError(payload)),
    ];
    return () => {
      for (const subscription of subscriptions) void subscription.then((stop) => stop());
    };
  }, []);

  const run = useCallback(async (command: string) => {
    try {
      await invoke(command);
      setActionError(null);
    } catch (err) {
      setActionError(String(err));
    }
  }, []);

  const saveAppearance = useCallback(
    async (appearance: { backgroundColor: string; opacity: number; passthroughOpacity: number }) => {
      try {
        await invoke("save_appearance", appearance);
        setActionError(null);
      } catch (err) {
        setActionError(String(err));
      }
    },
    [],
  );

  return { alwaysOnTop, run, saveAppearance, error: actionError || settingsError };
}
