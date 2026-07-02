<template>
  <el-card shadow="never" class="download-item" :body-style="{ padding: '14px 16px' }">
    <div class="d-flex align-items-start">
      <div class="flex-grow-1" style="min-width: 0">
        <div class="d-flex justify-content-between align-items-center" style="margin-bottom: 6px">
          <span class="file-name">{{ task.file_name }}</span>
          <el-button
            size="small"
            type="info"
            plain
            circle
            @click="$emit('remove', task.id)"
            :icon="Close"
            :title="themeStore.t('downloadItem.remove')"
            class="remove-btn"
          />
        </div>
        <el-progress
          v-if="task.file_size > 0"
          :percentage="progressPercent"
          :stroke-width="5"
          :status="progressStatus"
          :color="progressColor"
          :show-text="false"
          style="margin: 8px 0"
        />
        <div v-else class="indeterminate-progress" style="margin: 8px 0">
          <div class="indeterminate-bar"></div>
        </div>
        <div class="d-flex justify-content-between align-items-center">
          <div class="d-flex align-items-center gap-2">
            <el-tag :type="statusTagType" size="small">
              {{ statusText }}
            </el-tag>
            <span class="text-secondary small font-mono">
              <template v-if="task.file_size && task.file_size > 0">
                {{ formatSize(task.downloaded_size) }} / {{ formatSize(task.file_size) }}
              </template>
              <template v-else>
                {{ formatSize(task.downloaded_size) }} / {{ themeStore.t('downloadItem.unknownSize') }}
              </template>
            </span>
          </div>
          <span v-if="task.speed !== undefined && task.speed !== null && task.status === 'downloading'" class="text-secondary small font-mono">
            {{ formatSpeed(task.speed) }}
          </span>
        </div>
        <div v-if="task.status === 'failed' && errorMessage" class="error-msg" :title="errorMessage">
          <el-icon size="12" style="flex-shrink: 0"><WarningFilled /></el-icon>
          <span class="error-text">{{ errorMessage }}</span>
        </div>
      </div>
      <div class="action-buttons">
        <el-button
          v-if="task.status === 'downloading'"
          size="small"
          @click="$emit('pause', task.id)"
          :icon="VideoPause"
          circle
          :title="themeStore.t('downloadItem.pause')"
        />
        <el-button
          v-if="task.status === 'paused'"
          size="small"
          type="success"
          @click="$emit('resume', task.id)"
          :icon="VideoPlay"
          circle
          :title="themeStore.t('downloadItem.resume')"
        />
        <el-button
          v-if="task.status === 'completed'"
          size="small"
          type="primary"
          @click="$emit('install', task.id)"
          :icon="Top"
          circle
          :title="themeStore.t('downloadItem.install')"
        />
        <el-button
          v-if="task.status === 'completed'"
          size="small"
          plain
          @click="$emit('open', task.id)"
          :icon="FolderOpened"
          circle
          :title="themeStore.t('downloadItem.openFile')"
        />
        <el-button
          v-if="task.status === 'failed'"
          size="small"
          type="warning"
          @click="$emit('retry', task.id)"
          :icon="Refresh"
          circle
          :title="themeStore.t('downloadItem.retry')"
        />
        <el-button
          v-if="task.status !== 'downloading' && task.status !== 'paused'"
          size="small"
          type="danger"
          plain
          @click="$emit('cancel', task.id)"
          :icon="Delete"
          circle
          :title="themeStore.t('downloadItem.cancel')"
        />
      </div>
    </div>
  </el-card>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { formatSize, formatSpeed } from "../utils/format";
import { useThemeStore } from "../stores/theme";
import { getErrorTypeMessage, type DownloadErrorType } from "../stores/download";
import {
  VideoPause,
  VideoPlay,
  FolderOpened,
  Refresh,
  Close,
  Delete,
  WarningFilled,
  Top,
} from "@element-plus/icons-vue";

const props = defineProps({
  task: { type: Object, required: true },
});

const themeStore = useThemeStore();

defineEmits(["pause", "resume", "cancel", "open", "retry", "install", "remove"]);

const progressPercent = computed(() => {
  if (!props.task.file_size || props.task.file_size === 0) return 0;
  return Math.min(100, Math.round((props.task.downloaded_size / props.task.file_size) * 100));
});

const statusTagType = computed(() => {
  const map = {
    downloading: "primary",
    paused: "warning",
    completed: "success",
    failed: "danger",
    cancelled: "info",
    pending: "info",
  };
  return map[props.task.status as string] || "info";
});

const statusText = computed(() => {
  const key = `downloadItem.${props.task.status}`;
  const translated = themeStore.t(key);
  return translated !== key ? translated : props.task.status;
});

const progressStatus = computed(() => {
  if (props.task.status === 'completed') return 'success';
  if (props.task.status === 'failed') return 'exception';
  return '';
});

const progressColor = computed(() => {
  const map = {
    downloading: "var(--app-accent)",
    paused: "var(--el-color-warning)",
    completed: "var(--el-color-success)",
    failed: "var(--el-color-danger)",
  };
  return map[props.task.status as string] || "var(--app-accent)";
});

const errorMessage = computed(() => {
  if (props.task.status !== "failed") return "";
  const errorType = props.task.error_type as DownloadErrorType | undefined;
  if (errorType) {
    return themeStore.t(`download.errorTypes.${errorType}`) || getErrorTypeMessage(errorType);
  }
  return props.task.error_msg || "";
});
</script>

<style scoped>
.download-item {
  margin-bottom: var(--app-space-sm);
  --el-card-border-color: var(--app-border);
}

.file-name {
  font-weight: 600;
  font-size: 0.875rem;
  color: var(--app-text-primary);
  letter-spacing: -0.01em;
}

.action-buttons {
  display: flex;
  gap: 4px;
  margin-left: var(--app-space-md);
  flex-shrink: 0;
  margin-top: 2px;
}

.remove-btn {
  opacity: 0.5;
  transition: opacity 0.2s;
}

.remove-btn:hover {
  opacity: 1;
}

.error-msg {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: var(--app-space-sm);
  padding: 6px 10px;
  border-radius: var(--app-radius-sm);
  background: var(--app-warning-muted);
  line-height: 1.4;
  max-width: 100%;
}

.error-text {
  font-size: 0.75rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--el-color-warning);
}

.indeterminate-progress {
  width: 100%;
  height: 5px;
  background-color: var(--el-fill-color-light);
  border-radius: var(--app-radius-pill);
  overflow: hidden;
  position: relative;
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
</style>
