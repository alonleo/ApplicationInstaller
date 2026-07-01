<template>
  <div class="data-manage-view page-view">
    <PageHeader>
      <template #actions>
        <el-input
          v-model="searchQuery"
          :placeholder="themeStore.t('dataManage.searchPlaceholder')"
          clearable
          style="width: 220px"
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
        <div class="toolbar-group">
          <el-button type="primary" @click="openAddModal">
            <el-icon><Plus /></el-icon>
            {{ themeStore.t('dataManage.addApp') }}
          </el-button>
          <el-button plain @click="appStore.fetchApps()">
            <el-icon><Refresh /></el-icon>
            {{ themeStore.t('dataManage.refresh') }}
          </el-button>
          <el-button plain @click="showConfigManage = true">
            <el-icon><CollectionTag /></el-icon>
            {{ themeStore.t('configManage.manageTitle') }}
          </el-button>
          <el-button plain @click="handleLoadLocalFile">
            <el-icon><FolderOpened /></el-icon>
            {{ themeStore.t('dataManage.loadLocalFile') }}
          </el-button>
        </div>
        <div class="toolbar-group">
          <el-button type="primary" plain @click="showExportDialog = true">
            <el-icon><Upload /></el-icon>
            {{ themeStore.t('dataManage.exportApps') }}
          </el-button>
          <el-button plain @click="showImportDialog = true">
            <el-icon><Download /></el-icon>
            {{ themeStore.t('dataManage.importApps') }}
          </el-button>
        </div>
      </template>
    </PageHeader>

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
      :title="themeStore.t('dataManage.empty')"
    />

    <div v-else class="table-container surface-card">
      <el-table
        ref="tableRef"
        :data="paginatedApps"
        stripe
        style="width: 100%"
        size="small"
        default-expand-all
        @selection-change="onSelectionChange"
      >
        <el-table-column type="index" label="#" width="50" />
        <el-table-column type="selection" width="40" />
        <el-table-column :label="themeStore.t('dataManage.nameColumn')" min-width="160">
          <template #default="{ row }">
            <div class="d-flex align-items-center gap-2">
              <el-icon color="var(--el-color-primary)"><Box /></el-icon>
              <span>{{ row.name }}</span>
            </div>
          </template>
        </el-table-column>
        <el-table-column :label="themeStore.t('dataManage.versionColumn')" width="100">
          <template #default="{ row }">
            <el-tag type="info" size="small">v{{ row.version }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column :label="themeStore.t('dataManage.categoryColumn')" width="130">
          <template #default="{ row }">
            <el-tag
              v-if="categoryStore.getCategoryColor(row.category)"
              :color="categoryStore.getCategoryColor(row.category)"
              size="small"
              :style="{ color: '#fff', border: 'none' }"
            >
              {{ categoryLabel(row.category) }}
            </el-tag>
            <el-tag v-else size="small" type="info">
              {{ categoryLabel(row.category) }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column :label="themeStore.t('dataManage.platformColumn')" width="90">
          <template #default="{ row }">
            <span class="text-secondary">{{ row.platform || "windows" }}</span>
          </template>
        </el-table-column>
        <el-table-column :label="themeStore.t('dataManage.downloadTypeColumn')" width="110">
          <template #default="{ row }">
            <el-tag
              v-if="downloadTypeStore.getTypeColor(row.download_type)"
              :color="downloadTypeStore.getTypeColor(row.download_type)"
              size="small"
              :style="{ color: '#fff', border: 'none' }"
            >
              {{ row.download_type || "exe" }}
            </el-tag>
            <el-tag v-else size="small" type="warning">
              {{ row.download_type || "exe" }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column :label="themeStore.t('dataManage.fileSizeColumn')" width="110">
          <template #default="{ row }">
            <span class="text-secondary small">{{ formatSize(row.file_size) }}</span>
          </template>
        </el-table-column>
        <el-table-column :label="themeStore.t('dataManage.createdAtColumn')" width="120">
          <template #default="{ row }">
            <span class="text-secondary small">{{ formatDate(row.created_at) }}</span>
          </template>
        </el-table-column>
        <el-table-column :label="themeStore.t('dataManage.actionsColumn')" width="100" fixed="right">
          <template #default="{ row }">
            <el-button size="small" @click="handleEdit(row)" :title="themeStore.t('common.edit')">
              <el-icon><Edit /></el-icon>
            </el-button>
            <el-button size="small" type="danger" @click="handleDelete(row)" :title="themeStore.t('common.delete')">
              <el-icon><Delete /></el-icon>
            </el-button>
          </template>
        </el-table-column>
      </el-table>
      <div class="pagination-wrapper">
        <el-pagination
          v-model:current-page="currentPage"
          v-model:page-size="pageSize"
          :page-sizes="[10, 20, 50, 100]"
          :total="filteredApps.length"
          layout="total, sizes, prev, pager, next, jumper"
          small
          @current-change="onPageChange"
          @size-change="onPageSizeChange"
        />
      </div>
    </div>

    <!-- Add/Edit Dialog -->
    <AppEditDialog v-model="showModal" :app="editingApp" @saved="editingApp = null" />

    <ConfigManageDialog v-model="showConfigManage" />

    <!-- Export Field Selection Dialog -->
    <el-dialog
      v-model="showExportFieldDialog"
      :title="themeStore.t('dataManage.exportFieldSelectTitle')"
      width="480px"
      :close-on-click-modal="false"
      class="app-dialog"
      @open="initExportFieldDialog"
    >
      <div class="field-select-hint">{{ themeStore.t('dataManage.exportFieldSelectHint') }}</div>
      <el-checkbox
        v-model="exportSelectAll"
        :indeterminate="exportFieldIndeterminate"
        @change="onExportSelectAllChange"
      >
        {{ themeStore.t('common.selectAll') }}
      </el-checkbox>
      <el-divider style="margin: 8px 0" />
      <el-checkbox-group v-model="exportSelectedFieldKeys" class="field-checkbox-group">
        <el-checkbox
          v-for="field in exportAvailableFields"
          :key="field.key"
          :label="field.key"
        >
          {{ field.label }}
        </el-checkbox>
      </el-checkbox-group>
      <template #footer>
        <el-button @click="showExportFieldDialog = false">{{ themeStore.t('common.cancel') }}</el-button>
        <el-button type="primary" @click="confirmExportFields">
          {{ themeStore.t('common.confirm') }}
        </el-button>
      </template>
    </el-dialog>

    <!-- Export Dialog -->
    <el-dialog
      v-model="showExportDialog"
      :title="themeStore.t('dataManage.exportApps')"
      width="400px"
      :close-on-click-modal="false"
      class="app-dialog"
    >
      <div class="dialog-section">
        <h4 class="dialog-section-title">
          <el-icon><Upload /></el-icon>
          {{ themeStore.t('dataManage.exportApps') }}
        </h4>
        <p class="dialog-section-hint">{{ themeStore.t('dataManage.exportSelectHint') }}</p>
        <div class="format-buttons">
          <el-button
            type="primary"
            size="large"
            @click="showExportDialog = false; handleExportWithFieldSelect('json')"
          >
            <el-icon><Upload /></el-icon>
            <span>{{ themeStore.t('dataManage.exportAsJson') }}</span>
          </el-button>
          <el-button
            type="success"
            size="large"
            @click="showExportDialog = false; handleExportWithFieldSelect('xlsx')"
          >
            <el-icon><Document /></el-icon>
            <span>{{ themeStore.t('dataManage.exportAsXlsx') }}</span>
          </el-button>
        </div>
      </div>
      <el-divider />
      <div class="dialog-section">
        <h4 class="dialog-section-title">
          <el-icon><Document /></el-icon>
          {{ themeStore.t('dataManage.template') }}
        </h4>
        <p class="dialog-section-hint">{{ themeStore.t('dataManage.templateHint') }}</p>
        <div class="format-buttons">
          <el-button
            size="large"
            @click="handleTemplateDownload('json'); showExportDialog = false"
          >
            <el-icon><Download /></el-icon>
            <span>{{ themeStore.t('dataManage.templateJson') }}</span>
          </el-button>
          <el-button
            size="large"
            @click="handleTemplateDownload('xlsx'); showExportDialog = false"
          >
            <el-icon><Download /></el-icon>
            <span>{{ themeStore.t('dataManage.templateXlsx') }}</span>
          </el-button>
        </div>
      </div>
      <template #footer>
        <el-button @click="showExportDialog = false">{{ themeStore.t('common.close') }}</el-button>
      </template>
    </el-dialog>

    <!-- Import Dialog -->
    <el-dialog
      v-model="showImportDialog"
      :title="themeStore.t('dataManage.importApps')"
      width="400px"
      :close-on-click-modal="false"
      class="app-dialog"
    >
      <div class="dialog-section">
        <h4 class="dialog-section-title">
          <el-icon><Download /></el-icon>
          {{ themeStore.t('dataManage.importApps') }}
        </h4>
        <p class="dialog-section-hint">{{ themeStore.t('dataManage.importSelectHint') }}</p>
        <div class="format-buttons">
          <el-button
            type="primary"
            size="large"
            @click="showImportDialog = false; handleImportFormat('json')"
          >
            <el-icon><Download /></el-icon>
            <span>{{ themeStore.t('dataManage.importAsJson') }}</span>
          </el-button>
          <el-button
            type="success"
            size="large"
            @click="showImportDialog = false; handleImportFormat('xlsx')"
          >
            <el-icon><Document /></el-icon>
            <span>{{ themeStore.t('dataManage.importAsXlsx') }}</span>
          </el-button>
        </div>
      </div>
      <template #footer>
        <el-button @click="showImportDialog = false">{{ themeStore.t('common.close') }}</el-button>
      </template>
    </el-dialog>

    <!-- Delete Confirmation Dialog -->
    <el-dialog
      v-model="deleteDialogVisible"
      :title="themeStore.t('common.delete')"
      width="400px"
      :close-on-click-modal="false"
      custom-class="app-dialog delete-confirm-dialog"
    >
      <div class="delete-confirm-content">
        <el-icon :size="48" color="var(--el-color-warning)" style="display: block; margin: 0 auto 16px;">
          <WarningFilled />
        </el-icon>
        <p class="delete-confirm-text">
          {{ themeStore.t('dataManage.deleteConfirm', { name: deletingApp?.name, version: deletingApp?.version }) }}
        </p>
      </div>
      <template #footer>
        <el-button @click="deleteDialogVisible = false">{{ themeStore.t('common.cancel') }}</el-button>
        <el-button type="danger" :loading="deleting" @click="confirmDelete">
          {{ themeStore.t('common.delete') }}
        </el-button>
      </template>
    </el-dialog>

    <!-- Local File Loading Dialog with Exclusion Rules -->
    <el-dialog
      v-model="showLocalFileDialog"
      :title="themeStore.t('dataManage.loadLocalFile')"
      width="550px"
      :close-on-click-modal="false"
      class="app-dialog"
      @close="handleLocalFileDialogClose"
    >
      <div v-if="localFileData" class="local-file-info">
        <!-- Parsed file info -->
        <el-descriptions :column="2" border size="small">
          <el-descriptions-item :label="themeStore.t('dataManage.formAppName')">
            {{ localFileData.rawName }}
          </el-descriptions-item>
          <el-descriptions-item :label="themeStore.t('dataManage.formVersion')">
            {{ localFileData.version || '-' }}
          </el-descriptions-item>
          <el-descriptions-item :label="themeStore.t('dataManage.formDownloadType')">
            {{ localFileData.downloadType }}
          </el-descriptions-item>
          <el-descriptions-item :label="themeStore.t('dataManage.fileSizeColumn')">
            {{ formatSize(localFileData.fileSize) }}
          </el-descriptions-item>
        </el-descriptions>

        <el-divider content-position="left">
          <el-icon><Filter /></el-icon>
          {{ themeStore.t('dataManage.exclusionRules') }}
        </el-divider>

        <!-- Exclusion rules input -->
        <div class="exclusion-section">
          <p class="exclusion-hint">{{ themeStore.t('dataManage.exclusionRulesHint') }}</p>
          <div class="exclusion-input-row">
            <el-input
              v-model="localFileExclusionRules"
              :placeholder="themeStore.t('dataManage.exclusionRulesPlaceholder')"
              style="flex: 1"
            >
              <template #prefix>
                <el-icon><Remove /></el-icon>
              </template>
            </el-input>
          </div>
          <div style="margin-top: 8px">
            <el-checkbox v-model="localFileCaseSensitive">
              {{ themeStore.t('dataManage.caseSensitive') }}
            </el-checkbox>
          </div>
        </div>

        <!-- Name preview -->
        <el-divider />
        <div class="name-preview">
          <span class="preview-label">{{ themeStore.t('dataManage.namePreview') }}:</span>
          <el-tag type="success" size="large" effect="dark">{{ computedAppName }}</el-tag>
        </div>
      </div>

      <template #footer>
        <el-button @click="showLocalFileDialog = false">{{ themeStore.t('common.cancel') }}</el-button>
        <el-button type="primary" @click="confirmLocalFile">
          {{ themeStore.t('common.confirm') }}
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from "vue";
import { ElMessageBox } from "element-plus";
import { invoke } from "@tauri-apps/api/core";
import { useAppStore } from "../stores/app";
import { useCategoryStore } from "../stores/category";
import { useDownloadTypeStore } from "../stores/downloadType";
import { useToastStore } from "../stores/toast";
import { useThemeStore } from "../stores/theme";
import { WarningFilled } from "@element-plus/icons-vue";
import ConfigManageDialog from "../components/ConfigManageDialog.vue";
import AppEditDialog from "../components/AppEditDialog.vue";
import PageHeader from "../components/PageHeader.vue";
import EmptyState from "../components/EmptyState.vue";
import { Box, Loading } from "@element-plus/icons-vue";
import { formatSize, capitalizeName } from "../utils/format";
import { v4 as uuidv4 } from "uuid";

const appStore = useAppStore();
const categoryStore = useCategoryStore();
const downloadTypeStore = useDownloadTypeStore();
const toastStore = useToastStore();
const themeStore = useThemeStore();
const showConfigManage = ref(false);

const editingApp = ref(null);
const showModal = ref(false);
const searchQuery = ref("");
const debouncedQuery = ref("");
const categoryFilter = ref("");
const tableRef = ref(null);
const selectedRows = ref([]);

// Delete confirmation state
const deleteDialogVisible = ref(false);
const deleting = ref(false);
const deletingApp = ref(null);

// Pagination
const currentPage = ref(1);
const pageSize = ref(20);

const paginatedApps = computed(() => {
  const start = (currentPage.value - 1) * pageSize.value;
  return filteredApps.value.slice(start, start + pageSize.value);
});

function onPageChange(page) {
  currentPage.value = page;
}

function onPageSizeChange(size) {
  pageSize.value = size;
  currentPage.value = 1;
}

// Reset to page 1 when filters change
watch(debouncedQuery, () => { currentPage.value = 1; });
watch(categoryFilter, () => { currentPage.value = 1; });

// Local file loading dialog state
const showLocalFileDialog = ref(false);
const localFileData = ref(null);
const localFileExclusionRules = ref("");
const localFileCaseSensitive = ref(false);

// Export field selection
const EXPORT_FIELD_DEFS = [
  { key: "name", labelKey: "dataManage.formAppName" },
  { key: "version", labelKey: "dataManage.formVersion" },
  { key: "download_url", labelKey: "dataManage.formDownloadUrl" },
  { key: "category", labelKey: "dataManage.formCategory" },
  { key: "platform", labelKey: "dataManage.formPlatform" },
  { key: "description", labelKey: "dataManage.formDescription" },
  { key: "author", labelKey: "dataManage.formAuthor" },
  { key: "homepage_url", labelKey: "dataManage.formHomepageUrl" },
  { key: "file_hash", labelKey: "dataManage.formFileHash" },
  { key: "silent_args", labelKey: "dataManage.formSilentArgs" },
  { key: "download_type", labelKey: "dataManage.formDownloadType" },
  { key: "download_dir", labelKey: "dataManage.formDownloadDir" },
  { key: "install_dir", labelKey: "dataManage.formInstallDir" },
  { key: "file_size", labelKey: "dataManage.fileSizeColumn" },
];
const showExportFieldDialog = ref(false);
const showExportDialog = ref(false);
const showImportDialog = ref(false);
const exportSelectedFieldKeys = ref([]);
const exportSelectAll = ref(true);
const exportFormatPending = ref(null); // 'json' or 'xlsx'
const exportAvailableFields = computed(() =>
  EXPORT_FIELD_DEFS.map((f) => ({
    key: f.key,
    label: themeStore.t(f.labelKey),
  }))
);
const exportFieldIndeterminate = computed(() => {
  const total = exportAvailableFields.value.length;
  const selected = exportSelectedFieldKeys.value.length;
  return selected > 0 && selected < total;
});

function initExportFieldDialog() {
  exportSelectedFieldKeys.value = EXPORT_FIELD_DEFS.map((f) => f.key);
  exportSelectAll.value = true;
}

function onExportSelectAllChange(val) {
  exportSelectedFieldKeys.value = val
    ? EXPORT_FIELD_DEFS.map((f) => f.key)
    : [];
}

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

const filteredApps = computed(() => {
  let result = appStore.apps;
  if (categoryFilter.value) {
    result = result.filter((app) => app.category === categoryFilter.value);
  }
  if (debouncedQuery.value.trim()) {
    const query = debouncedQuery.value.toLowerCase();
    result = result.filter(
      (app) =>
        app.name.toLowerCase().includes(query) ||
        (app.description && app.description.toLowerCase().includes(query)) ||
        (app.author && app.author.toLowerCase().includes(query))
    );
  }
  return result;
});

/**
 * Get category color from store with fallback to hardcoded mapping.
 */
function categoryColor(category) {
  const color = categoryStore.getCategoryColor(category);
  if (color) return color;
  const fallback = {
    browser: '#409EFF',
    editor: '#67C23A',
    media: '#909399',
    utility: '#E6A23C',
    game: '#F56C6C',
  };
  return fallback[category] || null;
}

function categoryLabel(category) {
  const translated = themeStore.t(`category.${category}`);
  return translated !== `category.${category}` ? translated : category;
}

function categoryTagType(category) {
  const color = categoryStore.getCategoryColor(category);
  if (color) return null;
  const map = {
    browser: "primary",
    editor: "success",
    media: "info",
    utility: "warning",
    game: "danger",
  };
  return map[category] || "info";
}

function formatDate(dateStr) {
  if (!dateStr) return "-";
  try {
    const d = new Date(dateStr);
    if (isNaN(d.getTime())) return dateStr.slice(0, 10);
    // Use current locale for date formatting
    const locale = themeStore.currentLocale === "ja-JP" ? "ja-JP" : themeStore.currentLocale === "en-US" ? "en-US" : "zh-CN";
    return d.toLocaleDateString(locale, {
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
    });
  } catch {
    return dateStr.slice(0, 10);
  }
}

/**
 * Parse version number from a file path or filename.
 * Looks for semver-like patterns (x.y.z or x.y.z.w).
 */
function parseVersionFromPath(path) {
  const pathVersionRegex = /\/(\d+\.\d+(?:\.\d+){1,2})\//;
  const m1 = path.match(pathVersionRegex);
  if (m1) return m1[1];

  const fileVersionRegex = /[\/\\][^\/\\]+[-_](\d+\.\d+(?:\.\d+){1,2})[-_.]/;
  const m2 = path.match(fileVersionRegex);
  if (m2) return m2[1];

  const bareVersionRegex = /[\/\\][^\/\\]*?(\d+\.\d+(?:\.\d+){1,2})\.[a-zA-Z0-9]+$/;
  const m3 = path.match(bareVersionRegex);
  if (m3) return m3[1];

  return null;
}

/**
 * Apply exclusion rules to a raw app name.
 * @param {string} rawName - The raw app name
 * @param {string} exclusionStr - Comma-separated exclusion keywords
 * @param {boolean} caseSensitive - Whether to match case
 * @returns {string} - The cleaned app name
 */
function applyExclusionRules(rawName, exclusionStr, caseSensitive) {
  if (!exclusionStr || !exclusionStr.trim()) return rawName;

  let result = rawName;
  const rules = exclusionStr
    .split(",")
    .map((r) => r.trim())
    .filter((r) => r.length > 0);

  for (const rule of rules) {
    // Simple string replacement (not regex word boundary)
    // This allows matching within compound words like "PowertoysSetup"
    if (caseSensitive) {
      // Case-sensitive replacement
      let idx = result.indexOf(rule);
      while (idx !== -1) {
        result = result.slice(0, idx) + result.slice(idx + rule.length);
        idx = result.indexOf(rule);
      }
    } else {
      // Case-insensitive replacement using regex
      const escapedRule = rule.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
      const regex = new RegExp(escapedRule, "gi");
      result = result.replace(regex, "");
    }
  }

  // Clean up spaces and separators
  result = result.replace(/[-_]+/g, " ").trim();
  result = result.replace(/\s{2,}/g, " ").trim();

  return result;
}

// Computed app name after applying exclusion rules
const computedAppName = computed(() => {
  if (!localFileData.value) return "";
  return applyExclusionRules(
    localFileData.value.rawName,
    localFileExclusionRules.value,
    localFileCaseSensitive.value
  );
});

/**
 * Load exclusion rules settings from database.
 */
async function loadExclusionSettings() {
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    try {
      const settings = await invoke("get_settings") as Record<string, string>;
      localFileExclusionRules.value = settings.name_exclusion_rules || "x64,x86,setup,install,installer";
      localFileCaseSensitive.value = settings.name_exclusion_case_sensitive === "true";
    } catch (e) {
      console.warn("Failed to load exclusion settings:", e);
      localFileExclusionRules.value = "x64,x86,setup,install,installer";
      localFileCaseSensitive.value = false;
    }
  } else {
    // Browser mode - use localStorage
    try {
      const saved = localStorage.getItem("app_settings");
      if (saved) {
        const settings = JSON.parse(saved);
        localFileExclusionRules.value = settings.name_exclusion_rules || "x64,x86,setup,install,installer";
        localFileCaseSensitive.value = settings.name_exclusion_case_sensitive === "true";
      }
    } catch {
      localFileExclusionRules.value = "x64,x86,setup,install,installer";
      localFileCaseSensitive.value = false;
    }
  }
}

/**
 * Save exclusion rules settings to the database.
 */
async function saveExclusionSettings() {
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    try {
      // Save the current exclusion rules to settings
      // We need to use key-value pairs for individual settings
      await invoke("update_setting", {
        key: "name_exclusion_rules",
        value: localFileExclusionRules.value,
      });
      await invoke("update_setting", {
        key: "name_exclusion_case_sensitive",
        value: localFileCaseSensitive.value ? "true" : "false",
      });
    } catch (e) {
      console.warn("Failed to save exclusion settings:", e);
    }
  } else {
    // Browser mode
    try {
      const saved = localStorage.getItem("app_settings");
      const settings = saved ? JSON.parse(saved) : {};
      settings.name_exclusion_rules = localFileExclusionRules.value;
      settings.name_exclusion_case_sensitive = localFileCaseSensitive.value ? "true" : "false";
      localStorage.setItem("app_settings", JSON.stringify(settings));
    } catch {
      // ignore
    }
  }
}

async function handleLoadLocalFile() {
  let filePath = null;

  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: "Installer Files",
            extensions: ["exe", "msi", "zip", "msix", "appx", "iso", "dmg", "deb", "rpm", "AppImage", "pkg"],
          },
          {
            name: "All Files",
            extensions: ["*"],
          },
        ],
        title: themeStore.t("dataManage.loadLocalFile"),
      }) as string | { path: string } | null;
      if (!selected) return;
      filePath = typeof selected === "string" ? selected : selected.path;
      if (!filePath) return;
    } catch (e) {
      toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
      return;
    }
  } else {
    // Browser mode: use hidden file input
    const input = document.createElement("input");
    input.type = "file";
    const fileSelected = await new Promise((resolve) => {
      input.onchange = () => resolve(input.files?.[0] || null);
      input.click();
    });
    if (!fileSelected) return;
    filePath = (fileSelected as File).name;
  }

  // Get file size from the filesystem (Tauri mode only)
  let fileSize = 0;
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    try {
      fileSize = await invoke("get_file_size", { filePath }) as number;
    } catch (e) {
      console.warn("Failed to get file size:", e);
    }
  }

  // Parse the filename to extract app info
  const filename = filePath.split(/[\/\\]/).pop() || filePath;
  const extMatch = filename.match(/\.([a-zA-Z0-9]+)$/);
  const downloadType = extMatch ? extMatch[1].toLowerCase() : "exe";

  // Extract version from filename
  let version = parseVersionFromPath(filename);
  if (!version) {
    version = parseVersionFromPath(filePath);
  }

  // Extract raw app name (before version, without extension)
  let rawAppName = filename;
  if (version) {
    const escapedVersion = version.replace(/\./g, "\\.");
    const nameRegex = new RegExp("^(.+?)[-_ ]?" + escapedVersion);
    const nameMatch = filename.match(nameRegex);
    if (nameMatch) {
      rawAppName = nameMatch[1];
    }
  }
  // Remove extension from name
  rawAppName = rawAppName.replace(/\.(exe|msi|zip|msix|appx|iso|dmg|deb|rpm)$/i, "");
  // Replace dashes/underscores with spaces for cleaner look
  rawAppName = rawAppName.replace(/[-_]+/g, " ").trim();

  // Remove version patterns (like 3.20.1, 2.19.0.0) that may appear inline
  rawAppName = rawAppName.replace(/\d+\.\d+(?:\.\d+){1,2}/g, "").trim();

  if (!rawAppName) {
    rawAppName = filename.replace(/\.[^.]+$/, "");
  }

  // Load current exclusion settings
  await loadExclusionSettings();

  // Set dialog data and show the dialog
  localFileData.value = {
    rawName: rawAppName,
    version: version,
    downloadType: downloadType,
    fileSize: fileSize,
    filePath: filePath,
    filename: filename,
  };
  showLocalFileDialog.value = true;
}

