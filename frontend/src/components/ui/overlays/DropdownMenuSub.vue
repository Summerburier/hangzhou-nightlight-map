<script setup lang="ts">
import { DropdownMenuPortal, DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger } from 'reka-ui'
defineProps<{ label: string; disabled?: boolean }>()
</script>

<template>
  <DropdownMenuSub>
    <DropdownMenuSubTrigger :disabled="disabled" class="flex cursor-pointer items-center justify-between gap-3 px-3 py-1.5 text-sm outline-none data-disabled:opacity-50 data-highlighted:bg-signal">
      {{ label }}<span aria-hidden="true">›</span>
    </DropdownMenuSubTrigger>
    <DropdownMenuPortal>
      <DropdownMenuSubContent :side-offset="4" class="z-50 min-w-36 border border-ink bg-surface-raised p-1 shadow-md"><slot /></DropdownMenuSubContent>
    </DropdownMenuPortal>
  </DropdownMenuSub>
</template>
