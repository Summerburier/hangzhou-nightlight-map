<script setup lang="ts">
withDefaults(defineProps<{ label: string; orientation?: 'vertical' | 'horizontal' | 'both' }>(), { orientation: 'vertical' })
const styles = { vertical: 'overflow-y-auto overflow-x-hidden', horizontal: 'overflow-x-auto overflow-y-hidden', both: 'overflow-auto' }
</script>

<template>
  <div class="overscroll-contain" :class="styles[orientation]" role="region" :aria-label="label" tabindex="0"><slot /></div>
</template>
