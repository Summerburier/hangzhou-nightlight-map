<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(defineProps<{
  variant?: 'solid' | 'outline' | 'inverse' | 'muted' | 'accent' | 'gain'
  /** 兼容旧版 tone 参数 */
  tone?: 'neutral' | 'signal' | 'success' | 'warning' | 'danger'
  size?: 'sm' | 'md'
  numeric?: boolean
  marked?: boolean
}>(), { size: 'md' })

const resolved = computed(() => {
  if (props.variant) return props.variant
  if (props.tone === 'signal') return 'accent'
  if (props.tone === 'success') return 'gain'
  if (props.tone === 'neutral') return 'outline'
  return 'solid'
})

const sizeClass = {
  sm: 'h-5 px-1.5 text-xs',
  md: 'h-7 px-2.5 text-sm',
}

const variantClass = {
  solid: 'rounded-xs bg-control text-on-control',
  outline: 'border border-line-strong bg-surface text-ink',
  inverse: 'bg-surface-inverse text-ink-inverse',
  muted: 'bg-surface-sunken text-ink',
  accent: 'bg-action text-on-action',
  gain: 'bg-gain text-neutral-900',
}

const toneOverride = computed(() => {
  if (props.variant) return ''
  if (props.tone === 'warning') return 'border border-warning/50 bg-surface-raised text-warning'
  if (props.tone === 'danger') return 'border border-danger/50 bg-surface-raised text-danger'
  return ''
})
</script>

<template>
  <span
    :data-variant="resolved"
    :data-marked="marked ? '' : undefined"
    class="inline-flex shrink-0 items-center gap-1 font-medium leading-none whitespace-nowrap"
    :class="[
      sizeClass[size],
      toneOverride || variantClass[resolved],
      numeric && 'font-tech font-bold tabular-nums',
      marked && 'relative before:absolute before:top-0 before:left-0 before:size-1.5 before:bg-alert before:content-[\'\'] before:[clip-path:polygon(0_0,100%_0,0_100%)]',
    ]"
  >
    <slot />
  </span>
</template>
