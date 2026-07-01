<template>
  <div class="operation-view page-view">
    <PageHeader>
      <span class="page-title">
        <el-icon><Top /></el-icon>
        {{ themeStore.t('operation.title') }}
      </span>
      <template #actions>
        <el-button
          type="primary"
          :disabled="selectedIds.length === 0 || downloadStore.installing"
          :loading="downloadStore.installing"
          @click="handleBatchInstall"
        >
          <el-icon><Top /></el-icon>
          {{ themeStore.t('install.installSelected') }}
          <span v-if="selectedIds.length > 0" class="selected-count">({{ selectedIds.length }})</span>
        </el-button>
        <el-button plain @click="refreshData">
          <el-icon><Refresh /></el-icon>
          {{ themeStore.t('common.refresh') }}
        </el-button>
        <el-button
          type="danger"
          plain
          :disabled="selectedIds.length === 0"
          @click="handleBatchDelete"
        >
          <el-icon><Delete /></el-icon>
          {{ themeStore.t('install.deleteSelected') }}
          <span v-if="selectedIds.length > 0" class="selected-count">({{ selectedIds.length }})</span>
        </el-button>
      </template>
    </PageHeader>

    <!-- ================================================================ -->
    <!-- Install Tab Content -->
    <!-- ================================================================ -->

    <EmptyState v-if="downloadStore.loading" compact>
      <template #icon>
        <el-icon class="is-loading" :size="32" color="var(--app-accent)">
          <Loading />
        </el-icon>
      </template>
    </EmptyState>

    <EmptyState
      v-else-if="installableApps.length === 0"
      :icon="CircleCheck"
      :title="themeStore.t('install.empty')"
    />

    <!-- Pending apps list -->
    <div v-else class="install-list">
      <!-- Select all header -->
      <div class="select-all-bar">
        <el-checkbox v-model="selectAll" :indeterminate="isIndeterminate" @change="handleSelectAll">
          {{ themeStore.t('install.selectAll') }}
        </el-checkbox>
        <span class="total-count">{{ themeStore.t('install.totalCount', { count: installableApps.length }) }}</span>
      </div>

      <div v-for="app in paginatedInstallable" :key="app.task_id" class="install-item" :class="{ 'is-installed': app.installed }">
        <el-card shadow="never" class="install-card" :body-style="{ padding: '14px 18px' }">
          <div class="d-flex align-items-center">
            <el-checkbox
              :model-value="selectedIds.includes(app.task_id)"
              @change="toggleSelect(app.task_id)"
              style="margin-right: 12px"
            />
            <div class="app-icon">
              <img v-if="app.icon_url && isIconUrl(app.icon_url)" :src="app.icon_url" class="app-icon-img" alt="" />
              <el-icon v-else :size="24" :color="app.installed ? 'var(--el-color-success)' : 'var(--el-color-primary)'"><Box /></el-icon>
            </div>
            <div class="flex-grow-1" style="margin-left: 12px; min-width: 0">
              <div class="d-flex align-items-center justify-content-between">
                <div class="app-info">
                  <span class="app-name" :class="{ 'installed-text': app.installed }">{{ app.app_name }}</span>
                  <el-tag type="info" size="small" style="margin-left: 6px">v{{ app.app_version }}</el-tag>
                  <el-tag v-if="app.installed" type="success" size="small" style="margin-left: 6px">
                    <el-icon style="margin-right: 2px"><CircleCheck /></el-icon>
                    {{ themeStore.t('install.installed') }}
                  </el-tag>
                </div>
                <el-button
                  v-if="!app.installed"
                  type="primary"
                  size="small"
                  :loading="downloadStore.installing"
                  @click="handleSingleInstall(app)"
                >
                  <el-icon><Top /></el-icon>
                  {{ themeStore.t('install.install') }}
                </el-button>
                <el-tag v-else type="success" effect="plain" size="small">
                  <el-icon><CircleCheck /></el-icon>
                  {{ themeStore.t('install.installed') }}
                </el-tag>
                <el-button
                  size="small"
                  type="danger"
                  plain
                  @click="handleSingleDelete(app)"
                  :title="themeStore.t('common.delete')"
                  style="margin-left: 4px"
                >
                  <el-icon><Delete /></el-icon>
                </el-button>
              </div>
              <div class="app-meta">
                <span v-if="app.file_size" class="text-secondary small">{{ formatSize(app.file_size) }}</span>
                <span class="text-secondary small" style="margin-left: 12px">
                  {{ themeStore.t('install.downloaded') }}: {{ formatDate(app.downloaded_at) }}
                </span>
              </div>
            </div>
          </div>
        </el-card>
      </div>

      <!-- Pagination -->
      <div v-if="installableApps.length > 0" class="pagination-wrapper">
        <el-pagination
          v-model:current-page="opCurrentPage"
          v-model:page-size="opPageSize"
          :page-sizes="[10, 20, 50, 100]"
          :total="installableApps.length"
          layout="total, sizes, prev, pager, next, jumper"
          small
        />
      </div>
    </div>

    <!-- ================================================================ -->
    <!-- Install Options Dialog -->
    <!-- ================================================================ -->
    <el-dialog
      v-model="showInstallDialog"
      :title="themeStore.t('install.installOptions')"
      width="480px"
      :close-on-click-modal="false"
      custom-class="app-dialog install-options-dialog"
      @close="showInstallDialog = false"
    >
      <div class="install-options-content">
        <!-- App info -->
        <div v-if="installingApp" class="install-app-info">
          <el-icon :size="32" color="var(--el-color-primary)"><Box /></el-icon>
          <div>
            <div class="install-app-name">{{ installingApp.app_name }}</div>
            <div class="install-app-meta">
              <el-tag size="small" type="info">v{{ installingApp.app_version }}</el-tag>
              <span class="install-file-type">{{ installingApp.file_name }}</span>
            </div>
          </div>
        </div>

        <!-- Batch info -->
        <div v-else class="install-app-info">
          <el-icon :size="32" color="var(--el-color-primary)"><Connection /></el-icon>
          <div>
            <div class="install-app-name">{{ themeStore.t('install.batchInstallTitle') }}</div>
            <div class="install-app-meta">
              <span class="install-file-type">{{ themeStore.t('install.batchAppsCount', { count: batchApps.length }) }}</span>
            </div>
          </div>
        </div>

        <el-divider />

        <!-- Install type indicator -->
        <div class="install-type-section">
          <div class="install-type-label">
            <el-icon><InfoFilled /></el-icon>
            <span v-if="isCompressed">
              {{ themeStore.t('install.extractTo') }}{{ installDir ? ': ' + installDir : '' }}
            </span>
            <span v-else>
              {{ themeStore.t('install.launchInstaller') }}
            </span>
          </div>
        </div>

        <!-- Options -->
        <el-checkbox v-model="installOptions.createShortcut">
          {{ themeStore.t('install.createShortcut') }}
        </el-checkbox>
        <div class="option-hint">{{ themeStore.t('install.createShortcutHint') }}</div>

        <el-checkbox v-model="installOptions.addToPath" style="margin-top: 8px">
          {{ themeStore.t('install.addToPath') }}
        </el-checkbox>
        <div class="option-hint">{{ themeStore.t('install.addToPathHint') }}</div>
      </div>

      <template #footer>
        <el-button @click="showInstallDialog = false">{{ themeStore.t('common.cancel') }}</el-button>
        <el-button type="primary" :loading="downloadStore.installing" @click="confirmInstall">
          {{ themeStore.t('install.install') }}
        </el-button>
      </template>
    </el-dialog>

    <!-- ================================================================ -->
    <!-- Batch Delete Confirmation Dialog -->
    <!-- ================================================================ -->
    <el-dialog
      v-model="showBatchDeleteDialog"
      :title="themeStore.t('install.deleteSelected')"
      width="420px"
      :close-on-click-modal="false"
      custom-class="app-dialog batch-delete-dialog"
    >
      <div class="batch-delete-content">
        <el-icon :size="48" color="var(--el-color-warning)" style="display: block; margin: 0 auto 16px;">
          <WarningFilled />
        </el-icon>
        <p class="delete-confirm-text">
          {{ themeStore.t('install.deleteConfirm', { count: selectedIds.length }) }}
        </p>
        <el-checkbox v-model="batchDeleteFiles">
          {{ themeStore.t('install.deleteFiles') }}
        </el-checkbox>
      </div>
      <template #footer>
        <el-button @click="showBatchDeleteDialog = false">{{ themeStore.t('common.cancel') }}</el-button>
        <el-button type="danger" :loading="batchDeleting" @click="confirmBatchDelete">
          {{ themeStore.t('common.delete') }}
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useDownloadStore, type PendingApp } from "../stores/download";
import { useToastStore } from "../stores/toast";
import { useThemeStore } from "../stores/theme";
import PageHeader from "../components/PageHeader.vue";
import EmptyState from "../components/EmptyState.vue";
import { formatSize } from "../utils/format";
import { CircleCheck, Loading } from "@element-plus/icons-vue";