async function confirmLocalFile() {
  if (!localFileData.value) return;

  const { rawName, version, downloadType, fileSize, filePath, filename } = localFileData.value;
  const appName = applyExclusionRules(rawName, localFileExclusionRules.value, localFileCaseSensitive.value);

  if (!appName) {
    toastStore.warning("应用名称不能为空，请调整排除规则");
    return;
  }

  // Save exclusion rules to settings
  await saveExclusionSettings();

  // Add the app to database + create completed download task
  try {
    const now = new Date().toISOString();
    // Auto-detect homepage URL from download URL if it's a web URL
    const homepageMatch = filePath.match(/^(https?:\/\/[^\/]+)/);
    const homepage_url = homepageMatch ? homepageMatch[1] : null;
    await invoke("add_local_file_app", {
      app: {
        id: uuidv4(),
        name: capitalizeName(appName),
        version: version || "1.0.0",
        download_url: filePath,
        description: themeStore.t("dataManage.loadLocalFile"),
        icon_url: null,
        file_size: fileSize > 0 ? fileSize : null,
        category: "other",
        author: null,
        homepage_url,
        file_hash: null,
        silent_args: null,
        platform: "windows",
        download_type: downloadType,
        download_dir: null,
        install_dir: null,
        created_at: now,
        updated_at: now,
      },
      fileName: filename,
      fileSize: fileSize,
    });
    toastStore.success(themeStore.t("dataManage.appAdded"));
    await appStore.fetchApps();
    showLocalFileDialog.value = false;
  } catch (e) {
    toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
  }
}

