<template>
  <div class="home-view page-view">
    <PageHeader stacked>
      <template #actions>
        <el-input
          v-model="searchQuery"
          :placeholder="themeStore.t('home.searchPlaceholder')"
          clearable
          style="width: 240px"
        >
          <template #prefix>
            <el-icon><Search /></el-icon>
          </template>
        </el-input>
        <el-select v-model="categoryFilter" :placeholder="themeStore.t('category.all')" clearable style="width: 150px">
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
        <el-select v-model="downloadTypeFilter" :placeholder="themeStore.t('downloadType.allTypes')" clearable style="width: 150px">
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
      </template>
      <template v-if="selectedIds.size > 0" #extra>
        <div class="selection-pill-bar">
          <span class="selected-count">{{ themeStore.t('home.selectedCount', { count: selectedIds.size }) }}</span>
          <el-checkbox :model-value="allSelected" @change="toggleSelectAll" size="small">
            {{ themeStore.t(allSelected ? 'home.deselectAll' : 'home.selectAll') }}
          </el-checkbox>
          <div class="batch-actions">
            <el-button type="primary" size="small" @click="handleBatchDownload" :disabled="downloading">
              <el-icon><Download /></el-icon>
              {{ themeStore.t('home.batchDownload') }}
            </el-button>
            <el-button size="small" plain @click="showBatchDirDialog = true">
              <el-icon><FolderOpened /></el-icon>
              {{ themeStore.t('home.batchSetDirs') }}
            </el-button>
            <el-button size="small" text @click="clearSelection">
              <el-icon><Close /></el-icon>
              {{ themeStore.t('home.clearSelection') }}
            </el-button>
          </div>
        </div>
      </template>
    </PageHeader>

    <div class="home-content" :class="{ 'has-tasks': downloadStore.tasks.length > 0 }">
      <!-- App panel (left) -->
      <div class="app-panel">
        <EmptyState v-if="appStore.loading" compact>
          <template #icon>
            <el-icon class="is-loading" :size="32" color="var(--app-accent)">
              <Loading />
            </el-icon>
          </template>
        </EmptyState>

        <EmptyState
          v-else-if="appStore.apps.length === 0"
          :icon="Box"
          :title="themeStore.t('home.empty')"
        />

        <EmptyState
          v-else-if="filteredApps.length === 0"
          :icon="Search"
          :title="themeStore.t('home.noResults')"
        />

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
      <div v-if="downloadStore.tasks.length > 0" class="download-panel surface-card">
        <div class="panel-header">
          <h3 class="panel-title">
            <el-icon><Download /></el-icon>
            {{ themeStore.t('home.downloadTasks') }}
            <el-tag size="small" type="primary" round style="margin-left: 8px">{{ downloadStore.tasks.length }}</el-tag>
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
                :title="themeStore.t('downloadItem.pause')"
              />
              <el-button
                v-if="task.status === 'paused'"
                size="small"
                type="success"
                @click="downloadStore.resumeDownload(task.id)"
                :icon="VideoPlay"
                circle
                :title="themeStore.t('downloadItem.resume')"
              />
              <el-button
                v-if="task.status === 'failed'"
                size="small"
                type="warning"
                @click="downloadStore.resumeDownload(task.id)"
                :icon="Refresh"
                circle
                :title="themeStore.t('downloadItem.retry')"
              />
              <el-button
                v-if="task.status !== 'downloading' && task.status !== 'paused'"
                size="small"
                type="danger"
                @click="handleCancelTask(task.id)"
                :icon="Delete"
                circle
                :title="themeStore.t('downloadItem.cancel')"
              />
              <el-button
                size="small"
                type="info"
                plain
                @click="handleRemoveTask(task.id)"
                :icon="Close"
                circle
                :title="themeStore.t('downloadItem.remove')"
                class="remove-btn"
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

<script setup lang="ts">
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
import PageHeader from "../components/PageHeader.vue";
import EmptyState from "../components/EmptyState.vue";
import {
  Download,
  VideoPause,
  VideoPlay,
  Refresh,
  Close,
  Delete,
  Search,
  Box,
  Loading,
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
    processing: "primary",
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
    downloading: 'var(--app-accent)',
    paused: 'var(--el-color-warning)',
    completed: 'var(--el-color-success)',
    processing: 'var(--app-accent)',
  };
  return map[status] || 'var(--app-accent)';
}

async function handleCancelTask(taskId: string) {
  try {
    await downloadStore.cancelDownload(taskId);
  } catch (e: any) {
    const msg =
      typeof e === "string" ? e : e?.message || String(e);
    toastStore.error(msg || themeStore.t("download.deleteFailed"));
  }
}

function handleRemoveTask(taskId: string) {
  downloadStore.removeTask(taskId);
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
.app-list {
  display: flex;
  flex-direction: column;
  gap: var(--app-space-xs);
}

.home-content {
  display: flex;
  gap: var(--app-space-lg);
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

.app-panel {
  flex: 1;
  min-width: 0;
  overflow-y: auto;
}

.task-progress {
  margin: 4px 0;
}

.indeterminate-progress {
  width: 100%;
  height: 5px;
  background-color: var(--el-fill-color-light);
  border-radius: var(--app-radius-pill);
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
    var(--app-accent) 50%,
    var(--el-color-primary-light-3) 100%
  );
  border-radius: var(--app-radius-pill);
  animation: indeterminate 1.5s ease-in-out infinite;
}

@keyframes indeterminate {
  0% { transform: translateX(-100%); }
  100% { transform: translateX(350%); }
}

.download-panel {
  width: 380px;
  flex-shrink: 0;
  padding: var(--app-space-lg);
  height: 100%;
  overflow-y: auto;
}

.panel-header {
  margin-bottom: var(--app-space-md);
  padding-bottom: var(--app-space-sm);
  border-bottom: 1px solid var(--app-border);
}

.panel-title {
  display: flex;
  align-items: center;
  gap: var(--app-space-sm);
  font-size: 0.9375rem;
  font-weight: 600;
  color: var(--app-text-primary);
  margin: 0;
  letter-spacing: -0.01em;
}

.download-task-list {
  display: flex;
  flex-direction: column;
  gap: var(--app-space-sm);
}

.download-task-item {
  padding: var(--app-space-md);
  background: var(--el-fill-color-lighter);
  border-radius: var(--app-radius-md);
  border: 1px solid var(--app-border);
  display: flex;
  flex-direction: column;
  gap: 6px;
  transition: border-color 0.2s ease, box-shadow 0.2s ease;
}

.download-task-item:hover {
  border-color: var(--app-border-strong);
  box-shadow: var(--app-shadow-sm);
}

.task-header {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}

.task-file-name {
  font-weight: 600;
  font-size: 0.8125rem;
  color: var(--app-text-primary);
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

.remove-btn {
  opacity: 0.5;
  transition: opacity 0.2s;
}

.remove-btn:hover {
  opacity: 1;
}
</style>
