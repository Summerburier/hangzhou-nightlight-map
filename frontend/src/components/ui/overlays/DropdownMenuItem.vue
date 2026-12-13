<script setup lang="ts">
import { DropdownMenuItem } from 'reka-ui'

defineProps<{ disabled?: boolean; tone?: 'neutral' | 'danger' }>()
const emit = defineEmits<{ select: [event: Event] }>()
</script>

<template>
  <DropdownMenuItem
    :disabled="disabled" class="cursor-pointer px-3 py-1.5 text-sm outline-none data-disabled:opacity-50 data-highlighted:bg-signal"
    :class="{ 'text-red-700': tone === 'danger' }" @select="emit('select', $event)"
  ><slot /></DropdownMenuItem>
</template>
