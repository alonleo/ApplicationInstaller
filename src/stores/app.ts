import { defineStore } from "pinia";
import { ref, computed, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useThemeStore } from "./theme";
import { useToastStore } from "./toast";
import { capitalizeName, mergeAppData, stripHashPrefix } from "../utils/format";
import { v4 as uuidv4 } from "uuid";

export interface AppConfig {
  id: string;
  name: string;
  version: string;
  download_url: string;
  description: string | null;
  icon_url: string | null;
  file_size: number | null;
  category: string;
  author: string | null;
  homepage_url: string | null;
  file_hash: string | null;
  silent_args: string | null;
  platform: string;
  download_type: string;
  download_dir?: string | null;
  install_dir?: string | null;
  created_at: string;
  updated_at: string;
}

interface ThemeStoreLike {
  t: (key: string, params?: Record<string, unknown>) => string;
}

// Mapping from database field names to locale keys for export headers/keys
function getExportHeaders(themeStore: ThemeStoreLike): string[] {
  return [
    themeStore.t("dataManage.formAppName"),
    themeStore.t("dataManage.formVersion"),
    themeStore.t("dataManage.formDownloadUrl"),
    themeStore.t("dataManage.formCategory"),
    themeStore.t("dataManage.formPlatform"),
    themeStore.t("dataManage.formDescription"),
    themeStore.t("dataManage.formAuthor"),
    themeStore.t("dataManage.formHomepageUrl"),
    themeStore.t("dataManage.formFileHash"),
    themeStore.t("dataManage.formSilentArgs"),
    themeStore.t("dataManage.formDownloadType"),
    themeStore.t("dataManage.formDownloadDir"),
    themeStore.t("dataManage.formInstallDir"),
    themeStore.t("dataManage.fileSizeColumn"),
  ];
}

// Canonical DB field names corresponding to getExportHeaders order
const EXPORT_FIELD_KEYS: string[] = [
  "name",
  "version",
  "download_url",
  "category",
  "platform",
  "description",
  "author",
  "homepage_url",
  "file_hash",
  "silent_args",
  "download_type",
  "download_dir",
  "install_dir",
  "file_size",
];

// Map app data fields to export fields with localized keys
function appToExportRow(
  app: AppConfig,
  themeStore: ThemeStoreLike,
  selectedFields?: string[],
): Record<string, unknown> {
  const allKeys = getExportHeaders(themeStore);
  const allValues: (string | number | null)[] = [
    app.name,
    app.version,
    app.download_url,
    app.category,
    app.platform || "windows",
    app.description || "",
    app.author || "",
    app.homepage_url || "",
    app.file_hash || "",
    app.silent_args || "",
    app.download_type || "exe",
    app.download_dir || "",
    app.install_dir || "",
    app.file_size != null ? app.file_size : "",
  ];
  // If selectedFields is provided, filter by those field keys
  const filteredIndices = selectedFields
    ? EXPORT_FIELD_KEYS.map((key, i) => ({ key, i }))
        .filter(({ key }) => selectedFields.includes(key))
        .map(({ i }) => i)
    : allKeys.map((_, i) => i);
  const row: Record<string, unknown> = {};
  filteredIndices.forEach((i) => {
    row[allKeys[i]] = allValues[i];
  });
  return row;
}

function appToExportArray(
  app: AppConfig,
  selectedFields?: string[],
): (string | number | null)[] {
  const allValues: (string | number | null)[] = [
    app.name,
    app.version,
    app.download_url,
    app.category,
    app.platform || "windows",
    app.description || "",
    app.author || "",
    app.homepage_url || "",
    app.file_hash || "",
    app.silent_args || "",
    app.download_type || "exe",
    app.download_dir || "",
    app.install_dir || "",
    app.file_size != null ? app.file_size : "",
  ];
  if (selectedFields) {
    return EXPORT_FIELD_KEYS.map((key, i) => ({ key, i }))
      .filter(({ key }) => selectedFields.includes(key))
      .map(({ i }) => allValues[i]);
  }
  return allValues;
}

