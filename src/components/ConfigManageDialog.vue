<template>
  <el-dialog
    v-model="visible"
    :title="themeStore.t('configManage.manageTitle')"
    width="760px"
    :close-on-click-modal="false"
    custom-class="app-dialog config-manage-dialog"
    @open="initDialog"
    @close="handleClose"
  >
    <el-tabs v-model="activeTab" type="border-card">
      <!-- Categories Tab -->
      <el-tab-pane :label="themeStore.t('configManage.categoriesTab')" name="categories">
        <div class="tab-toolbar">
          <el-button type="primary" size="small" @click="openCatAddForm">
            <el-icon><Plus /></el-icon>
            {{ themeStore.t('categoryManage.addCategory') }}
          </el-button>
        </div>

        <!-- Category table -->
        <el-table :data="categoryStore.categories" stripe style="width: 100%" size="small" :max-height="catTableMaxHeight">
          <el-table-column type="index" label="#" width="50" />
          <el-table-column :label="themeStore.t('categoryManage.nameColumn')" width="200">
            <template #default="{ row }">
              <div class="name-cell">
                <span
                  class="color-dot"
                  :style="{ backgroundColor: row.color || 'var(--el-text-color-disabled)' }"
                ></span>
                <span class="item-name">{{ categoryLabel(row.name) }}</span>
                <span class="item-key">{{ row.name }}</span>
              </div>
            </template>
          </el-table-column>
          <el-table-column :label="themeStore.t('categoryManage.descriptionColumn')" min-width="160">
            <template #default="{ row }">
              <span class="text-secondary">{{ row.description || '-' }}</span>
            </template>
          </el-table-column>
          <el-table-column :label="themeStore.t('categoryManage.colorLabel')" width="100">
            <template #default="{ row }">
              <el-tag v-if="row.color" :color="row.color" class="color-preview-tag" :style="{ border: '1px solid var(--el-border-color)', color: '#fff' }">
                {{ row.color }}
              </el-tag>
              <span v-else class="text-secondary">-</span>
            </template>
          </el-table-column>
          <el-table-column :label="themeStore.t('dataManage.actionsColumn')" width="120" fixed="right">
            <template #default="{ row }">
              <el-button size="small" @click="openCatEditForm(row)" :title="themeStore.t('common.edit')">
                <el-icon><Edit /></el-icon>
              </el-button>
              <el-button size="small" type="danger" @click="handleCatDelete(row)" :title="themeStore.t('common.delete')">
                <el-icon><Delete /></el-icon>
              </el-button>
            </template>
          </el-table-column>
        </el-table>
      </el-tab-pane>

      <!-- Download Types Tab -->
      <el-tab-pane :label="themeStore.t('configManage.downloadTypesTab')" name="downloadTypes">
        <div class="tab-toolbar">
          <el-button type="primary" size="small" @click="openDtAddForm">
            <el-icon><Plus /></el-icon>
            {{ themeStore.t('downloadType.addType') }}
          </el-button>
        </div>

        <!-- Download type table -->
        <el-table :data="downloadTypeStore.types" stripe style="width: 100%" size="small" :max-height="dtTableMaxHeight">
          <el-table-column type="index" label="#" width="50" />
          <el-table-column :label="themeStore.t('downloadType.typeName')" width="200">
            <template #default="{ row }">
              <div class="name-cell">
                <span
                  class="color-dot"
                  :style="{ backgroundColor: row.color || 'var(--el-text-color-disabled)' }"
                ></span>
                <span class="item-name">{{ row.name }}</span>
                <span class="item-key">{{ row.name }}</span>
              </div>
            </template>
          </el-table-column>
          <el-table-column :label="themeStore.t('downloadType.descriptionName')" min-width="160">
            <template #default="{ row }">
              <span class="text-secondary">{{ row.description || '-' }}</span>
            </template>
          </el-table-column>
          <el-table-column :label="themeStore.t('categoryManage.colorLabel')" width="100">
            <template #default="{ row }">
              <el-tag v-if="row.color" :color="row.color" class="color-preview-tag" :style="{ border: '1px solid var(--el-border-color)', color: '#fff' }">
                {{ row.color }}
              </el-tag>
              <span v-else class="text-secondary">-</span>
            </template>
          </el-table-column>
          <el-table-column label="安装工具" width="120">
            <template #default="{ row }">
              <span class="text-secondary">{{ row.install_tool || '-' }}</span>
            </template>
          </el-table-column>
          <el-table-column label="安装参数" width="120">
            <template #default="{ row }">
              <span class="text-secondary">{{ row.install_args || '-' }}</span>
            </template>
          </el-table-column>
          <el-table-column :label="themeStore.t('dataManage.actionsColumn')" width="120" fixed="right">
            <template #default="{ row }">
              <el-button size="small" @click="openDtEditForm(row)" :title="themeStore.t('common.edit')">
                <el-icon><Edit /></el-icon>
              </el-button>
              <el-button size="small" type="danger" @click="handleDtDelete(row)" :title="themeStore.t('common.delete')">
                <el-icon><Delete /></el-icon>
              </el-button>
            </template>
          </el-table-column>
        </el-table>
      </el-tab-pane>
    </el-tabs>

    <template #footer>
      <el-button @click="visible = false">{{ themeStore.t('common.close') }}</el-button>
    </template>
  </el-dialog>

  <!-- Delete Category Confirmation Dialog -->
  <el-dialog
    v-model="catDeleteDialogVisible"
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
        {{ themeStore.t('categoryManage.deleteConfirm', { name: deletingCategoryName }) }}
      </p>
    </div>
    <template #footer>
      <el-button @click="catDeleteDialogVisible = false">{{ themeStore.t('common.cancel') }}</el-button>
      <el-button type="danger" :loading="catDeleting" @click="confirmCatDelete">
        {{ themeStore.t('common.delete') }}
      </el-button>
    </template>
  </el-dialog>

  <!-- Delete Download Type Confirmation Dialog -->
  <el-dialog
    v-model="dtDeleteDialogVisible"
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
        {{ themeStore.t('downloadType.deleteConfirm', { name: deletingDtName }) }}
      </p>
    </div>
    <template #footer>
      <el-button @click="dtDeleteDialogVisible = false">{{ themeStore.t('common.cancel') }}</el-button>
      <el-button type="danger" :loading="dtDeleting" @click="confirmDtDelete">
        {{ themeStore.t('common.delete') }}
      </el-button>
    </template>
  </el-dialog>

  <!-- Category Add/Edit Dialog -->
  <el-dialog
    v-model="catDialogVisible"
    :title="editingCategory ? themeStore.t('categoryManage.editCategory') : themeStore.t('categoryManage.addCategory')"
    width="480px"
    :close-on-click-modal="false"
    custom-class="app-dialog category-form-dialog"
    @close="cancelCatForm"
  >
    <el-form :model="catForm" label-position="top" size="small">
      <el-row :gutter="16">
        <el-col :span="12">
          <el-form-item :label="themeStore.t('categoryManage.nameLabel')" required>
            <el-input v-model="catForm.name" :placeholder="themeStore.t('categoryManage.namePlaceholder')" />
          </el-form-item>
          <div v-if="themeStore.t('category.' + catForm.name) !== 'category.' + catForm.name" class="translation-hint">
            <el-icon size="12"><InfoFilled /></el-icon>
            {{ themeStore.t('categoryManage.displayAs') }} <strong>{{ themeStore.t('category.' + catForm.name) }}</strong>
          </div>
        </el-col>
        <el-col :span="12">
          <el-form-item :label="themeStore.t('categoryManage.descriptionLabel')">
            <el-input v-model="catForm.description" :placeholder="themeStore.t('categoryManage.descriptionPlaceholder')" />
          </el-form-item>
        </el-col>
      </el-row>
      <el-form-item :label="themeStore.t('categoryManage.colorLabel')">
        <div class="color-picker-row">
          <el-color-picker v-model="catForm.color" show-alpha :predefine="predefinedColors" />
          <el-tag v-if="catForm.color" :color="catForm.color" class="color-preview-tag" :style="{ border: '1px solid var(--el-border-color)' }">
            {{ catForm.color }}
          </el-tag>
        </div>
      </el-form-item>
    </el-form>
    <template #footer>
      <el-button @click="cancelCatForm">{{ themeStore.t('common.cancel') }}</el-button>
      <el-button type="primary" :loading="catSaving" @click="saveCategory">
        {{ editingCategory ? themeStore.t('common.save') : themeStore.t('common.add') }}
      </el-button>
    </template>
  </el-dialog>

  <!-- Download Type Add/Edit Dialog -->
  <el-dialog
    v-model="dtDialogVisible"
    :title="editingDownloadType ? themeStore.t('downloadType.editType') : themeStore.t('downloadType.addType')"
    width="520px"
    :close-on-click-modal="false"
    custom-class="app-dialog download-type-form-dialog"
    @close="cancelDtForm"
  >
    <el-form :model="dtForm" label-position="top" size="small">
      <el-row :gutter="16">
        <el-col :span="12">
          <el-form-item :label="themeStore.t('downloadType.typeName')" required>
            <el-input v-model="dtForm.name" :placeholder="themeStore.t('downloadType.typeName')" />
          </el-form-item>
        </el-col>
        <el-col :span="12">
          <el-form-item :label="themeStore.t('downloadType.descriptionName')">
            <el-input v-model="dtForm.description" :placeholder="themeStore.t('downloadType.descPlaceholder')" />
          </el-form-item>
        </el-col>
      </el-row>
      <el-form-item :label="themeStore.t('categoryManage.colorLabel')">
        <div class="color-picker-row">
          <el-color-picker v-model="dtForm.color" show-alpha :predefine="predefinedColors" />
          <el-tag v-if="dtForm.color" :color="dtForm.color" class="color-preview-tag" :style="{ border: '1px solid var(--el-border-color)' }">
            {{ dtForm.color }}
          </el-tag>
        </div>
      </el-form-item>
      <el-row :gutter="16">
        <el-col :span="12">
          <el-form-item :label="themeStore.t('downloadType.installTool') || '安装工具'">
            <el-input v-model="dtForm.install_tool" placeholder="例如: msiexec" />
            <div class="form-item-hint">留空则使用默认安装行为</div>
          </el-form-item>
        </el-col>
        <el-col :span="12">
          <el-form-item :label="themeStore.t('downloadType.installArgs') || '安装参数'">
            <el-input v-model="dtForm.install_args" placeholder="例如: /i /quiet" />
            <div class="form-item-hint">文件路径会自动追加在最后</div>
          </el-form-item>
        </el-col>
      </el-row>
    </el-form>
    <template #footer>
      <el-button @click="cancelDtForm">{{ themeStore.t('common.cancel') }}</el-button>
      <el-button type="primary" :loading="dtSaving" @click="saveDownloadType">
        {{ editingDownloadType ? themeStore.t('common.save') : themeStore.t('common.add') }}
      </el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, reactive, watch, nextTick, watchEffect } from "vue";
