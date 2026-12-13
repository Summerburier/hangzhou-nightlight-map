<script setup lang="ts">
import { computed, inject } from 'vue'
import { segmentGroupKey } from '../context'

const props = defineProps<{ value: string; disabled?: boolean; label?: string }>()
const group = inject(segmentGroupKey, undefined)
const checked = computed(() => group?.value.value === props.value)
const isDisabled = computed(() => props.disabled || group?.disabled.value)
</script>

<template>
  <label
    data-segment
    :data-selected="checked ? '' : undefined"
    class="relative flex min-w-0 items-center justify-center px-2.5 font-medium whitespace-nowrap transition-colors duration-(--duration-fast) ease-standard select-none has-focus-visible:z-1 has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-focus"
    :class="[
      isDisabled ? 'cursor-not-allowed text-ink-disabled' : 'cursor-pointer',
      checked
        ? 'text-ink-inverse'
        : !isDisabled && 'text-ink-secondary hover:bg-ink/5 hover:text-ink',
    ]"
  >
    <input
      type="radio"
      :name="group?.name"
      :value="value"
      :aria-label="label"
      :checked="checked"
      :disabled="isDisabled"
      :required="group?.required.value"
      class="absolute inset-0 size-full cursor-[inherit] appearance-none outline-none"
      @change="group?.select(props.value)"
    />
    <span class="pointer-events-none min-w-0 truncate"><slot /></span>
  </label>
</template>
