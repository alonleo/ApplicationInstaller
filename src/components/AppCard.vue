<template>
  <el-card shadow="never" class="app-card" :body-style="{ padding: '16px 18px' }" :class="{ 'is-selected': selected }">
    <div class="d-flex align-items-start">
      <div class="app-checkbox" @click.stop="toggleSelect">
        <el-checkbox :model-value="selected" size="small" @click.stop="toggleSelect" />
      </div>
      <div class="app-icon">
        <img v-if="app.icon_url && isIconUrl(app.icon_url)" :src="app.icon_url" class="app-icon-img" alt="" />
        <el-icon v-else size="24" color="var(--el-color-primary)"><Box /></el-icon>
      </div>
      <div class="flex-grow-1" style="margin-left: 12px; min-width: 0">
        <div class="d-flex align-items-center justify-content-between">
          <h6 class="app-name">{{ app.name }}</h6>
          <div class="app-actions" style="flex-shrink: 0">
            <el-button type="primary" size="small" @click="$emit('download', app)">
              <el-icon><Download /></el-icon>
              {{ themeStore.t('appCard.download') }}
            </el-button>
            <el-button size="small" plain @click="toggleDirSettings" :title="themeStore.t('dataManage.formDownloadDir')">
              <el-icon><FolderOpened /></el-icon>
            </el-button>
            <el-button size="small" text @click="$emit('edit', app)">
              <el-icon><Edit /></el-icon>
            </el-button>
          </div>
        </div>
        <p class="app-desc">{{ app.description || themeStore.t('appCard.noDescription') }}</p>
        <div class="d-flex align-items-center gap-2">
          <el-tag type="info" size="small">v{{ app.version }}</el-tag>
                    <el-tag
                      v-if="categoryStore.getCategoryColor(app.category)"
                      :color="categoryStore.getCategoryColor(app.category)"
                      size="small"
                      :style="{ color: '#fff', border: 'none' }"
                    >
                      {{ categoryLabel(app.category) }}
                    </el-tag>
                    <el-tag v-else :type="categoryTagType(app.category)" size="small">
                      {{ categoryLabel(app.category) }}
                    </el-tag>
                    <el-tag
                      v-if="downloadTypeStore && downloadTypeStore.getTypeColor(app.download_type)"
                      :color="downloadTypeStore.getTypeColor(app.download_type)"
                      size="small"
                      :style="{ color: '#fff', border: 'none' }"
                    >
                      {{ app.download_type || "exe" }}
                    </el-tag>
                    <el-tag v-else size="small" type="warning">
                      {{ app.download_type || "exe" }}
                    </el-tag>
          <span v-if="app.file_size" class="text-secondary small">{{ formatSize(app.file_size) }}</span>
        </div>

        <!-- Collapsible Directory Settings -->
        <div v-if="showDirSettings" class="dir-settings">
          <el-divider border-style="dashed" style="margin: 8px 0" />
          <div class="dir-row">
            <div class="dir-field">
              <el-checkbox v-model="useDefaultDownload" size="small" @change="onDirChanged">
                {{ themeStore.t('dataManage.useDefault') }}
              </el-checkbox>
              <el-input
                v-model="localDownloadDir"
                :disabled="useDefaultDownload"
                size="small"
                :placeholder="themeStore.t('dataManage.formDownloadDir')"
              >
                <template #prepend>
                  <span class="dir-label">{{ themeStore.t('dataManage.formDownloadDir') }}</span>
                </template>
                <template #append>
                  <el-button :disabled="useDefaultDownload" @click="selectDir('download')" size="small">
                    <el-icon><FolderOpened /></el-icon>
                  </el-button>
                </template>
              </el-input>
            </div>
            <div class="dir-field">
              <el-checkbox v-model="useDefaultInstall" size="small" @change="onDirChanged">
                {{ themeStore.t('dataManage.useDefault') }}
              </el-checkbox>
              <el-input
                v-model="localInstallDir"
                :disabled="useDefaultInstall"
                size="small"
                :placeholder="themeStore.t('dataManage.formInstallDir')"
              >
                <template #prepend>
                  <span class="dir-label">{{ themeStore.t('dataManage.formInstallDir') }}</span>
                </template>
                <template #append>
                  <el-button :disabled="useDefaultInstall" @click="selectDir('install')" size="small">
                    <el-icon><FolderOpened /></el-icon>
                  </el-button>
                </template>
              </el-input>
            </div>
          </div>
        </div>
      </div>
    </div>
  </el-card>
</template>

