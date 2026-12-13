<script setup lang="ts">
withDefaults(defineProps<{ size?: 'sm' | 'md' }>(), { size: 'sm' })
</script>

<template>
  <kbd
    class="inline-grid place-items-center bg-surface-inverse px-1.5 font-tech text-xs font-medium text-ink-inverse"
    :class="size === 'md' ? 'h-6 min-w-6' : 'h-5 min-w-5'"
  >
    <slot />
  </kbd>
</template>
