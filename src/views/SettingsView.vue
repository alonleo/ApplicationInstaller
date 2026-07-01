<template>
  <div class="settings-view page-view">
    <EmptyState v-if="!settingsLoaded" compact>
      <template #icon>
        <el-icon class="is-loading" :size="32" color="var(--app-accent)">
          <Loading />
        </el-icon>
      </template>
    </EmptyState>

    <div v-else class="settings-content">
      <el-form :model="form" label-position="left" label-width="180px" size="default">
        <el-card shadow="never" class="settings-card">
          <template #header>
            <span class="settings-card-title">{{ themeStore.t('settings.basicSettings') }}</span>
          </template>
          <el-form-item :label="themeStore.t('settings.downloadDir')">
            <el-input v-model="form.download_dir" :placeholder="themeStore.t('settings.downloadDir')">
              <template #append>
                <el-button @click="selectDownloadDir">{{ themeStore.t('settings.select') }}</el-button>
              </template>
            </el-input>
          </el-form-item>
          <el-form-item :label="themeStore.t('settings.installDir')">
            <el-input v-model="form.install_dir" :placeholder="themeStore.t('settings.installDir')">
              <template #append>
                <el-button @click="selectInstallDir">{{ themeStore.t('settings.select') }}</el-button>
              </template>
            </el-input>
          </el-form-item>

          <el-row :gutter="20">
            <el-col :span="12">
              <el-form-item :label="themeStore.t('settings.maxConcurrent')">
                <el-input-number v-model="form.max_concurrent_downloads" :min="1" :max="10" />
              </el-form-item>
            </el-col>
            <el-col :span="12">
              <el-form-item :label="themeStore.t('settings.speedLimit')">
                <div v-if="form.download_speed_limit === 0" class="unlimited-display">
                  <el-tag size="small" type="info">{{ themeStore.t('settings.unlimited') }}</el-tag>
                  <el-button size="small" plain @click="form.download_speed_limit = 1024" style="margin-left: 8px">
                    {{ themeStore.t('settings.speedLimit') }}
                  </el-button>
                </div>
                <template v-else>
                  <el-input-number v-model="form.download_speed_limit" :min="1" :max="100000" :step="100" />
                  <el-button size="small" plain @click="form.download_speed_limit = 0" style="margin-left: 8px">
                    {{ themeStore.t('settings.unlimited') }}
                  </el-button>
                </template>
              </el-form-item>
            </el-col>
          </el-row>
          <el-form-item :label="themeStore.t('settings.downloadThreads')">
            <el-input-number v-model="form.download_threads" :min="1" :max="16" />
            <span class="form-hint">{{ themeStore.t('settings.threadsHint') }}</span>
          </el-form-item>
          <el-form-item :label="themeStore.t('settings.nameExclusionRules')">
            <el-input v-model="form.name_exclusion_rules" :placeholder="themeStore.t('settings.nameExclusionRulesPlaceholder')" />
            <span class="form-hint">{{ themeStore.t('settings.nameExclusionRulesHint') }}</span>
          </el-form-item>
          <el-row :gutter="20">
            <el-col :span="12">
              <el-form-item :label="themeStore.t('settings.nameExclusionCaseSensitive')">
                <el-switch v-model="form.name_exclusion_case_sensitive" />
              </el-form-item>
            </el-col>
            <el-col :span="12">
              <el-form-item :label="themeStore.t('settings.nameRemoveSpaces')">
                <el-switch v-model="form.name_remove_spaces" />
              </el-form-item>
            </el-col>
          </el-row>
          <el-row :gutter="20">
            <el-col :span="12">
              <el-form-item :label="themeStore.t('settings.showJumpDownloadConfirm')">
                <el-switch v-model="form.show_jump_download_confirm" />
              </el-form-item>
            </el-col>
            <el-col :span="12">
              <el-form-item :label="themeStore.t('settings.showExitDownloadConfirm')">
                <el-switch v-model="form.show_exit_download_confirm" />
              </el-form-item>
            </el-col>
          </el-row>
        </el-card>

        <el-card shadow="never" class="settings-card">
          <template #header>
            <span class="settings-card-title">{{ themeStore.t('settings.appSettings') }}</span>
          </template>
          <el-form-item :label="themeStore.t('settings.autoCheckUpdates')">
            <el-switch v-model="form.auto_check_updates" />
          </el-form-item>
          <el-form-item :label="themeStore.t('settings.showExitDownloadConfirm')">
            <el-switch v-model="form.show_exit_download_confirm" />
          </el-form-item>
          <el-form-item :label="themeStore.t('settings.language')">
            <div class="settings-inline-row">
              <el-select v-model="form.language" style="width: 200px">
                <el-option
                  v-for="lang in themeStore.availableLanguages"
                  :key="lang.value"
                  :label="lang.label"
                  :value="lang.value"
                />
              </el-select>
              <el-button
                size="small"
                plain
                class="lang-config-btn"
                @click="openLanguageManager"
              >
                <el-icon><Setting /></el-icon>
                {{ themeStore.t('languageEdit.manageTitle') }}
              </el-button>
            </div>
          </el-form-item>
          <el-form-item :label="themeStore.t('settings.theme')">
            <el-select v-model="form.theme" style="width: 200px">
              <el-option :label="themeStore.t('settings.dark')" value="dark" />
              <el-option :label="themeStore.t('settings.light')" value="light" />
              <el-option :label="themeStore.t('settings.system')" value="system" />
            </el-select>
          </el-form-item>
          <el-form-item v-if="isTauri" :label="themeStore.t('settings.windowSize')">
            <div class="d-flex align-items-center">
              <el-input-number v-model="form.window_width" :min="900" :max="screenWidth" :step="100" style="width: 170px" />
              <span class="size-separator">×</span>
              <el-input-number v-model="form.window_height" :min="600" :max="screenHeight" :step="100" style="width: 170px" />
            </div>
          </el-form-item>
        </el-card>

        <el-card shadow="never" class="settings-card">
          <template #header>
            <span class="settings-card-title">{{ themeStore.t('settings.serverSettings') }}</span>
          </template>
          <el-form-item :label="themeStore.t('settings.useServerStorage')">
            <el-switch v-model="form.use_server_storage" />
            <span class="form-hint">{{ themeStore.t('settings.useServerStorageHint') }}</span>
          </el-form-item>
          <el-form-item :label="themeStore.t('settings.serverUrl')">
            <el-input v-model="form.server_url" :placeholder="themeStore.t('settings.serverUrlPlaceholder')" :disabled="!form.use_server_storage">
              <template #append>
                <el-button @click="testConnection" :loading="testingConnection">
                  {{ themeStore.t('settings.testConnection') }}
                </el-button>
              </template>
            </el-input>
            <div class="connection-status" v-if="connectionStatus !== null">
              <el-tag :type="connectionStatus ? 'success' : 'danger'" size="small">
                {{ connectionStatus ? themeStore.t('settings.connected') : themeStore.t('settings.disconnected') }}
              </el-tag>
            </div>
          </el-form-item>
          <el-form-item v-if="form.use_server_storage" :label="themeStore.t('settings.syncStatus')">
            <div class="sync-info">
              <el-tag :type="syncStatus.isOnline ? 'success' : 'info'" size="small">
                {{ syncStatus.isOnline ? themeStore.t('settings.online') : themeStore.t('settings.offline') }}
              </el-tag>
              <span v-if="syncStatus.lastSync" class="sync-time">
                {{ themeStore.t('settings.lastSync') }}: {{ formatTime(syncStatus.lastSync) }}
              </span>
              <span v-if="syncStatus.pendingChanges > 0" class="pending-changes">
                {{ themeStore.t('settings.pendingChanges', { count: syncStatus.pendingChanges }) }}
              </span>
            </div>
            <el-button size="small" @click="manualSync" :loading="syncStatus.isSyncing" :disabled="!syncStatus.isOnline">
              {{ themeStore.t('settings.syncNow') }}
            </el-button>
          </el-form-item>
        </el-card>
      </el-form>
    </div>

    <LanguageManageDialog v-model="showLangManage" @saved="onLangSaved" />
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted, onUnmounted, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useToastStore } from "../stores/toast";
import { useThemeStore } from "../stores/theme";
import { dataService, type SyncStatus } from "../utils/dataService";
import LanguageManageDialog from "../components/LanguageManageDialog.vue";
import EmptyState from "../components/EmptyState.vue";
import { Loading } from "@element-plus/icons-vue";

