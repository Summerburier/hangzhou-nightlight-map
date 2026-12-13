<script setup lang="ts">
defineProps<{ title: string; start: string; end: string; variant?: 'banner' | 'system' }>()
</script>

<template>
  <div class="truncate px-1.5 text-xs leading-7" :class="variant === 'system' ? 'bg-surface-inverse text-ink-inverse' : 'bg-signal text-ink'" :title="`${title}，${start} 至 ${end}`">
    <slot>{{ title }}</slot>
  </div>
</template>
