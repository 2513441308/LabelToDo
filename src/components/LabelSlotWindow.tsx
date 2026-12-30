import { useEffect, useLayoutEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { logError } from "../hooks/logging";
import type { Settings, Task } from "../types";
import { TaskLabelWindow } from "./TaskLabelWindow";
import type { LabelView } from "./TaskLabelWindow";

interface LabelWindowState {
  taskId: string | null;
  view: LabelView | null;
  previewGeneration: number | null;
}

export function LabelSlotWindow({ windowLabel }: { windowLabel: string }) {
  const [state, setState] = useState<LabelWindowState | null>(null);
  const generation = state?.previewGeneration;

  useLayoutEffect(() => {
    if (generation != null) {
      void invoke("drag_preview_ready", { generation }).catch((err) => logError("drag_preview_ready", err));
    }
  }, [generation]);

  useEffect(() => {
    let cancelled = false;
    let revision = 0;
    const subscriptions = [
      listen<LabelWindowState>("label-window-state", ({ payload }) => {
        if (cancelled) return;
        revision++;
        setState(payload);
      }, { target: windowLabel }),
      listen<Task[]>("tasks-updated", ({ payload }) => {
        if (cancelled) return;
        setState((current) => {
          if (!current?.taskId || !current.view) return current;
          const index = payload.findIndex(({ id }) => id === current.taskId);
          if (index < 0 || !payload[index].label.detached) return current;
          return { ...current, view: { ...current.view, task: payload[index], index: index + 1 } };
        });
      }),
      listen<Settings>("settings-updated", ({ payload }) => {
        if (cancelled) return;
        setState((current) => current?.view
          ? { ...current, view: { ...current.view, styleName: payload.labelStyle } }
          : current);
      }),
    ];
    void Promise.all(subscriptions).then(async () => {
      if (cancelled || revision !== 0) return;
      const initial = await invoke<LabelWindowState>("get_label_window_state");
      if (!cancelled && revision === 0) setState(initial);
    }).catch((err) => logError("label_window_state", err));

    return () => {
      cancelled = true;
      for (const subscription of subscriptions) {
        void subscription.then((unlisten) => unlisten(), () => undefined);
      }
    };
  }, [windowLabel]);

  if (!state?.view) return null;
  return <TaskLabelWindow view={state.view} preview={!state.taskId} />;
}
