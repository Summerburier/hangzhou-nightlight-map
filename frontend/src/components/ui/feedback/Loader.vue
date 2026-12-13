<script setup lang="ts">
import Progress from './Progress.vue'
import Spinner from './Spinner.vue'
withDefaults(defineProps<{ value?: number; open?: boolean; fullscreen?: boolean; label?: string }>(), { open: true, label: '正在加载' })
</script>

<template>
  <div v-if="open" class="grid min-h-32 place-items-center bg-surface-raised p-5 text-ink" :class="{ 'fixed inset-0 z-50': fullscreen }">
    <div class="grid w-full max-w-64 gap-3 text-center">
      <p class="font-bold">{{ label }}</p>
      <slot />
      <Spinner v-if="value === undefined" :label="label" />
      <Progress v-else :value="value" :label="label" show-value />
    </div>
  </div>
</template>
