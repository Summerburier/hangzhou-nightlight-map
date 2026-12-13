<script setup lang="ts">
import { DropdownMenuCheckboxItem, DropdownMenuItemIndicator } from 'reka-ui'
defineProps<{ disabled?: boolean }>()
const checked = defineModel<boolean>({ default: false })
</script>

<template>
  <DropdownMenuCheckboxItem v-model="checked" :disabled="disabled" class="relative cursor-pointer py-1.5 pr-3 pl-7 text-sm outline-none data-disabled:opacity-50 data-highlighted:bg-signal">
    <DropdownMenuItemIndicator class="absolute left-2" aria-hidden="true">✓</DropdownMenuItemIndicator><slot />
  </DropdownMenuCheckboxItem>
</template>
