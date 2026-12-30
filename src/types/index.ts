export interface Task {
  id: string;
  text: string;
  completed: boolean;
  createdAt: number;
  updatedAt: number;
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
  startupNotice: string | null;
  tasksWritable: boolean;
  trayAvailable: boolean;
}
