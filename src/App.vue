<template>
  <el-config-provider :locale="themeStore.localeObj">
    <div class="app-container d-flex">
      <Sidebar />
      <div class="main-content flex-grow-1 d-flex flex-column">
        <TitleBar />
        <div class="content-area flex-grow-1" style="padding: 1.5rem">
          <router-view />
        </div>
      </div>
    </div>
  </el-config-provider>
</template>

<script setup>
import { onMounted } from "vue";
import Sidebar from "./components/Sidebar.vue";
import TitleBar from "./components/TitleBar.vue";
import { useThemeStore } from "./stores/theme";

const themeStore = useThemeStore();

onMounted(() => {
  themeStore.initTheme();
});
</script>

<style>
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

body {
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  user-select: none;
  overflow: hidden;
}

.app-container {
  height: 100vh;
  overflow: hidden;
  background-color: var(--el-bg-color);
  color: var(--el-text-color-primary);
}

.main-content {
  min-width: 0;
}

.content-area {
  background-color: var(--el-bg-color);
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 1.5rem;
}

.d-flex {
  display: flex;
}

.flex-grow-1 {
  flex-grow: 1;
}

.flex-column {
  flex-direction: column;
}

.overflow-auto {
  overflow: auto;
}

/* Thin scrollbar styling */
::-webkit-scrollbar {
  width: 6px;
  height: 6px;
}

::-webkit-scrollbar-thumb {
  background-color: var(--el-border-color-darker);
  border-radius: 3px;
}

::-webkit-scrollbar-track {
  background-color: transparent;
}

* {
  scrollbar-width: thin;
  scrollbar-color: var(--el-border-color-darker) transparent;
  -ms-overflow-style: auto;
}
</style>
