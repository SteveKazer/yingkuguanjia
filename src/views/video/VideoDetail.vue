<template>
  <div class="video-detail-view">
    <n-card :bordered="false">
      <n-space justify="space-between" align="center" style="margin-bottom: 16px">
        <n-button @click="router.back()" text>
          <template #icon><n-icon><ArrowBackOutline /></n-icon></template>
          返回
        </n-button>
        <n-space>
          <n-button @click="showTranscode = true" :disabled="!video">
            <template #icon><n-icon><SwapHorizontalOutline /></n-icon></template>
            转码
          </n-button>
          <n-button @click="showSubtitle = true" :disabled="!video">
            <template #icon><n-icon><DocumentTextOutline /></n-icon></template>
            字幕
          </n-button>
        </n-space>
      </n-space>

      <n-spin :show="loading">
        <div v-if="video" class="detail-content">
          <div class="player-container">
            <video
              v-if="video.file_path"
              :src="convertFileSrc(video.file_path)"
              controls
              style="width: 100%; max-height: 500px; border-radius: 8px; background: #000"
            />
            <n-empty v-else description="无法播放视频" />
          </div>

          <n-descriptions :column="2" bordered style="margin-top: 20px">
            <n-descriptions-item label="标题">{{ video.title }}</n-descriptions-item>
            <n-descriptions-item label="类型">视频</n-descriptions-item>
            <n-descriptions-item label="文件路径">{{ video.file_path }}</n-descriptions-item>
            <n-descriptions-item label="文件大小">{{ mediaStore.formatSize(video.file_size) }}</n-descriptions-item>
            <n-descriptions-item label="时长">{{ formatDuration(video.duration) }}</n-descriptions-item>
            <n-descriptions-item label="分辨率">{{ video.resolution || '未知' }}</n-descriptions-item>
            <n-descriptions-item label="编码">{{ video.codec || '未知' }}</n-descriptions-item>
            <n-descriptions-item label="比特率">{{ video.bitrate ? `${video.bitrate} bps` : '未知' }}</n-descriptions-item>
            <n-descriptions-item label="评分">
              <n-rate :value="video.rating" readonly />
            </n-descriptions-item>
            <n-descriptions-item label="创建时间">{{ video.created_at }}</n-descriptions-item>
            <n-descriptions-item label="描述" :span="2">{{ video.description || '无描述' }}</n-descriptions-item>
          </n-descriptions>
        </div>
        <n-empty v-else description="视频不存在" style="padding: 60px 0" />
      </n-spin>
    </n-card>

    <n-modal v-model:show="showTranscode" preset="card" title="视频转码" style="width: 500px">
      <n-space vertical>
        <n-form label-placement="left" :label-width="80">
          <n-form-item label="输出格式">
            <n-select v-model:value="transcodeForm.output_format" :options="formatOptions" />
          </n-form-item>
          <n-form-item label="分辨率">
            <n-select v-model:value="transcodeForm.resolution" :options="resolutionOptions" clearable />
          </n-form-item>
          <n-form-item label="编码器">
            <n-select v-model:value="transcodeForm.codec" :options="codecOptions" clearable />
          </n-form-item>
          <n-form-item label="比特率(kbps)">
            <n-input-number v-model:value="transcodeForm.bitrate" :min="0" />
          </n-form-item>
        </n-form>
        <n-button type="primary" block :loading="transcoding" @click="handleTranscode">开始转码</n-button>
      </n-space>
    </n-modal>

    <n-modal v-model:show="showSubtitle" preset="card" title="字幕生成" style="width: 500px">
      <n-space vertical>
        <p>将基于视频内容生成 SRT 字幕文件</p>
        <n-button type="primary" block :loading="subtitleLoading" @click="handleSubtitle">生成字幕</n-button>
        <n-alert v-if="subtitleResult" type="success" style="margin-top: 12px">
          字幕已生成: {{ subtitleResult }}
        </n-alert>
      </n-space>
    </n-modal>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, reactive } from "vue";
import { useRouter, useRoute } from "vue-router";
import { convertFileSrc } from "@tauri-apps/api/core";
import { NCard, NSpace, NButton, NIcon, NSpin, NEmpty, NDescriptions, NDescriptionsItem, NRate, NModal, NForm, NFormItem, NSelect, NInputNumber, NAlert } from "naive-ui";
import { ArrowBackOutline, SwapHorizontalOutline, DocumentTextOutline } from "@vicons/ionicons5";
import { useMediaStore } from "@/stores/media";
import { invoke } from "@tauri-apps/api/core";
import type { TranscodeResult } from "@/types/media";

const router = useRouter();
const route = useRoute();
const mediaStore = useMediaStore();

const loading = ref(true);
const video = computed(() => mediaStore.currentMedia);
const showTranscode = ref(false);
const showSubtitle = ref(false);
const transcoding = ref(false);
const subtitleLoading = ref(false);
const subtitleResult = ref("");

const transcodeForm = reactive({
  media_id: 0,
  output_format: "mp4",
  resolution: null as string | null,
  codec: null as string | null,
  bitrate: null as number | null,
});

const formatOptions = [
  { label: "MP4", value: "mp4" },
  { label: "MKV", value: "mkv" },
  { label: "AVI", value: "avi" },
  { label: "MOV", value: "mov" },
];
const resolutionOptions = [
  { label: "4K (3840x2160)", value: "3840:2160" },
  { label: "1080p (1920x1080)", value: "1920:1080" },
  { label: "720p (1280x720)", value: "1280:720" },
  { label: "480p (854x480)", value: "854:480" },
];
const codecOptions = [
  { label: "H.264", value: "h264" },
  { label: "H.265/HEVC", value: "h265" },
  { label: "VP9", value: "vp9" },
  { label: "AV1", value: "av1" },
];

function formatDuration(seconds: number): string {
  if (!seconds) return "00:00";
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = Math.floor(seconds % 60);
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}` : `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

async function loadVideo() {
  loading.value = true;
  const id = Number(route.params.id);
  await mediaStore.loadMediaDetail(id);
  if (mediaStore.currentMedia) {
    transcodeForm.media_id = id;
  }
  loading.value = false;
}

async function handleTranscode() {
  transcoding.value = true;
  try {
    const result = await invoke<TranscodeResult>("transcode_video", {
      request: transcodeForm,
    });
    if (result.success) {
      showTranscode.value = false;
    }
  } finally {
    transcoding.value = false;
  }
}

async function handleSubtitle() {
  if (!video.value?.id) return;
  subtitleLoading.value = true;
  try {
    subtitleResult.value = await invoke<string>("generate_subtitle", {
      mediaId: video.value.id,
    });
  } finally {
    subtitleLoading.value = false;
  }
}

onMounted(loadVideo);
</script>

<style scoped>
.player-container {
  background: #000;
  border-radius: 8px;
  overflow: hidden;
}
</style>
