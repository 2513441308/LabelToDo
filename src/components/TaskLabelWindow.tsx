import type { CSSProperties } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { DockEdge, Task, TaskLabelStyle } from "../types";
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

export interface LabelView {
  task: Task;
  index: number;
  styleName: TaskLabelStyle;
}

export function TaskLabelWindow({ view, preview }: { view: LabelView; preview: boolean }) {
  const { task, index, styleName: labelStyle } = view;
  const taskId = task.id;
  const color = normalizeLabelColor(task.label.color);
  const theme = themeForColor(color);
  const edge = task.label.dockEdge;
  const collapsed = task.label.collapsed;
  const run = (command: string, args = {}) => {
    void invoke(command, { taskId, ...args }).catch((err) => logError(command, err));
  };
  const px = 1 / window.devicePixelRatio;
  const side = edge === "left" || edge === "right";
  const style = {
    "--label-width": `${220 * px}px`,
    "--tab-width": `${(side ? 54 : 46) * px}px`,
    "--tab-height": `${(side ? 46 : 54) * px}px`,
  } as CSSProperties;

  return (
    <div className={`label-viewport${edge ? ` dock-${edge}` : ""}`} style={style} data-collapsed={collapsed}>
      <main
        className={`task-label task-label-expanded style-${labelStyle} theme-${theme}${preview ? " drag-preview" : ""}`}
        data-task-id={taskId}
        inert={preview || collapsed}
        title={preview ? undefined : "按住拖动；拖到屏幕边缘自动吸附折叠；拖回主卡片恢复列表"}
        onMouseDown={(event) => {
          if (event.button === 0 && !(event.target as Element).closest("button,input")) {
            void getCurrentWindow().startDragging().catch((err) => logError("label_drag", err));
          }
        }}
      >
        <TagShape styleName={labelStyle} fill={hexToRgba(color, 0.95)} className="task-label-shape" />
        <span className="task-label-index">{index}</span>
        <span className={`task-label-text${task.completed ? " done" : ""}`}>{task.text}</span>
        <input
          type="color"
          className="task-label-color"
          value={color}
          title="修改标签颜色"
          aria-label="修改标签颜色"
          onChange={(event) => run("set_task_color", { color: event.currentTarget.value })}
        />
        <button
          type="button"
          className="task-label-return"
          title="移回主卡片列表"
          aria-label="移回主卡片"
          onClick={() => run("attach_task_label")}
        >
          ↩
        </button>
        <button
          type="button"
          className="task-label-collapse"
          title="吸附到最近屏幕边缘并折叠"
          aria-label="折叠任务标签"
          onClick={() => run("collapse_task_label")}
        >
          −
        </button>
      </main>
      {edge && (
        <button
          type="button"
          className={`task-label task-label-collapsed dock-${edge} theme-${theme}`}
          aria-label={`展开任务标签 ${index}`}
          inert={!collapsed}
          onClick={() => run("expand_task_label")}
        >
          <DockShape edge={edge} fill={color} />
          <span className="task-label-index">{index}</span>
        </button>
      )}
    </div>
  );
}
