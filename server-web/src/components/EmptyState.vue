<template>
  <div class="empty-state">
    <slot name="icon" />
    <p v-if="title" class="empty-text">{{ title }}</p>
    <slot />
  </div>
</template>

<script setup lang="ts">
defineProps<{ title?: string }>();
</script>

<style scoped>
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: var(--app-space-xl) var(--app-space-lg);
  text-align: center;
  min-height: 200px;
}
.empty-text {
  margin-top: var(--app-space-md);
  font-size: 0.875rem;
  color: var(--app-text-secondary);
}
</style>
