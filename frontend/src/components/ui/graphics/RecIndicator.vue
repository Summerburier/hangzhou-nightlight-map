<script setup lang="ts">
withDefaults(defineProps<{ label?: string; blink?: boolean }>(), { label: 'REC' })
</script>

<template>
  <span class="inline-flex items-center gap-1.5 font-mono text-xs font-bold">
    <span class="size-1.5 bg-red-600" :class="{ 'animate-pulse motion-reduce:animate-none': blink }" aria-hidden="true"></span>{{ label }}
  </span>
</template>
