"use client";

import { useState } from "react";
import {
  DndContext,
  DragOverlay,
  PointerSensor,
  useSensor,
  useSensors,
  closestCorners,
  type DragStartEvent,
  type DragEndEvent,
  type DragOverEvent,
} from "@dnd-kit/core";
import { useBoardStore } from "@/stores/board";
import { ListColumn } from "./list-column";
import type { BoardDetail, Card } from "@/lib/types";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Plus } from "lucide-react";

export function BoardCanvas({ board }: { board: BoardDetail }) {
  const moveCard = useBoardStore((s) => s.moveCard);
  const moveCardLocal = useBoardStore((s) => s.moveCardLocal);
  const createList = useBoardStore((s) => s.createList);
  const [activeCard, setActiveCard] = useState<Card | null>(null);
  const [addingList, setAddingList] = useState(false);
  const [newListName, setNewListName] = useState("");

  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 6 } }),
  );

  function findCard(id: string): Card | undefined {
    const cur = useBoardStore.getState().current;
    if (!cur) return undefined;
    for (const l of cur.lists) {
      const c = l.cards.find((x) => x.id === id);
      if (c) return c;
    }
    return undefined;
  }

  function findListId(b: BoardDetail | null, id: string): string | null {
    if (!b) return null;
    for (const l of b.lists) {
      if (l.id === id) return l.id;
      if (l.cards.some((c) => c.id === id)) return l.id;
    }
    return null;
  }

  const onDragStart = (e: DragStartEvent) => {
    setActiveCard(findCard(e.active.id as string) ?? null);
  };

  const onDragOver = (e: DragOverEvent) => {
    const { active, over } = e;
    if (!over) return;
    const cur = useBoardStore.getState().current;
    const activeId = active.id as string;
    const overId = over.id as string;
    const activeListId = findListId(cur, activeId);
    const overListId = cur?.lists.some((l) => l.id === overId)
      ? overId
      : findListId(cur, overId);
    if (!activeListId || !overListId || activeListId === overListId) return;
    // 跨列拖动：纯本地移动到目标列（拖拽过程视觉反馈，0 请求），onDragEnd 时才发唯一持久化请求
    moveCardLocal(activeId, overListId, null);
  };

  const onDragEnd = (e: DragEndEvent) => {
    const { active, over } = e;
    setActiveCard(null);
    if (!over) return;
    const cur = useBoardStore.getState().current;
    if (!cur) return;
    const activeId = active.id as string;
    const overId = over.id as string;
    const overIsList = cur.lists.some((l) => l.id === overId);
    const overListId = overIsList ? overId : findListId(cur, overId);
    if (!overListId) return;
    // 如果 over 是正在拖拽的卡片自身（onDragOver 已移过去），视为放到目标列最前
    const afterId = overIsList || overId === activeId ? null : overId;
    moveCard(activeId, overListId, afterId);
  };

  const submitNewList = () => {
    if (newListName.trim()) {
      createList(board.board.id, newListName.trim());
      setNewListName("");
      setAddingList(false);
    }
  };

  return (
    <DndContext
      sensors={sensors}
      collisionDetection={closestCorners}
      onDragStart={onDragStart}
      onDragOver={onDragOver}
      onDragEnd={onDragEnd}
    >
      <div className="flex-1 overflow-x-auto overflow-y-hidden p-4">
        <div className="flex gap-4 h-full items-start">
          {board.lists.map((list) => (
            <ListColumn key={list.id} list={list} />
          ))}
          <div className="w-72 shrink-0">
            {addingList ? (
              <div className="rounded-lg bg-card border p-2 shadow-sm space-y-2">
                <Input
                  value={newListName}
                  onChange={(e) => setNewListName(e.target.value)}
                  placeholder="列名称"
                  autoFocus
                  onKeyDown={(e) => {
                    if (e.key === "Enter") submitNewList();
                    if (e.key === "Escape") setAddingList(false);
                  }}
                />
                <div className="flex gap-2">
                  <Button size="sm" onClick={submitNewList}>
                    添加列
                  </Button>
                  <Button size="sm" variant="ghost" onClick={() => setAddingList(false)}>
                    取消
                  </Button>
                </div>
              </div>
            ) : (
              <button
                onClick={() => setAddingList(true)}
                className="flex items-center gap-2 rounded-lg px-3 py-2.5 text-sm text-muted-foreground hover:bg-secondary/60 w-full"
              >
                <Plus className="h-4 w-4" /> 添加一列
              </button>
            )}
          </div>
        </div>
      </div>

      <DragOverlay dropAnimation={null}>
        {activeCard ? (
          <div className="rounded-md bg-card border shadow-xl px-3 py-2.5 text-sm rotate-2 max-w-[280px]">
            <p className="font-medium">{activeCard.title}</p>
          </div>
        ) : null}
      </DragOverlay>
    </DndContext>
  );
}
