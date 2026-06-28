<template>
  <div class="home-view">
    <div class="page-header">
      <div class="header-actions">
        <el-input
          v-model="searchQuery"
          :placeholder="themeStore.t('home.searchPlaceholder')"
          clearable
          style="width: 220px"
        >
          <template #prefix>
            <el-icon><Search /></el-icon>
          </template>
        </el-input>
        <el-select v-model="categoryFilter" :placeholder="themeStore.t('category.all')" clearable style="width: 140px">
          <el-option :label="themeStore.t('category.all')" value="">
            <span>{{ themeStore.t('category.all') }}</span>
          </el-option>
          <el-option
            v-for="cat in categoryOptions"
            :key="cat.value"
            :label="cat.label"
            :value="cat.value"
          >
            <span
              v-if="cat.color"
              class="option-color-dot"
              :style="{ backgroundColor: cat.color }"
            ></span>
            <span>{{ cat.label }}</span>
          </el-option>
        </el-select>
        <el-select v-model="downloadTypeFilter" :placeholder="themeStore.t('downloadType.allTypes')" clearable style="width: 140px">
          <el-option :label="themeStore.t('downloadType.allTypes')" value="">
            <span>{{ themeStore.t('downloadType.allTypes') }}</span>
          </el-option>
          <el-option
            v-for="dt in downloadTypeOptions"
            :key="dt.value"
            :label="dt.label"
            :value="dt.value"
          >
            <span
              v-if="dt.color"
              class="option-color-dot"
              :style="{ backgroundColor: dt.color }"
            ></span>
            <span>{{ dt.label }}</span>
          </el-option>
        </el-select>
      </div>
      <!-- Selection Toolbar -->
      <div v-if="selectedIds.size > 0" class="selection-toolbar">
        <span class="selected-count">{{ themeStore.t('home.selectedCount', { count: selectedIds.size }) }}</span>
        <el-checkbox :model-value="allSelected" @change="toggleSelectAll" size="small" style="margin-left: 8px">
          {{ themeStore.t(allSelected ? 'home.deselectAll' : 'home.selectAll') }}
        </el-checkbox>
        <div class="batch-actions">
          <el-button type="primary" size="small" @click="handleBatchDownload" :disabled="downloading">
            <el-icon><Download /></el-icon>
            {{ themeStore.t('home.batchDownload') }}
          </el-button>
          <el-button size="small" @click="showBatchDirDialog = true">
            <el-icon><FolderOpened /></el-icon>
            {{ themeStore.t('home.batchSetDirs') }}
          </el-button>
          <el-button size="small" @click="clearSelection">
            <el-icon><Close /></el-icon>
            {{ themeStore.t('home.clearSelection') }}
          </el-button>
        </div>
      </div>
    </div>

    <div class="home-content" :class="{ 'has-tasks': downloadStore.tasks.length > 0 }">
      <!-- App panel (left) -->
      <div class="app-panel">
        <!-- Loading -->
        <div v-if="appStore.loading" class="empty-state">
          <el-icon class="is-loading" :size="32" color="var(--el-color-primary)">
            <Loading />
          </el-icon>
        </div>

        <!-- Empty state -->
        <div v-else-if="appStore.apps.length === 0" class="empty-state">
          <el-icon :size="48" color="var(--el-text-color-secondary)"><Inbox /></el-icon>
          <p class="empty-text">{{ themeStore.t('home.empty') }}</p>
        </div>

        <!-- No results -->
        <div v-else-if="filteredApps.length === 0" class="empty-state">
          <el-icon :size="48" color="var(--el-text-color-secondary)"><Search /></el-icon>
          <p class="empty-text">{{ themeStore.t('home.noResults') }}</p>
        </div>

        <!-- App list -->
        <div v-else class="app-list">
          <div v-for="app in filteredApps" :key="app.id" class="app-item">
            <AppCard
              v-memo="[app.name, app.version, app.category, app.file_size, app.description, selectedIds.has(app.id)]"
              :app="app"
              :selected="selectedIds.has(app.id)"
              @download="handleDownload"
              @edit="handleEdit"
              @toggle-select="handleToggleSelect"
            />
          </div>
        </div>
      </div>

      <!-- Download Tasks Panel (right) -->
      <div v-if="downloadStore.tasks.length > 0" class="download-panel">
        <div class="panel-header">
          <h3 class="panel-title">
            <el-icon><Download /></el-icon>
            {{ themeStore.t('home.downloadTasks') }}
            <el-tag size="small" type="primary" style="margin-left: 6px">{{ downloadStore.tasks.length }}</el-tag>
          </h3>
        </div>
        <div class="download-task-list">
          <div v-for="task in downloadStore.tasks" :key="task.id" class="download-task-item">
            <div class="task-header">
              <span class="task-file-name">{{ task.file_name }}</span>
              <el-tag :type="statusTagType(task.status)" size="small" effect="dark">
                {{ statusText(task.status) }}
              </el-tag>
            </div>
            <div class="task-meta">
              <span class="text-secondary small">
                {{ formatSize(task.downloaded_size) }} / {{ formatSize(task.file_size) }}
              </span>
              <span v-if="task.speed" class="text-secondary small" style="margin-left: 6px">
                {{ formatSpeed(task.speed) }}
              </span>
            </div>
            <div v-if="task.file_size > 0" class="task-progress">
              <el-progress
                :percentage="Math.min(100, Math.round((task.downloaded_size / task.file_size) * 100))"
                :stroke-width="4"
                :status="task.status === 'completed' ? 'success' : task.status === 'failed' ? 'exception' : ''"
                :color="progressColor(task.status)"
                :show-text="false"
              />
            </div>
            <div v-else class="indeterminate-progress">
              <div class="indeterminate-bar"></div>
            </div>
            <div class="task-actions">
              <el-button
                v-if="task.status === 'downloading'"
                size="small"
                @click="downloadStore.pauseDownload(task.id)"
                :icon="VideoPause"
                circle
              />
              <el-button
                v-if="task.status === 'paused'"
                size="small"
                type="success"
                @click="downloadStore.resumeDownload(task.id)"
                :icon="VideoPlay"
                circle
              />
              <el-button
                v-if="task.status === 'failed'"
                size="small"
                type="warning"
                @click="downloadStore.resumeDownload(task.id)"
                :icon="Refresh"
                circle
              />
              <el-button
                size="small"
                type="danger"
                @click="handleCancelTask(task.id)"
                :icon="Close"
                circle
              />
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Edit Dialog -->
    <AppEditDialog v-model="showEditModal" :app="editingApp" @saved="editingApp = null" />

    <!-- Batch Directory Settings Dialog -->
    <BatchDirSettingsDialog v-model="showBatchDirDialog" :app-ids="selectedIdsArray" @saved="onBatchDirSaved" />
  </div>
