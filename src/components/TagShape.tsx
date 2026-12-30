import type { TaskLabelStyle } from "../types";

export const LABEL_STYLE_OPTIONS: Array<{ id: TaskLabelStyle; label: string }> = [
  { id: "classic", label: "经典吊牌" },
  { id: "slant", label: "斜角吊牌" },
  { id: "ticket", label: "票券" },
  { id: "ribbon", label: "丝带牌" },
  { id: "folded", label: "折角便签" },
  { id: "pill", label: "胶囊牌" },
];

const HOLE_PATH = "M 24 27.5 A 4.5 4.5 0 1 0 24 36.5 A 4.5 4.5 0 1 0 24 27.5 Z";

const TAG_PATHS: Record<TaskLabelStyle, { outer: string; extra?: string }> = {
  classic: {
    outer: "M 28 4 H 200 Q 208 4 212 10 L 218 24 V 40 L 212 54 Q 208 60 200 60 H 28 L 4 32 Z",
  },
  slant: {
    outer: "M 8 4 H 156 L 218 32 L 156 60 H 8 Q 4 60 4 56 V 8 Q 4 4 8 4 Z",
  },
  ticket: {
    outer: "M 16 4 H 204 L 216 16 V 48 L 204 60 H 16 L 4 48 V 16 Z",
    extra: "M 44 9 V 55",
  },
  ribbon: {
    outer: "M 4 4 H 198 L 218 32 L 198 60 H 4 Z",
  },
  folded: {
    outer: "M 10 4 H 190 L 216 30 V 52 Q 216 60 208 60 H 10 Q 4 60 4 54 V 10 Q 4 4 10 4 Z",
    extra: "M 190 4 L 216 30 H 190 Z",
  },
  pill: {
    outer: "M 34 4 H 196 Q 216 4 216 32 Q 216 60 196 60 H 34 Q 4 60 4 32 Q 4 4 34 4 Z",
  },
};

interface TagShapeProps {
  styleName: TaskLabelStyle;
  fill: string;
  className?: string;
}

export function TagShape({ styleName, fill, className }: TagShapeProps) {
  const tag = TAG_PATHS[styleName] ?? TAG_PATHS.classic;
  return (
    <svg className={className} viewBox="0 0 220 64" preserveAspectRatio="none" aria-hidden="true">
      <path d={`${tag.outer} ${HOLE_PATH}`} fill={fill} fillRule="evenodd" />
      {tag.extra && (
        <path
          d={tag.extra}
          fill={styleName === "folded" ? "rgba(0, 0, 0, 0.18)" : "none"}
          stroke={styleName === "folded" ? "none" : "currentColor"}
          strokeOpacity="0.35"
          strokeWidth="1.4"
          strokeDasharray={styleName === "ticket" ? "3 4" : undefined}
        />
      )}
      <path
        d="M 20 28 C 12 20, 4 26, 6 38"
        fill="none"
        stroke="currentColor"
        strokeOpacity="0.45"
        strokeWidth="1.6"
        strokeLinecap="round"
      />
      <circle cx="24" cy="32" r="4.5" fill="none" stroke="currentColor" strokeOpacity="0.35" strokeWidth="1.2" />
    </svg>
  );
}
