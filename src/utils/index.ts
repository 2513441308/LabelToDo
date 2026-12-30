import type { Task } from "../types";

export const MAX_TEXT_LENGTH = 2000;
export const DEFAULT_BACKGROUND_COLOR = "#fff6c8";
export const DEFAULT_OPACITY = 0.85;
export const DEFAULT_PASSTHROUGH_OPACITY = 0.3;
export const TASK_LABEL_COLORS = [
  "#f4c76b",
  "#8ecae6",
  "#a7d397",
  "#f4a6c0",
  "#c3b1e1",
  "#f2a65a",
  "#7fd1c1",
  "#d8a7ff",
  "#b5c95c",
  "#f28b82",
  "#9ecbff",
  "#d7b377",
];

/** 规范化任务标签颜色；非法值回退到调色板指定位置的颜色。 */
export function normalizeLabelColor(input: string | undefined | null, index = 0): string {
  const trimmed = (input ?? "").trim();
  return /^#[0-9a-fA-F]{6}$/.test(trimmed)
    ? trimmed.toLowerCase()
    : TASK_LABEL_COLORS[index % TASK_LABEL_COLORS.length];
}

/** 为新任务选择当前使用次数最少的调色板颜色。 */
export function pickTaskColor(tasks: { label?: { color?: string } }[]): string {
  const counts = new Map<string, number>();
  for (const task of tasks) {
    const color = normalizeLabelColor(task.label?.color);
    counts.set(color, (counts.get(color) ?? 0) + 1);
  }
  let best = TASK_LABEL_COLORS[0];
  let bestCount = Number.POSITIVE_INFINITY;
  for (const color of TASK_LABEL_COLORS) {
    const count = counts.get(color) ?? 0;
    if (count < bestCount) {
      best = color;
      bestCount = count;
    }
  }
  return best;
}

/** 从后端 hex 编码的窗口标签还原任务 ID。 */
export function decodeTaskIdFromWindowLabel(label: string): string | null {
  if (!label.startsWith("label-")) return null;
  const hex = label.slice(6);
  if (!hex || hex.length % 2 !== 0) return null;
  const bytes = new Uint8Array(hex.length / 2);
  for (let i = 0; i < bytes.length; i += 1) {
    const value = Number.parseInt(hex.slice(i * 2, i * 2 + 2), 16);
    if (Number.isNaN(value)) return null;
    bytes[i] = value;
  }
  return new TextDecoder().decode(bytes);
}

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

export function buildTask(text: string, color = TASK_LABEL_COLORS[0]): Task | null {
  const normalized = normalizeTaskText(text);
  if (!normalized) return null;
  const now = Date.now();
  return {
    id: createClientId(),
    text: normalized,
    completed: false,
    createdAt: now,
    updatedAt: now,
    label: {
      color: normalizeLabelColor(color),
      detached: false,
      position: null,
      dockEdge: null,
      collapsed: false,
    },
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
