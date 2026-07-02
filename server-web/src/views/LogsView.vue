<template>
  <div class="page-view">
    <PageHeader>
      <template #actions>
        <el-select v-model="levelFilter" placeholder="级别" clearable style="width: 100px" size="small">
          <el-option label="全部" value="" />
          <el-option label="INFO" value="INFO" />
          <el-option label="WARN" value="WARN" />
          <el-option label="ERROR" value="ERROR" />
        </el-select>
        <el-button size="small" @click="store.fetchLogs(200)" :icon="Refresh">刷新</el-button>
        <el-popconfirm title="确定清空所有日志？" @confirm="store.clearLogs()">
          <template #reference>
            <el-button size="small" type="danger" plain>清空</el-button>
          </template>
        </el-popconfirm>
      </template>
    </PageHeader>

    <div class="surface-card table-wrapper">
      <el-table :data="filteredLogs" stripe size="small" max-height="calc(100vh - 220px)">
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
import { ref, computed, onMounted } from "vue";
import { storeToRefs } from "pinia";
import { useServerStore } from "../stores/server";
import PageHeader from "../components/PageHeader.vue";
import { Refresh } from "@element-plus/icons-vue";

const store = useServerStore();
const { logs } = storeToRefs(store);
const levelFilter = ref("");

const filteredLogs = computed(() => {
  if (!levelFilter.value) return logs.value;
  return logs.value.filter((l) => l.level === levelFilter.value);
});

onMounted(() => store.fetchLogs(200));
</script>

<style scoped>
.table-wrapper { padding: var(--app-space-lg); border-radius: var(--app-radius-md); }
</style>
