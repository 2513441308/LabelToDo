import { useEffect, useRef, useState } from "react";
import { CSS as DndCss } from "@dnd-kit/utilities";
import { useSortable } from "@dnd-kit/sortable";
import type { Task } from "../types";

interface TaskItemProps {
  task: Task;
  passthrough: boolean;
  onToggle: (id: string) => void;
  onSaveText: (id: string, text: string) => boolean;
  onRemove: (id: string) => void;
}

export function TaskItem({ task, passthrough, onToggle, onSaveText, onRemove }: TaskItemProps) {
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

  const commit = () => {
    const ok = onSaveText(task.id, draft);
    if (ok) {
      setEditing(false);
    } else {
      setDraft(task.text);
      setEditing(false);
    }
  };

  const cancel = () => {
    setDraft(task.text);
    setEditing(false);
  };

  const style: { transform?: string; transition?: string; opacity?: number } = {
    transform: DndCss.Transform.toString(transform),
    transition: transition ?? undefined,
    opacity: isDragging ? 0.65 : 1,
  };

  return (
    <li ref={setNodeRef} style={style} className={`task-item${task.completed ? " done" : ""}${isDragging ? " dragging" : ""}`}>
      {!passthrough && (
        <button
          type="button"
          className="drag-handle"
          aria-label="拖动排序"
          title="按住拖动排序"
          {...attributes}
          {...listeners}
        >
          ⠿
        </button>
      )}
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
          onBlur={() => {
            if (!composingRef.current) commit();
          }}
          onKeyDown={(e) => {
            if (e.key === "Escape") {
              e.preventDefault();
              cancel();
            } else if (e.key === "Enter") {
              if (e.nativeEvent.isComposing || composingRef.current || e.keyCode === 229) {
                return;
              }
              e.preventDefault();
              commit();
            }
          }}
        />
      ) : (
        <span
          className="task-text"
          title="双击编辑文字"
          onDoubleClick={() => setEditing(true)}
        >
          {task.text}
        </span>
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
