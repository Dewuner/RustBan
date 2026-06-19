"use client";

import { create } from "zustand";
import { api, authApi, setTokens, clearTokens } from "@/lib/api";
import type { User } from "@/lib/types";

interface AuthState {
  token: string | null;
  user: User | null;
  initialized: boolean;
  setAuth: (token: string, refreshToken: string, user: User) => void;
  setLoggedOut: () => void;
  logout: () => void;
  init: () => Promise<void>;
}

export const useAuthStore = create<AuthState>((set) => ({
  token: typeof window !== "undefined" ? localStorage.getItem("access_token") : null,
  user: null,
  initialized: false,

  setAuth: (token, refreshToken, user) => {
    setTokens(token, refreshToken);
    set({ token, user });
  },

  // 供 api 层 silent refresh 失败时调用，清空内存登录态（localStorage 已由 clearTokens 清理）
  setLoggedOut: () => set({ token: null, user: null }),

  logout: () => {
    const refresh =
      typeof window !== "undefined" ? localStorage.getItem("refresh_token") : null;
    // 先 fire-and-forget 通知后端吊销（此时 access 仍在 localStorage 能带上），再清本地
    if (refresh) api.post("/auth/logout", { refresh_token: refresh }).catch(() => {});
    clearTokens();
    set({ token: null, user: null });
  },

  init: async () => {
    const access =
      typeof window !== "undefined" ? localStorage.getItem("access_token") : null;
    if (!access) {
      set({ initialized: true });
      return;
    }
    try {
      // /auth/me 若 access 过期，request() 会自动 silent refresh 并重试，无需在此重复 refresh 逻辑
      const user = await authApi.me();
      set({ token: localStorage.getItem("access_token"), user, initialized: true });
    } catch {
      // access 与 refresh 均失效：保持登出态
      clearTokens();
      set({ token: null, user: null, initialized: true });
    }
  },
}));
