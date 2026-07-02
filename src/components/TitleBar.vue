<template>
  <div class="title-bar">
    <div class="title-bar-center">
      <el-icon size="18" color="var(--app-accent)"><Monitor /></el-icon>
      <span class="app-title-short">AI</span>
      <span class="app-title-separator">·</span>
      <el-icon size="16" color="var(--app-accent)" class="module-icon">
        <Component :is="moduleIcon" />
      </el-icon>
      <span class="module-name">{{ moduleName }}</span>
    </div>
    <div v-if="isTauri" class="window-controls">
      <button class="win-btn win-btn-minimize" @click="minimizeWindow" :title="themeStore.t('common.minimize')">
        <el-icon><Minus /></el-icon>
      </button>
      <button class="win-btn win-btn-maximize" @click="maximizeWindow" :title="themeStore.t('common.maximize')">
        <el-icon><FullScreen /></el-icon>
      </button>
      <button class="win-btn win-btn-close" @click="closeWindow" :title="themeStore.t('common.close')">
        <el-icon><Close /></el-icon>
      </button>
    </div>

    <el-dialog
      v-model="showExitDialog"
      :title="themeStore.t('exitConfirm.title')"
      width="420px"
      :close-on-click-modal="false"
      :close-on-press-escape="true"
      @close="onExitDialogClose"
    >
      <div class="exit-dialog-content">
        <p class="exit-dialog-message">
          {{ themeStore.t('exitConfirm.hasActiveDownloads', { count: activeDownloadCount }) }}
        </p>
        <p class="exit-dialog-hint">
          {{ themeStore.t('exitConfirm.message') }}
        </p>
      </div>
      <template #footer>
        <div class="exit-dialog-footer">
          <el-button @click="cancelExit">
            {{ themeStore.t('exitConfirm.cancel') }}
          </el-button>
          <el-button type="warning" @click="pauseAllAndExit">
            {{ themeStore.t('exitConfirm.pauseAll') }}
          </el-button>
          <el-button type="danger" @click="clearAllAndExit">
            {{ themeStore.t('exitConfirm.clearAll') }}
          </el-button>
        </div>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { useRoute } from "vue-router";
import { useThemeStore } from "../stores/theme";
import { useDownloadStore } from "../stores/download";
import { useToastStore } from "../stores/toast";
import { invoke } from "@tauri-apps/api/core";
import {
  HomeFilled,
  Monitor,
  Top,
  Collection,
  Document,
  Setting,
} from "@element-plus/icons-vue";

const themeStore = useThemeStore();
const downloadStore = useDownloadStore();
const toastStore = useToastStore();
const route = useRoute();

const moduleIcon = computed(() => {
  const iconMap: Record<string, any> = {
    Home: HomeFilled,
    Operations: Top,
    DataManage: Collection,
    Logs: Document,
    Settings: Setting,
  };
  return iconMap[route.name as string] || HomeFilled;
});

const moduleName = computed(() => {
  const moduleKeyMap: Record<string, string> = {
    Home: "titleBar.home",
    Operations: "titleBar.downloads",
    DataManage: "titleBar.dataManage",
    Logs: "titleBar.logs",
    Settings: "titleBar.settings",
  };
  const key = moduleKeyMap[route.name as string];
  if (key) return themeStore.t(key);
  return themeStore.t("titleBar.default");
});

const isTauri = ref(false);
const appWindow = ref<{ minimize: () => void; toggleMaximize: () => void; close: () => void } | null>(null);
const showExitDialog = ref(false);

const activeDownloadCount = computed(() => {
  return downloadStore.tasks.filter(
    (t) => t.status === "downloading" || t.status === "pending" || t.status === "processing"
  ).length;
});