import { useCategoryStore } from "../stores/category";
import { useDownloadTypeStore } from "../stores/downloadType";
import { useToastStore } from "../stores/toast";
import { useThemeStore } from "../stores/theme";
import { WarningFilled } from "@element-plus/icons-vue";
import { v4 as uuidv4 } from "uuid";

const props = defineProps({
  modelValue: { type: Boolean, default: false },
});

const emit = defineEmits(["update:modelValue"]);

const categoryStore = useCategoryStore();
const downloadTypeStore = useDownloadTypeStore();
const toastStore = useToastStore();
const themeStore = useThemeStore();

const visible = ref(false);
const activeTab = ref('categories');

// Table max-height for internal scrolling
const catTableMaxHeight = ref(null);
const dtTableMaxHeight = ref(null);

// --- Predefined colors for quick selection ---
const predefinedColors = [
  '#409EFF', '#67C23A', '#E6A23C', '#F56C6C', '#909399',
  '#B37FEB', '#36CFC9', '#F2A900', '#E84393', '#00B894',
  '#6C5CE7', '#FD79A8', '#00CEC9', '#D63031', '#0984E3',
];

// --- Category state ---
const catDialogVisible = ref(false);
const editingCategory = ref(null);
const catSaving = ref(false);
const catForm = reactive({
  name: "",
  description: "",
  color: null,
});

