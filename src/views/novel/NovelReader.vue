<template>
  <div class="novel-view">
    <n-card :bordered="false">
      <n-grid :cols="3" :x-gap="20" :y-gap="20" responsive="screen">
        <n-gi span="1">
          <n-card title="小说列表" :bordered="false">
            <n-spin :show="loading">
              <n-menu :options="novelOptions" @update:value="selectNovel" />
            </n-spin>
          </n-card>
        </n-gi>
        <n-gi span="2">
          <n-card v-if="currentNovel" :title="currentNovel.title" :bordered="false">
            <n-tabs v-model:value="activeChapter">
              <n-tab-pane v-for="ch in chapters" :key="ch.id" :name="String(ch.id)" :tab="ch.title">
                <div class="chapter-content" v-if="ch.content" v-html="ch.content"></div>
                <n-empty v-else description="章节内容为空" />
              </n-tab-pane>
            </n-tabs>
          </n-card>
          <n-empty v-else description="选择一部小说开始阅读" />
        </n-gi>
      </n-grid>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, h } from "vue";
import { NCard, NGrid, NGi, NSpin, NMenu, NTabs, NTabPane, NEmpty } from "naive-ui";
import { invoke } from "@tauri-apps/api/core";
import type { Novel, Chapter } from "@/types/media";

const loading = ref(false);
const novels = ref<Novel[]>([]);
const currentNovel = ref<Novel | null>(null);
const chapters = ref<Chapter[]>([]);
const activeChapter = ref("");

const novelOptions = ref<any[]>([]);

async function loadNovels() {
  loading.value = true;
  try {
    novels.value = await invoke<Novel[]>("get_novel_list");
    novelOptions.value = novels.value.map(n => ({ label: n.title, key: String(n.id) }));
  } finally { loading.value = false; }
}

async function selectNovel(key: string) {
  const id = Number(key);
  currentNovel.value = novels.value.find(n => String(n.id) === key) || null;
  chapters.value = await invoke<Chapter[]>("get_chapters", { novelId: id });
  if (chapters.value.length > 0) activeChapter.value = String(chapters.value[0].id);
}

onMounted(loadNovels);
</script>

<style scoped>
.chapter-content { line-height: 1.8; font-size: 15px; }
</style>
