import { useEffect, useRef } from "react";
import { listen } from "@tauri-apps/api/event";
import { logError } from "../hooks/logging";
import { DndContext, PointerSensor, closestCenter, useSensor, useSensors } from "@dnd-kit/core";
import type { DragCancelEvent, DragEndEvent, DragMoveEvent, DragStartEvent } from "@dnd-kit/core";
import { SortableContext, verticalListSortingStrategy } from "@dnd-kit/sortable";
import type { Task } from "../types";
import { TaskItem } from "./TaskItem";

interface TaskListProps {
  tasks: Task[];
  passthrough: boolean;
  onToggle: (id: string) => void;
  onSaveText: (id: string, text: string) => boolean;
  onRemove: (id: string) => void;
  onReorder: (activeId: string, overId: string) => void;
  onChangeColor: (id: string, color: string) => void;
  onDetach: (id: string, drop: { x: number; y: number }) => void;
  onDragPreview: (taskId: string | null, grab?: { x: number; y: number }) => void;
}

export function TaskList({
  tasks,
  passthrough,
  onToggle,
  onSaveText,
  onRemove,
  onReorder,
  onChangeColor,
  onDetach,
  onDragPreview,
}: TaskListProps) {
  const dragRef = useRef<{
    id: string;
    x: number;
    y: number;
    row: HTMLElement;
    grab: { x: number; y: number };
    prepared: boolean;
    outside: boolean;
    previewVisible: boolean;
  } | null>(null);
  useEffect(() => {
    const subscription = listen<{ taskId: string; visible: boolean }>("drag-preview-visibility", ({ payload }) => {
      const drag = dragRef.current;
      if (drag?.id !== payload.taskId) return;
      drag.previewVisible = payload.visible;
      drag.row.classList.toggle("drag-outside", drag.outside || drag.previewVisible);
    }, { target: "main" });
    void subscription.catch((err) => logError("drag_preview_visibility", err));
    return () => { void subscription.then((unlisten) => unlisten(), () => undefined); };
  }, []);
  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: { distance: 4 },
    }),
  );

  const visibleTasks = tasks.filter((task) => !task.label?.detached);
  const globalIndex = new Map(tasks.map((task, index) => [task.id, index + 1]));

  const outsideCard = (x: number, y: number) =>
    x < 0 || y < 0 || x >= window.innerWidth || y >= window.innerHeight;

  const handleDragStart = ({ active, activatorEvent }: DragStartEvent) => {
    if (!(activatorEvent instanceof PointerEvent)) return;
    const row = (activatorEvent.target as Element | null)?.closest<HTMLElement>(".task-item");
    if (!row) return;
    const { clientX: x, clientY: y, pointerId } = activatorEvent;
    const rect = row.getBoundingClientRect();
    dragRef.current = {
      id: String(active.id), x, y, row, prepared: false, outside: false, previewVisible: false,
      grab: { x: (x - rect.left) / rect.width, y: (y - rect.top) / rect.height },
    };
    try {
      row.setPointerCapture(pointerId);
    } catch (error) {
      // 指针可能在传感器激活前已释放。
      if (!(error instanceof DOMException) || error.name !== "NotFoundError") throw error;
    }
  };

  const handleDragMove = ({ active, delta }: DragMoveEvent) => {
    const drag = dragRef.current;
    if (!drag) return;
    const x = drag.x + delta.x;
    const y = drag.y + delta.y;
    const outside = outsideCard(x, y);
    if (drag.outside !== outside) {
      drag.outside = outside;
      drag.row.classList.toggle("drag-outside", outside || drag.previewVisible);
    }
    // 提前准备一次；跨边界时不重新创建 WebView，也不排队发显隐命令。
    if (!drag.prepared && (outside ||
        (delta.x < 0 && x < 72) || (delta.x > 0 && x >= window.innerWidth - 72) ||
        (delta.y < 0 && y < 56) || (delta.y > 0 && y >= window.innerHeight - 56))) {
      drag.prepared = true;
      onDragPreview(String(active.id), drag.grab);
    }
  };

  const clearDrag = () => {
    const drag = dragRef.current;
    dragRef.current = null;
    drag?.row.classList.remove("drag-outside");
  };

  const handleDragCancel = (_event: DragCancelEvent) => {
    clearDrag();
    onDragPreview(null);
  };

  const handleDragEnd = (event: DragEndEvent) => {
    const drag = dragRef.current;
    if (drag) {
      const x = drag.x + event.delta.x;
      const y = drag.y + event.delta.y;
      if (outsideCard(x, y)) {
        const scale = window.devicePixelRatio;
        clearDrag();
        onDetach(drag.id, { x: Math.round(x * scale), y: Math.round(y * scale) });
        return;
      }
    }
    clearDrag();
    onDragPreview(null);
    const { active, over } = event;
    if (over && active.id !== over.id) {
      onReorder(String(active.id), String(over.id));
    }
  };

  if (visibleTasks.length === 0) {
    return (
      <div className={`empty-state${passthrough ? " readonly-empty" : ""}`}>
        {passthrough
          ? "暂无待办"
          : tasks.length > 0
            ? "任务都在桌面标签中，拖回卡片即可恢复"
            : "写下等会要做的事，回车添加"}
      </div>
    );
  }

  if (passthrough) {
    return (
      <ul className="task-list readonly-list">
        {visibleTasks.map((task) => (
          <TaskItem
            key={task.id}
            index={globalIndex.get(task.id) ?? 1}
            task={task}
            passthrough
            onToggle={onToggle}
            onSaveText={onSaveText}
            onRemove={onRemove}
            onChangeColor={onChangeColor}
          />
        ))}
      </ul>
    );
  }

  return (
    <DndContext
      sensors={sensors}
      collisionDetection={closestCenter}
      autoScroll={false}
      onDragStart={handleDragStart}
      onDragMove={handleDragMove}
      onDragEnd={handleDragEnd}
      onDragCancel={handleDragCancel}
    >
      <SortableContext items={visibleTasks.map((t) => t.id)} strategy={verticalListSortingStrategy}>
        <ul className="task-list">
          {visibleTasks.map((task) => (
            <TaskItem
              key={task.id}
              index={globalIndex.get(task.id) ?? 1}
              task={task}
              passthrough={false}
              onToggle={onToggle}
              onSaveText={onSaveText}
              onRemove={onRemove}
              onChangeColor={onChangeColor}
            />
          ))}
        </ul>
      </SortableContext>
    </DndContext>
  );
}
