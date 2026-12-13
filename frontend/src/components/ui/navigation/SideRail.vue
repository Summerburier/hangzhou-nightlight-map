<script setup lang="ts">
defineProps<{ label: string; collapsed?: boolean }>()
</script>

<template>
  <nav :aria-label="label" class="grid content-start gap-2 border-r border-rule bg-surface-raised p-2" :class="collapsed ? 'w-14' : 'w-52'">
    <slot name="brand" :collapsed="Boolean(collapsed)" />
    <slot :collapsed="Boolean(collapsed)" />
    <slot name="footer" :collapsed="Boolean(collapsed)" />
  </nav>
</template>
