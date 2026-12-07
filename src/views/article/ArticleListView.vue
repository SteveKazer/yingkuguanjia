<template>
  <div class="article-list-view">
    <n-card :bordered="false">
      <n-title>文章</n-title>
      <n-spin :show="loading">
        <n-grid :cols="2" :x-gap="20" :y-gap="20" responsive="screen" style="margin-top: 16px">
          <n-gi v-for="article in articles" :key="article.id">
            <n-card hoverable @click="router.push({ name: 'ArticleDetail', params: { id: article.id! } })">
              <div class="article-title">{{ article.title }}</div>
              <div class="article-meta">
                <n-tag size="small" type="info">{{ article.word_count }} 字</n-tag>
                <span>{{ article.author }}</span>
                <span>{{ article.created_at }}</span>
              </div>
            </n-card>
          </n-gi>
        </n-grid>
        <n-empty v-if="!loading && articles.length === 0" description="暂无文章" style="padding: 60px 0" />
      </n-spin>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useRouter } from "vue-router";
import { NCard, NTitle, NSpin, NGrid, NGi, NTag, NEmpty } from "naive-ui";
import { invoke } from "@tauri-apps/api/core";
import type { Article } from "@/types/media";

const router = useRouter();
const loading = ref(false);
const articles = ref<Article[]>([]);

async function loadArticles() {
  loading.value = true;
  try { articles.value = await invoke<Article[]>("get_article_list"); }
  finally { loading.value = false; }
}
onMounted(loadArticles);
</script>

<style scoped>
.article-title { font-size: 16px; font-weight: 600; margin-bottom: 8px; }
.article-meta { display: flex; gap: 12px; font-size: 12px; color: #94a3b8; align-items: center; }
</style>
