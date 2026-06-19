"use client";

import { useState } from "react";
import { useDroppable } from "@dnd-kit/core";
import { SortableContext, verticalListSortingStrategy } from "@dnd-kit/sortable";
import type { List } from "@/lib/types";
import { CardItem } from "./card-item";
import { useBoardStore } from "@/stores/board";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { Plus } from "lucide-react";
import { cn } from "@/lib/utils";

export function ListColumn({ list }: { list: List }) {
  const { setNodeRef, isOver } = useDroppable({ id: list.id });
  const createCard = useBoardStore((s) => s.createCard);
  const [adding, setAdding] = useState(false);
  const [title, setTitle] = useState("");

  const submitCard = () => {
    if (title.trim()) {
      createCard(list.id, title.trim());
      setTitle("");
      setAdding(false);
    }
  };

  return (
    <div
      ref={setNodeRef}
      className={cn(
        "w-72 shrink-0 rounded-xl bg-secondary/60 flex flex-col max-h-[calc(100vh-9rem)] shadow-sm",
        isOver && "ring-2 ring-primary/40 bg-secondary/80",
      )}
    >
      <div className="flex items-center justify-between px-3 py-2.5">
        <h3 className="font-semibold text-sm truncate">{list.name}</h3>
        <span className="text-xs text-muted-foreground bg-card px-1.5 py-0.5 rounded-full shrink-0">
          {list.cards.length}
        </span>
      </div>

      <div className="flex-1 overflow-y-auto px-2 pb-2 space-y-2 min-h-[40px]">
        <SortableContext
          items={list.cards.map((c) => c.id)}
          strategy={verticalListSortingStrategy}
        >
          {list.cards.map((card) => (
            <CardItem key={card.id} card={card} />
          ))}
        </SortableContext>
      </div>

      <div className="p-2">
        {adding ? (
          <div className="space-y-2">
            <Textarea
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              placeholder="卡片标题（Enter 添加，Shift+Enter 换行）"
              autoFocus
              onKeyDown={(e) => {
                if (e.key === "Enter" && !e.shiftKey) {
                  e.preventDefault();
                  submitCard();
                }
                if (e.key === "Escape") setAdding(false);
              }}
              className="min-h-[60px] bg-card resize-none"
            />
            <div className="flex gap-2">
              <Button size="sm" onClick={submitCard}>
                添加卡片
              </Button>
              <Button size="sm" variant="ghost" onClick={() => setAdding(false)}>
                取消
              </Button>
            </div>
          </div>
        ) : (
          <button
            onClick={() => setAdding(true)}
            className="flex items-center gap-2 w-full px-2 py-1.5 text-sm text-muted-foreground hover:bg-secondary rounded-md"
          >
            <Plus className="h-4 w-4" /> 添加卡片
          </button>
        )}
      </div>
    </div>
  );
}