</template>

<script setup>
import { ref, computed, onMounted, watch } from "vue";
import { useAppStore } from "../stores/app";
import { useCategoryStore } from "../stores/category";
import { useDownloadTypeStore } from "../stores/downloadType";
import { useDownloadStore } from "../stores/download";
import { useToastStore } from "../stores/toast";
import { useThemeStore } from "../stores/theme";
import AppCard from "../components/AppCard.vue";
import AppEditDialog from "../components/AppEditDialog.vue";
import BatchDirSettingsDialog from "../components/BatchDirSettingsDialog.vue";
import {
  Download,
  VideoPause,
  VideoPlay,
  Refresh,
  Close,
} from "@element-plus/icons-vue";
import { formatSize, formatSpeed } from "../utils/format";

const appStore = useAppStore();
const categoryStore = useCategoryStore();
const downloadTypeStore = useDownloadTypeStore();
const downloadStore = useDownloadStore();
const toastStore = useToastStore();
const themeStore = useThemeStore();

const searchQuery = ref("");
const debouncedQuery = ref("");
const categoryFilter = ref("");
const downloadTypeFilter = ref("");

const showEditModal = ref(false);
const editingApp = ref(null);
const showBatchDirDialog = ref(false);

// Selection state
const selectedIds = ref(new Set());

const selectedIdsArray = computed(() => Array.from(selectedIds.value));

