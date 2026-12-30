import { invoke } from "@tauri-apps/api/core";

export function logMessage(level: "info" | "warn" | "error", message: string) {
  void invoke("log_message", { level, message }).catch(() => undefined);
}

export function logError(scope: string, err: unknown) {
  logMessage("error", `${scope}: ${String(err)}`);
}
