<script setup lang="ts">
defineProps<{ title: string; description?: string }>()
</script>

<template>
  <header class="flex flex-wrap items-start justify-between gap-3 border-b border-rule py-4">
    <div class="grid gap-2">
      <slot name="back" />
      <h1 class="text-2xl font-bold">{{ title }}</h1>
      <p v-if="description" class="text-sm text-ink-muted">{{ description }}</p>
    </div>
    <slot name="actions" />
  </header>
</template>
