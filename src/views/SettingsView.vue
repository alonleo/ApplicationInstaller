<template>
  <div class="settings-view">
    <!-- Loading -->
    <div v-if="!settingsLoaded" class="empty-state">
      <el-icon class="is-loading" :size="32" color="var(--el-color-primary)">
        <Loading />
      </el-icon>
    </div>

    <div v-else>
      <el-form :model="form" label-position="left" label-width="180px" size="default">
        <el-card shadow="never" class="settings-card">
          <template #header>
            <span>{{ themeStore.t('settings.basicSettings') }}</span>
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
                  <el-button size="small" @click="form.download_speed_limit = 1024" style="margin-left: 8px">
                    {{ themeStore.t('settings.speedLimit') }}
                  </el-button>
                </div>
                <template v-else>
                  <el-input-number v-model="form.download_speed_limit" :min="1" :max="100000" :step="100" />
                  <el-button size="small" @click="form.download_speed_limit = 0" style="margin-left: 8px">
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
        </el-card>

        <el-card shadow="never" class="settings-card">
          <template #header>
            <span>{{ themeStore.t('settings.appSettings') }}</span>
          </template>
          <el-form-item :label="themeStore.t('settings.autoCheckUpdates')">
            <el-switch v-model="form.auto_check_updates" />
          </el-form-item>
          <el-form-item :label="themeStore.t('settings.language')">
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
              class="lang-config-btn"
              @click="openLanguageManager"
            >
              <el-icon><Setting /></el-icon>
              {{ themeStore.t('languageEdit.manageTitle') }}
            </el-button>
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
              <span style="margin: 0 8px; color: var(--el-text-color-secondary)">×</span>
              <el-input-number v-model="form.window_height" :min="600" :max="screenHeight" :step="100" style="width: 170px" />
            </div>
          </el-form-item>
        </el-card>
      </el-form>
    </div>

    <!-- Language Management Dialog -->
    <LanguageManageDialog v-model="showLangManage" @saved="onLangSaved" />
  </div>
</template>

<script setup>
import { ref, reactive, onMounted, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useToastStore } from "../stores/toast";
import { useThemeStore } from "../stores/theme";
import LanguageManageDialog from "../components/LanguageManageDialog.vue";

const toastStore = useToastStore();
let dirPickerInput = null;
const themeStore = useThemeStore();
const showLangManage = ref(false);
const settingsLoaded = ref(false);
const isTauri = ref(typeof window !== "undefined" && !!window.__TAURI_INTERNALS__);

const getDefaultLanguage = () => {
  const lang = navigator.language || 'en-US';
  if (lang.startsWith('zh')) return 'zh-CN';
  if (lang.startsWith('ja')) return 'ja-JP';
  return 'en-US';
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
});

// Screen resolution detection
const screenWidth = ref(window.screen?.availWidth || 1920);
const screenHeight = ref(window.screen?.availHeight || 1080);

// Prevent saving during initial load
let initialLoadComplete = false;

// Debounce helper — avoids flooding backend on rapid changes
function debounce(fn, delay) {
  let timer = null;
  return (...args) => {
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => fn(...args), delay);
  };
}

// Debounced save to backend (500ms after last change)
const saveToBackend = debounce(async (settings) => {
  // Skip if not in Tauri environment
  if (!window.__TAURI_INTERNALS__) return;
  try {
    await invoke("update_settings", { settings });
  } catch (e) {
    toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
  }
}, 500);

// Save settings to localStorage for browser mode fallback
function saveToLocalStorage(settings) {
  try {
    localStorage.setItem("app_settings", JSON.stringify(settings));
  } catch {
    // localStorage not available
  }
}

// Load settings from localStorage (browser mode fallback)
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

// When any form field changes, auto-save to backend
watch(form, (newVal) => {
  if (!initialLoadComplete) return;
  saveToBackend({ ...newVal });
  // Also save to localStorage for browser mode
  if (typeof window === "undefined" || !window.__TAURI_INTERNALS__) {
    saveToLocalStorage({ ...newVal });
  }
}, { deep: true });

// Theme changes take effect immediately (no debounce)
watch(() => form.theme, (newTheme) => {
  if (!initialLoadComplete) return;
  themeStore.setTheme(newTheme);
});

// Language changes take effect immediately — update Element Plus locale
watch(() => form.language, (lang) => {
  if (!initialLoadComplete) return;
  themeStore.setLocale(lang);
});

