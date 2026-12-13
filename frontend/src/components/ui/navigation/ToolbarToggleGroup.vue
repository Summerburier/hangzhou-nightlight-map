<script setup lang="ts">
import { ToggleGroupRoot } from 'reka-ui'
defineProps<{ label: string; type?: 'single' | 'multiple' }>()
const value = defineModel<string | string[]>()
</script>

<template><ToggleGroupRoot v-model="value" :type="type ?? 'single'" :aria-label="label" class="inline-flex flex-wrap gap-1"><slot /></ToggleGroupRoot></template>
