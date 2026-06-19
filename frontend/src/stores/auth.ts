"use client";

import { create } from "zustand";
import { api, authApi } from "@/lib/api";
import type { User } from "@/lib/types";

interface AuthState {
  token: string | null;
  user: User | null;
  initialized: boolean;
  setAuth: (token: string, user: User) => void;
  logout: () => void;
  init: () => Promise<void>;
}

export const useAuthStore = create<AuthState>((set) => ({
  token: typeof window !== "undefined" ? localStorage.getItem("access_token") : null,
  user: null,
  initialized: false,
  setAuth: (token, user) => {
    localStorage.setItem("access_token", token);
    set({ token, user });
  },
  logout: () => {
    const token = localStorage.getItem("access_token");
    localStorage.removeItem("access_token");
    set({ token: null, user: null });
    // 尽力通知后端吊销（忽略错误）
    if (token) api.post("/auth/logout", { refresh_token: "" }).catch(() => {});
  },
  init: async () => {
    const token = localStorage.getItem("access_token");
    if (!token) {
      set({ initialized: true });
      return;
    }
    try {
      const user = await authApi.me();
      set({ token, user, initialized: true });
    } catch {
      localStorage.removeItem("access_token");
      set({ token: null, user: null, initialized: true });
    }
  },
}));
