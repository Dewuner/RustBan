"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";
import { useAuthStore } from "@/stores/auth";

export default function Home() {
  const router = useRouter();
  const token = useAuthStore((s) => s.token);
  const initialized = useAuthStore((s) => s.initialized);
  const init = useAuthStore((s) => s.init);

  useEffect(() => {
    init();
  }, [init]);

  useEffect(() => {
    if (!initialized) return;
    router.replace(token ? "/boards" : "/login");
  }, [token, initialized, router]);

  return (
    <div className="flex min-h-screen items-center justify-center text-muted-foreground">
      加载中…
    </div>
  );
}
