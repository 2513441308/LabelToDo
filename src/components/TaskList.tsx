import { useRef } from "react";
import { DndContext, PointerSensor, closestCenter, useSensor, useSensors } from "@dnd-kit/core";
import type { DragEndEvent, DragStartEvent } from "@dnd-kit/core";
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
  onDetach: (id: string, origin?: { x: number; y: number; width: number; height: number }) => void;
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
}: TaskListProps) {
  const startPointerRef = useRef<{ x: number; y: number } | null>(null);
  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: { distance: 4 },
    }),
  );

  const visibleTasks = tasks.filter((task) => !task.label?.detached);
  const globalIndex = new Map(tasks.map((task, index) => [task.id, index + 1]));

  const handleDragStart = (event: DragStartEvent) => {
    const activator = event.activatorEvent as MouseEvent | PointerEvent | undefined;
    if (activator && "clientX" in activator && "clientY" in activator) {
      startPointerRef.current = { x: activator.clientX, y: activator.clientY };
    } else {
      startPointerRef.current = null;
    }
  };

  const handleDragEnd = (event: DragEndEvent) => {
    const start = startPointerRef.current;
    startPointerRef.current = null;
    if (start) {
      const x = start.x + event.delta.x;
      const y = start.y + event.delta.y;
      const outside =
        x <= 1 || y <= 1 || x >= window.innerWidth - 1 || y >= window.innerHeight - 1;
      if (outside) {
        const id = String(event.active.id);
        const rect = event.active.rect.current.initial;
        onDetach(
          id,
          rect ? { x: rect.left, y: rect.top, width: rect.width, height: rect.height } : undefined,
        );
        return;
      }
    }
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
      onDragStart={handleDragStart}
      onDragEnd={handleDragEnd}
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
