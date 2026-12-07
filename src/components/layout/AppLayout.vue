<template>
  <n-layout has-sider style="height: 100vh">
    <n-layout-sider
      bordered
      collapse-mode="width"
      :collapsed-width="64"
      :width="220"
      show-trigger="bar"
    >
      <div class="sidebar-logo">
        <n-icon size="28" color="#6366f1">
          <FilmOutline />
        </n-icon>
        <span v-if="!collapsed" class="logo-text">影库管家</span>
      </div>
      <n-menu
        :collapsed="collapsed"
        :collapsed-width="64"
        :options="menuOptions"
        :value="activeKey"
        @update:value="handleMenuSelect"
      />
    </n-layout-sider>
    <n-layout>
      <AppHeader :collapsed="collapsed" @toggle-collapse="collapsed = !collapsed" />
      <n-layout-content content-style="padding: 20px;">
        <router-view />
      </n-layout-content>
    </n-layout>
  </n-layout>
</template>

<script setup lang="ts">
import { ref, computed, h } from "vue";
import { useRouter, useRoute } from "vue-router";
import { NLayout, NLayoutSider, NMenu, NIcon, NLayoutContent } from "naive-ui";
import { FilmOutline, VideocamOutline, ImagesOutline, MusicalNotesOutline, DocumentTextOutline, BookOutline, PeopleOutline, ColorPaletteOutline, StarOutline, TimeOutline, SettingsOutline, ShieldCheckmarkOutline } from "@vicons/ionicons5";
import AppHeader from "./AppHeader.vue";

const router = useRouter();
const route = useRoute();
const collapsed = ref(false);

const menuOptions = [
  { label: "首页", key: "Home", icon: () => h(NIcon, null, { default: () => h(FilmOutline) }) },
  { label: "视频库", key: "Videos", icon: () => h(NIcon, null, { default: () => h(VideocamOutline) }) },
  { label: "图片库", key: "Images", icon: () => h(NIcon, null, { default: () => h(ImagesOutline) }) },
  { label: "音乐库", key: "Music", icon: () => h(NIcon, null, { default: () => h(MusicalNotesOutline) }) },
  { label: "文章", key: "Articles", icon: () => h(NIcon, null, { default: () => h(DocumentTextOutline) }) },
  { label: "小说", key: "Novels", icon: () => h(NIcon, null, { default: () => h(BookOutline) }) },
  { label: "艺术家", key: "Artists", icon: () => h(NIcon, null, { default: () => h(PeopleOutline) }) },
  { label: "画廊", key: "Galleries", icon: () => h(NIcon, null, { default: () => h(ColorPaletteOutline) }) },
  { label: "标签管理", key: "Tags", icon: () => h(NIcon, null, { default: () => h(ColorPaletteOutline) }) },
  { label: "收藏", key: "Favorites", icon: () => h(NIcon, null, { default: () => h(StarOutline) }) },
  { label: "历史", key: "History", icon: () => h(NIcon, null, { default: () => h(TimeOutline) }) },
  { label: "设置", key: "Config", icon: () => h(NIcon, null, { default: () => h(SettingsOutline) }) },
  { label: "许可证", key: "License", icon: () => h(NIcon, null, { default: () => h(ShieldCheckmarkOutline) }) },
];

const activeKey = computed(() => (route.name as string) || "Home");

function handleMenuSelect(key: string) {
  router.push({ name: key });
}
</script>

<style scoped>
.sidebar-logo {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 16px 20px;
  height: 64px;
}
.logo-text {
  font-size: 18px;
  font-weight: 700;
  color: #1e293b;
  white-space: nowrap;
}
</style>
