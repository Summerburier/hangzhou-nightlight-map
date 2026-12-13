<script setup lang="ts">
withDefaults(defineProps<{
  orientation?: 'horizontal' | 'vertical'
  align?: 'start' | 'end' | 'between'
  gap?: 'none' | 'sm' | 'md'
}>(), { orientation: 'horizontal', align: 'start', gap: 'sm' })
</script>

<template>
  <div
    role="group"
    class="flex"
    :class="[
      orientation === 'vertical' ? 'flex-col' : 'flex-wrap',
      { start: 'justify-start', end: 'justify-end', between: 'justify-between' }[align],
      { none: 'gap-0', sm: 'gap-2', md: 'gap-3' }[gap],
    ]"
  ><slot /></div>
</template>
