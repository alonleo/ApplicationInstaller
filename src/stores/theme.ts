import { defineStore } from "pinia";
import { ref, computed, type ComputedRef, type Ref } from "vue";
import zhCnLocale from "element-plus/dist/locale/zh-cn.mjs";
import enLocale from "element-plus/dist/locale/en.mjs";
import jaLocale from "element-plus/dist/locale/ja.mjs";
import { invoke } from "@tauri-apps/api/core";

interface I18nData {
  [key: string]: string | I18nData;
}

interface LocaleOption {
  value: string;
  label: string;
}

interface DbLanguage {
  code: string;
  name: string;
  data: string;
}

interface AppSettings {
  theme?: string;
  language?: string;
  window_width?: string;
  window_height?: string;
  [key: string]: unknown;
}

const MINIMAL_DEFAULTS: Record<string, I18nData> = {
  "zh-CN": {
    sidebar: { home: "首页", operations: "操作", data: "数据", logs: "日志", settings: "设置" },
    common: { close: "关闭", minimize: "最小化", maximize: "最大化" },
  },
  "en-US": {
    sidebar: { home: "Home", operations: "Operations", data: "Data", logs: "Logs", settings: "Settings" },
    common: { close: "Close", minimize: "Minimize", maximize: "Maximize" },
  },
  "ja-JP": {
    sidebar: { home: "ホーム", operations: "操作", data: "データ", logs: "ログ", settings: "設定" },
    common: { close: "閉じる", minimize: "最小化", maximize: "最大化" },
  },
};

// eslint-disable-next-line @typescript-eslint/no-explicit-any
const messages: Record<string, any> = {} as Record<string, any>;

// eslint-disable-next-line @typescript-eslint/no-explicit-any
const localeMap: Record<string, any> = {
  "zh-CN": zhCnLocale,
  "en-US": enLocale,
  "ja-JP": jaLocale,
};

