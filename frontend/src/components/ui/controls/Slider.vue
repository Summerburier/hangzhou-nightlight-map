<script setup lang="ts">
import { computed } from 'vue'
import { SliderRange, SliderRoot, SliderThumb, SliderTrack } from 'reka-ui'

const props = withDefaults(defineProps<{
  label: string
  min?: number
  max?: number
  step?: number
  size?: 'sm' | 'md'
  disabled?: boolean
  showValue?: boolean
  range?: boolean
  thumbLabels?: readonly [string, string]
  minStepsBetweenValues?: number
  marks?: readonly { value: number; label?: string }[]
}>(), { min: 0, max: 100, step: 1, size: 'sm' })

type Value = number | [number, number]
const value = defineModel<Value>()
const emit = defineEmits<{ commit: [value: Value] }>()
const dual = computed(() => props.range || Array.isArray(value.value))
const values = computed(() => Array.isArray(value.value)
  ? [...value.value]
  : dual.value ? [value.value ?? props.min, props.max] : [value.value ?? props.min])

function normalize(vals: number[]): Value {
  return dual.value ? [vals[0] ?? props.min, vals[1] ?? props.max] : vals[0] ?? props.min
}

function markLeft(val: number) {
  const ratio = (val - props.min) / Math.max(1, props.max - props.min)
  return `calc(6px + (100% - 12px) * ${ratio})`
}
</script>

<template>
  <div class="flex w-full items-start gap-3 text-ink">
    <div class="min-w-0 flex-1">
      <SliderRoot
        :model-value="values"
        :min="min"
        :max="max"
        :step="step"
        :disabled="disabled"
        :min-steps-between-thumbs="minStepsBetweenValues"
        class="relative flex w-full touch-none items-center px-1.5 select-none data-[disabled]:cursor-not-allowed data-[disabled]:opacity-50"
        :class="size === 'md' ? 'h-10' : 'h-8'"
        @update:model-value="(next) => { if (next) value = normalize(next) }"
        @value-commit="emit('commit', normalize($event))"
      >
        <SliderTrack class="relative h-1 w-full grow bg-line">
          <SliderRange class="absolute h-full bg-action" />
        </SliderTrack>
        <SliderThumb
          v-for="index in dual ? 2 : 1"
          :key="index"
          :aria-label="dual ? thumbLabels?.[index - 1] ?? (index === 1 ? label + '下限' : label + '上限') : label"
          class="group relative block h-5 w-3 cursor-ew-resize bg-surface-inverse shadow-[0_0_0_2px_var(--ef-surface)] before:absolute before:-inset-x-3.5 before:-inset-y-2.5 before:content-[''] after:absolute after:inset-y-1 after:left-1/2 after:w-0.5 after:-translate-x-1/2 after:bg-accent-ink-inverse after:opacity-0 after:transition-opacity after:duration-(--duration-fast) after:content-[''] active:after:opacity-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus data-[disabled]:bg-ink-disabled"
        />
      </SliderRoot>

      <div v-if="marks?.length" aria-hidden="true" class="relative h-5 text-[11px]">
        <span
          v-for="mark in marks"
          :key="mark.value"
          :style="{ left: markLeft(mark.value) }"
          class="absolute top-0 flex flex-col gap-0.5 whitespace-nowrap font-tech text-ink-secondary tabular-nums before:h-1.5 before:w-px before:bg-line-strong before:content-['']"
          :class="mark.value <= min ? 'items-start' : mark.value >= max ? '-translate-x-full items-end' : '-translate-x-1/2 items-center'"
        >
          {{ mark.label ?? mark.value }}
        </span>
      </div>
    </div>

    <output
      v-if="showValue"
      class="flex shrink-0 items-center justify-end font-tech text-xs font-bold text-ink tabular-nums"
      :class="size === 'md' ? 'h-10' : 'h-8'"
    >
      {{ values.join(' – ') }}
    </output>
  </div>
</template>
