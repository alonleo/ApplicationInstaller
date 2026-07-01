<template>
  <el-dialog
    v-model="visible"
    :title="isEditing ? themeStore.t('languageEdit.editTitle') : themeStore.t('languageEdit.createTitle')"
    width="800px"
    :close-on-click-modal="false"
    top="5vh"
    class="app-dialog"
    @open="initForm"
    @close="handleClose"
  >
    <el-form :model="form" label-position="top" size="small">
      <!-- Language Name -->
      <el-card shadow="never" class="edit-card">
        <el-form-item :label="themeStore.t('languageEdit.langName')" required>
          <el-input
            v-model="form.langName"
            :placeholder="themeStore.t('languageEdit.langNamePlaceholder')"
            maxlength="50"
            show-word-limit
          />
        </el-form-item>
        <div v-if="!isEditing && form.langName" class="code-preview">
          <span class="code-label">{{ themeStore.t('languageEdit.langCode') }}:</span>
          <code>{{ generateCode(form.langName) }}</code>
        </div>
      </el-card>

      <!-- Translation sections -->
      <div class="translations-area">
        <div class="section-hint">
          <el-icon size="14"><InfoFilled /></el-icon>
          <span>{{ themeStore.t('languageEdit.editHint') }}</span>
        </div>
        <el-collapse v-model="openSections" class="lang-collapse">
          <el-collapse-item
            v-for="section in sectionKeys"
            :key="section.key"
            :name="section.key"
          >
            <template #title>
              <span class="section-title">{{ section.label }}</span>
              <span class="section-count">({{ section.keys.length }})</span>
            </template>
            <div class="section-content">
              <div
                v-for="subKey in section.keys"
                :key="subKey"
                class="translation-row"
              >
                <div class="translation-key">
                  <span class="key-name">{{ subKey }}</span>
                </div>
                <div class="translation-value">
                  <el-input
                    v-model="form.data[section.key][subKey]"
                    :placeholder="subKey"
                    size="small"
                    clearable
                  />
                </div>
              </div>
            </div>
          </el-collapse-item>
        </el-collapse>
      </div>
    </el-form>

    <template #footer>
      <div class="dialog-footer">
        <el-button
          v-if="isEditing"
          type="danger"
          :loading="deleting"
          @click="handleDelete"
        >
          {{ themeStore.t('common.delete') }}
        </el-button>
        <el-button @click="visible = false">
          {{ themeStore.t('common.cancel') }}
        </el-button>
        <el-button type="primary" :loading="saving" @click="handleSave">
          {{ themeStore.t('common.save') }}
        </el-button>
      </div>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, reactive, computed, watch } from "vue";
import { ElMessageBox } from "element-plus";
import { invoke } from "@tauri-apps/api/core";
import { useThemeStore } from "../stores/theme";
import { useToastStore } from "../stores/toast";

const themeStore = useThemeStore();
const toastStore = useToastStore();

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  langCode: { type: String, default: null },
});

const emit = defineEmits(["update:modelValue", "saved"]);

const visible = ref(false);
const saving = ref(false);
const deleting = ref(false);
const openSections = ref([]);

const form = reactive({
  langName: "",
  data: {},
});

const isEditing = computed(() => !!props.langCode);

// Section labels for display
function sectionLabel(key) {
  const map = {
    common: "Common",
    sidebar: "Sidebar",
    titleBar: "Title Bar",
    category: "Category",
    categoryManage: "Category Management",
    configManage: "Configuration Management",
    platform: "Platform",
    home: "Home",
    download: "Download",
    dataManage: "Data Management",
    log: "Log",
    settings: "Settings",
    install: "Install",
    appCard: "App Card",
    iconUploader: "Icon Uploader",
    downloadItem: "Download Item",
    downloadType: "Download Type",
    languageEdit: "Language Edit",
  };
  return map[key] || key;
}

// Get all section keys from the template
const sectionKeys = computed(() => {
  const keys = [];
  for (const sectionKey of Object.keys(form.data)) {
    const sectionData = form.data[sectionKey];
    if (typeof sectionData === "object" && sectionData !== null) {
      const subKeys = Object.keys(sectionData).filter(
        (k) => typeof sectionData[k] === "string"
      );
      if (subKeys.length > 0) {
        keys.push({
          key: sectionKey,
          label: sectionLabel(sectionKey),
          keys: subKeys,
        });
      }
    }
  }
  return keys;
});

