<script setup lang="ts">
withDefaults(defineProps<{ title: string; word?: string; description?: string; level?: 2 | 3 | 4 | 5 | 6 }>(), { level: 2 })
</script>

<template>
  <section class="grid gap-2 border-t-4 border-signal bg-surface-inverse p-5 text-ink-inverse">
    <p v-if="word" class="font-mono text-xs text-signal" aria-hidden="true">{{ word }}</p>
    <component :is="'h' + level" class="text-lg font-bold">{{ title }}</component>
    <p v-if="description" class="text-sm">{{ description }}</p>
    <slot name="action" />
  </section>
</template>
