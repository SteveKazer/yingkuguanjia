<template>
  <div class="gallery-view">
    <n-card :bordered="false">
      <n-title>画廊</n-title>
      <n-spin :show="loading">
        <n-grid :cols="3" :x-gap="16" :y-gap="16" responsive="screen" style="margin-top: 16px">
          <n-gi v-for="g in galleries" :key="g.id">
            <n-card hoverable>
              <div class="gallery-cover">
                <n-icon size="48" color="#6366f1"><ColorPaletteOutline /></n-icon>
              </div>
              <div class="gallery-title">{{ g.title }}</div>
              <div class="gallery-desc">{{ g.description }}</div>
            </n-card>
          </n-gi>
        </n-grid>
        <n-empty v-if="!loading && galleries.length === 0" description="暂无画廊" style="padding: 60px 0" />
      </n-spin>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { NCard, NTitle, NSpin, NGrid, NGi, NEmpty, NIcon } from "naive-ui";
import { ColorPaletteOutline } from "@vicons/ionicons5";
import { invoke } from "@tauri-apps/api/core";
import type { Gallery } from "@/types/media";

const loading = ref(false);
const galleries = ref<Gallery[]>([]);

onMounted(async () => {
  loading.value = true;
  try { galleries.value = await invoke<Gallery[]>("get_gallery_list"); }
  finally { loading.value = false; }
});
</script>

<style scoped>
.gallery-cover { height: 140px; display: flex; align-items: center; justify-content: center; border-radius: 8px; background: #f8fafc; }
.gallery-title { font-size: 16px; font-weight: 600; margin-top: 12px; }
.gallery-desc { font-size: 13px; color: #94a3b8; margin-top: 4px; }
</style>
