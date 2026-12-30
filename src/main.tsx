import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./App";
import { LabelSlotWindow } from "./components/LabelSlotWindow";
import "./styles.css";

const windowLabel = getCurrentWindow().label;

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {windowLabel.startsWith("label-") ? (
      <LabelSlotWindow windowLabel={windowLabel} />
    ) : (
      <App />
    )}
  </StrictMode>,
);
