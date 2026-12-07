<template>
  <div class="license-view">
    <n-card :bordered="false">
      <n-title>许可证</n-title>
      <n-spin :show="loading">
        <n-space vertical style="margin-top: 20px">
          <n-alert :type="hasLicense ? 'success' : 'warning'" :title="hasLicense ? '已激活' : '未激活'">
            {{ hasLicense ? '许可证已激活，可使用全部功能' : '请激活许可证以使用全部功能' }}
          </n-alert>
          <n-input v-model:value="licenseKey" placeholder="输入许可证密钥 (XXXX-XXXX-XXXX-XXXX)" :disabled="hasLicense" />
          <n-button type="primary" :loading="activating" :disabled="hasLicense || !licenseKey" @click="handleActivate">
            激活许可证
          </n-button>
        </n-space>
      </n-spin>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { NCard, NTitle, NSpin, NSpace, NAlert, NInput, NButton } from "naive-ui";
import { invoke } from "@tauri-apps/api/core";
import { useMessage } from "naive-ui";

const message = useMessage();
const loading = ref(false);
const activating = ref(false);
const hasLicense = ref(false);
const licenseKey = ref("");

onMounted(async () => {
  loading.value = true;
  try { hasLicense.value = await invoke<boolean>("check_license"); }
  finally { loading.value = false; }
});

async function handleActivate() {
  activating.value = true;
  try {
    const ok = await invoke<boolean>("activate_license", { licenseKey: licenseKey.value });
    if (ok) {
      message.success("许可证已激活");
      hasLicense.value = true;
    } else {
      message.error("激活失败");
    }
  } catch (e: any) {
    message.error(e?.message || "激活失败");
  } finally { activating.value = false; }
}
</script>
