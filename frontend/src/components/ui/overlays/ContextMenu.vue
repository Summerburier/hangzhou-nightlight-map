<script setup lang="ts">
import { ContextMenuContent, ContextMenuItem, ContextMenuPortal, ContextMenuRoot, ContextMenuTrigger } from 'reka-ui'

defineProps<{ items?: readonly { id: string; label: string; disabled?: boolean }[] }>()
const emit = defineEmits<{ select: [id: string] }>()
</script>

<template>
  <ContextMenuRoot>
    <ContextMenuTrigger as-child><slot name="trigger" /></ContextMenuTrigger>
    <ContextMenuPortal>
      <ContextMenuContent class="z-50 min-w-40 border border-ink bg-surface-raised p-1 text-ink shadow-md">
        <slot>
          <ContextMenuItem
            v-for="item in items" :key="item.id" :disabled="item.disabled"
            class="cursor-pointer px-3 py-1.5 text-sm outline-none data-disabled:opacity-50 data-highlighted:bg-signal"
            @select="emit('select', item.id)"
          >{{ item.label }}</ContextMenuItem>
        </slot>
      </ContextMenuContent>
    </ContextMenuPortal>
  </ContextMenuRoot>
</template>
