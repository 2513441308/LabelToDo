import type { Task } from "../types";

export const MAX_TEXT_LENGTH = 2000;
export const DEFAULT_BACKGROUND_COLOR = "#fff6c8";
export const DEFAULT_OPACITY = 0.85;
export const DEFAULT_PASSTHROUGH_OPACITY = 0.3;

/** 规范化 #rrggbb 颜色；非法输入回退默认淡黄色。 */
export function normalizeHexColor(input: string): string {
  const trimmed = input.trim();
  return /^#[0-9a-fA-F]{6}$/.test(trimmed) ? trimmed.toLowerCase() : DEFAULT_BACKGROUND_COLOR;
}

function parseHexColor(hex: string): [number, number, number] {
  const normalized = normalizeHexColor(hex);
  return [
    parseInt(normalized.slice(1, 3), 16),
    parseInt(normalized.slice(3, 5), 16),
    parseInt(normalized.slice(5, 7), 16),
  ];
}

export function hexToRgba(hex: string, alpha: number): string {
  const [r, g, b] = parseHexColor(hex);
  const clamped = Math.min(1, Math.max(0, alpha));
  return `rgba(${r}, ${g}, ${b}, ${clamped})`;
}

/** 按背景亮度选择文字主题：浅色背景返回 light（深色文字），深色背景返回 dark（浅色文字）。 */
export function themeForColor(hex: string): "light" | "dark" {
  const [r, g, b] = parseHexColor(hex);
  const brightness = (r * 299 + g * 587 + b * 114) / 1000;
  return brightness > 150 ? "light" : "dark";
}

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
