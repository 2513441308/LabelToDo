export type DockEdge = "left" | "right" | "top" | "bottom";
export type TaskLabelStyle = "classic" | "slant" | "ticket" | "ribbon" | "folded" | "pill";

export interface TaskLabel {
  color: string;
  detached: boolean;
  position: Position | null;
  dockEdge: DockEdge | null;
  collapsed: boolean;
}

export interface Task {
  id: string;
  text: string;
  completed: boolean;
  createdAt: number;
  updatedAt: number;
  label: TaskLabel;
}

export interface Position {
  x: number;
  y: number;
}

export interface Size {
  width: number;
  height: number;
}

export interface Shortcuts {
  togglePassthrough: string;
  newTask: string;
}

export interface Settings {
  version: number;
  alwaysOnTop: boolean;
  backgroundColor: string;
  labelStyle: TaskLabelStyle;
  opacity: number;
  passthroughOpacity: number;
  position: Position;
  size: Size;
  shortcuts: Shortcuts;
  positionSet: boolean;
}

export interface LoadStateResult {
  tasks: Task[];
  settings: Settings;
  tasksWritable: boolean;
  trayAvailable: boolean;
}