// --- Delete confirmation state ---
const catDeleteDialogVisible = ref(false);
const catDeleting = ref(false);
const deletingCategory = ref(null);
const deletingCategoryName = ref("");

const dtDeleteDialogVisible = ref(false);
const dtDeleting = ref(false);
const deletingDt = ref(null);
const deletingDtName = ref("");

// --- Download Type state ---
const dtDialogVisible = ref(false);
const editingDownloadType = ref(null);
const dtSaving = ref(false);
const dtForm = reactive({
  name: "",
  description: "",
  color: null,
  install_tool: "",
  install_args: "",
});

// Watch props.modelValue changes
watch(
  () => props.modelValue,
  (val) => {
    visible.value = val;
  }
);

watch(visible, (val) => {
  emit("update:modelValue", val);
});

// ===== Dynamic table max-height =====
// Compute available height for the table by measuring
// the tabs-content container and subtracting toolbar+form heights.
let resizeObserver = null;

function getTabsContent() {
  return document.querySelector('.config-manage-dialog .el-tabs--border-card > .el-tabs__content');
}

function updateTableHeights() {
  const tabsContent = getTabsContent();
  if (!tabsContent) return;

  const available = tabsContent.clientHeight;

  // Categories tab
  const catPane = tabsContent.querySelector('.el-tab-pane[name="categories"]');
  if (catPane) {
    const toolbar = catPane.querySelector('.tab-toolbar');
    let used = 0;
    if (toolbar) used += (toolbar as HTMLElement).offsetHeight || 0;
    catTableMaxHeight.value = Math.max(50, available - used - 12);
  }

  // Download Types tab (no inline form anymore, just toolbar)
  const dtPane = tabsContent.querySelector('.el-tab-pane[name="downloadTypes"]');
  if (dtPane) {
    const toolbar = dtPane.querySelector('.tab-toolbar');
    let used = 0;
    if (toolbar) used += (toolbar as HTMLElement).offsetHeight || 0;
    dtTableMaxHeight.value = Math.max(50, available - used - 12);
  }
}

