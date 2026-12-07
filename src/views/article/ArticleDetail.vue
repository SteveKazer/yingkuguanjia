<template>
  <div class="article-detail-view">
    <n-card :bordered="false">
      <n-button @click="router.back()" text style="margin-bottom: 16px">
        <template #icon><n-icon><ArrowBackOutline /></n-icon></template> 返回
      </n-button>
      <n-spin :show="loading">
        <article v-if="article">
          <h1>{{ article.title }}</h1>
          <div class="article-meta">
            <span>{{ article.author }}</span>
            <span>{{ article.created_at }}</span>
            <n-tag size="small">{{ article.word_count }} 字</n-tag>
          </div>
          <div class="article-body" v-html="article.content"></div>
        </article>
        <n-empty v-else description="文章不存在" />
      </n-spin>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useRouter, useRoute } from "vue-router";
import { NCard, NButton, NIcon, NSpin, NEmpty, NTag } from "naive-ui";
import { ArrowBackOutline } from "@vicons/ionicons5";
import { invoke } from "@tauri-apps/api/core";
import type { Article } from "@/types/media";

const router = useRouter();
const route = useRoute();
const loading = ref(false);
const article = ref<Article | null>(null);

onMounted(async () => {
  loading.value = true;
  try { article.value = await invoke<Article | null>("get_article_detail", { id: Number(route.params.id) }); }
  finally { loading.value = false; }
});
</script>

<style scoped>
.article-meta { display: flex; gap: 12px; align-items: center; margin: 12px 0 24px; font-size: 13px; color: #94a3b8; }
.article-body { line-height: 1.8; font-size: 15px; }
</style>
