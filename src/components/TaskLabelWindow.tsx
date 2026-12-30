import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { DockEdge, LoadStateResult, Settings, Task } from "../types";
import { hexToRgba, normalizeLabelColor, themeForColor } from "../utils";
import { logError } from "../hooks/logging";
import { TagShape } from "./TagShape";

const DOCK_PATHS: Record<DockEdge, { viewBox: string; d: string }> = {
  top: {
    viewBox: "0 0 46 54",
    d: "M0 0 H46 V36 Q46 39 43 40.5 L23 54 L3 40.5 Q0 39 0 36 Z",
  },
  bottom: {
    viewBox: "0 0 46 54",
    d: "M0 54 H46 V18 Q46 15 43 13.5 L23 0 L3 13.5 Q0 15 0 18 Z",
  },
  left: {
    viewBox: "0 0 54 46",
    d: "M0 0 H36 Q39 0 40.5 3 L54 23 L40.5 43 Q39 46 36 46 H0 Z",
  },
  right: {
    viewBox: "0 0 54 46",
    d: "M54 0 H18 Q15 0 13.5 3 L0 23 L13.5 43 Q15 46 18 46 H54 Z",
  },
};

function DockShape({ edge, fill }: { edge: DockEdge; fill: string }) {
  const path = DOCK_PATHS[edge] ?? DOCK_PATHS.right;
  return (
    <svg
      className="task-label-dock-shape"
      viewBox={path.viewBox}
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <path d={path.d} fill={fill} />
    </svg>
  );
}

export function TaskLabelWindow({ taskId }: { taskId: string }) {
  const [tasks, setTasks] = useState<Task[]>([]);
  const [settings, setSettings] = useState<Settings | null>(null);

  useEffect(() => {
    let cancelled = false;
    invoke<LoadStateResult>("load_state")
      .then((res) => {
        if (cancelled) return;
        setTasks(res.tasks);
        setSettings(res.settings);
      })
      .catch((err) => logError("label_window_load", err));
    const subscriptions = [
      listen<Task[]>("tasks-updated", (event) => {
        if (!cancelled) setTasks(event.payload);
      }),
      listen<Settings>("settings-updated", (event) => {
        if (!cancelled) setSettings(event.payload);
      }),
    ];
    return () => {
      cancelled = true;
      for (const subscription of subscriptions) {
        void subscription.then((unlisten) => unlisten());
      }
    };
  }, []);

  const index = tasks.findIndex((task) => task.id === taskId);
  const task = index >= 0 ? tasks[index] : null;

  const expand = useCallback(() => {
    void invoke("expand_task_label", { taskId }).catch((err) => logError("expand_task_label", err));
  }, [taskId]);

  const collapse = useCallback(() => {
    void invoke("collapse_task_label", { taskId }).catch((err) => logError("collapse_task_label", err));
  }, [taskId]);

  const attach = useCallback(() => {
    void invoke("attach_task_label", { taskId }).catch((err) => logError("attach_task_label", err));
  }, [taskId]);

  const changeColor = useCallback(
    (color: string) => {
      void invoke("set_task_color", { taskId, color }).catch((err) => logError("set_task_color", err));
    },
    [taskId],
  );

  if (!task) return null;

  const color = normalizeLabelColor(task.label?.color);
  const theme = themeForColor(color);
  const collapsed = task.label?.collapsed ?? false;
  const labelStyle = settings?.labelStyle ?? "classic";

  if (collapsed) {
    const edge = task.label?.dockEdge ?? "right";
    return (
      <main
        className={`task-label task-label-collapsed dock-${edge} style-${labelStyle} theme-${theme}`}
        data-task-id={taskId}
        title="单击展开任务标签"
        onClick={expand}
      >
        <DockShape edge={edge} fill={color} />
        <span className="task-label-index">{index + 1}</span>
      </main>
    );
  }

  return (
    <main
      className={`task-label task-label-expanded style-${labelStyle} theme-${theme}`}
      data-task-id={taskId}
      title="按住拖动；拖到屏幕边缘自动吸附折叠；拖回主卡片恢复列表"
      onMouseDown={(event) => {
        if (event.button === 0 && !(event.target as HTMLElement).closest("button,input")) {
          void getCurrentWindow().startDragging().catch((err) => logError("label_drag", err));
        }
      }}
    >
       <TagShape styleName={labelStyle} fill={hexToRgba(color, 0.95)} className="task-label-shape" />
       <span className="task-label-index">{index + 1}</span>
       <span className={`task-label-text${task.completed ? " done" : ""}`}>{task.text}</span>
       <input
         type="color"
         className="task-label-color"
         value={color}
         title="修改标签颜色"
         aria-label="修改标签颜色"
         onMouseDown={(event) => event.stopPropagation()}
         onChange={(event) => changeColor(event.currentTarget.value)}
       />
       <button
         type="button"
         className="task-label-return"
         title="移回主卡片列表"
         aria-label="移回主卡片"
         onMouseDown={(event) => event.stopPropagation()}
         onClick={attach}
       >
         ↩
       </button>
       <button
         type="button"
         className="task-label-collapse"
         title="吸附到最近屏幕边缘并折叠"
         aria-label="折叠任务标签"
         onMouseDown={(event) => event.stopPropagation()}
         onClick={collapse}
       >
         −
       </button>
    </main>
  );
}