function handleLocalFileDialogClose() {
  localFileData.value = null;
}

onMounted(() => {
  appStore.fetchApps();
  categoryStore.fetchCategories();
});

function openAddModal() {
  editingApp.value = null;
  showModal.value = true;
}

function handleEdit(app) {
  editingApp.value = app;
  showModal.value = true;
}

function handleDelete(app) {
  deletingApp.value = app;
  deleteDialogVisible.value = true;
}

async function confirmDelete() {
  deleting.value = true;
  try {
    await appStore.deleteApp(deletingApp.value.id);
    toastStore.success(themeStore.t("dataManage.appDeleted"));
    deleteDialogVisible.value = false;
    deletingApp.value = null;
  } catch (e) {
    toastStore.error(themeStore.t("dataManage.deleteFailed") + ": " + e);
  } finally {
    deleting.value = false;
  }
}

function onSelectionChange(rows) {
  selectedRows.value = rows;
}

async function handleExportWithFieldSelect(format) {
  // Check selection first
  const selectedIds = selectedRows.value.map((r) => r.id);
  if (selectedIds.length === 0) {
    try {
      await ElMessageBox.confirm(
        themeStore.t("dataManage.exportNoSelection"),
        themeStore.t("dataManage.exportApps"),
        {
          confirmButtonText: themeStore.t("common.confirm"),
          cancelButtonText: themeStore.t("common.cancel"),
          type: "info",
        }
      );
    } catch {
      return; // User cancelled
    }
  }
  // Store pending format and show field selection dialog
  exportFormatPending.value = format;
  showExportFieldDialog.value = true;
}

