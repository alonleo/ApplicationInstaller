import { invoke } from "@tauri-apps/api/core";
import { apiClient } from "./api";

export type StorageMode = "local" | "server";

export interface SyncStatus {
  lastSync: string | null;
  pendingChanges: number;
  isSyncing: boolean;
  isOnline: boolean;
}

class DataService {
  private storageMode: StorageMode = "local";
  private syncStatus: SyncStatus = {
    lastSync: null,
    pendingChanges: 0,
    isSyncing: false,
    isOnline: false,
  };
  private networkCheckInterval: ReturnType<typeof setInterval> | null = null;
  private initialized = false;

  async init(): Promise<void> {
    if (this.initialized) return;
    this.initialized = true;

    try {
      const settings = await invoke<Record<string, unknown>>("get_settings");
      const serverUrl = (settings.server_url as string) || "http://localhost:8080/api";
      const useServer = settings.use_server_storage !== false;

      // Update config synchronously (fast)
      await apiClient.updateConfig({ baseUrl: serverUrl });

      // Start network monitoring first (non-blocking)
      this.startNetworkMonitoring();

      // Fire-and-forget network check and sync (non-blocking)
      // This allows UI to render immediately while sync happens in background
      if (useServer) {
        this.checkNetworkAndSync().catch((e) => {
          console.warn("Background network check failed:", e);
        });
      } else {
        this.storageMode = "local";
      }
    } catch {
      this.storageMode = "local";
    }
  }

  private startNetworkMonitoring(): void {
    if (this.networkCheckInterval) {
      clearInterval(this.networkCheckInterval);
    }

    this.networkCheckInterval = setInterval(async () => {
      await this.checkNetwork();
    }, 30000);

    window.addEventListener("online", () => this.handleOnline());
    window.addEventListener("offline", () => this.handleOffline());
  }

  private async handleOnline(): Promise<void> {
    console.log("[DataService] Network online detected");
    this.syncStatus.isOnline = true;
    await this.syncWithServer();
  }

  private handleOffline(): void {
    console.log("[DataService] Network offline detected");
    this.syncStatus.isOnline = false;
    this.storageMode = "local";
  }

  private async checkNetwork(): Promise<boolean> {
    try {
      const settings = await invoke<Record<string, unknown>>("get_settings");
      const useServer = settings.use_server_storage !== false;

      if (!useServer) {
        this.storageMode = "local";
        this.syncStatus.isOnline = false;
        return false;
      }

      const online = await apiClient.checkConnection();
      this.syncStatus.isOnline = online;

      if (online && this.storageMode === "local") {
        await this.syncWithServer();
      } else if (!online) {
        this.storageMode = "local";
      }

      return online;
    } catch {
      this.syncStatus.isOnline = false;
      this.storageMode = "local";
      return false;
    }
  }

  private async checkNetworkAndSync(): Promise<void> {
    const online = await apiClient.checkConnection();
    this.syncStatus.isOnline = online;

    if (online) {
      await this.syncWithServer();
    } else {
      this.storageMode = "local";
    }
  }

  async syncWithServer(): Promise<void> {
    if (this.syncStatus.isSyncing) return;

    this.syncStatus.isSyncing = true;
    try {
      console.log("[DataService] Starting sync with server...");

      const localApps = await invoke<unknown[]>("get_apps");
      const serverResult = await apiClient.get<unknown[]>("/apps");

      if (serverResult.data && Array.isArray(serverResult.data)) {
        for (const app of serverResult.data) {
          try {
            await invoke("add_app", { app });
          } catch {
            // App may already exist
          }
        }
      }

      const localCategories = await invoke<unknown[]>("get_categories");
      const serverCategories = await apiClient.get<unknown[]>("/categories");

      if (serverCategories.data && Array.isArray(serverCategories.data)) {
        for (const category of serverCategories.data) {
          try {
            await invoke("add_category", { category });
          } catch {
            // Category may already exist
          }
        }
      }

      const serverSettings = await apiClient.get<Record<string, unknown>>("/settings");
      if (serverSettings.data) {
        try {
          await invoke("update_settings", { settings: serverSettings.data });
        } catch {
          // Settings merge failed
        }
      }

      this.storageMode = "server";
      this.syncStatus.lastSync = new Date().toISOString();
      this.syncStatus.pendingChanges = 0;
      console.log("[DataService] Sync completed successfully");
    } catch (error) {
      console.error("[DataService] Sync failed:", error);
      this.storageMode = "local";
    } finally {
      this.syncStatus.isSyncing = false;
    }
  }

  getStorageMode(): StorageMode {
    return this.storageMode;
  }

  getSyncStatus(): SyncStatus {
    return { ...this.syncStatus };
  }

  isServerAvailable(): boolean {
    return this.storageMode === "server" && this.syncStatus.isOnline;
  }

  private async executeWithFallback<T>(
    serverFn: () => Promise<T>,
    localFn: () => Promise<T>
  ): Promise<T> {
    if (this.isServerAvailable()) {
      try {
        return await serverFn();
      } catch (error) {
        console.warn("[DataService] Server call failed, falling back to local:", error);
        this.storageMode = "local";
        return await localFn();
      }
    }
    return await localFn();
  }

  async getApps() {
    return this.executeWithFallback(
      async () => {
        const result = await apiClient.get("/apps");
        if (result.data) return result.data;
        throw new Error("Server returned no data");
      },
      () => invoke("get_apps")
    );
  }

  async addApp(app: unknown) {
    await invoke("add_app", { app });
    if (this.isServerAvailable()) {
      try {
        await apiClient.post("/apps", app);
      } catch (error) {
        console.warn("[DataService] Failed to sync app to server:", error);
        this.syncStatus.pendingChanges++;
      }
    }
  }