// Auto-check-updates toggle saves to backend immediately (no debounce)
watch(() => form.auto_check_updates, () => {
  if (!initialLoadComplete) return;
  if (!window.__TAURI_INTERNALS__) return;
  invoke("update_settings", { settings: { ...form } }).catch(() => {});
});

onMounted(async () => {
  let loaded = false;
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    try {
      const settings = await invoke("get_settings");
      Object.assign(form, settings);
      loaded = true;
    } catch (e) {
      console.error("Failed to load settings:", e);
    }
  }
  if (!loaded) {
    // Browser mode — try localStorage
    const saved = loadFromLocalStorage();
    if (saved) {
      Object.assign(form, saved);
    }
  }
  // Ensure the loaded theme is applied
  themeStore.setTheme(form.theme);
  // Ensure the loaded locale is applied
  themeStore.setLocale(form.language);
  settingsLoaded.value = true;
  initialLoadComplete = true;
});

async function selectInstallDir() {
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    // Tauri mode — open native directory picker dialog
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({
        directory: true,
        multiple: false,
        title: themeStore.t("settings.installDir"),
      });
      if (selected) {
        form.install_dir = selected;
      }
    } catch (e) {
      toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
    }
  } else {
    // Browser mode — use native folder picker
    pickBrowserDirectory((dirName) => {
      const base = form.install_dir || 'C:\\Users\\' + getCurrentUserName() + '\\Downloads';
      form.install_dir = base + '\\' + dirName;
      toastStore.success('已选择文件夹: ' + dirName + '，请在输入框中确认完整路径');
    });
  }
}

async function selectDownloadDir() {
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    // Tauri mode — open native directory picker dialog
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({
        directory: true,
        multiple: false,
        title: themeStore.t("settings.downloadDir"),
      });
      if (selected) {
        form.download_dir = selected;
      }
    } catch (e) {
      toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
    }
  } else {
    // Browser mode — use native folder picker
    pickBrowserDirectory((dirName) => {
      const base = form.download_dir || 'C:\\Users\\' + getCurrentUserName() + '\\Downloads';
      form.download_dir = base + '\\' + dirName;
      toastStore.success('已选择文件夹: ' + dirName + '，请在输入框中确认完整路径');
    });
  }
}

// Browser mode: open a native folder picker via hidden file input
function pickBrowserDirectory(callback) {
  try {
    if (!dirPickerInput) {
      dirPickerInput = document.createElement('input');
      dirPickerInput.type = 'file';
      // @ts-ignore - webkitdirectory is a non-standard attribute
      dirPickerInput.webkitdirectory = true;
      dirPickerInput.style.display = 'none';
      document.body.appendChild(dirPickerInput);

      dirPickerInput.addEventListener('change', function(e) {
        const files = e.target.files;
        if (files && files.length > 0) {
          const pathParts = files[0].webkitRelativePath.split('/');
          const dirName = pathParts[0];
          callback(dirName);
        }
        e.target.value = '';
      });
    }
    dirPickerInput.click();
  } catch (e) {
    toastStore.info('请在输入框中手动输入目录路径，例如: C:\\Users\\用户名\\Downloads');
  }
}

// Helper: extract current user name from path hints
function openLanguageManager() {
  showLangManage.value = true;
}

function onLangSaved() {
  themeStore.reloadCustomLanguages();
}

function getCurrentUserName() {
  try {
    if (form.download_dir) {
      const parts = form.download_dir.replace(/\\/g, '/').split('/');
      const usersIdx = parts.indexOf('Users');
      if (usersIdx !== -1 && usersIdx + 1 < parts.length) {
        return parts[usersIdx + 1];
      }
    }
    if (form.install_dir) {
      const parts = form.install_dir.replace(/\\/g, '/').split('/');
      const usersIdx = parts.indexOf('Users');
      if (usersIdx !== -1 && usersIdx + 1 < parts.length) {
        return parts[usersIdx + 1];
      }
    }
  } catch {
    // ignore
  }
  return '';
}
</script>

<style scoped>
.settings-view {
  height: 100%;
}

.settings-card {
  margin-bottom: 16px;
  --el-card-border-color: var(--el-border-color-light);
}

.form-hint {
  margin-left: 8px;
  font-size: 0.8rem;
  color: var(--el-text-color-secondary);
}

.unlimited-display {
  display: flex;
  align-items: center;
  gap: 4px;
}

.empty-state {
  text-align: center;
  padding: 60px 0;
}
</style>
