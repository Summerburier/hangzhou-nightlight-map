<script setup lang="ts">
import type { Legend } from '../../types/map'

defineProps<{ legends: { id: string; name: string; legend: Legend }[] }>()

function interval(min: number | null | undefined, max: number | null | undefined) {
  if (min === undefined && max === undefined) return ''
  if (min == null) return `< ${max}`
  if (max == null) return `≥ ${min}`
  return `${min} – ${max}`
}
</script>

<template>
  <div class="grid gap-3.5" aria-label="动态专题图例">
    <div v-for="entry in legends" :key="entry.id" class="grid gap-2.5 border border-line bg-surface-raised p-3">
      <div class="flex flex-wrap items-baseline justify-between gap-x-2 gap-y-0.5 border-b border-line pb-1.5">
        <strong class="text-lg font-bold text-ink">{{ entry.name }}</strong>
        <span v-if="entry.legend.unit" class="font-tech text-xs whitespace-nowrap text-ink-secondary">{{ entry.legend.unit }}</span>
      </div>
      <ul class="grid list-none gap-1.5 p-0">
        <li
          v-for="item in entry.legend.items"
          :key="item.label"
          class="flex min-h-5 items-center gap-2.5 text-sm text-ink-secondary"
        >
          <span
            class="h-3 w-7 shrink-0 border border-line-strong"
            :class="{ 'bg-[repeating-linear-gradient(135deg,#8a8a8a_0_2px,transparent_2px_4px)]': !item.color }"
            :style="{ backgroundColor: item.color ?? undefined }"
            aria-hidden="true"
          />
          <span class="min-w-0 truncate text-ink">{{ item.label }}</span>
          <span
            v-if="interval(item.min, item.max) && !/^[<≥0-9-]/.test(item.label)"
            class="ml-auto shrink-0 font-tech text-xs text-ink-secondary tabular-nums"
          >
            {{ interval(item.min, item.max) }}
          </span>
        </li>
      </ul>
    </div>
  </div>
</template>
