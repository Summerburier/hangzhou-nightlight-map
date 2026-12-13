<script setup lang="ts">
import { TooltipContent, TooltipPortal, TooltipRoot, TooltipTrigger } from 'reka-ui'
defineProps<{ label: string; side?: 'top' | 'right' | 'bottom' | 'left'; align?: 'start' | 'center' | 'end' }>()
</script>

<template>
  <TooltipRoot :delay-duration="150">
    <TooltipTrigger as-child><slot /></TooltipTrigger>
    <TooltipPortal>
      <TooltipContent
        :side="side"
        :align="align"
        :side-offset="8"
        data-theme="inverse"
        class="z-(--z-overlay) max-w-72 border border-line-strong bg-surface px-3 py-1.5 text-[14px] leading-5 font-normal text-ink shadow-sm"
      >
        {{ label }}
      </TooltipContent>
    </TooltipPortal>
  </TooltipRoot>
</template>
