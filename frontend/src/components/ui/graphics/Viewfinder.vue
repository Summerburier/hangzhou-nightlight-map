<script setup lang="ts">
withDefaults(defineProps<{
  crosshair?: boolean
  size?: 'sm' | 'md'
  animate?: boolean
  readouts?: { topLeft?: string; topRight?: string; bottomLeft?: string; bottomRight?: string }
}>(), { size: 'sm', animate: false })

const positions = {
  topLeft: 'top-3 left-3',
  topRight: 'top-3 right-3',
  bottomLeft: 'bottom-3 left-3',
  bottomRight: 'right-3 bottom-3',
}
</script>

<template>
  <div
    class="relative [--bracket-offset:0px] [--bracket-width:1.5px]"
    :class="[
      'corner-brackets',
      animate && 'after:animate-bracket-in',
      size === 'md' ? '[--bracket-arm:24px]' : '[--bracket-arm:16px]',
    ]"
  >
    <slot />
    <span
      v-if="crosshair"
      aria-hidden="true"
      class="pointer-events-none absolute top-1/2 left-1/2 -translate-1/2 text-accent-ink"
    >
      <svg class="size-3" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.5">
        <path d="M6 0v12M0 6h12" />
      </svg>
    </span>
    <span
      v-for="(reading, position) in readouts"
      :key="position"
      v-show="reading"
      class="pointer-events-none absolute font-tech text-xs text-ink-secondary tabular-nums"
      :class="positions[position]"
    >
      {{ reading }}
    </span>
  </div>
</template>
