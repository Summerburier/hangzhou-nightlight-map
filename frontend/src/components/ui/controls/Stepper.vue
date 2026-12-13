<script setup lang="ts">
import { computed } from 'vue'
import IconButton from './IconButton.vue'

const props = withDefaults(defineProps<{ label: string; min?: number; max?: number; step?: number; disabled?: boolean }>(), { step: 1 })
const value = defineModel<number | null>()
const current = computed(() => value.value ?? props.min ?? 0)

function update(next: number) {
  if (!Number.isFinite(next)) return
  const adjusted = Math.min(props.max ?? Infinity, Math.max(props.min ?? -Infinity, next))
  value.value = Number(adjusted.toPrecision(12))
}

function commit(event: Event) {
  const input = event.currentTarget as HTMLInputElement
  if (input.value === '') value.value = null
  else update(input.valueAsNumber)
  input.value = value.value == null ? '' : String(value.value)
}
</script>

<template>
  <div class="flex items-center gap-1">
    <IconButton label="减少" size="sm" :disabled="disabled || current <= (min ?? -Infinity)" @click="update(current - step)">−</IconButton>
    <input
      type="number" :value="value ?? ''" :aria-label="label" :min="min" :max="max" :step="step"
      :disabled="disabled" class="min-h-8 w-24 border border-rule bg-surface-raised px-2 font-mono"
      @change="commit"
    />
    <IconButton label="增加" size="sm" :disabled="disabled || current >= (max ?? Infinity)" @click="update(current + step)">+</IconButton>
  </div>
</template>
