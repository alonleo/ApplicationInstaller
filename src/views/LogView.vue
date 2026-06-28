<template>
  <div class="log-view">
    <div class="page-header">
      <div class="header-actions">
        <el-button @click="fetchLogs">
          <el-icon><Refresh /></el-icon>
          {{ themeStore.t('log.refresh') }}
        </el-button>
        <el-button type="danger" @click="handleClear">
          <el-icon><Delete /></el-icon>
          {{ themeStore.t('log.clear') }}
        </el-button>
      </div>
    </div>

    <!-- Clear confirmation dialog -->
    <el-dialog
      v-model="clearConfirmVisible"
      :title="themeStore.t('log.clear')"
      width="360px"
      :close-on-click-modal="false"
    >
      <div class="clear-confirm-body">
        <el-icon :size="40" color="var(--el-color-warning)"><WarningFilled /></el-icon>
        <p>{{ themeStore.t('log.clearConfirm') }}</p>
      </div>
      <template #footer>
        <el-button @click="clearConfirmVisible = false">{{ themeStore.t('common.cancel') }}</el-button>
        <el-button type="danger" :loading="clearing" @click="handleClearConfirm">
          {{ themeStore.t('common.confirm') }}
        </el-button>
      </template>
    </el-dialog>

    <!-- Loading -->
    <div v-if="loading" class="empty-state">
      <el-icon class="is-loading" :size="32" color="var(--el-color-primary)">
        <Loading />
      </el-icon>
    </div>

    <!-- Empty state -->
    <div v-else-if="logs.length === 0" class="empty-state">
      <el-icon :size="48" color="var(--el-text-color-secondary)"><Notebook /></el-icon>
      <p class="empty-text">{{ themeStore.t('log.empty') }}</p>
    </div>

    <!-- Log list -->
    <div v-else class="log-list">
      <div
        v-for="log in logs"
        :key="log.id"
        class="log-entry"
      >
        <div class="log-entry-inner">
          <el-tag :type="levelTagType(log.level)" size="small" effect="dark" disable-transitions>
            {{ log.level }}
          </el-tag>
          <div class="log-content">
            <span class="log-message">{{ log.message }}</span>
            <div class="log-meta">
              <span v-if="log.module" class="log-module">
                <el-icon size="12"><Box /></el-icon>
                {{ log.module }}
              </span>
              <span class="log-time">
                <el-icon size="12"><Clock /></el-icon>
                {{ log.created_at }}
              </span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted } from "vue";
import { WarningFilled } from "@element-plus/icons-vue";
import { invoke } from "@tauri-apps/api/core";
import { useToastStore } from "../stores/toast";
import { useThemeStore } from "../stores/theme";

const toastStore = useToastStore();
const themeStore = useThemeStore();
const loading = ref(true);
const logs = ref([]);
const clearConfirmVisible = ref(false);
const clearing = ref(false);

onMounted(() => {
  fetchLogs();
});

async function fetchLogs() {
  loading.value = true;
  try {
    logs.value = await invoke("get_logs", { limit: 200 });
  } catch (e) {
    console.error("Failed to fetch logs:", e, typeof e, e instanceof TypeError ? e?.stack : "");
  } finally {
    loading.value = false;
  }
}

function handleClear() {
  clearConfirmVisible.value = true;
}

async function handleClearConfirm() {
  clearing.value = true;
  try {
    await invoke("clear_logs", {});
    logs.value = [];
    toastStore.success(themeStore.t("log.cleared"));
  } catch (e) {
    console.error("clear_logs error:", e, typeof e, e instanceof TypeError ? e?.stack : "");
    const errMsg = typeof e === "string" ? e : e?.message || String(e);
    toastStore.error(themeStore.t("log.clearFailed") + ": " + errMsg);
  } finally {
    clearing.value = false;
    clearConfirmVisible.value = false;
  }
}

function levelTagType(level) {
  const map = {
    INFO: "info",
    WARN: "warning",
    ERROR: "danger",
    DEBUG: "",
  };
  return map[level] || "";
}
</script>

<style scoped>
.page-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
}

.header-actions {
  display: flex;
  gap: 8px;
}

.empty-state {
  text-align: center;
  padding: 60px 0;
}

.empty-text {
  margin-top: 12px;
  color: var(--el-text-color-secondary);
}

.log-list {
  display: flex;
  flex-direction: column;
}

.log-entry {
  padding: 8px 12px;
  border-bottom: 1px solid var(--el-border-color-light);
}

.log-entry:hover {
  background-color: var(--el-fill-color-lighter);
}

.log-entry-inner {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}

.log-content {
  flex-grow: 1;
  min-width: 0;
}

.log-message {
  font-family: "Consolas", "Monaco", monospace;
  font-size: 0.85rem;
  color: var(--el-text-color-primary);
  word-break: break-all;
}

.log-meta {
  display: flex;
  gap: 16px;
  margin-top: 4px;
  font-size: 0.8rem;
  color: var(--el-text-color-secondary);
}

.log-module,
.log-time {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.clear-confirm-body {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  padding: 8px 0;
  text-align: center;
}

.clear-confirm-body p {
  margin: 0;
  font-size: 0.95rem;
  color: var(--el-text-color-primary);
  line-height: 1.5;
}
</style>
