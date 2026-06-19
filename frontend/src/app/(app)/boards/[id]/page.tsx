"use client";

import { useEffect } from "react";
import { useParams } from "next/navigation";
import { useBoardStore } from "@/stores/board";
import { BoardCanvas } from "@/components/board/board-canvas";

export default function BoardPage() {
  const params = useParams<{ id: string }>();
  const boardId = params.id;
  const load = useBoardStore((s) => s.load);
  const clear = useBoardStore((s) => s.clear);
  const current = useBoardStore((s) => s.current);
  const loading = useBoardStore((s) => s.loading);

  useEffect(() => {
    load(boardId);
    return () => clear();
  }, [boardId, load, clear]);

  if (loading || !current) {
    return <div className="p-8 text-muted-foreground">加载看板…</div>;
  }

  return (
    <>
      <header className="px-6 py-3 border-b bg-card/60 backdrop-blur shrink-0">
        <h1 className="text-lg font-semibold">{current.board.name}</h1>
        {current.board.description && (
          <p className="text-xs text-muted-foreground mt-0.5">{current.board.description}</p>
        )}
      </header>
      <BoardCanvas board={current} />
    </>
  );
}
