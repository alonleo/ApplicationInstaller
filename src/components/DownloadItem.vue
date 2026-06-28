<template>
  <el-card shadow="never" class="download-item" :body-style="{ padding: '10px 16px' }">
    <div class="d-flex align-items-start">
      <div class="flex-grow-1" style="min-width: 0">
        <div class="d-flex justify-content-between align-items-center" style="margin-bottom: 4px">
          <span class="file-name">{{ task.file_name }}</span>
          <el-tag :type="statusTagType" size="small" effect="dark">
            {{ statusText }}
          </el-tag>
        </div>
        <el-progress
          v-if="task.file_size > 0"
          :percentage="progressPercent"
          :stroke-width="6"
          :status="progressStatus"
          :color="progressColor"
          :show-text="false"
          style="margin: 6px 0"
        />
        <div v-else class="indeterminate-progress" style="margin: 6px 0">
          <div class="indeterminate-bar"></div>
        </div>
        <div class="d-flex justify-content-between">
          <span class="text-secondary small">
            <template v-if="task.file_size && task.file_size > 0">
              {{ formatSize(task.downloaded_size) }} / {{ formatSize(task.file_size) }}
            </template>
            <template v-else>
              {{ formatSize(task.downloaded_size) }} / {{ themeStore.t('downloadItem.unknownSize') }}
            </template>
          </span>
          <span v-if="task.speed !== undefined && task.speed !== null" class="text-secondary small">
            {{ formatSpeed(task.speed) }}
          </span>
        </div>
        <!-- Error message for failed downloads -->
        <div v-if="task.status === 'failed' && task.error_msg" class="error-msg" :title="task.error_msg">
          <el-icon size="12" style="flex-shrink: 0"><WarningFilled /></el-icon>
          <span class="error-text">{{ task.error_msg }}</span>
        </div>
      </div>
      <div class="action-buttons" style="margin-top: 2px">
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
          type="info"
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
          size="small"
          type="danger"
          @click="$emit('cancel', task.id)"
          :icon="Close"
          circle
          :title="themeStore.t('downloadItem.cancel')"
        />
      </div>
    </div>
  </el-card>
</template>

<script setup>
import { computed } from "vue";
import { formatSize, formatSpeed } from "../utils/format";
import { useThemeStore } from "../stores/theme";
import {
  VideoPause,
  VideoPlay,
  FolderOpened,
  Refresh,
  Close,
  WarningFilled,
  Top,
} from "@element-plus/icons-vue";

const props = defineProps({
  task: { type: Object, required: true },
});

const themeStore = useThemeStore();

defineEmits(["pause", "resume", "cancel", "open", "retry", "install"]);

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
  return map[props.task.status] || "info";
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
    downloading: "var(--el-color-primary)",
    paused: "var(--el-color-warning)",
    completed: "var(--el-color-success)",
    failed: "var(--el-color-danger)",
  };
  return map[props.task.status] || "var(--el-color-info)";
});
</script>

<style scoped>
.download-item {
  margin-bottom: 6px;
  --el-card-border-color: var(--el-border-color-light);
  --el-card-bg-color: var(--el-bg-color-overlay);
}

.d-flex {
  display: flex;
}

.align-items-center {
  align-items: center;
}

.justify-content-between {
  justify-content: space-between;
}

.flex-grow-1 {
  flex-grow: 1;
}

.file-name {
  font-weight: 500;
  font-size: 0.9rem;
  color: var(--el-text-color-primary);
}

.text-secondary {
  color: var(--el-text-color-secondary);
}

.small {
  font-size: 0.8rem;
}

.action-buttons {
  display: flex;
  gap: 4px;
  margin-left: 12px;
  flex-shrink: 0;
}

.error-msg {
  display: flex;
  align-items: center;
  gap: 4px;
  margin-top: 2px;
  line-height: 1.4;
  max-width: 100%;
}

.error-text {
  font-size: 0.75rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--el-color-danger);
}

.indeterminate-progress {
  width: 100%;
  height: 6px;
  background-color: var(--el-fill-color-light);
  border-radius: 3px;
  overflow: hidden;
  position: relative;
}

.indeterminate-bar {
  width: 40%;
  height: 100%;
  background: linear-gradient(
    90deg,
    var(--el-color-primary-light-3) 0%,
    var(--el-color-primary) 50%,
    var(--el-color-primary-light-3) 100%
  );
  border-radius: 3px;
  animation: indeterminate 1.5s ease-in-out infinite;
}

@keyframes indeterminate {
  0% {
    transform: translateX(-100%);
  }
  100% {
    transform: translateX(350%);
  }
}
</style>
