import { defineStore } from "pinia";
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useToastStore } from "./toast";
import { useThemeStore } from "./theme";

export type DownloadErrorType =
  | "network_error"
  | "http_error"
  | "file_error"
  | "stream_error"
  | "hash_mismatch"
  | "timeout"
  | "segment_failed"
  | "merge_failed"
  | "unknown";

export interface DownloadTask {
  id: string;
  app_id: string;
  url: string;
  file_name: string;
  file_size: number;
  downloaded_size: number;
  status: string;
  error_msg?: string;
  error_message?: string;
  error_type?: DownloadErrorType;
  speed?: number;
  created_at: string;
  updated_at: string;
}

export interface PendingApp {
  task_id: string;
  app_id: string;
  app_name: string;
  app_version: string;
  file_name: string;
  file_path: string;
  file_size: number;
  category: string;
  icon_url: string | null;
  silent_args: string | null;
  downloaded_at: string;
  installed: boolean;
}

export interface InstalledApp {
  id: string;
  task_id: string;
  app_id: string;
  app_name: string;
  file_name: string;
  status: string;
  error_message: string | null;
  installed_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface InstallOptions {
  createShortcut?: boolean;
  addToPath?: boolean;
}

interface ProgressEvent {
  task_id: string;
  downloaded: number;
  total: number;
  status: string;
  speed?: number;
  error_msg?: string;
  error_type?: DownloadErrorType;
}

/**
 * Map DB error_message to error_msg for frontend display consistency.
 * The DB stores it as error_message but the frontend uses error_msg.
 */
function normalizeTask(task: DownloadTask): DownloadTask {
  if (task.error_message && !task.error_msg) {
    task.error_msg = task.error_message;
  }
  return task;
}

/**
 * Get user-friendly error message based on error type
 */
export function getErrorTypeMessage(errorType?: DownloadErrorType): string {
  switch (errorType) {
    case "network_error":
      return "网络连接失败，请检查网络设置后重试";
    case "http_error":
      return "服务器响应错误，请稍后重试或更换下载源";
    case "file_error":
      return "文件保存失败，请检查磁盘空间和写入权限";
    case "stream_error":
      return "下载连接中断，请检查网络稳定性后重试";
    case "hash_mismatch":
      return "文件校验失败，下载的文件可能已损坏，请重新下载";
    case "timeout":
      return "下载超时，请检查网络连接后重试";
    case "segment_failed":
      return "部分分片下载失败，请重试或更换下载源";
    case "merge_failed":
      return "文件合并失败，请重新下载";
    case "unknown":
    default:
      return "下载遇到未知错误，请重试";
  }
}

export const useDownloadStore = defineStore("download", () => {
  // --- Download state ---
  const tasks = ref<DownloadTask[]>([]);
  const loading = ref(false);

  let unlisten: (() => void) | null = null;
  const lastUpdateTime: Record<string, number> = {};
  let listenerPromise: Promise<void> | null = null;

  // --- Install state ---
  const pendingApps = ref<PendingApp[]>([]);
  const installedApps = ref<InstalledApp[]>([]);
  const installing = ref(false);

  /**
   * Set up the download-progress event listener.
   * Called eagerly when the store is first used, so that progress
   * events are captured even if the user starts a download from
   * HomeView before the user initiates any downloads.
   */
  function setupListener() {
    if (listenerPromise) return listenerPromise;
    listenerPromise = (async () => {
      try {
        const { listen } = await import("@tauri-apps/api/event");
        unlisten = await listen<ProgressEvent>("download-progress", (event) => {
          const progress = event.payload;

          // Skip throttle for final state events so we never miss them
          if (["completed", "failed", "paused", "cancelled"].includes(progress.status)) {
            return applyProgressUpdate(progress);
          }

          // Throttle UI updates to at most once per 250ms per task
          const now = Date.now();
          if (
            lastUpdateTime[progress.task_id] &&
            now - lastUpdateTime[progress.task_id] < 250
          ) {
            return;
          }
          lastUpdateTime[progress.task_id] = now;
          applyProgressUpdate(progress);
        });
      } catch {
        // Not in Tauri environment — download progress events disabled
      }
    })();
    return listenerPromise;
  }

  /**
   * Ensure the event listener is fully set up before proceeding.
   * Call this before starting a download to avoid missing the first
   * progress events due to async listener registration.
   */
  async function ensureListenerReady() {
    if (listenerPromise) {
      await listenerPromise;
    } else {
      setupListener();
      await listenerPromise!;
    }
  }

  /** Status values that are considered "final" — never downgrade from these. */
  const FINAL_STATUSES = new Set(["completed", "failed", "cancelled", "paused"]);

  function applyProgressUpdate(progress: ProgressEvent) {
    const index = tasks.value.findIndex((t) => t.id === progress.task_id);
    if (index !== -1) {
      const current = tasks.value[index];
      // Never downgrade from a final status (e.g., "completed" back to "downloading")
      if (FINAL_STATUSES.has(current.status)) {
        return;
      }
      const newDownloaded = Number(progress.downloaded) || 0;
      const newTotal = Number(progress.total) || 0;
      const newSpeed = progress.speed;

      // Skip update if nothing actually changed — prevents unnecessary Vue
      // re-renders that cause progress bar animations to flash/restart.
      // This is critical when the backend emits duplicate events during
      // concatenation/verification phases or due to coordinator race windows.
      const hasChanged =
        current.downloaded_size !== newDownloaded ||
        current.file_size !== newTotal ||
        current.status !== progress.status ||
        current.speed !== newSpeed ||
        !!progress.error_msg ||
        !!progress.error_type;
      if (!hasChanged) {
        return;
      }

      current.downloaded_size = newDownloaded;
      current.file_size = newTotal;
      current.status = progress.status;
      current.speed = newSpeed;
      if (progress.error_msg) {
        current.error_msg = progress.error_msg;
      }
      if (progress.error_type) {
        current.error_type = progress.error_type;
      }

      // Show toast notification when a task completes or fails
      if (progress.status === "completed") {
        try {
          const toastStore = useToastStore();
          const themeStore = useThemeStore();
          toastStore.success(
            themeStore.t("download.completedToast", {
              name: current.file_name || "Unknown",
            }),
          );
        } catch {
          // Toast store or theme store not available
        }
      } else if (progress.status === "failed") {
        try {
          const toastStore = useToastStore();
          const themeStore = useThemeStore();
          const errorType = progress.error_type || current.error_type;
          const errMsg = errorType
            ? getErrorTypeMessage(errorType)
            : progress.error_msg || current.error_msg || "Unknown error";
          toastStore.error(
            themeStore.t("download.failedToast", {
              name: current.file_name || "Unknown",
              error: errMsg,
            }),
          );
        } catch {
          // Toast store or theme store not available
        }
      }
    }
  }

  // Set up listener eagerly so progress events are never missed
  setupListener();

  // ===================================================================
  // Download methods
  // ===================================================================

  async function fetchTasks() {
    loading.value = true;
    try {
      const dbTasks = await invoke<DownloadTask[]>("get_download_tasks");

      // Merge DB data with in-memory progress to avoid overwriting
      // real-time progress from the event listener with stale DB data.
      //
      // The event listener drives the in-memory state for all non-pending
      // statuses. The DB update happens asynchronously after each event
      // emission, so there's a race window where fetchTasks could load a
      // stale DB value (e.g. "downloading" after a "completed" event).
      // To prevent the progress bar from flashing back to "downloading"
      // after completion, preserve ALL event-driven statuses.
      const STATUSES_FROM_EVENTS = [
        "downloading",
        "paused",
        "processing",
        "completed",
        "failed",
        "cancelled",
      ];
      const currentTasks = tasks.value;
      tasks.value = dbTasks.map((dbTask) => {
        const normalized = normalizeTask({ ...dbTask });
        const currentTask = currentTasks.find((t) => t.id === normalized.id);
        if (currentTask && STATUSES_FROM_EVENTS.includes(currentTask.status)) {
          return {
            ...normalized,
            downloaded_size: currentTask.downloaded_size,
            file_size: currentTask.file_size,
            speed: currentTask.speed,
            status: currentTask.status,
            error_msg: currentTask.error_msg || normalized.error_msg,
          };
        }
        return normalized;
      });
    } catch (e) {
      console.error("Failed to fetch tasks:", e);
    } finally {
      loading.value = false;
    }
  }

  async function startDownload(appId: string, url: string, fileName: string) {
    // Ensure the event listener is set up before we start the download,
    // so no progress events are missed
    await ensureListenerReady();
    try {
      const task = await invoke<DownloadTask>("start_download", {
        appId,
        url,
        fileName,
      });
      tasks.value.unshift({
        ...task,
        speed: 0,
        downloaded_size: Number(task.downloaded_size) || 0,
        file_size: Number(task.file_size) || 0,
      });
      return task;
    } catch (e) {
      console.error("Failed to start download:", e);
      throw e;
    }
  }

  async function pauseDownload(taskId: string) {
    try {
      await invoke("pause_download", { taskId });
    } catch (e) {
      console.error("Failed to pause download:", e);
      throw e;
    }
  }

  async function resumeDownload(taskId: string) {
    try {
      await invoke("resume_download", { taskId });
    } catch (e) {
      console.error("Failed to resume download:", e);
      throw e;
    }
  }

  /**
   * Refresh task status from DB without overwriting real-time progress.
   * Only updates status and error_msg fields, preserving downloaded_size,
   * file_size, and speed for tasks that are actively being updated by
   * the event listener.
   */
  async function refreshTaskStatus() {
    try {
      const dbTasks = await invoke<DownloadTask[]>("get_download_tasks");
      const currentTasks = tasks.value;
      for (const dbTask of dbTasks) {
        const normalized = normalizeTask({ ...dbTask });
        const index = currentTasks.findIndex((t) => t.id === normalized.id);
        if (index !== -1) {
          currentTasks[index].status = normalized.status;
          currentTasks[index].error_msg =
            currentTasks[index].error_msg || normalized.error_msg;
        } else {
          currentTasks.push(normalized);
        }
      }
    } catch (e) {
      console.error("Failed to refresh task status:", e);
    }
  }

  async function cancelDownload(taskId: string) {
    await invoke("cancel_download", { taskId });
    // Optimistic removal: filter out the deleted task immediately.
    // Avoids a DB round-trip via fetchTasks() which could race with
    // the event listener and bring back deleted tasks as "downloading".
    tasks.value = tasks.value.filter((t) => t.id !== taskId);
  }

  /**
   * Remove a task from the local list without cancelling the download.
   * Used for completed/failed/cancelled tasks to clean up the UI.
   */
  function removeTask(taskId: string) {
    tasks.value = tasks.value.filter((t) => t.id !== taskId);
  }

  // ===================================================================
  // Install methods
  // ===================================================================

  async function fetchPendingApps() {
    loading.value = true;
    try {
      pendingApps.value = await invoke<PendingApp[]>(
        "get_pending_installable_apps",
      );
    } catch (e) {
      console.error("Failed to fetch pending apps:", e);
    } finally {
      loading.value = false;
    }
  }

  async function refreshPendingApps() {
    loading.value = true;
    try {
      pendingApps.value = await invoke<PendingApp[]>(
        "refresh_installable_apps",
      );
    } catch (e) {
      console.error("Failed to refresh pending apps:", e);
      throw e;
    } finally {
      loading.value = false;
    }
  }

  async function fetchInstalledApps() {
    try {
      installedApps.value = await invoke<InstalledApp[]>("get_installed_apps");
    } catch (e) {
      console.error("Failed to fetch installed apps:", e);
    }
  }

  function markInstalled(taskId: string) {
    const app = pendingApps.value.find((a) => a.task_id === taskId);
    if (app) {
      app.installed = true;
    }
  }

  async function installSingle(app: PendingApp, options: InstallOptions = {}) {
    installing.value = true;
    try {
      await invoke("install_app", {
        taskId: app.task_id,
        appId: app.app_id,
        appName: app.app_name,
        fileName: app.file_name,
        silentArgs: app.silent_args || null,
        createShortcut: options.createShortcut || false,
        addToPath: options.addToPath || false,
      });
      markInstalled(app.task_id);
      return true;
    } catch (e) {
      console.error("Failed to install app:", e);
      throw e;
    } finally {
      installing.value = false;
    }
  }

  async function installBatch(
    apps: PendingApp[],
    options: InstallOptions = {},
  ) {
    if (apps.length === 0) return;
    installing.value = true;
    const taskIds = new Set(apps.map((a) => a.task_id));
    try {
      await invoke("install_apps_batch", {
        apps,
        createShortcut: options.createShortcut || false,
        addToPath: options.addToPath || false,
      });
      for (const taskId of taskIds) {
        markInstalled(taskId);
      }
      return true;
    } catch (e) {
      console.error("Failed to install batch:", e);
      throw e;
    } finally {
      installing.value = false;
    }
  }

  // Determine if an app is a compressed file
  function isCompressedApp(app: PendingApp) {
    const name = app.file_name || "";
    const lower = name.toLowerCase();
    return (
      lower.endsWith(".zip") ||
      lower.endsWith(".tar") ||
      lower.endsWith(".tar.gz") ||
      lower.endsWith(".tgz") ||
      lower.endsWith(".gz") ||
      lower.endsWith(".7z") ||
      lower.endsWith(".rar")
    );
  }

  // ===================================================================
  // Shared refresh
  // ===================================================================

  async function refreshAll() {
    await Promise.all([fetchTasks(), fetchPendingApps()]);
  }

  return {
    // Download state
    refreshTaskStatus,
    tasks,
    loading,
    fetchTasks,
    startDownload,
    pauseDownload,
    resumeDownload,
    cancelDownload,
    removeTask,

    // Install state
    pendingApps,
    installedApps,
    installing,
    fetchPendingApps,
    refreshPendingApps,
    fetchInstalledApps,
    installSingle,
    installBatch,
    isCompressedApp,

    // Shared
    refreshAll,
  };
});