async function confirmExportFields() {
  const format = exportFormatPending.value;
  const selectedIds = selectedRows.value.map((r) => r.id);
  const appIds = selectedIds.length > 0 ? selectedIds : null;
  const selectedFields = exportSelectedFieldKeys.value;

  showExportFieldDialog.value = false;

  try {
    if (format === "json") {
      // JSON export
      if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
        const { save } = await import("@tauri-apps/plugin-dialog");
        const filePath = await save({
          defaultPath: "apps-export.json",
          filters: [{ name: "JSON", extensions: ["json"] }],
        });
        if (!filePath) return;
        await appStore.exportApps(filePath, appIds, selectedFields);
      } else {
        await appStore.exportApps(null, appIds, selectedFields);
      }
    } else {
      // XLSX export
      await appStore.exportAppsXlsx(null, appIds, selectedFields);
    }
    toastStore.success(themeStore.t("dataManage.exportSuccess"));
    selectedRows.value = [];
    tableRef.value?.clearSelection();
  } catch (e) {
    toastStore.error(themeStore.t("dataManage.importError") + ": " + e);
  }
}

async function handleImportFormat(format) {
  if (format === "json") {
    await handleImportApps();
    return;
  }
  // XLSX import
  try {
    let filePath = null;
    if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({
        multiple: false,
        filters: [{ name: "Excel", extensions: ["xlsx"] }],
      }) as string | { path: string } | null;
      if (!selected) return;
      filePath = typeof selected === "string" ? selected : selected.path;
      if (!filePath) return;
    } else {
      filePath = await new Promise((resolve, reject) => {
        const input = document.createElement("input");
        input.type = "file";
        input.accept = ".xlsx";
        input.onchange = async (e) => {
          const file = (e.target as HTMLInputElement).files[0];
          if (!file) { reject("no file"); return; }
          resolve(await file.arrayBuffer());
        };
        input.onerror = () => reject("file error");
        input.click();
      });
    }
    const confirmed = await ElMessageBox.confirm(
      themeStore.t("dataManage.importConfirm"),
      themeStore.t("dataManage.importApps"),
      {
        confirmButtonText: themeStore.t("common.confirm"),
        cancelButtonText: themeStore.t("common.cancel"),
        type: "info",
      }
    ).catch(() => false);
    if (!confirmed) return;
    const result = await appStore.importAppsXlsx(filePath);
    toastStore.success(themeStore.t("dataManage.importSuccess", { imported: result.imported, updated: result.updated }));
  } catch (e) {
    if (e !== "no file") {
      toastStore.error(themeStore.t("dataManage.importError") + ": " + e);
    }
  }
}