async function initTauriWindow() {
  try {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    appWindow.value = getCurrentWindow();
    isTauri.value = true;
  } catch {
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

async function closeWindow() {
  // Check if we should show the exit confirmation
  if (activeDownloadCount.value > 0) {
    try {
      const settings = await invoke<Record<string, unknown>>("get_settings");
      const showConfirm = settings.show_exit_download_confirm !== false;
      if (showConfirm) {
        showExitDialog.value = true;
        return;
      }
    } catch {
      // If we can't get settings, show the dialog anyway
      showExitDialog.value = true;
      return;
    }
  }
  appWindow.value?.close();
}

function cancelExit() {
  showExitDialog.value = false;
}

function onExitDialogClose() {
  // Dialog closed without choosing - do nothing
}

async function pauseAllAndExit() {
  showExitDialog.value = false;
  try {
    const activeTasks = downloadStore.tasks.filter(
      (t) => t.status === "downloading" || t.status === "pending" || t.status === "processing"
    );
    for (const task of activeTasks) {
      try {
        await downloadStore.pauseDownload(task.id);
      } catch {
        // Ignore individual pause errors
      }
    }
    toastStore.success(themeStore.t('exitConfirm.pauseSuccess'));
  } catch {
    // Ignore errors
  }
  appWindow.value?.close();
}

async function clearAllAndExit() {
  showExitDialog.value = false;
  try {
    const activeTasks = downloadStore.tasks.filter(
      (t) => t.status === "downloading" || t.status === "pending" || t.status === "processing"
    );
    for (const task of activeTasks) {
      try {
        await downloadStore.cancelDownload(task.id);
      } catch {
        // Ignore individual cancel errors
      }
    }
    toastStore.success(themeStore.t('exitConfirm.clearSuccess'));
  } catch {
    // Ignore errors
  }
  appWindow.value?.close();
}
</script>

<style scoped>
.title-bar {
  height: var(--app-titlebar-height);
  background: var(--app-surface-muted);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border-bottom: 1px solid var(--app-border);
  box-shadow: var(--app-shadow-panel);
  -webkit-app-region: drag;
  flex-shrink: 0;
  padding: 0;
  position: relative;
  z-index: 10;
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
  gap: 7px;
  -webkit-app-region: drag;
  padding: 0 120px;
}

.title-bar-center .el-icon {
  -webkit-app-region: no-drag;
}

.app-title-short {
  font-size: 0.6875rem;
  font-weight: 700;
  color: var(--app-accent);
  letter-spacing: 0.3px;
}

.app-title-separator {
  font-size: 0.625rem;
  color: var(--app-text-tertiary);
  font-weight: 300;
}

.module-icon {
  display: flex;
  align-items: center;
}

.module-name {
  font-size: 0.75rem;
  font-weight: 600;
  color: var(--app-text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  letter-spacing: -0.01em;
}

.window-controls {
  position: absolute;
  right: 10px;
  top: 50%;
  transform: translateY(-50%);
  -webkit-app-region: no-drag;
  display: flex;
  align-items: center;
  gap: 2px;
}

.win-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 28px;
  border: none;
  background: transparent;
  color: var(--app-text-secondary);
  cursor: pointer;
  border-radius: var(--app-radius-sm);
  transition: color 0.15s ease, background-color 0.15s ease;
}

.win-btn:hover {
  color: var(--app-text-primary);
}

.win-btn-minimize:hover {
  background-color: var(--el-fill-color-light);
}

.win-btn-maximize:hover {
  background-color: var(--el-fill-color-light);
}

.win-btn-close:hover {
  color: #fff;
  background-color: #ff453a;
}

.exit-dialog-content {
  text-align: center;
  padding: var(--app-space-md) 0;
}

.exit-dialog-message {
  font-size: 1rem;
  font-weight: 600;
  color: var(--app-text-primary);
  margin-bottom: var(--app-space-sm);
}

.exit-dialog-hint {
  font-size: 0.875rem;
  color: var(--app-text-secondary);
  margin-bottom: 0;
}

.exit-dialog-footer {
  display: flex;
  justify-content: flex-end;
  gap: var(--app-space-sm);
}
</style>
