<template>
  <div class="artist-list-view">
    <n-card :bordered="false">
      <n-title>艺术家</n-title>
      <n-spin :show="loading">
        <n-grid :cols="4" :x-gap="16" :y-gap="16" responsive="screen" style="margin-top: 16px">
          <n-gi v-for="artist in artists" :key="artist.id">
            <n-card hoverable @click="router.push({ name: 'ArtistDetail', params: { id: artist.id! } })">
              <div class="artist-avatar">
                <n-icon size="40" color="#6366f1"><PeopleOutline /></n-icon>
              </div>
              <div class="artist-name">{{ artist.name }}</div>
            </n-card>
          </n-gi>
        </n-grid>
        <n-empty v-if="!loading && artists.length === 0" description="暂无艺术家" style="padding: 60px 0" />
      </n-spin>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useRouter } from "vue-router";
import { NCard, NTitle, NSpin, NGrid, NGi, NEmpty, NIcon } from "naive-ui";
import { PeopleOutline } from "@vicons/ionicons5";
import { invoke } from "@tauri-apps/api/core";
import type { Artist } from "@/types/media";

const router = useRouter();
const loading = ref(false);
const artists = ref<Artist[]>([]);

onMounted(async () => {
  loading.value = true;
  try { artists.value = await invoke<Artist[]>("get_artist_list"); }
  finally { loading.value = false; }
});
</script>

<style scoped>
.artist-avatar { height: 80px; display: flex; align-items: center; justify-content: center; border-radius: 8px; background: #f1f5f9; }
.artist-name { text-align: center; font-size: 14px; font-weight: 500; padding: 8px 0; }
</style>
