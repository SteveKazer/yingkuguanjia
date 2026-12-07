<template>
  <div class="history-view">
    <n-card :bordered="false">
      <n-space justify="space-between" align="center" style="margin-bottom: 16px">
        <h2 style="margin: 0; font-size: 18px">历史记录</h2>
        <n-button @click="handleClear" :disabled="history.length === 0">清空历史</n-button>
      </n-space>
      <n-spin :show="loading">
        <n-list>
          <n-list-item v-for="item in history" :key="item.id">
            <n-thing :title="`媒体 #${item.media_id}`" :description="item.action">
              <template #footer>{{ item.created_at }}</template>
            </n-thing>
          </n-list-item>
        </n-list>
        <n-empty v-if="!loading && history.length === 0" description="暂无历史" style="padding: 60px 0" />
      </n-spin>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { NCard, NSpace, NButton, NSpin, NList, NListItem, NThing, NEmpty, useMessage } from "naive-ui";
import { invoke } from "@tauri-apps/api/core";
import type { HistoryItem } from "@/types/media";
import { useAuthStore } from "@/stores/auth";

const message = useMessage();
const authStore = useAuthStore();
const loading = ref(false);
const history = ref<HistoryItem[]>([]);

async function loadHistory() {
  if (!authStore.user?.id) return;
  loading.value = true;
  try { history.value = await invoke<HistoryItem[]>("get_history", { userId: authStore.user.id, limit: 100 }); }
  finally { loading.value = false; }
}

async function handleClear() {
  if (!authStore.user?.id) return;
  await invoke("clear_history", { userId: authStore.user.id });
  message.success("历史已清空");
  await loadHistory();
}

onMounted(loadHistory);
</script>
