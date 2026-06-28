<template>
  <div class="sidebar">
    <div class="sidebar-header">
      <div class="logo-wrapper">
        <span class="logo-text">AI</span>
      </div>
    </div>
    <el-menu :default-active="activeRoute" router class="sidebar-menu" :popper-effect="'dark'">
      <el-menu-item index="/home">
        <el-icon><HomeFilled /></el-icon>
        <span>{{ themeStore.t('sidebar.home') }}</span>
      </el-menu-item>
      <el-menu-item index="/operations">
        <el-icon><Top /></el-icon>
        <span>{{ themeStore.t('sidebar.operations') }}</span>
      </el-menu-item>
      <el-menu-item index="/data-manage">
        <el-icon><Collection /></el-icon>
        <span>{{ themeStore.t('sidebar.data') }}</span>
      </el-menu-item>
      <el-menu-item index="/logs">
        <el-icon><Document /></el-icon>
        <span>{{ themeStore.t('sidebar.logs') }}</span>
      </el-menu-item>
      <el-menu-item index="/settings">
        <el-icon><Setting /></el-icon>
        <span>{{ themeStore.t('sidebar.settings') }}</span>
      </el-menu-item>
    </el-menu>
  </div>
</template>

<script setup>
import { computed } from "vue";
import { useRoute } from "vue-router";
import { useThemeStore } from "../stores/theme";
import {
  HomeFilled,
  Top,
  Collection,
  Document,
  Setting,
} from "@element-plus/icons-vue";

const route = useRoute();
const themeStore = useThemeStore();

const activeRoute = computed(() => route.path);
</script>

<style scoped>
.sidebar {
  width: 80px;
  background-color: var(--el-bg-color-overlay);
  border-right: 1px solid var(--el-border-color-light);
  display: flex;
  flex-direction: column;
  flex-shrink: 0;
  overflow: hidden;
}

.sidebar-header {
  height: 46px;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  padding: 0 8px;
  border-bottom: 1px solid var(--el-border-color-light);
  flex-shrink: 0;
}

.logo-wrapper {
  width: 30px;
  height: 30px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 8px;
  background: linear-gradient(135deg, var(--el-color-primary) 0%, #7c3aed 100%);
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.15);
  flex-shrink: 0;
}

.logo-text {
  font-size: 0.85rem;
  font-weight: 800;
  color: #fff;
  letter-spacing: 1.5px;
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
  gap: 2px;
  width: 64px;
  height: 48px;
  margin: 2px 0;
  border-radius: 8px;
  padding: 4px 0 !important;
  line-height: normal !important;
  text-align: center;
}

.sidebar-menu .el-menu-item .el-icon {
  margin: 0 !important;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 18px;
}

.sidebar-menu .el-menu-item span {
  font-size: 0.62rem;
  color: var(--el-text-color-primary);
  opacity: 0.85;
  line-height: 1.2;
  text-align: center;
  width: 100%;
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
  word-break: keep-all;
}

.sidebar-menu .el-menu-item.is-active span {
  opacity: 1;
  font-weight: 500;
}
</style>
