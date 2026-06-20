"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";
import { useAuthStore } from "@/stores/auth";
import { useRealtimeSync } from "@/lib/ws";
import { Sidebar } from "@/components/board/sidebar";
import { TopBar } from "@/components/layout/topbar";

export default function AppLayout({ children }: { children: React.ReactNode }) {
  const router = useRouter();
  const token = useAuthStore((s) => s.token);
  const initialized = useAuthStore((s) => s.initialized);
  const init = useAuthStore((s) => s.init);
  useRealtimeSync();

  useEffect(() => {
    init();
  }, [init]);

  useEffect(() => {
    if (initialized && !token) router.replace("/login");
  }, [initialized, token, router]);

  if (!initialized || !token) {
    return (
      <div className="flex min-h-screen items-center justify-center text-muted-foreground">
        加载中…
      </div>
    );
  }

  return (
    <div className="flex h-screen overflow-hidden">
      <Sidebar />
      <main className="flex-1 overflow-hidden flex flex-col">
        <TopBar />
        <div className="flex-1 overflow-hidden flex flex-col">{children}</div>
      </main>
    </div>
  );
}
