<script setup lang="ts">
withDefaults(defineProps<{ as?: 'div' | 'section' | 'article'; bordered?: boolean }>(), { as: 'div', bordered: true })
</script>

<template>
  <component :is="as" class="bg-surface-raised text-ink" :class="{ 'border border-line': bordered }">
    <slot />
  </component>
</template>
