import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./App";
import { TaskLabelWindow } from "./components/TaskLabelWindow";
import { decodeTaskIdFromWindowLabel } from "./utils";
import "./styles.css";

const taskId = decodeTaskIdFromWindowLabel(getCurrentWindow().label);

createRoot(document.getElementById("root")!).render(
  <StrictMode>{taskId ? <TaskLabelWindow taskId={taskId} /> : <App />}</StrictMode>,
);
