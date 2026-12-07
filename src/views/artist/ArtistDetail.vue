<template>
  <div class="artist-detail-view">
    <n-card :bordered="false">
      <n-button @click="router.back()" text style="margin-bottom: 16px">
        <template #icon><n-icon><ArrowBackOutline /></n-icon></template> 返回
      </n-button>
      <n-spin :show="loading">
        <div v-if="artist" class="artist-detail">
          <div class="artist-header">
            <div class="artist-avatar-lg">
              <n-icon size="64" color="#6366f1"><PeopleOutline /></n-icon>
            </div>
            <div>
              <h2>{{ artist.name }}</h2>
              <p v-if="artist.bio">{{ artist.bio }}</p>
            </div>
          </div>
        </div>
        <n-empty v-else description="艺术家不存在" />
      </n-spin>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useRouter, useRoute } from "vue-router";
import { NCard, NButton, NIcon, NSpin, NEmpty } from "naive-ui";
import { ArrowBackOutline, PeopleOutline } from "@vicons/ionicons5";
import { invoke } from "@tauri-apps/api/core";
import type { Artist } from "@/types/media";

const router = useRouter();
const route = useRoute();
const loading = ref(false);
const artist = ref<Artist | null>(null);

onMounted(async () => {
  loading.value = true;
  try { artist.value = await invoke<Artist | null>("get_artist_detail", { id: Number(route.params.id) }); }
  finally { loading.value = false; }
});
</script>

<style scoped>
.artist-header { display: flex; gap: 24px; align-items: center; }
.artist-avatar-lg { width: 100px; height: 100px; display: flex; align-items: center; justify-content: center; border-radius: 12px; background: #f1f5f9; }
</style>
