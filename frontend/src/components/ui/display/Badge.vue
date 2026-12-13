<script setup lang="ts">
withDefaults(defineProps<{ count?: number; max?: number; showZero?: boolean; dot?: boolean; label?: string }>(), { max: 99 })
</script>

<template>
  <span class="relative inline-flex items-center gap-1" :aria-label="label">
    <slot />
    <span v-if="dot" class="size-2 bg-signal ring-1 ring-ink" :aria-hidden="Boolean(label)"></span>
    <span v-else-if="count !== undefined && (count !== 0 || showZero)" class="min-w-5 bg-signal px-1 text-center font-mono text-xs font-bold text-ink" :aria-hidden="Boolean(label)">{{ count > max ? `${max}+` : count }}</span>
  </span>
</template>
