<template>
  <div class="page-view">
    <PageHeader>
      <template #actions>
        <el-tag :type="connected ? 'success' : 'danger'" size="small" effect="dark">
          {{ connected ? '已连接' : '未连接' }}
        </el-tag>
        <el-button size="small" @click="testConnection" :loading="testing">测试连接</el-button>
      </template>
    </PageHeader>

    <div class="settings-grid">
      <div class="surface-card settings-card">
        <h3 class="card-title">服务端设置</h3>
        <el-form :model="form" label-width="120px" size="small">
          <el-form-item label="服务端地址">
            <el-input v-model="form.server_url" placeholder="http://localhost:8080/api" />
          </el-form-item>
          <el-form-item label="使用服务端存储">
            <el-switch v-model="form.use_server_storage" active-value="true" inactive-value="false" />
          </el-form-item>
        </el-form>
      </div>

      <div class="surface-card settings-card">
        <h3 class="card-title">下载设置</h3>
        <el-form :model="form" label-width="120px" size="small">
          <el-form-item label="最大并发数">
            <el-input-number v-model="form.max_concurrent_downloads" :min="1" :max="10" />
          </el-form-item>
          <el-form-item label="速度限制 (KB/s)">
            <el-input-number v-model="form.download_speed_limit" :min="0" :step="100" />
          </el-form-item>
          <el-form-item label="下载线程数">
            <el-input-number v-model="form.download_threads" :min="1" :max="8" />
          </el-form-item>
        </el-form>
      </div>

      <div class="surface-card settings-card">
        <h3 class="card-title">界面设置</h3>
        <el-form :model="form" label-width="120px" size="small">
          <el-form-item label="语言">
            <el-select v-model="form.language">
              <el-option label="简体中文" value="zh-CN" />
              <el-option label="English" value="en-US" />
              <el-option label="日本語" value="ja-JP" />
            </el-select>
          </el-form-item>
          <el-form-item label="主题">
            <el-select v-model="form.theme">
              <el-option label="深色" value="dark" />
              <el-option label="浅色" value="light" />
              <el-option label="跟随系统" value="system" />
            </el-select>
          </el-form-item>
        </el-form>
      </div>
    </div>

    <div style="margin-top: var(--app-space-lg); text-align: right">
      <el-button type="primary" @click="saveSettings" :loading="saving">保存设置</el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { storeToRefs } from "pinia";
import { useServerStore } from "../stores/server";
import PageHeader from "../components/PageHeader.vue";

const store = useServerStore();
const { connected, settings } = storeToRefs(store);
const form = ref<Record<string, string>>({});
const testing = ref(false);
const saving = ref(false);

async function testConnection() {
  testing.value = true;
  await store.checkConnection();
  testing.value = false;
}

async function saveSettings() {
  saving.value = true;
  try { await store.updateSettings(form.value); }
  finally { saving.value = false; }
}

onMounted(async () => {
  await store.fetchSettings();
  form.value = { ...settings.value };
});
</script>

<style scoped>
.settings-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(360px, 1fr));
  gap: var(--app-space-lg);
}
.settings-card {
  padding: var(--app-space-lg);
  border-radius: var(--app-radius-md);
}
.card-title {
  font-size: 1rem;
  font-weight: 600;
  margin-bottom: var(--app-space-md);
  color: var(--app-text-primary);
}
</style>
