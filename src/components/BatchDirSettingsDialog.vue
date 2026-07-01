<template>
  <el-dialog
    v-model="visible"
    :title="themeStore.t('home.batchDirTitle')"
    width="600px"
    :close-on-click-modal="false"
    top="10vh"
    class="app-dialog"
    @close="handleClose"
  >
    <div class="batch-info">
      <el-icon><InfoFilled /></el-icon>
      <span>{{ themeStore.t('home.batchDirHint', { count: appCount }) }}</span>
    </div>

    <el-form :model="form" label-position="top" size="small">
      <el-form-item :label="themeStore.t('dataManage.formDownloadDir')">
        <div class="dir-field-row">
          <el-checkbox v-model="form.setDownloadDir" size="small">
            {{ themeStore.t('home.batchSetDir') }}
          </el-checkbox>
          <el-input
            v-model="form.download_dir"
            :disabled="!form.setDownloadDir"
            size="small"
            :placeholder="themeStore.t('dataManage.formDownloadDir')"
          >
            <template #append>
              <el-button :disabled="!form.setDownloadDir" @click="selectDir('download_dir')" size="small">
                <el-icon><FolderOpened /></el-icon>
              </el-button>
            </template>
          </el-input>
        </div>
      </el-form-item>
      <el-form-item :label="themeStore.t('dataManage.formInstallDir')">
        <div class="dir-field-row">
          <el-checkbox v-model="form.setInstallDir" size="small">
            {{ themeStore.t('home.batchSetDir') }}
          </el-checkbox>
          <el-input
            v-model="form.install_dir"
            :disabled="!form.setInstallDir"
            size="small"
            :placeholder="themeStore.t('dataManage.formInstallDir')"
          >
            <template #append>
              <el-button :disabled="!form.setInstallDir" @click="selectDir('install_dir')" size="small">
                <el-icon><FolderOpened /></el-icon>
              </el-button>
            </template>
          </el-input>
        </div>
      </el-form-item>
    </el-form>

    <template #footer>
      <el-button @click="visible = false">{{ themeStore.t('common.cancel') }}</el-button>
      <el-button type="primary" :loading="saving" @click="handleSave">
        {{ themeStore.t('common.confirm') }}
      </el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, reactive, watch } from "vue";
import { useAppStore } from "../stores/app";
import { useToastStore } from "../stores/toast";
import { useThemeStore } from "../stores/theme";

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  appIds: { type: Array, default: () => [] },
});

const emit = defineEmits(["update:modelValue", "saved"]);

const appStore = useAppStore();
const toastStore = useToastStore();
const themeStore = useThemeStore();

const visible = ref(false);
const saving = ref(false);
const appCount = ref(0);

const form = reactive({
  setDownloadDir: false,
  setInstallDir: false,
  download_dir: "",
  install_dir: "",
});

watch(
  () => props.modelValue,
  (val) => {
    visible.value = val;
    if (val) {
      appCount.value = props.appIds.length;
      // Reset form
      form.setDownloadDir = false;
      form.setInstallDir = false;
      form.download_dir = "";
      form.install_dir = "";
    }
  }
);

watch(visible, (val) => {
  emit("update:modelValue", val);
});

function handleClose() {
  emit("update:modelValue", false);
}

async function selectDir(field) {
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
        form[field] = path;
      }
    } catch (e) {
      toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
    }
  }
}

async function handleSave() {
  if (!form.setDownloadDir && !form.setInstallDir) {
    toastStore.warning(themeStore.t("home.batchDirNoChange"));
    return;
  }

  saving.value = true;
  let updated = 0;

  try {
    for (const appId of props.appIds) {
      const app = appStore.apps.find((a) => a.id === appId);
      if (!app) continue;

      const appData = { ...app };
      if (form.setDownloadDir) {
        appData.download_dir = form.download_dir || null;
      }
      if (form.setInstallDir) {
        appData.install_dir = form.install_dir || null;
      }
      appData.file_size = app.file_size || null;

      await appStore.updateApp(appData);
      updated++;
    }

    toastStore.success(themeStore.t("home.batchDirSuccess", { count: updated }));
    emit("saved");
    visible.value = false;
  } catch (e) {
    toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
  } finally {
    saving.value = false;
  }
}
</script>

<style scoped>
.batch-info {
  display: flex;
  align-items: center;
  gap: var(--app-space-sm);
  padding: var(--app-space-md) var(--app-space-lg);
  background-color: var(--app-accent-muted);
  border-radius: var(--app-radius-md);
  margin-bottom: var(--app-space-lg);
  font-size: 0.875rem;
  color: var(--app-text-secondary);
}

.dir-field-row {
  display: flex;
  flex-direction: column;
  gap: 6px;
  width: 100%;
}
</style>
