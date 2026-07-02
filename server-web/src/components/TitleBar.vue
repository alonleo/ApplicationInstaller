<template>
  <div class="title-bar">
    <div class="title-bar-center">
      <el-icon size="18" color="var(--app-accent)"><Monitor /></el-icon>
      <span class="app-title-short">SV</span>
      <span class="app-title-separator">·</span>
      <span class="module-name">{{ moduleName }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useRoute } from "vue-router";
import { Monitor } from "@element-plus/icons-vue";

const route = useRoute();

const moduleName = computed(() => {
  const map: Record<string, string> = {
    Dashboard: "仪表盘",
    Apps: "应用管理",
    Categories: "分类管理",
    DownloadTypes: "下载类型",
    Logs: "日志",
    Settings: "设置",
  };
  return map[route.name as string] || "服务管理";
});
</script>

<style scoped>
.title-bar {
  height: 48px;
  background: var(--app-surface-muted);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border-bottom: 1px solid var(--app-border);
  box-shadow: var(--app-shadow-panel);
  flex-shrink: 0;
  padding: 0;
  position: relative;
  z-index: 10;
  display: flex;
  align-items: center;
  justify-content: center;
}
.title-bar-center {
  height: 100%;
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  padding: 0 20px;
}
.app-title-short {
  font-size: 0.6875rem;
  font-weight: 700;
  color: var(--app-accent);
  letter-spacing: 0.3px;
}
.app-title-separator {
  font-size: 0.625rem;
  color: var(--app-text-tertiary);
  font-weight: 300;
}
.module-name {
  font-size: 0.75rem;
  font-weight: 600;
  color: var(--app-text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  letter-spacing: -0.01em;
}
</style>
