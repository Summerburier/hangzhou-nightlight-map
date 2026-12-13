<script setup lang="ts">
import Tag from './Tag.vue'

withDefaults(defineProps<{
  label: string
  value?: string | number
  unit?: string
  description?: string
  delta?: string
  trend?: 'up' | 'down'
  size?: 'sm' | 'md' | 'lg'
}>(), { value: '', trend: 'up', size: 'md' })

const valueSize = {
  sm: 'text-xl',
  md: 'text-2xl',
  lg: 'text-3xl',
}
</script>

<template>
  <div class="min-w-0 border border-line border-l-3 border-l-signal bg-surface-raised px-3 py-2.5 text-ink transition-colors hover:border-line-strong">
    <p class="font-tech text-[13px] tracking-label text-ink-secondary uppercase truncate">
      {{ label }}
    </p>
    <p class="mt-1 flex flex-wrap items-baseline gap-x-1.5 gap-y-0.5">
      <span class="min-w-0 font-tech leading-none font-semibold tabular-nums" :class="valueSize[size]">
        <slot>{{ value }}</slot>
      </span>
      <span v-if="unit" class="font-tech text-xs text-ink-secondary">{{ unit }}</span>
      <span v-if="delta && trend === 'down'" class="font-tech text-xs font-bold text-danger tabular-nums">{{ delta }}</span>
      <Tag v-else-if="delta" variant="gain" size="sm" numeric>{{ delta }}</Tag>
    </p>
    <p v-if="description" class="mt-1 text-xs text-ink-secondary truncate">{{ description }}</p>
  </div>
</template>
