<template>
  <div class="home-view">
    <n-grid :cols="3" :x-gap="20" :y-gap="20" responsive="screen">
      <n-gi span="3">
        <n-card title="媒体库概览" :bordered="false">
          <n-grid :cols="4" :x-gap="16">
            <n-gi>
              <n-statistic label="视频" :value="mediaStore.videoCount" />
            </n-gi>
            <n-gi>
              <n-statistic label="图片" :value="mediaStore.imageCount" />
            </n-gi>
            <n-gi>
              <n-statistic label="音乐" :value="mediaStore.audioCount" />
            </n-gi>
            <n-gi>
              <n-statistic label="总大小" :value="mediaStore.formatSize(mediaStore.stats.total_size)" />
            </n-gi>
          </n-grid>
        </n-card>
      </n-gi>

      <n-gi span="1">
        <n-card title="最近视频" :bordered="false">
          <n-spin :show="mediaStore.loading">
            <n-space vertical>
              <div
                v-for="item in recentVideos"
                :key="item.id"
                class="media-card"
                @click="goToVideo(item.id!)"
              >
                <div class="media-thumb">
                  <n-icon size="32" color="#6366f1"><VideocamOutline /></n-icon>
                </div>
                <div class="media-info">
                  <div class="media-title">{{ item.title }}</div>
                  <div class="media-meta">{{ mediaStore.formatSize(item.file_size) }}</div>
                </div>
              </div>
              <n-empty v-if="!mediaStore.loading && recentVideos.length === 0" description="暂无视频" />
            </n-space>
          </n-spin>
        </n-card>
      </n-gi>

      <n-gi span="1">
        <n-card title="最近图片" :bordered="false">
          <n-spin :show="mediaStore.loading">
            <n-space vertical>
              <div
                v-for="item in recentImages"
                :key="item.id"
                class="media-card"
                @click="goToImage(item.id!)"
              >
                <div class="media-thumb">
                  <n-icon size="32" color="#f59e0b"><ImageOutline /></n-icon>
                </div>
                <div class="media-info">
                  <div class="media-title">{{ item.title }}</div>
                  <div class="media-meta">{{ mediaStore.formatSize(item.file_size) }}</div>
                </div>
              </div>
              <n-empty v-if="!mediaStore.loading && recentImages.length === 0" description="暂无图片" />
            </n-space>
          </n-spin>
        </n-card>
      </n-gi>

      <n-gi span="1">
        <n-card title="最近音乐" :bordered="false">
          <n-spin :show="mediaStore.loading">
            <n-space vertical>
              <div
                v-for="item in recentMusic"
                :key="item.id"
                class="media-card"
              >
                <div class="media-thumb">
                  <n-icon size="32" color="#10b981"><MusicalNotesOutline /></n-icon>
                </div>
                <div class="media-info">
                  <div class="media-title">{{ item.title }}</div>
                  <div class="media-meta">{{ mediaStore.formatSize(item.file_size) }}</div>
                </div>
              </div>
              <n-empty v-if="!mediaStore.loading && recentMusic.length === 0" description="暂无音乐" />
            </n-space>
          </n-spin>
        </n-card>
      </n-gi>
    </n-grid>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import { NGrid, NGi, NCard, NStatistic, NSpin, NSpace, NEmpty, NIcon } from "naive-ui";
import { VideocamOutline, ImageOutline, MusicalNotesOutline } from "@vicons/ionicons5";
import { useMediaStore } from "@/stores/media";

const router = useRouter();
const mediaStore = useMediaStore();

const recentVideos = computed(() => mediaStore.mediaList.filter(m => m.media_type === "video").slice(0, 8));
const recentImages = computed(() => mediaStore.mediaList.filter(m => m.media_type === "image").slice(0, 8));
const recentMusic = computed(() => mediaStore.mediaList.filter(m => m.media_type === "audio").slice(0, 8));

function goToVideo(id: number) { router.push({ name: "VideoDetail", params: { id } }); }
function goToImage(id: number) { router.push({ name: "ImageDetail", params: { id } }); }

onMounted(async () => {
  await mediaStore.loadStats();
  await mediaStore.loadMedia();
});
</script>

<style scoped>
.media-card {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px;
  border-radius: 8px;
  cursor: pointer;
  transition: background 0.2s;
}
.media-card:hover {
  background: #f8fafc;
}
.media-thumb {
  width: 48px;
  height: 48px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 8px;
  background: #f1f5f9;
  flex-shrink: 0;
}
.media-info { min-width: 0; flex: 1; }
.media-title {
  font-size: 14px;
  font-weight: 500;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.media-meta { font-size: 12px; color: #94a3b8; margin-top: 2px; }
</style>
