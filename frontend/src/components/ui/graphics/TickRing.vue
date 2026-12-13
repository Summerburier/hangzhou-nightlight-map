<script setup lang="ts">
import { computed } from 'vue'
const props = withDefaults(defineProps<{ size?: string | number; ticks?: number; spin?: boolean }>(), { size: 96, ticks: 24 })
const angle = computed(() => 360 / Math.max(4, props.ticks))
</script>

<template>
  <div class="relative grid place-items-center" :style="{ width: typeof size === 'number' ? size + 'px' : size, aspectRatio: '1' }">
    <div
      class="pointer-events-none absolute inset-0 rounded-full [mask-image:radial-gradient(transparent_63%,black_65%_70%,transparent_72%)]" :class="{ 'animate-spin motion-reduce:animate-none': spin }"
      :style="{ background: `repeating-conic-gradient(currentColor 0deg ${angle / 3}deg, transparent ${angle / 3}deg ${angle}deg)` }" aria-hidden="true"
    ></div>
    <slot />
  </div>
</template>
