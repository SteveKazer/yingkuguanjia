import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { MediaItem, MediaStats, ScanResult } from "@/types/media";

export const useMediaStore = defineStore("media", () => {
  const mediaList = ref<MediaItem[]>([]);
  const currentMedia = ref<MediaItem | null>(null);
  const stats = ref<MediaStats>({ total: 0, by_type: {}, total_size: 0 });
  const loading = ref(false);

  const videoCount = computed(() => stats.value.by_type["video"] || 0);
  const imageCount = computed(() => stats.value.by_type["image"] || 0);
  const audioCount = computed(() => stats.value.by_type["audio"] || 0);

  async function scanLibrary(paths: string[]) {
    loading.value = true;
    try {
      const result = await invoke<ScanResult>("scan_media_library", { paths });
      await loadStats();
      return result;
    } finally {
      loading.value = false;
    }
  }

  async function loadMedia(type?: string, offset = 0, limit = 50) {
    loading.value = true;
    try {
      mediaList.value = await invoke<MediaItem[]>("get_media_list", {
        mediaType: type || null,
        offset,
        limit,
      });
    } finally {
      loading.value = false;
    }
  }

  async function loadMediaDetail(id: number) {
    const detail = await invoke<MediaItem | null>("get_media_detail", { id });
    currentMedia.value = detail || null;
    return detail;
  }

  async function searchMedia(query: string) {
    loading.value = true;
    try {
      mediaList.value = await invoke<MediaItem[]>("search_media", { query });
    } finally {
      loading.value = false;
    }
  }

  async function loadStats() {
    stats.value = await invoke<MediaStats>("get_media_stats");
  }

  async function deleteMedia(id: number) {
    await invoke("delete_media", { id });
    await loadStats();
  }

  async function importVideo(filePath: string, title?: string) {
    return await invoke<number>("import_video", { filePath, title: title || null });
  }

  async function importImage(filePath: string, title?: string) {
    return await invoke<number>("import_image", { filePath, title: title || null });
  }

  async function importMusic(filePath: string, title?: string) {
    return await invoke<number>("import_music", { filePath, title: title || null });
  }

  function formatSize(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
  }

  return {
    mediaList,
    currentMedia,
    stats,
    loading,
    videoCount,
    imageCount,
    audioCount,
    scanLibrary,
    loadMedia,
    loadMediaDetail,
    searchMedia,
    loadStats,
    deleteMedia,
    importVideo,
    importImage,
    importMusic,
    formatSize,
  };
});
