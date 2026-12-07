import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { User } from "@/types/media";

export const useAuthStore = defineStore("auth", () => {
  const token = ref<string>(localStorage.getItem("token") || "");
  const user = ref<User | null>(null);

  const isLoggedIn = computed(() => !!token.value);
  const username = computed(() => user.value?.username || "");
  const displayName = computed(() => user.value?.display_name || user.value?.username || "");

  async function login(username: string, password: string) {
    const res = await invoke<{ token: string; user: User }>("login", {
      req: { username, password },
    });
    token.value = res.token;
    user.value = res.user;
    localStorage.setItem("token", res.token);
    return res;
  }

  async function register(username: string, password: string, displayName?: string) {
    const res = await invoke<{ token: string; user: User }>("register", {
      req: { username, password, display_name: displayName || null },
    });
    token.value = res.token;
    user.value = res.user;
    localStorage.setItem("token", res.token);
    return res;
  }

  async function fetchCurrentUser() {
    if (!token.value) return null;
    user.value = await invoke<User | null>("get_current_user", { token: token.value });
    return user.value;
  }

  function logout() {
    token.value = "";
    user.value = null;
    localStorage.removeItem("token");
  }

  return { token, user, isLoggedIn, username, displayName, login, register, fetchCurrentUser, logout };
});
