import type { Task } from "../types";

export const MAX_TEXT_LENGTH = 2000;

/** 校验并返回去除首尾空白的任务文本，非法返回 null。 */
export function normalizeTaskText(raw: string): string | null {
  const trimmed = raw.trim();
  if (!trimmed || Array.from(trimmed).length > MAX_TEXT_LENGTH) {
    return null;
  }
  return trimmed;
}

export function createClientId(): string {
  if (typeof crypto !== "undefined" && "randomUUID" in crypto) {
    return crypto.randomUUID();
  }
  return `${Date.now()}-${Math.random().toString(36).slice(2, 10)}`;
}

export function buildTask(text: string): Task | null {
  const normalized = normalizeTaskText(text);
  if (!normalized) return null;
  const now = Date.now();
  return {
    id: createClientId(),
    text: normalized,
    completed: false,
    createdAt: now,
    updatedAt: now,
  };
}

/** 按 id 数组顺序重排（重排索引越界时返回原列表不变）。 */
export function reorderByIds(tasks: Task[], activeId: string, overId: string): Task[] {
  if (activeId === overId) return tasks;
  const from = tasks.findIndex((t) => t.id === activeId);
  const to = tasks.findIndex((t) => t.id === overId);
  if (from < 0 || to < 0) return tasks;
  const next = tasks.slice();
  const [moved] = next.splice(from, 1);
  next.splice(to, 0, moved);
  return next;
}