const toastStore = useToastStore();
let dirPickerInput: HTMLInputElement | null = null;
const themeStore = useThemeStore();
const showLangManage = ref(false);
const settingsLoaded = ref(false);
const isTauri = ref(typeof window !== "undefined" && !!window.__TAURI_INTERNALS__);
const testingConnection = ref(false);
const connectionStatus = ref<boolean | null>(null);
const syncStatus = reactive<SyncStatus>({
  lastSync: null,
  pendingChanges: 0,
  isSyncing: false,
  isOnline: false,
});
let syncStatusInterval: ReturnType<typeof setInterval> | null = null;

const getDefaultLanguage = () => {
  const lang = navigator.language || "en-US";
  if (lang.startsWith("zh")) return "zh-CN";
  if (lang.startsWith("ja")) return "ja-JP";
  return "en-US";
};

const form = reactive({
  download_dir: "",
  install_dir: "",
  max_concurrent_downloads: 3,
  download_speed_limit: 0,
  download_threads: 3,
  auto_check_updates: true,
  language: getDefaultLanguage(),
  theme: "dark",
  window_width: 1200,
  window_height: 1000,
  name_exclusion_rules: "x64,x86,setup,install,installer",
  name_exclusion_case_sensitive: false,
  name_remove_spaces: false,
  show_jump_download_confirm: true,
  show_exit_download_confirm: true,
  server_url: "http://localhost:8080/api",
  use_server_storage: false,
});

