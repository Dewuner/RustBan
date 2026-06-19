"use client";

import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import type { Card } from "@/lib/types";
import { cn } from "@/lib/utils";

export function CardItem({ card }: { card: Card }) {
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } =
    useSortable({ id: card.id, data: { type: "card" } });

  const style = {
    transform: CSS.Transform.toString(transform),
    transition,
  };

  return (
    <div
      ref={setNodeRef}
      style={style}
      {...attributes}
      {...listeners}
      className={cn(
        "rounded-md bg-card border shadow-sm px-3 py-2.5 text-sm cursor-grab active:cursor-grabbing",
        "hover:shadow-md hover:border-primary/40 transition-all",
        isDragging && "opacity-30",
      )}
    >
      <p
        className={cn(
          "font-medium leading-snug",
          card.status === "done" && "line-through text-muted-foreground",
        )}
      >
        {card.title}
      </p>
    </div>
  );
}
