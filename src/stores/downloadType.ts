import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";

export interface DownloadType {
  name: string;
  description: string | null;
  color: string | null;
  install_tool: string | null;
  install_args: string | null;
}

export interface InstallToolInfo {
  install_tool: string | null;
  install_args: string | null;
}

export const useDownloadTypeStore = defineStore("downloadType", () => {
  const types = ref<DownloadType[]>([]);
  const loading = ref(false);

  // Computed: map download type name -> type object for quick lookup
  const typeMap = computed(() => {
    const map: Record<string, DownloadType> = {};
    for (const t of types.value) {
      map[t.name] = t;
    }
    return map;
  });

  // Get color for a download type
  function getTypeColor(typeName: string): string | null {
    if (!typeName) return null;
    const t = typeMap.value[typeName];
    return t ? t.color || null : null;
  }

  // Get install tool info for a download type
  function getInstallToolInfo(typeName: string): InstallToolInfo {
    if (!typeName) return { install_tool: null, install_args: null };
    const t = typeMap.value[typeName];
    return t
      ? {
          install_tool: t.install_tool || null,
          install_args: t.install_args || null,
        }
      : { install_tool: null, install_args: null };
  }

  async function fetchTypes() {
    loading.value = true;
    try {
      types.value = await invoke<DownloadType[]>("get_download_types");
    } catch (e) {
      console.error("Failed to fetch download types:", e);
    } finally {
      loading.value = false;
    }
  }

  async function addType(
    name: string,
    description: string | null,
    color: string | null,
    installTool: string | null,
    installArgs: string | null,
  ) {
    try {
      await invoke("add_download_type", {
        name,
        description: description || null,
        color: color || null,
        installTool: installTool || null,
        installArgs: installArgs || null,
      });
      await fetchTypes();
    } catch (e) {
      console.error("Failed to add download type:", e);
      throw e;
    }
  }

  async function deleteType(name: string) {
    try {
      await invoke("delete_download_type", { name });
      await fetchTypes();
    } catch (e) {
      console.error("Failed to delete download type:", e);
      throw e;
    }
  }

  async function updateType(
    name: string,
    description: string | null,
    color: string | null,
    installTool: string | null,
    installArgs: string | null,
  ) {
    try {
      await invoke("update_download_type", {
        name,
        description: description || null,
        color: color || null,
        installTool: installTool || null,
        installArgs: installArgs || null,
      });
      await fetchTypes();
    } catch (e) {
      console.error("Failed to update download type:", e);
      throw e;
    }
  }

  return {
    types,
    loading,
    typeMap,
    getTypeColor,
    getInstallToolInfo,
    fetchTypes,
    addType,
    deleteType,
    updateType,
  };
});
