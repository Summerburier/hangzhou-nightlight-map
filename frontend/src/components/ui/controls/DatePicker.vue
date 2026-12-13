<script setup lang="ts">
defineProps<{ label: string; min?: string; max?: string; disabled?: boolean; required?: boolean }>()
const value = defineModel<string>({ default: '' })
</script>

<template>
  <input v-model="value" type="date" class="min-h-10 border border-rule bg-surface-raised px-3 font-mono text-sm disabled:opacity-50" :aria-label="label" :min="min" :max="max" :disabled="disabled" :required="required" />
</template>
