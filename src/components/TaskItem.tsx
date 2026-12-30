import { useEffect, useRef, useState } from "react";
import { CSS as DndCss } from "@dnd-kit/utilities";
import { useSortable } from "@dnd-kit/sortable";
import type { Task } from "../types";
import { normalizeLabelColor, themeForColor } from "../utils";

interface TaskItemProps {
  task: Task;
  index: number;
  passthrough: boolean;
  onToggle: (id: string) => void;
  onSaveText: (id: string, text: string) => boolean;
  onRemove: (id: string) => void;
  onChangeColor: (id: string, color: string) => void;
}

export function TaskItem({ task, index, passthrough, onToggle, onSaveText, onRemove, onChangeColor }: TaskItemProps) {
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({
    id: task.id,
    disabled: passthrough,
  });

  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(task.text);
  const composingRef = useRef(false);
  const inputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    if (!editing) setDraft(task.text);
  }, [task.text, editing]);

  useEffect(() => {
    if (passthrough && editing) {
      setEditing(false);
      setDraft(task.text);
    }
  }, [passthrough, editing, task.text]);

  useEffect(() => {
    if (editing && inputRef.current) {
      inputRef.current.focus();
      inputRef.current.select();
    }
  }, [editing]);

  const commit = (text: string) => {
    if (!onSaveText(task.id, text)) setDraft(task.text);
    setEditing(false);
  };

  const cancel = () => {
    setDraft(task.text);
    setEditing(false);
  };

  const tagColor = normalizeLabelColor(task.label?.color);
  const tagTheme = themeForColor(tagColor);
  const style = {
    transform: DndCss.Transform.toString(transform),
    transition: transition ?? undefined,
    opacity: isDragging ? 0.9 : 1,
    "--task-color": tagColor,
  } as React.CSSProperties;

  const handleRowPointerDown = (event: React.PointerEvent<HTMLLIElement>) => {
    if (passthrough || editing) return;
    const target = event.target as Element | null;
    if (target?.closest("button, input, textarea, select, a, .task-edit-input")) return;
    const activate = listeners?.onPointerDown as
      | ((event: React.PointerEvent<HTMLLIElement>) => void)
      | undefined;
    activate?.(event);
  };

  return (
    <li
      ref={setNodeRef}
      style={style}
      data-task-id={task.id}
      className={`task-item${task.completed ? " done" : ""}${isDragging ? " dragging" : ""}`}
      onPointerDown={handleRowPointerDown}
    >
      {!passthrough && (
        <button
          type="button"
          className="drag-handle"
          aria-label="拖动排序或拖出为桌面标签"
          title="按住拖动排序；拖出卡片成为桌面标签"
          {...attributes}
          {...listeners}
        >
          ⠿
        </button>
      )}
      <span
        className={`task-tag-index theme-${tagTheme}`}
        style={{ backgroundColor: tagColor }}
        title={`标签序号 ${index}`}
        aria-label={`标签序号 ${index}`}
      >
        {index}
      </span>
      {!passthrough && (
        <input
          type="checkbox"
          className="task-checkbox"
          checked={task.completed}
          onChange={() => onToggle(task.id)}
          aria-label={task.completed ? "标记为未完成" : "标记为已完成"}
        />
      )}
      {passthrough ? (
        <span className={`task-text readonly-text${task.completed ? " completed" : ""}`}>
          {task.completed ? "✓ " : "· "}
          {task.text}
        </span>
      ) : editing ? (
        <input
          ref={inputRef}
          className="task-edit-input"
          value={draft}
          maxLength={2000}
          onChange={(e) => setDraft(e.target.value)}
          onCompositionStart={() => {
            composingRef.current = true;
          }}
          onCompositionEnd={() => {
            window.setTimeout(() => {
              composingRef.current = false;
            }, 0);
          }}
          onBlur={(e) => commit(e.currentTarget.value)}
          onKeyDown={(e) => {
            if (e.nativeEvent.isComposing || composingRef.current || e.keyCode === 229) return;
            if (e.key === "Escape") {
              e.preventDefault();
              cancel();
            } else if (e.key === "Enter") {
              e.preventDefault();
              commit(e.currentTarget.value);
            }
          }}
        />
      ) : (
        <span
          className="task-text"
          title="双击编辑文字；按住拖动可排序或拖出为桌面标签"
          onDoubleClick={() => setEditing(true)}
        >
          {task.text}
        </span>
      )}
      {!passthrough && !editing && (
        <input
          type="color"
          className="task-color-input"
          value={normalizeLabelColor(task.label?.color)}
          title="修改标签颜色"
          aria-label="修改标签颜色"
          onChange={(e) => onChangeColor(task.id, e.currentTarget.value)}
        />
      )}
      {!passthrough && !editing && (
        <button
          type="button"
          className="delete-btn"
          title="删除这条待办"
          aria-label="删除待办"
          onClick={() => onRemove(task.id)}
        >
          ×
        </button>
      )}
    </li>
  );
}
