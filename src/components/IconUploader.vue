<template>
  <div class="icon-uploader">
    <!-- Mode toggle: local image vs URL -->
    <div class="mode-tabs">
      <button
        type="button"
        class="mode-tab"
        :class="{ active: inputMode === 'upload' }"
        @click.prevent="switchMode('upload')"
      >
        <el-icon size="14"><UploadFilled /></el-icon>
        {{ themeStore.t('iconUploader.uploadTab') }}
      </button>
      <button
        type="button"
        class="mode-tab"
        :class="{ active: inputMode === 'url' }"
        @click.prevent="switchMode('url')"
      >
        <el-icon size="14"><Link /></el-icon>
        {{ themeStore.t('iconUploader.urlTab') }}
      </button>
    </div>

    <!-- Drag & drop zone (upload mode) -->
    <div
      v-if="inputMode === 'upload'"
      class="drop-zone"
      :class="{ 'is-dragover': isDragOver, 'has-image': !!modelValue }"
      @dragover.prevent="onDragOver"
      @dragleave.prevent="onDragLeave"
      @drop.prevent="onDrop"
      @click="openFilePicker"
    >
      <!-- Preview when image is set -->
      <img v-if="modelValue && isDataUrl(modelValue)" :src="modelValue" class="preview-img" alt="icon preview" />
      <!-- Placeholder icon when no image -->
      <div v-else class="placeholder-icon">
        <el-icon :size="32" color="var(--el-text-color-secondary)">
          <PictureFilled />
        </el-icon>
        <span class="hint-text">{{ themeStore.t('iconUploader.dropHint') }}</span>
      </div>
      <!-- Clear button -->
      <el-button
        v-if="modelValue && isDataUrl(modelValue)"
        size="small"
        type="danger"
        circle
        class="clear-btn"
        @click.stop="clearIcon"
        :title="themeStore.t('common.clear')"
      >
        <el-icon><Close /></el-icon>
      </el-button>
    </div>

    <!-- URL input (URL mode) -->
    <div v-if="inputMode === 'url'" class="url-wrapper">
      <el-input
        ref="urlInputRef"
        v-model="urlText"
        :placeholder="themeStore.t('iconUploader.urlPlaceholder')"
        size="small"
        clearable
        @clear="clearIcon"
      />
      <!-- Preview when URL is set -->
      <img v-if="modelValue && !isDataUrl(modelValue)" :src="modelValue" class="url-preview" alt="" @error="onPreviewError" />
    </div>

    <!-- Hidden file input -->
    <input
      ref="fileInputRef"
      type="file"
      accept="image/png,image/jpeg,image/gif,image/webp,image/svg+xml"
      style="display: none"
      @change="onFileSelected"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, watch } from "vue";
import { useThemeStore } from "../stores/theme";

const props = defineProps({
  modelValue: { type: String, default: "" },
});

const emit = defineEmits(["update:modelValue"]);

const themeStore = useThemeStore();
const isDragOver = ref(false);
const fileInputRef = ref(null);
const urlInputRef = ref(null);
const urlText = ref("");
const previewError = ref(false);
let isProgrammaticUpdate = false;

// Determine initial mode based on modelValue
const inputMode = ref(initMode());

function initMode() {
  if (!props.modelValue) return "upload";
  return props.modelValue.startsWith("data:image/") ? "upload" : "url";
}

// Watch urlText changes and emit to parent
watch(urlText, (val) => {
  // Skip emit if this change was made programmatically (by switchMode, clearIcon, or
  // the modelValue watcher) to avoid infinite loop: watch emits -> parent re-renders ->
  // modelValue watcher sets urlText -> this watch fires again -> emit -> ...
  if (isProgrammaticUpdate) {
    isProgrammaticUpdate = false;
    return;
  }
  emit("update:modelValue", val || "");
});

// Sync urlText when modelValue changes from parent
watch(
  () => props.modelValue,
  (val) => {
    isProgrammaticUpdate = true;
    if (!val) {
      urlText.value = "";
    } else if (!val.startsWith("data:image/")) {
      urlText.value = val;
    }
  }
);

