<script setup lang="ts">
defineProps<{ label: string }>()
</script>

<template>
  <div class="flex min-h-9 items-stretch border-b border-rule last:border-b-0">
    <strong class="sticky left-0 z-1 w-28 shrink-0 border-r border-rule bg-surface p-2 text-sm">{{ label }}</strong>
    <slot />
  </div>
</template>
