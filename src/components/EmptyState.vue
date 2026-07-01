<template>
  <div class="empty-state" :class="{ compact }">
    <div class="empty-state__icon-wrap">
      <slot name="icon">
        <el-icon v-if="icon" :size="iconSize" color="var(--app-text-tertiary)">
          <component :is="icon" />
        </el-icon>
      </slot>
    </div>
    <p v-if="title" class="empty-state__title">{{ title }}</p>
    <p v-if="description" class="empty-state__description">{{ description }}</p>
    <div v-if="$slots.default" class="empty-state__actions">
      <slot />
    </div>
  </div>
</template>

<script setup lang="ts">
import type { Component } from "vue";

defineProps({
  icon: { type: Object as () => Component, default: null },
  title: { type: String, default: "" },
  description: { type: String, default: "" },
  compact: { type: Boolean, default: false },
  iconSize: { type: Number, default: 40 },
});
</script>

<style scoped>
.empty-state {
  text-align: center;
  padding: 64px var(--app-space-xl);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--app-space-sm);
}

.empty-state.compact {
  padding: 40px var(--app-space-lg);
}

.empty-state__icon-wrap {
  width: 72px;
  height: 72px;
  border-radius: var(--app-radius-lg);
  background: var(--el-fill-color-light);
  display: flex;
  align-items: center;
  justify-content: center;
  margin-bottom: var(--app-space-sm);
}

.empty-state.compact .empty-state__icon-wrap {
  width: 56px;
  height: 56px;
}

.empty-state__title {
  margin: 0;
  font-size: 0.9375rem;
  font-weight: 600;
  color: var(--app-text-primary);
  text-wrap: balance;
  max-width: 320px;
}

.empty-state__description {
  margin: 0;
  font-size: 0.8125rem;
  color: var(--app-text-secondary);
  text-wrap: balance;
  max-width: 360px;
  line-height: 1.5;
}

.empty-state__actions {
  margin-top: var(--app-space-md);
}
</style>