const allSelected = computed(() => {
  if (filteredApps.value.length === 0) return false;
  return filteredApps.value.every((app) => selectedIds.value.has(app.id));
});

const downloading = ref(false);

// Debounce search input (300ms)
let searchTimer = null;
watch(searchQuery, (val) => {
  if (searchTimer) clearTimeout(searchTimer);
  searchTimer = setTimeout(() => {
    debouncedQuery.value = val;
  }, 300);
});

// Category options with locale-aware labels and colors (reacts to language switching)
const categoryOptions = computed(() =>
  categoryStore.categories.map((c) => ({
    value: c.name,
    label: themeStore.t(`category.${c.name}`) !== `category.${c.name}`
      ? themeStore.t(`category.${c.name}`)
      : c.name,
    color: c.color || null,
  }))
);

// Download type options with locale-aware labels and colors
const downloadTypeOptions = computed(() =>
  downloadTypeStore.types.map((dt) => ({
    value: dt.name,
    label: dt.name,
    color: dt.color || null,
  }))
);

const filteredApps = computed(() => {
  let result = appStore.apps;
  if (categoryFilter.value) {
    result = result.filter((app) => app.category === categoryFilter.value);
  }
  if (downloadTypeFilter.value) {
    result = result.filter((app) => app.download_type === downloadTypeFilter.value);
  }
  if (debouncedQuery.value.trim()) {
    const query = debouncedQuery.value.toLowerCase();
    result = result.filter(
      (app) =>
        app.name.toLowerCase().includes(query) ||
        (app.description && app.description.toLowerCase().includes(query))
    );
  }
  return result;
});

onMounted(() => {
  appStore.fetchApps();
  categoryStore.fetchCategories();
  downloadTypeStore.fetchTypes();
  downloadStore.fetchTasks();
});

function statusTagType(status) {
  const map = {
    downloading: "primary",
    paused: "warning",
    completed: "success",
    failed: "danger",
    cancelled: "info",
    pending: "info",
  };
  return map[status] || "info";
}

function statusText(status) {
  const key = `downloadItem.${status}`;
  const translated = themeStore.t(key);
  return translated !== key ? translated : status;
}

function progressColor(status) {
  const map = {
    downloading: 'var(--el-color-primary)',
    paused: 'var(--el-color-warning)',
    completed: 'var(--el-color-success)',
  };
  return map[status] || 'var(--el-color-primary)';
}

async function handleCancelTask(taskId) {
  if (confirm(themeStore.t("download.cancelConfirm"))) {
    await downloadStore.cancelDownload(taskId);
    toastStore.warning(themeStore.t("download.cancelled"));
  }
}

function handleToggleSelect(appId) {
  const newSet = new Set(selectedIds.value);
  if (newSet.has(appId)) {
    newSet.delete(appId);
  } else {
    newSet.add(appId);
  }
  selectedIds.value = newSet;
}

function toggleSelectAll(val) {
  if (val) {
    selectedIds.value = new Set(filteredApps.value.map((a) => a.id));
  } else {
    selectedIds.value = new Set();
  }
}

function clearSelection() {
  selectedIds.value = new Set();
}

async function handleBatchDownload() {
  if (selectedIds.value.size === 0) return;
  await executeBatchDownload();
}

async function executeBatchDownload() {
  downloading.value = true;
  let success = 0;
  let failed = 0;
  for (const appId of selectedIds.value) {
    const app = appStore.apps.find((a) => a.id === appId);
    if (!app) continue;
    try {
      let ext = '.exe';
      if (app.download_url) {
        const urlExt = app.download_url.split('?')[0].split('.').pop();
        if (urlExt && urlExt.length <= 5) ext = '.' + urlExt;
      }
      const fileName = `${app.name}-${app.version}${ext}`;
      await downloadStore.startDownload(app.id, app.download_url, fileName);
      success++;
    } catch (e) {
      failed++;
    }
  }
  downloading.value = false;
  if (failed > 0) {
    toastStore.info(themeStore.t('home.batchDownloadResult', { success, failed }));
  } else {
    toastStore.success(themeStore.t('home.batchDownloadSuccess', { count: success }));
  }
  clearSelection();
}

