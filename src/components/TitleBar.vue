<template>
  <div class="title-bar">
    <div class="title-bar-center">
      <el-icon size="18" color="var(--el-color-primary)"><Monitor /></el-icon>
      <span class="app-title-short">AI</span>
      <span class="app-title-separator">·</span>
      <el-icon size="16" color="var(--el-color-primary)" class="module-icon">
        <Component :is="moduleIcon" />
      </el-icon>
      <span class="module-name">{{ moduleName }}</span>
    </div>
    <div v-if="isTauri" class="window-controls">
      <button class="win-btn" @click="minimizeWindow" :title="themeStore.t('common.minimize')">
        <el-icon><Minus /></el-icon>
      </button>
      <button class="win-btn" @click="maximizeWindow" :title="themeStore.t('common.maximize')">
        <el-icon><FullScreen /></el-icon>
      </button>
      <button class="win-btn win-btn-close" @click="closeWindow" :title="themeStore.t('common.close')">
        <el-icon><Close /></el-icon>
      </button>
    </div>
  </div>
</template>

<script setup>
import { ref, computed } from "vue";
import { useRoute } from "vue-router";
import { useThemeStore } from "../stores/theme";
import {
  HomeFilled,
  Monitor,
  Top,
  Collection,
  Document,
  Setting,
} from "@element-plus/icons-vue";

const themeStore = useThemeStore();
const route = useRoute();

const moduleIcon = computed(() => {
  const iconMap = {
    Home: HomeFilled,
    Operations: Top,
    DataManage: Collection,
    Logs: Document,
    Settings: Setting,
  };
  return iconMap[route.name] || HomeFilled;
});

const moduleName = computed(() => {
  const moduleKey = {
    Home: "titleBar.home",
    Operations: "titleBar.downloads",
    DataManage: "titleBar.dataManage",
    Logs: "titleBar.logs",
    Settings: "titleBar.settings",
  }[route.name] || "titleBar.default";
  return themeStore.t(moduleKey);
});

const isTauri = ref(false);
const appWindow = ref(null);

async function initTauriWindow() {
  try {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    appWindow.value = getCurrentWindow();
    isTauri.value = true;
  } catch {
    // Not running inside Tauri — window controls disabled
    isTauri.value = false;
  }
}

initTauriWindow();

function minimizeWindow() {
  appWindow.value?.minimize();
}

function maximizeWindow() {
  appWindow.value?.toggleMaximize();
}

function closeWindow() {
  appWindow.value?.close();
}
</script>

<style scoped>
.title-bar {
  height: 36px;
  background-color: var(--el-bg-color-overlay);
  border-bottom: 1px solid var(--el-border-color-light);
  -webkit-app-region: drag;
  flex-shrink: 0;
  padding: 0;
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
}

.title-bar-center {
  height: 100%;
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  -webkit-app-region: drag;
  padding: 0 120px;
}

.title-bar-center .el-icon {
  -webkit-app-region: no-drag;
}

.app-title-short {
  font-size: 0.65rem;
  font-weight: 700;
  color: var(--el-color-primary);
  letter-spacing: 0.5px;
}

.app-title-separator {
  font-size: 0.6rem;
  color: var(--el-text-color-secondary);
  font-weight: 300;
}

.module-icon {
  display: flex;
  align-items: center;
}

.module-name {
  font-size: 0.65rem;
  font-weight: 500;
  color: var(--el-text-color-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.window-controls {
  position: absolute;
  right: 12px;
  top: 50%;
  transform: translateY(-50%);
  -webkit-app-region: no-drag;
  display: flex;
  align-items: center;
}

.win-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 30px;
  border: none;
  background: transparent;
  color: var(--el-text-color-secondary);
  cursor: pointer;
  border-radius: 4px;
  transition: color 0.2s ease, background-color 0.2s ease;
}

.win-btn:hover {
  color: var(--el-text-color-primary);
  background-color: var(--el-fill-color-light);
}

.win-btn-close:hover {
  color: #fff;
  background-color: var(--el-color-danger);
}
</style>
