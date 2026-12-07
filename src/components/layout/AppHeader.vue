<template>
  <n-layout-header bordered class="app-header">
    <div class="header-left">
      <n-button quaternary circle @click="$emit('toggle-collapse')">
        <template #icon><n-icon size="20"><MenuOutline /></n-icon></template>
      </n-button>
      <n-input
        v-model:value="searchQuery"
        placeholder="搜索媒体库..."
        clearable
        style="width: 300px"
        @keyup.enter="handleSearch"
      >
        <template #prefix><n-icon><SearchOutline /></n-icon></template>
      </n-input>
    </div>
    <div class="header-right">
      <n-space>
        <n-button quaternary @click="scanDialog = true">
          <template #icon><n-icon><CloudUploadOutline /></n-icon></template>
          扫描库
        </n-button>
        <n-dropdown :options="userMenuOptions" @select="handleUserMenu">
          <n-button quaternary>
            <template #icon><n-icon><PersonCircleOutline /></n-icon></template>
            {{ authStore.displayName }}
          </n-button>
        </n-dropdown>
      </n-space>
    </div>

    <n-modal v-model:show="scanDialog" preset="card" title="扫描媒体库" style="width: 500px">
      <n-space vertical>
        <n-input v-model:value="scanPath" placeholder="输入要扫描的目录路径" />
        <n-button type="primary" block :loading="scanning" @click="handleScan">
          开始扫描
        </n-button>
      </n-space>
      <template #feedback v-if="scanResult">
        <n-descriptions :column="1" label-placement="left" bordered style="margin-top: 16px">
          <n-descriptions-item label="扫描文件">{{ scanResult.scanned }}</n-descriptions-item>
          <n-descriptions-item label="成功导入">{{ scanResult.imported }}</n-descriptions-item>
          <n-descriptions-item label="跳过">{{ scanResult.skipped }}</n-descriptions-item>
          <n-descriptions-item v-if="scanResult.errors.length" label="错误">
            <n-scrollbar style="max-height: 200px">
              <div v-for="(err, i) in scanResult.errors" :key="i" style="font-size: 12px; color: #94a3b8">{{ err }}</div>
            </n-scrollbar>
          </n-descriptions-item>
        </n-descriptions>
      </template>
    </n-modal>
  </n-layout-header>
</template>

<script setup lang="ts">
import { ref, h } from "vue";
import { useRouter } from "vue-router";
import { NLayoutHeader, NButton, NIcon, NInput, NSpace, NModal, NDropdown, NScrollbar, NDescriptions, NDescriptionsItem } from "naive-ui";
import { MenuOutline, SearchOutline, CloudUploadOutline, PersonCircleOutline } from "@vicons/ionicons5";
import { useMediaStore } from "@/stores/media";
import { useAuthStore } from "@/stores/auth";

defineProps<{ collapsed: boolean }>();
const emit = defineEmits<{ toggleCollapse: [] }>();

const router = useRouter();
const mediaStore = useMediaStore();
const authStore = useAuthStore();

const searchQuery = ref("");
const scanDialog = ref(false);
const scanPath = ref("");
const scanning = ref(false);
const scanResult = ref<Awaited<ReturnType<typeof mediaStore.scanLibrary>> | null>(null);

const userMenuOptions = [
  { label: "设置", key: "config" },
  { label: "许可证", key: "license" },
  { type: "divider", key: "d" },
  { label: "退出登录", key: "logout" },
];

function handleSearch() {
  if (searchQuery.value.trim()) {
    mediaStore.searchMedia(searchQuery.value.trim());
    router.push({ name: "Home" });
  }
}

async function handleScan() {
  if (!scanPath.value.trim()) return;
  scanning.value = true;
  scanResult.value = null;
  try {
    scanResult.value = await mediaStore.scanLibrary([scanPath.value.trim()]);
    await mediaStore.loadMedia();
  } finally {
    scanning.value = false;
  }
}

function handleUserMenu(key: string) {
  if (key === "logout") {
    authStore.logout();
    router.push("/login");
  } else if (key === "config") {
    router.push({ name: "Config" });
  } else if (key === "license") {
    router.push({ name: "License" });
  }
}
</script>

<style scoped>
.app-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 20px;
  height: 56px;
}
.header-left, .header-right {
  display: flex;
  align-items: center;
  gap: 12px;
}
</style>
