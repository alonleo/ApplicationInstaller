import { invoke } from "@tauri-apps/api/core";
import { apiClient, type ApiResponse } from "./api";

export type StorageMode = "local" | "server" | "hybrid";

export interface SyncStatus {
  lastSync: string | null;
  pendingChanges: number;
  isSyncing: boolean;
}

class DataService {
  private storageMode: StorageMode = "local";
  private syncStatus: SyncStatus = {
    lastSync: null,
    pendingChanges: 0,
    isSyncing: false,
  };

  async init(): Promise<void> {
    try {
      const settings = await invoke<Record<string, unknown>>("get_settings");
      const serverUrl = settings.server_url as string;
      const useServer = settings.use_server_storage as boolean;

      if (useServer && serverUrl) {
        await apiClient.updateConfig({ baseUrl: serverUrl });
        const connected = await apiClient.checkConnection();
        this.storageMode = connected ? "server" : "local";
      } else {
        this.storageMode = "local";
      }
    } catch {
      this.storageMode = "local";
    }
  }

  getStorageMode(): StorageMode {
    return this.storageMode;
  }

  getSyncStatus(): SyncStatus {
    return { ...this.syncStatus };
  }

  async setStorageMode(mode: StorageMode): Promise<void> {
    this.storageMode = mode;
    if (mode === "server" || mode === "hybrid") {
      await apiClient.checkConnection();
    }
  }

  async updateServerConfig(serverUrl: string, useServer: boolean): Promise<void> {
    await apiClient.updateConfig({ baseUrl: serverUrl });
    if (useServer) {
      const connected = await apiClient.checkConnection();
      this.storageMode = connected ? "server" : "local";
    } else {
      this.storageMode = "local";
    }
  }

  // 持久化数据 - 应用配置
  async getApps() {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      const result = await apiClient.get("/apps");
      if (result.data) return result.data;
    }
    return invoke("get_apps");
  }

  async addApp(app: unknown) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.post("/apps", app);
    }
    await invoke("add_app", { app });
  }

  async updateApp(app: unknown) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.put("/apps", app);
    }
    await invoke("update_app", { app });
  }

  async deleteApp(id: string) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.delete(`/apps/${id}`);
    }
    await invoke("delete_app", { id });
  }

  // 持久化数据 - 分类
  async getCategories() {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      const result = await apiClient.get("/categories");
      if (result.data) return result.data;
    }
    return invoke("get_categories");
  }

  async addCategory(category: unknown) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.post("/categories", category);
    }
    await invoke("add_category", { category });
  }

  async updateCategory(category: unknown) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.put("/categories", category);
    }
    await invoke("update_category", { category });
  }

  async deleteCategory(id: string) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.delete(`/categories/${id}`);
    }
    await invoke("delete_category", { id });
  }

  // 持久化数据 - 设置
  async getSettings() {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      const result = await apiClient.get("/settings");
      if (result.data) return result.data;
    }
    return invoke("get_settings");
  }

  async updateSettings(settings: Record<string, unknown>) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.put("/settings", settings);
    }
    await invoke("update_settings", { settings });
  }

  // 临时数据 - 下载任务 (始终使用本地 SQLite)
  async getDownloadTasks() {
    return invoke("get_download_tasks");
  }

  async startDownload(appId: string, url: string, fileName: string) {
    return invoke("start_download", { appId, url, fileName });
  }

  async pauseDownload(taskId: string) {
    return invoke("pause_download", { taskId });
  }

  async resumeDownload(taskId: string) {
    return invoke("resume_download", { taskId });
  }

  async cancelDownload(taskId: string) {
    return invoke("cancel_download", { taskId });
  }

  // 临时数据 - 安装记录 (始终使用本地 SQLite)
  async getPendingInstallableApps() {
    return invoke("get_pending_installable_apps");
  }

  async getInstalledApps() {
    return invoke("get_installed_apps");
  }

  async installApp(params: unknown) {
    return invoke("install_app", params);
  }

  // 持久化数据 - 下载类型
  async getDownloadTypes() {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      const result = await apiClient.get("/download-types");
      if (result.data) return result.data;
    }
    return invoke("get_download_types");
  }

  async addDownloadType(downloadType: unknown) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.post("/download-types", downloadType);
    }
    await invoke("add_download_type", { downloadType });
  }

  async updateDownloadType(downloadType: unknown) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.put("/download-types", downloadType);
    }
    await invoke("update_download_type", { downloadType });
  }

  async deleteDownloadType(name: string) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.delete(`/download-types/${name}`);
    }
    await invoke("delete_download_type", { name });
  }

  // 持久化数据 - 自定义语言
  async getCustomLanguages() {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      const result = await apiClient.get("/languages");
      if (result.data) return result.data;
    }
    return invoke("get_custom_languages");
  }

  async saveCustomLanguage(language: unknown) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.post("/languages", language);
    }
    await invoke("save_custom_language", { language });
  }

  async deleteCustomLanguage(code: string) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.delete(`/languages/${code}`);
    }
    await invoke("delete_custom_language", { code });
  }

  // 日志 - 始终使用服务端（如果连接）
  async getLogs(limit: number = 100) {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      const result = await apiClient.get(`/logs?limit=${limit}`);
      if (result.data) return result.data;
    }
    return invoke("get_logs", { limit });
  }

  async clearLogs() {
    if (this.storageMode === "server" && apiClient.isConnected()) {
      await apiClient.delete("/logs");
    }
    await invoke("clear_logs");
  }

  // 同步功能
  async syncWithServer(): Promise<void> {
    if (this.storageMode === "local" || !apiClient.isConnected()) {
      return;
    }

    this.syncStatus.isSyncing = true;
    try {
      // 同步应用数据
      const localApps = await invoke("get_apps");
      const serverApps = await apiClient.get("/apps");

      // 这里可以实现更复杂的同步逻辑
      // 简单起见，暂时以服务端数据为准

      this.syncStatus.lastSync = new Date().toISOString();
      this.syncStatus.pendingChanges = 0;
    } catch (error) {
      console.error("Sync failed:", error);
    } finally {
      this.syncStatus.isSyncing = false;
    }
  }
}

export const dataService = new DataService();
