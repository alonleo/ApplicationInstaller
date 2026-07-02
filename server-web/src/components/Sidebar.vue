<template>
  <div class="sidebar">
    <div class="sidebar-header">
      <div class="logo-wrapper">
        <span class="logo-text">SV</span>
      </div>
    </div>
    <el-menu :default-active="activeRoute" router class="sidebar-menu" :popper-effect="'dark'">
      <el-menu-item index="/dashboard">
        <el-icon><Odometer /></el-icon>
        <span>仪表盘</span>
      </el-menu-item>
      <el-menu-item index="/apps">
        <el-icon><Box /></el-icon>
        <span>应用管理</span>
      </el-menu-item>
      <el-menu-item index="/categories">
        <el-icon><Collection /></el-icon>
        <span>分类管理</span>
      </el-menu-item>
      <el-menu-item index="/download-types">
        <el-icon><Files /></el-icon>
        <span>下载类型</span>
      </el-menu-item>
      <el-menu-item index="/logs">
        <el-icon><Document /></el-icon>
        <span>日志</span>
      </el-menu-item>
      <el-menu-item index="/settings">
        <el-icon><Setting /></el-icon>
        <span>设置</span>
      </el-menu-item>
    </el-menu>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useRoute } from "vue-router";
import { Odometer, Box, Collection, Files, Document, Setting } from "@element-plus/icons-vue";

const route = useRoute();
const activeRoute = computed(() => route.path);
</script>

<style scoped>
.sidebar {
  width: 68px;
  background: var(--app-surface-muted);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border-right: 1px solid var(--app-border);
  box-shadow: var(--app-shadow-panel);
  display: flex;
  flex-direction: column;
  flex-shrink: 0;
  overflow: hidden;
  z-index: 10;
}
.sidebar-header {
  height: 48px;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 0 8px;
  border-bottom: 1px solid var(--app-border);
  flex-shrink: 0;
}
.logo-wrapper {
  width: 32px;
  height: 32px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 10px;
  background: var(--app-accent);
  box-shadow: var(--app-shadow-sm);
  flex-shrink: 0;
}
.logo-text {
  font-size: 0.8125rem;
  font-weight: 700;
  color: #fff;
  letter-spacing: 0.5px;
  line-height: 1;
  user-select: none;
}
.sidebar-menu {
  flex-grow: 1;
  border-right: none;
  --el-menu-bg-color: transparent;
  padding: 8px 0;
  display: flex;
  flex-direction: column;
  align-items: center;
}
.sidebar-menu .el-menu-item {
  display: flex !important;
  flex-direction: column !important;
  align-items: center !important;
  justify-content: center !important;
  gap: 3px;
  width: 56px;
  height: 52px;
  margin: 2px 0;
  border-radius: 10px !important;
  padding: 6px 0 !important;
  line-height: normal !important;
  text-align: center;
}
.sidebar-menu .el-menu-item.is-active {
  background-color: var(--app-accent-muted) !important;
}
.sidebar-menu .el-menu-item .el-icon {
  margin: 0 !important;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 20px;
}
.sidebar-menu .el-menu-item span {
  font-size: 0.625rem;
  font-weight: 500;
  color: var(--app-text-secondary);
  line-height: 1.2;
  text-align: center;
  width: 100%;
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
  word-break: keep-all;
}
.sidebar-menu .el-menu-item.is-active span {
  color: var(--app-accent);
  font-weight: 600;
}
</style>
