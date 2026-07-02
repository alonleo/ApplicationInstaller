<template>
  <div class="page-view">
    <PageHeader>
      <template #actions>
        <el-tag :type="connected ? 'success' : 'danger'" size="small" effect="dark">
          {{ connected ? '已连接' : '未连接' }}
        </el-tag>
        <el-button size="small" @click="refresh" :icon="Refresh">刷新</el-button>
      </template>
    </PageHeader>

    <el-row :gutter="16" class="stat-cards">
      <el-col :span="6">
        <div class="stat-card surface-card">
          <div class="stat-value">{{ apps.length }}</div>
          <div class="stat-label">应用总数</div>
        </div>
      </el-col>
      <el-col :span="6">
        <div class="stat-card surface-card">
          <div class="stat-value">{{ categories.length }}</div>
          <div class="stat-label">分类数量</div>
        </div>
      </el-col>
      <el-col :span="6">
        <div class="stat-card surface-card">
          <div class="stat-value">{{ downloadTypes.length }}</div>
          <div class="stat-label">下载类型</div>
        </div>
      </el-col>
      <el-col :span="6">
        <div class="stat-card surface-card">
          <div class="stat-value">{{ logs.length }}</div>
          <div class="stat-label">日志条数</div>
        </div>
      </el-col>
    </el-row>

    <div class="recent-section surface-card">
      <h3 class="section-title">最近日志</h3>
      <el-table :data="logs.slice(0, 10)" size="small" stripe>
        <el-table-column prop="level" label="级别" width="80">
          <template #default="{ row }">
            <el-tag :type="row.level === 'ERROR' ? 'danger' : row.level === 'WARN' ? 'warning' : 'info'" size="small">
              {{ row.level }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="module" label="模块" width="120" />
        <el-table-column prop="message" label="消息" show-overflow-tooltip />
        <el-table-column prop="createdAt" label="时间" width="180" />
      </el-table>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from "vue";
import { storeToRefs } from "pinia";
import { useServerStore } from "../stores/server";
import PageHeader from "../components/PageHeader.vue";
import { Refresh } from "@element-plus/icons-vue";

const store = useServerStore();
const { connected, apps, categories, downloadTypes, logs } = storeToRefs(store);

async function refresh() {
  await store.checkConnection();
  if (store.connected) {
    await Promise.all([
      store.fetchApps(),
      store.fetchCategories(),
      store.fetchDownloadTypes(),
      store.fetchLogs(50),
    ]);
  }
}

onMounted(() => refresh());
</script>

<style scoped>
.stat-cards { margin-bottom: var(--app-space-lg); }
.stat-card { padding: var(--app-space-lg); text-align: center; border-radius: var(--app-radius-md); }
.stat-value { font-size: 2rem; font-weight: 700; color: var(--app-accent); }
.stat-label { font-size: 0.875rem; color: var(--app-text-secondary); margin-top: var(--app-space-xs); }
.recent-section { padding: var(--app-space-lg); border-radius: var(--app-radius-md); }
.section-title { font-size: 1rem; font-weight: 600; margin-bottom: var(--app-space-md); color: var(--app-text-primary); }
</style>
