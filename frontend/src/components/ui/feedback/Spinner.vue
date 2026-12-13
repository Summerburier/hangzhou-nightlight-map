<script setup lang="ts">
withDefaults(defineProps<{ label?: string }>(), { label: '加载中' })
</script>

<template>
  <span class="inline-grid place-items-center" role="status" :aria-label="label">
    <span class="size-4 animate-spin rounded-full border-2 border-ink border-r-transparent motion-reduce:animate-none" aria-hidden="true"></span>
  </span>
</template>
