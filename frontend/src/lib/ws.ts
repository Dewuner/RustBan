"use client";

import { useEffect, useRef } from "react";
import { useAuthStore } from "@/stores/auth";
import { useBoardStore } from "@/stores/board";

const WS_BASE =
  process.env.NEXT_PUBLIC_WS_BASE || "ws://localhost:8080/api/v1/ws";

/** 建立 WebSocket 连接，收到事件后驱动 board store 更新。 */
export function useRealtimeSync() {
  const token = useAuthStore((s) => s.token);
  const applyEvent = useBoardStore((s) => s.applyEvent);
  const wsRef = useRef<WebSocket | null>(null);

  useEffect(() => {
    if (!token) return;
    const ws = new WebSocket(`${WS_BASE}?token=${encodeURIComponent(token)}`);
    wsRef.current = ws;

    ws.onmessage = (e) => {
      try {
        const event = JSON.parse(e.data);
        applyEvent(event);
      } catch {
        /* 忽略无法解析的消息 */
      }
    };
    ws.onerror = () => {
      // 静默；onclose 会处理重连
    };

    return () => {
      ws.close();
      wsRef.current = null;
    };
  }, [token, applyEvent]);
}
