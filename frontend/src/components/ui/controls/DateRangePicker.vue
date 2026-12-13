<script setup lang="ts">
import DatePicker from './DatePicker.vue'

defineProps<{ label: string; min?: string; max?: string; disabled?: boolean }>()
const value = defineModel<{ start: string; end: string }>({ default: () => ({ start: '', end: '' }) })
</script>

<template>
  <div class="flex flex-wrap items-center gap-2" role="group" :aria-label="label">
    <DatePicker :model-value="value.start" label="开始日期" :min="min" :max="value.end || max" :disabled="disabled" @update:model-value="value = { ...value, start: $event }" />
    <span aria-hidden="true">至</span>
    <DatePicker :model-value="value.end" label="结束日期" :min="value.start || min" :max="max" :disabled="disabled" @update:model-value="value = { ...value, end: $event }" />
  </div>
</template>
