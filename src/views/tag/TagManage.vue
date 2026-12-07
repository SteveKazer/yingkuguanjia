<template>
  <div class="tag-view">
    <n-card :bordered="false">
      <n-space justify="space-between" align="center" style="margin-bottom: 16px">
        <n-title>标签管理</n-title>
        <n-button @click="showCreate = true">
          <template #icon><n-icon><AddOutline /></n-icon></template>
          新建标签
        </n-button>
      </n-space>
      <n-spin :show="loading">
        <n-grid :cols="4" :x-gap="12" :y-gap="12" responsive="screen">
          <n-gi v-for="tag in tags" :key="tag.id">
            <n-tag
              :color="tag.color ? { color: tag.color, textColor: '#fff', borderColor: tag.color } : undefined"
              closable
              @close="handleDelete(tag.id!)"
              size="large"
              style="cursor: pointer; justify-content: center"
            >
              {{ tag.name }}
            </n-tag>
          </n-gi>
        </n-grid>
        <n-empty v-if="!loading && tags.length === 0" description="暂无标签" style="padding: 60px 0" />
      </n-spin>
    </n-card>
    <n-modal v-model:show="showCreate" preset="card" title="新建标签" style="width: 400px">
      <n-space vertical>
        <n-input v-model:value="newTag.name" placeholder="标签名称" />
        <n-color-picker v-model:value="newTag.color" />
        <n-button type="primary" block @click="handleCreate">创建</n-button>
      </n-space>
    </n-modal>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { NCard, NSpace, NButton, NIcon, NSpin, NGrid, NGi, NEmpty, NTag, NModal, NInput, NColorPicker, useMessage } from "naive-ui";
import { AddOutline } from "@vicons/ionicons5";
import { invoke } from "@tauri-apps/api/core";
import type { Tag } from "@/types/media";

const message = useMessage();
const loading = ref(false);
const tags = ref<Tag[]>([]);
const showCreate = ref(false);
const newTag = reactive({ name: "", color: "#6366f1" });

async function loadTags() {
  loading.value = true;
  try { tags.value = await invoke<Tag[]>("get_all_tags"); }
  finally { loading.value = false; }
}

async function handleCreate() {
  if (!newTag.name.trim()) return;
  await invoke("create_tag", { name: newTag.name, color: newTag.color, parentId: null });
  message.success("标签已创建");
  showCreate.value = false;
  newTag.name = "";
  await loadTags();
}

async function handleDelete(id: number) {
  await invoke("delete_tag", { id });
  message.success("标签已删除");
  await loadTags();
}

onMounted(loadTags);
</script>
