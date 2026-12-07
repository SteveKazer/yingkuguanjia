<template>
  <div class="image-list-view">
    <n-card :bordered="false">
      <n-space justify="space-between" align="center" style="margin-bottom: 16px">
        <n-title>图片库</n-title>
        <n-button @click="showImport = true">
          <template #icon><n-icon><AddOutline /></n-icon></template>
          导入图片
        </n-button>
      </n-space>
      <n-spin :show="mediaStore.loading">
        <n-grid :cols="5" :x-gap="12" :y-gap="12" responsive="screen">
          <n-gi v-for="item in images" :key="item.id">
            <n-card hoverable class="image-card" @click="router.push({ name: 'ImageDetail', params: { id: item.id! } })">
              <div class="image-thumb" :style="{ background: gradient(item.id) }">
                <n-icon size="40" color="white"><ImageOutline /></n-icon>
              </div>
              <div class="image-info">
                <div class="image-title">{{ item.title }}</div>
                <div class="image-meta">{{ mediaStore.formatSize(item.file_size) }}</div>
              </div>
            </n-card>
          </n-gi>
        </n-grid>
        <n-empty v-if="!mediaStore.loading && images.length === 0" description="暂无图片" style="padding: 60px 0" />
      </n-spin>
    </n-card>
    <n-modal v-model:show="showImport" preset="card" title="导入图片" style="width: 500px">
      <n-space vertical>
        <n-input v-model:value="importPath" placeholder="输入图片文件路径" />
        <n-button type="primary" block :loading="importing" @click="handleImport">导入</n-button>
      </n-space>
    </n-modal>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import { NCard, NSpace, NButton, NIcon, NGrid, NGi, NSpin, NEmpty, NModal, NInput } from "naive-ui";
import { AddOutline, ImageOutline } from "@vicons/ionicons5";
import { useMediaStore } from "@/stores/media";

const router = useRouter();
const mediaStore = useMediaStore();
const showImport = ref(false);
const importPath = ref("");
const importing = ref(false);

const images = computed(() => mediaStore.mediaList.filter(m => m.media_type === "image"));

const gradients = ["#667eea", "#764ba2", "#f093fb", "#4facfe", "#43e97b", "#fa709a", "#fee140", "#30cfd0"];
function gradient(id?: number) {
  return `linear-gradient(135deg, ${gradients[(id || 0) % gradients.length]}, ${gradients[(id || 1) % gradients.length]})`;
}

async function handleImport() {
  if (!importPath.value.trim()) return;
  importing.value = true;
  try {
    await mediaStore.importImage(importPath.value.trim());
    await mediaStore.loadMedia("image");
    showImport.value = false;
    importPath.value = "";
  } finally { importing.value = false; }
}

onMounted(() => mediaStore.loadMedia("image"));
</script>

<style scoped>
.image-card { cursor: pointer; }
.image-thumb { height: 120px; display: flex; align-items: center; justify-content: center; border-radius: 8px; }
.image-info { padding: 8px 0 0; }
.image-title { font-size: 13px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.image-meta { font-size: 11px; color: #94a3b8; margin-top: 2px; }
</style>
