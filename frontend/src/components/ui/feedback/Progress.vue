<script setup lang="ts">
withDefaults(defineProps<{ value?: number; max?: number; label: string; showValue?: boolean }>(), { max: 100 })
</script>

<template>
  <div class="grid gap-1">
    <div v-if="showValue" class="flex justify-between text-xs text-ink-muted" aria-hidden="true">
      <span>{{ label }}</span>
      <span v-if="value !== undefined" class="font-mono">{{ Math.round(Math.max(0, Math.min(value / Math.max(1, max), 1)) * 100) }}%</span>
    </div>
    <progress class="h-2 w-full accent-signal" :value="value" :max="max" :aria-label="label"></progress>
  </div>
</template>
