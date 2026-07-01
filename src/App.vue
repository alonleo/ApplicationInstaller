<template>
  <el-config-provider :locale="themeStore.localeObj">
    <div class="app-container d-flex">
      <Sidebar />
      <div class="main-content flex-grow-1 d-flex flex-column">
        <TitleBar />
        <div class="content-area flex-grow-1">
          <router-view />
        </div>
      </div>
    </div>
  </el-config-provider>
</template>

<script setup lang="ts">
import { onMounted, onUnmounted } from "vue";
import Sidebar from "./components/Sidebar.vue";
import TitleBar from "./components/TitleBar.vue";
import { useThemeStore } from "./stores/theme";
import { dataService } from "./utils/dataService";

const themeStore = useThemeStore();

onMounted(async () => {
  await themeStore.initTheme();
  await dataService.init();
});

onUnmounted(() => {
  dataService.destroy();
});
</script>

<style scoped>
.app-container {
  height: 100vh;
  overflow: hidden;
  background-color: var(--app-bg);
  color: var(--app-text-primary);
  position: relative;
  border-radius: 10px;
}

.main-content {
  min-width: 0;
}

.content-area {
  background-color: var(--app-bg);
  background-image:
    radial-gradient(ellipse 80% 50% at 50% -20%, var(--app-accent-muted), transparent),
    radial-gradient(ellipse 60% 40% at 100% 100%, var(--app-accent-muted), transparent);
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: var(--app-content-padding);
  transition: background-color 0.3s ease;
}
</style>