const downloadStore = useDownloadStore();
const toastStore = useToastStore();
const themeStore = useThemeStore();

// --- Install handlers ---

onMounted(() => {
  downloadStore.fetchPendingApps();
});

const selectedIds = ref([]);
const showInstallDialog = ref(false);
const installingApp = ref(null);
const batchApps = ref([]);
const isCompressed = ref(false);
const installDir = ref("");

// Install options
const installOptions = ref({
  createShortcut: false,
  addToPath: false,
});

const installableApps = computed(() => downloadStore.pendingApps);

// Pagination
const opCurrentPage = ref(1);
const opPageSize = ref(20);

const paginatedInstallable = computed(() => {
  const start = (opCurrentPage.value - 1) * opPageSize.value;
  return installableApps.value.slice(start, start + opPageSize.value);
});

const pendingCount = computed(() => downloadStore.pendingApps.length);

const selectAll = computed({
  get: () => pendingCount.value > 0 && selectedIds.value.length === pendingCount.value,
  set: () => {},
});

const isIndeterminate = computed(
  () => selectedIds.value.length > 0 && selectedIds.value.length < pendingCount.value
);

const showBatchDeleteDialog = ref(false);
const batchDeleteFiles = ref(false);
const batchDeleting = ref(false);

function handleSelectAll(val) {
  if (val) {
    selectedIds.value = downloadStore.pendingApps.map((a) => a.task_id);
  } else {
    selectedIds.value = [];
  }
}

