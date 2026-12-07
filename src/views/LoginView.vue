<template>
  <div class="login-view">
    <n-card class="login-card" :bordered="false">
      <div class="login-header">
        <n-icon size="48" color="#6366f1"><FilmOutline /></n-icon>
        <h2>影库管家</h2>
        <p>媒体资产管理桌面应用</p>
      </div>
      <n-tabs v-model:value="activeTab" type="line" animated>
        <n-tab-pane name="login" tab="登录">
          <n-form ref="loginFormRef" :model="loginForm" :rules="loginRules" @submit.prevent="handleLogin">
            <n-form-item label="用户名" path="username">
              <n-input v-model:value="loginForm.username" placeholder="请输入用户名" />
            </n-form-item>
            <n-form-item label="密码" path="password">
              <n-input v-model:value="loginForm.password" type="password" show-password-on="click" placeholder="请输入密码" />
            </n-form-item>
            <n-button type="primary" block :loading="loading" @click="handleLogin">登录</n-button>
          </n-form>
        </n-tab-pane>
        <n-tab-pane name="register" tab="注册">
          <n-form ref="registerFormRef" :model="registerForm" :rules="registerRules" @submit.prevent="handleRegister">
            <n-form-item label="用户名" path="username">
              <n-input v-model:value="registerForm.username" placeholder="请输入用户名" />
            </n-form-item>
            <n-form-item label="显示名称" path="displayName">
              <n-input v-model:value="registerForm.displayName" placeholder="请输入显示名称（可选）" />
            </n-form-item>
            <n-form-item label="密码" path="password">
              <n-input v-model:value="registerForm.password" type="password" show-password-on="click" placeholder="请输入密码" />
            </n-form-item>
            <n-button type="primary" block :loading="loading" @click="handleRegister">注册</n-button>
          </n-form>
        </n-tab-pane>
      </n-tabs>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive } from "vue";
import { useRouter } from "vue-router";
import { NCard, NTabs, NTabPane, NForm, NFormItem, NInput, NButton, NIcon, useMessage } from "naive-ui";
import { FilmOutline } from "@vicons/ionicons5";
import { useAuthStore } from "@/stores/auth";

const router = useRouter();
const authStore = useAuthStore();
const message = useMessage();

const activeTab = ref("login");
const loading = ref(false);
const loginFormRef = ref();
const registerFormRef = ref();

const loginForm = reactive({ username: "", password: "" });
const registerForm = reactive({ username: "", displayName: "", password: "" });

const loginRules = {
  username: { required: true, message: "请输入用户名", trigger: "blur" },
  password: { required: true, message: "请输入密码", trigger: "blur" },
};
const registerRules = {
  username: { required: true, message: "请输入用户名", trigger: "blur" },
  password: { required: true, message: "请输入密码", trigger: "blur" },
};

async function handleLogin() {
  try {
    await loginFormRef.value?.validate();
    loading.value = true;
    await authStore.login(loginForm.username, loginForm.password);
    message.success("登录成功");
    router.push("/");
  } catch (e: any) {
    message.error(e?.message || "登录失败");
  } finally {
    loading.value = false;
  }
}

async function handleRegister() {
  try {
    await registerFormRef.value?.validate();
    loading.value = true;
    await authStore.register(registerForm.username, registerForm.password, registerForm.displayName || undefined);
    message.success("注册成功");
    router.push("/");
  } catch (e: any) {
    message.error(e?.message || "注册失败");
  } finally {
    loading.value = false;
  }
}
</script>

<style scoped>
.login-view {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100vh;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
}
.login-card {
  width: 420px;
  border-radius: 16px;
  box-shadow: 0 20px 60px rgba(0, 0, 0, 0.15);
}
.login-header {
  text-align: center;
  margin-bottom: 24px;
}
.login-header h2 {
  margin: 12px 0 4px;
  font-size: 24px;
}
.login-header p {
  color: #94a3b8;
  font-size: 14px;
  margin: 0;
}
</style>