function onBatchDirSaved() {
  clearSelection();
}

function handleEdit(app) {
  editingApp.value = app;
  showEditModal.value = true;
}

async function handleDownload(app) {
  await executeSingleDownload(app);
}

async function executeSingleDownload(app) {
  let ext = '.exe';
  if (app.download_url) {
    const urlExt = app.download_url.split('?')[0].split('.').pop();
    if (urlExt && urlExt.length <= 5) {
      ext = '.' + urlExt;
    }
  }
  const fileName = `${app.name}-${app.version}${ext}`;
  try {
    await downloadStore.startDownload(app.id, app.download_url, fileName);
    toastStore.success(themeStore.t("home.downloadAdded"));
  } catch (e) {
    toastStore.error(themeStore.t("home.downloadFailed") + ": " + e);
  }
}

</script>

<style scoped>
.page-header {
  display: flex;
  flex-direction: column;
  margin-bottom: 16px;
  gap: 8px;
  flex-shrink: 0;
}

.header-actions {
  display: flex;
  gap: 8px;
  align-items: center;
  flex-wrap: wrap;
}

.selection-toolbar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
  padding: 8px 12px;
  background-color: var(--el-color-primary-light-9);
  border-radius: 6px;
  border: 1px solid var(--el-color-primary-light-5);
}

.selected-count {
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--el-color-primary);
}

.batch-actions {
  display: flex;
  gap: 6px;
  align-items: center;
  margin-left: auto;
}

.empty-state {
  text-align: center;
  padding: 60px 0;
}

.empty-text {
  margin-top: 12px;
  color: var(--el-text-color-secondary);
}

.app-list {
  display: flex;
  flex-direction: column;
  gap: 0;
}

/* Home Content Layout (left-right) */
.home-content {
  display: flex;
  gap: 16px;
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

.app-panel {
  flex: 1;
  min-width: 0;
  overflow-y: auto;
}

.home-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
}

.task-progress {
  margin: 4px 0;
}

.indeterminate-progress {
  width: 100%;
  height: 4px;
  background-color: var(--el-fill-color-light);
  border-radius: 2px;
  overflow: hidden;
  position: relative;
  margin: 4px 0;
}

.indeterminate-bar {
  width: 40%;
  height: 100%;
  background: linear-gradient(
    90deg,
    var(--el-color-primary-light-3) 0%,
    var(--el-color-primary) 50%,
    var(--el-color-primary-light-3) 100%
  );
  border-radius: 2px;
  animation: indeterminate 1.5s ease-in-out infinite;
}

@keyframes indeterminate {
  0% {
    transform: translateX(-100%);
  }
  100% {
    transform: translateX(350%);
  }
}

.download-panel {
  width: 360px;
  flex-shrink: 0;
  border-left: 1px solid var(--el-border-color-light);
  padding-left: 16px;
  height: 100%;
  overflow-y: auto;
}

.panel-header {
  margin-bottom: 12px;
}

.panel-title {
  display: flex;
  align-items: center;
  font-size: 1rem;
  font-weight: 600;
  color: var(--el-text-color-primary);
  margin: 0;
}

.download-task-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.download-task-item {
  padding: 8px 10px;
  background-color: var(--el-bg-color-overlay);
  border-radius: 6px;
  border: 1px solid var(--el-border-color-light);
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.download-task-item:hover {
  border-color: var(--el-border-color-darker);
}

.task-header {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}

.task-file-name {
  font-weight: 500;
  font-size: 0.8rem;
  color: var(--el-text-color-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex: 1;
}

.task-meta {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.75rem;
}

.task-actions {
  display: flex;
  gap: 4px;
  justify-content: flex-end;
}

.text-secondary {
  color: var(--el-text-color-secondary);
}

.small {
  font-size: 0.8rem;
}
</style>

<!-- Unscoped: el-option teleports to body, so scoped CSS won't work -->
<style>
.option-color-dot {
  display: inline-block;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  margin-right: 6px;
  vertical-align: middle;
}
</style>