<script setup lang="ts">
import { ref, watch } from "vue";
import { formatSize } from "../utils/format";
import { useThemeStore } from "../stores/theme";
import { useCategoryStore } from "../stores/category";
import { useDownloadTypeStore } from "../stores/downloadType";
import { useAppStore, type AppConfig } from "../stores/app";
import { useToastStore } from "../stores/toast";

const props = defineProps({
  app: { type: Object, required: true },
  selected: { type: Boolean, default: false },
});
const emit = defineEmits(["download", "edit", "toggle-select"]);
const themeStore = useThemeStore();
const categoryStore = useCategoryStore();
const downloadTypeStore = useDownloadTypeStore();
const appStore = useAppStore();
const toastStore = useToastStore();

const showDirSettings = ref(false);
const useDefaultDownload = ref(!props.app.download_dir);
const useDefaultInstall = ref(!props.app.install_dir);
const localDownloadDir = ref(props.app.download_dir || "");
const localInstallDir = ref(props.app.install_dir || "");

function toggleSelect() {
  emit("toggle-select", props.app.id);
}

// Debounced save helper
let saveTimer = null;
function scheduleSave() {
  if (saveTimer) clearTimeout(saveTimer);
  saveTimer = setTimeout(async () => {
    await saveDirSettings();
  }, 500);
}

async function saveDirSettings() {
  try {
    const appData: AppConfig = {
      ...props.app as AppConfig,
      download_dir: useDefaultDownload.value ? null : (localDownloadDir.value || null),
      install_dir: useDefaultInstall.value ? null : (localInstallDir.value || null),
      file_size: props.app.file_size || null,
    };
    await appStore.updateApp(appData);
  } catch (e) {
    toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
  }
}

function toggleDirSettings() {
  showDirSettings.value = !showDirSettings.value;
}

function onDirChanged() {
  scheduleSave();
}

watch(localDownloadDir, () => { if (!useDefaultDownload.value) scheduleSave(); });
watch(localInstallDir, () => { if (!useDefaultInstall.value) scheduleSave(); });

async function selectDir(type) {
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({
        directory: true,
        multiple: false,
        title: themeStore.t("common.selectDir"),
      }) as string | { path: string } | null;
      if (selected) {
        const path = typeof selected === "string" ? selected : selected.path;
        if (type === "download") {
          localDownloadDir.value = path;
        } else {
          localInstallDir.value = path;
        }
      }
    } catch (e) {
      toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
    }
  }
}

function categoryLabel(category) {
  const translated = themeStore.t(`category.${category}`);
  if (translated !== `category.${category}`) return translated;
  return categoryStore.getCategoryName(category) || category;
}

function isIconUrl(value) {
  if (!value) return false;
  return /^data:image\//.test(value) || /^https?:\/\//.test(value) || /\.(png|jpe?g|gif|webp|svg|ico|bmp)$/i.test(value);
}

function categoryTagType(category) {
  const map = {
    browser: "primary",
    editor: "success",
    media: "info",
    utility: "warning",
    game: "danger",
  };
  return map[category] || "info";
}
</script>

<style scoped>
.app-card {
  margin-bottom: var(--app-space-sm);
  --el-card-border-color: var(--app-border);
  transition: transform 0.2s ease, box-shadow 0.2s ease, border-color 0.2s ease;
}

.app-card:hover {
  transform: translateY(-1px);
  box-shadow: var(--app-shadow-card-hover) !important;
}

.app-card.is-selected {
  --el-card-border-color: var(--app-accent);
  background-color: var(--app-accent-muted) !important;
}

.app-icon {
  width: 48px;
  height: 48px;
  background-color: var(--app-accent-muted);
  border-radius: var(--app-radius-squircle);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  overflow: hidden;
}

.app-icon-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.app-checkbox {
  display: flex;
  align-items: center;
  padding-right: var(--app-space-sm);
  flex-shrink: 0;
}

.app-name {
  margin: 0 0 4px 0;
  font-size: 0.9375rem;
  font-weight: 600;
  color: var(--app-text-primary);
  letter-spacing: -0.01em;
}

.app-desc {
  margin: 0 0 var(--app-space-sm) 0;
  font-size: 0.8125rem;
  color: var(--app-text-secondary);
  line-height: 1.45;
}

.app-actions {
  display: flex;
  gap: 4px;
  align-items: center;
}

.dir-settings {
  animation: slideDown 0.2s ease;
}

@keyframes slideDown {
  from { opacity: 0; max-height: 0; }
  to { opacity: 1; max-height: 200px; }
}

.dir-row {
  display: flex;
  gap: var(--app-space-md);
}

.dir-field {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.dir-label {
  font-size: 0.75rem;
  white-space: nowrap;
}
</style>
