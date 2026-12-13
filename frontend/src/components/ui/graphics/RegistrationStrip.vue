<script setup lang="ts">
withDefaults(defineProps<{ orientation?: 'horizontal' | 'vertical'; rule?: boolean }>(), { orientation: 'horizontal', rule: true })
</script>

<template>
  <div class="flex items-center gap-1 text-ink-muted" :class="orientation === 'vertical' ? 'flex-col' : 'flex-row'" aria-hidden="true">
    <span class="font-mono leading-none">+</span>
    <span v-for="index in 3" :key="index" class="size-1 bg-current"></span>
    <span v-if="rule" class="bg-current" :class="orientation === 'vertical' ? 'h-6 w-px' : 'h-px w-6'"></span>
  </div>
</template>
