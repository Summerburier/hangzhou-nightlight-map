<script setup lang="ts">
import SideRailItem from './SideRailItem.vue'
defineProps<{ label: string; href?: string; current?: boolean; disabled?: boolean }>()
</script>

<template>
  <SideRailItem :label="label" :href="href" :current="current" :disabled="disabled">
    <template v-if="$slots.icon" #icon><slot name="icon" /></template>
  </SideRailItem>
</template>