// Set up ResizeObserver when dialog opens
watch(visible, (val) => {
  if (val) {
    nextTick(() => {
      const tabsContent = getTabsContent();
      if (tabsContent) {
        if (resizeObserver) resizeObserver.disconnect();
        resizeObserver = new ResizeObserver(() => { updateTableHeights(); });
        resizeObserver.observe(tabsContent);
        updateTableHeights();
      }
    });
  } else {
    if (resizeObserver) {
      resizeObserver.disconnect();
      resizeObserver = null;
    }
  }
});

// Recalculate when tab changes
watch(activeTab, () => nextTick(updateTableHeights));

// Recalculate after data loads
watchEffect(() => {
  if (categoryStore.categories.length + downloadTypeStore.types.length > 0) {
    nextTick(updateTableHeights);
  }
});

// ===== Category Methods =====

function categoryLabel(name) {
  const translated = themeStore.t(`category.${name}`);
  return translated !== `category.${name}` ? translated : name;
}

function resetCatForm() {
  catForm.name = "";
  catForm.description = "";
  catForm.color = null;
  editingCategory.value = null;
  catDialogVisible.value = false;
}

function openCatAddForm() {
  editingCategory.value = null;
  catForm.name = "";
  catForm.description = "";
  catForm.color = null;
  catDialogVisible.value = true;
}

function openCatEditForm(category) {
  editingCategory.value = category;
  catForm.name = category.name;
  catForm.description = category.description || "";
  catForm.color = category.color || null;
  catDialogVisible.value = true;
}

function cancelCatForm() {
  resetCatForm();
}

async function saveCategory() {
  if (!catForm.name.trim()) {
    toastStore.warning(themeStore.t("categoryManage.nameRequired"));
    return;
  }

  catSaving.value = true;
  const now = new Date().toISOString();

  try {
    if (editingCategory.value) {
      await categoryStore.updateCategory({
        id: editingCategory.value.id,
        name: catForm.name.trim(),
        description: catForm.description.trim() || null,
        color: catForm.color || null,
        created_at: editingCategory.value.created_at,
        updated_at: now,
      });
      toastStore.success(themeStore.t("categoryManage.updated"));
    } else {
      await categoryStore.addCategory({
        id: uuidv4(),
        name: catForm.name.trim(),
        description: catForm.description.trim() || null,
        color: catForm.color || null,
        created_at: now,
        updated_at: now,
      });
      toastStore.success(themeStore.t("categoryManage.added"));
    }
    resetCatForm();
  } catch (e) {
    toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
  } finally {
    catSaving.value = false;
  }
}