async function handleTemplateDownload(format) {
  try {
    let dirPath = null;
    if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({
        directory: true,
        multiple: false,
        title: themeStore.t('common.selectDir'),
      }) as string | { path: string } | null;
      if (!selected) return;
      dirPath = typeof selected === "string" ? selected : selected.path;
      if (!dirPath) return;
    }
    await appStore.downloadTemplate(format, dirPath);
    toastStore.success(themeStore.t('dataManage.templateDownloaded'));
  } catch (e) {
    toastStore.error(themeStore.t('common.saveFailed') + ': ' + e);
  }
}

async function handleImportApps() {
  try {
    if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: "JSON",
            extensions: ["json"],
          },
        ],
      }) as string | { path: string } | null;
      if (!selected) return;
      const filePath = typeof selected === "string" ? selected : selected.path;
      if (!filePath) return;

      const confirmed = await ElMessageBox.confirm(
        themeStore.t("dataManage.importConfirm"),
        themeStore.t("dataManage.importApps"),
        {
          confirmButtonText: themeStore.t("common.confirm"),
          cancelButtonText: themeStore.t("common.cancel"),
          type: "info",
        }
      ).catch(() => false);
      if (!confirmed) return;

      const result = await appStore.importApps(filePath);
      toastStore.success(
        themeStore.t("dataManage.importSuccess", {
          imported: result.imported,
          updated: result.updated,
        })
      );
    } else {
      // Browser mode: use file input
      const input = document.createElement("input");
      input.type = "file";
      input.accept = ".json";
      input.onchange = async (e) => {
        const file = (e.target as HTMLInputElement).files[0];
        if (!file) return;
        const text = await file.text();
        const confirmed = await ElMessageBox.confirm(
          themeStore.t("dataManage.importConfirm"),
          themeStore.t("dataManage.importApps"),
          {
            confirmButtonText: themeStore.t("common.confirm"),
            cancelButtonText: themeStore.t("common.cancel"),
            type: "info",
          }
        ).catch(() => false);
        if (!confirmed) return;
        const result = await appStore.importApps("", text);
        toastStore.success(
          themeStore.t("dataManage.importSuccess", {
            imported: result.imported,
            updated: result.updated,
          })
        );
      };
      input.click();
    }
  } catch (e) {
    toastStore.error(themeStore.t("dataManage.importError") + ": " + e);
  }
}
</script>

