<template>
  <div class="config-view">
    <n-card :bordered="false">
      <n-title>设置</n-title>
      <n-form label-placement="left" :label-width="120" style="margin-top: 20px">
        <n-form-item label="默认扫描路径">
          <n-input v-model:value="config.scan_paths" placeholder="多个路径用逗号分隔" />
        </n-form-item>
        <n-form-item label="缩略图尺寸">
          <n-input-number v-model:value="config.thumbnail_size" :min="50" :max="500" />
        </n-form-item>
        <n-form-item label="主题">
          <n-select v-model:value="config.theme" :options="themeOptions" />
        </n-form-item>
        <n-form-item label="语言">
          <n-select v-model:value="config.language" :options="languageOptions" />
        </n-form-item>
        <n-form-item>
          <n-button type="primary" @click="handleSave">保存设置</n-button>
        </n-form-item>
      </n-form>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { NCard, NTitle, NForm, NFormItem, NInput, NInputNumber, NSelect, NButton, useMessage } from "naive-ui";
import { useConfigStore } from "@/stores/config";

const message = useMessage();
const configStore = useConfigStore();

const config = reactive({
  scan_paths: "",
  thumbnail_size: 200,
  theme: "light",
  language: "zh-CN",
});

const themeOptions = [
  { label: "浅色", value: "light" },
  { label: "深色", value: "dark" },
  { label: "跟随系统", value: "system" },
];
const languageOptions = [
  { label: "简体中文", value: "zh-CN" },
  { label: "English", value: "en-US" },
];

async function handleSave() {
  await configStore.setConfig("scan_paths", config.scan_paths);
  await configStore.setConfig("thumbnail_size", String(config.thumbnail_size));
  await configStore.setConfig("theme", config.theme);
  await configStore.setConfig("language", config.language);
  message.success("设置已保存");
}

onMounted(async () => {
  await configStore.loadAll();
  config.scan_paths = configStore.config["scan_paths"] || "";
  config.thumbnail_size = parseInt(configStore.config["thumbnail_size"] || "200");
  config.theme = configStore.config["theme"] || "light";
  config.language = configStore.config["language"] || "zh-CN";
});
</script>
