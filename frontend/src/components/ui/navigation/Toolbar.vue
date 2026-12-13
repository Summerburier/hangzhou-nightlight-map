<script setup lang="ts">
defineProps<{ label: string }>()
</script>

<template>
  <div class="flex min-w-0 flex-wrap items-center justify-between gap-2 border-y border-rule bg-surface-raised px-3 py-2" role="group" :aria-label="label"><slot /></div>
</template>
