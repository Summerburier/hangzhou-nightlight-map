<script setup lang="ts">
defineProps<{ label: string }>()
</script>

<template>
  <div class="flex items-baseline justify-between gap-4 border-b border-line py-2 text-sm last:border-b-0">
    <dt class="text-ink-secondary">{{ label }} <slot name="unit" /></dt>
    <dd class="m-0 text-right font-tech text-sm font-bold text-ink tabular-nums"><slot /></dd>
  </div>
</template>
