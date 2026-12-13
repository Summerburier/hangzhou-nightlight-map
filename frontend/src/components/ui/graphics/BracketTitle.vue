<script setup lang="ts">
withDefaults(defineProps<{ level?: 1 | 2 | 3 | 4 | 5 | 6; animate?: boolean }>(), { level: 3, animate: true })
</script>

<template>
  <component :is="'h' + level" class="inline font-bold tracking-wide text-ink">
    <span aria-hidden="true" class="mr-[0.35em] font-medium text-ink-tertiary" :class="animate && 'animate-fade-in'">[</span>
    <span :class="animate && 'animate-fade-in [animation-delay:100ms]'"><slot /></span>
    <span aria-hidden="true" class="ml-[0.35em] font-medium text-ink-tertiary" :class="animate && 'animate-fade-in'">]</span>
  </component>
</template>
