<template>
  <div class="image-detail-view">
    <n-card :bordered="false">
      <n-button @click="router.back()" text style="margin-bottom: 16px">
        <template #icon><n-icon><ArrowBackOutline /></n-icon></template> 返回
      </n-button>
      <n-spin :show="loading">
        <div v-if="image" class="detail-content">
          <div class="image-viewer">
            <img v-if="image.file_path" :src="convertFileSrc(image.file_path)" style="max-width: 100%; max-height: 500px; border-radius: 8px" />
            <n-empty v-else description="无法加载图片" />
          </div>
          <n-descriptions :column="2" bordered style="margin-top: 20px">
            <n-descriptions-item label="标题">{{ image.title }}</n-descriptions-item>
            <n-descriptions-item label="类型">图片</n-descriptions-item>
            <n-descriptions-item label="文件路径">{{ image.file_path }}</n-descriptions-item>
            <n-descriptions-item label="文件大小">{{ mediaStore.formatSize(image.file_size) }}</n-descriptions-item>
            <n-descriptions-item label="分辨率">{{ image.resolution || '未知' }}</n-descriptions-item>
            <n-descriptions-item label="创建时间">{{ image.created_at }}</n-descriptions-item>
            <n-descriptions-item label="描述" :span="2">{{ image.description || '无描述' }}</n-descriptions-item>
          </n-descriptions>
        </div>
        <n-empty v-else description="图片不存在" style="padding: 60px 0" />
      </n-spin>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter, useRoute } from "vue-router";
import { convertFileSrc } from "@tauri-apps/api/core";
import { NCard, NButton, NIcon, NSpin, NEmpty, NDescriptions, NDescriptionsItem } from "naive-ui";
import { ArrowBackOutline } from "@vicons/ionicons5";
import { useMediaStore } from "@/stores/media";

const router = useRouter();
const route = useRoute();
const mediaStore = useMediaStore();
const loading = ref(false);
const image = computed(() => mediaStore.currentMedia);

async function loadImage() {
  loading.value = true;
  try {
    await mediaStore.loadMediaDetail(Number(route.params.id));
  } finally {
    loading.value = false;
  }
}

onMounted(loadImage);
</script>

<style scoped>
.image-viewer {
  background: #f8fafc;
  border-radius: 8px;
  padding: 20px;
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 300px;
}
</style>
