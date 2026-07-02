<template>
  <div class="page-view">
    <PageHeader>
      <template #actions>
        <el-input v-model="search" placeholder="搜索应用..." clearable style="width: 240px" />
        <el-button type="primary" size="small" @click="showAdd = true" :icon="Plus">添加应用</el-button>
        <el-button size="small" @click="store.fetchApps()" :icon="Refresh">刷新</el-button>
      </template>
    </PageHeader>

    <div class="surface-card table-wrapper">
      <el-table :data="filteredApps" v-loading="loading" stripe size="small">
        <el-table-column prop="name" label="名称" min-width="150" show-overflow-tooltip />
        <el-table-column prop="version" label="版本" width="100" />
        <el-table-column prop="category" label="分类" width="100" />
        <el-table-column prop="platform" label="平台" width="90" />
        <el-table-column prop="downloadType" label="类型" width="90" />
        <el-table-column prop="author" label="作者" width="120" show-overflow-tooltip />
        <el-table-column label="操作" width="140" fixed="right">
          <template #default="{ row }">
            <el-button size="small" text type="primary" @click="editApp(row)">编辑</el-button>
            <el-popconfirm title="确定删除？" @confirm="store.deleteApp(row.id)">
              <template #reference>
                <el-button size="small" text type="danger">删除</el-button>
              </template>
            </el-popconfirm>
          </template>
        </el-table-column>
      </el-table>
    </div>

    <el-dialog v-model="showAdd" :title="editing ? '编辑应用' : '添加应用'" width="520px" :close-on-click-modal="false">
      <el-form :model="form" label-width="80px" size="small">
        <el-form-item label="名称"><el-input v-model="form.name" /></el-form-item>
        <el-form-item label="版本"><el-input v-model="form.version" /></el-form-item>
        <el-form-item label="下载URL"><el-input v-model="form.downloadUrl" /></el-form-item>
        <el-form-item label="分类"><el-input v-model="form.category" /></el-form-item>
        <el-form-item label="平台"><el-input v-model="form.platform" /></el-form-item>
        <el-form-item label="描述"><el-input v-model="form.description" type="textarea" :rows="2" /></el-form-item>
        <el-form-item label="作者"><el-input v-model="form.author" /></el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showAdd = false">取消</el-button>
        <el-button type="primary" @click="saveApp">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { storeToRefs } from "pinia";
import { useServerStore, type ServerApp } from "../stores/server";
import PageHeader from "../components/PageHeader.vue";
import { Plus, Refresh } from "@element-plus/icons-vue";

const store = useServerStore();
const { apps, loading } = storeToRefs(store);
const search = ref("");
const showAdd = ref(false);
const editing = ref<ServerApp | null>(null);
const form = ref<Partial<ServerApp>>({});

const filteredApps = computed(() => {
  if (!search.value) return apps.value;
  const q = search.value.toLowerCase();
  return apps.value.filter(
    (a) => a.name.toLowerCase().includes(q) || (a.description || "").toLowerCase().includes(q)
  );
});

function editApp(app: ServerApp) {
  editing.value = app;
  form.value = { ...app };
  showAdd.value = true;
}

async function saveApp() {
  if (editing.value) {
    await store.updateApp(form.value);
  } else {
    await store.addApp(form.value);
  }
  showAdd.value = false;
  editing.value = null;
  form.value = {};
}

onMounted(() => store.fetchApps());
</script>

<style scoped>
.table-wrapper { padding: var(--app-space-lg); border-radius: var(--app-radius-md); }
</style>
