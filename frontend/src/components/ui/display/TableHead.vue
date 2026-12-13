<script setup lang="ts">
withDefaults(defineProps<{ variant?: 'band' | 'muted'; sticky?: boolean }>(), { variant: 'band' })
</script>

<template>
  <thead :class="[variant === 'band' ? 'bg-surface-inverse text-ink-inverse' : 'bg-surface text-ink', { 'sticky top-0 z-1': sticky }]"><slot /></thead>
</template>
