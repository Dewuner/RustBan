"use client";

import { create } from "zustand";
import { api } from "@/lib/api";
import type { BoardDetail, Card, List, OutboxEvent } from "@/lib/types";

interface BoardState {
  current: BoardDetail | null;
  loading: boolean;
  load: (boardId: string) => Promise<void>;
  clear: () => void;

  /** 应用一个实时事件（事件驱动更新本地看板状态）。 */
  applyEvent: (event: OutboxEvent) => void;

  // 本地操作（乐观更新 + API + WS 确认）
  createCard: (listId: string, title: string) => Promise<void>;
  moveCardLocal: (cardId: string, targetListId: string, afterId: string | null) => void;
  moveCard: (cardId: string, targetListId: string, afterId: string | null) => Promise<void>;
  createList: (boardId: string, name: string) => Promise<void>;
}

function clone(b: BoardDetail | null): BoardDetail | null {
  return b ? structuredClone(b) : null;
}

export const useBoardStore = create<BoardState>((set, get) => ({
  current: null,
  loading: false,

  load: async (boardId) => {
    set({ loading: true });
    try {
      const board = await api.get<BoardDetail>(`/boards/${boardId}`);
      set({ current: board, loading: false });
    } catch {
      set({ current: null, loading: false });
    }
  },

  clear: () => set({ current: null }),

  applyEvent: (event) =>
    set((state) => {
      if (!state.current) return {};
      const board = clone(state.current)!;
      const { event_type, aggregate_id, payload } = event;
      const p = payload as Partial<Card> & Partial<List>;

      switch (event_type) {
        case "card.created": {
          const exists = board.lists.some((l) => l.cards.some((c) => c.id === p.id));
          if (!exists) {
            const list = board.lists.find((l) => l.id === p.list_id);
            if (list) list.cards.push(payload as unknown as Card);
          }
          break;
        }
        case "card.updated": {
          for (const l of board.lists) {
            const i = l.cards.findIndex((c) => c.id === aggregate_id);
            if (i >= 0) {
              l.cards[i] = { ...l.cards[i], ...p } as Card;
              break;
            }
          }
          break;
        }
        case "card.moved": {
          let card: Card | undefined;
          for (const l of board.lists) {
            const i = l.cards.findIndex((c) => c.id === aggregate_id);
            if (i >= 0) {
              card = l.cards.splice(i, 1)[0];
              break;
            }
          }
          if (card) {
            card.list_id = p.list_id!;
            card.position = p.position!;
            const target = board.lists.find((l) => l.id === p.list_id);
            if (target) {
              target.cards.push(card);
              target.cards.sort((a, b) => a.position - b.position);
            }
          }
          break;
        }
        case "card.deleted": {
          for (const l of board.lists) {
            l.cards = l.cards.filter((c) => c.id !== aggregate_id);
          }
          break;
        }
        case "list.created": {
          if (!board.lists.some((l) => l.id === p.id)) {
            board.lists.push({ ...(payload as unknown as List), cards: [] });
            board.lists.sort((a, b) => a.position - b.position);
          }
          break;
        }
        case "list.updated": {
          const l = board.lists.find((x) => x.id === aggregate_id);
          if (l && p.name) l.name = p.name;
          break;
        }
        case "list.moved": {
          const l = board.lists.find((x) => x.id === aggregate_id);
          if (l && p.position != null) {
            l.position = p.position;
            board.lists.sort((a, b) => a.position - b.position);
          }
          break;
        }
        case "list.deleted": {
          board.lists = board.lists.filter((l) => l.id !== aggregate_id);
          break;
        }
        case "board.updated": {
          board.board = { ...board.board, ...(p as Partial<typeof board.board>) };
          break;
        }
        default:
          return {};
      }
      return { current: board };
    }),

  createCard: async (listId, title) => {
    const card = await api.post<Card>(`/lists/${listId}/cards`, { title });
    set((state) => {
      const board = clone(state.current);
      if (!board) return {};
      const list = board.lists.find((l) => l.id === listId);
      if (list && !list.cards.some((c) => c.id === card.id)) {
        list.cards.push(card);
      }
      return { current: board };
    });
  },

  // 纯本地移动：只改 store、不发请求。供拖拽过程（onDragOver）做视觉反馈。
  moveCardLocal: (cardId, targetListId, afterId) =>
    set((state) => {
      const board = clone(state.current);
      if (!board) return {};
      let card: Card | undefined;
      for (const l of board.lists) {
        const i = l.cards.findIndex((c) => c.id === cardId);
        if (i >= 0) {
          card = l.cards.splice(i, 1)[0];
          break;
        }
      }
      if (card) {
        card.list_id = targetListId;
        const target = board.lists.find((l) => l.id === targetListId);
        if (target) {
          if (afterId) {
            const idx = target.cards.findIndex((c) => c.id === afterId);
            target.cards.splice(idx + 1, 0, card);
          } else {
            target.cards.unshift(card);
          }
        }
      }
      return { current: board };
    }),

  moveCard: async (cardId, targetListId, afterId) => {
    // 乐观更新：立即在本地移动（复用纯本地 action），再异步持久化
    get().moveCardLocal(cardId, targetListId, afterId);
    try {
      await api.post(`/cards/${cardId}/move`, {
        list_id: targetListId,
        after_id: afterId,
      });
    } catch {
      // 失败回滚：重新加载
      const cur = get().current;
      if (cur) get().load(cur.board.id);
    }
  },

  createList: async (boardId, name) => {
    const list = await api.post<List>(`/boards/${boardId}/lists`, { name });
    set((state) => {
      const board = clone(state.current);
      if (!board) return {};
      if (!board.lists.some((l) => l.id === list.id)) {
        board.lists.push({ ...list, cards: [] });
        board.lists.sort((a, b) => a.position - b.position);
      }
      return { current: board };
    });
  },
}));