function handleCatDelete(category) {
  deletingCategory.value = category;
  deletingCategoryName.value = categoryLabel(category.name);
  catDeleteDialogVisible.value = true;
}

async function confirmCatDelete() {
  catDeleting.value = true;
  try {
    await categoryStore.deleteCategory(deletingCategory.value.id);
    toastStore.success(themeStore.t("categoryManage.deleted"));
    catDeleteDialogVisible.value = false;
    deletingCategory.value = null;
  } catch (e) {
    toastStore.error(themeStore.t("categoryManage.deleteFailed") + ": " + e);
  } finally {
    catDeleting.value = false;
  }
}

// ===== Download Type Methods =====

function resetDtForm() {
  dtForm.name = "";
  dtForm.description = "";
  dtForm.color = null;
  dtForm.install_tool = "";
  dtForm.install_args = "";
  editingDownloadType.value = null;
  dtDialogVisible.value = false;
}

function openDtAddForm() {
  dtForm.name = "";
  dtForm.description = "";
  dtForm.color = null;
  dtForm.install_tool = "";
  dtForm.install_args = "";
  editingDownloadType.value = null;
  dtDialogVisible.value = true;
}

function openDtEditForm(dt) {
  editingDownloadType.value = dt;
  dtForm.name = dt.name;
  dtForm.description = dt.description || "";
  dtForm.color = dt.color || null;
  dtForm.install_tool = dt.install_tool || "";
  dtForm.install_args = dt.install_args || "";
  dtDialogVisible.value = true;
}

function cancelDtForm() {
  resetDtForm();
}

async function saveDownloadType() {
  if (!dtForm.name.trim()) {
    toastStore.warning(themeStore.t("downloadType.typeName") + " " + themeStore.t("common.required"));
    return;
  }

  dtSaving.value = true;
  try {
    if (editingDownloadType.value) {
      await downloadTypeStore.updateType(dtForm.name.trim(), dtForm.description.trim() || null, dtForm.color || null, dtForm.install_tool.trim() || null, dtForm.install_args.trim() || null);
      toastStore.success(themeStore.t("downloadType.updateSuccess"));
    } else {
      await downloadTypeStore.addType(dtForm.name.trim(), dtForm.description.trim() || null, dtForm.color || null, dtForm.install_tool.trim() || null, dtForm.install_args.trim() || null);
      toastStore.success(themeStore.t("downloadType.addSuccess"));
    }
    resetDtForm();
  } catch (e) {
    toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
  } finally {
    dtSaving.value = false;
  }
}

function handleDtDelete(type) {
  deletingDt.value = type;
  deletingDtName.value = type.name;
  dtDeleteDialogVisible.value = true;
}

async function confirmDtDelete() {
  dtDeleting.value = true;
  try {
    await downloadTypeStore.deleteType(deletingDt.value.name);
    toastStore.success(themeStore.t("downloadType.deleteSuccess"));
    dtDeleteDialogVisible.value = false;
    deletingDt.value = null;
  } catch (e) {
    toastStore.error(themeStore.t("categoryManage.deleteFailed") + ": " + e);
  } finally {
    dtDeleting.value = false;
  }
}

// ===== Dialog lifecycle =====

function initDialog() {
  categoryStore.fetchCategories();
  downloadTypeStore.fetchTypes();
  resetCatForm();
  resetDtForm();
}

function handleClose() {
  resetCatForm();
  resetDtForm();
}
</script>

<style scoped>
.dialog-toolbar {
  margin-bottom: 12px;
}

.name-cell {
  display: flex;
  align-items: baseline;
  gap: 8px;
}

.item-name {
  font-weight: 500;
  color: var(--el-text-color-primary);
}

.item-key {
  font-size: 0.8rem;
  color: var(--el-text-color-disabled);
  font-family: monospace;
}

