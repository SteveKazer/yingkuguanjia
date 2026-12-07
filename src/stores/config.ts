import { defineStore } from "pinia";
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";

export const useConfigStore = defineStore("config", () => {
  const config = ref<Record<string, string>>({});

  async function loadConfig(key: string) {
    const value = await invoke<string | null>("get_config", { key });
    if (value !== null) config.value[key] = value;
    return value;
  }

  async function setConfig(key: string, value: string) {
    await invoke("set_config", { key, value });
    config.value[key] = value;
  }

  async function loadAll() {
    const keys = ["scan_paths", "auto_scan", "thumbnail_size", "theme", "language"];
    for (const key of keys) {
      await loadConfig(key);
    }
  }

  return { config, loadConfig, setConfig, loadAll };
});
