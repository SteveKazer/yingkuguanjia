<template>
  <div class="music-list-view">
    <n-card :bordered="false">
      <n-space justify="space-between" align="center" style="margin-bottom: 16px">
        <n-title>音乐库</n-title>
        <n-button @click="showImport = true">
          <template #icon><n-icon><AddOutline /></n-icon></template>
          导入音乐
        </n-button>
      </n-space>
      <n-spin :show="mediaStore.loading">
        <n-data-table :columns="columns" :data="music" :bordered="false" />
        <n-empty v-if="!mediaStore.loading && music.length === 0" description="暂无音乐" style="padding: 60px 0" />
      </n-spin>
    </n-card>
    <n-modal v-model:show="showImport" preset="card" title="导入音乐" style="width: 500px">
      <n-space vertical>
        <n-input v-model:value="importPath" placeholder="输入音频文件路径" />
        <n-button type="primary" block :loading="importing" @click="handleImport">导入</n-button>
      </n-space>
    </n-modal>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, h, onMounted } from "vue";
import { NCard, NSpace, NButton, NIcon, NSpin, NEmpty, NModal, NInput, NDataTable, NTag } from "naive-ui";
import { AddOutline } from "@vicons/ionicons5";
import { useMediaStore } from "@/stores/media";
import type { DataTableColumns } from "naive-ui";

const mediaStore = useMediaStore();
const showImport = ref(false);
const importPath = ref("");
const importing = ref(false);

const music = computed(() => mediaStore.mediaList.filter(m => m.media_type === "audio"));

const columns: DataTableColumns = [
  { title: "标题", key: "title" },
  { title: "大小", key: "file_size", render: (row: any) => mediaStore.formatSize(row.file_size) },
  { title: "时长", key: "duration", render: (row: any) => {
    const m = Math.floor(row.duration / 60);
    const s = Math.floor(row.duration % 60);
    return `${m}:${String(s).padStart(2, "0")}`;
  }},
  { title: "编码", key: "codec", render: (row: any) => row.codec || "未知" },
];

async function handleImport() {
  if (!importPath.value.trim()) return;
  importing.value = true;
  try {
    await mediaStore.importMusic(importPath.value.trim());
    await mediaStore.loadMedia("audio");
    showImport.value = false;
    importPath.value = "";
  } finally { importing.value = false; }
}

onMounted(() => mediaStore.loadMedia("audio"));
</script>