.text-secondary {
  color: var(--el-text-color-secondary);
  font-size: 0.85rem;
}

.color-dot {
  display: inline-block;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  flex-shrink: 0;
}

.name-cell {
  display: flex;
  align-items: center;
  gap: 6px;
}

.color-picker-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.color-preview-tag {
  font-size: 0.7rem;
  font-family: monospace;
  padding: 0 6px;
  line-height: 20px;
  border-radius: 4px;
}

.translation-hint {
  display: flex;
  align-items: center;
  gap: 4px;
  margin-top: -4px;
  font-size: 0.75rem;
  color: var(--el-text-color-secondary);
}

.tab-toolbar {
  display: flex;
  justify-content: flex-end;
  margin-bottom: 12px;
}

/* Internal scroll for dialog body */
</style>

<!-- Non-scoped: el-dialog content is teleported to body, scoped CSS won't apply -->
<style>
/* Main config dialog - fixed height with internal scrolling */
.config-manage-dialog {
  display: flex;
  flex-direction: column;
  max-height: 75vh;
  margin-top: 5vh !important;
}

.config-manage-dialog .el-dialog__body {
  flex: 1;
  overflow-y: hidden;
  padding: 16px 20px;
  min-height: 0;
}

.config-manage-dialog .el-tabs--border-card {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
}

.config-manage-dialog .el-tabs--border-card > .el-tabs__content {
  flex: 1;
  overflow-y: auto;
  min-height: 0;
  padding: 12px 16px;
}

.config-manage-dialog .el-tabs--border-card > .el-tabs__header {
  flex-shrink: 0;
}

.config-manage-dialog .el-tab-pane {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.config-manage-dialog .el-table {
  flex: 1;
  min-height: 0;
}

/* Delete confirmation dialog */
.delete-confirm-dialog .delete-confirm-content {
  text-align: center;
  padding: 8px 0;
}

.delete-confirm-dialog .delete-confirm-text {
  font-size: 14px;
  color: var(--el-text-color-primary);
  line-height: 1.6;
  margin: 0;
}

/* Category form dialog */
.category-form-dialog .el-dialog__body {
  max-height: 60vh;
  overflow-y: auto;
}

/* Download type form dialog */
.download-type-form-dialog .el-dialog__body {
  max-height: 60vh;
  overflow-y: auto;
}

/* Color picker row in forms */
.color-picker-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.color-preview-tag {
  font-size: 0.7rem;
  font-family: monospace;
  padding: 0 6px;
  line-height: 20px;
  border-radius: 4px;
}

.form-item-hint {
  font-size: 0.75rem;
  color: var(--el-text-color-secondary);
  margin-top: 4px;
}
</style>

<!-- Unscoped: el-dialog teleports to body, so scoped CSS won't work -->
<style>
.el-dialog.config-manage-dialog {
  height: 560px !important;
  width: 760px !important;
  margin-top: calc((100vh - 560px) / 2) !important;
  display: flex;
  flex-direction: column;
  overflow: hidden !important;
}

.config-manage-dialog .el-dialog__header {
  flex-shrink: 0;
}

.config-manage-dialog .el-dialog__body {
  flex: 1;
  min-height: 0;
  overflow: hidden;
  padding: 8px 20px;
  display: flex;
  flex-direction: column;
}

.config-manage-dialog .el-dialog__footer {
  flex-shrink: 0;
}

.config-manage-dialog .el-tabs--border-card {
  flex: 1;
  min-height: 0;
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.config-manage-dialog .el-tabs--border-card > .el-tabs__content {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 8px;
}

.config-manage-dialog .el-tabs--border-card > .el-tabs__header {
  flex-shrink: 0;
}

/* The el-tab-pane wrapper must also participate in the flex shrink chain.
   Without min-height:0 and overflow:hidden, it can grow unbounded and
   push the dialog past 90vh, triggering the overlay scrollbar. */
.config-manage-dialog .el-tab-pane {
  min-height: 0;
  overflow: hidden;
}

.form-item-hint {
  font-size: 0.7rem;
  color: var(--el-text-color-disabled);
  margin-top: 2px;
  line-height: 1.3;
}
</style>