export const useThemeStore = defineStore("theme", () => {
  const currentTheme: Ref<string> = ref<string>("dark");
  const resolvedTheme: Ref<string> = ref<string>("dark");
  const currentLocale: Ref<string> = ref<string>("zh-CN");
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const localeObj = computed<any>(
    () => localeMap[currentLocale.value] || zhCnLocale,
  );
  const customLanguageNames: Ref<Record<string, string>> = ref<Record<string, string>>({});
  const customLanguageCodes: Ref<string[]> = ref<string[]>([]);
  const customLanguagesLoaded: Ref<boolean> = ref<boolean>(false);
  let initialized = false;

  const availableLanguages: ComputedRef<LocaleOption[]> = computed<LocaleOption[]>(() => {
    const list: LocaleOption[] = [];
    for (const code of customLanguageCodes.value) {
      const displayName = customLanguageNames.value[code] || code;
      list.push({ value: code, label: displayName });
    }
    return list;
  });

  function setLocale(lang: string): void {
    if (localeMap[lang] || customLanguageCodes.value.includes(lang)) {
      currentLocale.value = lang;
    }
  }

  function t(key: string, params: Record<string, unknown> = {}): string {
    const msgs: Record<string, unknown> =
      (messages[currentLocale.value] as Record<string, unknown>) ||
      (messages["zh-CN"] as Record<string, unknown>);
    const value: unknown = key
      .split(".")
      .reduce<unknown>(
        (obj, k) =>
          obj && typeof obj === "object"
            ? (obj as Record<string, unknown>)[k]
            : undefined,
        msgs,
      );
    if (value === undefined || value === null) return key;
    if (Object.keys(params).length === 0) return String(value);
    return Object.entries(params).reduce(
      (str, [k, v]) => str.replace(`{${k}}`, String(v)),
      String(value),
    );
  }

  function applyTheme(mode: string): void {
    resolvedTheme.value = mode;
    if (mode === "dark") {
      document.documentElement.classList.add("dark");
    } else {
      document.documentElement.classList.remove("dark");
    }
  }

  function resolveTheme(theme: string): string {
    if (theme === "system") {
      return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
    }
    return theme;
  }

  let systemMediaQuery: MediaQueryList | null = null;
  function listenSystemPreference(): void {
    if (systemMediaQuery) return;
    systemMediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
    systemMediaQuery.addEventListener("change", (e: MediaQueryListEvent) => {
      if (currentTheme.value === "system") {
        applyTheme(e.matches ? "dark" : "light");
      }
    });
  }

  async function loadCustomLanguages(): Promise<void> {
    if (customLanguagesLoaded.value) return;
    await reloadCustomLanguages();
    customLanguagesLoaded.value = true;
  }

  async function loadAndReseedLanguages(): Promise<void> {
    if (customLanguagesLoaded.value) return;
    try {
      const languages: DbLanguage[] | null = await invoke<DbLanguage[] | null>("get_custom_languages");
      customLanguageCodes.value = [];
      customLanguageNames.value = {};
      if (languages && languages.length > 0) {
        for (const lang of languages) {
          try {
            messages[lang.code] = JSON.parse(lang.data);
            customLanguageCodes.value.push(lang.code);
            customLanguageNames.value[lang.code] = lang.name;
          } catch (e) {
            console.warn(`Failed to parse language "${lang.code}":`, e);
          }
        }
      }
      customLanguagesLoaded.value = true;
    } catch (e) {
      console.warn("Failed to load languages from DB:", e);
      customLanguagesLoaded.value = true;
    }
  }

  async function reloadCustomLanguages(): Promise<void> {
    try {
      const languages: DbLanguage[] | null = await invoke<DbLanguage[] | null>("get_custom_languages");
      for (const code of Object.keys(messages)) {
        delete messages[code];
      }
      customLanguageCodes.value = [];
      customLanguageNames.value = {};
      if (languages && languages.length > 0) {
        for (const lang of languages) {
          try {
            messages[lang.code] = JSON.parse(lang.data);
            customLanguageNames.value[lang.code] = lang.name;
            customLanguageCodes.value.push(lang.code);
          } catch (e) {
            console.warn(`Failed to parse language "${lang.code}":`, e);
          }
        }
      }
    } catch (e) {
      console.warn("Failed to load languages:", e);
    }
  }

  function getDefaultTemplate(): Record<string, unknown> {
    return JSON.parse(JSON.stringify(MINIMAL_DEFAULTS["zh-CN"]));
  }

  function detectSystemLanguage(): string {
    const browserLang: string = navigator.language || "en-US";
    if (browserLang.startsWith("zh")) return "zh-CN";
    if (browserLang.startsWith("ja")) return "ja-JP";
    return "en-US";
  }

  function applyDefaults(): void {
    if (initialized) return;
    for (const [code, data] of Object.entries(MINIMAL_DEFAULTS)) {
      messages[code] = JSON.parse(JSON.stringify(data));
    }
    setTheme("dark");
    setLocale("zh-CN");
  }

  async function initTheme(): Promise<void> {
    if (initialized) return;
    const systemLang: string = detectSystemLanguage();
    try {
      const settings: AppSettings = await invoke<AppSettings>("get_settings");
      if (settings.theme) setTheme(settings.theme);
      if (settings.language) setLocale(settings.language);
      if (settings.window_width && settings.window_height) {
        try {
          const { getCurrentWindow, LogicalSize } = await import("@tauri-apps/api/window");
          const appWindow = getCurrentWindow();
          const screenWidth = window.screen?.availWidth || 1920;
          const screenHeight = window.screen?.availHeight || 1080;
          const clampedWidth = Math.min(parseInt(settings.window_width) || 1500, screenWidth);
          const clampedHeight = Math.min(parseInt(settings.window_height) || 1150, screenHeight);
          await appWindow.setSize(new LogicalSize(clampedWidth, clampedHeight));
        } catch {
          // Not in Tauri or API not available
        }
      }
      await loadAndReseedLanguages();
      initialized = true;
      return;
    } catch {
      // Not in Tauri — try localStorage fallback
    }
    try {
      const saved: string | null = localStorage.getItem("app_settings");
      if (saved) {
        const settings: AppSettings = JSON.parse(saved);
        if (settings.theme) setTheme(settings.theme);
        if (settings.language) setLocale(settings.language);
        else setLocale(systemLang);
        initialized = true;
        return;
      }
    } catch {
      // ignore
    }
    initialized = true;
  }

  function setTheme(theme: string): void {
    currentTheme.value = theme;
    const resolved: string = resolveTheme(theme);
    applyTheme(resolved);
    listenSystemPreference();
  }

  function getLanguageData(code: string): Record<string, unknown> | undefined {
    return messages[code];
  }

  return {
    currentTheme,
    resolvedTheme,
    currentLocale,
    localeObj,
    availableLanguages,
    customLanguageNames,
    customLanguageCodes,
    customLanguagesLoaded,
    applyDefaults,
    initTheme,
    setTheme,
    setLocale,
    t,
    loadCustomLanguages,
    reloadCustomLanguages,
    getDefaultTemplate,
    getLanguageData,
  };
});