const screenWidth = ref(window.screen?.availWidth || 1920);
const screenHeight = ref(window.screen?.availHeight || 1080);

let initialLoadComplete = false;
const testingConnection = ref(false);
const connectionStatus = ref<boolean | null>(null);

function debounce<T extends (...args: unknown[]) => void>(fn: T, delay: number) {
  let timer: ReturnType<typeof setTimeout> | null = null;
  return (...args: Parameters<T>) => {
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => fn(...args), delay);
  };
}

const saveToBackend = debounce(async (settings: Record<string, unknown>) => {
  if (!window.__TAURI_INTERNALS__) return;
  try {
    await invoke("update_settings", { settings });
  } catch (e) {
    toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
  }
}, 500);

function saveToLocalStorage(settings: Record<string, unknown>) {
  try {
    localStorage.setItem("app_settings", JSON.stringify(settings));
  } catch {
    // localStorage not available
  }
}

function loadFromLocalStorage() {
  try {
    const saved = localStorage.getItem("app_settings");
    if (saved) {
      return JSON.parse(saved);
    }
  } catch {
    // ignore
  }
  return null;
}

watch(
  form,
  (newVal) => {
    if (!initialLoadComplete) return;
    saveToBackend({ ...newVal });
    if (typeof window === "undefined" || !window.__TAURI_INTERNALS__) {
      saveToLocalStorage({ ...newVal });
    }
  },
  { deep: true },
);

watch(
  () => form.theme,
  (newTheme) => {
    if (!initialLoadComplete) return;
    themeStore.setTheme(newTheme);
  },
);

watch(
  () => form.language,
  (lang) => {
    if (!initialLoadComplete) return;
    themeStore.setLocale(lang);
  },
);

watch(
  () => form.auto_check_updates,
  () => {
    if (!initialLoadComplete) return;
    if (!window.__TAURI_INTERNALS__) return;
    invoke("update_settings", { settings: { ...form } }).catch(() => {});
  },
);

onMounted(async () => {
  let loaded = false;
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    try {
      const settings = await invoke<Record<string, unknown>>("get_settings");
      Object.assign(form, settings);
      loaded = true;
    } catch (e) {
      console.error("Failed to load settings:", e);
    }
  }
  if (!loaded) {
    const saved = loadFromLocalStorage();
    if (saved) {
      Object.assign(form, saved);
    }
  }
  themeStore.setTheme(form.theme);
  themeStore.setLocale(form.language);
  settingsLoaded.value = true;
  initialLoadComplete = true;

  syncStatusInterval = setInterval(() => {
    const status = dataService.getSyncStatus();
    Object.assign(syncStatus, status);
  }, 2000);
});

onUnmounted(() => {
  if (syncStatusInterval) {
    clearInterval(syncStatusInterval);
  }
});

async function selectInstallDir() {
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({
        directory: true,
        multiple: false,
        title: themeStore.t("settings.installDir"),
      });
      if (selected) {
        form.install_dir = selected as string;
      }
    } catch (e) {
      toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
    }
  } else {
    pickBrowserDirectory((dirName) => {
      const base = form.install_dir || "C:\\Users\\" + getCurrentUserName() + "\\Downloads";
      form.install_dir = base + "\\" + dirName;
      toastStore.success("已选择文件夹: " + dirName + "，请在输入框中确认完整路径");
    });
  }
}

