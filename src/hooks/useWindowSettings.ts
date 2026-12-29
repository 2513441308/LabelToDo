import { useCallback, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Settings } from "../types";

export function useWindowSettings(
  settings: Settings | null,
  applySettings: (s: Settings) => void,
) {
  const [actionError, setActionError] = useState<string | null>(null);

  const toggleAlwaysOnTop = useCallback(async () => {
    if (!settings) return;
    const nextEnabled = !settings.alwaysOnTop;
    try {
      await invoke("set_always_on_top", { enabled: nextEnabled });
      applySettings({ ...settings, alwaysOnTop: nextEnabled });
      setActionError(null);
    } catch (err) {
      setActionError(String(err));
    }
  }, [settings, applySettings]);

  const hideToTray = useCallback(async () => {
    try {
      await getCurrentWindow().hide();
    } catch (err) {
      setActionError(String(err));
    }
  }, []);

  return { toggleAlwaysOnTop, hideToTray, actionError, clearActionError: () => setActionError(null) };
}
