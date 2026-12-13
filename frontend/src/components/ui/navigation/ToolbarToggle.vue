<script setup lang="ts">
import { ToggleGroupItem } from 'reka-ui'
import FilterChip from '../display/FilterChip.vue'
defineProps<{ value?: string; disabled?: boolean }>()
const pressed = defineModel<boolean>({ default: false })
</script>

<template>
  <ToggleGroupItem v-if="value" :value="value" :disabled="disabled" class="min-h-8 border border-rule bg-surface-raised px-2 text-sm data-[state=on]:bg-signal disabled:opacity-50"><slot /></ToggleGroupItem>
  <FilterChip v-else v-model="pressed" :disabled="disabled"><slot /></FilterChip>
</template>
