<template>
  <el-dialog
    :model-value="modelValue"
    :title="app ? themeStore.t('home.editApp') : themeStore.t('dataManage.addAppTitle')"
    width="950px"
    top="3vh"
    :close-on-click-modal="false"
    @close="handleClose"
    class="app-dialog app-form-dialog"
  >
    <el-form :model="form" label-position="top" size="small">
      <el-row :gutter="16">
        <el-col :span="12">
          <el-form-item :label="themeStore.t('dataManage.formAppName')" required>
            <el-input v-model="form.name" :placeholder="themeStore.t('dataManage.namePlaceholder')" />
          </el-form-item>
        </el-col>
        <el-col :span="6">
          <el-form-item :label="themeStore.t('dataManage.formVersion')" required>
            <el-input v-model="form.version" :placeholder="themeStore.t('dataManage.versionPlaceholder')" />
          </el-form-item>
        </el-col>
        <el-col :span="6">
          <el-form-item :label="themeStore.t('dataManage.formPlatform')">
            <el-select v-model="form.platform" style="width: 100%">
              <el-option :label="themeStore.t('platform.windows')" value="windows" />
              <el-option :label="themeStore.t('platform.macos')" value="macos" />
              <el-option :label="themeStore.t('platform.linux')" value="linux" />
              <el-option :label="themeStore.t('platform.all')" value="all" />
            </el-select>
          </el-form-item>
        </el-col>
      </el-row>
      <el-row :gutter="16">
        <el-col :span="12">
          <el-form-item :label="themeStore.t('dataManage.formCategory')">
            <el-select v-model="form.category" style="width: 100%" filterable allow-create default-first-option>
              <el-option
                v-for="cat in categoryOptions"
                :key="cat.value"
                :label="cat.label"
                :value="cat.value"
              >
                <span
                  v-if="cat.color"
                  class="el-select-option-color-dot"
                  :style="{ backgroundColor: cat.color }"
                ></span>
                <span>{{ cat.label }}</span>
              </el-option>
            </el-select>
          </el-form-item>
        </el-col>
        <el-col :span="12">
          <el-form-item :label="themeStore.t('dataManage.formAuthor')">
            <el-input v-model="form.author" :placeholder="themeStore.t('dataManage.optional')" />
          </el-form-item>
        </el-col>
      </el-row>
      <el-form-item :label="themeStore.t('dataManage.formDownloadUrl')" required>
        <el-input v-model="form.download_url" :placeholder="themeStore.t('dataManage.urlPlaceholder')" />
      </el-form-item>
      <el-form-item :label="themeStore.t('dataManage.formDescription')">
        <el-input v-model="form.description" type="textarea" :rows="2" :placeholder="themeStore.t('dataManage.descPlaceholder')" />
      </el-form-item>
      <el-row :gutter="16">
        <el-col :span="12">
          <el-form-item :label="themeStore.t('dataManage.formHomepageUrl')">
            <el-input v-model="form.homepage_url" :placeholder="themeStore.t('dataManage.optional')" />
          </el-form-item>
        </el-col>
        <el-col :span="12">
          <el-form-item :label="themeStore.t('dataManage.formFileHash')">
            <el-input v-model="form.file_hash" :placeholder="themeStore.t('dataManage.optional')" @paste="handleHashPaste" />
          </el-form-item>
        </el-col>
      </el-row>
      <el-row :gutter="16">
        <el-col :span="12">
          <el-form-item :label="themeStore.t('dataManage.formIcon')">
            <IconUploader v-model="form.icon_url" />
          </el-form-item>
        </el-col>
        <el-col :span="12">
          <el-form-item :label="themeStore.t('dataManage.formSilentArgs')">
            <el-input v-model="form.silent_args" :placeholder="themeStore.t('dataManage.silentPlaceholder')" />
          </el-form-item>
          <el-form-item :label="themeStore.t('dataManage.formDownloadType')">
            <el-select v-model="form.download_type" style="width: 100%" filterable allow-create default-first-option>
              <el-option
                v-for="dt in downloadTypeOptions"
                :key="dt.name"
                :label="dt.name"
                :value="dt.name"
              >
                <span
                  v-if="dt.color"
                  class="el-select-option-color-dot"
                  :style="{ backgroundColor: dt.color }"
                ></span>
                <span>{{ dt.name }}</span>
              </el-option>
            </el-select>
          </el-form-item>
        </el-col>
      </el-row>
    </el-form>
    <template #footer>
      <el-button @click="handleClose">{{ themeStore.t('common.cancel') }}</el-button>
      <el-button type="primary" :loading="saving" @click="saveApp">
        {{ app ? themeStore.t('common.save') : themeStore.t('common.add') }}
      </el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, reactive, computed, watch, onMounted } from "vue";
