<script setup lang="ts">
withDefaults(defineProps<{ variant?: 'dots' | 'grid' | 'contour' }>(), { variant: 'dots' })

const patterns = {
  dots: 'dot-grid',
  grid: 'blueprint-grid',
  contour: 'contour',
}
</script>

<template>
  <div class="pointer-events-none absolute inset-0" :data-variant="variant" :class="patterns[variant]" aria-hidden="true"></div>
</template>