  async updateApp(app: unknown) {
    await invoke("update_app", { app });
    if (this.isServerAvailable()) {
      try {
        await apiClient.put("/apps", app);
      } catch (error) {
        console.warn("[DataService] Failed to sync app update to server:", error);
        this.syncStatus.pendingChanges++;
      }
    }
  }

  async deleteApp(id: string) {
    await invoke("delete_app", { id });
    if (this.isServerAvailable()) {
      try {
        await apiClient.delete(`/apps/${id}`);
      } catch (error) {
        console.warn("[DataService] Failed to sync app deletion to server:", error);
        this.syncStatus.pendingChanges++;
      }
    }
  }

  async getCategories() {
    return this.executeWithFallback(
      async () => {
        const result = await apiClient.get("/categories");
        if (result.data) return result.data;
        throw new Error("Server returned no data");
      },
      () => invoke("get_categories")
    );
  }

  async addCategory(category: unknown) {
    await invoke("add_category", { category });
    if (this.isServerAvailable()) {
      try {
        await apiClient.post("/categories", category);
      } catch (error) {
        console.warn("[DataService] Failed to sync category to server:", error);
        this.syncStatus.pendingChanges++;
      }
    }
  }

  async updateCategory(category: unknown) {
    await invoke("update_category", { category });
    if (this.isServerAvailable()) {
      try {
        await apiClient.put("/categories", category);
      } catch (error) {
        console.warn("[DataService] Failed to sync category update to server:", error);
        this.syncStatus.pendingChanges++;
      }
    }
  }

  async deleteCategory(id: string) {
    await invoke("delete_category", { id });
    if (this.isServerAvailable()) {
      try {
        await apiClient.delete(`/categories/${id}`);
      } catch (error) {
        console.warn("[DataService] Failed to sync category deletion to server:", error);
        this.syncStatus.pendingChanges++;
      }
    }
  }

  async getSettings() {
    return this.executeWithFallback(
      async () => {
        const result = await apiClient.get("/settings");
        if (result.data) return result.data;
        throw new Error("Server returned no data");
      },
      () => invoke("get_settings")
    );
  }

  async updateSettings(settings: Record<string, unknown>) {
    await invoke("update_settings", { settings });
    if (this.isServerAvailable()) {
      try {
        await apiClient.put("/settings", settings);
      } catch (error) {
        console.warn("[DataService] Failed to sync settings to server:", error);
        this.syncStatus.pendingChanges++;
      }
    }
  }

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

  async getPendingInstallableApps() {
    return invoke("get_pending_installable_apps");
  }

  async getInstalledApps() {
    return invoke("get_installed_apps");
  }

  async installApp(params: Record<string, unknown>) {
    return invoke("install_app", params);
  }

  async getDownloadTypes() {
    return this.executeWithFallback(
      async () => {
        const result = await apiClient.get("/download-types");
        if (result.data) return result.data;
        throw new Error("Server returned no data");
      },
      () => invoke("get_download_types")
    );
  }

  async addDownloadType(downloadType: unknown) {
    await invoke("add_download_type", { downloadType });
    if (this.isServerAvailable()) {
      try {
        await apiClient.post("/download-types", downloadType);
      } catch (error) {
        console.warn("[DataService] Failed to sync download type to server:", error);
      }
    }
  }

  async updateDownloadType(downloadType: unknown) {
    await invoke("update_download_type", { downloadType });
    if (this.isServerAvailable()) {
      try {
        await apiClient.put("/download-types", downloadType);
      } catch (error) {
        console.warn("[DataService] Failed to sync download type update to server:", error);
      }
    }
  }

  async deleteDownloadType(name: string) {
    await invoke("delete_download_type", { name });
    if (this.isServerAvailable()) {
      try {
        await apiClient.delete(`/download-types/${name}`);
      } catch (error) {
        console.warn("[DataService] Failed to sync download type deletion to server:", error);
      }
    }
  }

  async getCustomLanguages() {
    return this.executeWithFallback(
      async () => {
        const result = await apiClient.get("/languages");
        if (result.data) return result.data;
        throw new Error("Server returned no data");
      },
      () => invoke("get_custom_languages")
    );
  }

  async saveCustomLanguage(language: unknown) {
    await invoke("save_custom_language", { language });
    if (this.isServerAvailable()) {
      try {
        await apiClient.post("/languages", language);
      } catch (error) {
        console.warn("[DataService] Failed to sync language to server:", error);
      }
    }
  }

  async deleteCustomLanguage(code: string) {
    await invoke("delete_custom_language", { code });
    if (this.isServerAvailable()) {
      try {
        await apiClient.delete(`/languages/${code}`);
      } catch (error) {
        console.warn("[DataService] Failed to sync language deletion to server:", error);
      }
    }
  }

  async getLogs(limit: number = 100) {
    return this.executeWithFallback(
      async () => {
        const result = await apiClient.get(`/logs?limit=${limit}`);
        if (result.data) return result.data;
        throw new Error("Server returned no data");
      },
      () => invoke("get_logs", { limit })
    );
  }

  async clearLogs() {
    if (this.isServerAvailable()) {
      try {
        await apiClient.delete("/logs");
      } catch {
        // Ignore
      }
    }
    await invoke("clear_logs");
  }

  destroy(): void {
    if (this.networkCheckInterval) {
      clearInterval(this.networkCheckInterval);
      this.networkCheckInterval = null;
    }
    window.removeEventListener("online", () => this.handleOnline());
    window.removeEventListener("offline", () => this.handleOffline());
  }
}

export const dataService = new DataService();
