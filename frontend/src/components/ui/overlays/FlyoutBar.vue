<script setup lang="ts">
import Popover from './Popover.vue'

withDefaults(defineProps<{ label?: string; side?: 'left' | 'right' }>(), { side: 'right' })
const open = defineModel<boolean>('open', { default: false })
</script>

<template>
  <Popover v-model:open="open" :label="label" :side="side">
    <template v-if="$slots.trigger" #trigger><slot name="trigger" /></template>
    <div class="flex flex-wrap items-center gap-2" role="group" :aria-label="label"><slot :close="() => { open = false }" /></div>
  </Popover>
</template>
