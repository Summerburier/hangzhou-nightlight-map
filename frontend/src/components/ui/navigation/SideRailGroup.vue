<script setup lang="ts">
defineProps<{ label?: string; collapsed?: boolean }>()
</script>

<template>
  <div role="group" :aria-label="label" class="grid gap-1 border-t border-rule pt-2">
    <p v-if="label && !collapsed" class="text-xs text-ink-muted">{{ label }}</p>
    <slot />
  </div>
</template>