function toggleSelect(taskId) {
  const idx = selectedIds.value.indexOf(taskId);
  if (idx === -1) {
    selectedIds.value.push(taskId);
  } else {
    selectedIds.value.splice(idx, 1);
  }
}

async function handleSingleDelete(app) {
  try {
    await invoke("delete_install_tasks", {
      taskIds: [app.task_id],
      fileNames: [app.file_name],
      deleteFiles: false,
    });
    toastStore.success(themeStore.t("install.deleteSuccess", {
      deleted: 1,
      files: 0,
    }));
    selectedIds.value = selectedIds.value.filter((id) => id !== app.task_id);
    await refreshData();
  } catch (e) {
    toastStore.error(themeStore.t("install.deleteFailed") + ": " + e);
  }
}

function isIconUrl(value) {
  if (!value) return false;
  return /^data:image\//.test(value) || /^https?:\/\//.test(value) || /\.(png|jpe?g|gif|webp|svg|ico|bmp)$/i.test(value);
}

function formatDate(dateStr) {
  if (!dateStr) return "-";
  try {
    const d = new Date(dateStr);
    if (isNaN(d.getTime())) return dateStr.slice(0, 10);
    return d.toLocaleDateString();
  } catch {
    return dateStr.slice(0, 10);
  }
}

async function refreshData() {
  await downloadStore.refreshPendingApps();
  // Reset to page 1 on refresh
  opCurrentPage.value = 1;
}

// Auto-navigate to previous page when current page becomes empty after delete
watch(paginatedInstallable, (items) => {
  if (items.length === 0 && installableApps.value.length > 0 && opCurrentPage.value > 1) {
    opCurrentPage.value = Math.max(1, opCurrentPage.value - 1);
  }
});

function handleBatchDelete() {
  if (selectedIds.value.length === 0) return;
  batchDeleteFiles.value = false;
  showBatchDeleteDialog.value = true;
}

async function confirmBatchDelete() {
  batchDeleting.value = true;
  try {
    const selectedApps = downloadStore.pendingApps.filter(
      (a) => selectedIds.value.includes(a.task_id)
    );
    const taskIds = selectedApps.map((a) => a.task_id);
    const fileNames = selectedApps.map((a) => a.file_name);

    const result = await invoke("delete_install_tasks", {
      taskIds: taskIds,
      fileNames: fileNames,
      deleteFiles: batchDeleteFiles.value,
    }) as { deleted_count: number; file_deleted_count: number };

    toastStore.success(
      themeStore.t("install.deleteSuccess", {
        deleted: result.deleted_count,
        files: result.file_deleted_count,
      })
    );
    selectedIds.value = [];
    showBatchDeleteDialog.value = false;
    await refreshData();
  } catch (e) {
    toastStore.error(themeStore.t("install.deleteFailed") + ": " + e);
  } finally {
    batchDeleting.value = false;
  }
}

async function handleSingleInstall(app: PendingApp) {
  installingApp.value = app;
  batchApps.value = [];
  isCompressed.value = downloadStore.isCompressedApp(app);

  // Fetch the actual install directory from settings
  try {
    const settings = await invoke<Record<string, unknown>>("get_settings");
    const dir = (settings.install_dir as string) || "";
    if (dir) {
      // Show the base install directory (each app gets its own subfolder)
      installDir.value = dir;
    } else {
      installDir.value = "";
    }
  } catch {
    installDir.value = "";
  }

  installOptions.value = { createShortcut: false, addToPath: false };
  showInstallDialog.value = true;
}

