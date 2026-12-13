<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(defineProps<{
  data: readonly number[]
  variant?: 'line' | 'area'
  tone?: 'info' | 'danger' | 'accent' | 'neutral'
  label?: string
  min?: number
  max?: number
  animate?: boolean
}>(), { variant: 'area', tone: 'accent', animate: true })

const SIZE = 100
const round = (v: number) => Math.round(v * 100) / 100

const path = computed(() => {
  const clean = props.data.filter(Number.isFinite)
  if (clean.length < 2) return null
  const low = Math.min(...clean)
  const high = Math.max(...clean)
  const max = props.max ?? high
  const min = props.min ?? low - (high - low) * 0.28
  const span = max - min
  const pts = clean.map((val, idx) => {
    const x = (idx / (clean.length - 1)) * SIZE
    const ratio = span > 0 ? (val - min) / span : 0.5
    const y = SIZE - Math.min(Math.max(ratio, 0.08), 0.94) * SIZE
    return { x: round(x), y: round(y) }
  })
  const line = `M${pts.map((p) => `${p.x} ${p.y}`).join('L')}`
  return {
    line,
    area: `${line}L${SIZE} ${SIZE}L0 ${SIZE}Z`,
    pts,
  }
})

const areaClass = {
  info: 'fill-data/35',
  danger: 'fill-alert/35',
  accent: 'fill-accent-ink/30',
  neutral: 'fill-ink-secondary/25',
}

const lineClass = {
  info: 'stroke-data',
  danger: 'stroke-alert',
  accent: 'stroke-accent-ink',
  neutral: 'stroke-ink-secondary',
}
</script>

<template>
  <svg
    :viewBox="`0 0 ${SIZE} ${SIZE}`"
    preserveAspectRatio="none"
    :role="label ? 'img' : undefined"
    :aria-label="label"
    :aria-hidden="label ? undefined : 'true'"
    focusable="false"
    class="block h-8 w-full overflow-visible"
    :class="animate && 'animate-wipe-in [animation-duration:var(--duration-slower)] [--wipe-bleed:4px]'"
  >
    <template v-if="path">
      <path v-if="variant === 'area'" :d="path.area" :class="areaClass[tone]" />
      <path
        :d="path.line"
        fill="none"
        stroke-width="1.75"
        stroke-linejoin="miter"
        vector-effect="non-scaling-stroke"
        :class="lineClass[tone]"
      />
    </template>
  </svg>
</template>
