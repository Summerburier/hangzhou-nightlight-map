<script setup lang="ts">
withDefaults(defineProps<{ size?: 'sm' | 'md' }>(), { size: 'md' })
</script>

<template>
  <div class="bg-[repeating-linear-gradient(135deg,var(--color-signal)_0_6px,var(--color-ink)_6px_12px)]" :class="size === 'sm' ? 'h-1.5' : 'h-3'" aria-hidden="true"></div>
</template>
