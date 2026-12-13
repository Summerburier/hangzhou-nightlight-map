<script setup lang="ts">
import { onUnmounted, ref, watch } from 'vue'

const props = withDefaults(defineProps<{
  value: number
  animate?: boolean
  format?: (value: number) => string
}>(), { animate: true })

const number = ref(props.value)
let frame: number | undefined

const fmt = (val: number) => props.format ? props.format(val) : String(Number(val.toFixed(2)))

watch(() => props.value, (target) => {
  if (frame !== undefined) cancelAnimationFrame(frame)
  if (typeof window === 'undefined' || !props.animate || window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    number.value = target
    return
  }
  const start = number.value
  const started = performance.now()
  const update = (now: number) => {
    const progress = Math.min(1, (now - started) / 360)
    const eased = 1 - (1 - progress) ** 3
    number.value = progress >= 1 ? target : start + (target - start) * eased
    frame = progress < 1 ? requestAnimationFrame(update) : undefined
  }
  frame = requestAnimationFrame(update)
})

onUnmounted(() => {
  if (frame !== undefined) cancelAnimationFrame(frame)
})
</script>

<template>
  <span class="relative inline-block font-tech tabular-nums">
    <span class="sr-only">{{ fmt(value) }}</span>
    <span aria-hidden="true">{{ fmt(number) }}</span>
  </span>
</template>
