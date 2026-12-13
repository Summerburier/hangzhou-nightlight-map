<script setup lang="ts">
import { DropdownMenuGroup, DropdownMenuLabel } from 'reka-ui'
defineProps<{ label?: string }>()
</script>

<template>
  <DropdownMenuGroup>
    <DropdownMenuLabel v-if="label" class="px-3 py-1 text-xs font-semibold text-ink-muted">{{ label }}</DropdownMenuLabel>
    <slot />
  </DropdownMenuGroup>
</template>