async function selectDownloadDir() {
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({
        directory: true,
        multiple: false,
        title: themeStore.t("settings.downloadDir"),
      });
      if (selected) {
        form.download_dir = selected as string;
      }
    } catch (e) {
      toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
    }
  } else {
    pickBrowserDirectory((dirName) => {
      const base = form.download_dir || "C:\\Users\\" + getCurrentUserName() + "\\Downloads";
      form.download_dir = base + "\\" + dirName;
      toastStore.success("已选择文件夹: " + dirName + "，请在输入框中确认完整路径");
    });
  }
}

function pickBrowserDirectory(callback: (dirName: string) => void) {
  try {
    if (!dirPickerInput) {
      dirPickerInput = document.createElement("input");
      dirPickerInput.type = "file";
      dirPickerInput.setAttribute("webkitdirectory", "true");
      dirPickerInput.style.display = "none";
      document.body.appendChild(dirPickerInput);

      dirPickerInput.addEventListener("change", function (e) {
        const target = e.target as HTMLInputElement;
        const files = target.files;
        if (files && files.length > 0) {
          const pathParts = files[0].webkitRelativePath.split("/");
          const dirName = pathParts[0];
          callback(dirName);
        }
        target.value = "";
      });
    }
    dirPickerInput.click();
  } catch {
    toastStore.info("请在输入框中手动输入目录路径，例如: C:\\Users\\用户名\\Downloads");
  }
}

function openLanguageManager() {
  showLangManage.value = true;
}

function onLangSaved() {
  themeStore.reloadCustomLanguages();
}

function getCurrentUserName() {
  try {
    if (form.download_dir) {
      const parts = form.download_dir.replace(/\\/g, "/").split("/");
      const usersIdx = parts.indexOf("Users");
      if (usersIdx !== -1 && usersIdx + 1 < parts.length) {
        return parts[usersIdx + 1];
      }
    }
    if (form.install_dir) {
      const parts = form.install_dir.replace(/\\/g, "/").split("/");
      const usersIdx = parts.indexOf("Users");
      if (usersIdx !== -1 && usersIdx + 1 < parts.length) {
        return parts[usersIdx + 1];
      }
    }
  } catch {
    // ignore
  }
  return "";
}

async function testConnection() {
  testingConnection.value = true;
  connectionStatus.value = null;

  try {
    const response = await fetch(form.server_url + "/settings", {
      method: "GET",
      signal: AbortSignal.timeout(5000),
    });
    connectionStatus.value = response.ok;

    if (response.ok) {
      toastStore.success(themeStore.t('settings.connectionSuccess'));
    } else {
      toastStore.error(themeStore.t('settings.connectionFailed'));
    }
  } catch {
    connectionStatus.value = false;
    toastStore.error(themeStore.t('settings.connectionFailed'));
  } finally {
    testingConnection.value = false;
  }
}

async function manualSync() {
  try {
    await dataService.syncWithServer();
    toastStore.success(themeStore.t('settings.syncSuccess'));
  } catch {
    toastStore.error(themeStore.t('settings.syncFailed'));
  }
}

function formatTime(isoString: string): string {
  try {
    const date = new Date(isoString);
    return date.toLocaleString();
  } catch {
    return isoString;
  }
}
</script>

<style scoped>
.settings-content {
  max-width: 860px;
}

.settings-card {
  margin-bottom: var(--app-space-lg);
  --el-card-border-color: var(--app-border);
}

.settings-card-title {
  font-size: 1rem;
  font-weight: 600;
  letter-spacing: -0.01em;
}

.settings-card :deep(.el-form-item) {
  margin-bottom: 22px;
}

.form-hint {
  margin-left: var(--app-space-sm);
  font-size: 0.8125rem;
  color: var(--app-text-secondary);
}

.unlimited-display {
  display: flex;
  align-items: center;
  gap: 4px;
}

.settings-inline-row {
  display: flex;
  align-items: center;
  gap: var(--app-space-md);
  flex-wrap: wrap;
}

.size-separator {
  margin: 0 var(--app-space-sm);
  color: var(--app-text-secondary);
}

.lang-config-btn {
  flex-shrink: 0;
}

.connection-status {
  margin-top: var(--app-space-sm);
}

.sync-info {
  display: flex;
  align-items: center;
  gap: var(--app-space-sm);
  flex-wrap: wrap;
}

.sync-time {
  font-size: 0.8125rem;
  color: var(--app-text-secondary);
}

.pending-changes {
  font-size: 0.8125rem;
  color: var(--app-accent);
}
</style>
