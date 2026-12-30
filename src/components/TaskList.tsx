import { DndContext, PointerSensor, closestCenter, useSensor, useSensors } from "@dnd-kit/core";
import type { DragEndEvent } from "@dnd-kit/core";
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
}

export function TaskList({
  tasks,
  passthrough,
  onToggle,
  onSaveText,
  onRemove,
  onReorder,
  onChangeColor,
}: TaskListProps) {
  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: { distance: 4 },
    }),
  );

  const handleDragEnd = (event: DragEndEvent) => {
    const { active, over } = event;
    if (over && active.id !== over.id) {
      onReorder(String(active.id), String(over.id));
    }
  };

  if (tasks.length === 0) {
    return (
      <div className={`empty-state${passthrough ? " readonly-empty" : ""}`}>
        {passthrough ? "暂无待办" : "写下等会要做的事，回车添加"}
      </div>
    );
  }

  if (passthrough) {
    return (
      <ul className="task-list readonly-list">
        {tasks.map((task, index) => (
          <TaskItem
            key={task.id}
            index={index + 1}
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
    <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={handleDragEnd}>
      <SortableContext items={tasks.map((t) => t.id)} strategy={verticalListSortingStrategy}>
        <ul className="task-list">
          {tasks.map((task, index) => (
            <TaskItem
              key={task.id}
              index={index + 1}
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
