<template>
  <div class="page-view">
    <PageHeader>
      <template #actions>
        <el-button type="primary" size="small" @click="openAdd" :icon="Plus">添加类型</el-button>
      </template>
    </PageHeader>

    <div class="surface-card table-wrapper">
      <el-table :data="store.downloadTypes" stripe size="small">
        <el-table-column prop="name" label="名称" width="150" />
        <el-table-column prop="description" label="描述" />
        <el-table-column prop="color" label="颜色" width="100">
          <template #default="{ row }">
            <span v-if="row.color" class="color-dot" :style="{ backgroundColor: row.color }" />
            <span>{{ row.color || '-' }}</span>
          </template>
        </el-table-column>
        <el-table-column prop="installTool" label="安装工具" width="150" />
        <el-table-column label="操作" width="80">
          <template #default="{ row }">
            <el-popconfirm title="确定删除？" @confirm="store.deleteDownloadType(row.name)">
              <template #reference>
                <el-button size="small" text type="danger">删除</el-button>
              </template>
            </el-popconfirm>
          </template>
        </el-table-column>
      </el-table>
    </div>

    <el-dialog v-model="showDialog" title="添加下载类型" width="400px" :close-on-click-modal="false">
      <el-form :model="form" label-width="80px" size="small">
        <el-form-item label="名称"><el-input v-model="form.name" /></el-form-item>
        <el-form-item label="描述"><el-input v-model="form.description" /></el-form-item>
        <el-form-item label="颜色"><el-input v-model="form.color" placeholder="#409EFF" /></el-form-item>
        <el-form-item label="安装工具"><el-input v-model="form.installTool" /></el-form-item>
        <el-form-item label="安装参数"><el-input v-model="form.installArgs" /></el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showDialog = false">取消</el-button>
        <el-button type="primary" @click="save">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useServerStore } from "../stores/server";
import PageHeader from "../components/PageHeader.vue";
import { Plus } from "@element-plus/icons-vue";

const store = useServerStore();
const showDialog = ref(false);
const form = ref<Record<string, string>>({});

function openAdd() { form.value = {}; showDialog.value = true; }

async function save() {
  await store.addDownloadType(form.value);
  showDialog.value = false;
  form.value = {};
}

onMounted(() => store.fetchDownloadTypes());
</script>

<style scoped>
.table-wrapper { padding: var(--app-space-lg); border-radius: var(--app-radius-md); }
.color-dot { display: inline-block; width: 14px; height: 14px; border-radius: 50%; margin-right: 6px; vertical-align: middle; }
</style>
