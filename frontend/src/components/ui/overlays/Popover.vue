<script setup lang="ts">
import { PopoverContent, PopoverPortal, PopoverRoot, PopoverTrigger } from 'reka-ui'
import Button from '../controls/Button.vue'

withDefaults(defineProps<{ label?: string; align?: 'start' | 'center' | 'end'; side?: 'top' | 'right' | 'bottom' | 'left' }>(), { label: '打开详情', side: 'bottom' })
const open = defineModel<boolean>('open', { default: false })
</script>

<template>
  <PopoverRoot v-model:open="open">
    <PopoverTrigger as-child><slot name="trigger"><Button variant="light">{{ label }}</Button></slot></PopoverTrigger>
    <PopoverPortal>
      <PopoverContent :align="align" :side="side" :side-offset="5" :aria-label="label" class="z-50 max-w-[min(22rem,calc(100vw-2rem))] border border-ink bg-surface-raised p-3 text-ink shadow-md">
        <slot />
      </PopoverContent>
    </PopoverPortal>
  </PopoverRoot>
</template>
