<template>
  <el-dialog
    v-model="visible"
    :title="themeStore.t('languageEdit.manageTitle')"
    width="700px"
    :close-on-click-modal="false"
    top="5vh"
    class="app-dialog"
    @close="handleClose"
  >
    <!-- Toolbar -->
    <div class="manage-toolbar">
      <el-button type="primary" size="small" @click="openAddDialog">
        <el-icon><Plus /></el-icon>
        {{ themeStore.t('languageEdit.manageAdd') }}
      </el-button>
      <el-button size="small" @click="loadLanguages">
        <el-icon><Refresh /></el-icon>
        {{ themeStore.t('common.refresh') }}
      </el-button>
    </div>

    <!-- Language Table -->
    <el-table
      :data="languages"
      stripe
      style="width: 100%"
      v-loading="loading"
      empty-text=""
      size="small"
      max-height="50vh"
    >
      <el-table-column type="index" :label="'#'" width="50" />
      <el-table-column prop="code" :label="themeStore.t('languageEdit.codeColumn')" min-width="120" />
      <el-table-column :label="themeStore.t('languageEdit.nameColumn')" min-width="150">
        <template #default="{ row }">
          {{ getDisplayName(row) }}
        </template>
      </el-table-column>
      <el-table-column :label="themeStore.t('dataManage.actionsColumn')" width="160" fixed="right">
        <template #default="{ row }">
          <el-button size="small" type="primary" link @click="openEditDialog(row)">
            <el-icon><Edit /></el-icon>
            {{ themeStore.t('languageEdit.manageEdit') }}
          </el-button>
          <el-button size="small" type="danger" link @click="handleDelete(row)">
            <el-icon><Delete /></el-icon>
            {{ themeStore.t('languageEdit.manageDelete') }}
          </el-button>
        </template>
      </el-table-column>
    </el-table>

    <!-- Empty State -->
    <div v-if="!loading && languages.length === 0" class="empty-state">
      <el-empty :description="themeStore.t('home.empty')" />
    </div>

    <!-- Language Edit Dialog (for add/edit) -->
    <LanguageEditDialog
      v-model="showEditDialog"
      :lang-code="editingLangCode"
      @saved="onDialogSaved"
    />
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, onMounted, watch } from "vue";
import { ElMessageBox } from "element-plus";
import { invoke } from "@tauri-apps/api/core";
import { useThemeStore } from "../stores/theme";
import { useToastStore } from "../stores/toast";
import LanguageEditDialog from "./LanguageEditDialog.vue";

const themeStore = useThemeStore();
const toastStore = useToastStore();

const props = defineProps({
  modelValue: { type: Boolean, default: false },
});

const emit = defineEmits(["update:modelValue", "saved"]);

const visible = ref(false);
const loading = ref(false);
const languages = ref([]);
const showEditDialog = ref(false);
const editingLangCode = ref(null);

// Map language codes to their translated display names
const langDisplayKeyMap = {
  "zh-CN": "settings.langZh",
  "en-US": "settings.langEn",
  "ja-JP": "settings.langJa",
};

function getDisplayName(row) {
  if (langDisplayKeyMap[row.code]) {
    return themeStore.t(langDisplayKeyMap[row.code]);
  }
  return row.name;
}

async function loadLanguages() {
  // Skip in browser mode — no Tauri IPC available
  if (typeof window === "undefined" || !window.__TAURI_INTERNALS__) {
    languages.value = [];
    loading.value = false;
    return;
  }
  loading.value = true;
  try {
    const data = await invoke("get_custom_languages");
    languages.value = (data as any[]) || [];
  } catch (e) {
    toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
    languages.value = [];
  } finally {
    loading.value = false;
  }
}

function openAddDialog() {
  editingLangCode.value = null;
  showEditDialog.value = true;
}

function openEditDialog(lang) {
  editingLangCode.value = lang.code;
  showEditDialog.value = true;
}

async function handleDelete(lang) {
  try {
    await ElMessageBox.confirm(
      themeStore.t("languageEdit.deleteLangConfirm", { name: lang.name }),
      themeStore.t("common.delete"),
      {
        confirmButtonText: themeStore.t("common.confirm"),
        cancelButtonText: themeStore.t("common.cancel"),
        type: "warning",
        confirmButtonClass: "el-button--danger",
      }
    );
  } catch {
    return;
  }

  try {
    await invoke("delete_custom_language", { code: lang.code });
    await themeStore.reloadCustomLanguages();
    toastStore.success(themeStore.t("languageEdit.deleteSuccess"));
    await loadLanguages();
    emit("saved");
  } catch (e) {
    toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
  }
}

function onDialogSaved() {
  themeStore.reloadCustomLanguages();
  loadLanguages();
  emit("saved");
}

function handleClose() {
  emit("update:modelValue", false);
  emit("saved");
}

onMounted(() => {
  loadLanguages();
});

// Sync visibility
watch(
  () => props.modelValue,
  (val) => {
    visible.value = val;
    if (val) {
      loadLanguages();
    }
  }
);

watch(visible, (val) => {
  emit("update:modelValue", val);
});
</script>

<style scoped>
.manage-toolbar {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 12px;
}

.empty-state {
  padding: 20px 0;
}
</style>