import { useAppStore } from "../stores/app";
import { useCategoryStore } from "../stores/category";
import { useDownloadTypeStore } from "../stores/downloadType";
import { useToastStore } from "../stores/toast";
import { useThemeStore } from "../stores/theme";
import { v4 as uuidv4 } from "uuid";
import { capitalizeName, stripHashPrefix } from "../utils/format";
import IconUploader from "./IconUploader.vue";

const props = defineProps({
  modelValue: { type: Boolean, required: true },
  app: { type: Object, default: null },
});

const emit = defineEmits(["update:modelValue", "saved"]);

const appStore = useAppStore();
const categoryStore = useCategoryStore();
const downloadTypeStore = useDownloadTypeStore();
const toastStore = useToastStore();
const themeStore = useThemeStore();

const saving = ref(false);
const exclusionRules = ref("x64,x86,setup,install,installer");
const exclusionCaseSensitive = ref(false);
const removeSpaces = ref(false);

/**
 * Load exclusion rules settings from database or localStorage.
 */
async function loadExclusionSettings() {
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    try {
      const { invoke } = await import("@tauri-apps/api/core");
      const settings = await invoke("get_settings") as Record<string, string>;
      exclusionRules.value = settings.name_exclusion_rules || "x64,x86,setup,install,installer";
      exclusionCaseSensitive.value = !!settings.name_exclusion_case_sensitive;
      removeSpaces.value = !!settings.name_remove_spaces;
    } catch (e) {
      console.warn("Failed to load exclusion settings:", e);
      exclusionRules.value = "x64,x86,setup,install,installer";
      exclusionCaseSensitive.value = false;
      removeSpaces.value = false;
    }
  } else {
    // Browser mode
    try {
      const saved = localStorage.getItem("app_settings");
      if (saved) {
        const settings = JSON.parse(saved);
        exclusionRules.value = settings.name_exclusion_rules || "x64,x86,setup,install,installer";
        exclusionCaseSensitive.value = !!settings.name_exclusion_case_sensitive;
        removeSpaces.value = !!settings.name_remove_spaces;
      }
    } catch {
      exclusionRules.value = "x64,x86,setup,install,installer";
      exclusionCaseSensitive.value = false;
      removeSpaces.value = false;
    }
  }
}

/**
 * Parse version number from a download URL.
 * Looks for semver-like patterns (x.y.z or x.y.z.w) in URL path segments
 * or in the filename (e.g., TortoiseGit-2.19.0.0-64bit.msi → 2.19.0.0).
 */
function parseVersionFromUrl(url) {
  // Try path-segment version first: /1.2.3/ or /1.2.3.4/
  const pathVersionRegex = /\/(\d+\.\d+(?:\.\d+){1,2})\//;
  const m1 = url.match(pathVersionRegex);
  if (m1) return m1[1];

  // Try filename-based version: filename-1.2.3-suffix.ext or filename-1.2.3.4-suffix.ext
  // Look for a dash/underscore followed by a version number in the filename
  const fileVersionRegex = /[\/\\][^\/\\]+[-_](\d+\.\d+(?:\.\d+){1,2})[-_.]/;
  const m2 = url.match(fileVersionRegex);
  if (m2) return m2[1];

  // Try standalone version in filename: /app-1.2.3.ext (version before extension)
  const bareVersionRegex = /[\/\\][^\/\\]*?(\d+\.\d+(?:\.\d+){1,2})\.[a-zA-Z0-9]+$/;
  const m3 = url.match(bareVersionRegex);
  if (m3) return m3[1];

  return null;
}

