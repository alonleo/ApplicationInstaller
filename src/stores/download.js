import { defineStore } from "pinia";
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useToastStore } from "./toast";
import { useThemeStore } from "./theme";

/**
 * Map DB error_message to error_msg for frontend display consistency.
 * The DB stores it as error_message but the frontend uses error_msg.
 */
function normalizeTask(task) {
  if (task.error_message && !task.error_msg) {
    task.error_msg = task.error_message;
  }
  return task;
}

export const useDownloadStore = defineStore("download", () => {
  // --- Download state ---
  const tasks = ref([]);
  const loading = ref(false);

  let unlisten = null;
  const lastUpdateTime = {};
  let listenerPromise = null;

  // --- Install state ---
  const pendingApps = ref([]);
  const installedApps = ref([]);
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
        unlisten = await listen("download-progress", (event) => {
          const progress = event.payload;

          // Skip throttle for completed/failed events so we never miss the final state
          if (progress.status === "completed" || progress.status === "failed") {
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
      await listenerPromise;
    }
  }

  /** Status values that are considered "final" — never downgrade from these. */
  const FINAL_STATUSES = new Set(["completed", "failed", "cancelled"]);

  function applyProgressUpdate(progress) {
    const index = tasks.value.findIndex((t) => t.id === progress.task_id);
    if (index !== -1) {
      const current = tasks.value[index];
      // Never downgrade from a final status (e.g., "completed" back to "downloading")
      if (FINAL_STATUSES.has(current.status)) {
        return;
      }
      current.downloaded_size = Number(progress.downloaded) || 0;
      current.file_size = Number(progress.total) || 0;
      current.status = progress.status;
      current.speed = progress.speed;
      if (progress.error_msg) {
        current.error_msg = progress.error_msg;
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
          const errMsg =
            progress.error_msg || current.error_msg || "Unknown error";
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
      const dbTasks = await invoke("get_download_tasks");

      // Merge DB data with in-memory progress to avoid overwriting
      // real-time progress from the event listener with stale DB data.
      // For active/paused tasks, preserve downloaded_size, file_size,
      // and speed from the event listener so the progress bar doesn't
      // jump back to 0 on refresh.
      const currentTasks = tasks.value;
      tasks.value = dbTasks.map((dbTask) => {
        const normalized = normalizeTask({ ...dbTask });
        const currentTask = currentTasks.find((t) => t.id === normalized.id);
        if (
          currentTask &&
          (currentTask.status === "downloading" ||
            currentTask.status === "paused")
        ) {
          return {
            ...normalized,
            downloaded_size: currentTask.downloaded_size,
            file_size: currentTask.file_size,
            speed: currentTask.speed,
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

  async function startDownload(appId, url, fileName) {
    // Ensure the event listener is set up before we start the download,
    // so no progress events are missed
    await ensureListenerReady();
    try {
      const task = await invoke("start_download", { appId, url, fileName });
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

  async function pauseDownload(taskId) {
    try {
      await invoke("pause_download", { taskId });
    } catch (e) {
      console.error("Failed to pause download:", e);
      throw e;
    }
  }

  async function resumeDownload(taskId) {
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
      const dbTasks = await invoke("get_download_tasks");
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

  async function cancelDownload(taskId) {
    try {
      await invoke("cancel_download", { taskId });
      await fetchTasks();
    } catch (e) {
      console.error("Failed to cancel download:", e);
      throw e;
    }
  }

  // ===================================================================
  // Install methods
  // ===================================================================

  async function fetchPendingApps() {
    loading.value = true;
    try {
      pendingApps.value = await invoke("get_pending_installable_apps");
    } catch (e) {
      console.error("Failed to fetch pending apps:", e);
    } finally {
      loading.value = false;
    }
  }

  async function refreshPendingApps() {
    loading.value = true;
    try {
      pendingApps.value = await invoke("refresh_installable_apps");
    } catch (e) {
      console.error("Failed to refresh pending apps:", e);
      throw e;
    } finally {
      loading.value = false;
    }
  }

  async function fetchInstalledApps() {
    try {
      installedApps.value = await invoke("get_installed_apps");
    } catch (e) {
      console.error("Failed to fetch installed apps:", e);
    }
  }

  function markInstalled(taskId) {
    const app = pendingApps.value.find((a) => a.task_id === taskId);
    if (app) {
      app.installed = true;
    }
  }

  async function installSingle(app, options = {}) {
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

  async function installBatch(apps, options = {}) {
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
  function isCompressedApp(app) {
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
