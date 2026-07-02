import { defineStore } from "pinia";
import { ref } from "vue";

const API_BASE =
  (import.meta as any).env?.VITE_API_BASE_URL || "http://localhost:8080/api";

async function request<T>(endpoint: string, options: RequestInit = {}): Promise<T> {
  const response = await fetch(`${API_BASE}${endpoint}`, {
    ...options,
    headers: { "Content-Type": "application/json", ...options.headers },
  });
  if (!response.ok) {
    const text = await response.text().catch(() => "");
    throw new Error(text || `HTTP ${response.status}`);
  }
  if (response.status === 204) return undefined as T;
  return response.json();
}

export interface ServerApp {
  id: string;
  name: string;
  version: string;
  downloadUrl: string;
  description: string | null;
  iconUrl: string | null;
  fileSize: number | null;
  category: string;
  author: string | null;
  homepageUrl: string | null;
  fileHash: string | null;
  silentArgs: string | null;
  platform: string;
  downloadType: string | null;
  downloadDir: string | null;
  installDir: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface ServerCategory {
  id: string;
  name: string;
  description: string | null;
  color: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface ServerDownloadType {
  name: string;
  description: string | null;
  color: string | null;
  installTool: string | null;
  installArgs: string | null;
}

export interface ServerLog {
  id: number;
  level: string;
  message: string;
  module: string | null;
  createdAt: string;
}

export const useServerStore = defineStore("server", () => {
  const connected = ref(false);
  const loading = ref(false);

  const apps = ref<ServerApp[]>([]);
  async function fetchApps() {
    loading.value = true;
    try { apps.value = await request<ServerApp[]>("/apps"); }
    finally { loading.value = false; }
  }
  async function addApp(app: Partial<ServerApp>) {
    await request("/apps", { method: "POST", body: JSON.stringify(app) });
    await fetchApps();
  }
  async function updateApp(app: Partial<ServerApp>) {
    await request("/apps", { method: "PUT", body: JSON.stringify(app) });
    await fetchApps();
  }
  async function deleteApp(id: string) {
    await request(`/apps/${id}`, { method: "DELETE" });
    await fetchApps();
  }

  const categories = ref<ServerCategory[]>([]);
  async function fetchCategories() {
    categories.value = await request<ServerCategory[]>("/categories");
  }
  async function addCategory(cat: Partial<ServerCategory>) {
    await request("/categories", { method: "POST", body: JSON.stringify(cat) });
    await fetchCategories();
  }
  async function updateCategory(cat: Partial<ServerCategory>) {
    await request("/categories", { method: "PUT", body: JSON.stringify(cat) });
    await fetchCategories();
  }
  async function deleteCategory(id: string) {
    await request(`/categories/${id}`, { method: "DELETE" });
    await fetchCategories();
  }

  const downloadTypes = ref<ServerDownloadType[]>([]);
  async function fetchDownloadTypes() {
    downloadTypes.value = await request<ServerDownloadType[]>("/download-types");
  }
  async function addDownloadType(dt: Partial<ServerDownloadType>) {
    await request("/download-types", { method: "POST", body: JSON.stringify(dt) });
    await fetchDownloadTypes();
  }
  async function deleteDownloadType(name: string) {
    await request(`/download-types/${name}`, { method: "DELETE" });
    await fetchDownloadTypes();
  }

  const logs = ref<ServerLog[]>([]);
  async function fetchLogs(limit = 100) {
    logs.value = await request<ServerLog[]>(`/logs?limit=${limit}`);
  }
  async function clearLogs() {
    await request("/logs", { method: "DELETE" });
    logs.value = [];
  }

  const settings = ref<Record<string, string>>({});
  async function fetchSettings() {
    settings.value = await request<Record<string, string>>("/settings");
  }
  async function updateSettings(data: Record<string, string>) {
    await request("/settings", { method: "PUT", body: JSON.stringify(data) });
    await fetchSettings();
  }

  async function checkConnection(): Promise<boolean> {
    try {
      await request("/settings");
      connected.value = true;
    } catch {
      connected.value = false;
    }
    return connected.value;
  }

  return {
    connected, loading,
    apps, fetchApps, addApp, updateApp, deleteApp,
    categories, fetchCategories, addCategory, updateCategory, deleteCategory,
    downloadTypes, fetchDownloadTypes, addDownloadType, deleteDownloadType,
    logs, fetchLogs, clearLogs,
    settings, fetchSettings, updateSettings,
    checkConnection,
  };
});
