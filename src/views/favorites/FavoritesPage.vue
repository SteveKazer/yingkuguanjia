<template>
  <div class="favorites-view">
    <n-card :bordered="false">
      <n-title>收藏</n-title>
      <n-spin :show="loading">
        <n-grid :cols="4" :x-gap="12" :y-gap="12" responsive="screen" style="margin-top: 16px">
          <n-gi v-for="fav in favorites" :key="fav.id">
            <n-card hoverable>
              <div class="fav-thumb">
                <n-icon size="32" color="#6366f1"><StarOutline /></n-icon>
              </div>
              <div class="fav-title">媒体 #{{ fav.media_id }}</div>
            </n-card>
          </n-gi>
        </n-grid>
        <n-empty v-if="!loading && favorites.length === 0" description="暂无收藏" style="padding: 60px 0" />
      </n-spin>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { NCard, NTitle, NSpin, NGrid, NGi, NEmpty, NIcon } from "naive-ui";
import { StarOutline } from "@vicons/ionicons5";
import { invoke } from "@tauri-apps/api/core";
import type { Favorite } from "@/types/media";
import { useAuthStore } from "@/stores/auth";

const authStore = useAuthStore();
const loading = ref(false);
const favorites = ref<Favorite[]>([]);

onMounted(async () => {
  if (!authStore.user?.id) return;
  loading.value = true;
  try { favorites.value = await invoke<Favorite[]>("get_favorites", { userId: authStore.user.id }); }
  finally { loading.value = false; }
});
</script>

<style scoped>
.fav-thumb { height: 80px; display: flex; align-items: center; justify-content: center; border-radius: 8px; background: #fef3c7; }
.fav-title { text-align: center; font-size: 13px; margin-top: 8px; }
</style>
