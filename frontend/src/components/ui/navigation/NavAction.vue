<script setup lang="ts">
import Button from '../controls/Button.vue'
defineProps<{ href?: string; current?: boolean }>()
</script>

<template>
  <Button :href="href" :variant="current ? 'action' : 'text'" size="sm" :aria-current="current ? 'page' : undefined">
    <template v-if="$slots.icon" #icon-start><slot name="icon" /></template>
    <slot />
  </Button>
</template>