export const useAppStore = defineStore("app", () => {
  const apps = ref<AppConfig[]>([]);
  const loading = ref<boolean>(false);

  async function fetchApps(): Promise<void> {
    loading.value = true;
    try {
      apps.value = await invoke<AppConfig[]>("get_apps");
    } catch (e) {
      console.error("Failed to fetch apps:", e);
    } finally {
      loading.value = false;
    }
  }

  async function addApp(app: AppConfig): Promise<void> {
    try {
      await invoke("add_app", { app });
      await fetchApps();
    } catch (e) {
      console.error("Failed to add app:", e);
      throw e;
    }
  }

  async function updateApp(app: AppConfig): Promise<void> {
    try {
      await invoke("update_app", { app });
      await fetchApps();
    } catch (e) {
      console.error("Failed to update app:", e);
      throw e;
    }
  }

  async function deleteApp(id: string): Promise<void> {
    try {
      await invoke("delete_app", { id });
      await fetchApps();
    } catch (e) {
      console.error("Failed to delete app:", e);
      throw e;
    }
  }

  async function exportApps(
    filePath: string,
    appIds?: string[],
    selectedFields?: string[],
  ): Promise<void> {
    try {
      const themeStore = useThemeStore() as unknown as ThemeStoreLike;
      const appsToExport =
        appIds && appIds.length > 0
          ? apps.value.filter((a: AppConfig) => appIds.includes(a.id))
          : apps.value;

      // Map apps to objects with localized display name keys (filter fields if selected)
      const localizedApps = appsToExport.map((app: AppConfig) =>
        appToExportRow(app, themeStore, selectedFields),
      );

      const exportData = {
        version: "1.0.0",
        exported_at: new Date().toISOString(),
        apps: localizedApps,
      };
      const json = JSON.stringify(exportData, null, 2);

      if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
        await invoke("write_text_file", { filePath, content: json });
      } else {
        // Browser mode: use file download
        const blob = new Blob([json], { type: "application/json" });
        const url = URL.createObjectURL(blob);
        const a = document.createElement("a");
        a.href = url;
        a.download = "apps-export.json";
        a.click();
        URL.revokeObjectURL(url);
      }
    } catch (e) {
      console.error("Failed to export apps:", e);
      throw e;
    }
  }

  async function exportAppsXlsx(
    filePath: string,
    appIds?: string[],
    selectedFields?: string[],
  ): Promise<void> {
    const XLSX = await import("xlsx");
    const themeStore = useThemeStore() as unknown as ThemeStoreLike;
    const appsToExport =
      appIds && appIds.length > 0
        ? apps.value.filter((a: AppConfig) => appIds.includes(a.id))
        : apps.value;

    // Get all headers, then filter by selected fields if provided
    const allHeaders = getExportHeaders(themeStore);
    let headers = allHeaders;
    let selectedIndices: number[] | null = null;
    if (selectedFields) {
      selectedIndices = EXPORT_FIELD_KEYS.map((key, i) => ({ key, i }))
        .filter(({ key }) => selectedFields.includes(key))
        .map(({ i }) => i);
      headers = selectedIndices.map((i: number) => allHeaders[i]);
    }

    const data = appsToExport.map((app: AppConfig) => {
      const allValues: (string | number | null)[] = [
        app.name,
        app.version,
        app.download_url,
        app.category,
        app.platform || "windows",
        app.description || "",
        app.author || "",
        app.homepage_url || "",
        app.file_hash || "",
        app.silent_args || "",
        app.download_type || "exe",
        app.download_dir || "",
        app.install_dir || "",
        app.file_size != null ? app.file_size : "",
      ];
      return selectedIndices
        ? selectedIndices.map((i: number) => allValues[i])
        : allValues;
    });

    const wb = XLSX.utils.book_new();
    const ws = XLSX.utils.aoa_to_sheet([headers, ...data]);
    // Set column widths
    ws["!cols"] = headers.map(() => ({ wch: 20 }));
    XLSX.utils.book_append_sheet(wb, ws, "Apps");

    const wbArray = XLSX.write(wb, { bookType: "xlsx", type: "array" });

    if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
      // Tauri mode: save via dialog + binary write
      const { save } = await import("@tauri-apps/plugin-dialog");
      const savePath = await save({
        defaultPath: "apps-export.xlsx",
        filters: [{ name: "Excel", extensions: ["xlsx"] }],
      });
      if (!savePath) return;
      // Convert array buffer to base64
      const bytes = new Uint8Array(wbArray);
      let binary = "";
      for (let i = 0; i < bytes.length; i++) {
        binary += String.fromCharCode(bytes[i]);
      }
      const base64 = btoa(binary);
      await invoke("write_binary_file", {
        filePath: savePath,
        contentBase64: base64,
      });
    } else {
      const blob = new Blob([wbArray], {
        type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
      });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "apps-export.xlsx";
      a.click();
      URL.revokeObjectURL(url);
    }
  }

  /**
   * Attempts to find the column index for a given DB field by matching
   * the header row against all known localized headers (zh-CN, en-US, ja-JP)
   * and a keyword-based fallback.
   */
  // Map from any known localized header (lowercased) to the canonical DB field name
  function mapHeaderToField(header: unknown): string | null {
    const KNOWN_HEADERS: Record<string, string[]> = {
      name: [
        "app name",
        "application name",
        "name",
        "应用名称",
        "アプリケーション名",
      ],
      version: ["version", "版本", "版本号", "バージョン"],
      download_url: [
        "download url",
        "download_url",
        "下载url",
        "下载地址",
        "ダウンロードurl",
      ],
      category: ["category", "分类", "カテゴリ"],
      platform: ["platform", "平台", "プラットフォーム"],
      description: ["description", "desc", "描述", "说明", "説明"],
      author: ["author", "作者", "著者"],
      homepage_url: [
        "homepage",
        "homepage url",
        "website",
        "website url",
        "官网url",
        "主页",
        "ウェブサイトurl",
        "ホームページ",
      ],
      file_hash: [
        "file hash",
        "hash",
        "file_hash",
        "sha256",
        "文件校验",
        "文件哈希",
        "ファイルハッシュ",
      ],
      silent_args: [
        "silent install args",
        "silent args",
        "silent_args",
        "静默安装参数",
        "サイレントインストール引数",
      ],
      download_type: [
        "download type",
        "download_type",
        "下载类型",
        "ダウンロードタイプ",
      ],
      file_size: [
        "file size",
        "file_size",
        "size",
        "文件大小",
        "ファイルサイズ",
      ],
    };
    const KEYWORDS: Record<string, string[]> = {
      name: ["name", "app"],
      version: ["version"],
      download_url: ["download", "url"],
      category: ["category"],
      platform: ["platform"],
      description: ["description", "desc"],
      author: ["author"],
      homepage_url: ["homepage", "website"],
      file_hash: ["hash", "sha256"],
      silent_args: ["silent"],
      download_type: ["type"],
      download_dir: ["download", "dir"],
      install_dir: ["install", "dir"],
      file_size: ["size"],
    };

    const key = String(header).toLowerCase().trim();

    // 1. Try exact match against known headers
    for (const [field, aliases] of Object.entries(KNOWN_HEADERS)) {
      if (aliases.includes(key)) return field;
    }

    // 2. Fall back to keyword matching
    for (const [field, kws] of Object.entries(KEYWORDS)) {
      if (kws.some((kw) => key.includes(kw))) return field;
    }

    return null;
  }

  // Map an object with localized display-name keys to one with canonical DB field names
  function mapJsonToDbFields(
    jsonObj: Record<string, unknown>,
  ): Record<string, unknown> {
    const result: Record<string, unknown> = {};
    for (const [key, value] of Object.entries(jsonObj)) {
      const field = mapHeaderToField(key);
      if (field) {
        result[field] = value;
      }
    }
    return result;
  }

  function findColumnIndex(headerRow: unknown[], field: string): number {
    const KNOWN_HEADERS: Record<string, string[]> = {
      name: ["App Name", "Application Name", "应用名称", "アプリケーション名"],
      version: ["Version", "版本", "版本号", "バージョン"],
      download_url: ["Download URL", "下载URL", "下载地址", "ダウンロードURL"],
      category: ["Category", "分类", "カテゴリ"],
      platform: ["Platform", "平台", "プラットフォーム"],
      description: ["Description", "描述", "説明"],
      author: ["Author", "作者"],
      homepage_url: [
        "Homepage",
        "Website URL",
        "Website",
        "官网URL",
        "主页",
        "ウェブサイトURL",
        "ホームページ",
      ],
      file_hash: [
        "File Hash",
        "HASH",
        "文件校验",
        "文件哈希",
        "ファイルハッシュ",
      ],
      silent_args: [
        "Silent Install Args",
        "Silent Args",
        "静默安装参数",
        "サイレントインストール引数",
      ],
      download_type: ["Download Type", "下载类型", "ダウンロードタイプ"],
      download_dir: [
        "Download Directory",
        "Download Dir",
        "下载目录",
        "ダウンロードディレクトリ",
      ],
      install_dir: [
        "Install Directory",
        "Install Dir",
        "安装目录",
        "インストールディレクトリ",
      ],
      file_size: ["File Size", "文件大小", "ファイルサイズ"],
    };
    const KEYWORDS: Record<string, string[]> = {
      name: ["name", "app"],
      version: ["version"],
      download_url: ["url", "download"],
      category: ["category"],
      platform: ["platform"],
      description: ["description", "desc"],
      author: ["author"],
      homepage_url: ["homepage", "website"],
      file_hash: ["hash", "sha256"],
      silent_args: ["silent"],
      download_type: ["type"],
      file_size: ["size"],
    };

    // 1. Try exact match against known headers (case-insensitive)
    const knownHeaders = KNOWN_HEADERS[field] || [];
    const lowerHeaders = knownHeaders.map((h) => h.toLowerCase());
    let idx = headerRow.findIndex((h: unknown) => {
      if (h == null) return false;
      return lowerHeaders.includes(String(h).toLowerCase().trim());
    });
    if (idx !== -1) return idx;

    // 2. Fall back to keyword matching
    const kw = KEYWORDS[field] || [];
    if (kw.length > 0) {
      idx = headerRow.findIndex((h: unknown) => {
        if (h == null) return false;
        const header = String(h).toLowerCase();
        return kw.some((keyword) => header.includes(keyword));
      });
    }
    return idx;
  }

  async function importAppsXlsx(
    filePath: string | ArrayBuffer,
  ): Promise<{ imported: number; updated: number; skipped: number }> {
    const XLSX = await import("xlsx");

    let fileData: Uint8Array | ArrayBuffer;
    if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
      const base64Data: string = await invoke("read_binary_file", { filePath });
      const binaryStr = atob(base64Data);
      const bytes = new Uint8Array(binaryStr.length);
      for (let i = 0; i < binaryStr.length; i++) {
        bytes[i] = binaryStr.charCodeAt(i);
      }
      fileData = bytes;
    } else {
      fileData = filePath as ArrayBuffer; // In browser mode, filePath is an ArrayBuffer
    }

    const wb = XLSX.read(fileData, { type: "array" });
    const ws = wb.Sheets[wb.SheetNames[0]];
    const rows: unknown[][] = XLSX.utils.sheet_to_json(ws, { header: 1 });
    if (rows.length < 2) {
      throw new Error("文件中没有数据");
    }

    // Skip header row, parse data rows
    const headerRow = rows[0];
    const nameIdx = findColumnIndex(headerRow, "name");
    const versionIdx = findColumnIndex(headerRow, "version");
    const urlIdx = findColumnIndex(headerRow, "download_url");
    const categoryIdx = findColumnIndex(headerRow, "category");
    const platformIdx = findColumnIndex(headerRow, "platform");
    const descIdx = findColumnIndex(headerRow, "description");
    const authorIdx = findColumnIndex(headerRow, "author");
    const homepageIdx = findColumnIndex(headerRow, "homepage_url");
    const hashIdx = findColumnIndex(headerRow, "file_hash");
    const silentIdx = findColumnIndex(headerRow, "silent_args");
    const downloadTypeIdx = findColumnIndex(headerRow, "download_type");
    const downloadDirIdx = findColumnIndex(headerRow, "download_dir");
    const installDirIdx = findColumnIndex(headerRow, "install_dir");
    const sizeIdx = findColumnIndex(headerRow, "file_size");

    let imported = 0;
    let updated = 0;

    for (let i = 1; i < rows.length; i++) {
      const row = rows[i];
      const name = (row[nameIdx] as string) || "";
      if (!name) continue;
      const now = new Date().toISOString();
      const app: AppConfig = {
        id: (row[nameIdx + "_id"] as string) || crypto.randomUUID(),
        name: capitalizeName(name),
        version: ((row[versionIdx] as string) || "1.0.0").toString(),
        download_url: (row[urlIdx] as string) || "",
        category: ((row[categoryIdx] as string) || "other").toString(),
        platform: ((row[platformIdx] as string) || "windows").toString(),
        description: row[descIdx] ? String(row[descIdx]) : null,
        author: row[authorIdx] ? String(row[authorIdx]) : null,
        homepage_url: row[homepageIdx] ? String(row[homepageIdx]) : null,
        file_hash: row[hashIdx] ? stripHashPrefix(String(row[hashIdx])) : null,
        silent_args: row[silentIdx] ? String(row[silentIdx]) : null,
        download_type:
          downloadTypeIdx >= 0
            ? ((row[downloadTypeIdx] as string) || "exe").toString()
            : "exe",
        download_dir:
          downloadDirIdx >= 0
            ? ((row[downloadDirIdx] as string) || "").toString()
            : null,
        install_dir:
          installDirIdx >= 0
            ? ((row[installDirIdx] as string) || "").toString()
            : null,
        file_size: row[sizeIdx] ? parseInt(String(row[sizeIdx])) || null : null,
        icon_url: null,
        created_at: now,
        updated_at: now,
      };

      // Auto-detect homepage URL from download URL if not provided
      if (!app.homepage_url && app.download_url) {
        const homepageMatch = app.download_url.match(/^(https?:\/\/[^\/]+)/);
        if (homepageMatch) app.homepage_url = homepageMatch[1];
      }

      // Look up by name: if an app with the same name exists, update it (merge non-empty different fields)
      const existingApp = apps.value.find(
        (a: AppConfig) => a.name.toLowerCase() === app.name.toLowerCase(),
      );
      if (existingApp) {
        app.id = existingApp.id;
        const mergedApp = mergeAppData(
          existingApp as unknown as Record<string, unknown>,
          app as unknown as Record<string, unknown>,
        );
        await invoke("update_app", { app: mergedApp });
        updated++;
      } else {
        await invoke("add_app", { app });
        imported++;
      }
    }

    await fetchApps();
    return { imported, updated, skipped: 0 };
  }

  async function downloadTemplate(
    format: string,
    dirPath?: string,
  ): Promise<void> {
    const themeStore = useThemeStore() as unknown as ThemeStoreLike;
    if (format === "json") {
      const headers = getExportHeaders(themeStore);
      const emptyApp: Record<string, string> = {};
      headers.forEach((h: string) => {
        emptyApp[h] = "";
      });
      const template = {
        version: "1.0.0",
        exported_at: new Date().toISOString(),
        apps: [emptyApp],
      };
      const json = JSON.stringify(template, null, 2);
      if (dirPath) {
        // Save to specified directory via Tauri
        const sep = dirPath.includes("\\") ? "\\" : "/";
        const filePath = dirPath.endsWith(sep)
          ? dirPath + "app-template.json"
          : dirPath + sep + "app-template.json";
        await invoke("write_text_file", { filePath, content: json });
      } else {
        const blob = new Blob([json], { type: "application/json" });
        const url = URL.createObjectURL(blob);
        const a = document.createElement("a");
        a.href = url;
        a.download = "app-template.json";
        a.click();
        URL.revokeObjectURL(url);
      }
    } else {
      const XLSX = await import("xlsx");
      const headers = getExportHeaders(themeStore);
      const sampleRow: (string | number)[] = [
        "Example App",
        "1.0.0",
        "https://example.com/download/app.exe",
        "utility",
        "windows",
        "描述 / Description",
        "作者 / Author",
        "https://example.com",
        "sha256hash...",
        "/S",
        "exe",
        "",
        "",
        "1048576",
      ];
      const ws = XLSX.utils.aoa_to_sheet([headers, sampleRow]);
      ws["!cols"] = headers.map(() => ({ wch: 20 }));
      const wb = XLSX.utils.book_new();
      XLSX.utils.book_append_sheet(wb, ws, "Apps");
      const wbArray = XLSX.write(wb, { bookType: "xlsx", type: "array" });
      if (dirPath) {
        // Save to specified directory via Tauri
        const bytes = new Uint8Array(wbArray);
        let binary = "";
        for (let i = 0; i < bytes.length; i++) {
          binary += String.fromCharCode(bytes[i]);
        }
        const base64 = btoa(binary);
        const sep = dirPath.includes("\\") ? "\\" : "/";
        const filePath = dirPath.endsWith(sep)
          ? dirPath + "app-template.xlsx"
          : dirPath + sep + "app-template.xlsx";
        await invoke("write_binary_file", { filePath, contentBase64: base64 });
      } else {
        const blob = new Blob([wbArray], {
          type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        });
        const url = URL.createObjectURL(blob);
        const a = document.createElement("a");
        a.href = url;
        a.download = "app-template.xlsx";
        a.click();
        URL.revokeObjectURL(url);
      }
    }
  }

  async function importApps(
    filePath: string,
    fileContent?: string,
  ): Promise<{ imported: number; updated: number; skipped: number }> {
    try {
      let json: string;
      if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
        // Tauri mode: read file content on the frontend side
        const content: string = await invoke("read_text_file", { filePath });
        json = content;
      } else {
        // Browser mode: fileContent is the raw text
        json = fileContent as string;
      }

      const data = JSON.parse(json);
      if (!data.apps || !Array.isArray(data.apps)) {
        throw new Error("无效的导入文件格式");
      }

      const now = new Date().toISOString();
      let imported = 0;
      let updated = 0;

      for (const rawApp of data.apps) {
        // Map localized display-name keys to canonical DB field names
        const mapped = mapJsonToDbFields(rawApp as Record<string, unknown>);

        // Build the app config with defaults for missing fields
        const app: AppConfig = {
          id: (mapped.id as string) || crypto.randomUUID(),
          name: capitalizeName((mapped.name as string) || ""),
          version: (mapped.version as string) || "1.0.0",
          download_url: (mapped.download_url as string) || "",
          description: (mapped.description as string) || null,
          icon_url: (mapped.icon_url as string) || null,
          file_size:
            mapped.file_size != null
              ? parseInt(String(mapped.file_size)) || null
              : null,
          category: (mapped.category as string) || "other",
          author: (mapped.author as string) || null,
          homepage_url: (mapped.homepage_url as string) || null,
          file_hash: stripHashPrefix(mapped.file_hash as string) || null,
          silent_args: (mapped.silent_args as string) || null,
          platform: (mapped.platform as string) || "windows",
          download_type: (mapped.download_type as string) || "exe",
          download_dir: (mapped.download_dir as string) || null,
          install_dir: (mapped.install_dir as string) || null,
          created_at: (mapped.created_at as string) || now,
          updated_at: now,
        };

        // Auto-detect homepage URL from download URL if not provided
        if (!app.homepage_url && app.download_url) {
          const homepageMatch = app.download_url.match(/^(https?:\/\/[^\/]+)/);
          if (homepageMatch) app.homepage_url = homepageMatch[1];
        }

        if (!app.name) continue;

        // Look up by name: if an app with the same name exists, update it (merge non-empty different fields)
        const existingApp = apps.value.find(
          (a: AppConfig) => a.name.toLowerCase() === app.name.toLowerCase(),
        );
        if (existingApp) {
          app.id = existingApp.id;
          const mergedApp = mergeAppData(
            existingApp as unknown as Record<string, unknown>,
            app as unknown as Record<string, unknown>,
          );
          await invoke("update_app", { app: mergedApp });
          updated++;
        } else {
          await invoke("add_app", { app });
          imported++;
        }
      }

      await fetchApps();
      return { imported, updated, skipped: 0 };
    } catch (e) {
      console.error("Failed to import apps:", e);
      throw e;
    }
  }

  return {
    apps,
    loading,
    fetchApps,
    addApp,
    updateApp,
    deleteApp,
    exportApps,
    exportAppsXlsx,
    importApps,
    importAppsXlsx,
    downloadTemplate,
  };
});
