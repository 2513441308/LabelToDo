import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export function usePassthrough(onBeforeEnter?: () => void) {
  const [passthrough, setPassthroughState] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const beforeEnterRef = useRef(onBeforeEnter);
  beforeEnterRef.current = onBeforeEnter;

  useEffect(() => {
    const unlistenPromise = listen<boolean>("passthrough-changed", (event) => {
      if (event.payload) {
        beforeEnterRef.current?.();
      }
      setPassthroughState(Boolean(event.payload));
      setError(null);
    });

    const syncOnFocus = () => {
      invoke<boolean>("get_passthrough")
        .then((val) => setPassthroughState(Boolean(val)))
        .catch(() => undefined);
    };
    window.addEventListener("focus", syncOnFocus);
    syncOnFocus();

    return () => {
      window.removeEventListener("focus", syncOnFocus);
      void unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  const setPassthrough = useCallback(async (enabled: boolean): Promise<boolean> => {
    try {
      if (enabled) {
        beforeEnterRef.current?.();
      }
      const result = await invoke<boolean>("set_passthrough", { enabled });
      setPassthroughState(result);
      setError(null);
      return result;
    } catch (err) {
      setError(String(err));
      return !enabled;
    }
  }, []);

  const togglePassthrough = useCallback(async () => {
    await setPassthrough(!passthrough);
  }, [passthrough, setPassthrough]);

  return { passthrough, error, setPassthrough, togglePassthrough };
}