async function confirmInstall() {
  if (batchApps.value.length > 0) {
    try {
      await downloadStore.installBatch(batchApps.value, installOptions.value);
      toastStore.success(themeStore.t("install.batchSuccess", { count: batchApps.value.length }));
      selectedIds.value = [];
    } catch (e) {
      const msg = extractErrorMessage(e);
      toastStore.error(themeStore.t("install.batchFailed") + ": " + msg, 5000);
    } finally {
      showInstallDialog.value = false;
      batchApps.value = [];
      installingApp.value = null;
    }
  } else if (installingApp.value) {
    try {
      await downloadStore.installSingle(installingApp.value, installOptions.value);
      toastStore.success(themeStore.t("install.installSuccess", { name: installingApp.value.app_name }));
      selectedIds.value = selectedIds.value.filter((id) => id !== installingApp.value.task_id);
    } catch (e) {
      const msg = extractErrorMessage(e);
      toastStore.error(themeStore.t("install.installFailed", { name: installingApp.value.app_name }) + ": " + msg, 5000);
    } finally {
      showInstallDialog.value = false;
      installingApp.value = null;
    }
  }
}

/** Extract a clean user-facing message from an error value */
function extractErrorMessage(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message || String(e);
  return String(e || "未知错误");
}

function handleBatchInstall() {
  if (selectedIds.value.length === 0) return;
  const apps = downloadStore.pendingApps.filter(
    (a) => selectedIds.value.includes(a.task_id) && !a.installed
  );
  if (apps.length === 0) return;

  const hasCompressed = apps.some(a => downloadStore.isCompressedApp(a));
  isCompressed.value = hasCompressed;
  installingApp.value = null;
  batchApps.value = apps;
  installOptions.value = { createShortcut: false, addToPath: false };
  showInstallDialog.value = true;
}
</script>

<style scoped>
.selected-count {
  font-size: 0.8125rem;
  margin-left: 2px;
  opacity: 0.85;
}

.install-list {
  display: flex;
  flex-direction: column;
}

.select-all-bar {
  display: flex;
  align-items: center;
  gap: var(--app-space-md);
  padding: var(--app-space-md) var(--app-space-lg);
  margin-bottom: var(--app-space-md);
  background: var(--app-surface);
  border-radius: var(--app-radius-lg);
  border: 1px solid var(--app-border);
  box-shadow: var(--app-shadow-sm);
  position: sticky;
  top: 0;
  z-index: 2;
}

.total-count {
  font-size: 0.8125rem;
  color: var(--app-text-secondary);
}

.install-item {
  margin-bottom: var(--app-space-sm);
}

.install-card {
  --el-card-border-color: var(--app-border);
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

.app-name {
  font-weight: 600;
  font-size: 0.9375rem;
  color: var(--app-text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  letter-spacing: -0.01em;
}

.app-meta {
  margin-top: 4px;
  display: flex;
  align-items: center;
  flex-wrap: wrap;
}

.is-installed .install-card {
  opacity: 0.72;
}

.is-installed .install-card:hover {
  opacity: 0.85;
}

.app-info {
  display: flex;
  align-items: center;
  min-width: 0;
  flex-wrap: wrap;
  gap: 4px;
}

.install-options-content {
  padding: 0 4px;
}

.install-app-info {
  display: flex;
  align-items: center;
  gap: var(--app-space-lg);
}

.install-app-name {
  font-weight: 600;
  font-size: 1rem;
  color: var(--app-text-primary);
}

.install-app-meta {
  margin-top: 4px;
  display: flex;
  align-items: center;
  gap: var(--app-space-sm);
}

.install-file-type {
  font-size: 0.8125rem;
  color: var(--app-text-secondary);
}

.install-type-section {
  display: flex;
  align-items: center;
  margin-bottom: var(--app-space-lg);
}

.install-type-label {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.875rem;
  color: var(--app-text-secondary);
}

.option-hint {
  font-size: 0.75rem;
  color: var(--app-text-tertiary);
  margin-left: 24px;
  margin-top: 2px;
}

.batch-delete-content {
  text-align: center;
  padding: var(--app-space-sm) 0;
}

.delete-confirm-text {
  margin: var(--app-space-md) 0 var(--app-space-xl);
  font-size: 0.9375rem;
  color: var(--app-text-primary);
  line-height: 1.5;
}

.pagination-wrapper {
  display: flex;
  justify-content: flex-end;
  margin-top: var(--app-space-md);
}
</style>

<style>
.install-options-dialog .el-dialog__body,
.batch-delete-dialog .el-dialog__body {
  max-height: 70vh;
  overflow-y: auto;
}
</style>
