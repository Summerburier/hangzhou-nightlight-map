<script setup lang="ts">
withDefaults(defineProps<{ variant?: 'hatch' | 'outline' | 'solid' }>(), { variant: 'hatch' })
const classes = {
  hatch: 'bg-[repeating-linear-gradient(135deg,currentColor_0_1px,transparent_1px_3px)] bg-clip-text [-webkit-text-fill-color:transparent]',
  outline: '[-webkit-text-fill-color:transparent] [-webkit-text-stroke:1px_currentColor]',
  solid: 'opacity-30',
}
</script>

<template>
  <span class="font-mono font-bold" :class="classes[variant]" aria-hidden="true"><slot /></span>
</template>