/**
 * Parse download type (file extension) from a download URL.
 * Extracts the extension from the last path segment.
 */
function parseDownloadTypeFromUrl(url) {
  const filenameMatch = url.match(/\/([^\/?#]+)(?:\?|#|$)/);
  if (filenameMatch) {
    const filename = filenameMatch[1];
    // Handle multi-part extensions like .tar.gz by only taking the last segment
    const extMatch = filename.match(/\.([a-zA-Z0-9]+)$/);
    if (extMatch) return extMatch[1].toLowerCase();
  }
  return null;
}

/**
 * Apply exclusion rules to a raw name string.
 * @param {string} rawName - The raw name
 * @param {string} exclusionStr - Comma-separated exclusion keywords
 * @param {boolean} caseSensitive - Whether to match case
 * @returns {string} - The cleaned name
 */
function applyExclusionRules(rawName, exclusionStr, caseSensitive) {
  if (!exclusionStr || !exclusionStr.trim()) return rawName;

  let result = rawName;
  const rules = exclusionStr
    .split(",")
    .map((r) => r.trim())
    .filter((r) => r.length > 0);

  for (const rule of rules) {
    // Simple string replacement (not regex word boundary)
    // This allows matching within compound words like "PowertoysSetup"
    if (caseSensitive) {
      // Case-sensitive replacement
      let idx = result.indexOf(rule);
      while (idx !== -1) {
        result = result.slice(0, idx) + result.slice(idx + rule.length);
        idx = result.indexOf(rule);
      }
    } else {
      // Case-insensitive replacement using regex
      const escapedRule = rule.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
      const regex = new RegExp(escapedRule, "gi");
      result = result.replace(regex, "");
    }
  }

  // Clean up spaces and separators
  result = result.replace(/[-_]+/g, " ").trim();
  result = result.replace(/\s{2,}/g, " ").trim();

  return result;
}

/**
 * Parse homepage URL from a download URL by extracting the origin.
 * Takes the protocol://host portion (before the third "/").
 *
 * Examples:
 *   https://download.chatboxai.app/releases/Chatbox-1.21.1-Setup.exe
 *   → https://download.chatboxai.app
 */
function parseHomepageUrlFromUrl(url) {
  const match = url.match(/^(https?:\/\/[^\/]+)/);
  return match ? match[1] : null;
}

/**
 * Parse app name from a download URL by extracting the filename,
 * stopping at the version-like digit boundary, then applying exclusion rules.
 *
 * Algorithm:
 * 1. Extract filename after the last "/"
 * 2. Find the first version-like digit boundary (e.g., "-2.3.7" or "2407")
 * 3. Take everything before that boundary as the raw name
 * 4. Apply exclusion rules to remove known suffixes
 * 5. Remove dashes, underscores, spaces, and other separators
 *
 * Examples:
 *   https://example.com/TortoiseGit-2.19.0.0-64bit.msi → TortoiseGit
 *   https://example.com/7z2407-x64.exe → 7z
 *   https://example.com/VSCodeSetup-1.95.0.exe → VSCode
 */
function parseAppNameFromUrl(url, exclusionRules, caseSensitive, removeSpaces) {
  // 1. Extract filename from URL (after the last "/")
  const lastSlash = url.lastIndexOf('/');
  if (lastSlash === -1) return null;
  let filename = url.substring(lastSlash + 1);

  // Remove query string and hash fragment
  const qIdx = filename.indexOf('?');
  const hIdx = filename.indexOf('#');
  let cutoff = filename.length;
  if (qIdx !== -1) cutoff = Math.min(cutoff, qIdx);
  if (hIdx !== -1) cutoff = Math.min(cutoff, hIdx);
  filename = filename.substring(0, cutoff);

  if (!filename) return null;

  // 2. Find the version boundary: where version-like digits start.
  // Matches patterns like "-2.3.7", "-v3.13.1", "_1.0.0", ".3.12.0" or
  // standalone multi-digit runs like "2407" (for names like 7z2407).
  // [a-zA-Z]{0,7} allows up to 7 letters (e.g. "-version2.0") between
  // separator and digits, but is bounded to avoid false matches across
  // dot-separated name segments like "DB.Browser.for.SQLite".
  const versionRegex = /(?:[-_.][a-zA-Z]{0,7}\d+\.\d+|\d{3,})/;
  let versionMatch = filename.match(versionRegex);
  let endIdx = versionMatch ? versionMatch.index : filename.length;

  // If no version boundary found (e.g., "app.exe" has no digits),
  // strip the file extension and retry.
  if (endIdx === filename.length) {
    const extStripped = filename
      .replace(/\.tar\.gz$|\.tar\.bz2$/, '')
      .replace(/\.[a-zA-Z0-9]+$/, '');
    if (extStripped !== filename) {
      filename = extStripped;
      versionMatch = filename.match(versionRegex);
      endIdx = versionMatch ? versionMatch.index : filename.length;
    }
  }

  // 3. Extract the name portion (everything before the version boundary)
  let name = filename.substring(0, endIdx);

  // 4. Apply exclusion rules to remove known suffixes like "x64", "setup", etc.
  name = applyExclusionRules(name, exclusionRules, caseSensitive);

  // 5. Clean up remaining dashes, underscores, dots and extra spaces
  name = name.replace(/[-_.]+/g, ' ').trim();
  name = name.replace(/\s{2,}/g, ' ').trim();

  if (!name) return null;

  // Capitalize first letter
  name = name.charAt(0).toUpperCase() + name.slice(1);

  // Remove all spaces if the toggle is enabled
  if (removeSpaces) {
    name = name.replace(/\s+/g, '');
  }

  return name;
}

const form = reactive({
  name: "",
  version: "",
  download_url: "",
  description: "",
  icon_url: "",
  category: "other",
  author: "",
  homepage_url: "",
  file_hash: "",
  silent_args: "",
  platform: "windows",
  download_type: "exe",
});

/**
 * Watch download_url changes to auto-detect app name, version and download type.
 * Only auto-fills when the target field is empty or at its default value.
 */
watch(
  () => form.download_url,
  (newUrl, oldUrl) => {
    if (!newUrl || newUrl === oldUrl) return;

    // Auto-detect app name if name field is empty or still matches the original
    // app name (user hasn't manually edited it yet)
    const originalName = props.app ? props.app.name : null;
    if (!form.name || form.name === originalName) {
      const detected = parseAppNameFromUrl(newUrl, exclusionRules.value, exclusionCaseSensitive.value, removeSpaces.value);
      if (detected) form.name = detected;
    }

    // Auto-detect version only if version field is empty
    if (!form.version) {
      const detected = parseVersionFromUrl(newUrl);
      if (detected) form.version = detected;
    }

    // Auto-detect download type only if it's the default "exe"
    if (!form.download_type || form.download_type === "exe") {
      const detected = parseDownloadTypeFromUrl(newUrl);
      if (detected) form.download_type = detected;
    }

    // Auto-detect homepage URL only if it's empty
    if (!form.homepage_url) {
      const detected = parseHomepageUrlFromUrl(newUrl);
      if (detected) form.homepage_url = detected;
    }
  }
);

/**
 * Watch file_hash changes to strip algorithm prefixes like "sha256:", "sha1:", etc.
 */
watch(
  () => form.file_hash,
  (newVal, oldVal) => {
    if (!newVal || newVal === oldVal) return;
    // Strip common hash algorithm prefixes (case-insensitive, supports full-width colon)
    const stripped = stripHashPrefix(newVal);
    if (stripped !== newVal) {
      form.file_hash = stripped;
    }
  }
);

/**
 * Handle paste event on file_hash input to strip hash algorithm prefixes immediately.
 * This prevents visual flicker and ensures clean hash values at the point of paste.
 */
function handleHashPaste(event) {
  const clipboardData = event.clipboardData || window.clipboardData;
  if (!clipboardData) return;
  const pastedText = clipboardData.getData("text");
  if (!pastedText) return;
  const cleaned = stripHashPrefix(pastedText);
  if (cleaned !== pastedText) {
    event.preventDefault();
    form.file_hash = cleaned;
  }
}

const categoryOptions = computed(() =>
  categoryStore.categories.map((c) => ({
    value: c.name,
    label: themeStore.t(`category.${c.name}`) !== `category.${c.name}`
      ? themeStore.t(`category.${c.name}`)
      : c.name,
    color: c.color || null,
  }))
);

const downloadTypeOptions = computed(() => downloadTypeStore.types);

function populateForm() {
  if (props.app) {
    // Edit mode: populate from existing app
    Object.assign(form, {
      name: props.app.name,
      version: props.app.version,
      download_url: props.app.download_url,
      description: props.app.description || "",
      icon_url: props.app.icon_url || "",
      category: props.app.category,
      author: props.app.author || "",
      homepage_url: props.app.homepage_url || "",
      file_hash: stripHashPrefix(props.app.file_hash) || "",
      silent_args: props.app.silent_args || "",
      platform: props.app.platform || "windows",
      download_type: props.app.download_type || "exe",
    });
    // Auto-detect homepage URL for existing apps that don't have one
    if (!form.homepage_url && form.download_url) {
      const detected = parseHomepageUrlFromUrl(form.download_url);
      if (detected) form.homepage_url = detected;
    }
  } else {
    // Add mode: reset form
    form.name = "";
    form.version = "";
    form.download_url = "";
    form.description = "";
    form.icon_url = "";
    form.category = "other";
    form.author = "";
    form.homepage_url = "";
    form.file_hash = "";
    form.silent_args = "";
    form.platform = "windows";
    form.download_type = "exe";
  }
}

// When dialog opens, populate the form and load exclusion rules
watch(
  () => props.modelValue,
  (visible) => {
    if (visible) {
      populateForm();
      if (!props.app) {
        loadExclusionSettings();
      }
    }
  }
);

// If the app prop changes while the dialog is visible (e.g., from a different
// source being edited), repopulate the form immediately.
watch(
  () => props.app,
  (newApp) => {
    if (props.modelValue) {
      populateForm();
    }
  },
  { deep: true }
);

function handleClose() {
  emit("update:modelValue", false);
}

async function saveApp() {
  if (!form.name || !form.version || !form.download_url) {
    toastStore.warning(themeStore.t("dataManage.fillRequired"));
    return;
  }

  saving.value = true;
  const now = new Date().toISOString();
  const appData = {
    id: props.app ? props.app.id : uuidv4(),
    name: capitalizeName(form.name),
    version: form.version,
    download_url: form.download_url,
    description: form.description || null,
    icon_url: form.icon_url || null,
    file_size: props.app ? props.app.file_size : null,
    category: form.category,
    author: form.author || null,
    homepage_url: form.homepage_url || null,
    file_hash: stripHashPrefix(form.file_hash) || null,
    silent_args: form.silent_args || null,
    platform: form.platform,
    download_type: form.download_type || "exe",
    created_at: props.app ? props.app.created_at : now,
    updated_at: now,
  };

  try {
    if (props.app) {
      await appStore.updateApp(appData);
      toastStore.success(themeStore.t("dataManage.appUpdated"));
    } else {
      await appStore.addApp(appData);
      toastStore.success(themeStore.t("dataManage.appAdded"));
    }
    emit("saved");
    emit("update:modelValue", false);
  } catch (e) {
    toastStore.error(themeStore.t("common.saveFailed") + ": " + e);
  } finally {
    saving.value = false;
  }
}

onMounted(() => {
  downloadTypeStore.fetchTypes();
  loadExclusionSettings();
});
</script>

<style>
.app-form-dialog.el-dialog .el-dialog__body {
  padding: var(--app-space-lg) var(--app-space-xl) var(--app-space-sm);
  flex: 1;
  overflow-y: auto;
  overflow-x: hidden;
  max-height: 65vh;
}

.app-form-dialog.el-dialog {
  display: flex;
  flex-direction: column;
  max-height: 94vh;
}

.el-select-option-color-dot {
  display: inline-block;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  margin-right: 6px;
  vertical-align: middle;
}

.el-select-dropdown__item .el-select-option-color-dot {
  flex-shrink: 0;
}
</style>
