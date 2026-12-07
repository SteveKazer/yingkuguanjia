<template>
  <div class="video-list-view">
    <n-card :bordered="false">
      <n-space justify="space-between" align="center" style="margin-bottom: 16px">
        <n-title>视频库</n-title>
        <n-space>
          <n-button @click="showImport = true">
            <template #icon><n-icon><AddOutline /></n-icon></template>
            导入视频
          </n-button>
          <n-button @click="showDedup = true">
            <template #icon><n-icon><CopyOutline /></n-icon></template>
            去重检测
          </n-button>
        </n-space>
      </n-space>

      <n-spin :show="mediaStore.loading">
        <n-grid :cols="4" :x-gap="16" :y-gap="16" responsive="screen">
          <n-gi v-for="item in videos" :key="item.id">
            <n-card
              hoverable
              class="video-card"
              @click="router.push({ name: 'VideoDetail', params: { id: item.id! } })"
            >
              <div class="video-thumb">
                <n-icon size="48" color="#6366f1"><VideocamOutline /></n-icon>
                <span class="video-duration">{{ formatDuration(item.duration) }}</span>
              </div>
              <div class="video-info">
                <div class="video-title">{{ item.title }}</div>
                <div class="video-meta">
                  <n-tag size="small" type="info" v-if="item.resolution">{{ item.resolution }}</n-tag>
                  <span>{{ mediaStore.formatSize(item.file_size) }}</span>
                </div>
              </div>
            </n-card>
          </n-gi>
        </n-grid>
        <n-empty v-if="!mediaStore.loading && videos.length === 0" description="暂无视频，点击导入添加" style="padding: 60px 0" />
      </n-spin>
    </n-card>

    <n-modal v-model:show="showImport" preset="card" title="导入视频" style="width: 500px">
      <n-space vertical>
        <n-input v-model:value="importPath" placeholder="输入视频文件路径" />
        <n-input v-model:value="importTitle" placeholder="标题（可选）" />
        <n-button type="primary" block :loading="importing" @click="handleImport">导入</n-button>
      </n-space>
    </n-modal>

    <n-modal v-model:show="showDedup" preset="card" title="去重检测" style="width: 600px">
      <n-spin :show="dedupLoading">
        <n-descriptions v-if="dedupResult" :column="1" bordered>
          <n-descriptions-item label="重复组数">{{ dedupResult.duplicates_found }}</n-descriptions-item>
          <n-descriptions-item v-for="(dup, i) in dedupResult.duplicates" :key="i" :label="`重复 #${i + 1}`">
            ID #{{ dup[0] }} ↔ ID #{{ dup[1] }}
          </n-descriptions-item>
        </n-descriptions>
        <n-empty v-else description="点击检测按钮扫描重复" />
        <n-button style="margin-top: 16px" @click="handleDedup">开始检测</n-button>
      </n-spin>
    </n-modal>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import { NCard, NSpace, NButton, NIcon, NGrid, NGi, NTag, NSpin, NEmpty, NModal, NInput, NDescriptions, NDescriptionsItem } from "naive-ui";
import { AddOutline, CopyOutline, VideocamOutline } from "@vicons/ionicons5";
import { useMediaStore } from "@/stores/media";
import { invoke } from "@tauri-apps/api/core";
import type { DedupResult } from "@/types/media";

const router = useRouter();
const mediaStore = useMediaStore();

const videos = computed(() => mediaStore.mediaList.filter(m => m.media_type === "video"));
const showImport = ref(false);
const showDedup = ref(false);
const importPath = ref("");
const importTitle = ref("");
const importing = ref(false);
const dedupLoading = ref(false);
const dedupResult = ref<DedupResult | null>(null);

function formatDuration(seconds: number): string {
  if (!seconds) return "00:00";
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = Math.floor(seconds % 60);
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}` : `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

async function handleImport() {
  if (!importPath.value.trim()) return;
  importing.value = true;
  try {
    await mediaStore.importVideo(importPath.value.trim(), importTitle.value.trim() || undefined);
    await mediaStore.loadMedia("video");
    showImport.value = false;
    importPath.value = "";
    importTitle.value = "";
  } finally {
    importing.value = false;
  }
}

async function handleDedup() {
  dedupLoading.value = true;
  try {
    dedupResult.value = await invoke<DedupResult>("dedup_videos");
  } finally {
    dedupLoading.value = false;
  }
}

onMounted(() => mediaStore.loadMedia("video"));
</script>

<style scoped>
.video-card { cursor: pointer; }
.video-thumb {
  height: 140px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: #f8fafc;
  border-radius: 8px;
  position: relative;
}
.video-duration {
  position: absolute;
  bottom: 8px;
  right: 8px;
  background: rgba(0, 0, 0, 0.7);
  color: white;
  padding: 2px 8px;
  border-radius: 4px;
  font-size: 12px;
}
.video-info { padding: 12px 0 0; }
.video-title {
  font-size: 14px;
  font-weight: 500;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.video-meta {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 4px;
  font-size: 12px;
  color: #94a3b8;
}
</style>
