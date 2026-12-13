<script setup lang="ts">
withDefaults(defineProps<{ as?: 'ul' | 'ol'; variant?: 'plain' | 'band' }>(), { as: 'ul', variant: 'plain' })
</script>

<template>
  <component :is="as" class="list-none divide-y divide-rule p-0" :class="{ 'border-y border-rule bg-surface-raised': variant === 'band' }"><slot /></component>
</template>
