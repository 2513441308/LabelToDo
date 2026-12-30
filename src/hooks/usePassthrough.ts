import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { logError } from "./logging";

export function usePassthrough(onBeforeEnter?: () => void) {
  const [passthrough, setPassthroughState] = useState(false);
  const beforeEnterRef = useRef(onBeforeEnter);
  beforeEnterRef.current = onBeforeEnter;

  useEffect(() => {
    const unlistenPromise = listen<boolean>("passthrough-changed", (event) => {
      if (event.payload) {
        beforeEnterRef.current?.();
      }
      setPassthroughState(Boolean(event.payload));
    });

    const syncOnFocus = () => {
      invoke<boolean>("get_passthrough")
        .then((val) => setPassthroughState(Boolean(val)))
        .catch((err) => logError("get_passthrough", err));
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
      return result;
    } catch (err) {
      logError("set_passthrough", err);
      return !enabled;
    }
  }, []);

  const togglePassthrough = useCallback(async () => {
    await setPassthrough(!passthrough);
  }, [passthrough, setPassthrough]);

  return { passthrough, setPassthrough, togglePassthrough };
}
