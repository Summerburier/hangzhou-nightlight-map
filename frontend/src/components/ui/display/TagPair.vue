<script setup lang="ts">
defineProps<{ label: string; value?: string | number; numeric?: boolean }>()
</script>

<template>
  <span class="inline-flex items-stretch text-xs font-medium leading-none">
    <span class="inline-flex items-center bg-surface-inverse px-2 py-1 text-ink-inverse">{{ label }}</span>
    <span
      class="inline-flex items-center bg-surface-sunken px-2 py-1 text-ink"
      :class="numeric && 'font-tech font-bold tabular-nums'"
    >
      <slot>{{ value }}</slot>
    </span>
  </span>
</template>