function isDataUrl(value) {
  return !!value && value.startsWith("data:image/");
}

function switchMode(mode) {
  const prevMode = inputMode.value;
  inputMode.value = mode;

  // Only clear local state when switching modes — don't emit to parent
  // to avoid triggering a parent re-render that could close the dialog
  if (prevMode !== mode) {
    isProgrammaticUpdate = true;
    urlText.value = "";
  }
}

function onDragOver(e) {
  isDragOver.value = true;
  e.dataTransfer.dropEffect = "copy";
}

function onDragLeave() {
  isDragOver.value = false;
}

function onDrop(e) {
  isDragOver.value = false;
  const files = e.dataTransfer.files;
  if (files.length > 0 && files[0].type.startsWith("image/")) {
    readAndSetImage(files[0]);
  }
}

function openFilePicker() {
  fileInputRef.value?.click();
}

function onFileSelected(e) {
  const file = e.target.files?.[0];
  if (file && file.type.startsWith("image/")) {
    readAndSetImage(file);
  }
  e.target.value = "";
}

function readAndSetImage(file) {
  if (file.size > 2 * 1024 * 1024) {
    return;
  }
  const reader = new FileReader();
  reader.onload = () => {
    const dataUrl = reader.result;
    inputMode.value = "upload";
    isProgrammaticUpdate = true;
    urlText.value = "";
    emit("update:modelValue", dataUrl);
  };
  reader.onerror = () => {
    console.error("Failed to read image file");
  };
  reader.readAsDataURL(file);
}

function onPreviewError() {
  previewError.value = true;
}

function clearIcon() {
  isProgrammaticUpdate = true;
  urlText.value = "";
  previewError.value = false;
  emit("update:modelValue", "");
}
</script>

<style scoped>
.icon-uploader {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

/* Mode tabs */
.mode-tabs {
  display: flex;
  gap: 0;
  border: 1px solid var(--app-border);
  border-radius: var(--app-radius-md);
  overflow: hidden;
  align-self: flex-start;
}

.mode-tab {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 6px 14px;
  font-size: 0.8125rem;
  font-weight: 500;
  border: none;
  background: transparent;
  color: var(--app-text-secondary);
  cursor: pointer;
  transition: all 0.2s;
  white-space: nowrap;
}

.mode-tab:hover {
  background-color: var(--el-fill-color-light);
}

.mode-tab.active {
  background-color: var(--app-accent);
  color: #fff;
}

/* Drop zone */
.drop-zone {
  position: relative;
  border: 2px dashed var(--app-border-strong);
  border-radius: var(--app-radius-lg);
  padding: var(--app-space-md);
  text-align: center;
  cursor: pointer;
  transition: border-color 0.2s, background-color 0.2s, box-shadow 0.2s;
  min-height: 80px;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: var(--el-fill-color-lighter);
  overflow: hidden;
}

.drop-zone:hover {
  border-color: var(--app-accent);
  background-color: var(--app-accent-muted);
}

.drop-zone.is-dragover {
  border-color: var(--app-accent);
  background-color: var(--app-accent-muted-strong);
  box-shadow: 0 0 0 3px var(--app-accent-muted);
}

.drop-zone.has-image {
  border-style: solid;
  border-color: var(--app-border);
  padding: var(--app-space-xs);
}

.preview-img {
  max-width: 100%;
  max-height: 64px;
  object-fit: contain;
  border-radius: var(--app-radius-sm);
}

.placeholder-icon {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
}

.hint-text {
  font-size: 0.75rem;
  color: var(--el-text-color-secondary);
  line-height: 1.2;
}

.clear-btn {
  position: absolute;
  top: 2px;
  right: 2px;
  z-index: 1;
}

/* URL mode */
.url-wrapper {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.url-preview {
  max-width: 100%;
  max-height: 48px;
  object-fit: contain;
  border-radius: var(--app-radius-sm);
  border: 1px solid var(--app-border);
  padding: var(--app-space-xs);
  background-color: var(--el-fill-color-lighter);
}
</style>
