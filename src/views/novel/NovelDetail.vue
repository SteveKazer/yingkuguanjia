<template>
  <div class="novel-detail-view">
    <n-card :bordered="false">
      <n-button @click="router.back()" text style="margin-bottom: 16px">
        <template #icon><n-icon><ArrowBackOutline /></n-icon></template> 返回
      </n-button>
      <n-spin :show="loading">
        <div v-if="novel" class="novel-detail">
          <div class="novel-header">
            <div class="novel-cover">
              <n-icon size="48" color="#6366f1"><BookOutline /></n-icon>
            </div>
            <div class="novel-info">
              <h2>{{ novel.title }}</h2>
              <p v-if="novel.author">作者: {{ novel.author }}</p>
              <p v-if="novel.description">{{ novel.description }}</p>
              <n-tag size="small">共 {{ novel.total_chapters }} 章</n-tag>
            </div>
          </div>
          <n-divider />
          <n-tabs v-model:value="activeTab" type="line" animated>
            <n-tab-pane name="chapters" tab="章节目录">
              <n-spin :show="chapterLoading">
                <n-list>
                  <n-list-item v-for="ch in chapters" :key="ch.id">
                    <n-thing :title="ch.title" :description="`第 ${ch.sort_order} 章`">
                      <template #footer>{{ ch.created_at }}</template>
                    </n-thing>
                  </n-list-item>
                </n-list>
                <n-empty v-if="!chapterLoading && chapters.length === 0" description="暂无章节" />
              </n-spin>
            </n-tab-pane>
            <n-tab-pane name="edit" tab="编辑">
              <n-space vertical>
                <n-input v-model:value="editTitle" placeholder="章节标题" />
                <n-input v-model:value="editContent" type="textarea" :rows="10" placeholder="章节内容" />
                <n-button type="primary" @click="handleSaveChapter">保存章节</n-button>
              </n-space>
            </n-tab-pane>
          </n-tabs>
        </div>
        <n-empty v-else description="小说不存在" style="padding: 60px 0" />
      </n-spin>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter, useRoute } from "vue-router";
import { NCard, NButton, NIcon, NSpin, NEmpty, NTabs, NTabPane, NList, NListItem, NThing, NDivider, NTag, NInput, NSpace, useMessage } from "naive-ui";
import { ArrowBackOutline, BookOutline } from "@vicons/ionicons5";
import { invoke } from "@tauri-apps/api/core";
import type { Novel, Chapter } from "@/types/media";

const router = useRouter();
const route = useRoute();
const message = useMessage();
const loading = ref(false);
const chapterLoading = ref(false);
const novel = ref<Novel | null>(null);
const chapters = ref<Chapter[]>([]);
const activeTab = ref("chapters");
const editTitle = ref("");
const editContent = ref("");

async function loadNovel() {
  loading.value = true;
  try {
    novel.value = await invoke<Novel | null>("get_novel_detail", { id: Number(route.params.id) });
    if (novel.value) {
      await loadChapters();
    }
  } finally {
    loading.value = false;
  }
}

async function loadChapters() {
  if (!novel.value?.id) return;
  chapterLoading.value = true;
  try {
    chapters.value = await invoke<Chapter[]>("get_chapters", { novelId: novel.value.id });
  } finally {
    chapterLoading.value = false;
  }
}

async function handleSaveChapter() {
  if (!novel.value?.id || !editTitle.value.trim()) {
    message.warning("请输入章节标题");
    return;
  }
  await invoke("save_chapter", {
    novelId: novel.value.id,
    title: editTitle.value,
    content: editContent.value || null,
    sortOrder: chapters.value.length + 1,
  });
  message.success("章节已保存");
  editTitle.value = "";
  editContent.value = "";
  await loadChapters();
}

onMounted(loadNovel);
</script>

<style scoped>
.novel-header { display: flex; gap: 24px; align-items: flex-start; }
.novel-cover { width: 100px; height: 140px; display: flex; align-items: center; justify-content: center; border-radius: 8px; background: #f1f5f9; flex-shrink: 0; }
.novel-info h2 { margin: 0 0 8px; }
.novel-info p { color: #64748b; font-size: 14px; margin: 4px 0; }
</style>