<style scoped>
.toolbar-group {
  display: flex;
  gap: var(--app-space-sm);
  align-items: center;
  flex-wrap: wrap;
}

.table-container {
  padding: var(--app-space-sm);
  overflow: hidden;
}

.pagination-wrapper {
  display: flex;
  justify-content: flex-end;
  margin-top: var(--app-space-md);
  padding: var(--app-space-sm) var(--app-space-md) var(--app-space-md);
}

.field-checkbox-group {
  display: flex;
  flex-wrap: wrap;
  gap: var(--app-space-sm);
}

.field-checkbox-group .el-checkbox {
  width: calc(50% - 8px);
  margin-right: 0;
}

.field-select-hint {
  margin-bottom: var(--app-space-md);
  font-size: 0.875rem;
  color: var(--app-text-secondary);
}

.dialog-section {
  padding: 4px 0;
}

.dialog-section-title {
  display: flex;
  align-items: center;
  gap: 6px;
  margin: 0 0 var(--app-space-sm) 0;
  font-size: 0.9375rem;
  font-weight: 600;
  color: var(--app-text-primary);
}

.dialog-section-hint {
  margin: 0 0 var(--app-space-md) 0;
  font-size: 0.8125rem;
  color: var(--app-text-secondary);
}

.format-buttons {
  display: flex;
  justify-content: center;
  gap: var(--app-space-lg);
  padding: var(--app-space-sm) 0;
}

.format-buttons .el-button {
  flex: 1;
  max-width: 180px;
  height: 76px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  border-radius: var(--app-radius-lg) !important;
}

.local-file-info {
  padding: 4px 0;
}

.exclusion-section {
  padding: 4px 0;
}

.exclusion-hint {
  margin: 0 0 var(--app-space-sm) 0;
  font-size: 0.8125rem;
  color: var(--app-text-secondary);
}

.exclusion-input-row {
  display: flex;
  gap: var(--app-space-sm);
  align-items: center;
}

.name-preview {
  display: flex;
  align-items: center;
  gap: var(--app-space-md);
  padding: 4px 0;
}

.preview-label {
  font-size: 0.875rem;
  font-weight: 600;
  color: var(--app-text-primary);
  white-space: nowrap;
}

.delete-confirm-content {
  text-align: center;
  padding: var(--app-space-sm) 0;
}

.delete-confirm-text {
  margin: 0;
  font-size: 0.9375rem;
  color: var(--app-text-primary);
  line-height: 1.5;
}
</style>
