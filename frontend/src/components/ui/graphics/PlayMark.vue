<script setup lang="ts">
withDefaults(defineProps<{ size?: 'sm' | 'md' | 'lg' }>(), { size: 'md' })
</script>

<template>
  <span class="inline-grid place-items-center border border-current" :class="{ sm: 'size-6', md: 'size-8', lg: 'size-10' }[size]" aria-hidden="true">▶</span>
</template>
