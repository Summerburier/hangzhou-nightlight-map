<script setup lang="ts">
import { computed } from 'vue'
const props = withDefaults(defineProps<{ value: number; max?: number; label: string }>(), { max: 100 })
const percentage = computed(() => Math.max(0, Math.min(props.value / Math.max(1, props.max), 1)) * 100)
</script>

<template>
  <div role="progressbar" :aria-label="label" :aria-valuenow="Math.round(percentage)" class="grid size-14 place-items-center rounded-full" :style="{ background: `conic-gradient(var(--color-signal) ${percentage}%, var(--color-rule) 0)` }">
    <span class="grid size-11 place-items-center rounded-full bg-surface-raised font-mono text-xs font-bold" aria-hidden="true">{{ Math.round(percentage) }}%</span>
  </div>
</template>
