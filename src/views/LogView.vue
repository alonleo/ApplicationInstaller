<template>
  <div class="log-view page-view">
    <PageHeader>
      <template #actions>
        <el-button plain @click="fetchLogs">
          <el-icon><Refresh /></el-icon>
          {{ themeStore.t('log.refresh') }}
        </el-button>
        <el-button type="danger" plain @click="handleClear">
          <el-icon><Delete /></el-icon>
          {{ themeStore.t('log.clear') }}
        </el-button>
      </template>
    </PageHeader>

    <el-dialog
      v-model="clearConfirmVisible"
      :title="themeStore.t('log.clear')"
      width="380px"
      :close-on-click-modal="false"
      class="app-dialog"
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

    <EmptyState v-if="loading" compact>
      <template #icon>
        <el-icon class="is-loading" :size="32" color="var(--app-accent)">
          <Loading />
        </el-icon>
      </template>
    </EmptyState>

    <EmptyState
      v-else-if="logs.length === 0"
      :icon="Notebook"
      :title="themeStore.t('log.empty')"
    />

    <div v-else class="log-list">
      <div
        v-for="log in logs"
        :key="log.id"
        class="log-entry surface-card"
      >
        <div class="log-entry-inner">
          <el-tag :type="levelTagType(log.level)" size="small" disable-transitions>
            {{ log.level }}
          </el-tag>
          <div class="log-content">
            <span class="log-message font-mono">{{ log.message }}</span>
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

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { WarningFilled, Notebook, Loading } from "@element-plus/icons-vue";
import { invoke } from "@tauri-apps/api/core";
import { useToastStore } from "../stores/toast";
import { useThemeStore } from "../stores/theme";
import PageHeader from "../components/PageHeader.vue";
import EmptyState from "../components/EmptyState.vue";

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
    const errMsg = typeof e === "string" ? e : (e as Error)?.message || String(e);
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
.log-list {
  display: flex;
  flex-direction: column;
  gap: var(--app-space-sm);
}

.log-entry {
  padding: var(--app-space-md) var(--app-space-lg);
  transition: box-shadow 0.2s ease, transform 0.2s ease;
}

.log-entry:hover {
  box-shadow: var(--app-shadow-md);
  transform: translateY(-1px);
}

.log-entry-inner {
  display: flex;
  align-items: flex-start;
  gap: var(--app-space-md);
}

.log-content {
  flex-grow: 1;
  min-width: 0;
}

.log-message {
  font-size: 0.8125rem;
  color: var(--app-text-primary);
  word-break: break-all;
  line-height: 1.45;
}

.log-meta {
  display: flex;
  gap: var(--app-space-lg);
  margin-top: 6px;
  font-size: 0.75rem;
  color: var(--app-text-secondary);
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
  gap: var(--app-space-md);
  padding: var(--app-space-sm) 0;
  text-align: center;
}

.clear-confirm-body p {
  margin: 0;
  font-size: 0.9375rem;
  color: var(--app-text-primary);
  line-height: 1.5;
}
</style>
