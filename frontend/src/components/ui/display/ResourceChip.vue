<script setup lang="ts">
defineProps<{ label: string; value: number | string }>()
</script>

<template>
  <span class="inline-flex min-h-7 items-center gap-2 border border-rule bg-surface-raised px-2 text-xs">
    <slot name="icon" /><span>{{ label }}</span><strong class="font-mono">{{ value }}</strong>
  </span>
</template>
