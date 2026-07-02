<template>
  <div class="page-view">
    <PageHeader>
      <template #actions>
        <el-button type="primary" size="small" @click="openAdd" :icon="Plus">添加分类</el-button>
      </template>
    </PageHeader>

    <div class="surface-card table-wrapper">
      <el-table :data="store.categories" stripe size="small">
        <el-table-column prop="name" label="名称" width="150" />
        <el-table-column prop="description" label="描述" />
        <el-table-column prop="color" label="颜色" width="100">
          <template #default="{ row }">
            <span v-if="row.color" class="color-dot" :style="{ backgroundColor: row.color }" />
            <span>{{ row.color || '-' }}</span>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="140">
          <template #default="{ row }">
            <el-button size="small" text type="primary" @click="editCat(row)">编辑</el-button>
            <el-popconfirm title="确定删除？" @confirm="store.deleteCategory(row.id)">
              <template #reference>
                <el-button size="small" text type="danger">删除</el-button>
              </template>
            </el-popconfirm>
          </template>
        </el-table-column>
      </el-table>
    </div>

    <el-dialog v-model="showDialog" :title="editing ? '编辑分类' : '添加分类'" width="400px" :close-on-click-modal="false">
      <el-form :model="form" label-width="60px" size="small">
        <el-form-item label="名称"><el-input v-model="form.name" /></el-form-item>
        <el-form-item label="描述"><el-input v-model="form.description" /></el-form-item>
        <el-form-item label="颜色"><el-input v-model="form.color" placeholder="#409EFF" /></el-form-item>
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
import { useServerStore, type ServerCategory } from "../stores/server";
import PageHeader from "../components/PageHeader.vue";
import { Plus } from "@element-plus/icons-vue";

const store = useServerStore();
const showDialog = ref(false);
const editing = ref<ServerCategory | null>(null);
const form = ref<Partial<ServerCategory>>({});

function openAdd() { editing.value = null; form.value = {}; showDialog.value = true; }
function editCat(cat: ServerCategory) { editing.value = cat; form.value = { ...cat }; showDialog.value = true; }

async function save() {
  if (editing.value) { await store.updateCategory(form.value); }
  else { await store.addCategory(form.value); }
  showDialog.value = false;
  editing.value = null;
  form.value = {};
}

onMounted(() => store.fetchCategories());
</script>

<style scoped>
.table-wrapper { padding: var(--app-space-lg); border-radius: var(--app-radius-md); }
.color-dot { display: inline-block; width: 14px; height: 14px; border-radius: 50%; margin-right: 6px; vertical-align: middle; }
</style>