// Generate a language code from a name
function generateCode(name) {
  return name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "")
    .substring(0, 20) || "custom";
}

function initForm() {
  const template = themeStore.getDefaultTemplate();
  form.data = JSON.parse(JSON.stringify(template));

  if (props.langCode) {
    // Editing existing custom language from database
    const langData = themeStore.getLanguageData(props.langCode);
    const langName = themeStore.customLanguageNames.value[props.langCode] || props.langCode;

    if (langData && typeof langData === "object") {
      // Deep merge: use existing data, fill missing keys from template
      form.data = deepMerge(JSON.parse(JSON.stringify(template)), JSON.parse(JSON.stringify(langData)));
    }
    form.langName = langName;
  } else {
    form.langName = "";
  }

  // Open first section by default
  if (sectionKeys.value.length > 0) {
    openSections.value = [sectionKeys.value[0].key];
  }
}

function deepMerge(target, source) {
  const result = { ...target };
  for (const key of Object.keys(source)) {
    if (
      source[key] &&
      typeof source[key] === "object" &&
      !Array.isArray(source[key]) &&
      target[key] &&
      typeof target[key] === "object" &&
      !Array.isArray(target[key])
    ) {
      result[key] = deepMerge(target[key], source[key]);
    } else if (source[key] !== undefined && source[key] !== null) {
      result[key] = source[key];
    }
  }
  return result;
}

function handleClose() {
  emit("update:modelValue", false);
}

async function handleSave() {
  if (!form.langName.trim()) {
    toastStore.warning(themeStore.t("languageEdit.nameRequired"));
    return;
  }

  saving.value = true;
  try {
    const code = props.langCode || generateCode(form.langName);
    const name = form.langName.trim();
    const data = JSON.stringify(form.data);

    await invoke("save_custom_language", { code, name, data });
    await themeStore.reloadCustomLanguages();
    toastStore.success(themeStore.t("languageEdit.saveSuccess"));
    emit("saved");
    visible.value = false;
  } catch (e) {
    toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
  } finally {
    saving.value = false;
  }
}

async function handleDelete() {
  if (!props.langCode) return;

  try {
    await ElMessageBox.confirm(
      themeStore.t("languageEdit.deleteConfirm", { name: form.langName }),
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

  deleting.value = true;
  try {
    await invoke("delete_custom_language", { code: props.langCode });
    await themeStore.reloadCustomLanguages();
    toastStore.success(themeStore.t("languageEdit.deleteSuccess"));
    emit("saved");
    visible.value = false;
  } catch (e) {
    toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
  } finally {
    deleting.value = false;
  }
}

watch(
  () => props.modelValue,
  (val) => {
    visible.value = val;
  }
);

watch(visible, (val) => {
  emit("update:modelValue", val);
});
</script>

<style scoped>
.edit-card {
  margin-bottom: 16px;
}

.code-preview {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: -8px;
  margin-bottom: 8px;
  font-size: 0.8rem;
}

.code-label {
  color: var(--el-text-color-secondary);
}

.code-preview code {
  padding: 2px 8px;
  background: var(--el-fill-color-light);
  border-radius: 4px;
  font-size: 0.85rem;
  color: var(--el-color-primary);
}

.translations-area {
  max-height: 55vh;
  overflow-y: auto;
}

.section-hint {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-bottom: 12px;
  font-size: 0.8rem;
  color: var(--el-text-color-secondary);
}

.lang-collapse {
  border-top: 1px solid var(--el-border-color-light);
}

.section-title {
  font-weight: 600;
  font-size: 0.9rem;
}

.section-count {
  margin-left: 8px;
  font-size: 0.75rem;
  color: var(--el-text-color-secondary);
  font-weight: 400;
}

.section-content {
  padding: 4px 0;
}

.translation-row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 6px 0;
  border-bottom: 1px solid var(--el-border-color-light);
}

.translation-row:last-child {
  border-bottom: none;
}

.translation-key {
  width: 160px;
  flex-shrink: 0;
}

.key-name {
  font-size: 0.8rem;
  font-family: monospace;
  color: var(--el-text-color-secondary);
  word-break: break-all;
}

.translation-value {
  flex: 1;
}

.dialog-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
}
</style>
