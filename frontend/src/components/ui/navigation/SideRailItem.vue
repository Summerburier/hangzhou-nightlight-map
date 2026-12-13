<script setup lang="ts">
import Button from '../controls/Button.vue'
defineProps<{ label: string; href?: string; current?: boolean; collapsed?: boolean; disabled?: boolean }>()
</script>

<template>
  <Button :href="href" :disabled="disabled" :variant="current ? 'action' : 'text'" size="sm" class="justify-start" :aria-current="current ? 'page' : undefined" :aria-label="label">
    <template v-if="$slots.icon" #icon-start><slot name="icon" /></template>
    <span :class="{ 'sr-only': collapsed }">{{ label }}</span>
  </Button>
</template>
