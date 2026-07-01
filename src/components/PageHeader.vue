<template>
  <div class="page-header" :class="{ 'page-header--stacked': stacked }">
    <div v-if="$slots.default" class="page-header__main">
      <slot />
    </div>
    <div v-if="$slots.actions" class="page-header__actions">
      <slot name="actions" />
    </div>
    <div v-if="$slots.extra" class="page-header__extra">
      <slot name="extra" />
    </div>
  </div>
</template>

<script setup lang="ts">
defineProps({
  stacked: { type: Boolean, default: true },
});
</script>

<style scoped>
.page-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: var(--app-space-lg);
  gap: var(--app-space-md);
  flex-shrink: 0;
}

.page-header--stacked {
  flex-direction: column;
  align-items: stretch;
}

.page-header__main {
  display: flex;
  align-items: center;
  gap: var(--app-space-sm);
}

.page-header__actions {
  display: flex;
  gap: var(--app-space-sm);
  align-items: center;
  flex-wrap: wrap;
}

.page-header--stacked .page-header__actions {
  width: 100%;
}

.page-header__extra {
  width: 100%;
}

.page-title {
  display: flex;
  align-items: center;
  gap: var(--app-space-sm);
  font-size: 1.0625rem;
  font-weight: 600;
  color: var(--app-text-primary);
  letter-spacing: -0.02em;
}
</style>
